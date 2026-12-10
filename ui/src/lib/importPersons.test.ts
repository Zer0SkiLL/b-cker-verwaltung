import {
  applyQuestion,
  defaultLabelMap,
  initialDecisions,
  keepDecisions,
  previewText,
  pruneLabels,
  setAll,
  summaryText,
  takenTargets,
} from './importPersons';
import type { Candidate, LabelOption, PersonsPreview, PersonsSummary, RowMatch, ValueCount } from './types';

const option = (id: number, name: string, group = 'Experten'): LabelOption => ({
  id,
  group,
  name,
  display: `${group}: ${name}`,
});
const value = (v: string, key: string, rows = 1): ValueCount => ({ value: v, key, rows });
const cand = (id: number): Candidate => ({
  id,
  displayName: `Person ${id}`,
  city: null,
  organisations: [],
  birthDate: null,
});
const match = (line: number, ids: number[], def?: RowMatch['default']): RowMatch => ({
  line,
  candidates: ids.map(cand),
  default: def ?? (ids.length === 1 ? { kind: 'Merge', id: ids[0] } : { kind: 'New' }),
});

describe('defaultLabelMap', () => {
  const options = [option(1, 'Bäckerei'), option(2, 'Confiserie'), option(3, 'B+C')];

  test('Wert, der wie ein Label heisst, ist vorbelegt (ohne Gross/Klein und Leerzeichen)', () => {
    const map = defaultLabelMap([value('bäckerei', 'bäckerei'), value('B + C', 'b+c')], options);
    expect(map).toEqual({ 'bäckerei': [1], 'b+c': [3] });
  });

  test('ohne gleichnamiges Label bleibt der Wert leer', () => {
    expect(defaultLabelMap([value('B', 'b'), value('C', 'c')], options)).toEqual({ b: [], c: [] });
  });

  test('gibt es zwei gleichnamige Labels, wird nichts geraten', () => {
    const twice = [option(1, 'Bäckerei', 'Experten'), option(9, 'Bäckerei', 'Fachrichtung')];
    expect(defaultLabelMap([value('Bäckerei', 'bäckerei')], twice)).toEqual({ 'bäckerei': [] });
  });

  test('keine Werte, keine Zuordnung', () => {
    expect(defaultLabelMap([], options)).toEqual({});
  });
});

describe('Entscheide', () => {
  test('initialDecisions übernimmt die Vorgabe jeder Zeile', () => {
    const matches = [match(4, [7]), match(11, [8, 9]), match(12, [7], { kind: 'New' })];
    expect(initialDecisions(matches)).toEqual({
      4: { kind: 'Merge', id: 7 },
      11: { kind: 'New' },
      12: { kind: 'New' },
    });
  });

  test('takenTargets nennt die IDs anderer Zeilen, nicht der eigenen', () => {
    const decisions = { 4: { kind: 'Merge', id: 7 }, 5: { kind: 'New' }, 6: { kind: 'Merge', id: 9 } } as const;
    expect([...takenTargets(decisions, 4)]).toEqual([9]);
    expect([...takenTargets(decisions, 5)].sort()).toEqual([7, 9]);
    expect(takenTargets({}, 1).size).toBe(0);
  });

  test('setAll new: alle Zeilen neu anlegen', () => {
    const matches = [match(4, [7]), match(11, [8, 9])];
    expect(setAll(matches, 'new')).toEqual({ 4: { kind: 'New' }, 11: { kind: 'New' } });
  });

  test('setAll merge: eindeutiger Treffer wird zusammengeführt, mehrere Treffer bleiben Neu', () => {
    const matches = [match(4, [7]), match(11, [8, 9])];
    expect(setAll(matches, 'merge')).toEqual({ 4: { kind: 'Merge', id: 7 }, 11: { kind: 'New' } });
  });

  test('setAll merge bei Konflikt: dieselbe Person nur für die erste Zeile', () => {
    const matches = [match(4, [7]), match(6, [7]), match(8, [10])];
    expect(setAll(matches, 'merge')).toEqual({
      4: { kind: 'Merge', id: 7 },
      6: { kind: 'New' },
      8: { kind: 'Merge', id: 10 },
    });
  });

  test('keepDecisions behält gültige Entscheide und setzt neue Zeilen auf die Vorgabe', () => {
    const matches = [match(4, [7]), match(11, [8, 9]), match(12, [3])];
    const previous = {
      4: { kind: 'New' },
      11: { kind: 'Merge', id: 9 },
      12: { kind: 'Merge', id: 99 },
      40: { kind: 'New' },
    } as const;
    expect(keepDecisions(matches, previous)).toEqual({
      4: { kind: 'New' },
      11: { kind: 'Merge', id: 9 },
      12: { kind: 'Merge', id: 3 },
    });
  });

  test('keepDecisions: eine Person, die inzwischen eine andere Zeile hat, wird nicht doppelt vergeben', () => {
    const matches = [match(4, [7]), match(6, [7], { kind: 'New' })];
    const previous = { 4: { kind: 'Merge', id: 7 }, 6: { kind: 'Merge', id: 7 } } as const;
    expect(keepDecisions(matches, previous)).toEqual({ 4: { kind: 'Merge', id: 7 }, 6: { kind: 'New' } });
  });
});

