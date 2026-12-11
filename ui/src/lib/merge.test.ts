import { differingFields, mergedInput } from './merge';
import type { Person } from './types';

const base: Person = {
  id: 1, salutation: null, first_name: 'Hans', last_name: 'Müller', street: null, zip: null, city: null,
  phone: null, mobile: null, email: null, compensation: null, notes: null, birth_date: null, ahv_number: null,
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
    notes: 'Lehrlingsexperte\n\nPrüfungen', birth_date: null, ahv_number: null,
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

test('Geburtsdatum und AHV-Nummer: ausgefüllter Wert gewinnt, Wahl wird übernommen', () => {
  const withA: Person = { ...a, birth_date: '1980-03-05', ahv_number: null };
  const withB: Person = { ...b, birth_date: null, ahv_number: '756.1234.5678.97' };
  expect(differingFields(withA, withB).filter((d) => ['birth_date', 'ahv_number'].includes(d.key))).toEqual([
    { key: 'birth_date', label: 'Geburtsdatum', a: '1980-03-05', b: null, preferred: 'a' },
    { key: 'ahv_number', label: 'AHV-Nummer', a: null, b: '756.1234.5678.97', preferred: 'b' },
  ]);
  const input = mergedInput(withA, withB, {});
  expect(input.birth_date).toBe('1980-03-05');
  expect(input.ahv_number).toBe('756.1234.5678.97');
  const other = mergedInput(withA, { ...withB, birth_date: '1981-01-01' }, { birth_date: 'b' });
  expect(other.birth_date).toBe('1981-01-01');
});

test('gleiche AHV-Nummer in verschiedener Schreibweise ist kein Unterschied', () => {
  const x = { ...base, ahv_number: '756.1234.5678.97' };
  const y = { ...base, ahv_number: '756.1234.5678.97 ' };
  expect(differingFields(x, y)).toEqual([]);
});
