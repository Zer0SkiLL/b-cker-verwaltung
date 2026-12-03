import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  listTeams: vi.fn(async () => []),
  listPeople: vi.fn(async () => []),
  teamMembers: vi.fn(async () => []),
  addTeamMember: vi.fn(async () => undefined),
  createTeam: vi.fn(async () => {
    throw new Error('Name ist bereits vergeben');
  }),
  sessionInfo: vi.fn(async () => ({
    path: '/x', readOnly: false, heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  })),
}));
vi.mock('../lib/desktop', () => ({ confirmAction: vi.fn(async () => true) }));

import * as api from '../lib/api';
import { sessionInfo } from '../lib/session';
import type { SessionInfo } from '../lib/types';
import Teams from './Teams.svelte';

test('fehlgeschlagenes Anlegen behält die Eingabe', async () => {
  sessionInfo.set({
    path: '/x', readOnly: false, heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  });
  const user = userEvent.setup();
  render(Teams);
  const input = screen.getByPlaceholderText('Neues Team');
  await user.type(input, 'Vorstand');
  await user.click(screen.getByRole('button', { name: 'Anlegen' }));
  expect(await screen.findByText('Name ist bereits vergeben')).toBeInTheDocument();
  expect(input).toHaveValue('Vorstand');
});

test('ohne Teams erklärt ein Hinweis den Zweck', async () => {
  render(Teams);
  expect(await screen.findByText(/Noch keine Teams\. Teams fassen Personen für eine Aufgabe zusammen/)).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Mehr zu Teams' })).toBeInTheDocument();
});

describe('von einer Person aus geöffnet', () => {
  const info = {
    path: '/x', readOnly: false, heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  } as unknown as SessionInfo;
  const experts = { id: 1, name: 'Prüfungsexperten', description: null };
  const assembly = { id: 2, name: 'GV-Team', description: null };
  const petra = { id: 7, name: 'Muster Petra' };

  beforeEach(() => {
    sessionInfo.set(info);
    vi.mocked(api.addTeamMember).mockClear();
    vi.mocked(api.listPeople).mockResolvedValue([petra]);
    vi.mocked(api.listTeams).mockResolvedValue([{ team: experts, memberCount: 0 }]);
    vi.mocked(api.teamMembers).mockResolvedValue([]);
  });

  test('neues Team anlegen nimmt die Person direkt auf', async () => {
    vi.mocked(api.createTeam).mockResolvedValueOnce(assembly);
    const user = userEvent.setup();
    render(Teams, { personId: 7 });
    expect(await screen.findByText(/Muster Petra einem Team zuordnen/)).toBeInTheDocument();
    await user.type(screen.getByPlaceholderText('Neues Team'), 'GV-Team');
    await user.click(screen.getByRole('button', { name: 'Anlegen und Person hinzufügen' }));
    await vi.waitFor(() => expect(api.addTeamMember).toHaveBeenCalledWith(2, 7, null));
    expect(screen.getByPlaceholderText('Neues Team')).toHaveValue('');
  });

  test('bestehendes Team: die Person ist vorausgewählt', async () => {
    const user = userEvent.setup();
    render(Teams, { personId: 7 });
    await user.click(await screen.findByRole('button', { name: /Prüfungsexperten/ }));
    await vi.waitFor(() => expect(screen.getByLabelText('Person hinzufügen')).toHaveValue('Muster Petra'));
    await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
    expect(api.addTeamMember).toHaveBeenCalledWith(1, 7, null);
  });

  test('schon im Team: nicht vorausgewählt', async () => {
    vi.mocked(api.teamMembers).mockResolvedValue([{ personId: 7, name: 'Muster Petra', role: null }]);
    const user = userEvent.setup();
    render(Teams, { personId: 7 });
    await user.click(await screen.findByRole('button', { name: /Prüfungsexperten/ }));
    expect(await screen.findByLabelText('Rolle von Muster Petra')).toBeInTheDocument();
    expect(screen.getByLabelText('Person hinzufügen')).toHaveValue('');
  });

  test('Person lässt sich nicht aufnehmen: Fehler sichtbar, Team bleibt ausgewählt', async () => {
    vi.mocked(api.createTeam).mockResolvedValueOnce(assembly);
    vi.mocked(api.addTeamMember).mockRejectedValueOnce(new Error('Datei ist gesperrt'));
    vi.mocked(api.listTeams).mockResolvedValue([{ team: assembly, memberCount: 0 }]);
    const user = userEvent.setup();
    render(Teams, { personId: 7 });
    await user.type(screen.getByPlaceholderText('Neues Team'), 'GV-Team');
    await user.click(screen.getByRole('button', { name: 'Anlegen und Person hinzufügen' }));
    expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
    expect(await screen.findByRole('heading', { name: 'GV-Team' })).toBeInTheDocument();
    await vi.waitFor(() => expect(screen.getByLabelText('Person hinzufügen')).toHaveValue('Muster Petra'));
  });

  test('ohne Teams: nur der Vorschlag, keine widersprüchlichen Hinweise', async () => {
    vi.mocked(api.listTeams).mockResolvedValue([]);
    render(Teams, { personId: 7 });
    expect(await screen.findByText(/Legen Sie links ein neues Team an/)).toBeInTheDocument();
    expect(screen.queryByText(/Noch keine Teams/)).toBeNull();
    expect(screen.queryByText('Team links auswählen.')).toBeNull();
  });

  test('nur lesend: kein Vorschlag', async () => {
    sessionInfo.set({ ...info, readOnly: true });
    render(Teams, { personId: 7 });
    expect(await screen.findByRole('button', { name: /Prüfungsexperten/ })).toBeInTheDocument();
    expect(screen.queryByText(/einem Team zuordnen/)).toBeNull();
  });
});
