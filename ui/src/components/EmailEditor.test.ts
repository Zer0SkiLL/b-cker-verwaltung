import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

vi.mock('../lib/api', () => ({
  addOrgEmail: vi.fn(async () => ({ id: 9, organisation_id: 1, address: 'kurse@beck.test', label: 'Kurse', sort: 2 })),
  updateOrgEmail: vi.fn(async () => ({ id: 5, organisation_id: 1, address: 'laden@beck.test', label: 'Verkauf', sort: 0 })),
  removeOrgEmail: vi.fn(async () => undefined),
  makeMainEmail: vi.fn(async () => undefined),
  sessionInfo: vi.fn(async () => null),
}));
vi.mock('../lib/desktop', () => ({ confirmAction: vi.fn(async () => true) }));

import * as api from '../lib/api';
import * as desktop from '../lib/desktop';
import EmailEditor from './EmailEditor.svelte';

const emails = [
  { id: 5, organisation_id: 1, address: 'laden@beck.test', label: 'Laden', sort: 0 },
  { id: 6, organisation_id: 1, address: 'buchhaltung@beck.test', label: null, sort: 1 },
];
const props = { organisationId: 1, emails, labels: ['Laden', 'Rechnung'], readOnly: false };

afterEach(() => vi.clearAllMocks());

test('listet die weiteren Mails mit Bezeichnung', () => {
  render(EmailEditor, props);
  expect(screen.getByText('laden@beck.test')).toBeInTheDocument();
  expect(screen.getByText('buchhaltung@beck.test')).toBeInTheDocument();
  expect(screen.getByLabelText('Bezeichnung für laden@beck.test')).toHaveValue('Laden');
});

test('weitere Mail hinzufügen', async () => {
  const user = userEvent.setup();
  render(EmailEditor, props);
  await user.click(screen.getByRole('button', { name: '+ Weitere Mail' }));
  await user.type(screen.getByLabelText('Neue Mail'), 'kurse@beck.test');
  await user.type(screen.getByLabelText('Bezeichnung der neuen Mail'), 'Kurse');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(api.addOrgEmail).toHaveBeenCalledWith(1, 'kurse@beck.test', 'Kurse');
});

test('Bezeichnung wird beim Verlassen gespeichert', async () => {
  const user = userEvent.setup();
  render(EmailEditor, props);
  const field = screen.getByLabelText('Bezeichnung für laden@beck.test');
  await user.clear(field);
  await user.type(field, 'Verkauf');
  await user.tab();
  expect(api.updateOrgEmail).toHaveBeenCalledWith(5, 'laden@beck.test', 'Verkauf');
});

test('als Hauptmail und entfernen (mit Rückfrage)', async () => {
  const user = userEvent.setup();
  render(EmailEditor, props);
  await user.click(screen.getAllByRole('button', { name: 'Als Hauptmail' })[1]);
  expect(api.makeMainEmail).toHaveBeenCalledWith(6);
  await user.click(screen.getAllByRole('button', { name: 'Entfernen' })[0]);
  expect(desktop.confirmAction).toHaveBeenCalledWith('Mail „laden@beck.test“ entfernen?', 'Entfernen');
  expect(api.removeOrgEmail).toHaveBeenCalledWith(5);
});

test('Fehler aus dem Programm wird angezeigt', async () => {
  vi.mocked(api.addOrgEmail).mockRejectedValueOnce(new Error('Diese Mail ist beim Betrieb bereits erfasst.'));
  const user = userEvent.setup();
  render(EmailEditor, props);
  await user.click(screen.getByRole('button', { name: '+ Weitere Mail' }));
  await user.type(screen.getByLabelText('Neue Mail'), 'laden@beck.test');
  await user.click(screen.getByRole('button', { name: 'Hinzufügen' }));
  expect(await screen.findByText('Diese Mail ist beim Betrieb bereits erfasst.')).toBeInTheDocument();
});

test('nur lesend: keine Knöpfe', () => {
  render(EmailEditor, { ...props, readOnly: true });
  expect(screen.queryByRole('button', { name: '+ Weitere Mail' })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Entfernen' })).not.toBeInTheDocument();
  expect(screen.getByLabelText('Bezeichnung für laden@beck.test')).toBeDisabled();
});
