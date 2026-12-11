import { addReportText, errorField, formFrom, inputFromForm, inputFromAppointment } from './appointmentForm';
import type { Appointment } from './types';

const base: Appointment = {
  id: 1, year: 2027, name: 'Vorstand', kind_id: 4, date: '2027-03-14', time_from: '18:00',
  time_to: '20:00', all_day: false, recurring: true, location: 'Hotel', reservation_confirmed: true,
  notes: null, copied_from_id: null, group_name: 'LAP', end_date: null,
};

test('formFrom zeigt das Datum als TT.MM.JJJJ und leere Felder als Text', () => {
  expect(formFrom(base)).toEqual({
    name: 'Vorstand', kindId: '4', recurring: true, date: '14.03.2027', timeFrom: '18:00',
    timeTo: '20:00', allDay: false, location: 'Hotel', reservationConfirmed: true, notes: '',
    group: 'LAP', endDate: '',
  });
  expect(formFrom({ ...base, kind_id: null, date: null }).kindId).toBe('');
});

test('Letzter Tag: Anzeige TT.MM.JJJJ, leer heisst eintägig, ungültig wird am Feld gemeldet', () => {
  expect(formFrom({ ...base, end_date: '2027-03-15' }).endDate).toBe('15.03.2027');
  const r = inputFromForm({ ...formFrom(base), endDate: '15.03.2027' });
  expect(r.ok && r.input.end_date).toBe('2027-03-15');
  const empty = inputFromForm({ ...formFrom(base), endDate: '' });
  expect(empty.ok && empty.input.end_date).toBeNull();
  const bad = inputFromForm({ ...formFrom(base), endDate: '32.03.2027' });
  expect(bad).toEqual({ ok: false, errors: { endDate: 'Ungültiges Datum (TT.MM.JJJJ)' } });
});

test('Meldungen zum letzten Tag gehören zum Feld „Letzter Tag“', () => {
  expect(errorField('Der letzte Tag braucht ein Datum.')).toBe('endDate');
  expect(errorField('Der letzte Tag liegt vor dem Datum.')).toBe('endDate');
  expect(errorField('Das Datum liegt nicht im Jahr 2027.')).toBe('date');
});

test('inputFromForm wandelt zurück und macht leere Felder zu null', () => {
  const r = inputFromForm({ ...formFrom(base), notes: '  ', location: '' });
  expect(r).toEqual({ ok: true, input: { ...inputFromAppointment(base), location: null, notes: null } });
});

test('Gruppe: Rand-Leerzeichen weg, leer heisst ohne Gruppe', () => {
  const trimmed = inputFromForm({ ...formFrom(base), group: '  Vorstand ' });
  expect(trimmed.ok && trimmed.input.group_name).toBe('Vorstand');
  const empty = inputFromForm({ ...formFrom(base), group: '   ' });
  expect(empty.ok && empty.input.group_name).toBeNull();
  expect(formFrom({ ...base, group_name: null, end_date: null }).group).toBe('');
});

test('Ganztags verwirft die Zeiten', () => {
  const r = inputFromForm({ ...formFrom(base), allDay: true });
  expect(r.ok && r.input).toMatchObject({ all_day: true, time_from: null, time_to: null });
});

test('ungültiges Datum liefert eine Meldung am Feld', () => {
  const r = inputFromForm({ ...formFrom(base), date: '31.02.2027' });
  expect(r).toEqual({ ok: false, errors: { date: 'Ungültiges Datum (TT.MM.JJJJ)' } });
});

test('leerer Name wird abgelehnt', () => {
  const r = inputFromForm({ ...formFrom(base), name: ' ' });
  expect(r).toEqual({ ok: false, errors: { name: 'Bitte einen Namen eingeben' } });
});

test('addReportText nennt nur Teile über null', () => {
  expect(addReportText({ added: 2, already: 1, skippedOrganisations: 0 })).toBe('2 hinzugefügt, 1 war schon dabei');
  expect(addReportText({ added: 7, already: 0, skippedOrganisations: 3 })).toBe('7 hinzugefügt, 3 Betriebe ohne Person übersprungen');
  expect(addReportText({ added: 0, already: 0, skippedOrganisations: 0 })).toBe('0 hinzugefügt');
  expect(addReportText({ added: 1, already: 1, skippedOrganisations: 1 })).toBe(
    '1 hinzugefügt, 1 war schon dabei, 1 Betrieb ohne Person übersprungen',
  );
});

test('errorField ordnet Datum- und Zeitmeldungen zu, auch „Endzeit“', () => {
  expect(errorField('Das Datum liegt nicht im Jahr 2027.')).toBe('date');
  expect(errorField('Die Endzeit liegt vor der Startzeit.')).toBe('time');
  expect(errorField('Ungültige Zeit (HH:MM)')).toBe('time');
  expect(errorField('Datei ist gesperrt')).toBe('general');
});
