import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';
import type { ImportPreview, PersonsPreview } from '../../lib/types';

const ALL_FIELDS = ['company', 'last_name', 'first_name', 'city', 'salutation', 'birth_date', 'ahv_number', 'label_values', 'notes_extra', 'ignore'];

const preview: ImportPreview = {
  headers: ['Firma', 'Name'], mapping: ['company', 'last_name'], fields: ALL_FIELDS,
  rows: 4, merged: 1, persons: 2,
  organisations: [
    { lines: [2, 3], name: 'Beck AG', city: 'Bern', category: 'Kein Mitglied', labels: [], notes: [],
      persons: [
        { line: 2, name: 'Anna Keller', function: 'Kontaktperson', labels: [], notes: [] },
        { line: 3, name: 'Beat Huber', function: 'Kontaktperson', labels: [], notes: ['Mail: Abweichend'] },
      ] },
    { lines: [5], name: 'Ruhig GmbH', city: null, category: null, labels: [], notes: [], persons: [] },
  ],
  individuals: [{ person: { line: 4, name: 'Hans Einzeln', function: 'Einzelmitglied', labels: ['Mandat: Präsident'], notes: [] }, city: null, category: 'Ehrenmitglied' }],
  skipped: [],
  newEntries: { categories: ['Ehrenmitglied'], cantonal: [], functions: ['Kontaktperson'], labels: ['Mandat: Präsident'] },
  reconcileError: null, report: [{ line: 3, column: 'Mail', message: 'Abweichend' }], databaseEmpty: true,
};

const personsPreview: PersonsPreview = {
  headers: ['Name'], mapping: ['last_name'], fields: ['last_name', 'ignore'], rows: 1,
  persons: [{ line: 2, name: 'Anna Keller', city: null, labels: [], hasExtraNotes: false }],
  values: [], matches: [], skipped: [], report: [], labelOptions: [],
};

vi.mock('../../lib/api', () => ({
  importDatabaseEmpty: vi.fn(async () => true),
  importPreview: vi.fn(async () => preview),
  importApply: vi.fn(async () => ({ organisations: 2, persons: 2, individuals: 1, report: [], undoBackup: '/d/backups/v.sqlite', sameNamePersons: 0 })),
  importUndo: vi.fn(async () => undefined),
  exportImportPreview: vi.fn(async () => undefined),
  exportReport: vi.fn(async () => undefined),
  personsImportPreview: vi.fn(async () => personsPreview),
  personsImportApply: vi.fn(async () => ({ created: 1, merged: 0, labelName: 'Import vom 10.12.2026', groupId: 5, groupCreated: true, groupForeign: false, report: [], undoBackup: '/d/backups/p.sqlite' })),
  loadGroup: vi.fn(async () => ({})),
  sessionInfo: vi.fn(async () => null),
}));
vi.mock('../../lib/desktop', () => ({
  pickFile: vi.fn(async () => '/x/liste.xlsx'),
  pickSavePath: vi.fn(async () => '/x/vorschau.xlsx'),
  confirmAction: vi.fn(async () => true),
  todayStamp: () => '2026-11-25',
}));

import * as api from '../../lib/api';
import * as desktop from '../../lib/desktop';
import { sessionInfo } from '../../lib/session';
import ImportWizard from './ImportWizard.svelte';

const writable = { path: '/d/v.sqlite', readOnly: false, heldBy: null, backup: { secondaryDir: null, lastSecondary: null, reminderDue: false } };

async function open() {
  sessionInfo.set(writable);
  vi.mocked(api.importApply).mockClear();
  vi.mocked(desktop.confirmAction).mockClear();
  const user = userEvent.setup();
  render(ImportWizard);
  await user.click(screen.getByRole('button', { name: '1. Excel-Datei wählen…' }));
  await screen.findByText(/4 Zeilen →/);
  return user;
}

test('Zusammenfassung, neue Einträge und gegliederte Vorschau', async () => {
  await open();
  expect(screen.getByText('4 Zeilen → 2 Betriebe (davon 1 aus mehreren Zeilen zusammengefasst), 2 Personen, 1 Einzelmitglied, 0 Zeilen übersprungen')).toBeInTheDocument();
  expect(screen.getByText('Mitgliederkategorien: Ehrenmitglied')).toBeInTheDocument();
  expect(screen.getByText('Beck AG')).toBeInTheDocument();
  expect(screen.getByText('Anna Keller')).toBeInTheDocument();
  expect(screen.getByText('Hans Einzeln')).toBeInTheDocument();
});

test('Filter „Nur mit Hinweisen“ blendet Betriebe ohne Hinweise aus', async () => {
  const user = await open();
  expect(screen.getByText('Ruhig GmbH')).toBeInTheDocument();
  await user.click(screen.getByLabelText('Nur mit Hinweisen'));
  expect(screen.queryByText('Ruhig GmbH')).not.toBeInTheDocument();
  expect(screen.getByText('Beck AG')).toBeInTheDocument();
});

