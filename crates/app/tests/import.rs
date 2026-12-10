mod common;

use chrono::Local;
use common::{db_path, fresh_session, org_input, who, write_xlsx, LIST_HEADERS};
use verwaltung_app::commands::import::{
    export_preview, export_report, field_key, import_apply, import_preview, import_undo,
    parse_field, ALL_FIELDS,
};
use verwaltung_core::model::LookupKind;
use verwaltung_core::repo::{labels, lookups, organisations};

/// Spalte nach Kopfzeile.
fn col(name: &str) -> usize {
    LIST_HEADERS.iter().position(|h| *h == name).unwrap()
}

fn row<'a>(values: &[(&str, &'a str)]) -> Vec<&'a str> {
    let mut row = vec![""; LIST_HEADERS.len()];
    for (h, v) in values {
        row[col(h)] = v;
    }
    row
}

/// Zwei Zeilen desselben Betriebs, ein Einzelmitglied, eine leere Zeile (nur Ort).
fn sample(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("liste.xlsx");
    let firm = |name: &'static str, kat: &'static str| {
        vec![
            ("Firma", "Beck AG"),
            ("Adresse", "Weg 1"),
            ("PLZ", "9000"),
            ("Name", name),
            ("Kategorie", kat),
        ]
    };
    let rows = vec![
        row(&firm("Keller", "kein Mitglied")),
        row(&firm("Huber", "kein Mitglied")),
        row(&[
            ("Name", "Einzeln"),
            ("Kategorie", "Ehrenmitglied"),
            ("Mandat", "Präsident"),
        ]),
        row(&[("Ort", "Bern")]),
    ];
    write_xlsx(&path, &LIST_HEADERS, &rows);
    path
}

#[test]
fn preview_groups_persons_under_org_and_counts_add_up() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let p = import_preview(&mut s, &sample(dir.path()), None).unwrap();
    assert_eq!(p.headers.len(), LIST_HEADERS.len());
    assert_eq!(p.mapping[col("Firma")], "company");
    assert_eq!(p.mapping[col("Adresszusatz")], "ignore");
    assert_eq!(p.rows, 4);
    assert_eq!(p.organisations.len(), 1);
    assert_eq!(p.organisations[0].lines, vec![2, 3]);
    assert_eq!(p.organisations[0].persons.len(), 2);
    assert_eq!(p.organisations[0].persons[0].function, "Kontaktperson");
    assert_eq!(p.merged, 1);
    assert_eq!(p.persons, 2);
    assert_eq!(p.individuals.len(), 1);
    assert_eq!(p.individuals[0].person.labels, vec!["Mandat: Präsident"]);
    assert_eq!(p.skipped.len(), 1);
    assert_eq!(p.reconcile_error, None);
    // 1 Betrieb (erste Zeile) + 1 zusammengefasst + 1 Einzelmitglied + 1 übersprungen = 4
    assert_eq!(
        p.organisations.len() + p.merged + p.individuals.len() + p.skipped.len(),
        p.rows
    );
    assert!(p.database_empty);
    assert_eq!(p.fields.len(), ALL_FIELDS.len());
}

#[test]
fn preview_lists_new_entries_case_insensitively() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let p = import_preview(&mut s, &sample(dir.path()), None).unwrap();
    // „kein Mitglied“ gibt es als Vorgabe „Kein Mitglied“; „Ehrenmitglied“ ist neu.
    assert_eq!(p.new_entries.categories, vec!["Ehrenmitglied"]);
    assert_eq!(p.new_entries.functions, vec!["Kontaktperson"]);
    assert_eq!(p.new_entries.labels, vec!["Mandat: Präsident"]);
}

#[test]
fn preview_reports_not_empty_database() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    s.write(|c| organisations::create(c, &org_input("Schon da")))
        .unwrap();
    let file = sample(dir.path());
    let preview = import_preview(&mut s, &file, None).unwrap();
    assert!(!preview.database_empty);
    let err = import_apply(&mut s, &file, preview.mapping, Local::now()).unwrap_err();
    assert!(
        err.0.starts_with("Die Datenbank ist nicht leer"),
        "{}",
        err.0
    );
}

