// Suche in Auswahllisten: ein Namensteil muss mit dem Getippten beginnen.

/** Kleinbuchstaben ohne Akzente/Umlaut-Punkte: „Müller“ → „muller“. */
function fold(text: string): string {
  return text.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
}

function parts(text: string): string[] {
  return fold(text).split(/[\s\-,./()&+]+/).filter(Boolean);
}

/** Jedes getippte Wort muss den Anfang eines Namensteils bilden. */
export function matchesName(name: string, query: string): boolean {
  const words = parts(query);
  if (words.length === 0) return true;
  const nameParts = parts(name);
  return words.every((w) => nameParts.some((p) => p.startsWith(w)));
}

export function filterByName<T extends { name: string }>(items: readonly T[], query: string): T[] {
  return items.filter((item) => matchesName(item.name, query));
}
