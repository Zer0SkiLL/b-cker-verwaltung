import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  appointmentYears: vi.fn(async () => [2026, 2027]),
  appointmentGroupNames: vi.fn(async () => []),
  listAppointments: vi.fn(async () => []),
  exportAttendance: vi.fn(async () => undefined),
  createAppointment: vi.fn(async () => ({ id: 9 })),
  previewTransfer: vi.fn(async () => ({ to_year: 2028, create: 3, skipped_existing: 1 })),
  transferYear: vi.fn(async () => ({ to_year: 2028, create: 3, skipped_existing: 1 })),
  appointmentDetail: vi.fn(),
  deleteAppointment: vi.fn(async () => undefined),
  listLookups: vi.fn(async () => []),
  appointmentMail: vi.fn(async () => ({ joined: '', mailto: null, count: 0, missing: [] })),
  listPeople: vi.fn(async () => []),
  listTeams: vi.fn(async () => []),
  listGroups: vi.fn(async () => []),
  sessionInfo: vi.fn(async () => ({
    path: '/x', readOnly: false, heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  })),
}));
vi.mock('../lib/desktop', () => ({
  confirmAction: vi.fn(async () => true),
  copyText: vi.fn(),
  openMail: vi.fn(),
  pickSavePath: vi.fn(async () => '/tmp/Teilnahme 2027.xlsx'),
}));

import * as api from '../lib/api';
import { confirmAction, pickSavePath } from '../lib/desktop';
import { get } from 'svelte/store';
import { replace, route } from '../lib/router';
import { collapsedGroups } from '../lib/appointmentGroups';
import { bumpData, sessionInfo } from '../lib/session';
import type { Appointment, AppointmentListItem, SessionInfo } from '../lib/types';
import Appointments from './Appointments.svelte';

const info = (readOnly: boolean) =>
  ({
    path: '/x', readOnly, heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  }) as unknown as SessionInfo;

const none = { reservation: 0, invitation: 0, fee: 0, minutes: 0, checks: 0 };
function item(
  id: number, name: string, date: string | null, open = {}, group: string | null = null,
): AppointmentListItem {
  const appointment = {
    id, year: 2027, name, kind_id: null, date, time_from: null, time_to: null,
    all_day: false, recurring: true, location: null, group_name: group,
  } as unknown as Appointment;
  return { appointment, kindName: null, open: { ...none, ...open } };
}

function detailOf(i: AppointmentListItem) {
  return { appointment: i.appointment, kindName: null, participants: [], checks: [], open: i.open };
}

beforeEach(() => {
  collapsedGroups.set(new Set());
  sessionInfo.set(info(false));
  vi.mocked(api.appointmentDetail).mockReset();
  vi.mocked(api.deleteAppointment).mockClear();
  vi.mocked(api.listAppointments).mockReset();
  vi.mocked(api.listAppointments).mockResolvedValue([]);
  vi.mocked(api.transferYear).mockClear();
  vi.mocked(api.createAppointment).mockClear();
  vi.mocked(confirmAction).mockClear();
  vi.mocked(api.exportAttendance).mockReset();
  vi.mocked(api.exportAttendance).mockResolvedValue(undefined);
  vi.mocked(pickSavePath).mockReset();
  vi.mocked(pickSavePath).mockResolvedValue('/tmp/Teilnahme 2027.xlsx');
  vi.mocked(api.previewTransfer).mockResolvedValue({ to_year: 2028, create: 3, skipped_existing: 1 });
});

test('zeigt undatierte Termine zuerst unter „Datum offen“', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([
    item(1, 'Generalversammlung', '2027-03-14'),
    item(2, 'Ausflug', null, { reservation: 1 }),
  ]);
  render(Appointments, { year: 2027 });
  const heading = await screen.findByText('Datum offen', { selector: 'h3' });
  const buttons = screen.getAllByRole('button', { name: /Generalversammlung|Ausflug/ });
  expect(buttons[0]).toHaveTextContent('Ausflug');
  expect(heading).toBeInTheDocument();
  expect(buttons[1]).toHaveTextContent('14.03. · Generalversammlung');
  expect(buttons[1]).toHaveTextContent('✓');
  expect(buttons[0]).toHaveTextContent('1 offen');
});

