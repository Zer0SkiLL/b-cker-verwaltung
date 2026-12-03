import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  addTeamMember: vi.fn(async () => undefined),
  removeTeamMember: vi.fn(async () => undefined),
  sessionInfo: vi.fn(async () => null),
}));

import * as api from '../lib/api';
import TeamAssignments from './TeamAssignments.svelte';

const experts = { id: 1, name: 'Prüfungsexperten', description: null };
const assembly = { id: 2, name: 'GV-Team', description: null };
const props = { personId: 7, assigned: [{ team: experts, role: 'Leitung' }], teams: [experts, assembly], readOnly: false };

beforeEach(() => vi.clearAllMocks());

test('bietet nur Teams an, in denen die Person noch nicht ist', () => {
  render(TeamAssignments, props);
  expect(screen.getByText(/Prüfungsexperten – Leitung/)).toBeInTheDocument();
  expect(screen.getAllByRole('option').map((o) => o.textContent)).toEqual(['Team hinzufügen…', 'GV-Team']);
});

test('fügt die Person mit Rolle hinzu und leert die Felder', async () => {
  const user = userEvent.setup();
  render(TeamAssignments, props);
  expect(screen.getByRole('button', { name: 'Hinzufügen' })).toBeDisabled();
  await user.selectOptions(screen.getByLabelText('Team hinzufügen'), '2');
  await user.type(screen.getByLabelText('Rolle (optional)'), 'Kasse');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(api.addTeamMember).toHaveBeenCalledWith(2, 7, 'Kasse');
  expect(screen.getByLabelText('Team hinzufügen')).toHaveValue('');
  expect(screen.getByLabelText('Rolle (optional)')).toHaveValue('');
});

test('ohne Rolle wird null gespeichert', async () => {
  const user = userEvent.setup();
  render(TeamAssignments, props);
  await user.selectOptions(screen.getByLabelText('Team hinzufügen'), '2');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(api.addTeamMember).toHaveBeenCalledWith(2, 7, null);
});

test('entfernt die Person aus dem Team', async () => {
  const user = userEvent.setup();
  render(TeamAssignments, props);
  await user.click(screen.getByRole('button', { name: 'Aus Team Prüfungsexperten entfernen' }));
  expect(api.removeTeamMember).toHaveBeenCalledWith(1, 7);
});

test('Fehler wird gezeigt, die Auswahl bleibt', async () => {
  vi.mocked(api.addTeamMember).mockRejectedValueOnce(new Error('Datei ist gesperrt'));
  const user = userEvent.setup();
  render(TeamAssignments, props);
  await user.selectOptions(screen.getByLabelText('Team hinzufügen'), '2');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
  expect(screen.getByLabelText('Team hinzufügen')).toHaveValue('2');
});

test('nur lesend: nichts änderbar', () => {
  render(TeamAssignments, { ...props, readOnly: true });
  expect(screen.getByText(/Prüfungsexperten/)).toBeInTheDocument();
  expect(screen.queryByRole('combobox')).toBeNull();
  expect(screen.queryByRole('button')).toBeNull();
});

test('kein freies Team: keine Auswahl', () => {
  render(TeamAssignments, { ...props, assigned: [], teams: [] });
  expect(screen.getByText('In keinem Team')).toBeInTheDocument();
  expect(screen.queryByRole('combobox')).toBeNull();
});
