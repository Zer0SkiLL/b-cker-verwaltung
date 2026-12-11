import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  appointmentDetail: vi.fn(),
  appointmentGroupNames: vi.fn(async () => ['LAP', 'Vorstand']),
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
import { bumpData } from '../lib/session';
import { confirmAction, copyText, openMail } from '../lib/desktop';
import type { Appointment, AppointmentDetail as Detail } from '../lib/types';
import AppointmentDetail from './AppointmentDetail.svelte';

const appt: Appointment = {
  id: 1, year: 2027, name: 'Vorstandssitzung', kind_id: null, date: '2027-03-14', time_from: null,
  time_to: null, all_day: false, recurring: true, location: 'Hotel', reservation_confirmed: false,
  notes: null, copied_from_id: null, group_name: null, end_date: null,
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
  vi.mocked(api.appointmentDetail).mockResolvedValueOnce(detail());
  vi.mocked(api.appointmentDetail).mockResolvedValue(detail({}, { reservation_confirmed: true }));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.click(await screen.findByLabelText('Reservation bestätigt'));
  await user.tab();
  expect(api.updateAppointment).toHaveBeenCalledTimes(1);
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

test('Letzter Tag wird gespeichert, eine Meldung dazu steht beim Feld', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const last = await screen.findByLabelText('Letzter Tag');
  await user.type(last, '15.03.2027');
  await user.tab();
  await vi.waitFor(() =>
    expect(api.updateAppointment).toHaveBeenCalledWith(1, expect.objectContaining({ end_date: '2027-03-15' })),
  );
  vi.mocked(api.updateAppointment).mockImplementation(async (_id, input) => {
    if (input.end_date === '2027-03-01') throw new Error('Der letzte Tag liegt vor dem Datum.');
    return { ...appt, end_date: input.end_date };
  });
  await user.clear(last);
  await user.type(last, '01.03.2027');
  await user.tab();
  expect(await screen.findByText('Der letzte Tag liegt vor dem Datum.')).toBeInTheDocument();
  vi.mocked(api.updateAppointment).mockImplementation(async () => ({}) as Appointment);
});

test('wird ein abgelehntes Feld auf den gespeicherten Stand zurückgesetzt, verschwindet die Meldung', async () => {
  vi.mocked(api.appointmentDetail).mockResolvedValue(detail({}, { end_date: '2027-03-15' }));
  vi.mocked(api.updateAppointment).mockImplementation(async (_id, input) => {
    if (input.date === null && input.end_date !== null) throw new Error('Der letzte Tag braucht ein Datum.');
    return { ...appt, ...input };
  });
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const date = await screen.findByLabelText('Datum');
  await user.clear(date);
  await user.tab();
  expect(await screen.findByText('Der letzte Tag braucht ein Datum.')).toBeInTheDocument();
  await user.type(date, '14.03.2027');
  await user.tab();
  await vi.waitFor(() => expect(screen.queryByText('Der letzte Tag braucht ein Datum.')).not.toBeInTheDocument());
  vi.mocked(api.updateAppointment).mockImplementation(async () => ({}) as Appointment);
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
  for (const l of ['Art', 'Repetitiv', 'Datum', 'Letzter Tag', 'Von', 'Bis', 'Ganztags', 'Ort', 'Reservation bestätigt', 'Bemerkungen']) {
    expect(screen.getByLabelText(l)).toBeDisabled();
  }
  expect(screen.queryByRole('button', { name: 'Termin löschen' })).not.toBeInTheDocument();
  expect(screen.queryByPlaceholderText('Neues Kontrollkästchen')).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Mails kopieren' }));
  expect(copyText).toHaveBeenCalled();
});

test('Eingaben im nächsten Feld überleben das Neuladen nach dem Speichern', async () => {
  let finish: () => void = () => undefined;
  vi.mocked(api.updateAppointment).mockImplementationOnce(() => new Promise((r) => (finish = () => r({} as never))));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const name = await screen.findByLabelText('Name');
  await user.clear(name);
  await user.type(name, 'Neuer Name');
  const place = screen.getByLabelText('Ort');
  await user.clear(place);
  await user.type(place, 'Neu');
  const loads = vi.mocked(api.appointmentDetail).mock.calls.length;
  finish();
  await vi.waitFor(() => expect(vi.mocked(api.appointmentDetail).mock.calls.length).toBeGreaterThan(loads));
  expect(screen.getByLabelText('Ort')).toHaveValue('Neu');
  expect(screen.getByLabelText('Name')).toHaveValue('Neuer Name');
  await user.tab();
  expect(api.updateAppointment).toHaveBeenLastCalledWith(1, expect.objectContaining({ location: 'Neu' }));
});

test('unberührte Felder übernehmen den neuen Stand vom Server', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  expect(await screen.findByLabelText('Ort')).toHaveValue('Hotel');
  vi.mocked(api.appointmentDetail).mockResolvedValue(detail({}, { location: 'Rathaus' }));
  bumpData();
  await vi.waitFor(() => expect(screen.getByLabelText('Ort')).toHaveValue('Rathaus'));
  void user;
});

