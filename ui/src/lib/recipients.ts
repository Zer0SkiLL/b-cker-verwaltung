// Empfänger pro Gruppe: Vorauswahl im Dialog und was davon gespeichert wird.
import type { ChoiceEntry, ChoiceInput, OrgRecipients, RecipientChoice } from './types';

export type Selection = Record<number, ChoiceInput>;

export function sameChoice(a: ChoiceInput, b: RecipientChoice | null): boolean {
  if (b === null || a.kind !== b.kind) return false;
  return a.kind === 'Main' || ('id' in a && 'id' in b && a.id === b.id);
}

/** Gespeicherte Wahl, sonst Hauptmail, sonst die erste Möglichkeit. */
export function initialSelection(list: OrgRecipients[]): Selection {
  return Object.fromEntries(
    list.map((org) => {
      const main = org.options.find((o) => o.main)?.choice;
      return [org.organisation_id, org.chosen ?? main ?? org.options[0].choice];
    }),
  );
}

function cleaned(choice: ChoiceInput): ChoiceInput | null {
  if (choice.kind !== 'New') return choice;
  const address = choice.address.trim();
  if (!address.includes('@')) return null;
  const label = choice.label?.trim() || null;
  return { kind: 'New', address, label };
}

/** Offene und geänderte Betriebe; „Andere Mail“ nur mit gültiger Adresse. */
export function choicesToSave(selection: Selection, list: OrgRecipients[]): ChoiceEntry[] {
  return list.flatMap((org) => {
    const picked = selection[org.organisation_id];
    if (!picked) return [];
    if (org.chosen !== null && sameChoice(picked, org.chosen)) return [];
    const choice = cleaned(picked);
    return choice ? [{ organisationId: org.organisation_id, choice }] : [];
  });
}

/** Betriebe, bei denen „Andere Mail“ gewählt ist, aber keine gültige Adresse steht. */
export function invalidOther(selection: Selection, list: OrgRecipients[]): string[] {
  return list
    .filter((org) => {
      const picked = selection[org.organisation_id];
      return picked?.kind === 'New' && cleaned(picked) === null;
    })
    .map((org) => org.name);
}

export function openHint(count: number): string {
  const what = count === 1 ? '1 Betrieb' : `${count} Betriebe`;
  return `${what} ohne festgelegten Empfänger – Hauptmail wird verwendet`;
}
