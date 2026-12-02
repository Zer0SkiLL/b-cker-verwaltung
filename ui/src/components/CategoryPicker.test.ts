import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  setMemberCategory: vi.fn(async () => 'Changed'),
  sessionInfo: vi.fn(async () => null),
}));

import * as api from '../lib/api';
import CategoryPicker from './CategoryPicker.svelte';

const member = { Organisation: 1 };
const categories = [
  { id: 1, kind: 'MembershipCategory' as const, name: 'Mitglied mit Geschäft' },
  { id: 4, kind: 'MembershipCategory' as const, name: 'Immobiliengesellschaft' },
];

test('zeigt die aktuelle Kategorie und ändert sie direkt', async () => {
  const user = userEvent.setup();
  const items = [{ id: 10, member, category_id: 1, joined_on: null, left_on: null }];
  render(CategoryPicker, { member, items, categories, readOnly: false });
  const select = screen.getByLabelText('Kategorie');
  expect(select).toHaveValue('1');
  await user.selectOptions(select, '4');
  expect(api.setMemberCategory).toHaveBeenCalledWith(member, 4);
});

test('ausgetreten: gesperrt mit Hinweis', () => {
  const items = [{ id: 10, member, category_id: 1, joined_on: null, left_on: '2020-01-01' }];
  render(CategoryPicker, { member, items, categories, readOnly: false });
  expect(screen.getByLabelText('Kategorie')).toBeDisabled();
  expect(screen.getByText('ausgetreten')).toBeInTheDocument();
});

test('Person über Betrieb: Hinweis statt stiller Nichtänderung', async () => {
  vi.mocked(api.setMemberCategory).mockResolvedValueOnce('Skipped');
  const user = userEvent.setup();
  render(CategoryPicker, { member: { Person: 3 }, items: [], categories, readOnly: false });
  await user.selectOptions(screen.getByLabelText('Kategorie'), '4');
  expect(await screen.findByText(/über ihren Betrieb Mitglied/)).toBeInTheDocument();
});
