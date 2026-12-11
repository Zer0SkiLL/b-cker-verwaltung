//! „Personen hinzufügen“: Vorschau, Übernehmen in eine bestehende Datei, Rückgängig.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};
use verwaltung_app::commands::backup::{backup_now, restore_backup};
use verwaltung_app::commands::import::{import_undo, UNDO_INVALID};
use verwaltung_app::commands::import_persons::{
    persons_import_apply, persons_import_preview, NO_PERSONS,
};
use verwaltung_app::session::{Session, READ_ONLY};
use verwaltung_core::import::matching::Decision;
use verwaltung_core::import::persons_plan::{value_key, LabelMap, COMPANY_IGNORED};
use verwaltung_core::model::AppliesTo;
use verwaltung_core::repo::persons::{self, PersonInput};
use verwaltung_core::repo::{labels, organisations};

use common::{db_path, fresh_session, org_input, who, write_xlsx};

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

/// Entscheidungen der Vorschau, wenn Anna Muster (Zeile 2) als neue Person angelegt wird.
fn anna_as_new() -> BTreeMap<usize, Decision> {
    [(2, Decision::New)].into()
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
    let p = persons_import_preview(&s, &list(dir.path()), Some(mapping()), map, today()).unwrap();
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
    let p = persons_import_preview(&s, &list(dir.path()), Some(mapping()), map, today()).unwrap();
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
    let err = persons_import_preview(&s, &list(dir.path()), Some(bad), LabelMap::new(), today())
        .unwrap_err();
    assert_eq!(err.0, "Die Zuordnung passt nicht zur Datei.");
}

#[test]
fn apply_into_non_empty_file_then_undo_restores_state() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = with_existing(dir.path());
    s.write(|c| organisations::create(c, &org_input("Beck AG")))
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
    assert!(!summary.group_foreign);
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
        anna_as_new(),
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

fn company_list(dir: &Path, firma: &str) -> PathBuf {
    let path = dir.join("firma.xlsx");
    write_xlsx(
        &path,
        &["Firma", "Name", "Vorname"],
        &[vec![firma, "Neu", "Ben"]],
    );
    path
}

fn company_notices(report: &[verwaltung_app::commands::import::ReportEntryDto]) -> usize {
    report
        .iter()
        .filter(|r| r.message == COMPANY_IGNORED && r.line == 0)
        .count()
}

#[test]
fn company_column_with_content_is_reported_once_in_preview_and_apply() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let file = company_list(dir.path(), "Beck AG");
    let preview = persons_import_preview(&s, &file, None, LabelMap::new(), today()).unwrap();
    assert_eq!(preview.mapping, vec!["ignore", "last_name", "first_name"]);
    assert_eq!(company_notices(&preview.report), 1);
    assert_eq!(preview.report[0].column.as_deref(), Some("Firma"));
    let summary = persons_import_apply(
        &mut s,
        &file,
        preview.mapping,
        LabelMap::new(),
        BTreeMap::new(),
        Local::now(),
    )
    .unwrap();
    assert_eq!(company_notices(&summary.report), 1);
}

#[test]
fn empty_company_column_is_not_reported() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let file = company_list(dir.path(), "");
    let preview = persons_import_preview(&s, &file, None, LabelMap::new(), today()).unwrap();
    assert_eq!(company_notices(&preview.report), 0);
    let summary = persons_import_apply(
        &mut s,
        &file,
        preview.mapping,
        LabelMap::new(),
        BTreeMap::new(),
        Local::now(),
    )
    .unwrap();
    assert_eq!(company_notices(&summary.report), 0);
}

#[test]
fn candidate_birth_date_is_shown_but_not_the_rows_own_data() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    s.write(|c| {
        persons::create(
            c,
            &PersonInput {
                first_name: Some("Anna".into()),
                last_name: "Muster".into(),
                birth_date: NaiveDate::from_ymd_opt(1975, 3, 4),
                ..Default::default()
            },
        )
    })
    .unwrap();
    let p = persons_import_preview(
        &s,
        &list(dir.path()),
        Some(mapping()),
        LabelMap::new(),
        today(),
    )
    .unwrap();
    let json = serde_json::to_value(&p).unwrap();
    assert_eq!(
        json["matches"][0]["candidates"][0]["birthDate"],
        "1975-03-04"
    );
    let text = json.to_string();
    assert!(!text.contains("1980"), "Geburtsdatum der Zeile: {text}");
    assert!(!text.contains("756."), "AHV der Zeile: {text}");
}

#[test]
fn undo_is_gone_after_restoring_another_backup() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = with_existing(dir.path());
    let other = backup_now(&mut s, Local::now()).unwrap().local;
    let summary = persons_import_apply(
        &mut s,
        &list(dir.path()),
        mapping(),
        LabelMap::new(),
        anna_as_new(),
        Local::now(),
    )
    .unwrap();
    restore_backup(&mut s, Path::new(&other), Local::now()).unwrap();
    let err = import_undo(&mut s, Path::new(&summary.undo_backup), Local::now()).unwrap_err();
    assert_eq!(err.0, UNDO_INVALID);
}

#[test]
fn undo_is_gone_after_taking_over_the_lock() {
    let dir = tempfile::tempdir().unwrap();
    let mut anna = with_existing(dir.path());
    let summary = persons_import_apply(
        &mut anna,
        &list(dir.path()),
        mapping(),
        LabelMap::new(),
        anna_as_new(),
        Local::now(),
    )
    .unwrap();
    let mut ben = Session::default();
    ben.open(&db_path(dir.path()), &who("ben")).unwrap();
    ben.take_over(&who("ben")).unwrap();
    anna.take_over(&who("anna")).unwrap();
    let err = import_undo(&mut anna, Path::new(&summary.undo_backup), Local::now()).unwrap_err();
    assert_eq!(err.0, UNDO_INVALID);
}
