import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  personDuplicates: vi.fn(async () => [{ id: 2, display_name: 'Hans Müller', organisations: ['Brotkorb Probe'], city: null }]),
  personDetail: vi.fn(async () => new Promise(() => {})),
  sessionInfo: vi.fn(async () => null),
}));

import * as api from '../lib/api';
import DuplicateHint from './DuplicateHint.svelte';

test('Hinweis auf eine gleichnamige Person mit „Zusammenführen…“', async () => {
  const user = userEvent.setup();
  render(DuplicateHint, { personId: 1, readOnly: false });
  expect(await screen.findByText('Es gibt 1 weitere Person mit gleichem Namen: Hans Müller (Brotkorb Probe).')).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Zusammenführen…' }));
  expect(screen.getByRole('heading', { name: 'Personen zusammenführen' })).toBeInTheDocument();
});

test('mehrere gleichnamige Personen', async () => {
  vi.mocked(api.personDuplicates).mockResolvedValueOnce([
    { id: 2, display_name: 'Hans Müller', organisations: ['Brotkorb Probe'], city: null },
    { id: 3, display_name: 'Hans Mueller', organisations: [], city: 'Bern' },
  ]);
  render(DuplicateHint, { personId: 1, readOnly: false });
  expect(await screen.findByText('Es gibt 2 weitere Personen mit gleichem Namen: Hans Müller (Brotkorb Probe), Hans Mueller (Bern).')).toBeInTheDocument();
  expect(screen.getAllByRole('button', { name: /zusammenführen/i })).toHaveLength(2);
});

test('keine gleichnamige Person: kein Hinweis; nur lesend: kein Knopf', async () => {
  vi.mocked(api.personDuplicates).mockResolvedValueOnce([]);
  const { container } = render(DuplicateHint, { personId: 1, readOnly: false });
  await Promise.resolve();
  expect(container.textContent?.trim()).toBe('');
  render(DuplicateHint, { personId: 1, readOnly: true });
  await screen.findByText(/weitere Person/);
  expect(screen.queryByRole('button', { name: 'Zusammenführen…' })).not.toBeInTheDocument();
});
