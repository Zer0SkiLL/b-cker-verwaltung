import { choicesToSave, initialSelection, invalidOther, openHint, sameChoice } from './recipients';
import type { OrgRecipients } from './types';

const option = (choice: OrgRecipients['options'][number]['choice'], email: string) => ({
  choice,
  email,
  label: email,
  main: choice.kind === 'Main',
});

const beck: OrgRecipients = {
  organisation_id: 1,
  name: 'Beck am Bach',
  city: null,
  options: [option({ kind: 'Main' }, 'info@beck.test'), option({ kind: 'Email', id: 5 }, 'rechnung@beck.test')],
  chosen: null,
};
const brot: OrgRecipients = {
  organisation_id: 2,
  name: 'Brotkorb',
  city: null,
  options: [option({ kind: 'Person', id: 7 }, 'hans@brot.test'), option({ kind: 'Person', id: 8 }, 'anna@brot.test')],
  chosen: { kind: 'Person', id: 8 },
};
const ohne: OrgRecipients = {
  organisation_id: 3,
  name: 'Ohne Mail AG',
  city: null,
  options: [option({ kind: 'Person', id: 9 }, 'a@ohne.test'), option({ kind: 'Person', id: 10 }, 'b@ohne.test')],
  chosen: null,
};

test('Vorauswahl: gespeicherte Wahl, sonst Hauptmail, sonst erste Möglichkeit', () => {
  expect(initialSelection([beck, brot, ohne])).toEqual({
    1: { kind: 'Main' },
    2: { kind: 'Person', id: 8 },
    3: { kind: 'Person', id: 9 },
  });
});

test('gleiche Wahl erkennen', () => {
  expect(sameChoice({ kind: 'Main' }, { kind: 'Main' })).toBe(true);
  expect(sameChoice({ kind: 'Email', id: 5 }, { kind: 'Email', id: 5 })).toBe(true);
  expect(sameChoice({ kind: 'Email', id: 5 }, { kind: 'Person', id: 5 })).toBe(false);
  expect(sameChoice({ kind: 'Main' }, null)).toBe(false);
});

test('gespeichert wird Offenes und Geändertes, nicht Unverändertes', () => {
  const selection = initialSelection([beck, brot, ohne]);
  expect(choicesToSave(selection, [beck, brot, ohne])).toEqual([
    { organisationId: 1, choice: { kind: 'Main' } },
    { organisationId: 3, choice: { kind: 'Person', id: 9 } },
  ]);
  const changed = { ...selection, 2: { kind: 'Person' as const, id: 7 } };
  expect(choicesToSave(changed, [brot])).toEqual([{ organisationId: 2, choice: { kind: 'Person', id: 7 } }]);
});

test('andere Mail nur mit gültiger Adresse, Bezeichnung getrimmt', () => {
  const sel = { 1: { kind: 'New' as const, address: ' kurse@beck.test ', label: ' Kurse ' } };
  expect(choicesToSave(sel, [beck])).toEqual([
    { organisationId: 1, choice: { kind: 'New', address: 'kurse@beck.test', label: 'Kurse' } },
  ]);
  expect(choicesToSave({ 1: { kind: 'New', address: 'kurse', label: null } }, [beck])).toEqual([]);
  expect(choicesToSave({ 1: { kind: 'New', address: 'a@b.test', label: '  ' } }, [beck])).toEqual([
    { organisationId: 1, choice: { kind: 'New', address: 'a@b.test', label: null } },
  ]);
});

test('Hinweis in Einzahl und Mehrzahl', () => {
  expect(openHint(1)).toBe('1 Betrieb ohne festgelegten Empfänger – Hauptmail wird verwendet');
  expect(openHint(3)).toBe('3 Betriebe ohne festgelegten Empfänger – Hauptmail wird verwendet');
});

test('andere Mail ohne gültige Adresse wird gemeldet', () => {
  const sel = { 1: { kind: 'New' as const, address: 'kurse', label: null }, 3: { kind: 'Main' as const } };
  expect(invalidOther(sel, [beck, ohne])).toEqual(['Beck am Bach']);
  expect(invalidOther({ 1: { kind: 'New', address: 'a@b.test', label: null } }, [beck])).toEqual([]);
});