#[test]
fn wrong_mapping_length_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let err =
        import_preview(&mut s, &sample(dir.path()), Some(vec!["company".into()])).unwrap_err();
    assert_eq!(err.0, "Die Zuordnung passt nicht zur Datei.");
}

#[test]
fn unknown_field_key_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let mut mapping = vec!["ignore".to_string(); LIST_HEADERS.len()];
    mapping[0] = "xyz".into();
    let err = import_preview(&mut s, &sample(dir.path()), Some(mapping)).unwrap_err();
    assert_eq!(err.0, "Unbekanntes Feld: xyz");
}

#[test]
fn apply_creates_backup_then_undo_restores_empty_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let file = sample(dir.path());
    let preview = import_preview(&mut s, &file, None).unwrap();
    let summary = import_apply(&mut s, &file, preview.mapping, Local::now()).unwrap();
    assert_eq!(
        (summary.organisations, summary.persons, summary.individuals),
        (1, 2, 1)
    );
    assert!(std::path::Path::new(&summary.undo_backup).exists());
    assert_eq!(s.read(organisations::list).unwrap().len(), 1);
    import_undo(
        &mut s,
        std::path::Path::new(&summary.undo_backup),
        Local::now(),
    )
    .unwrap();
    assert_eq!(s.read(organisations::list).unwrap().len(), 0);
    // Vorgaben der neuen Datei sind wieder da (Stand vor dem Import).
    let cats = s
        .read(|c| lookups::list(c, LookupKind::MembershipCategory))
        .unwrap();
    assert_eq!(
        cats.len(),
        verwaltung_core::repo::defaults::MEMBERSHIP_CATEGORIES.len()
    );
}

#[test]
fn undo_accepts_only_the_backup_of_this_import() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let other = verwaltung_app::commands::backup::backup_now(&mut s, Local::now())
        .unwrap()
        .local;
    let file = sample(dir.path());
    let preview = import_preview(&mut s, &file, None).unwrap();
    let summary = import_apply(&mut s, &file, preview.mapping, Local::now()).unwrap();
    let err = import_undo(&mut s, std::path::Path::new(&other), Local::now()).unwrap_err();
    assert_eq!(err.0, "Ungültige Sicherung für das Rückgängigmachen.");
    let undo = std::path::Path::new(&summary.undo_backup);
    import_undo(&mut s, undo, Local::now()).unwrap();
    // Nur einmal möglich.
    assert!(import_undo(&mut s, undo, Local::now()).is_err());
}

#[test]
fn undo_refuses_foreign_path() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let foreign = dir.path().join("fremd.sqlite");
    std::fs::write(&foreign, b"x").unwrap();
    let err = import_undo(&mut s, &foreign, Local::now()).unwrap_err();
    assert_eq!(err.0, "Ungültige Sicherung für das Rückgängigmachen.");
}

#[test]
fn import_into_new_file_reuses_default_categories() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let file = sample(dir.path());
    let preview = import_preview(&mut s, &file, None).unwrap();
    import_apply(&mut s, &file, preview.mapping, Local::now()).unwrap();
    let cats = s
        .read(|c| lookups::list(c, LookupKind::MembershipCategory))
        .unwrap();
    // 5 Vorgaben + „Ehrenmitglied“; „kein Mitglied“ landet bei „Kein Mitglied“.
    assert_eq!(cats.len(), 6, "{cats:?}");
    let provisional = s
        .read(|c| {
            let groups = labels::list_groups(c)?;
            let group = groups.iter().find(|g| g.name == "Aufnahme").unwrap();
            labels::list_labels(c, group.id)
        })
        .unwrap();
    assert_eq!(provisional.len(), 1);
}

