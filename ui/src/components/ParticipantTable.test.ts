import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  setParticipantFlag: vi.fn(async () => ({})),
  removeParticipant: vi.fn(async () => undefined),
  sessionInfo: vi.fn(async () => null),
}));
vi.mock('../lib/desktop', () => ({ confirmAction: vi.fn(async () => true) }));
vi.mock('../lib/router', () => ({ navigate: vi.fn() }));

import * as api from '../lib/api';
import { confirmAction } from '../lib/desktop';
import { navigate } from '../lib/router';
import type { ParticipantView } from '../lib/types';
import ParticipantTable from './ParticipantTable.svelte';

function view(id: number, name: string, flags: Partial<ParticipantView['participant']> = {}, over: Partial<ParticipantView> = {}): ParticipantView {
  return {
    participant: {
      id, appointment_id: 1, person_id: id + 10, person_name: name, invited: false, attended: false,
      fee_paid: false, minutes_sent: false, ...flags,
    },
    name, email: null, compensation: null, deleted: false, ...over,
  };
}

beforeEach(() => {
  vi.mocked(api.setParticipantFlag).mockClear();
  vi.mocked(api.removeParticipant).mockClear();
  vi.mocked(confirmAction).mockReset();
  vi.mocked(confirmAction).mockResolvedValue(true);
});

test('Anwesend ist ohne Einladung gesperrt', () => {
  render(ParticipantTable, { participants: [view(1, 'Anna Muster')], readOnly: false });
  expect(screen.getByRole('checkbox', { name: 'Eingeladen: Anna Muster' })).toBeEnabled();
  expect(screen.queryByRole('checkbox', { name: /Anwesend/ })).not.toBeInTheDocument();
  expect(screen.queryByRole('checkbox', { name: /Honorar/ })).not.toBeInTheDocument();
  expect(screen.getAllByText('–')).toHaveLength(2);
});

test('Häkchen setzt das Kennzeichen sofort', async () => {
  const user = userEvent.setup();
  render(ParticipantTable, { participants: [view(1, 'Anna Muster')], readOnly: false });
  await user.click(screen.getByRole('checkbox', { name: 'Eingeladen: Anna Muster' }));
  expect(api.setParticipantFlag).toHaveBeenCalledWith(1, 'Invited', true);
});

test('Entfernen der Einladung mit Honorar fragt zuerst', async () => {
  vi.mocked(confirmAction).mockResolvedValue(false);
  const user = userEvent.setup();
  render(ParticipantTable, {
    participants: [view(1, 'Anna Muster', { invited: true, attended: true, fee_paid: true })],
    readOnly: false,
  });
  const box = screen.getByRole('checkbox', { name: 'Eingeladen: Anna Muster' });
  await user.click(box);
  expect(confirmAction).toHaveBeenCalledWith('Honorar ist als überwiesen markiert. Trotzdem entfernen?', 'Entfernen');
  expect(api.setParticipantFlag).not.toHaveBeenCalled();
  expect(box).toBeChecked();
  vi.mocked(confirmAction).mockResolvedValue(true);
  await user.click(box);
  expect(api.setParticipantFlag).toHaveBeenCalledWith(1, 'Invited', false);
});

test('Entfernen ohne Häkchen geschieht sofort', async () => {
  const user = userEvent.setup();
  render(ParticipantTable, { participants: [view(1, 'Anna Muster')], readOnly: false });
  await user.click(screen.getByRole('button', { name: 'Anna Muster entfernen' }));
  expect(confirmAction).not.toHaveBeenCalled();
  expect(api.removeParticipant).toHaveBeenCalledWith(1);
});

test('Entfernen mit Häkchen fragt zuerst', async () => {
  vi.mocked(confirmAction).mockResolvedValue(false);
  const user = userEvent.setup();
  render(ParticipantTable, { participants: [view(1, 'Anna Muster', { minutes_sent: true })], readOnly: false });
  const button = screen.getByRole('button', { name: 'Anna Muster entfernen' });
  await user.click(button);
  expect(confirmAction).toHaveBeenCalledWith('Anna Muster aus diesem Termin entfernen? Die Häkchen gehen verloren.', 'Entfernen');
  expect(api.removeParticipant).not.toHaveBeenCalled();
  vi.mocked(confirmAction).mockResolvedValue(true);
  await user.click(button);
  expect(api.removeParticipant).toHaveBeenCalledWith(1);
});

test('gelöschte Person ohne Link', async () => {
  const user = userEvent.setup();
  render(ParticipantTable, {
    participants: [
      view(1, 'Anna Muster'),
      view(2, 'Beat Beispiel', {}, { deleted: true }),
    ],
    readOnly: false,
  });
  expect(screen.getByRole('button', { name: 'Anna Muster' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Beat Beispiel' })).not.toBeInTheDocument();
  expect(screen.getByTitle('Person wurde gelöscht')).toHaveTextContent('Beat Beispiel');
  await user.click(screen.getByRole('button', { name: 'Anna Muster' }));
  expect(navigate).toHaveBeenCalledWith({ page: 'person', id: 11 });
});

test('zeigt den Honorarwert und entfernt Teilnehmer', async () => {
  const user = userEvent.setup();
  render(ParticipantTable, {
    participants: [view(1, 'Anna Muster', { invited: true, attended: true }, { compensation: 'CHF 300 / Prüfungstag' })],
    readOnly: false,
  });
  expect(screen.getByText('CHF 300 / Prüfungstag')).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Anna Muster entfernen' }));
  expect(api.removeParticipant).toHaveBeenCalledWith(1);
});

test('Fehler aus Rust wird gezeigt', async () => {
  vi.mocked(api.setParticipantFlag).mockRejectedValueOnce(new Error('Anwesend setzt eine Einladung voraus.'));
  const user = userEvent.setup();
  render(ParticipantTable, { participants: [view(1, 'Anna Muster')], readOnly: false });
  await user.click(screen.getByRole('checkbox', { name: 'Eingeladen: Anna Muster' }));
  expect(await screen.findByText('Anwesend setzt eine Einladung voraus.')).toBeInTheDocument();
});

test('nur lesend: Häkchen gesperrt, kein Entfernen', () => {
  render(ParticipantTable, { participants: [view(1, 'Anna Muster', { invited: true })], readOnly: true });
  expect(screen.getByRole('checkbox', { name: 'Eingeladen: Anna Muster' })).toBeDisabled();
  expect(screen.queryByRole('button', { name: /entfernen/ })).not.toBeInTheDocument();
});

test('nur lesend: gesperrte Zellen zeigen „–“', () => {
  render(ParticipantTable, { participants: [view(1, 'Anna Muster')], readOnly: true });
  expect(screen.queryByRole('checkbox', { name: /Anwesend/ })).not.toBeInTheDocument();
  expect(screen.getAllByText('–')).toHaveLength(2);
});

test('fehlgeschlagenes Häkchen springt zurück', async () => {
  vi.mocked(api.setParticipantFlag).mockRejectedValueOnce(new Error('Datei ist gesperrt'));
  const user = userEvent.setup();
  render(ParticipantTable, { participants: [view(1, 'Anna Muster')], readOnly: false });
  const box = screen.getByRole('checkbox', { name: 'Eingeladen: Anna Muster' });
  await user.click(box);
  expect(await screen.findByText('Datei ist gesperrt')).toBeInTheDocument();
  expect(box).not.toBeChecked();
});
