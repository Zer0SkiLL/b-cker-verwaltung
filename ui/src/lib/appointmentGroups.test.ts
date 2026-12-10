import { get } from 'svelte/store';
import {
  NO_GROUP_KEY,
  NO_GROUP_LABEL,
  collapsedGroups,
  expandGroup,
  groupKey,
  groupSections,
  toggleGroup,
} from './appointmentGroups';
import type { Appointment, AppointmentListItem } from './types';

const none = { reservation: 0, invitation: 0, fee: 0, minutes: 0, checks: 0 };
function item(id: number, group: string | null, open: Partial<typeof none> = {}): AppointmentListItem {
  const appointment = { id, name: `T${id}`, group_name: group } as unknown as Appointment;
  return { appointment, kindName: null, open: { ...none, ...open } };
}

const ids = (items: AppointmentListItem[]) => items.map((i) => i.appointment.id);

test('Gruppen alphabetisch ohne Gross/Klein, Umlaute bei ihrem Grundbuchstaben', () => {
  const sections = groupSections([
    item(1, 'Vorstand'),
    item(2, 'beta'),
    item(3, 'Ärzte'),
    item(4, 'LAP'),
  ]);
  expect(sections.map((s) => s.name)).toEqual(['Ärzte', 'beta', 'LAP', 'Vorstand']);
});

test('„Ohne Gruppe“ (null) steht zuletzt', () => {
  const sections = groupSections([item(1, null), item(2, 'Zeta'), item(3, 'Alpha')]);
  expect(sections.map((s) => s.name)).toEqual(['Alpha', 'Zeta', null]);
  expect(ids(sections[2].items)).toEqual([1]);
});

test('Reihenfolge der Termine innerhalb einer Gruppe bleibt', () => {
  const sections = groupSections([item(5, 'LAP'), item(2, null), item(9, 'LAP'), item(1, 'LAP')]);
  expect(ids(sections[0].items)).toEqual([5, 9, 1]);
});

test('hat kein Termin eine Gruppe, gibt es genau einen Abschnitt ohne Namen', () => {
  const sections = groupSections([item(1, null), item(2, null)]);
  expect(sections).toHaveLength(1);
  expect(sections[0].name).toBeNull();
  expect(ids(sections[0].items)).toEqual([1, 2]);
});

test('ohne Termine gibt es keinen Abschnitt', () => {
  expect(groupSections([])).toEqual([]);
});

test('offen ist die Summe von open.total je Abschnitt', () => {
  const sections = groupSections([
    item(1, 'LAP', { reservation: 1, fee: 2 }),
    item(2, 'LAP', { checks: 3 }),
    item(3, 'LAP'),
    item(4, null, { minutes: 1 }),
  ]);
  expect(sections.map((s) => s.open)).toEqual([6, 1]);
});

test('Schlüssel der Abschnitte und Beschriftung', () => {
  expect(groupKey('LAP')).toBe('LAP');
  expect(groupKey(null)).toBe(NO_GROUP_KEY);
  expect(NO_GROUP_LABEL).toBe('Ohne Gruppe');
});

test('Zuklapp-Zustand: zuklappen, wieder aufklappen, ohne den alten Satz zu verändern', () => {
  collapsedGroups.set(new Set());
  const before = get(collapsedGroups);
  toggleGroup('LAP');
  expect(get(collapsedGroups).has('LAP')).toBe(true);
  expect(before.has('LAP')).toBe(false);
  toggleGroup('LAP');
  expect(get(collapsedGroups).has('LAP')).toBe(false);
});

test('expandGroup klappt nur den genannten Abschnitt auf und lässt den alten Satz unverändert', () => {
  collapsedGroups.set(new Set(['LAP', NO_GROUP_KEY]));
  const before = get(collapsedGroups);
  expandGroup(NO_GROUP_KEY);
  expect([...get(collapsedGroups)]).toEqual(['LAP']);
  expect(before.has(NO_GROUP_KEY)).toBe(true);
  const same = get(collapsedGroups);
  expandGroup('unbekannt');
  expect(get(collapsedGroups)).toBe(same);
});
