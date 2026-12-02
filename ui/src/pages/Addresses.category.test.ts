import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

const row = (id: number, display_name: string) => ({
  kind: 'Organisation', id, display_name, organisation: null, street: null, zip: null,
  city: null, cantonal: null, po_box: null, email: null, phone: null, mobile: null,
});

vi.mock('../lib/api', () => ({
  searchAddresses: vi.fn(async () => ({
    rows: [row(1, 'A AG'), row(2, 'B AG')], emailCount: 0, missingEmail: [], joinedEmails: '', mailto: null,
  })),
  filterOptions: vi.fn(async () => ({
    labelGroups: [], teams: [], functions: [], orgTypes: [], cantonal: [],
    categories: [{ id: 4, kind: 'MembershipCategory', name: 'Immobiliengesellschaft' }],
  })),
  changeCategory: vi.fn(async () => ({ changed: 1, created: 1, skipped: 0 })),
  sessionInfo: vi.fn(async () => null),
}));
vi.mock('../lib/desktop', () => ({ confirmAction: vi.fn(async () => true) }));

import * as api from '../lib/api';
import * as desktop from '../lib/desktop';
import { sessionInfo } from '../lib/session';
import Addresses from './Addresses.svelte';

test('Kategorie ändern für die ganze Liste, nach Rückfrage', async () => {
  sessionInfo.set({
    path: '/x',
    readOnly: false,
    heldBy: null,
    backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false },
  });
  const user = userEvent.setup();
  render(Addresses, {});
  await user.click(await screen.findByRole('button', { name: 'Kategorie ändern…' }));
  await user.selectOptions(screen.getByLabelText('Neue Kategorie'), '4');
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(desktop.confirmAction).toHaveBeenCalledWith('Kategorie von 2 Einträgen auf „Immobiliengesellschaft“ setzen?');
  expect(api.changeCategory).toHaveBeenCalledWith(expect.objectContaining({ text: null }), 4);
  expect(await screen.findByText('Kategorie: 1 geändert, 1 neu, 0 übersprungen')).toBeInTheDocument();
});
