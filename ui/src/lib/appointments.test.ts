import {
  feeLossCount,
  feeNeedsConfirm,
  filterOpen,
  headerState,
  kindLabel,
  OPEN_LABELS,
  splitUndated,
  tickSummary,
  yearGroups,
  transferNotice,
  transferQuestion,
  STANDARD_KIND,
  whenLabel,
  yearTotals,
} from './appointments';
import type { Appointment, AppointmentListItem, OpenCounts, Participant, PersonAppointment } from './types';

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
    group_name: null, end_date: null,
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
  test('mehrtägig im selben Monat', () =>
    expect(whenLabel(appointment({ end_date: '2027-03-15', time_from: '08:00', time_to: '17:00' }))).toBe('14.–15.03. 08:00–17:00'));
  test('mehrtägig über das Monatsende', () =>
    expect(whenLabel(appointment({ date: '2027-03-30', end_date: '2027-04-02', all_day: true }))).toBe('30.03.–02.04. ganztags'));
  test('mehrtägig über Silvester', () =>
    expect(whenLabel(appointment({ date: '2027-12-30', end_date: '2028-01-02' }))).toBe('30.12.–02.01.'));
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

describe('headerState', () => {
  const rows = (...over: Partial<Participant>[]) => over.map((o, i) => participant({ id: i + 1, ...o }));

  test('Eingeladen und Protokoll zählen alle Zeilen', () => {
    expect(headerState(rows({ invited: false }, { invited: false }), 'Invited')).toBe('none');
    expect(headerState(rows({ invited: true }, { invited: false }), 'Invited')).toBe('some');
    expect(headerState(rows({ invited: true }, { invited: true }), 'Invited')).toBe('all');
    expect(headerState(rows({ minutes_sent: true }, { minutes_sent: false }), 'MinutesSent')).toBe('some');
  });

  test('Anwesend zählt nur Eingeladene', () => {
    const r = rows({ invited: true, attended: true }, { invited: true, attended: false }, { invited: false, attended: false });
    expect(headerState(r, 'Attended')).toBe('some');
    expect(headerState(rows({ invited: true, attended: true }, { invited: false, attended: false }), 'Attended')).toBe('all');
  });

  test('Honorar zählt nur Anwesende', () => {
    const r = rows({ attended: true, fee_paid: true }, { attended: false, fee_paid: false });
    expect(headerState(r, 'FeePaid')).toBe('all');
    expect(headerState(rows({ attended: true, fee_paid: false }), 'FeePaid')).toBe('none');
  });

  test('ohne erlaubte Zeile gesperrt, auch ohne Teilnehmer', () => {
    expect(headerState(rows({ invited: false }), 'Attended')).toBe('disabled');
    expect(headerState(rows({ attended: false }), 'FeePaid')).toBe('disabled');
    expect(headerState([], 'Invited')).toBe('disabled');
  });
});

describe('feeLossCount', () => {
  const rows = [
    participant({ id: 1, fee_paid: true }),
    participant({ id: 2, fee_paid: true }),
    participant({ id: 3, fee_paid: false }),
  ];

  test('zählt bezahlte Honorare, die das Entfernen träfe', () => {
    expect(feeLossCount(rows, 'Invited', false)).toBe(2);
    expect(feeLossCount(rows, 'Attended', false)).toBe(2);
    expect(feeLossCount(rows, 'FeePaid', false)).toBe(2);
  });

  test('Setzen und Protokoll verlieren kein Honorar', () => {
    expect(feeLossCount(rows, 'Invited', true)).toBe(0);
    expect(feeLossCount(rows, 'FeePaid', true)).toBe(0);
    expect(feeLossCount(rows, 'MinutesSent', false)).toBe(0);
  });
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

describe('tickSummary', () => {
  const none = { invited: false, attended: false, fee_paid: false, minutes_sent: false };

  test('nennt die gesetzten Häkchen in fester Reihenfolge', () => {
    expect(tickSummary(participant({ invited: true, attended: true, fee_paid: true, minutes_sent: true }))).toBe(
      'eingeladen · anwesend · Honorar · Protokoll',
    );
    expect(tickSummary(participant({ ...none, invited: true, attended: true }))).toBe('eingeladen · anwesend');
    expect(tickSummary(participant({ ...none, invited: true, minutes_sent: true }))).toBe('eingeladen · Protokoll');
  });

  test('nur Protokoll gesetzt', () => {
    expect(tickSummary(participant({ ...none, minutes_sent: true }))).toBe('Protokoll');
  });

  test('nichts gesetzt heisst nicht eingeladen', () => {
    expect(tickSummary(participant(none))).toBe('nicht eingeladen');
  });
});

describe('yearGroups', () => {
  const row = (id: number, year: number): PersonAppointment => ({
    appointment: appointment({ id, year }),
    kindName: null,
    participant: participant({ appointment_id: id }),
  });

  test('gruppiert aufeinanderfolgende Jahre und behält die Reihenfolge', () => {
    const groups = yearGroups([row(1, 2027), row(2, 2027), row(3, 2026)]);
    expect(groups.map((g) => [g.year, g.items.map((i) => i.appointment.id)])).toEqual([
      [2027, [1, 2]],
      [2026, [3]],
    ]);
  });

  test('leer bleibt leer', () => {
    expect(yearGroups([])).toEqual([]);
  });
});
