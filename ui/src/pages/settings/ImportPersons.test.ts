import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';
import type { PersonsPreview } from '../../lib/types';

const FIELDS = ['salutation', 'first_name', 'last_name', 'street', 'zip', 'city', 'phone', 'mobile', 'email', 'notes', 'birth_date', 'ahv_number', 'label_values', 'notes_extra', 'ignore'];

const preview: PersonsPreview = {
  headers: ['B/C', 'Name', 'Vorname', 'Ort'],
  mapping: ['label_values', 'last_name', 'first_name', 'city'],
  fields: FIELDS,
  rows: 4,
  persons: [
    { line: 2, name: 'Kasper Huber', city: 'St.Gallen', labels: [], hasExtraNotes: false },
    { line: 3, name: 'Klara Müller', city: 'Chur', labels: [], hasExtraNotes: true },
    { line: 4, name: 'Beat Meier', city: null, labels: [], hasExtraNotes: false },
  ],
  values: [
    { value: 'B', key: 'b', rows: 2 },
    { value: 'Confiserie', key: 'confiserie', rows: 1 },
  ],
  matches: [
    {
      line: 2,
      candidates: [{ id: 7, displayName: 'Kasper Huber', city: 'St.Gallen', organisations: ['Bäckerei Huber AG'], birthDate: '1987-09-18' }],
      default: { kind: 'Merge', id: 7 },
    },
    {
      line: 3,
      candidates: [
        { id: 8, displayName: 'Klara Müller', city: 'Chur', organisations: [], birthDate: null },
        { id: 9, displayName: 'Klara Müller', city: 'Bern', organisations: ['Beck AG'], birthDate: null },
      ],
      default: { kind: 'New' },
    },
  ],
  skipped: [{ line: 5, reason: 'Kein Nachname, Zeile übersprungen' }],
  report: [
    { line: 0, column: 'Firma', message: 'Spalte Firma wird nicht übernommen.' },
    { line: 4, column: 'Mail', message: 'Ungültige Mail' },
  ],
  labelOptions: [
    { id: 1, group: 'Experten', name: 'Bäckerei', display: 'Experten: Bäckerei' },
    { id: 2, group: 'Experten', name: 'Confiserie', display: 'Experten: Confiserie' },
  ],
};

const summary = {
  created: 2, merged: 1, labelName: 'Import vom 10.12.2026', groupId: 5, groupCreated: true, groupForeign: false,
  report: [{ line: 0, column: null, message: 'Label-Gruppe Importe erweitert' }], undoBackup: '/d/backups/v.sqlite',
};

vi.mock('../../lib/api', () => ({
  personsImportPreview: vi.fn(async () => preview),
  personsImportApply: vi.fn(async () => summary),
  importUndo: vi.fn(async () => undefined),
  loadGroup: vi.fn(async () => ({ labelIds: [3] })),
  exportReport: vi.fn(async () => undefined),
  sessionInfo: vi.fn(async () => null),
}));
vi.mock('../../lib/desktop', () => ({
  confirmAction: vi.fn(async () => true),
  pickSavePath: vi.fn(async () => null),
  todayStamp: () => '2026-12-10',
}));
vi.mock('../../lib/router', () => ({ navigate: vi.fn() }));

import * as api from '../../lib/api';
import * as desktop from '../../lib/desktop';
import { navigate } from '../../lib/router';
import { sessionInfo } from '../../lib/session';
import ImportPersons from './ImportPersons.svelte';

const writable = { path: '/d/v.sqlite', readOnly: false, heldBy: null, backup: { secondaryDir: null, lastSecondary: null, reminderDue: false } };

async function open(readOnly = false) {
  sessionInfo.set({ ...writable, readOnly });
  vi.mocked(api.personsImportPreview).mockClear();
  vi.mocked(api.personsImportApply).mockClear();
  vi.mocked(api.importUndo).mockClear();
  vi.mocked(desktop.confirmAction).mockClear();
  vi.mocked(navigate).mockClear();
  const user = userEvent.setup();
  render(ImportPersons, { path: '/x/experten.xlsx' });
  await screen.findByText(/3. Abgleich/);
  return user;
}

test('Abgleich nennt die Zahl und zeigt Name, Ort, Betrieb und Geburtsdatum', async () => {
  await open();
  expect(screen.getByText('3. Abgleich – 2 Personen sind schon in der Adresskartei')).toBeInTheDocument();
  expect(screen.getByText('Kasper Huber, St.Gallen (Bäckerei Huber AG), geboren 18.09.1987')).toBeInTheDocument();
  expect(screen.getByText('Klara Müller, Bern (Beck AG)')).toBeInTheDocument();
});

