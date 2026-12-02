// Aktuelle Mitgliederkategorie eines Eintrags und die Meldung nach dem Ändern vieler Einträge.
import type { IsoDate, Membership } from './types';

export type CategoryStatus = 'none' | 'active' | 'exited';

export interface CurrentCategory {
  status: CategoryStatus;
  categoryId: number | null;
}

export interface CategorySummary {
  changed: number;
  created: number;
  skipped: number;
}

/** Wie im Datenkern: aktiv, solange kein Austritt erfasst ist oder er in der Zukunft liegt. */
const isActive = (m: Membership, today: IsoDate) => m.left_on === null || m.left_on > today;

/** Kategorie der (letzten) aktiven Mitgliedschaft; sonst jene der letzten beendeten. */
export function currentCategory(items: readonly Membership[], today: IsoDate): CurrentCategory {
  const active = items.filter((m) => isActive(m, today));
  if (active.length > 0) return { status: 'active', categoryId: active[active.length - 1].category_id };
  if (items.length > 0) return { status: 'exited', categoryId: items[items.length - 1].category_id };
  return { status: 'none', categoryId: null };
}

export function categorySummaryText(s: CategorySummary): string {
  return `${s.changed} geändert, ${s.created} neu, ${s.skipped} übersprungen`;
}
