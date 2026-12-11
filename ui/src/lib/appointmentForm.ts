// Formular eines Termins: Umwandlung zwischen Anzeige (TT.MM.JJJJ) und Wire-Format.
import { formatDate, parseDate } from './dates';
import { emptyToNull } from './forms';
import { plural } from './importSummary';
import type { AddReport, Appointment, AppointmentInput } from './types';

export interface AppointmentForm {
  name: string;
  kindId: string;
  recurring: boolean;
  date: string;
  timeFrom: string;
  timeTo: string;
  allDay: boolean;
  location: string;
  reservationConfirmed: boolean;
  notes: string;
  group: string;
  endDate: string;
}

export type FormErrors = Partial<Record<'name' | 'date' | 'endDate' | 'time' | 'general', string>>;
export type InputResult = { ok: true; input: AppointmentInput } | { ok: false; errors: FormErrors };

export const NAME_ERROR = 'Bitte einen Namen eingeben';

export function formFrom(a: Appointment): AppointmentForm {
  return {
    name: a.name,
    kindId: a.kind_id === null ? '' : String(a.kind_id),
    recurring: a.recurring,
    date: formatDate(a.date),
    timeFrom: a.time_from ?? '',
    timeTo: a.time_to ?? '',
    allDay: a.all_day,
    location: a.location ?? '',
    reservationConfirmed: a.reservation_confirmed,
    notes: a.notes ?? '',
    group: a.group_name ?? '',
    endDate: formatDate(a.end_date),
  };
}

export function inputFromAppointment(a: Appointment): AppointmentInput {
  const { name, kind_id, date, time_from, time_to, all_day, recurring, location, reservation_confirmed, notes, group_name, end_date } = a;
  return { name, kind_id, date, time_from, time_to, all_day, recurring, location, reservation_confirmed, notes, group_name, end_date };
}

export function inputFromForm(form: AppointmentForm): InputResult {
  const name = form.name.trim();
  if (name === '') return { ok: false, errors: { name: NAME_ERROR } };
  const date = parseDate(form.date);
  if (!date.ok) return { ok: false, errors: { date: date.error } };
  const endDate = parseDate(form.endDate);
  if (!endDate.ok) return { ok: false, errors: { endDate: endDate.error } };
  return {
    ok: true,
    input: {
      name,
      kind_id: form.kindId === '' ? null : Number(form.kindId),
      date: date.iso,
      time_from: form.allDay ? null : emptyToNull(form.timeFrom),
      time_to: form.allDay ? null : emptyToNull(form.timeTo),
      all_day: form.allDay,
      recurring: form.recurring,
      location: emptyToNull(form.location),
      reservation_confirmed: form.reservationConfirmed,
      notes: emptyToNull(form.notes),
      group_name: emptyToNull(form.group),
      end_date: endDate.iso,
    },
  };
}

/** Ordnet eine Fehlermeldung aus Rust dem passenden Feld zu. */
export function errorField(message: string): keyof FormErrors {
  if (message.includes('letzte Tag')) return 'endDate';
  if (message.includes('Datum')) return 'date';
  if (/zeit/i.test(message)) return 'time';
  return 'general';
}

export function addReportText(r: AddReport): string {
  const parts = [`${r.added} hinzugefügt`];
  if (r.already > 0) parts.push(`${r.already} ${r.already === 1 ? 'war' : 'waren'} schon dabei`);
  if (r.skippedOrganisations > 0) {
    parts.push(`${plural(r.skippedOrganisations, 'Betrieb', 'Betriebe')} ohne Person übersprungen`);
  }
  return parts.join(', ');
}
