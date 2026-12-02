import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

const recipients = [
  {
    organisation_id: 1,
    name: 'Beck am Bach',
    city: null,
    options: [
      { choice: { kind: 'Main' }, email: 'info@beck.test', label: 'info@beck.test (Hauptmail)', main: true },
      { choice: { kind: 'Email', id: 5 }, email: 'r@beck.test', label: 'r@beck.test – Rechnung', main: false },
    ],
    chosen: null,
  },
];

vi.mock('../lib/api', () => ({
  searchAddresses: vi.fn(async () => ({ rows: [], emailCount: 0, missingEmail: [], joinedEmails: '', mailto: null, openRecipients: 0 })),
  filterOptions: vi.fn(async () => null),
  sessionInfo: vi.fn(async () => ({ readOnly: false })),
  saveGroup: vi.fn(async () => 12),
  listGroups: vi.fn(async () => [{ id: 4, name: 'Lehrbetriebe GV' }]),
  groupRecipients: vi.fn(async () => recipients),
  setGroupRecipients: vi.fn(async () => undefined),
}));
vi.mock('../lib/desktop', () => ({}));

import * as api from '../lib/api';
import { emptyFilter } from '../lib/filters';
import { sessionInfo } from '../lib/session';
import Addresses from './Addresses.svelte';

beforeEach(() =>
  sessionInfo.set({
    path: '/x',
    readOnly: false,
    heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  }),
);

test('geöffnete Gruppe mit offenen Betrieben: Hinweis und „Festlegen…“', async () => {
  vi.mocked(api.searchAddresses).mockResolvedValueOnce({
    rows: [], emailCount: 0, missingEmail: [], joinedEmails: '', mailto: null, openRecipients: 3,
  });
  const user = userEvent.setup();
  render(Addresses, { filter: { ...emptyFilter(), group_id: 4 } });
  expect(await screen.findByText('3 Betriebe ohne festgelegten Empfänger – Hauptmail wird verwendet')).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Festlegen…' }));
  expect(await screen.findByRole('heading', { name: 'Empfänger festlegen – Gruppe „Lehrbetriebe GV“' })).toBeInTheDocument();
  expect(api.groupRecipients).toHaveBeenCalledWith(4);
});

test('nach „Als Gruppe speichern“ erscheint der Dialog, wenn Betriebe mehrere Mails haben', async () => {
  const user = userEvent.setup();
  render(Addresses, {});
  await user.click(await screen.findByRole('button', { name: 'Als Gruppe speichern' }));
  await user.type(screen.getByPlaceholderText('Name der Gruppe'), 'GV');
  await user.click(screen.getByRole('button', { name: 'Speichern' }));
  expect(await screen.findByRole('heading', { name: 'Empfänger festlegen – Gruppe „GV“' })).toBeInTheDocument();
  expect(api.groupRecipients).toHaveBeenCalledWith(12);
});

test('nach dem Speichern ohne Betriebe mit mehreren Mails: kein Dialog', async () => {
  vi.mocked(api.groupRecipients).mockResolvedValueOnce([]);
  const user = userEvent.setup();
  render(Addresses, {});
  await user.click(await screen.findByRole('button', { name: 'Als Gruppe speichern' }));
  await user.type(screen.getByPlaceholderText('Name der Gruppe'), 'GV');
  await user.click(screen.getByRole('button', { name: 'Speichern' }));
  expect(await screen.findByText('Gruppe „GV“ gespeichert.')).toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: /Empfänger festlegen/ })).not.toBeInTheDocument();
});