#[test]
fn export_preview_has_one_row_per_source_row() {
    use calamine::{open_workbook, Reader, Xlsx};
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let file = sample(dir.path());
    let out = dir.path().join("vorschau.xlsx");
    export_preview(&mut s, &file, None, &out).unwrap();
    let mut wb: Xlsx<_> = open_workbook(&out).unwrap();
    let range = wb.worksheet_range_at(0).unwrap().unwrap();
    let rows: Vec<Vec<String>> = range
        .rows()
        .map(|r| r.iter().map(|c| c.to_string()).collect())
        .collect();
    assert_eq!(
        rows[0],
        vec![
            "Zeile",
            "Ergebnis",
            "Betrieb",
            "Person",
            "Kategorie",
            "Labels",
            "Hinweise"
        ]
    );
    assert_eq!(rows.len(), 5);
    let results: Vec<&str> = rows[1..].iter().map(|r| r[1].as_str()).collect();
    assert_eq!(
        results,
        vec![
            "Betrieb",
            "Zusammengefasst",
            "Einzelmitglied",
            "Übersprungen"
        ]
    );
}

#[test]
fn field_keys_roundtrip() {
    for field in ALL_FIELDS {
        assert_eq!(parse_field(field_key(field)), Some(field));
    }
}

#[test]
fn new_person_fields_have_stable_keys() {
    use verwaltung_core::import::mapping::Field;
    for (field, key) in [
        (Field::Salutation, "salutation"),
        (Field::BirthDate, "birth_date"),
        (Field::AhvNumber, "ahv_number"),
        (Field::LabelValues, "label_values"),
        (Field::NotesExtra, "notes_extra"),
    ] {
        assert_eq!(field_key(field), key);
        assert_eq!(parse_field(key), Some(field));
    }
}

#[test]
fn report_export_writes_csv() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let preview = import_preview(&mut s, &sample(dir.path()), None).unwrap();
    let target = dir.path().join("bericht.csv");
    export_report(&preview.report, &target).unwrap();
    let text = String::from_utf8_lossy(&std::fs::read(&target).unwrap()).to_string();
    assert!(text.contains("Zeile;Spalte;Meldung"), "{text}");
}

/// Prüft eine echte (private) Liste lokal: `MV_MUSTERDATEI=<pfad> cargo test -p verwaltung_app
/// --test import musterdatei -- --ignored --nocapture`. Gibt nur Zahlen und Arten von Hinweisen aus.
#[test]
#[ignore]
fn musterdatei() {
    let Ok(file) = std::env::var("MV_MUSTERDATEI") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let file = std::path::PathBuf::from(file);
    let p = import_preview(&mut s, &file, None).unwrap();
    let mut kinds: Vec<String> = p
        .report
        .iter()
        .map(|r| r.message.split(':').next().unwrap_or("").to_string())
        .collect();
    kinds.sort();
    kinds.dedup();
    println!(
        "Zeilen {}, Betriebe {}, zusammengefasst {}, Personen {}, Einzelmitglieder {}, übersprungen {}, Abgleich {:?}",
        p.rows, p.organisations.len(), p.merged, p.persons, p.individuals.len(), p.skipped.len(), p.reconcile_error
    );
    println!(
        "Nicht zugeordnete Spalten: {}",
        p.mapping.iter().filter(|m| *m == "ignore").count()
    );
    println!("Arten von Hinweisen: {kinds:?}");
    println!(
        "Neu: Kategorien {}, Kantonalverbände {}, Funktionen {}, Labels {}",
        p.new_entries.categories.len(),
        p.new_entries.cantonal.len(),
        p.new_entries.functions.len(),
        p.new_entries.labels.len()
    );
    let summary = import_apply(&mut s, &file, p.mapping, Local::now()).unwrap();
    println!(
        "Übernommen: {} Betriebe, {} Personen, {} Einzelmitglieder",
        summary.organisations, summary.persons, summary.individuals
    );
}

