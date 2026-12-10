//! Spaltenzuordnung für die Expertenliste (Modus „Personen hinzufügen“), fiktive Kopfzeilen.
use verwaltung_core::import::mapping::{persons_mode_fields, Field, Mapping};

/// Kopfzeilen der Expertenliste, wie sie in der Datei stehen.
const EXPERT_HEADERS: &[&str] = &[
    "ANREDE",
    "Name",
    "Vorname",
    "Strasse",
    "PLZ",
    "Ort",
    "Telefon",
    "Natel",
    "Mail",
    "Geburtsdatum",
    "AHV Nummer",
    "Mitglied Verband",
    "Bemerkungen",
    "B/C",
];

fn headers(list: &[&str]) -> Vec<String> {
    list.iter().map(|h| (*h).to_string()).collect()
}

fn field_of(mapping: &Mapping, header: &str) -> Field {
    mapping
        .columns
        .iter()
        .find(|(h, _)| h == header)
        .map(|(_, f)| *f)
        .unwrap_or_else(|| panic!("Kopfzeile {header} fehlt"))
}

#[test]
fn expert_list_headers_get_default_fields() {
    let mapping = Mapping::default_for(&headers(EXPERT_HEADERS));
    let expected = [
        ("ANREDE", Field::Salutation),
        ("Name", Field::LastName),
        ("Vorname", Field::FirstName),
        ("Strasse", Field::Street),
        ("PLZ", Field::Zip),
        ("Ort", Field::City),
        ("Telefon", Field::Phone),
        ("Natel", Field::Mobile),
        ("Mail", Field::Email),
        ("Geburtsdatum", Field::BirthDate),
        ("AHV Nummer", Field::AhvNumber),
        ("Mitglied Verband", Field::NotesExtra),
        ("Bemerkungen", Field::Notes),
        // „B/C“ ordnet das Sekretariat von Hand „Labels aus Werten“ zu.
        ("B/C", Field::Ignore),
    ];
    for (header, field) in expected {
        assert_eq!(field_of(&mapping, header), field, "{header}");
    }
}

#[test]
fn ahv_header_variants_and_whitespace() {
    let mapping = Mapping::default_for(&headers(&["ahv-nummer", " AHV-Nr. ", "AHV Nummer"]));
    for (_, field) in &mapping.columns {
        assert_eq!(*field, Field::AhvNumber);
    }
}

#[test]
fn persons_mode_offers_only_person_fields() {
    let fields = persons_mode_fields();
    let expected = [
        Field::Salutation,
        Field::FirstName,
        Field::LastName,
        Field::Street,
        Field::Zip,
        Field::City,
        Field::Phone,
        Field::Mobile,
        Field::Email,
        Field::Notes,
        Field::BirthDate,
        Field::AhvNumber,
        Field::LabelValues,
        Field::NotesExtra,
        Field::Ignore,
    ];
    assert_eq!(fields.len(), expected.len());
    for field in expected {
        assert!(fields.contains(&field), "{field:?} fehlt");
    }
    assert!(!fields.contains(&Field::Company));
    assert!(!fields.contains(&Field::Category));
}
