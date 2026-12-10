import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { get } from 'svelte/store';
import { vi } from 'vitest';

const person = (id: number, over: Record<string, unknown>) => ({
  id, salutation: null, first_name: 'Hans', last_name: 'Müller', street: null, zip: null, city: null,
  phone: null, mobile: null, email: null, compensation: null, notes: null, birth_date: null, ahv_number: null, ...over,
});
const view = (org: string) => ({
  affiliation: { id: 1, person_id: 1, organisation_id: 1, function_id: 1, valid_from: null, valid_to: null },
  personName: 'Hans Müller', organisationName: org, functionName: 'Inhaber', current: true,
});
const details: Record<number, unknown> = {
  1: { person: person(1, { salutation: 'Herr', email: 'hans@beck.test', birth_date: '1980-03-05' }), organisations: [view('Beck am Bach')], memberships: [], labels: [], teams: [] },
  2: { person: person(2, { mobile: '079 000 00 00', email: 'h@brot.test', ahv_number: '756.1234.5678.97' }), organisations: [view('Brotkorb Probe')], memberships: [], labels: [], teams: [] },
};

vi.mock('../lib/api', () => ({
  personDetail: vi.fn(async (id: number) => details[id]),
  mergePersons: vi.fn(async () => details[1]),
  sessionInfo: vi.fn(async () => null),
}));

import * as api from '../lib/api';
import { resetRouter, route } from '../lib/router';
import MergeDialog from './MergeDialog.svelte';

afterEach(() => vi.clearAllMocks());

test('zeigt beide Personen mit Betrieb und die Unterschiede', async () => {
  render(MergeDialog, { keep: 1, remove: 2, onclose: vi.fn() });
  expect(await screen.findByRole('columnheader', { name: 'Hans Müller (Beck am Bach)' })).toBeInTheDocument();
  expect(screen.getByRole('columnheader', { name: 'Hans Müller (Brotkorb Probe)' })).toBeInTheDocument();
  expect(screen.getByLabelText('Anrede: Herr')).toBeChecked();
  expect(screen.getByLabelText('Mobiltelefon: 079 000 00 00')).toBeChecked();
  expect(screen.getByText('Beck am Bach + Brotkorb Probe')).toBeInTheDocument();
  expect(screen.getByText('Vorher wird eine Sicherung erstellt.')).toBeInTheDocument();
});

test('Zusammenführen mit gewählten Werten, danach zur verbleibenden Person', async () => {
  resetRouter();
  const onclose = vi.fn();
  const user = userEvent.setup();
  render(MergeDialog, { keep: 1, remove: 2, onclose });
  await user.click(await screen.findByLabelText('Mail: h@brot.test'));
  await user.click(screen.getByRole('button', { name: 'Zusammenführen' }));
  expect(api.mergePersons).toHaveBeenCalledWith(1, 2, expect.objectContaining({
    salutation: 'Herr', mobile: '079 000 00 00', email: 'h@brot.test',
  }));
  expect(onclose).toHaveBeenCalled();
  expect(get(route)).toEqual({ page: 'person', id: 1 });
});

test('Geburtsdatum und AHV-Nummer werden angezeigt und an die verbleibende Person übergeben', async () => {
  const user = userEvent.setup();
  render(MergeDialog, { keep: 1, remove: 2, onclose: vi.fn() });
  expect(await screen.findByLabelText('Geburtsdatum: 05.03.1980')).toBeChecked();
  expect(screen.getByLabelText('AHV-Nummer: 756.1234.5678.97')).toBeChecked();
  await user.click(screen.getByRole('button', { name: 'Zusammenführen' }));
  expect(api.mergePersons).toHaveBeenCalledWith(1, 2, expect.objectContaining({
    birth_date: '1980-03-05', ahv_number: '756.1234.5678.97',
  }));
});

test('Abbrechen schliesst ohne Änderung', async () => {
  const onclose = vi.fn();
  const user = userEvent.setup();
  render(MergeDialog, { keep: 1, remove: 2, onclose });
  await user.click(await screen.findByRole('button', { name: 'Abbrechen' }));
  expect(api.mergePersons).not.toHaveBeenCalled();
  expect(onclose).toHaveBeenCalled();
});
