import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';
import type { OrgRecipients } from '../lib/types';

const list: OrgRecipients[] = [
  {
    organisation_id: 1,
    name: 'Beck am Bach',
    city: 'Chur',
    options: [
      { choice: { kind: 'Main' }, email: 'info@beck.test', label: 'info@beck.test (Hauptmail)', main: true },
      { choice: { kind: 'Email', id: 5 }, email: 'rechnung@beck.test', label: 'rechnung@beck.test – Rechnung', main: false },
      { choice: { kind: 'Person', id: 7 }, email: 'hans@beck.test', label: 'Hans Müller – Inhaber – hans@beck.test', main: false },
    ],
    chosen: null,
  },
];

vi.mock('../lib/api', () => ({
  groupRecipients: vi.fn(async () => list),
  setGroupRecipients: vi.fn(async () => undefined),
  sessionInfo: vi.fn(async () => null),
}));

import * as api from '../lib/api';
import RecipientsDialog from './RecipientsDialog.svelte';

afterEach(() => vi.clearAllMocks());

test('zeigt Titel, Text und die Möglichkeiten', async () => {
  render(RecipientsDialog, { groupId: 3, groupName: 'Lehrbetriebe GV', onclose: vi.fn() });
  expect(screen.getByRole('heading', { name: 'Empfänger festlegen – Gruppe „Lehrbetriebe GV“' })).toBeInTheDocument();
  expect(await screen.findByText('1 Betrieb hat mehrere Mails oder Personen. Wer soll die Mails dieser Gruppe erhalten?')).toBeInTheDocument();
  expect(screen.getByText('Beck am Bach · Chur')).toBeInTheDocument();
  expect(screen.getByLabelText('info@beck.test (Hauptmail)')).toBeChecked();
  expect(screen.getByLabelText('Hans Müller – Inhaber – hans@beck.test')).not.toBeChecked();
  expect(api.groupRecipients).toHaveBeenCalledWith(3);
});

test('Auswahl übernehmen speichert und schliesst', async () => {
  const onclose = vi.fn();
  const user = userEvent.setup();
  render(RecipientsDialog, { groupId: 3, groupName: 'GV', onclose });
  await user.click(await screen.findByLabelText('rechnung@beck.test – Rechnung'));
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(api.setGroupRecipients).toHaveBeenCalledWith(3, [{ organisationId: 1, choice: { kind: 'Email', id: 5 } }]);
  expect(onclose).toHaveBeenCalled();
});

test('andere Mail eingeben', async () => {
  const user = userEvent.setup();
  render(RecipientsDialog, { groupId: 3, groupName: 'GV', onclose: vi.fn() });
  await user.type(await screen.findByLabelText('Andere Mail für Beck am Bach'), 'kurse@beck.test');
  await user.type(screen.getByLabelText('Bezeichnung der anderen Mail für Beck am Bach'), 'Kurse');
  expect(screen.getByLabelText('Andere Mail:')).toBeChecked();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(api.setGroupRecipients).toHaveBeenCalledWith(3, [
    { organisationId: 1, choice: { kind: 'New', address: 'kurse@beck.test', label: 'Kurse' } },
  ]);
});

test('Später schliesst ohne zu speichern', async () => {
  const onclose = vi.fn();
  const user = userEvent.setup();
  render(RecipientsDialog, { groupId: 3, groupName: 'GV', onclose });
  await screen.findByText(/hat mehrere Mails/);
  await user.click(screen.getByRole('button', { name: 'Später' }));
  expect(api.setGroupRecipients).not.toHaveBeenCalled();
  expect(onclose).toHaveBeenCalled();
});

test('ohne Betriebe mit mehreren Möglichkeiten: nur Hinweis', async () => {
  vi.mocked(api.groupRecipients).mockResolvedValueOnce([]);
  render(RecipientsDialog, { groupId: 3, groupName: 'GV', onclose: vi.fn() });
  expect(await screen.findByText('Alle Betriebe dieser Gruppe haben nur eine Mail. Es gibt nichts festzulegen.')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Schliessen' })).toBeInTheDocument();
});

test('andere Mail ohne @: Hinweis, Fenster bleibt offen', async () => {
  const onclose = vi.fn();
  const user = userEvent.setup();
  render(RecipientsDialog, { groupId: 3, groupName: 'GV', onclose });
  await user.type(await screen.findByLabelText('Andere Mail für Beck am Bach'), 'kurse');
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(screen.getByText('Bitte eine gültige Mailadresse eingeben: Beck am Bach')).toBeInTheDocument();
  expect(api.setGroupRecipients).not.toHaveBeenCalled();
  expect(onclose).not.toHaveBeenCalled();
});

test('gleichnamige Personen mit gleicher Beschriftung stören die Liste nicht', async () => {
  const same = { ...list[0], options: [
    list[0].options[0],
    { choice: { kind: 'Person' as const, id: 8 }, email: 'h@x.test', label: 'Hans Müller – Inhaber – h@x.test', main: false },
    { choice: { kind: 'Person' as const, id: 9 }, email: 'h@x.test', label: 'Hans Müller – Inhaber – h@x.test', main: false },
  ] };
  vi.mocked(api.groupRecipients).mockResolvedValueOnce([same]);
  render(RecipientsDialog, { groupId: 3, groupName: 'GV', onclose: vi.fn() });
  expect(await screen.findAllByLabelText('Hans Müller – Inhaber – h@x.test')).toHaveLength(2);
});
