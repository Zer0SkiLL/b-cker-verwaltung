// AHV-Nummer: Hinweis bei ungültiger Eingabe. Gleiche Regeln wie `ahv::is_valid` in Rust.
// Die Nummer ist sensibel: Sie darf nirgends ins Protokoll oder in Diagnosedaten gelangen.

export const AHV_WARNING = 'AHV-Nummer scheint nicht gültig zu sein.';

/** 13 Ziffern, beginnt mit 756, EAN-13-Prüfziffer stimmt. Punkte und Leerzeichen sind egal. */
export function isValidAhv(raw: string): boolean {
  const digits = [...raw].filter((c) => c >= '0' && c <= '9').map(Number);
  if (digits.length !== 13 || digits[0] !== 7 || digits[1] !== 5 || digits[2] !== 6) return false;
  const sum = digits.slice(0, 12).reduce((acc, d, i) => acc + d * (i % 2 === 0 ? 1 : 3), 0);
  return (10 - (sum % 10)) % 10 === digits[12];
}

/** Hinweistext oder null; eine leere Eingabe ist kein Fehler. */
export function ahvWarning(raw: string | null): string | null {
  if (raw === null || raw.trim() === '') return null;
  return isValidAhv(raw) ? null : AHV_WARNING;
}