test('Vorgaben: eindeutiger Treffer zusammenführen, mehrere Treffer neu anlegen', async () => {
  await open();
  expect(screen.getByLabelText('Aktion für Zeile 2')).toHaveValue('7');
  expect(screen.getByLabelText('Aktion für Zeile 3')).toHaveValue('new');
});

test('Alle neu anlegen und Alle zusammenführen setzen jede Zeile', async () => {
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Alle neu anlegen' }));
  expect(screen.getByLabelText('Aktion für Zeile 2')).toHaveValue('new');
  await user.click(screen.getByRole('button', { name: 'Alle zusammenführen' }));
  expect(screen.getByLabelText('Aktion für Zeile 2')).toHaveValue('7');
  expect(screen.getByLabelText('Aktion für Zeile 3')).toHaveValue('new');
});

test('eine Person, die eine andere Zeile gewählt hat, ist gesperrt', async () => {
  const shared = { id: 7, displayName: 'Kasper Huber', city: 'St.Gallen', organisations: [], birthDate: null };
  vi.mocked(api.personsImportPreview).mockResolvedValue({
    ...preview,
    matches: [
      { line: 2, candidates: [shared], default: { kind: 'Merge', id: 7 } },
      { line: 3, candidates: [shared, { ...shared, id: 9, city: 'Bern' }], default: { kind: 'New' } },
    ],
  });
  const user = await open();
  const options = () => within(screen.getByLabelText('Aktion für Zeile 3')).getAllByRole('option') as HTMLOptionElement[];
  expect(options().map((o) => o.disabled)).toEqual([false, true, false]);
  await user.selectOptions(screen.getByLabelText('Aktion für Zeile 2'), 'new');
  expect(options().map((o) => o.disabled)).toEqual([false, false, false]);
  vi.mocked(api.personsImportPreview).mockResolvedValue(preview);
});

test('Wert-Label-Tabelle erscheint bei „Labels aus Werten“; gleichnamige Labels sind vorbelegt', async () => {
  await open();
  expect(screen.getByText('Spalte „B/C“ → Labels')).toBeInTheDocument();
  const row = screen.getByText('Confiserie', { selector: 'td' }).closest('tr') as HTMLElement;
  expect(within(row).getByText('Experten: Confiserie')).toBeInTheDocument();
  // Die Vorschau wurde mit der vorbelegten Zuordnung noch einmal geladen.
  expect(api.personsImportPreview).toHaveBeenLastCalledWith('/x/experten.xlsx', preview.mapping, { confiserie: [2] });
});

test('ein Label wählen lädt die Vorschau mit der Zuordnung neu und merkt die Entscheide', async () => {
  const user = await open();
  await user.selectOptions(screen.getByLabelText('Aktion für Zeile 3'), '9');
  const row = screen.getByText('B', { selector: 'td' }).closest('tr') as HTMLElement;
  await user.click(within(row).getByLabelText('Bäckerei'));
  expect(api.personsImportPreview).toHaveBeenLastCalledWith('/x/experten.xlsx', preview.mapping, { b: [1], confiserie: [2] });
  expect(screen.getByLabelText('Aktion für Zeile 3')).toHaveValue('9');
});

test('ohne Spalte „Labels aus Werten“ gibt es keine Tabelle', async () => {
  vi.mocked(api.personsImportPreview).mockResolvedValue({
    ...preview, mapping: ['ignore', 'last_name', 'first_name', 'city'], values: [],
  });
  await open();
  expect(screen.queryByText(/→ Labels/)).not.toBeInTheDocument();
  vi.mocked(api.personsImportPreview).mockResolvedValue(preview);
});

test('die Spaltenzuordnung bietet nur Felder des Personen-Imports; „Labels aus Werten“ nur einmal', async () => {
  const user = await open();
  const select = screen.getByLabelText('Zuordnung für Name');
  expect(within(select).getByRole('option', { name: 'Anrede' })).toBeInTheDocument();
  expect(within(select).queryByRole('option', { name: 'Firma (Betrieb)' })).not.toBeInTheDocument();
  expect(within(select).getByRole('option', { name: 'Labels aus Werten' })).toBeDisabled();
  expect(within(screen.getByLabelText('Zuordnung für B/C')).getByRole('option', { name: 'Labels aus Werten' })).toBeEnabled();
  await user.selectOptions(select, 'notes');
  expect(api.personsImportPreview).toHaveBeenLastCalledWith('/x/experten.xlsx', ['label_values', 'notes', 'first_name', 'city'], expect.anything());
});

