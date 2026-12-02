import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../../lib/api', () => ({
  listDuplicates: vi.fn(async () => [[
    { id: 1, display_name: 'Hans Müller', organisations: ['Beck am Bach'], city: null },
    { id: 2, display_name: 'Hans Mueller', organisations: ['Brotkorb Probe'], city: 'Zürich' },
  ]]),
  dismissDuplicate: vi.fn(async () => undefined),
  personDetail: vi.fn(async () => new Promise(() => {})),
  sessionInfo: vi.fn(async () => null),
}));

import * as api from '../../lib/api';
import { sessionInfo } from '../../lib/session';
import Duplicates from './Duplicates.svelte';

beforeEach(() =>
  sessionInfo.set({ path: '/x', readOnly: false, heldBy: null, backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false } }),
);

test('listet gleichnamige Personen mit Betrieb und Ort', async () => {
  render(Duplicates);
  expect(await screen.findByText('Hans Müller')).toBeInTheDocument();
  expect(screen.getByText('Beck am Bach')).toBeInTheDocument();
  expect(screen.getByText('Brotkorb Probe · Zürich')).toBeInTheDocument();
});

test('Keine Doppelung merkt sich das Paar', async () => {
  const user = userEvent.setup();
  render(Duplicates);
  await user.click(await screen.findByRole('button', { name: 'Keine Doppelung' }));
  expect(api.dismissDuplicate).toHaveBeenCalledWith(1, 2);
});

test('Zusammenführen… öffnet den Dialog', async () => {
  const user = userEvent.setup();
  render(Duplicates);
  await user.click(await screen.findByRole('button', { name: 'Zusammenführen…' }));
  expect(screen.getByRole('heading', { name: 'Personen zusammenführen' })).toBeInTheDocument();
});

test('leer: Hinweis', async () => {
  vi.mocked(api.listDuplicates).mockResolvedValueOnce([]);
  render(Duplicates);
  expect(await screen.findByText('Keine gleichnamigen Personen gefunden.')).toBeInTheDocument();
});
