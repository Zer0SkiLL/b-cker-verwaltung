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

// ---------- Plan „Personen hinzufügen“ ----------

mod plan {
    use super::*;
    use chrono::NaiveDate;
    use verwaltung_core::import::persons_plan::{
        plan_persons, value_key, LabelMap, PersonsPlan, SKIP_NO_LAST_NAME,
    };
    use verwaltung_core::import::sheet::{Cell, Sheet, SheetRow};

    const FIRMA_NOTE: &str = "Spalte „Firma“ wird beim Hinzufügen von Personen nicht übernommen.";

    fn text(t: &str) -> Cell {
        if t.is_empty() {
            Cell::Empty
        } else {
            Cell::Text(t.to_string())
        }
    }

    fn sheet(list: &[&str], rows: Vec<Vec<Cell>>) -> Sheet {
        Sheet {
            headers: headers(list),
            rows: rows
                .into_iter()
                .enumerate()
                .map(|(i, cells)| SheetRow { line: i + 2, cells })
                .collect(),
        }
    }

    /// Standard-Zuordnung, „B/C“ von Hand auf „Labels aus Werten“ gestellt.
    fn mapping_with_labels(sheet: &Sheet) -> Mapping {
        let mut mapping = Mapping::default_for(&sheet.headers);
        for (header, field) in &mut mapping.columns {
            if header == "B/C" {
                *field = Field::LabelValues;
            }
        }
        mapping
    }

    fn expert_row(last: &str, first: &str, bc: &str) -> Vec<Cell> {
        EXPERT_HEADERS
            .iter()
            .map(|h| match *h {
                "Name" => text(last),
                "Vorname" => text(first),
                "B/C" => text(bc),
                "ANREDE" => text("Herr"),
                "Mitglied Verband" => text("TG"),
                _ => Cell::Empty,
            })
            .collect()
    }

    fn run(rows: Vec<Vec<Cell>>, labels: &LabelMap) -> PersonsPlan {
        let sheet = sheet(EXPERT_HEADERS, rows);
        plan_persons(&sheet, &mapping_with_labels(&sheet), labels)
    }

    fn messages(p: &PersonsPlan) -> Vec<String> {
        p.report.iter().map(|r| r.message.clone()).collect()
    }

    #[test]
    fn one_row_one_person_without_membership() {
        let p = run(
            vec![
                expert_row("Muster", "Anna", ""),
                expert_row("Beispiel", "Beat", ""),
            ],
            &LabelMap::new(),
        );
        assert_eq!(p.data_rows, 2);
        assert_eq!(p.rows.len(), 2);
        assert!(p.skipped.is_empty());
        let first = &p.rows[0];
        assert_eq!(first.line, 2);
        assert_eq!(first.input.last_name, "Muster");
        assert_eq!(first.input.first_name.as_deref(), Some("Anna"));
        assert_eq!(first.input.salutation.as_deref(), Some("Herr"));
        assert!(first.label_ids.is_empty());
        assert_eq!(p.rows[1].line, 3);
    }

    #[test]
    fn row_without_last_name_is_skipped() {
        let p = run(
            vec![expert_row("", "Nur", ""), expert_row("Muster", "Anna", "")],
            &LabelMap::new(),
        );
        assert_eq!(p.rows.len(), 1);
        assert_eq!(p.skipped.len(), 1);
        assert_eq!(p.skipped[0].line, 2);
        assert_eq!(p.skipped[0].reason, "Kein Nachname, Zeile übersprungen");
        assert_eq!(SKIP_NO_LAST_NAME, "Kein Nachname, Zeile übersprungen");
        assert!(messages(&p).contains(&SKIP_NO_LAST_NAME.to_string()));
        assert_eq!(p.rows.len() + p.skipped.len(), p.data_rows);
    }

    #[test]
    fn value_key_ignores_case_and_all_spaces() {
        assert_eq!(value_key("b + c"), value_key("B+C"));
        assert_eq!(value_key(" B +  C "), "b+c");
    }

