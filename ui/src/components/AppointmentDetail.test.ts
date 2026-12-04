import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  appointmentDetail: vi.fn(),
  listLookups: vi.fn(async () => [{ value: { id: 4, kind: 'AppointmentKind', name: 'Prüfung' }, usage: 0 }]),
  updateAppointment: vi.fn(async () => ({})),
  deleteAppointment: vi.fn(async () => undefined),
  appointmentMail: vi.fn(),
  addCheck: vi.fn(async () => ({})),
  renameCheck: vi.fn(async () => ({})),
  setCheckDone: vi.fn(async () => ({})),
  removeCheck: vi.fn(async () => undefined),
  listPeople: vi.fn(async () => []),
  listTeams: vi.fn(async () => []),
  listGroups: vi.fn(async () => []),
  sessionInfo: vi.fn(async () => null),
}));
vi.mock('../lib/desktop', () => ({
  confirmAction: vi.fn(async () => true),
  copyText: vi.fn(async () => undefined),
  openMail: vi.fn(async () => undefined),
}));
vi.mock('../lib/router', () => ({ navigate: vi.fn() }));

import * as api from '../lib/api';
import { confirmAction, copyText, openMail } from '../lib/desktop';
import type { Appointment, AppointmentDetail as Detail } from '../lib/types';
import AppointmentDetail from './AppointmentDetail.svelte';

const appt: Appointment = {
  id: 1, year: 2027, name: 'Vorstandssitzung', kind_id: null, date: '2027-03-14', time_from: null,
  time_to: null, all_day: false, recurring: true, location: 'Hotel', reservation_confirmed: false,
  notes: null, copied_from_id: null,
};
const none = { reservation: 0, invitation: 0, fee: 0, minutes: 0, checks: 0 };
function detail(over: Partial<Detail> = {}, a: Partial<Appointment> = {}): Detail {
  return { appointment: { ...appt, ...a }, kindName: null, participants: [], checks: [], open: none, ...over };
}
const props = { id: 1, readOnly: false, ondeleted: vi.fn() };

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(api.appointmentDetail).mockResolvedValue(detail());
  vi.mocked(api.appointmentMail).mockResolvedValue({ joined: 'a@x.test; b@x.test', mailto: 'mailto:a@x.test,b@x.test', count: 2, missing: [] });
});

test('Art leer zeigt Sitzung', async () => {
  render(AppointmentDetail, props);
  const select = await screen.findByLabelText('Art');
  expect(select).toHaveDisplayValue('Sitzung');
  expect(within(select).getAllByRole('option').map((o) => o.textContent)).toEqual(['Sitzung', 'Prüfung']);
  expect(within(screen.getByLabelText('An')).getAllByRole('option').map((o) => o.textContent)).toEqual([
    'Alle Teilnehmer', 'Eingeladene', 'Anwesende', 'Protokoll offen',
  ]);
});

test('Namen speichert beim Verlassen des Feldes', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const name = await screen.findByLabelText('Name');
  await user.clear(name);
  await user.type(name, 'Vorstand März');
  expect(api.updateAppointment).not.toHaveBeenCalled();
  await user.tab();
  expect(api.updateAppointment).toHaveBeenCalledWith(1, expect.objectContaining({ name: 'Vorstand März', date: '2027-03-14' }));
});

test('Häkchen Reservation speichert sofort', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.click(await screen.findByLabelText('Reservation bestätigt'));
  expect(api.updateAppointment).toHaveBeenCalledWith(1, expect.objectContaining({ reservation_confirmed: true }));
});

test('Datum ausserhalb des Jahres zeigt Meldung', async () => {
  vi.mocked(api.updateAppointment).mockRejectedValueOnce(new Error('Das Datum liegt nicht im Jahr 2027.'));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const date = await screen.findByLabelText('Datum');
  await user.clear(date);
  await user.type(date, '01.01.2026');
  await user.tab();
  expect(await screen.findByText('Das Datum liegt nicht im Jahr 2027.')).toBeInTheDocument();
});

test('ungültiges Datum wird ohne Speichern gemeldet', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const date = await screen.findByLabelText('Datum');
  await user.clear(date);
  await user.type(date, 'morgen');
  await user.tab();
  expect(await screen.findByText('Ungültiges Datum (TT.MM.JJJJ)')).toBeInTheDocument();
  expect(api.updateAppointment).not.toHaveBeenCalled();
});

test('Ganztags sperrt die Zeitfelder', async () => {
  vi.mocked(api.appointmentDetail).mockResolvedValueOnce(detail({}, { time_from: '10:00', time_to: '11:00' }));
  vi.mocked(api.appointmentDetail).mockResolvedValue(detail({}, { all_day: true }));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.click(await screen.findByLabelText('Ganztags'));
  expect(api.updateAppointment).toHaveBeenCalledWith(1, expect.objectContaining({ all_day: true, time_from: null, time_to: null }));
  await vi.waitFor(() => expect(screen.getByLabelText('Von')).toBeDisabled());
  expect(screen.getByLabelText('Von')).toHaveValue('');
});

