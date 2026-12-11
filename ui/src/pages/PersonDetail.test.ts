import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

const person = {
  id: 7, salutation: null, first_name: 'Petra', last_name: 'Muster', street: null, zip: null, city: null,
  phone: null, mobile: null, email: null, fee_info: null, notes: null, legacy_id: null,
  compensation: null, birth_date: '1980-03-05', ahv_number: '756.1234.5678.97',
};
const team = { id: 2, name: 'GV-Team', description: null };
const state = vi.hoisted(() => ({ teams: [] as unknown[] }));

vi.mock('../lib/api', () => ({
  filterOptions: vi.fn(async () => ({ labelGroups: [], teams: [team], functions: [], orgTypes: [], categories: [], cantonal: [] })),
  listOrganisations: vi.fn(async () => []),
  personDetail: vi.fn(async () => ({ person: { ...person }, organisations: [], memberships: [], labels: [], teams: state.teams })),
  addTeamMember: vi.fn(async () => { state.teams = [{ team, role: null }]; }),
  updatePerson: vi.fn(async (_id: number, input: unknown) => ({ id: 7, ...(input as object) })),
  personDuplicates: vi.fn(async () => []),
  personAppointmentCount: vi.fn(async () => 0),
  personAppointments: vi.fn(async () => []),
  sessionInfo: vi.fn(async () => null),
}));
vi.mock('../lib/desktop', () => ({ confirmAction: vi.fn(async () => false) }));

import { get } from 'svelte/store';
import * as api from '../lib/api';
import { confirmAction } from '../lib/desktop';
import { route } from '../lib/router';
import { sessionInfo } from '../lib/session';
import type { SessionInfo } from '../lib/types';
import PersonDetail from './PersonDetail.svelte';

test('Löschen nennt die Anzahl Termine', async () => {
  sessionInfo.set({ readOnly: false } as SessionInfo);
  vi.mocked(api.personAppointmentCount).mockResolvedValueOnce(3);
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  await user.click(await screen.findByRole('button', { name: 'Person löschen' }));
  expect(confirmAction).toHaveBeenLastCalledWith(
    'Petra Muster mit allen Verknüpfungen löschen? Die Person bleibt in 3 Terminen als Name erhalten.',
    'Löschen',
  );
});

test('Löschen nennt einen einzelnen Termin in der Einzahl', async () => {
  sessionInfo.set({ readOnly: false } as SessionInfo);
  vi.mocked(api.personAppointmentCount).mockResolvedValueOnce(1);
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  await user.click(await screen.findByRole('button', { name: 'Person löschen' }));
  expect(confirmAction).toHaveBeenLastCalledWith(
    'Petra Muster mit allen Verknüpfungen löschen? Die Person bleibt in 1 Termin als Name erhalten.',
    'Löschen',
  );
});

test('Löschen ohne Termine zeigt den Text wie bisher', async () => {
  sessionInfo.set({ readOnly: false } as SessionInfo);
  vi.mocked(api.personAppointmentCount).mockResolvedValueOnce(0);
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  await user.click(await screen.findByRole('button', { name: 'Person löschen' }));
  expect(confirmAction).toHaveBeenLastCalledWith('Petra Muster mit allen Verknüpfungen löschen?', 'Löschen');
});

test('Scheitert die Zählung, bleibt der Text wie bisher', async () => {
  sessionInfo.set({ readOnly: false } as SessionInfo);
  vi.mocked(api.personAppointmentCount).mockRejectedValueOnce(new Error('kaputt'));
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  await user.click(await screen.findByRole('button', { name: 'Person löschen' }));
  expect(confirmAction).toHaveBeenLastCalledWith('Petra Muster mit allen Verknüpfungen löschen?', 'Löschen');
});

test('Team hinzufügen behält ungespeicherte Eingaben', async () => {
  sessionInfo.set({ readOnly: false } as SessionInfo);
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  await user.type(await screen.findByDisplayValue('Muster'), '-Neu');
  await user.selectOptions(await screen.findByLabelText('Team hinzufügen'), '2');
  // Auch die Labels haben „Hinzufügen“; der Knopf der Teams steht zuletzt.
  const buttons = screen.getAllByRole('button', { name: 'Hinzufügen' });
  await user.click(buttons[buttons.length - 1]);
  expect(await screen.findByRole('button', { name: 'Aus Team GV-Team entfernen' })).toBeInTheDocument();
  expect(screen.getByDisplayValue('Muster-Neu')).toBeInTheDocument();
});

test('„Teams bearbeiten“ nimmt die Person mit', async () => {
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  await user.click(await screen.findByRole('button', { name: 'Teams bearbeiten' }));
  expect(get(route)).toEqual({ page: 'teams', personId: 7 });
});

