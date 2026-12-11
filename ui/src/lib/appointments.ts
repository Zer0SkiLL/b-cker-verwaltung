// Reine Hilfen für die Seite „Termine“ (ohne Oberfläche, einzeln testbar).
import { plural } from './importSummary';
import type { Appointment, AppointmentListItem, OpenCounts, Participant, ParticipantFlag, PersonAppointment, TransferPreview } from './types';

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

/** „14.–15.03.“ im selben Monat, sonst „30.03.–02.04.“; eintägig nur „14.03.“. */
function dateSpan(from: string, to: string | null): string {
  if (!to) return shortDate(from);
  const [, fromMonth, fromDay] = from.split('-');
  const [, toMonth] = to.split('-');
  const start = fromMonth === toMonth ? `${fromDay}.` : shortDate(from);
  return `${start}–${shortDate(to)}`;
}

export function whenLabel(a: Appointment): string {
  if (!a.date) return 'Datum offen';
  const date = dateSpan(a.date, a.end_date);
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

export type HeaderState = 'all' | 'some' | 'none' | 'disabled';

const FLAG_FIELD: Record<ParticipantFlag, 'invited' | 'attended' | 'fee_paid' | 'minutes_sent'> = {
  Invited: 'invited',
  Attended: 'attended',
  FeePaid: 'fee_paid',
  MinutesSent: 'minutes_sent',
};

/** Darf das Häkchen in dieser Zeile gesetzt werden? Anwesend braucht Einladung, Honorar Anwesenheit. */
function canSet(p: Participant, flag: ParticipantFlag): boolean {
  if (flag === 'Attended') return p.invited;
  if (flag === 'FeePaid') return p.attended;
  return true;
}

/** Zustand des Kopf-Kästchens einer Spalte; nur Zeilen zählen, in denen das Häkchen erlaubt ist. */
export function headerState(rows: Participant[], flag: ParticipantFlag): HeaderState {
  const allowed = rows.filter((p) => canSet(p, flag));
  if (allowed.length === 0) return 'disabled';
  const set = allowed.filter((p) => p[FLAG_FIELD[flag]]).length;
  if (set === allowed.length) return 'all';
  return set === 0 ? 'none' : 'some';
}

/** Wie viele bezahlte Honorare gehen verloren, wenn das Häkchen bei allen entfernt wird? */
export function feeLossCount(rows: Participant[], flag: ParticipantFlag, value: boolean): number {
  if (value || flag === 'MinutesSent') return 0;
  return rows.filter((p) => p.fee_paid).length;
}

/** Rückfrage vor dem Jahreswechsel, in Einzahl oder Mehrzahl. */
export function transferQuestion(p: TransferPreview): string {
  const what = p.create === 1 ? '1 wiederkehrender Termin' : `${p.create} wiederkehrende Termine`;
  const skipped =
    p.skipped_existing === 0
      ? ''
      : p.skipped_existing === 1
        ? ' 1 ist dort schon vorhanden und wird übersprungen.'
        : ` ${p.skipped_existing} sind dort schon vorhanden und werden übersprungen.`;
  return `${what} ins Jahr ${p.to_year} übertragen?${skipped}`;
}

/** Hinweis, wenn es nichts zu übertragen gibt. */
export function transferNotice(from: number, p: TransferPreview): string {
  return p.skipped_existing === 0
    ? `Keine wiederkehrenden Termine im Jahr ${from}.`
    : `Alle wiederkehrenden Termine sind schon im Jahr ${p.to_year}.`;
}

/** Die gesetzten Häkchen einer Person im Termin als Text, sonst „nicht eingeladen“. */
export function tickSummary(p: Participant): string {
  const set = [
    p.invited && 'eingeladen',
    p.attended && 'anwesend',
    p.fee_paid && 'Honorar',
    p.minutes_sent && 'Protokoll',
  ].filter((label): label is string => label !== false);
  return set.length > 0 ? set.join(' · ') : 'nicht eingeladen';
}

/** Fasst aufeinanderfolgende Termine desselben Jahres zusammen; die Reihenfolge bleibt. */
export function yearGroups(items: PersonAppointment[]): { year: number; items: PersonAppointment[] }[] {
  return items.reduce<{ year: number; items: PersonAppointment[] }[]>((groups, item) => {
    const last = groups[groups.length - 1];
    return last && last.year === item.appointment.year
      ? [...groups.slice(0, -1), { year: last.year, items: [...last.items, item] }]
      : [...groups, { year: item.appointment.year, items: [item] }];
  }, []);
}