    #[test]
    fn values_are_counted_by_first_spelling_and_frequency() {
        let p = run(
            vec![
                expert_row("A", "a", "B"),
                expert_row("B", "b", "b + c"),
                expert_row("C", "c", "B+C"),
                expert_row("D", "d", "b"),
                expert_row("E", "e", "b + c"),
                expert_row("F", "f", ""),
            ],
            &LabelMap::new(),
        );
        let got: Vec<(&str, &str, usize)> = p
            .values
            .iter()
            .map(|v| (v.value.as_str(), v.key.as_str(), v.rows))
            .collect();
        assert_eq!(got, vec![("b + c", "b+c", 3), ("B", "b", 2)]);
    }

    #[test]
    fn labels_come_from_the_label_map_and_missing_ones_are_reported_once_per_value() {
        let mut labels = LabelMap::new();
        labels.insert(value_key("B"), vec![7]);
        labels.insert(value_key("B + C"), vec![7, 9]);
        let p = run(
            vec![
                expert_row("A", "a", "b"),
                expert_row("B", "b", "B+C"),
                expert_row("C", "c", "X"),
                expert_row("D", "d", "x"),
            ],
            &labels,
        );
        assert_eq!(p.rows[0].label_ids, vec![7]);
        assert_eq!(p.rows[1].label_ids, vec![7, 9]);
        assert!(p.rows[2].label_ids.is_empty());
        let notes: Vec<String> = messages(&p)
            .into_iter()
            .filter(|m| m.starts_with("Wert"))
            .collect();
        assert_eq!(notes, vec!["Wert ‚X‘ in 2 Zeilen ohne Label".to_string()]);
    }

    #[test]
    fn ahv_as_number_cell_is_normalised() {
        let mut row = expert_row("Muster", "Anna", "");
        let col = EXPERT_HEADERS
            .iter()
            .position(|h| *h == "AHV Nummer")
            .unwrap();
        row[col] = Cell::Number(7561234567897.0);
        let p = run(vec![row], &LabelMap::new());
        assert_eq!(
            p.rows[0].input.ahv_number.as_deref(),
            Some("756.1234.5678.97")
        );
        assert!(
            !messages(&p).iter().any(|m| m.contains("756")),
            "die AHV-Nummer gehört nicht in den Bericht"
        );
    }

    #[test]
    fn invalid_ahv_is_reported_without_the_number_but_still_stored() {
        // Fiktive Nummer mit falscher Prüfziffer.
        let col = EXPERT_HEADERS
            .iter()
            .position(|h| *h == "AHV Nummer")
            .unwrap();
        let mut row = expert_row("Muster", "Anna", "");
        row[col] = text("756.1234.5678.90");
        let p = run(vec![row], &LabelMap::new());
        assert_eq!(p.rows.len(), 1);
        assert_eq!(
            p.rows[0].input.ahv_number.as_deref(),
            Some("756.1234.5678.90")
        );
        assert_eq!(p.report.len(), 1);
        assert_eq!(p.report[0].line, 2);
        assert_eq!(
            p.report[0].message,
            "AHV-Nummer scheint nicht gültig zu sein."
        );
        let all = format!("{:?}", p.report);
        for part in ["756.1234.5678.90", "7561234567890", "1234"] {
            assert!(!all.contains(part), "{part} im Bericht");
        }
    }

    #[test]
    fn valid_ahv_gives_no_note() {
        let col = EXPERT_HEADERS
            .iter()
            .position(|h| *h == "AHV Nummer")
            .unwrap();
        let mut row = expert_row("Muster", "Anna", "");
        row[col] = text("756.1234.5678.97");
        assert!(run(vec![row], &LabelMap::new()).report.is_empty());
    }

