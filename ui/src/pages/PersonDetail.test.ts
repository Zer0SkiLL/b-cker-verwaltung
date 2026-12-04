import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

const person = {
  id: 7, salutation: null, first_name: 'Petra', last_name: 'Muster', street: null, zip: null, city: null,
  phone: null, mobile: null, email: null, fee_info: null, notes: null, legacy_id: null,
};
const team = { id: 2, name: 'GV-Team', description: null };
const state = vi.hoisted(() => ({ teams: [] as unknown[] }));

vi.mock('../lib/api', () => ({
  filterOptions: vi.fn(async () => ({ labelGroups: [], teams: [team], functions: [], orgTypes: [], categories: [], cantonal: [] })),
  listOrganisations: vi.fn(async () => []),
  personDetail: vi.fn(async () => ({ person: { ...person }, organisations: [], memberships: [], labels: [], teams: state.teams })),
  addTeamMember: vi.fn(async () => { state.teams = [{ team, role: null }]; }),
  personDuplicates: vi.fn(async () => []),
  personAppointmentCount: vi.fn(async () => 0),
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
