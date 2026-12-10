// Reine Logik der Betriebsart „Personen hinzufügen“: Labels aus Werten, Entscheide beim Abgleich, Texte.
import { plural } from './importSummary';
import type { Decision, LabelOption, PersonsPreview, PersonsSummary, RowMatch, ValueCount } from './types';

export type Decisions = Record<number, Decision>;
export type LabelMap = Record<string, number[]>;

const NEW: Decision = { kind: 'New' };

/** Vergleichsschlüssel wie im Programm: klein und ohne jedes Leerzeichen („b + c“ = „B+C“). */
const compareKey = (text: string): string => text.replace(/\s+/g, '').toLowerCase();

/** Pro Wert: das Label, das genau so heisst (nur wenn es genau eines gibt), sonst keines. */
export function defaultLabelMap(values: ValueCount[], options: LabelOption[]): LabelMap {
  const out: LabelMap = {};
  for (const v of values) {
    const same = options.filter((o) => compareKey(o.name) === compareKey(v.value));
    out[v.key] = same.length === 1 ? [same[0].id] : [];
  }
  return out;
}

/** Nur Werte der aktuellen Spalte, die mindestens ein Label haben. */
export function pruneLabels(labels: LabelMap, values: ValueCount[]): LabelMap {
  const out: LabelMap = {};
  for (const v of values) {
    const ids = labels[v.key];
    if (ids && ids.length > 0) out[v.key] = ids;
  }
  return out;
}

export function initialDecisions(matches: RowMatch[]): Decisions {
  return Object.fromEntries(matches.map((m) => [m.line, m.default]));
}

/** IDs bestehender Personen, die eine andere Zeile als `exceptLine` zusammenführt. */
export function takenTargets(decisions: Decisions, exceptLine: number): Set<number> {
  const taken = new Set<number>();
  for (const [line, decision] of Object.entries(decisions)) {
    if (Number(line) !== exceptLine && decision.kind === 'Merge') taken.add(decision.id);
  }
  return taken;
}

/** „Alle neu anlegen“ oder „Alle zusammenführen“: Bei mehreren Treffern oder bereits vergebener Person bleibt es Neu. */
export function setAll(matches: RowMatch[], kind: 'merge' | 'new'): Decisions {
  const out: Decisions = {};
  const used = new Set<number>();
  for (const m of matches) {
    const only = m.candidates.length === 1 ? m.candidates[0] : null;
    if (kind === 'merge' && only && !used.has(only.id)) {
      used.add(only.id);
      out[m.line] = { kind: 'Merge', id: only.id };
    } else {
      out[m.line] = NEW;
    }
  }
  return out;
}

/** Nach einer neuen Vorschau: bisherige Entscheide behalten, wo sie noch gelten, sonst die Vorgabe. */
export function keepDecisions(matches: RowMatch[], previous: Decisions): Decisions {
  const out: Decisions = {};
  const used = new Set<number>();
  for (const m of matches) {
    const before = previous[m.line];
    const valid =
      before !== undefined &&
      (before.kind === 'New' || (m.candidates.some((c) => c.id === before.id) && !used.has(before.id)));
    const next = valid ? before : m.default;
    if (next.kind === 'Merge') {
      if (used.has(next.id)) {
        out[m.line] = NEW;
        continue;
      }
      used.add(next.id);
    }
    out[m.line] = next;
  }
  return out;
}

export function previewText(p: PersonsPreview): string {
  return (
    `${plural(p.rows, 'Zeile', 'Zeilen')} → ${plural(p.persons.length, 'Person', 'Personen')}, ` +
    `${plural(p.skipped.length, 'Zeile', 'Zeilen')} übersprungen`
  );
}

/** Rückfrage vor dem Übernehmen. */
export function applyQuestion(persons: number, decisions: Decisions): string {
  const merged = Object.values(decisions).filter((d) => d.kind === 'Merge').length;
  const created = persons - merged;
  const parts = [`${plural(created, 'Person', 'Personen')} neu anlegen`];
  if (merged > 0) parts.push(`${plural(merged, 'bestehende Person', 'bestehende Personen')} ergänzen`);
  return `${parts.join(' und ')}?`;
}

export function summaryText(s: PersonsSummary): string {
  const name = `Gruppe ‚${s.labelName}‘`;
  const group = s.groupForeign
    ? `${name} besteht schon und wurde nicht verändert.`
    : `${name} ${s.groupCreated ? 'angelegt' : 'ergänzt'}.`;
  return `${plural(s.created + s.merged, 'Person', 'Personen')}: ${s.created} neu angelegt, ${s.merged} zusammengeführt. ${group}`;
}