#[test]
fn preview_shows_notes_of_merged_rows_without_person() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let path = dir.path().join("abweichung.xlsx");
    let base = |kat: &'static str| {
        vec![
            ("Firma", "Beck AG"),
            ("Adresse", "Weg 1"),
            ("PLZ", "9000"),
            ("Kategorie", kat),
        ]
    };
    write_xlsx(
        &path,
        &LIST_HEADERS,
        &[
            row(&base("Mitglied mit Geschäft")),
            row(&base("Kein Mitglied")),
        ],
    );
    let p = import_preview(&mut s, &path, None).unwrap();
    let notes = &p.organisations[0].notes;
    assert!(
        notes
            .iter()
            .any(|n| n.contains("Abweichende Angabe für Kategorie")),
        "{notes:?}"
    );
}

#[test]
fn preview_shows_org_notes_only_once() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let path = dir.path().join("zwei.xlsx");
    let person = |name: &'static str| {
        vec![
            ("Firma", "Beck AG"),
            ("Name", name),
            ("Adresse", "Weg 1"),
            ("PLZ", "9000"),
        ]
    };
    write_xlsx(
        &path,
        &LIST_HEADERS,
        &[row(&person("Keller")), row(&person("Huber"))],
    );
    let p = import_preview(&mut s, &path, None).unwrap();
    let org = &p.organisations[0];
    assert!(
        org.notes.iter().any(|n| n.contains("zusammengefasst")),
        "{:?}",
        org.notes
    );
    let first = &org.persons[0];
    assert!(
        first.notes.iter().all(|n| !org.notes.contains(n)),
        "doppelt: {:?}",
        first.notes
    );
}

#[test]
fn csv_with_new_headers_is_previewed_and_applied() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let file = dir.path().join("liste.csv");
    std::fs::write(
        &file,
        "\u{feff}OBC-ID;Kt;Mit Geschäft;Immog;Firma;Nachname;Vorname;Strasse;PLZ;Ort\r\n\
         OBC-1;SG;FALSCH;WAHR;Muster Immobilien AG;Muster;Max;Weg 1;9000;St. Gallen\r\n",
    )
    .unwrap();
    let p = import_preview(&mut s, &file, None).unwrap();
    assert!(p.mapping.iter().all(|k| k != "ignore"), "{:?}", p.mapping);
    assert_eq!(p.mapping[3], "cat_real_estate");
    assert_eq!(p.organisations.len(), 1);
    assert_eq!(p.persons, 1);
    let summary = import_apply(&mut s, &file, p.mapping, Local::now()).unwrap();
    assert_eq!(summary.organisations, 1);
    let cats = s
        .read(|c| lookups::list(c, LookupKind::MembershipCategory))
        .unwrap();
    assert!(cats.iter().any(|c| c.name == "Immobiliengesellschaft"));
}

#[test]
fn import_reports_same_name_persons() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let path = dir.path().join("doppelt.xlsx");
    let rows = vec![
        row(&[
            ("Firma", "Beck AG"),
            ("PLZ", "9000"),
            ("Name", "Müller"),
            ("Vorname", "Hans"),
        ]),
        row(&[
            ("Firma", "Brot GmbH"),
            ("PLZ", "9001"),
            ("Name", "Müller"),
            ("Vorname", "Hans"),
        ]),
    ];
    write_xlsx(&path, &LIST_HEADERS, &rows);
    let preview = import_preview(&mut s, &path, None).unwrap();
    let summary = import_apply(&mut s, &path, preview.mapping, Local::now()).unwrap();
    assert_eq!(summary.same_name_persons, 2);
}

// --- Personen hinzufügen (Modus „Personen“) ---

mod persons {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    use chrono::{Local, NaiveDate};
    use verwaltung_app::commands::import::{import_undo, UNDO_INVALID};
    use verwaltung_app::commands::import_persons::{
        persons_import_apply, persons_import_preview, NO_PERSONS,
    };
    use verwaltung_app::session::{Session, READ_ONLY};
    use verwaltung_core::import::matching::Decision;
    use verwaltung_core::import::persons_plan::{value_key, LabelMap};
    use verwaltung_core::model::AppliesTo;
    use verwaltung_core::repo::persons::{self, PersonInput};
    use verwaltung_core::repo::{labels, organisations};

