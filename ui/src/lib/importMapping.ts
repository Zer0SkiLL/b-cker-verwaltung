// Deutsche Namen der Import-Felder und unveränderliche Bearbeitung der Zuordnung.

export const FIELD_LABELS: Record<string, string> = {
  company: 'Firma (Betrieb)',
  last_name: 'Nachname',
  first_name: 'Vorname',
  addition: 'Zusatz',
  legacy_id: 'Alt-ID (OBC-ID)',
  cantonal_association: 'Kantonalverband',
  street: 'Adresse',
  zip: 'PLZ',
  city: 'Ort',
  category: 'Mitgliederkategorie',
  email: 'Mail',
  website: 'Website (Home)',
  phone: 'Telefon',
  mobile: 'Mobiltelefon',
  apprenticeship: 'Lehrbetrieb (Label)',
  fr_baeck: 'Fr Bäck (Label)',
  fr_conf: 'Fr Conf (Label)',
  dh: 'DH (Label)',
  notes: 'Bemerkungen (Besonderes)',
  joined: 'Eintritt',
  left: 'Austritt',
  branches: 'Filialen',
  apprentice_count: 'Anzahl Lernende',
  cost_center_no: 'Kostenstellen-Nr',
  commercial_register_no: 'Handelsregister-Nr',
  mandate: 'Mandat (Labels)',
  cat_with_shop: 'Kategorie: Mit Geschäft (Ja/Nein)',
  cat_without_shop: 'Kategorie: Ohne Geschäft (Ja/Nein)',
  cat_without_sbc: 'Kategorie: Ohne SBC (Ja/Nein)',
  cat_real_estate: 'Kategorie: Immog (Ja/Nein)',
  cat_none: 'Kategorie: Kein Mitglied (Ja/Nein)',
  salutation: 'Anrede',
  birth_date: 'Geburtsdatum',
  ahv_number: 'AHV-Nummer',
  label_values: 'Labels aus Werten',
  notes_extra: 'In Bemerkungen',
  ignore: '– nicht übernehmen –',
};

export function fieldLabel(key: string): string {
  return FIELD_LABELS[key] ?? key;
}

export function setColumn(mapping: string[], index: number, key: string): string[] {
  return mapping.map((current, i) => (i === index ? key : current));
}

/** Felder, die nur der Personen-Import kennt; „Neue Datei füllen“ bietet sie nicht an. */
export const PERSONS_ONLY_FIELDS = ['salutation', 'birth_date', 'ahv_number', 'label_values', 'notes_extra'];

export function newFileFields(fields: string[]): string[] {
  return fields.filter((key) => !PERSONS_ONLY_FIELDS.includes(key));
}

/** Zuordnung, wie die Auswahl sie zeigt: Ein nicht angebotenes Feld gilt als „nicht übernehmen“. */
export function shownMapping(mapping: string[], offered: string[]): string[] {
  return mapping.map((key) => (offered.includes(key) ? key : 'ignore'));
}