    #[test]
    fn birth_date_as_excel_date_serial_and_text_agree() {
        let date = NaiveDate::from_ymd_opt(1975, 3, 12).unwrap();
        let serial = (date - NaiveDate::from_ymd_opt(1899, 12, 30).unwrap()).num_days() as f64;
        let col = EXPERT_HEADERS
            .iter()
            .position(|h| *h == "Geburtsdatum")
            .unwrap();
        let rows: Vec<Vec<Cell>> = [Cell::Date(date), Cell::Number(serial), text("12.03.1975")]
            .into_iter()
            .map(|cell| {
                let mut row = expert_row("Muster", "Anna", "");
                row[col] = cell;
                row
            })
            .collect();
        let p = run(rows, &LabelMap::new());
        for row in &p.rows {
            assert_eq!(row.input.birth_date, Some(date));
        }
        assert!(p.report.is_empty(), "{:?}", p.report);
    }

    #[test]
    fn notes_extra_lines_and_notes_column() {
        let mut row = expert_row("Muster", "Anna", "");
        let col = EXPERT_HEADERS
            .iter()
            .position(|h| *h == "Bemerkungen")
            .unwrap();
        row[col] = text("Prüft nur Montag");
        let p = run(vec![row], &LabelMap::new());
        assert_eq!(
            p.rows[0].extra_notes,
            vec!["Mitglied Verband: TG".to_string()]
        );
        assert_eq!(p.rows[0].input.notes.as_deref(), Some("Prüft nur Montag"));
    }

    #[test]
    fn remapping_label_column_changes_values() {
        let rows = vec![expert_row("A", "a", "B"), expert_row("B", "b", "C")];
        let sheet = sheet(EXPERT_HEADERS, rows);
        let mut mapping = mapping_with_labels(&sheet);
        let first = plan_persons(&sheet, &mapping, &LabelMap::new());
        assert_eq!(first.values.len(), 2);
        for (header, field) in &mut mapping.columns {
            *field = match header.as_str() {
                "B/C" => Field::Ignore,
                "Mitglied Verband" => Field::LabelValues,
                _ => *field,
            };
        }
        let second = plan_persons(&sheet, &mapping, &LabelMap::new());
        let got: Vec<(&str, usize)> = second
            .values
            .iter()
            .map(|v| (v.value.as_str(), v.rows))
            .collect();
        assert_eq!(got, vec![("TG", 2)]);
        assert!(second.rows[0].extra_notes.is_empty());
    }

    #[test]
    fn second_label_column_is_ignored_with_a_note() {
        let rows = vec![expert_row("A", "a", "B")];
        let sheet = sheet(EXPERT_HEADERS, rows);
        let mut mapping = mapping_with_labels(&sheet);
        for (header, field) in &mut mapping.columns {
            if header == "Mitglied Verband" {
                *field = Field::LabelValues;
            }
        }
        let p = plan_persons(&sheet, &mapping, &LabelMap::new());
        assert_eq!(p.values.len(), 1);
        // Die erste Spalte in der Datei gilt („Mitglied Verband“ steht vor „B/C“).
        assert_eq!(p.values[0].value, "TG");
        assert!(messages(&p)
            .contains(&"Weitere Spalte „B/C“ mit Labels aus Werten wird ignoriert.".to_string()));
    }

    #[test]
    fn company_column_gives_exactly_one_note_and_membership_fields_nothing() {
        let headers = ["Firma", "Name", "Vorname", "Kategorie", "Eintritt"];
        let rows = vec![
            vec![
                text("Bäckerei Muster"),
                text("A"),
                text("a"),
                text("Aktiv"),
                text("2020"),
            ],
            vec![
                text("Bäckerei Beispiel"),
                text("B"),
                text("b"),
                text("Aktiv"),
                text("2021"),
            ],
        ];
        let sheet = sheet(&headers, rows);
        let p = plan_persons(
            &sheet,
            &Mapping::default_for(&sheet.headers),
            &LabelMap::new(),
        );
        assert_eq!(messages(&p), vec![FIRMA_NOTE.to_string()]);
        assert_eq!(p.rows.len(), 2);
    }

    #[test]
    fn empty_company_column_gives_no_note() {
        let headers = ["Firma", "Name"];
        let sheet = sheet(&headers, vec![vec![Cell::Empty, text("A")]]);
        let p = plan_persons(
            &sheet,
            &Mapping::default_for(&sheet.headers),
            &LabelMap::new(),
        );
        assert!(p.report.is_empty());
    }
}
