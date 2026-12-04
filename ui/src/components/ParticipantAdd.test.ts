import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  listPeople: vi.fn(async () => [{ id: 5, name: 'Anna Muster' }]),
  listTeams: vi.fn(async () => [{ team: { id: 3, name: 'GV-Team', description: null }, memberCount: 3 }]),
  listGroups: vi.fn(async () => [{ id: 8, name: 'Vorstand' }]),
  addParticipants: vi.fn(async () => ({ added: 2, already: 1, skippedOrganisations: 0 })),
  sessionInfo: vi.fn(async () => null),
}));

import * as api from '../lib/api';
import ParticipantAdd from './ParticipantAdd.svelte';

beforeEach(() => vi.mocked(api.addParticipants).mockClear());

async function pick(user: ReturnType<typeof userEvent.setup>, label: string) {
  await user.click(await screen.findByPlaceholderText('Person, Team oder Gruppe hinzufügen…'));
  await user.click(await screen.findByRole('option', { name: label }));
}

test('bietet Personen, Teams und Gruppen in Abschnitten an', async () => {
  const user = userEvent.setup();
  render(ParticipantAdd, { appointmentId: 1 });
  await user.click(await screen.findByPlaceholderText('Person, Team oder Gruppe hinzufügen…'));
  expect(screen.getAllByRole('option').map((o) => o.textContent?.trim())).toEqual([
    'Anna Muster', 'Team: GV-Team', 'Gruppe: Vorstand',
  ]);
  for (const heading of ['Personen', 'Teams', 'Gruppen']) expect(screen.getByText(heading)).toBeInTheDocument();
});

test('Team hinzufügen meldet Ergebnis', async () => {
  const user = userEvent.setup();
  render(ParticipantAdd, { appointmentId: 1 });
  expect(await screen.findByRole('button', { name: 'Hinzufügen' })).toBeDisabled();
  await pick(user, 'Team: GV-Team');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(api.addParticipants).toHaveBeenCalledWith(1, { kind: 'Team', id: 3 });
  expect(await screen.findByText('2 hinzugefügt, 1 waren schon dabei')).toBeInTheDocument();
});

test('Person wird mit ihrer Nummer hinzugefügt', async () => {
  const user = userEvent.setup();
  render(ParticipantAdd, { appointmentId: 1 });
  await pick(user, 'Anna Muster');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(api.addParticipants).toHaveBeenCalledWith(1, { kind: 'Person', id: 5 });
});

test('Gruppe meldet übersprungene Betriebe', async () => {
  vi.mocked(api.addParticipants).mockResolvedValueOnce({ added: 7, already: 0, skippedOrganisations: 3 });
  const user = userEvent.setup();
  render(ParticipantAdd, { appointmentId: 1 });
  await pick(user, 'Gruppe: Vorstand');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(api.addParticipants).toHaveBeenCalledWith(1, { kind: 'Group', id: 8 });
  expect(await screen.findByText('7 hinzugefügt, 3 Betriebe ohne Person übersprungen')).toBeInTheDocument();
});

test('Fehler wird gezeigt', async () => {
  vi.mocked(api.addParticipants).mockRejectedValueOnce(new Error('Datei ist gesperrt'));
  const user = userEvent.setup();
  render(ParticipantAdd, { appointmentId: 1 });
  await pick(user, 'Team: GV-Team');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
});
