// Gruppen in der Terminliste: Abschnitte bilden und den Zuklapp-Zustand merken.
import { writable } from 'svelte/store';
import type { AppointmentListItem } from './types';

export const NO_GROUP_LABEL = 'Ohne Gruppe';
/** Schlüssel des Abschnitts „Ohne Gruppe“; eine echte Gruppe heisst nie leer. */
export const NO_GROUP_KEY = '';

export interface GroupSection {
  /** `null` = ohne Gruppe. */
  name: string | null;
  items: AppointmentListItem[];
  /** Summe der offenen Punkte aller Termine des Abschnitts. */
  open: number;
}

const openTotal = (i: AppointmentListItem): number =>
  i.open.reservation + i.open.invitation + i.open.fee + i.open.minutes + i.open.checks;

export const groupKey = (name: string | null): string => name ?? NO_GROUP_KEY;

/**
 * Teilt die Termine in Abschnitte nach Gruppe: alphabetisch ohne Gross/Klein und mit
 * Umlauten bei ihrem Grundbuchstaben, „Ohne Gruppe“ zuletzt. Die Reihenfolge der Termine
 * innerhalb einer Gruppe bleibt. Hat kein Termin eine Gruppe, gibt es einen einzigen
 * Abschnitt mit `name: null`; ohne Termine gibt es keinen.
 */
export function groupSections(items: AppointmentListItem[]): GroupSection[] {
  const byName = new Map<string | null, AppointmentListItem[]>();
  for (const item of items) {
    const name = item.appointment.group_name ?? null;
    byName.set(name, [...(byName.get(name) ?? []), item]);
  }
  const names = [...byName.keys()].filter((n): n is string => n !== null);
  names.sort((a, b) => a.localeCompare(b, 'de-CH', { sensitivity: 'base' }));
  const ordered: (string | null)[] = byName.has(null) ? [...names, null] : names;
  return ordered.map((name) => {
    const members = byName.get(name) ?? [];
    return { name, items: members, open: members.reduce((sum, i) => sum + openTotal(i), 0) };
  });
}

/** Zugeklappte Abschnitte; gilt bis zum Schliessen des Programms und wird nicht gespeichert. */
export const collapsedGroups = writable<ReadonlySet<string>>(new Set());

export function toggleGroup(key: string): void {
  collapsedGroups.update((current) => {
    const next = new Set(current);
    if (!next.delete(key)) next.add(key);
    return next;
  });
}

/** Klappt einen Abschnitt auf (z. B. damit ein neu angelegter Termin sichtbar ist). */
export function expandGroup(key: string): void {
  collapsedGroups.update((current) => {
    if (!current.has(key)) return current;
    const next = new Set(current);
    next.delete(key);
    return next;
  });
}