describe('Entscheide decken jede Zeile mit Treffer ab', () => {
  const matches = [match(4, [7]), match(6, [7]), match(11, [8, 9])];
  const lines = ['4', '6', '11'];

  test('initialDecisions, setAll und keepDecisions haben je einen Eintrag pro Zeile', () => {
    expect(Object.keys(initialDecisions(matches)).sort()).toEqual([...lines].sort());
    expect(Object.keys(setAll(matches, 'merge')).sort()).toEqual([...lines].sort());
    expect(Object.keys(setAll(matches, 'new')).sort()).toEqual([...lines].sort());
    expect(Object.keys(keepDecisions(matches, {})).sort()).toEqual([...lines].sort());
  });

  test('keepDecisions lässt Entscheide zu Zeilen weg, die in der neuen Vorschau keinen Treffer mehr haben', () => {
    const previous = { 4: { kind: 'New' }, 99: { kind: 'New' } } as const;
    expect(Object.keys(keepDecisions(matches, previous)).sort()).toEqual([...lines].sort());
  });
});

describe('Texte', () => {
  const summary = (over: Partial<PersonsSummary>): PersonsSummary => ({
    created: 73,
    merged: 9,
    labelName: 'Import vom 10.12.2026',
    groupId: 5,
    groupCreated: true,
    groupForeign: false,
    report: [],
    undoBackup: '/b.sqlite',
    ...over,
  });

  test('summaryText mit neuer Gruppe', () => {
    expect(summaryText(summary({}))).toBe(
      '82 Personen: 73 neu angelegt, 9 zusammengeführt. Gruppe ‚Import vom 10.12.2026‘ angelegt.',
    );
  });

  test('summaryText mit bestehender Gruppe', () => {
    expect(summaryText(summary({ groupCreated: false }))).toBe(
      '82 Personen: 73 neu angelegt, 9 zusammengeführt. Gruppe ‚Import vom 10.12.2026‘ ergänzt.',
    );
  });

  test('summaryText mit gleichnamiger fremder Gruppe sagt, dass sie nicht verändert wurde', () => {
    expect(summaryText(summary({ groupCreated: false, groupForeign: true }))).toBe(
      '82 Personen: 73 neu angelegt, 9 zusammengeführt. Gruppe ‚Import vom 10.12.2026‘ besteht schon und wurde nicht verändert.',
    );
  });

  test('summaryText in der Einzahl', () => {
    expect(summaryText(summary({ created: 1, merged: 0 }))).toBe(
      '1 Person: 1 neu angelegt, 0 zusammengeführt. Gruppe ‚Import vom 10.12.2026‘ angelegt.',
    );
  });

  test('applyQuestion zählt neu und zusammengeführt', () => {
    expect(applyQuestion(82, { 4: { kind: 'Merge', id: 1 }, 5: { kind: 'New' }, 6: { kind: 'Merge', id: 2 } })).toBe(
      '80 Personen neu anlegen und 2 bestehende Personen ergänzen?',
    );
    expect(applyQuestion(1, {})).toBe('1 Person neu anlegen?');
    expect(applyQuestion(2, { 4: { kind: 'Merge', id: 1 } })).toBe('1 Person neu anlegen und 1 bestehende Person ergänzen?');
  });

  test('previewText', () => {
    const p = { rows: 4, persons: [{}, {}, {}], skipped: [{}] } as unknown as PersonsPreview;
    expect(previewText(p)).toBe('4 Zeilen → 3 Personen, 1 Zeile übersprungen');
  });
});

test('pruneLabels lässt nur Werte der aktuellen Spalte mit Labels übrig', () => {
  const values = [value('B', 'b'), value('C', 'c')];
  expect(pruneLabels({ b: [1], c: [], alt: [2] }, values)).toEqual({ b: [1] });
});
