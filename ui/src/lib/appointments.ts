// Reine Hilfen für die Seite „Termine“ (ohne Oberfläche, einzeln testbar).
import type { Appointment, AppointmentListItem, OpenCounts, Participant } from './types';

export const STANDARD_KIND = 'Sitzung';

export type OpenKey = 'reservation' | 'invitation' | 'fee' | 'minutes' | 'checks';

export const OPEN_LABELS: Record<OpenKey, string> = {
  reservation: 'Reservation',
  invitation: 'Einladung',
  fee: 'Honorar',
  minutes: 'Protokoll',
  checks: 'Kontrollkästchen',
};

const OPEN_KEYS = Object.keys(OPEN_LABELS) as OpenKey[];

export function kindLabel(kindName: string | null): string {
  return kindName ?? STANDARD_KIND;
}

/** „14.03.“ aus JJJJ-MM-TT, ohne Zeitzonen-Umweg. */
function shortDate(iso: string): string {
  const [, month, day] = iso.split('-');
  return `${day}.${month}.`;
}

export function whenLabel(a: Appointment): string {
  if (!a.date) return 'Datum offen';
  const date = shortDate(a.date);
  if (a.all_day) return `${date} ganztags`;
  if (a.time_from && a.time_to) return `${date} ${a.time_from}–${a.time_to}`;
  if (a.time_from) return `${date} ${a.time_from}`;
  return date;
}

export function splitUndated(items: AppointmentListItem[]): {
  undated: AppointmentListItem[];
  dated: AppointmentListItem[];
} {
  return {
    undated: items.filter((i) => i.appointment.date === null),
    dated: items.filter((i) => i.appointment.date !== null),
  };
}

export function yearTotals(items: AppointmentListItem[]): OpenCounts {
  const total: OpenCounts = { reservation: 0, invitation: 0, fee: 0, minutes: 0, checks: 0 };
  return items.reduce(
    (sum, item) =>
      OPEN_KEYS.reduce((acc, key) => ({ ...acc, [key]: acc[key] + item.open[key] }), sum),
    total,
  );
}

export function filterOpen(items: AppointmentListItem[], key: OpenKey | null): AppointmentListItem[] {
  return key === null ? items : items.filter((i) => i.open[key] > 0);
}

/** Wer Einladung oder Anwesenheit wegnimmt, verliert dabei ein bereits bezahltes Honorar. */
export function feeNeedsConfirm(p: Participant, _flag: 'Invited' | 'Attended', value: boolean): boolean {
  return !value && p.fee_paid;
}