test('Übersicht filtert die Liste nach Honorar', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([
    item(1, 'Vorstand', '2027-01-10', { fee: 2 }),
    item(2, 'Ausflug', '2027-02-10', { reservation: 1 }),
  ]);
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  expect(await screen.findByText(/Offen:/)).toHaveTextContent('Reservation 1 · Honorar 2');
  await user.click(screen.getByRole('button', { name: 'Honorar 2' }));
  expect(screen.queryByRole('button', { name: /Ausflug/ })).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: /Vorstand/ })).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Honorar 2' }));
  expect(screen.getByRole('button', { name: /Ausflug/ })).toBeInTheDocument();
});

test('ohne offene Punkte steht „Nichts offen.“', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([item(1, 'Vorstand', '2027-01-10')]);
  render(Appointments, { year: 2027 });
  expect(await screen.findByText('Nichts offen.')).toBeInTheDocument();
});

test('Übertragen fragt mit Anzahl und wechselt ins neue Jahr', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([item(1, 'Vorstand', '2027-01-10')]);
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await user.click(await screen.findByRole('button', { name: 'Ins Jahr 2028 übertragen' }));
  expect(confirmAction).toHaveBeenCalledWith(
    '3 wiederkehrende Termine ins Jahr 2028 übertragen? 1 ist dort schon vorhanden und wird übersprungen.',
    'Übertragen',
  );
  await vi.waitFor(() => expect(api.transferYear).toHaveBeenCalledWith(2027));
  await vi.waitFor(() => expect(api.listAppointments).toHaveBeenCalledWith(2028));
});

test('Übertragen ohne neue Termine zeigt nur den Hinweis', async () => {
  vi.mocked(api.previewTransfer).mockResolvedValue({ to_year: 2028, create: 0, skipped_existing: 2 });
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await user.click(await screen.findByRole('button', { name: 'Ins Jahr 2028 übertragen' }));
  expect(await screen.findByText('Alle wiederkehrenden Termine sind schon im Jahr 2028.')).toBeInTheDocument();
  expect(confirmAction).not.toHaveBeenCalled();
  expect(api.transferYear).not.toHaveBeenCalled();
});

test('Übertragen ohne wiederkehrende Termine sagt das', async () => {
  vi.mocked(api.previewTransfer).mockResolvedValue({ to_year: 2028, create: 0, skipped_existing: 0 });
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await user.click(await screen.findByRole('button', { name: 'Ins Jahr 2028 übertragen' }));
  expect(await screen.findByText('Keine wiederkehrenden Termine im Jahr 2027.')).toBeInTheDocument();
  expect(confirmAction).not.toHaveBeenCalled();
});

test('nur lesend: kein Übertragen, kein Anlegen', async () => {
  sessionInfo.set(info(true));
  render(Appointments, { year: 2027 });
  await screen.findByText(/Noch keine Termine in 2027/);
  expect(screen.queryByRole('button', { name: /übertragen/ })).not.toBeInTheDocument();
  expect(screen.queryByPlaceholderText('Neuer Termin')).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Anlegen' })).not.toBeInTheDocument();
});

test('Anlegen im gewählten Jahr', async () => {
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await user.type(await screen.findByPlaceholderText('Neuer Termin'), 'Vorstand');
  await user.click(screen.getByRole('button', { name: 'Anlegen' }));
  await vi.waitFor(() =>
    expect(api.createAppointment).toHaveBeenCalledWith(
      2027,
      expect.objectContaining({ name: 'Vorstand', recurring: true, date: null, kind_id: null }),
    ),
  );
});

test('leeres Jahr erklärt den nächsten Schritt', async () => {
  render(Appointments, { year: 2027 });
  expect(await screen.findByText(/Noch keine Termine in 2027\. Geben Sie unten einen Namen ein/)).toBeInTheDocument();
  expect(within(document.body).getByRole('button', { name: /Mehr zu/ })).toBeInTheDocument();
});

test('wählt einen Termin und zeigt rechts seine Angaben', async () => {
  const vorstand = item(1, 'Vorstand', '2027-01-10');
  vi.mocked(api.listAppointments).mockResolvedValue([vorstand]);
  vi.mocked(api.appointmentDetail).mockResolvedValue(detailOf(vorstand));
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  expect(await screen.findByText('Termin links auswählen.')).toBeInTheDocument();
  await user.click(await screen.findByRole('button', { name: /Vorstand/ }));
  expect(await screen.findByLabelText('Name')).toHaveValue('Vorstand');
  expect(screen.queryByText('Termin links auswählen.')).not.toBeInTheDocument();
});