test('Formular zeigt Geburtsdatum und AHV-Nummer', async () => {
  render(PersonDetail, { id: 7 });
  expect(await screen.findByDisplayValue('05.03.1980')).toBe(screen.getByLabelText('Geburtsdatum'));
  expect(screen.getByLabelText('AHV-Nummer')).toHaveValue('756.1234.5678.97');
  expect(screen.queryByText('AHV-Nummer scheint nicht gültig zu sein.')).not.toBeInTheDocument();
});

test('Speichern behält Geburtsdatum und AHV-Nummer', async () => {
  sessionInfo.set({ readOnly: false } as SessionInfo);
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  await user.type(await screen.findByDisplayValue('Muster'), 'x');
  await user.click(screen.getByRole('button', { name: 'Speichern' }));
  expect(api.updatePerson).toHaveBeenLastCalledWith(7, expect.objectContaining({
    last_name: 'Musterx', birth_date: '1980-03-05', ahv_number: '756.1234.5678.97',
  }));
});

test('Ungültige AHV-Nummer zeigt den Hinweis, Speichern bleibt möglich', async () => {
  sessionInfo.set({ readOnly: false } as SessionInfo);
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  const field = await screen.findByDisplayValue('756.1234.5678.97');
  await user.clear(field);
  await user.type(field, '756.1234.5678.98');
  expect(screen.getByText('AHV-Nummer scheint nicht gültig zu sein.')).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Speichern' }));
  expect(api.updatePerson).toHaveBeenLastCalledWith(7, expect.objectContaining({ ahv_number: '756.1234.5678.98' }));
});

test('Ungültiges Geburtsdatum verhindert das Speichern mit Fehlertext', async () => {
  sessionInfo.set({ readOnly: false } as SessionInfo);
  vi.mocked(api.updatePerson).mockClear();
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  const field = await screen.findByDisplayValue('05.03.1980');
  await user.clear(field);
  await user.type(field, '31.02.1980');
  await user.click(screen.getByRole('button', { name: 'Speichern' }));
  expect(await screen.findByText('Ungültiges Datum (TT.MM.JJJJ)')).toBeInTheDocument();
  expect(api.updatePerson).not.toHaveBeenCalled();
});

function personAppointment(id: number, year: number, name: string, date: string | null, ticks: object = {}) {
  return {
    appointment: {
      id, year, name, kind_id: null, date, time_from: null, time_to: null, all_day: false, recurring: false,
      location: null, reservation_confirmed: false, notes: null, copied_from_id: null, group_name: null, end_date: null,
    },
    kindName: id === 2 ? 'GV' : null,
    participant: {
      id: id * 10, appointment_id: id, person_id: 7, person_name: 'Petra Muster',
      invited: false, attended: false, fee_paid: false, minutes_sent: false, ...ticks,
    },
  };
}

test('Ohne Termine gibt es keinen Abschnitt „Termine“', async () => {
  render(PersonDetail, { id: 7 });
  await screen.findByRole('heading', { name: 'Teams' });
  expect(api.personAppointments).toHaveBeenCalledWith(7);
  expect(screen.queryByRole('heading', { name: 'Termine' })).not.toBeInTheDocument();
});

test('Termine stehen nach Jahr gruppiert, der Name führt zum Termin', async () => {
  vi.mocked(api.personAppointments).mockResolvedValueOnce([
    personAppointment(1, 2027, 'Vorstand', '2027-03-14', { invited: true, attended: true }),
    personAppointment(2, 2026, 'Generalversammlung', null),
    personAppointment(3, 2026, 'Protokollsitzung', '2026-01-05', { minutes_sent: true }),
  ] as never);
  const user = userEvent.setup();
  render(PersonDetail, { id: 7 });
  expect(await screen.findByRole('heading', { name: 'Termine' })).toBeInTheDocument();
  const years = screen.getAllByRole('heading', { level: 3 }).map((h) => h.textContent);
  expect(years).toEqual(['2027', '2026']);
  expect(screen.getByText('14.03.')).toBeInTheDocument();
  expect(screen.getByText('Datum offen')).toBeInTheDocument();
  expect(screen.getByText('eingeladen · anwesend')).toBeInTheDocument();
  expect(screen.getByText('nicht eingeladen')).toBeInTheDocument();
  expect(screen.getByText('Protokoll')).toBeInTheDocument();
  expect(screen.getByText('GV')).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Vorstand' }));
  expect(get(route)).toEqual({ page: 'appointments', year: 2027, id: 1 });
});
