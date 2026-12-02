import { categorySummaryText, currentCategory } from './category';
import type { Membership } from './types';

const m = (id: number, category_id: number | null, left_on: string | null = null): Membership => ({
  id,
  member: { Organisation: 1 },
  category_id,
  joined_on: null,
  left_on,
});

const TODAY = '2026-12-02';

test('ohne Mitgliedschaft: keine Kategorie, wählbar', () => {
  expect(currentCategory([], TODAY)).toEqual({ status: 'none', categoryId: null });
});

test('aktive Mitgliedschaft liefert ihre Kategorie', () => {
  expect(currentCategory([m(1, 5, '2010-01-01'), m(2, 7)], TODAY)).toEqual({ status: 'active', categoryId: 7 });
});

test('Austritt in der Zukunft gilt noch als aktiv', () => {
  expect(currentCategory([m(1, 5, '2027-06-30')], TODAY).status).toBe('active');
});

test('nur beendete Mitgliedschaften: ausgetreten', () => {
  expect(currentCategory([m(1, 5, '2020-01-01'), m(2, 6, TODAY)], TODAY)).toEqual({ status: 'exited', categoryId: 6 });
});

test('Meldung nach dem Ändern der ganzen Liste', () => {
  expect(categorySummaryText({ changed: 12, created: 3, skipped: 2 })).toBe('12 geändert, 3 neu, 2 übersprungen');
  expect(categorySummaryText({ changed: 1, created: 0, skipped: 0 })).toBe('1 geändert, 0 neu, 0 übersprungen');
});
