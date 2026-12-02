import { filterByName, matchesName } from './nameSearch';

test('ein Namensteil beginnt mit dem Getippten', () => {
  expect(matchesName('Hans Müller', 'mül')).toBe(true);
  expect(matchesName('Müller-Beck AG', 'beck')).toBe(true);
  expect(matchesName('Bäckerei Sonne', 'son')).toBe(true);
  expect(matchesName('Hans Müller', 'ller')).toBe(false);
});

test('ohne Rücksicht auf Gross-/Kleinschreibung und Umlaute', () => {
  expect(matchesName('Hans Müller', 'MÜL')).toBe(true);
  expect(matchesName('Hans Müller', 'mul')).toBe(true);
  expect(matchesName('Beck Zürich', 'zur')).toBe(true);
});

test('mehrere Wörter müssen alle passen', () => {
  expect(matchesName('Hans Müller', 'ha mü')).toBe(true);
  expect(matchesName('Hans Müller', 'ha be')).toBe(false);
});

test('leere Eingabe passt auf alles', () => {
  expect(matchesName('Hans Müller', '  ')).toBe(true);
});

test('filterByName liefert eine neue, gefilterte Liste', () => {
  const people = Object.freeze([
    { id: 1, name: 'Anna Beispiel' },
    { id: 2, name: 'Bruno Beck' },
    { id: 3, name: 'Beat Brot' },
  ]);
  expect(filterByName(people, 'be').map((p) => p.id)).toEqual([1, 2, 3]);
  expect(filterByName(people, 'br').map((p) => p.id)).toEqual([2, 3]);
  expect(filterByName(people, 'bru').map((p) => p.id)).toEqual([2]);
});
