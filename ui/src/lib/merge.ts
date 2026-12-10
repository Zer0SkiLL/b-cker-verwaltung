// Zwei gleichnamige Personen zusammenführen: Unterschiede zeigen und die Daten zusammenstellen.
import type { Person, PersonInput } from './types';

const FIELDS = [
  ['salutation', 'Anrede'],
  ['first_name', 'Vorname'],
  ['last_name', 'Nachname'],
  ['street', 'Adresse'],
  ['zip', 'PLZ'],
  ['city', 'Ort'],
  ['phone', 'Telefon'],
  ['mobile', 'Mobiltelefon'],
  ['email', 'Mail'],
  ['compensation', 'Honorar / Lohn'],
  ['birth_date', 'Geburtsdatum'],
  ['ahv_number', 'AHV-Nummer'],
] as const;

export type FieldKey = (typeof FIELDS)[number][0];
export type Side = 'a' | 'b';
export type Picks = Partial<Record<FieldKey, Side>>;

export interface FieldDiff {
  key: FieldKey;
  label: string;
  a: string | null;
  b: string | null;
  preferred: Side;
}

const norm = (v: string | null) => (v ?? '').trim().toLowerCase();

export function differingFields(a: Person, b: Person): FieldDiff[] {
  return FIELDS.filter(([key]) => norm(a[key]) !== norm(b[key])).map(([key, label]) => ({
    key,
    label,
    a: a[key],
    b: b[key],
    preferred: a[key] !== null && a[key]?.trim() !== '' ? 'a' : 'b',
  }));
}

function mergedNotes(a: string | null, b: string | null): string | null {
  const parts = [a, b].map((n) => n?.trim() ?? '').filter((n) => n !== '');
  const unique = parts.filter((n, i) => parts.findIndex((p) => p.toLowerCase() === n.toLowerCase()) === i);
  return unique.length === 0 ? null : unique.join('\n\n');
}

/** Daten der verbleibenden Person: pro Feld die gewählte Seite, Bemerkungen beide. */
export function mergedInput(a: Person, b: Person, picks: Picks): PersonInput {
  const preferred = Object.fromEntries(differingFields(a, b).map((d) => [d.key, d.preferred]));
  const value = (key: FieldKey) => ((picks[key] ?? preferred[key] ?? 'a') === 'a' ? a[key] : b[key]);
  return {
    salutation: value('salutation'),
    first_name: value('first_name'),
    last_name: value('last_name') ?? a.last_name,
    street: value('street'),
    zip: value('zip'),
    city: value('city'),
    phone: value('phone'),
    mobile: value('mobile'),
    email: value('email'),
    compensation: value('compensation'),
    birth_date: value('birth_date'),
    ahv_number: value('ahv_number'),
    notes: mergedNotes(a.notes, b.notes),
  };
}