test('nach dem Löschen ist nichts mehr gewählt', async () => {
  const vorstand = item(1, 'Vorstand', '2027-01-10');
  vi.mocked(api.listAppointments).mockResolvedValue([vorstand]);
  vi.mocked(api.appointmentDetail).mockResolvedValue(detailOf(vorstand));
  const user = userEvent.setup();
  render(Appointments, { year: 2027, id: 1 });
  await user.click(await screen.findByRole('button', { name: 'Termin löschen' }));
  await vi.waitFor(() => expect(api.deleteAppointment).toHaveBeenCalledWith(1));
  expect(await screen.findByText('Termin links auswählen.')).toBeInTheDocument();
});

test('ein geladener Fehler verschwindet beim nächsten erfolgreichen Laden', async () => {
  vi.mocked(api.listAppointments).mockRejectedValueOnce(new Error('Datei ist gesperrt'));
  render(Appointments, { year: 2027 });
  expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
  bumpData();
  await vi.waitFor(() => expect(screen.queryByText('Datei ist gesperrt')).not.toBeInTheDocument());
});

test('Jahreswechsel löscht den alten Fehler', async () => {
  vi.mocked(api.listAppointments).mockRejectedValueOnce(new Error('Datei ist gesperrt'));
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
  vi.mocked(api.listAppointments).mockImplementation(() => new Promise(() => undefined));
  await user.selectOptions(screen.getByLabelText('Jahr'), '2026');
  expect(screen.queryByText('Datei ist gesperrt')).not.toBeInTheDocument();
});

test('ein neuer Termin ist sichtbar, auch wenn ein Filter aktiv war', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([item(1, 'Vorstand', '2027-01-10', { fee: 2 })]);
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await user.click(await screen.findByRole('button', { name: 'Honorar 2' }));
  expect(screen.getByRole('button', { name: 'Honorar 2' })).toHaveClass('active');
  vi.mocked(api.appointmentDetail).mockResolvedValue(detailOf(item(9, 'Neu', null)));
  await user.type(screen.getByPlaceholderText('Neuer Termin'), 'Neu');
  await user.click(screen.getByRole('button', { name: 'Anlegen' }));
  await vi.waitFor(() => expect(api.createAppointment).toHaveBeenCalled());
  await vi.waitFor(() => expect(screen.getByRole('button', { name: 'Honorar 2' })).not.toHaveClass('active'));
});

test('folgt Änderungen von Jahr und Termin in der Adresse', async () => {
  const a = item(1, 'Vorstand', '2027-01-10');
  vi.mocked(api.listAppointments).mockResolvedValue([a]);
  vi.mocked(api.appointmentDetail).mockResolvedValue(detailOf(a));
  const { rerender } = render(Appointments, { year: 2027 });
  await screen.findByRole('button', { name: /Vorstand/ });
  await rerender({ year: 2028, id: 1 });
  await vi.waitFor(() => expect(api.listAppointments).toHaveBeenCalledWith(2028));
  expect(await screen.findByLabelText('Name')).toHaveValue('Vorstand');
});

test('Jahr und gewählter Termin stehen in der Adresse', async () => {
  const a = item(1, 'Vorstand', '2027-01-10');
  vi.mocked(api.listAppointments).mockResolvedValue([a]);
  vi.mocked(api.appointmentDetail).mockResolvedValue(detailOf(a));
  replace({ page: 'appointments' });
  const user = userEvent.setup();
  render(Appointments, {});
  const thisYear = new Date().getFullYear();
  await vi.waitFor(() => expect(get(route)).toEqual({ page: 'appointments', year: thisYear }));
  await user.click(await screen.findByRole('button', { name: /Vorstand/ }));
  await vi.waitFor(() => expect(get(route)).toEqual({ page: 'appointments', year: thisYear, id: 1 }));
  await user.selectOptions(screen.getByLabelText('Jahr'), '2026');
  await vi.waitFor(() => expect(get(route)).toEqual({ page: 'appointments', year: 2026 }));
});