test('Übernehmen fragt mit den Zahlen nach; Abbrechen speichert nichts', async () => {
  const user = await open();
  vi.mocked(desktop.confirmAction).mockResolvedValueOnce(false);
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(desktop.confirmAction).toHaveBeenCalledWith('2 Betriebe, 2 Personen und 1 Einzelmitglied anlegen?', 'Übernehmen');
  expect(api.importApply).not.toHaveBeenCalled();
});

test('nach dem Import lässt er sich rückgängig machen', async () => {
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  await user.click(await screen.findByRole('button', { name: 'Import rückgängig machen' }));
  expect(api.importUndo).toHaveBeenCalledWith('/d/backups/v.sqlite');
  expect(await screen.findByText('Import rückgängig gemacht.')).toBeInTheDocument();
});

test('Vorschau als Excel speichern', async () => {
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Vorschau als Excel speichern…' }));
  expect(api.exportImportPreview).toHaveBeenCalledWith('/x/liste.xlsx', ['company', 'last_name'], '/x/vorschau.xlsx');
});

test('geht der Zeilenabgleich nicht auf, ist Übernehmen gesperrt', async () => {
  vi.mocked(api.importPreview).mockResolvedValueOnce({ ...preview, reconcileError: 'Der Abgleich der Zeilen geht nicht auf – bitte Problem melden' });
  await open();
  expect(screen.getByText('Der Abgleich der Zeilen geht nicht auf – bitte Problem melden')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Übernehmen' })).toBeDisabled();
});

test('Spaltenzuordnung ist eingeklappt und nennt die Zahlen', async () => {
  await open();
  const toggle = screen.getByText('2. Spalten zuordnen – 2 Spalten, alle werden übernommen');
  const details = toggle.closest('details');
  expect(details).not.toBeNull();
  expect(details?.open).toBe(false);
});

test('Übernehmen steht vor der langen Vorschau', async () => {
  await open();
  const button = screen.getByRole('button', { name: 'Übernehmen' });
  const table = screen.getByText('Betrieb / Person');
  expect(button.compareDocumentPosition(table) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

test('Import-Bericht ist eingeklappt', async () => {
  await open();
  const details = screen.getByText('Import-Bericht (1 Hinweis)').closest('details');
  expect(details?.open).toBe(false);
});

test('nach dem Import: Hinweis auf gleichnamige Personen', async () => {
  vi.mocked(api.importApply).mockResolvedValueOnce({
    organisations: 2, persons: 2, individuals: 1, report: [], undoBackup: '/d/backups/v.sqlite', sameNamePersons: 4,
  });
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(await screen.findByText('4 gleichnamige Personen gefunden – prüfen unter Einstellungen › Doppelte Personen.')).toBeInTheDocument();
});

test('„Neue Datei füllen“ ist vorgewählt und bietet die Felder des Personen-Imports nicht an', async () => {
  await open();
  expect(screen.getByRole('radio', { name: /Neue Datei füllen/ })).toBeChecked();
  expect(screen.getByRole('radio', { name: /Neue Datei füllen/ })).toBeEnabled();
  const select = screen.getByLabelText('Zuordnung für Name');
  expect(within(select).getByRole('option', { name: 'Nachname' })).toBeInTheDocument();
  for (const name of ['Anrede', 'Geburtsdatum', 'AHV-Nummer', 'Labels aus Werten', 'In Bemerkungen']) {
    expect(within(select).queryByRole('option', { name })).not.toBeInTheDocument();
  }
});

test('ein Betriebsfeld der Personen-Felder in der Zuordnung wird als „nicht übernehmen“ gezeigt', async () => {
  vi.mocked(api.importPreview).mockResolvedValueOnce({ ...preview, mapping: ['company', 'salutation'] });
  await open();
  expect(screen.getByLabelText('Zuordnung für Name')).toHaveValue('ignore');
  expect(screen.getByText('2. Spalten zuordnen – 2 Spalten, 1 wird nicht übernommen')).toBeInTheDocument();
});

test('ist die Datei nicht leer, ist „Personen hinzufügen“ vorgewählt und „Neue Datei füllen“ gesperrt', async () => {
  vi.mocked(api.importPreview).mockResolvedValueOnce({ ...preview, databaseEmpty: false });
  sessionInfo.set(writable);
  const user = userEvent.setup();
  render(ImportWizard);
  await user.click(screen.getByRole('button', { name: '1. Excel-Datei wählen…' }));
  expect(await screen.findByText('Anna Keller')).toBeInTheDocument();
  expect(screen.getByRole('radio', { name: /Personen hinzufügen/ })).toBeChecked();
  expect(screen.getByRole('radio', { name: /Neue Datei füllen/ })).toBeDisabled();
  expect(screen.getByText('Diese Datei enthält schon Adressen. „Neue Datei füllen“ geht nur in eine leere Datei.')).toBeInTheDocument();
  expect(api.personsImportPreview).toHaveBeenCalledWith('/x/liste.xlsx', null, {});
});

test('enthält die Datei schon Adressen, ist „Neue Datei füllen“ schon vor der Dateiwahl gesperrt', async () => {
  vi.mocked(api.importDatabaseEmpty).mockResolvedValueOnce(false);
  sessionInfo.set(writable);
  render(ImportWizard);
  await vi.waitFor(() => expect(screen.getByRole('radio', { name: /Neue Datei füllen/ })).toBeDisabled());
  expect(screen.getByRole('radio', { name: /Personen hinzufügen/ })).toBeChecked();
  expect(screen.getByText('Diese Datei enthält schon Adressen. „Neue Datei füllen“ geht nur in eine leere Datei.')).toBeInTheDocument();
});

test('nach dem Import bleibt die Zusammenfassung, „Neue Datei füllen“ ist gesperrt, nach Rückgängig wieder frei', async () => {
  const user = await open();
  vi.mocked(api.importDatabaseEmpty).mockResolvedValueOnce(false);
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  expect(await screen.findByText('Import abgeschlossen:')).toBeInTheDocument();
  await vi.waitFor(() => expect(screen.getByRole('radio', { name: /Neue Datei füllen/ })).toBeDisabled());
  vi.mocked(api.importDatabaseEmpty).mockResolvedValueOnce(true);
  await user.click(screen.getByRole('button', { name: 'Import rückgängig machen' }));
  await vi.waitFor(() => expect(screen.getByRole('radio', { name: /Neue Datei füllen/ })).toBeEnabled());
});

test('in einer leeren Datei lässt sich die Betriebsart wählen', async () => {
  const user = await open();
  await user.click(screen.getByRole('radio', { name: /Personen hinzufügen/ }));
  expect(await screen.findByText('Anna Keller')).toBeInTheDocument();
  expect(screen.queryByText('Betrieb / Person')).not.toBeInTheDocument();
  await user.click(screen.getByRole('radio', { name: /Neue Datei füllen/ }));
  expect(await screen.findByText('Betrieb / Person')).toBeInTheDocument();
});

async function openPersonsMode() {
  vi.mocked(api.importPreview).mockResolvedValue({ ...preview, databaseEmpty: false });
  vi.mocked(api.personsImportPreview).mockClear();
  vi.mocked(api.importUndo).mockClear();
  sessionInfo.set(writable);
  const user = userEvent.setup();
  render(ImportWizard);
  await user.click(screen.getByRole('button', { name: '1. Excel-Datei wählen…' }));
  expect(await screen.findByText('Anna Keller')).toBeInTheDocument();
  return user;
}

test('dieselbe Datei noch einmal wählen lädt die Vorschau der Personen neu', async () => {
  const user = await openPersonsMode();
  expect(api.personsImportPreview).toHaveBeenCalledTimes(1);
  await user.click(screen.getByRole('button', { name: '1. Excel-Datei wählen…' }));
  await vi.waitFor(() => expect(api.personsImportPreview).toHaveBeenCalledTimes(2));
  expect(await screen.findByText('Anna Keller')).toBeInTheDocument();
  vi.mocked(api.importPreview).mockResolvedValue(preview);
});

test('nach Übernehmen und Rückgängig zeigt dieselbe Datei wieder eine Vorschau', async () => {
  const user = await openPersonsMode();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  await user.click(await screen.findByRole('button', { name: 'Rückgängig' }));
  expect(await screen.findByText('Import rückgängig gemacht.')).toBeInTheDocument();
  expect(screen.queryByText('Anna Keller')).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: '1. Excel-Datei wählen…' }));
  expect(await screen.findByText('Anna Keller')).toBeInTheDocument();
  expect(api.personsImportPreview).toHaveBeenCalledTimes(2);
  vi.mocked(api.importPreview).mockResolvedValue(preview);
});

test('ist Rückgängig nicht mehr möglich, verschwindet das Angebot und der Hinweis erscheint', async () => {
  const user = await openPersonsMode();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  vi.mocked(api.importUndo).mockRejectedValueOnce(new Error('Ungültige Sicherung für das Rückgängigmachen.'));
  await user.click(await screen.findByRole('button', { name: 'Rückgängig' }));
  expect(await screen.findByText('Rückgängig ist nicht mehr möglich, die Datei wurde seither geändert.')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Rückgängig' })).not.toBeInTheDocument();
  vi.mocked(api.importPreview).mockResolvedValue(preview);
});

test('„Neue Datei füllen“: ist Rückgängig nicht mehr möglich, verschwindet das Angebot', async () => {
  const user = await open();
  await user.click(screen.getByRole('button', { name: 'Übernehmen' }));
  vi.mocked(api.importUndo).mockRejectedValueOnce(new Error('Ungültige Sicherung für das Rückgängigmachen.'));
  await user.click(await screen.findByRole('button', { name: 'Import rückgängig machen' }));
  expect(await screen.findByText('Rückgängig ist nicht mehr möglich, die Datei wurde seither geändert.')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Import rückgängig machen' })).not.toBeInTheDocument();
});