    use super::{db_path, fresh_session, who, write_xlsx};

    const HEADERS: [&str; 6] = ["Name", "Vorname", "Ort", "AHV", "Geburtsdatum", "Gruppe"];
    const MAPPING: [&str; 6] = [
        "last_name",
        "first_name",
        "city",
        "ahv_number",
        "birth_date",
        "label_values",
    ];

    fn mapping() -> Vec<String> {
        MAPPING.iter().map(|m| m.to_string()).collect()
    }

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()
    }

    /// Anna Muster (gibt es schon), Ben Neu, Zeile ohne Nachname.
    fn list(dir: &Path) -> PathBuf {
        let path = dir.join("personen.xlsx");
        write_xlsx(
            &path,
            &HEADERS,
            &[
                vec![
                    "Muster",
                    "Anna",
                    "Bern",
                    "756.1234.5678.97",
                    "1.2.1980",
                    "B",
                ],
                vec!["Neu", "Ben", "Thun", "", "", "C"],
                vec!["", "Ohne", "Ort", "", "", ""],
            ],
        );
        path
    }

    fn with_existing(dir: &Path) -> Session {
        let mut s = fresh_session(dir);
        s.write(|c| {
            persons::create(
                c,
                &PersonInput {
                    first_name: Some("Anna".into()),
                    last_name: "Muster".into(),
                    ..Default::default()
                },
            )
        })
        .unwrap();
        s
    }

    fn person_count(s: &Session) -> usize {
        s.read(persons::list).unwrap().len()
    }

    #[test]
    fn preview_has_matches_values_and_no_sensitive_fields() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = with_existing(dir.path());
        let (group, label) = s
            .write(|c| {
                let g = labels::create_group(c, "Kommission", AppliesTo::Person)?;
                let l = labels::create_label(c, g.id, "Vorstand")?;
                let o = labels::create_group(c, "Nur Betriebe", AppliesTo::Organisation)?;
                labels::create_label(c, o.id, "Versteckt")?;
                Ok((g, l))
            })
            .unwrap();
        let mut map = LabelMap::new();
        map.insert(value_key("B"), vec![label.id]);
        let default =
            persons_import_preview(&s, &list(dir.path()), None, map.clone(), today()).unwrap();
        assert_eq!(
            default.mapping,
            vec![
                "last_name",
                "first_name",
                "city",
                "ignore",
                "birth_date",
                "ignore"
            ]
        );
        let p =
            persons_import_preview(&s, &list(dir.path()), Some(mapping()), map, today()).unwrap();
        assert_eq!(p.rows, 3);
        assert_eq!(p.mapping, mapping());
        assert_eq!(p.persons.len(), 2);
        assert_eq!(p.persons[0].name, "Anna Muster");
        assert_eq!(p.persons[0].city.as_deref(), Some("Bern"));
        assert_eq!(p.skipped.len(), 1);
        assert_eq!(p.matches.len(), 1);
        assert_eq!(p.matches[0].line, 2);
        let json = serde_json::to_string(&p).unwrap();
        assert!(!json.contains("756."), "AHV im Vorschau-DTO: {json}");
        assert!(!json.contains("1980"), "Geburtsdatum im Vorschau-DTO");
        let shown: Vec<&str> = p.label_options.iter().map(|o| o.display.as_str()).collect();
        assert!(shown.contains(&format!("{}: Vorstand", group.name).as_str()));
        assert!(!shown.contains(&"Nur Betriebe: Versteckt"));
    }

    #[test]
    fn preview_with_values_assigns_labels_to_rows() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = with_existing(dir.path());
        let label = s
            .write(|c| {
                let g = labels::create_group(c, "Kommission", AppliesTo::Both)?;
                labels::create_label(c, g.id, "Vorstand")
            })
            .unwrap();
        let mut map = LabelMap::new();
        map.insert(value_key("B"), vec![label.id]);
        let p =
            persons_import_preview(&s, &list(dir.path()), Some(mapping()), map, today()).unwrap();
        assert_eq!(p.persons[0].labels, vec!["Kommission: Vorstand"]);
        assert!(p.persons[1].labels.is_empty());
        assert_eq!(p.values.len(), 2);
        assert_eq!(p.values[0].rows, 1);
    }

    #[test]
    fn mapping_with_organisation_field_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let s = fresh_session(dir.path());
        let mut bad = mapping();
        bad[2] = "company".into();
        let err =
            persons_import_preview(&s, &list(dir.path()), Some(bad), LabelMap::new(), today())
                .unwrap_err();
        assert_eq!(err.0, "Die Zuordnung passt nicht zur Datei.");
    }

    #[test]
    fn apply_into_non_empty_file_then_undo_restores_state() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = with_existing(dir.path());
        s.write(|c| organisations::create(c, &super::org_input("Beck AG")))
            .unwrap();
        let file = list(dir.path());
        let preview =
            persons_import_preview(&s, &file, Some(mapping()), LabelMap::new(), today()).unwrap();
        assert_eq!(preview.matches.len(), 1);
        let decisions: BTreeMap<usize, Decision> =
            [(preview.matches[0].line, preview.matches[0].default)].into();
        let summary = persons_import_apply(
            &mut s,
            &file,
            mapping(),
            LabelMap::new(),
            decisions,
            Local::now(),
        )
        .unwrap();
        assert_eq!((summary.created, summary.merged), (1, 1));
        assert!(summary.group_created);
        assert!(Path::new(&summary.undo_backup).exists());
        assert_eq!(person_count(&s), 2);
        import_undo(&mut s, Path::new(&summary.undo_backup), Local::now()).unwrap();
        assert_eq!(person_count(&s), 1);
        assert_eq!(s.read(organisations::list).unwrap().len(), 1);
    }

    #[test]
    fn undo_is_gone_after_another_write() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = with_existing(dir.path());
        let file = list(dir.path());
        let summary = persons_import_apply(
            &mut s,
            &file,
            mapping(),
            LabelMap::new(),
            BTreeMap::new(),
            Local::now(),
        )
        .unwrap();
        s.write(|c| {
            persons::create(
                c,
                &PersonInput {
                    last_name: "Später".into(),
                    ..Default::default()
                },
            )
        })
        .unwrap();
        let err = import_undo(&mut s, Path::new(&summary.undo_backup), Local::now()).unwrap_err();
        assert_eq!(err.0, UNDO_INVALID);
        assert_eq!(person_count(&s), 4);
    }

    #[test]
    fn apply_is_refused_read_only() {
        let dir = tempfile::tempdir().unwrap();
        let _anna = fresh_session(dir.path());
        let mut ben = Session::default();
        ben.open(&db_path(dir.path()), &who("ben")).unwrap();
        let err = persons_import_apply(
            &mut ben,
            &list(dir.path()),
            mapping(),
            LabelMap::new(),
            BTreeMap::new(),
            Local::now(),
        )
        .unwrap_err();
        assert_eq!(err.0, READ_ONLY);
    }

    #[test]
    fn apply_refuses_a_list_without_persons() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = with_existing(dir.path());
        let groups_before = s.read(labels::list_groups).unwrap().len();
        let path = dir.path().join("leer.xlsx");
        write_xlsx(&path, &HEADERS, &[vec!["", "Ohne", "Ort", "", "", ""]]);
        let err = persons_import_apply(
            &mut s,
            &path,
            mapping(),
            LabelMap::new(),
            BTreeMap::new(),
            Local::now(),
        )
        .unwrap_err();
        assert_eq!(err.0, NO_PERSONS);
        assert_eq!(err.0, "Die Liste enthält keine Personen zum Hinzufügen.");
        assert_eq!(s.read(labels::list_groups).unwrap().len(), groups_before);
        assert_eq!(person_count(&s), 1);
    }
}