test('gleiches Jahr ohne Termin in der Adresse leert die Auswahl', async () => {
  const a = item(1, 'Vorstand', '2027-01-10');
  vi.mocked(api.listAppointments).mockResolvedValue([a]);
  vi.mocked(api.appointmentDetail).mockResolvedValue(detailOf(a));
  const { rerender } = render(Appointments, { year: 2027, id: 1 });
  expect(await screen.findByLabelText('Name')).toHaveValue('Vorstand');
  await rerender({ year: 2027, id: undefined });
  expect(await screen.findByText('Termin links auswählen.')).toBeInTheDocument();
});

const grouped = () => [
  item(1, 'Prüfung A', '2027-05-10', { fee: 1 }, 'LAP'),
  item(2, 'Prüfung B', '2027-05-11', { reservation: 1 }, 'LAP'),
  item(3, 'Vorstand', '2027-01-10', {}, 'Beta'),
  item(4, 'Ausflug', '2027-06-10'),
];

test('Abschnitte nach Gruppe: alphabetisch, „Ohne Gruppe“ zuletzt, mit Anzahl und offen', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue(grouped());
  render(Appointments, { year: 2027 });
  const heads = await screen.findAllByRole('button', { name: /\(\d+\)/ });
  expect(heads.map((h) => h.textContent?.replace(/\s+/g, ' ').trim())).toEqual([
    '▾ Beta (1) ✓',
    '▾ LAP (2) 2 offen',
    '▾ Ohne Gruppe (1) ✓',
  ]);
  const order = screen.getAllByRole('button').map((b) => b.textContent ?? '');
  expect(order.findIndex((t) => t.includes('Vorstand'))).toBeLessThan(order.findIndex((t) => t.includes('Prüfung A')));
  expect(order.findIndex((t) => t.includes('Prüfung B'))).toBeLessThan(order.findIndex((t) => t.includes('Ausflug')));
});

test('Kopfzeile klappt den Abschnitt zu und wieder auf', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue(grouped());
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  const head = await screen.findByRole('button', { name: /LAP \(2\)/ });
  expect(head).toHaveAttribute('aria-expanded', 'true');
  await user.click(head);
  expect(head).toHaveAttribute('aria-expanded', 'false');
  expect(screen.queryByRole('button', { name: /Prüfung A/ })).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: /Vorstand/ })).toBeInTheDocument();
  await user.click(head);
  expect(screen.getByRole('button', { name: /Prüfung A/ })).toBeInTheDocument();
});

test('Zuklapp-Zustand bleibt beim Jahreswechsel und beim Neuaufbau der Seite', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue(grouped());
  const user = userEvent.setup();
  const first = render(Appointments, { year: 2027 });
  await user.click(await screen.findByRole('button', { name: /LAP \(2\)/ }));
  first.unmount();
  render(Appointments, { year: 2027 });
  expect(await screen.findByRole('button', { name: /LAP \(2\)/ })).toHaveAttribute('aria-expanded', 'false');
  expect(screen.queryByRole('button', { name: /Prüfung A/ })).not.toBeInTheDocument();
});

test('Filter der Jahresübersicht blendet leere Abschnitte aus', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue(grouped());
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await user.click(await screen.findByRole('button', { name: 'Honorar 1' }));
  expect(screen.getByRole('button', { name: /LAP \(1\)/ })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Beta/ })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Ohne Gruppe/ })).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: /Prüfung A/ })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Prüfung B/ })).not.toBeInTheDocument();
});

test('ohne Gruppen sieht die Liste aus wie bisher: keine Kopfzeile', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([item(1, 'Vorstand', '2027-01-10'), item(2, 'Ausflug', null)]);
  render(Appointments, { year: 2027 });
  await screen.findByRole('button', { name: /Vorstand/ });
  expect(screen.queryByText(/Ohne Gruppe/)).not.toBeInTheDocument();
  expect(document.querySelector('[aria-expanded]')).toBeNull();
});