test('Übernehmen fragt nach und sendet Zuordnung, Labels und Entscheide', async () => {
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(desktop.confirmAction).toHaveBeenCalledWith('2 Personen neu anlegen und 1 bestehende Person ergänzen?', 'Übernehmen');
  expect(api.personsImportApply).toHaveBeenCalledWith(
    '/x/experten.xlsx',
    preview.mapping,
    { confiserie: [2] },
    { 2: { kind: 'Merge', id: 7 }, 3: { kind: 'New' } },
  );
});

test('Abbrechen bei der Rückfrage speichert nichts', async () => {
  const user = await open();
  vi.mocked(desktop.confirmAction).mockResolvedValueOnce(false);
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(api.personsImportApply).not.toHaveBeenCalled();
});

test('nach dem Import: Zusammenfassung, Gruppe öffnen, Rückgängig mit Rückfrage', async () => {
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(await screen.findByText(/3 Personen: 2 neu angelegt, 1 zusammengeführt\. Gruppe ‚Import vom 10\.12\.2026‘ angelegt\./)).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Gruppe öffnen' }));
  expect(api.loadGroup).toHaveBeenCalledWith(5);
  expect(navigate).toHaveBeenCalledWith({ page: 'addresses', filter: { labelIds: [3] } });
  await user.click(screen.getByRole('button', { name: 'Rückgängig' }));
  expect(desktop.confirmAction).toHaveBeenLastCalledWith(
    'Import rückgängig machen? Die Adresskartei wird auf den Stand vor dem Import zurückgesetzt.',
    'Rückgängig machen',
  );
  expect(api.importUndo).toHaveBeenCalledWith('/d/backups/v.sqlite');
  expect(await screen.findByText('Import rückgängig gemacht.')).toBeInTheDocument();
});

test('nur lesen sperrt Übernehmen', async () => {
  await open(true);
  expect(screen.getByRole('button', { name: 'Übernehmen' })).toBeDisabled();
});

test('Hinweise zur ganzen Liste (Zeile 0) erscheinen ohne Zeilennummer, andere mit', async () => {
  const user = await open();
  await user.click(screen.getByText('Import-Bericht (2 Hinweise)'));
  const notice = screen.getByText('Spalte Firma wird nicht übernommen.').closest('tr') as HTMLElement;
  expect(within(notice).queryByText('0')).not.toBeInTheDocument();
  const entry = screen.getByText('Ungültige Mail').closest('tr') as HTMLElement;
  expect(within(entry).getByText('4')).toBeInTheDocument();
});

test('ein Fehler der Vorschau wird angezeigt', async () => {
  vi.mocked(api.personsImportPreview).mockRejectedValueOnce(new Error('Datei nicht lesbar'));
  sessionInfo.set(writable);
  render(ImportPersons, { path: '/x/kaputt.xlsx' });
  expect(await screen.findByText('Datei nicht lesbar')).toBeInTheDocument();
});

test('eine Liste ohne Personen lässt sich nicht übernehmen', async () => {
  vi.mocked(api.personsImportPreview).mockResolvedValue({ ...preview, persons: [], matches: [], values: [], mapping: ['ignore', 'ignore', 'ignore', 'ignore'] });
  sessionInfo.set(writable);
  render(ImportPersons, { path: '/x/leer.xlsx' });
  expect(await screen.findByText('Die Liste enthält keine Personen zum Hinzufügen.')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Übernehmen' })).toBeDisabled();
  vi.mocked(api.personsImportPreview).mockResolvedValue(preview);
});

test('ist Rückgängig nicht mehr möglich, verschwindet das Angebot und der Hinweis erscheint', async () => {
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  vi.mocked(api.importUndo).mockRejectedValueOnce(new Error('Ungültige Sicherung für das Rückgängigmachen.'));
  await user.click(await screen.findByRole('button', { name: 'Rückgängig' }));
  expect(await screen.findByText('Rückgängig ist nicht mehr möglich, die Datei wurde seither geändert.')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Rückgängig' })).not.toBeInTheDocument();
  expect(screen.queryByText(/Import abgeschlossen/)).not.toBeInTheDocument();
});

test('ein anderer Fehler beim Rückgängigmachen lässt das Angebot stehen', async () => {
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  vi.mocked(api.importUndo).mockRejectedValueOnce(new Error('Datei gesperrt'));
  await user.click(await screen.findByRole('button', { name: 'Rückgängig' }));
  expect(await screen.findByText('Datei gesperrt')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Rückgängig' })).toBeInTheDocument();
});
