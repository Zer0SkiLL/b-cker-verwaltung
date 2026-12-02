import { differingFields, mergedInput } from './merge';
import type { Person } from './types';

const base: Person = {
  id: 1, salutation: null, first_name: 'Hans', last_name: 'Müller', street: null, zip: null, city: null,
  phone: null, mobile: null, email: null, compensation: null, notes: null,
};

const a: Person = { ...base, id: 1, salutation: 'Herr', email: 'hans@beck.test', notes: 'Lehrlingsexperte' };
const b: Person = { ...base, id: 2, last_name: 'Mueller', mobile: '079 000 00 00', email: 'hmueller@brot.test', notes: 'Prüfungen' };

test('nur unterschiedliche Felder, ausgefüllter Wert vorausgewählt', () => {
  expect(differingFields(a, b)).toEqual([
    { key: 'salutation', label: 'Anrede', a: 'Herr', b: null, preferred: 'a' },
    { key: 'last_name', label: 'Nachname', a: 'Müller', b: 'Mueller', preferred: 'a' },
    { key: 'mobile', label: 'Mobiltelefon', a: null, b: '079 000 00 00', preferred: 'b' },
    { key: 'email', label: 'Mail', a: 'hans@beck.test', b: 'hmueller@brot.test', preferred: 'a' },
  ]);
});

test('Gross/Klein und Leerzeichen zählen nicht als Unterschied', () => {
  expect(differingFields({ ...base, city: 'Bern ' }, { ...base, city: 'bern' })).toEqual([]);
});

test('zusammengeführte Daten nach Wahl, Bemerkungen beide', () => {
  const picks = { salutation: 'a', last_name: 'a', mobile: 'b', email: 'b' } as const;
  expect(mergedInput(a, b, picks)).toEqual({
    salutation: 'Herr', first_name: 'Hans', last_name: 'Müller', street: null, zip: null, city: null,
    phone: null, mobile: '079 000 00 00', email: 'hmueller@brot.test', compensation: null,
    notes: 'Lehrlingsexperte\n\nPrüfungen',
  });
});

test('gleiche Bemerkung nur einmal, leere weggelassen', () => {
  expect(mergedInput({ ...a, notes: 'X' }, { ...b, notes: ' X ' }, {}).notes).toBe('X');
  expect(mergedInput({ ...a, notes: null }, { ...b, notes: 'Y' }, {}).notes).toBe('Y');
  expect(mergedInput({ ...a, notes: null }, { ...b, notes: null }, {}).notes).toBeNull();
});

test('ohne Wahl gilt die Vorauswahl', () => {
  expect(mergedInput(a, b, {}).mobile).toBe('079 000 00 00');
  expect(mergedInput(a, b, {}).email).toBe('hans@beck.test');
});
