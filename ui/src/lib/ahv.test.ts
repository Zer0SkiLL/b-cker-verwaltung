import { AHV_WARNING, ahvWarning } from './ahv';

test('gültige Nummer: kein Hinweis, mit und ohne Punkte gleich', () => {
  expect(ahvWarning('756.1234.5678.97')).toBeNull();
  expect(ahvWarning('7561234567897')).toBeNull();
  expect(ahvWarning(' 756 1234 5678 97 ')).toBeNull();
});

test('falsche Prüfziffer oder falscher Aufbau: Hinweis', () => {
  expect(AHV_WARNING).toBe('AHV-Nummer scheint nicht gültig zu sein.');
  expect(ahvWarning('756.1234.5678.98')).toBe(AHV_WARNING);
  expect(ahvWarning('7561234567890')).toBe(AHV_WARNING);
  expect(ahvWarning('123.1234.5678.97')).toBe(AHV_WARNING);
  expect(ahvWarning('756.1234.5678')).toBe(AHV_WARNING);
  expect(ahvWarning('abc')).toBe(AHV_WARNING);
});

test('leer: kein Hinweis', () => {
  expect(ahvWarning(null)).toBeNull();
  expect(ahvWarning('')).toBeNull();
  expect(ahvWarning('   ')).toBeNull();
});
