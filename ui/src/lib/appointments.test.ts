import {
  feeNeedsConfirm,
  filterOpen,
  kindLabel,
  OPEN_LABELS,
  splitUndated,
  transferNotice,
  transferQuestion,
  STANDARD_KIND,
  whenLabel,
  yearTotals,
} from './appointments';
import type { Appointment, AppointmentListItem, OpenCounts, Participant } from './types';

const NONE: OpenCounts = { reservation: 0, invitation: 0, fee: 0, minutes: 0, checks: 0 };

function appointment(over: Partial<Appointment> = {}): Appointment {
  return {
    id: 1,
    year: 2027,
    name: 'Sitzung',
    kind_id: null,
    date: '2027-03-14',
    time_from: null,
    time_to: null,
    all_day: false,
    recurring: false,
    location: null,
    reservation_confirmed: false,
    notes: null,
    copied_from_id: null,
    group_name: null,
    ...over,
  };
}

function item(id: number, over: Partial<Appointment> = {}, open: Partial<OpenCounts> = {}): AppointmentListItem {
  return { appointment: appointment({ id, ...over }), kindName: null, open: { ...NONE, ...open } };
}

function participant(over: Partial<Participant> = {}): Participant {
  return {
    id: 1,
    appointment_id: 1,
    person_id: 5,
    person_name: 'Muster',
    invited: true,
    attended: true,
    fee_paid: false,
    minutes_sent: false,
    ...over,
  };
}

test('Standardart und Bezeichnung', () => {
  expect(STANDARD_KIND).toBe('Sitzung');
  expect(kindLabel(null)).toBe('Sitzung');
  expect(kindLabel('GV')).toBe('GV');
});

test('Bezeichnungen der offenen Punkte', () => {
  expect(OPEN_LABELS).toEqual({
    reservation: 'Reservation',
    invitation: 'Einladung',
    fee: 'Honorar',
    minutes: 'Protokoll',
    checks: 'Kontrollkästchen',
  });
});

describe('whenLabel', () => {
  test('ohne Datum', () => expect(whenLabel(appointment({ date: null }))).toBe('Datum offen'));
  test('nur Datum', () => expect(whenLabel(appointment())).toBe('14.03.'));
  test('ganztags', () => expect(whenLabel(appointment({ all_day: true }))).toBe('14.03. ganztags'));
  test('mit Zeit', () =>
    expect(whenLabel(appointment({ time_from: '10:00', time_to: '12:00' }))).toBe('14.03. 10:00–12:00'));
  test('nur Startzeit', () => expect(whenLabel(appointment({ time_from: '10:00' }))).toBe('14.03. 10:00'));
});

test('splitUndated behält die Reihenfolge', () => {
  const items = [item(1), item(2, { date: null }), item(3), item(4, { date: null })];
  const { undated, dated } = splitUndated(items);
  expect(undated.map((i) => i.appointment.id)).toEqual([2, 4]);
  expect(dated.map((i) => i.appointment.id)).toEqual([1, 3]);
});

test('yearTotals summiert', () => {
  const items = [item(1, {}, { fee: 2, checks: 1 }), item(2, {}, { fee: 1, minutes: 3, reservation: 1 })];
  expect(yearTotals(items)).toEqual({ reservation: 1, invitation: 0, fee: 3, minutes: 3, checks: 1 });
  expect(yearTotals([])).toEqual(NONE);
});

test('filterOpen', () => {
  const items = [item(1, {}, { fee: 1 }), item(2)];
  expect(filterOpen(items, 'fee').map((i) => i.appointment.id)).toEqual([1]);
  expect(filterOpen(items, null)).toEqual(items);
});

test('feeNeedsConfirm nur beim Entfernen mit bezahltem Honorar', () => {
  const paid = participant({ fee_paid: true });
  expect(feeNeedsConfirm(paid, 'Invited', false)).toBe(true);
  expect(feeNeedsConfirm(paid, 'Attended', false)).toBe(true);
  expect(feeNeedsConfirm(paid, 'Attended', true)).toBe(false);
  expect(feeNeedsConfirm(participant(), 'Attended', false)).toBe(false);
});

describe('Jahreswechsel-Texte', () => {
  test('Frage in Mehrzahl und Einzahl', () => {
    expect(transferQuestion({ to_year: 2028, create: 3, skipped_existing: 1 })).toBe(
      '3 wiederkehrende Termine ins Jahr 2028 übertragen? 1 ist dort schon vorhanden und wird übersprungen.',
    );
    expect(transferQuestion({ to_year: 2028, create: 1, skipped_existing: 2 })).toBe(
      '1 wiederkehrender Termin ins Jahr 2028 übertragen? 2 sind dort schon vorhanden und werden übersprungen.',
    );
    expect(transferQuestion({ to_year: 2028, create: 2, skipped_existing: 0 })).toBe(
      '2 wiederkehrende Termine ins Jahr 2028 übertragen?',
    );
  });

  test('Hinweis: keine wiederkehrenden Termine oder alle schon übertragen', () => {
    expect(transferNotice(2027, { to_year: 2028, create: 0, skipped_existing: 0 })).toBe(
      'Keine wiederkehrenden Termine im Jahr 2027.',
    );
    expect(transferNotice(2027, { to_year: 2028, create: 0, skipped_existing: 2 })).toBe(
      'Alle wiederkehrenden Termine sind schon im Jahr 2028.',
    );
  });
});