test('Endzeit-Fehler erscheint bei den Zeitfeldern', async () => {
  vi.mocked(api.updateAppointment).mockImplementationOnce(async () => ({}) as never);
  vi.mocked(api.updateAppointment).mockImplementationOnce(async () => {
    throw new Error('Die Endzeit liegt vor der Startzeit.');
  });
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.type(await screen.findByLabelText('Von'), '12:00');
  await user.type(screen.getByLabelText('Bis'), '10:00');
  await user.tab();
  expect(await screen.findByText('Die Endzeit liegt vor der Startzeit.')).toBeInTheDocument();
  expect(document.querySelector('.form-error')).toBeNull();
});

test('fehlgeschlagenes Kopfhäkchen springt zurück', async () => {
  vi.mocked(api.updateAppointment).mockRejectedValueOnce(new Error('Datei ist gesperrt'));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const box = await screen.findByLabelText('Reservation bestätigt');
  await user.click(box);
  expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
  expect(box).not.toBeChecked();
});

test('fehlgeschlagenes Kontrollkästchen springt zurück', async () => {
  vi.mocked(api.appointmentDetail).mockResolvedValue(detail({ checks: [{ id: 6, appointment_id: 1, name: 'Apéro', done: false, sort: 0 }] }));
  vi.mocked(api.setCheckDone).mockRejectedValueOnce(new Error('Datei ist gesperrt'));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const box = await screen.findByRole('checkbox', { name: 'Apéro erledigt' });
  await user.click(box);
  expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
  expect(box).not.toBeChecked();
});

test('ein Neuladen behält den Fehler eines nicht gespeicherten Feldes', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const date = await screen.findByLabelText('Datum');
  await user.clear(date);
  await user.type(date, 'morgen');
  await user.tab();
  expect(await screen.findByText('Ungültiges Datum (TT.MM.JJJJ)')).toBeInTheDocument();
  bumpData();
  await vi.waitFor(() => expect(api.appointmentDetail).toHaveBeenCalledTimes(2));
  await new Promise((r) => setTimeout(r, 20));
  expect(screen.getByText('Ungültiges Datum (TT.MM.JJJJ)')).toBeInTheDocument();
  expect(date).toHaveValue('morgen');
});

test('ein Neuladen räumt den Fehler weg, sobald das Feld wieder dem Stand entspricht', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const date = await screen.findByLabelText('Datum');
  await user.clear(date);
  await user.type(date, 'morgen');
  await user.tab();
  expect(await screen.findByText('Ungültiges Datum (TT.MM.JJJJ)')).toBeInTheDocument();
  await user.clear(date);
  await user.type(date, '14.03.2027');
  bumpData();
  await vi.waitFor(() => expect(screen.queryByText('Ungültiges Datum (TT.MM.JJJJ)')).not.toBeInTheDocument());
});

test('Feld Gruppe schlägt bisherige Gruppen vor', async () => {
  render(AppointmentDetail, props);
  const field = await screen.findByLabelText('Gruppe');
  expect(field).toHaveValue('');
  const list = document.getElementById(field.getAttribute('list') ?? '');
  expect(list?.tagName).toBe('DATALIST');
  expect([...(list?.querySelectorAll('option') ?? [])].map((o) => o.getAttribute('value'))).toEqual(['LAP', 'Vorstand']);
});

test('Gruppe speichert beim Verlassen des Feldes, Rand-Leerzeichen entfernt', async () => {
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  await user.type(await screen.findByLabelText('Gruppe'), ' LAP ');
  expect(api.updateAppointment).not.toHaveBeenCalled();
  await user.tab();
  expect(api.updateAppointment).toHaveBeenCalledWith(1, expect.objectContaining({ group_name: 'LAP', end_date: null }));
});

test('leere Gruppe wird als „ohne Gruppe“ gespeichert', async () => {
  vi.mocked(api.appointmentDetail).mockResolvedValue(detail({}, { group_name: 'LAP', end_date: null }));
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const field = await screen.findByLabelText('Gruppe');
  expect(field).toHaveValue('LAP');
  await user.clear(field);
  await user.tab();
  expect(api.updateAppointment).toHaveBeenCalledWith(1, expect.objectContaining({ group_name: null, end_date: null }));
});

test('besteht die Gruppe schon in anderer Schreibweise, zeigt das Feld nach dem Speichern diese', async () => {
  vi.mocked(api.updateAppointment).mockResolvedValue({ ...appt, group_name: 'LAP', end_date: null });
  const user = userEvent.setup();
  render(AppointmentDetail, props);
  const field = await screen.findByLabelText('Gruppe');
  await user.type(field, 'lap');
  await user.tab();
  await vi.waitFor(() => expect(field).toHaveValue('LAP'));
});

test('nur lesend: Gruppe gesperrt', async () => {
  render(AppointmentDetail, { ...props, readOnly: true });
  expect(await screen.findByLabelText('Gruppe')).toBeDisabled();
});
