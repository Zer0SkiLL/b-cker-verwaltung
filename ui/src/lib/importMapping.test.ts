import { FIELD_LABELS, fieldLabel, newFileFields, setColumn, shownMapping } from './importMapping';

// Gleiche Schlüssel wie ALL_FIELDS in crates/app/src/commands/import.rs.
const ALL_KEYS = [
  'company', 'last_name', 'first_name', 'addition', 'legacy_id', 'cantonal_association', 'street',
  'zip', 'city', 'category', 'email', 'website', 'phone', 'mobile', 'apprenticeship', 'fr_baeck',
  'fr_conf', 'dh', 'notes', 'joined', 'left', 'branches', 'apprentice_count', 'cost_center_no',
  'commercial_register_no', 'mandate', 'cat_with_shop', 'cat_without_shop', 'cat_without_sbc',
  'cat_real_estate', 'cat_none', 'salutation', 'birth_date', 'ahv_number', 'label_values',
  'notes_extra', 'ignore',
];

test('jedes Feld hat einen deutschen Namen', () => {
  expect(ALL_KEYS).toHaveLength(37);
  for (const key of ALL_KEYS) expect(FIELD_LABELS[key]).toBeTruthy();
  expect(FIELD_LABELS.company).toBe('Firma (Betrieb)');
  expect(FIELD_LABELS.ignore).toBe('– nicht übernehmen –');
  expect(FIELD_LABELS.cat_real_estate).toBe('Kategorie: Immog (Ja/Nein)');
});

test('neue Felder haben die vorgegebenen Anzeigenamen', () => {
  expect(FIELD_LABELS.salutation).toBe('Anrede');
  expect(FIELD_LABELS.birth_date).toBe('Geburtsdatum');
  expect(FIELD_LABELS.ahv_number).toBe('AHV-Nummer');
  expect(FIELD_LABELS.label_values).toBe('Labels aus Werten');
  expect(FIELD_LABELS.notes_extra).toBe('In Bemerkungen');
});

test('unbekannter Schlüssel wird unverändert angezeigt', () => {
  expect(fieldLabel('neu')).toBe('neu');
});

test('setColumn liefert ein neues Array', () => {
  const original = Object.freeze(['name', 'ignore']) as string[];
  const next = setColumn(original, 1, 'city');
  expect(next).toEqual(['name', 'city']);
  expect(original).toEqual(['name', 'ignore']);
});

test('„Neue Datei füllen“ bietet die fünf Felder des Personen-Imports nicht an', () => {
  const offered = newFileFields(ALL_KEYS);
  for (const key of ['salutation', 'birth_date', 'ahv_number', 'label_values', 'notes_extra']) {
    expect(offered).not.toContain(key);
  }
  expect(offered).toHaveLength(32);
  expect(offered).toContain('company');
  expect(offered).toContain('ignore');
});

test('eine Zuordnung zu einem nicht angebotenen Feld wird als „nicht übernehmen“ gezeigt', () => {
  const offered = newFileFields(ALL_KEYS);
  expect(shownMapping(['company', 'salutation', 'birth_date', 'city'], offered)).toEqual([
    'company', 'ignore', 'ignore', 'city',
  ]);
});