test('ist ein Filter aktiv und bleiben nur Termine ohne Gruppe, steht „Ohne Gruppe“ weiter da', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([
    item(1, 'Prüfung A', '2027-05-10', {}, 'LAP'),
    item(2, 'Ausflug', '2027-06-10', { reservation: 1 }),
  ]);
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await user.click(await screen.findByRole('button', { name: 'Reservation 1' }));
  expect(screen.getByRole('button', { name: /Ohne Gruppe \(1\)/ })).toBeInTheDocument();
});

test('Neuer Termin legt ihn ohne Gruppe an', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue(grouped());
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await user.click(await screen.findByRole('button', { name: /LAP \(2\)/ }));
  await user.type(screen.getByPlaceholderText('Neuer Termin'), 'Neu');
  await user.click(screen.getByRole('button', { name: 'Anlegen' }));
  await vi.waitFor(() =>
    expect(api.createAppointment).toHaveBeenCalledWith(2027, expect.objectContaining({ name: 'Neu', group_name: null, end_date: null })),
  );
});

test('Teilnahme exportieren: Speichern-Dialog mit Vorschlag, dann Export des Jahres', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([item(1, 'Vorstand', '2027-01-10')]);
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await screen.findByRole('button', { name: /Vorstand/ });
  await user.click(screen.getByRole('button', { name: 'Teilnahme exportieren…' }));
  expect(pickSavePath).toHaveBeenCalledWith('Teilnahme 2027.xlsx', 'xlsx');
  await vi.waitFor(() => expect(api.exportAttendance).toHaveBeenCalledWith(2027, '/tmp/Teilnahme 2027.xlsx'));
  expect(await screen.findByText('Gespeichert: /tmp/Teilnahme 2027.xlsx')).toBeInTheDocument();
});

test('Teilnahme exportieren ist gesperrt, solange das Jahr keine Termine hat', async () => {
  render(Appointments, { year: 2027 });
  await screen.findByText(/Noch keine Termine in 2027/);
  expect(screen.getByRole('button', { name: 'Teilnahme exportieren…' })).toBeDisabled();
});

test('Teilnahme exportieren: Abbrechen im Dialog exportiert nichts', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([item(1, 'Vorstand', '2027-01-10')]);
  vi.mocked(pickSavePath).mockResolvedValue(null);
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await screen.findByRole('button', { name: /Vorstand/ });
  await user.click(screen.getByRole('button', { name: 'Teilnahme exportieren…' }));
  expect(api.exportAttendance).not.toHaveBeenCalled();
});

test('Teilnahme exportieren: Fehler wird angezeigt', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue([item(1, 'Vorstand', '2027-01-10')]);
  vi.mocked(api.exportAttendance).mockRejectedValue(new Error('Datei ist gesperrt'));
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  await screen.findByRole('button', { name: /Vorstand/ });
  await user.click(screen.getByRole('button', { name: 'Teilnahme exportieren…' }));
  expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
});

test('Teilnahme exportieren geht auch im Lesemodus', async () => {
  sessionInfo.set(info(true));
  vi.mocked(api.listAppointments).mockResolvedValue([item(1, 'Vorstand', '2027-01-10')]);
  render(Appointments, { year: 2027 });
  await screen.findByRole('button', { name: /Vorstand/ });
  expect(screen.getByRole('button', { name: 'Teilnahme exportieren…' })).toBeEnabled();
});

test('Neuer Termin klappt den zugeklappten Abschnitt „Ohne Gruppe“ auf', async () => {
  vi.mocked(api.listAppointments).mockResolvedValue(grouped());
  const user = userEvent.setup();
  render(Appointments, { year: 2027 });
  const head = await screen.findByRole('button', { name: /Ohne Gruppe \(1\)/ });
  await user.click(head);
  expect(head).toHaveAttribute('aria-expanded', 'false');
  vi.mocked(api.listAppointments).mockResolvedValue([...grouped(), item(9, 'Neu', null)]);
  vi.mocked(api.appointmentDetail).mockResolvedValue(detailOf(item(9, 'Neu', null)));
  await user.type(screen.getByPlaceholderText('Neuer Termin'), 'Neu');
  await user.click(screen.getByRole('button', { name: 'Anlegen' }));
  expect(await screen.findByRole('button', { name: /Ohne Gruppe \(2\)/ })).toHaveAttribute('aria-expanded', 'true');
  expect(screen.getByRole('button', { name: /· Neu/ })).toBeInTheDocument();
});