test('Repetitiv erklärt sich im Tooltip', async () => {
  render(AppointmentDetail, props);
  expect(await screen.findByTitle('Wiederkehrende Termine kommen beim Übertragen ins nächste Jahr mit.')).toBeInTheDocument();
});

test('Mails kopieren an Anwesende', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.selectOptions(await screen.findByLabelText('An'), 'Anwesende');
  await vi.waitFor(() => expect(api.appointmentMail).toHaveBeenCalledWith(1, 'Attended'));
  await user.click(screen.getByRole('button', { name: 'Mails kopieren' }));
  expect(copyText).toHaveBeenCalledWith('a@x.test; b@x.test');
});

test('Mail schreiben öffnet das Mailprogramm; zu viele Adressen nur Kopieren', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.click(await screen.findByRole('button', { name: 'Mail schreiben' }));
  expect(openMail).toHaveBeenCalledWith('mailto:a@x.test,b@x.test');
  vi.mocked(api.appointmentMail).mockResolvedValue({ joined: 'x', mailto: null, count: 500, missing: [] });
  await user.selectOptions(screen.getByLabelText('An'), 'Eingeladene');
  expect(await screen.findByText('Zu viele Adressen für das Mailprogramm – bitte kopieren')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Mail schreiben' })).toBeDisabled();
});

test('fehlende Mails werden genannt', async () => {
  vi.mocked(api.appointmentMail).mockResolvedValue({ joined: 'a@x.test', mailto: 'mailto:a@x.test', count: 1, missing: ['Anna Muster', 'Beat Beispiel'] });
  render(AppointmentDetail, props);
  expect(await screen.findByText('Ohne Mail: Anna Muster, Beat Beispiel')).toBeInTheDocument();
});

test('Kontrollkästchen: abhaken, umbenennen, entfernen, hinzufügen', async () => {
  vi.mocked(api.appointmentDetail).mockResolvedValue(detail({ checks: [{ id: 6, appointment_id: 1, name: 'Apéro bestellt', done: false, sort: 0 }] }));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.click(await screen.findByRole('checkbox', { name: 'Apéro bestellt erledigt' }));
  expect(api.setCheckDone).toHaveBeenCalledWith(6, true);
  const name = screen.getByLabelText('Name von Kontrollkästchen Apéro bestellt');
  await user.clear(name);
  await user.type(name, 'Apéro bestellt (Bäckerei)');
  await user.tab();
  expect(api.renameCheck).toHaveBeenCalledWith(6, 'Apéro bestellt (Bäckerei)');
  await user.type(screen.getByPlaceholderText('Neues Kontrollkästchen'), 'Unterlagen gedruckt');
  await user.click(within(screen.getByRole('group', { name: 'Eigene Kontrollkästchen' })).getByRole('button', { name: 'Hinzufügen' }));
  expect(api.addCheck).toHaveBeenCalledWith(1, 'Unterlagen gedruckt');
  await user.click(screen.getByRole('button', { name: 'Kontrollkästchen Apéro bestellt entfernen' }));
  expect(api.removeCheck).toHaveBeenCalledWith(6);
});

test('doppeltes Kontrollkästchen zeigt die Meldung', async () => {
  vi.mocked(api.addCheck).mockRejectedValueOnce(new Error('Dieses Kontrollkästchen gibt es schon.'));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.type(await screen.findByPlaceholderText('Neues Kontrollkästchen'), 'Apéro');
  await user.keyboard('{Enter}');
  expect(await screen.findByText('Dieses Kontrollkästchen gibt es schon.')).toBeInTheDocument();
});

test('Termin löschen fragt nach dem Namen', async () => {
  const ondeleted = vi.fn();
  const user = userEvent.setup();
  render(AppointmentDetail, { ...props, ondeleted });
  await user.click(await screen.findByRole('button', { name: 'Termin löschen' }));
  expect(confirmAction).toHaveBeenCalledWith('Termin „Vorstandssitzung“ löschen?', 'Löschen');
  await vi.waitFor(() => expect(api.deleteAppointment).toHaveBeenCalledWith(1));
  await vi.waitFor(() => expect(ondeleted).toHaveBeenCalled());
});

test('Löschen abgelehnt ändert nichts', async () => {
  vi.mocked(confirmAction).mockResolvedValueOnce(false);
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.click(await screen.findByRole('button', { name: 'Termin löschen' }));
  expect(api.deleteAppointment).not.toHaveBeenCalled();
});

test('nur lesend: Felder gesperrt, Mails bleiben', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, { ...props, readOnly: true });
  expect(await screen.findByLabelText('Name')).toBeDisabled();
  for (const l of ['Art', 'Repetitiv', 'Datum', 'Von', 'Bis', 'Ganztags', 'Ort', 'Reservation bestätigt', 'Bemerkungen']) {
    expect(screen.getByLabelText(l)).toBeDisabled();
  }
  expect(screen.queryByRole('button', { name: 'Termin löschen' })).not.toBeInTheDocument();
  expect(screen.queryByPlaceholderText('Neues Kontrollkästchen')).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Mails kopieren' }));
  expect(copyText).toHaveBeenCalled();
});
