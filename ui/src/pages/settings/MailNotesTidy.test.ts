import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../../lib/api', () => ({
  mailNotesCandidates: vi.fn(async () => 4),
  moveMailsFromNotes: vi.fn(async () => 6),
  sessionInfo: vi.fn(async () => null),
}));
vi.mock('../../lib/desktop', () => ({ confirmAction: vi.fn(async () => true) }));

import * as api from '../../lib/api';
import * as desktop from '../../lib/desktop';
import { sessionInfo } from '../../lib/session';
import MailNotesTidy from './MailNotesTidy.svelte';

beforeEach(() =>
  sessionInfo.set({ path: '/x', readOnly: false, heldBy: null, backup: { secondaryDir: '/s', lastSecondary: null, reminderDue: false } }),
);

test('übernimmt weitere Mails aus den Bemerkungen nach Rückfrage', async () => {
  const user = userEvent.setup();
  render(MailNotesTidy);
  await user.click(await screen.findByRole('button', { name: 'Weitere Mails aus Bemerkungen übernehmen' }));
  expect(desktop.confirmAction).toHaveBeenCalledWith(
    'Bei 4 Betrieben stehen weitere Mails in den Bemerkungen. In die Mailliste übernehmen?',
    'Übernehmen',
  );
  expect(api.moveMailsFromNotes).toHaveBeenCalled();
  expect(await screen.findByText('6 Mails übernommen.')).toBeInTheDocument();
});

test('ohne Kandidaten unsichtbar', async () => {
  vi.mocked(api.mailNotesCandidates).mockResolvedValueOnce(0);
  const { container } = render(MailNotesTidy);
  await Promise.resolve();
  await Promise.resolve();
  expect(container.querySelector('button')).toBeNull();
});
