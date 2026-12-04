import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  appointmentYears: vi.fn(async () => [2026, 2027]),
  listAppointments: vi.fn(async () => []),
  createAppointment: vi.fn(async () => ({ id: 9 })),
  previewTransfer: vi.fn(async () => ({ to_year: 2028, create: 3, skipped_existing: 1 })),
  transferYear: vi.fn(async () => ({ to_year: 2028, create: 3, skipped_existing: 1 })),
  sessionInfo: vi.fn(async () => ({
    path: '/x', readOnly: false, heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  })),
}));
vi.mock('../lib/desktop', () => ({ confirmAction: vi.fn(async () => true) }));

import * as api from '../lib/api';
import { confirmAction } from '../lib/desktop';
import { sessionInfo } from '../lib/session';
import type { Appointment, AppointmentListItem, SessionInfo } from '../lib/types';
import Appointments from './Appointments.svelte';

const info = (readOnly: boolean) =>
  ({
    path: '/x', readOnly, heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  }) as unknown as SessionInfo;

const none = { reservation: 0, invitation: 0, fee: 0, minutes: 0, checks: 0 };
function item(id: number, name: string, date: string | null, open = {}): AppointmentListItem {
  const appointment = {
    id, year: 2027, name, kind_id: null, date, time_from: null, time_to: null,
    all_day: false, recurring: true, location: null,
  } as unknown as Appointment;
  return { appointment, kindName: null, open: { ...none, ...open } };
}

beforeEach(() => {
  sessionInfo.set(info(false));
  vi.mocked(api.listAppointments).mockReset();
  vi.mocked(api.listAppointments).mockResolvedValue([]);
  vi.mocked(api.transferYear).mockClear();
  vi.mocked(api.createAppointment).mockClear();
  vi.mocked(confirmAction).mockClear();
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
    '3 wiederkehrende Termine ins Jahr 2028 übertragen? 1 sind dort schon vorhanden und werden übersprungen.',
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
