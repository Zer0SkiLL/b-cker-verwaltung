//! „Personen hinzufügen“ übernehmen: anlegen, ergänzen, Import-Label und Import-Gruppe.
mod common;
use std::collections::BTreeMap;

use chrono::NaiveDate;
use common::{count, d, test_conn};
use rusqlite::Connection;
use verwaltung_core::import::matching::Decision;
use verwaltung_core::import::persons_apply::{apply_persons, PersonsSummary};
use verwaltung_core::import::persons_plan::{PersonsPlan, PlannedRow};
use verwaltung_core::model::{AppliesTo, MemberRef};
use verwaltung_core::query::filter::Filter;
use verwaltung_core::query::saved_groups;
use verwaltung_core::repo::persons::{self, PersonInput};
use verwaltung_core::repo::{assignments, labels};
use verwaltung_core::CoreError;

const IMPORT_NAME: &str = "Import vom 10.12.2026";
const AHV_OLD: &str = "756.1234.5678.97";
const AHV_NEW: &str = "756.9999.8888.77";

fn today() -> NaiveDate {
    d(2026, 12, 10)
}

fn input(first: &str, last: &str) -> PersonInput {
    PersonInput {
        first_name: Some(first.into()),
        last_name: last.into(),
        ..Default::default()
    }
}

fn row(line: usize, input: PersonInput) -> PlannedRow {
    PlannedRow {
        line,
        input,
        label_ids: vec![],
        extra_notes: vec![],
    }
}

fn plan(rows: Vec<PlannedRow>) -> PersonsPlan {
    PersonsPlan {
        data_rows: rows.len(),
        rows,
        ..Default::default()
    }
}

fn run(
    conn: &mut Connection,
    plan: &PersonsPlan,
    decisions: &[(usize, Decision)],
) -> PersonsSummary {
    let map: BTreeMap<usize, Decision> = decisions.iter().copied().collect();
    apply_persons(conn, plan, &map, today()).unwrap()
}

fn messages(summary: &PersonsSummary) -> Vec<String> {
    summary.report.iter().map(|r| r.message.clone()).collect()
}

fn import_label(conn: &Connection) -> i64 {
    let group = labels::list_groups(conn)
        .unwrap()
        .into_iter()
        .find(|g| g.name == "Importe")
        .expect("Gruppe Importe");
    labels::list_labels(conn, group.id)
        .unwrap()
        .into_iter()
        .find(|l| l.name == IMPORT_NAME)
        .expect("Import-Label")
        .id
}

fn label_ids_of(conn: &Connection, person_id: i64) -> Vec<i64> {
    assignments::for_target(conn, &MemberRef::Person(person_id))
        .unwrap()
        .iter()
        .map(|a| a.label_id)
        .collect()
}

fn find_person(conn: &Connection, last: &str) -> persons::Person {
    persons::list(conn)
        .unwrap()
        .into_iter()
        .find(|p| p.last_name == last)
        .unwrap_or_else(|| panic!("Person {last} fehlt"))
}

#[test]
fn creates_persons_with_their_labels_and_the_import_label() {
    let mut conn = test_conn();
    let group = labels::create_group(&conn, "Experten", AppliesTo::Person).unwrap();
    let baeckerei = labels::create_label(&conn, group.id, "Bäckerei").unwrap();
    let mut first = row(2, input("Anna", "Muster"));
    first.label_ids = vec![baeckerei.id];
    let second = row(3, input("Beat", "Meier"));
    let summary = run(&mut conn, &plan(vec![first, second]), &[]);

    assert_eq!((summary.created, summary.merged), (2, 0));
    assert_eq!(summary.label_name, IMPORT_NAME);
    assert_eq!(count(&conn, "persons"), 2);
    let import = import_label(&conn);
    let anna = find_person(&conn, "Muster");
    let beat = find_person(&conn, "Meier");
    assert_eq!(label_ids_of(&conn, anna.id), vec![baeckerei.id, import]);
    assert_eq!(label_ids_of(&conn, beat.id), vec![import]);
    let importe = labels::list_groups(&conn)
        .unwrap()
        .into_iter()
        .find(|g| g.name == "Importe")
        .unwrap();
    assert_eq!(importe.applies_to, AppliesTo::Person);
}

#[test]
fn creates_a_saved_group_with_the_import_label_filter() {
    let mut conn = test_conn();
    let summary = run(&mut conn, &plan(vec![row(2, input("Anna", "Muster"))]), &[]);
    assert!(summary.group_created);
    assert!(!summary.group_foreign);
    assert_eq!(
        saved_groups::list(&conn).unwrap(),
        vec![(summary.group_id, IMPORT_NAME.to_string())]
    );
    let filter = saved_groups::load(&conn, summary.group_id).unwrap();
    assert_eq!(
        filter,
        Filter {
            label_ids: vec![import_label(&conn)],
            ..Default::default()
        }
    );
}

#[test]
fn merge_fills_empty_fields_and_keeps_different_ones() {
    let mut conn = test_conn();
    let existing = persons::create(
        &conn,
        &PersonInput {
            street: Some("Altstrasse 1".into()),
            city: Some("BERN".into()),
            birth_date: Some(d(1975, 6, 5)),
            ahv_number: Some(AHV_OLD.into()),
            ..input("Anna", "Muster")
        },
    )
    .unwrap();
    let list_row = row(
        2,
        PersonInput {
            salutation: Some("Frau".into()),
            street: Some("Neustrasse 2".into()),
            zip: Some("3000".into()),
            city: Some("  bern ".into()),
            email: Some("anna@example.invalid".into()),
            birth_date: Some(d(1980, 2, 1)),
            ahv_number: Some(AHV_NEW.into()),
            ..input("Anna", "Muster")
        },
    );
    let summary = run(
        &mut conn,
        &plan(vec![list_row]),
        &[(2, Decision::Merge { id: existing.id })],
    );

    assert_eq!((summary.created, summary.merged), (0, 1));
    let after = persons::get(&conn, existing.id).unwrap();
    assert_eq!(after.salutation.as_deref(), Some("Frau"));
    // Strasse, PLZ und Ort sind eine Einheit: die bisherige Adresse bleibt ganz, die PLZ wird nicht ergänzt.
    assert_eq!(after.zip, None);
    assert_eq!(after.email.as_deref(), Some("anna@example.invalid"));
    assert_eq!(after.street.as_deref(), Some("Altstrasse 1"));
    assert_eq!(after.city.as_deref(), Some("BERN"));
    assert_eq!(after.birth_date, Some(d(1975, 6, 5)));
    assert_eq!(after.ahv_number.as_deref(), Some(AHV_OLD));
    assert_eq!(count(&conn, "persons"), 1);
    assert_eq!(
        messages(&summary),
        vec![
            "Adresse: in der Liste Neustrasse 2, 3000 bern, behalten Altstrasse 1, BERN"
                .to_string(),
            "Geburtsdatum: in der Liste 01.02.1980, behalten 05.06.1975".to_string(),
            "AHV-Nummer: in der Liste abweichend, bisherige behalten".to_string(),
        ]
    );
    assert!(summary.report.iter().all(|r| r.line == 2));
}

fn merge_address(existing: PersonInput, from_list: PersonInput) -> (persons::Person, Vec<String>) {
    let mut conn = test_conn();
    let person = persons::create(&conn, &existing).unwrap();
    let summary = run(
        &mut conn,
        &plan(vec![row(2, from_list)]),
        &[(2, Decision::Merge { id: person.id })],
    );
    (persons::get(&conn, person.id).unwrap(), messages(&summary))
}

#[test]
fn address_is_kept_as_a_unit_and_reported_once() {
    let (after, notes) = merge_address(
        PersonInput {
            zip: Some("3000".into()),
            city: Some("Bern".into()),
            ..input("Anna", "Muster")
        },
        PersonInput {
            street: Some("Neustrasse 2".into()),
            zip: Some("8000".into()),
            city: Some("Zürich".into()),
            ..input("Anna", "Muster")
        },
    );
    assert_eq!(after.street, None);
    assert_eq!(after.zip.as_deref(), Some("3000"));
    assert_eq!(after.city.as_deref(), Some("Bern"));
    assert_eq!(
        notes,
        vec!["Adresse: in der Liste Neustrasse 2, 8000 Zürich, behalten 3000 Bern".to_string()]
    );
}

#[test]
fn address_is_filled_when_all_three_parts_are_empty() {
    let (after, notes) = merge_address(
        input("Anna", "Muster"),
        PersonInput {
            street: Some("Neustrasse 2".into()),
            zip: Some("8000".into()),
            city: Some("Zürich".into()),
            ..input("Anna", "Muster")
        },
    );
    assert_eq!(after.street.as_deref(), Some("Neustrasse 2"));
    assert_eq!(after.zip.as_deref(), Some("8000"));
    assert_eq!(after.city.as_deref(), Some("Zürich"));
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn same_address_in_another_case_gives_no_note() {
    let (after, notes) = merge_address(
        PersonInput {
            street: Some("Altstrasse 1".into()),
            zip: Some("3000".into()),
            city: Some("BERN".into()),
            ..input("Anna", "Muster")
        },
        PersonInput {
            street: Some(" altstrasse 1 ".into()),
            zip: Some("3000".into()),
            city: Some("Bern".into()),
            ..input("Anna", "Muster")
        },
    );
    assert_eq!(after.city.as_deref(), Some("BERN"));
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn an_empty_address_in_the_list_gives_no_note() {
    let (after, notes) = merge_address(
        PersonInput {
            city: Some("Bern".into()),
            ..input("Anna", "Muster")
        },
        input("Anna", "Muster"),
    );
    assert_eq!(after.city.as_deref(), Some("Bern"));
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn a_short_note_is_not_swallowed_by_a_longer_existing_line() {
    let mut conn = test_conn();
    let existing = persons::create(
        &conn,
        &PersonInput {
            notes: Some("Bäckerei Muster TG".into()),
            ..input("Anna", "Muster")
        },
    )
    .unwrap();
    let mut list_row = row(2, input("Anna", "Muster"));
    list_row.extra_notes = vec!["TG".into(), "bäckerei muster tg".into()];
    let list = plan(vec![list_row]);
    let decisions = [(2, Decision::Merge { id: existing.id })];
    run(&mut conn, &list, &decisions);
    let expected = "Bäckerei Muster TG\nTG";
    assert_eq!(
        persons::get(&conn, existing.id).unwrap().notes.as_deref(),
        Some(expected)
    );
    run(&mut conn, &list, &decisions);
    assert_eq!(
        persons::get(&conn, existing.id).unwrap().notes.as_deref(),
        Some(expected)
    );
}

#[test]
fn same_ahv_in_another_spelling_gives_no_note() {
    let mut conn = test_conn();
    let existing = persons::create(
        &conn,
        &PersonInput {
            ahv_number: Some(AHV_OLD.into()),
            ..input("Anna", "Muster")
        },
    )
    .unwrap();
    let list_row = row(
        2,
        PersonInput {
            ahv_number: Some("7561234567897".into()),
            ..input("Anna", "Muster")
        },
    );
    let summary = run(
        &mut conn,
        &plan(vec![list_row]),
        &[(2, Decision::Merge { id: existing.id })],
    );
    assert!(summary.report.is_empty());
}

#[test]
fn ahv_digits_never_appear_in_the_report() {
    let mut conn = test_conn();
    let existing = persons::create(
        &conn,
        &PersonInput {
            ahv_number: Some(AHV_OLD.into()),
            ..input("Anna", "Muster")
        },
    )
    .unwrap();
    let list_row = row(
        2,
        PersonInput {
            ahv_number: Some(AHV_NEW.into()),
            ..input("Anna", "Muster")
        },
    );
    let summary = run(
        &mut conn,
        &plan(vec![list_row]),
        &[(2, Decision::Merge { id: existing.id })],
    );
    assert!(!messages(&summary).is_empty());
    for entry in &summary.report {
        let digits: String = entry.message.chars().filter(char::is_ascii_digit).collect();
        assert!(digits.is_empty(), "Ziffern im Bericht: {}", entry.message);
        assert!(!entry.column.as_deref().unwrap_or("").contains("756"));
    }
}

#[test]
fn notes_are_appended_once_even_when_imported_twice() {
    let mut conn = test_conn();
    let existing = persons::create(
        &conn,
        &PersonInput {
            notes: Some("Bisher bekannt".into()),
            ..input("Anna", "Muster")
        },
    )
    .unwrap();
    let mut list_row = row(
        2,
        PersonInput {
            notes: Some("Prüft auch samstags".into()),
            ..input("Anna", "Muster")
        },
    );
    list_row.extra_notes = vec!["Mitglied Verband: Ja".into()];
    let list = plan(vec![list_row]);
    let decisions = [(2, Decision::Merge { id: existing.id })];

    run(&mut conn, &list, &decisions);
    let expected = "Bisher bekannt\nPrüft auch samstags\nMitglied Verband: Ja";
    assert_eq!(
        persons::get(&conn, existing.id).unwrap().notes.as_deref(),
        Some(expected)
    );
    run(&mut conn, &list, &decisions);
    assert_eq!(
        persons::get(&conn, existing.id).unwrap().notes.as_deref(),
        Some(expected)
    );
}

#[test]
fn new_person_gets_notes_and_extra_notes() {
    let mut conn = test_conn();
    let mut list_row = row(
        2,
        PersonInput {
            notes: Some("Eine Zeile".into()),
            ..input("Anna", "Muster")
        },
    );
    list_row.extra_notes = vec!["Verband: X".into()];
    run(&mut conn, &plan(vec![list_row]), &[]);
    assert_eq!(
        find_person(&conn, "Muster").notes.as_deref(),
        Some("Eine Zeile\nVerband: X")
    );
}

#[test]
fn merge_does_not_assign_a_label_twice() {
    let mut conn = test_conn();
    let group = labels::create_group(&conn, "Experten", AppliesTo::Person).unwrap();
    let label = labels::create_label(&conn, group.id, "Bäckerei").unwrap();
    let existing = persons::create(&conn, &input("Anna", "Muster")).unwrap();
    assignments::assign(
        &conn,
        &assignments::AssignmentInput {
            label_id: label.id,
            target: MemberRef::Person(existing.id),
            assigned_on: None,
            note: None,
        },
    )
    .unwrap();
    let mut list_row = row(2, input("Anna", "Muster"));
    list_row.label_ids = vec![label.id, label.id];
    run(
        &mut conn,
        &plan(vec![list_row]),
        &[(2, Decision::Merge { id: existing.id })],
    );
    let import = import_label(&conn);
    assert_eq!(label_ids_of(&conn, existing.id), vec![label.id, import]);
}

#[test]
fn second_import_on_the_same_day_reuses_label_and_group() {
    let mut conn = test_conn();
    let first = run(&mut conn, &plan(vec![row(2, input("Anna", "Muster"))]), &[]);
    assert!(first.group_created);
    let second = run(&mut conn, &plan(vec![row(2, input("Beat", "Meier"))]), &[]);
    assert!(!second.group_created);
    assert!(
        !second.group_foreign,
        "unsere eigene Gruppe ist nicht fremd"
    );
    assert_eq!(second.group_id, first.group_id);
    assert!(second.report.is_empty());
    assert_eq!(count(&conn, "saved_groups"), 1);
    assert_eq!(count(&conn, "labels"), 1);
    assert_eq!(count(&conn, "label_groups"), 1);
    let import = import_label(&conn);
    assert_eq!(
        label_ids_of(&conn, find_person(&conn, "Meier").id),
        vec![import]
    );
}

#[test]
fn import_group_only_for_organisations_becomes_both_with_a_note() {
    let mut conn = test_conn();
    let group = labels::create_group(&conn, "Importe", AppliesTo::Organisation).unwrap();
    let summary = run(&mut conn, &plan(vec![row(2, input("Anna", "Muster"))]), &[]);
    assert_eq!(
        labels::get_group(&conn, group.id).unwrap().applies_to,
        AppliesTo::Both
    );
    assert_eq!(count(&conn, "label_groups"), 1);
    let notes = messages(&summary);
    assert_eq!(notes.len(), 1);
    assert!(
        notes[0].contains("Importe") && notes[0].contains("Betriebe"),
        "{notes:?}"
    );
}

#[test]
fn existing_saved_group_with_the_same_name_stays_unchanged() {
    let mut conn = test_conn();
    let own = Filter {
        text: Some("Muster".into()),
        ..Default::default()
    };
    let id = saved_groups::save(&conn, IMPORT_NAME, &own).unwrap();
    let summary = run(&mut conn, &plan(vec![row(2, input("Anna", "Muster"))]), &[]);
    assert!(!summary.group_created);
    assert!(summary.group_foreign);
    assert_eq!(summary.group_id, id);
    assert_eq!(saved_groups::load(&conn, id).unwrap(), own);
    assert_eq!(count(&conn, "saved_groups"), 1);
    let notes = messages(&summary);
    assert_eq!(notes.len(), 1);
    assert!(
        notes[0].contains(IMPORT_NAME) && notes[0].contains("unverändert"),
        "{notes:?}"
    );
}

#[test]
fn plan_report_is_carried_into_the_summary() {
    let mut conn = test_conn();
    let mut list = plan(vec![row(2, input("Anna", "Muster"))]);
    list.report = vec![verwaltung_core::import::mapping::ReportEntry {
        line: 2,
        column: Some("AHV Nummer".into()),
        message: "AHV-Nummer scheint nicht gültig zu sein.".into(),
    }];
    let summary = run(&mut conn, &list, &[]);
    assert_eq!(
        messages(&summary),
        vec!["AHV-Nummer scheint nicht gültig zu sein.".to_string()]
    );
}

fn table_counts(conn: &Connection) -> Vec<i64> {
    [
        "persons",
        "label_groups",
        "labels",
        "label_assignments",
        "saved_groups",
    ]
    .iter()
    .map(|t| count(conn, t))
    .collect()
}

#[test]
fn candidate_deleted_since_the_preview_fails_and_changes_nothing() {
    let mut conn = test_conn();
    let existing = persons::create(&conn, &input("Anna", "Muster")).unwrap();
    persons::delete(&conn, existing.id).unwrap();
    let before = table_counts(&conn);
    let list = plan(vec![
        row(2, input("Beat", "Meier")),
        row(3, input("Anna", "Muster")),
    ]);
    let decisions: BTreeMap<usize, Decision> = [(3, Decision::Merge { id: existing.id })]
        .into_iter()
        .collect();
    let err = apply_persons(&mut conn, &list, &decisions, today()).unwrap_err();
    match err {
        CoreError::Import(text) => assert_eq!(
            text,
            "Die Adresskartei hat sich seit der Vorschau geändert. Bitte erneut prüfen."
        ),
        other => panic!("falscher Fehler: {other:?}"),
    }
    assert_eq!(table_counts(&conn), before);
}

#[test]
fn person_created_since_the_preview_fails_and_changes_nothing() {
    let mut conn = test_conn();
    let list = plan(vec![row(2, input("Anna", "Muster"))]);
    // Vorschau: kein Treffer, also keine Entscheidung. Danach legt jemand die Person an.
    let decisions: BTreeMap<usize, Decision> = BTreeMap::new();
    persons::create(&conn, &input("Anna", "Muster")).unwrap();
    let before = table_counts(&conn);
    let err = apply_persons(&mut conn, &list, &decisions, today()).unwrap_err();
    match err {
        CoreError::Import(text) => assert_eq!(
            text,
            "Die Adresskartei hat sich seit der Vorschau geändert. Bitte erneut prüfen."
        ),
        other => panic!("falscher Fehler: {other:?}"),
    }
    assert_eq!(table_counts(&conn), before);
}

#[test]
fn a_failure_in_the_middle_rolls_everything_back() {
    let mut conn = test_conn();
    let existing = persons::create(&conn, &input("Anna", "Muster")).unwrap();
    let before = table_counts(&conn);
    let mut broken = row(3, input("Beat", "Meier"));
    broken.label_ids = vec![9999];
    let list = plan(vec![row(2, input("Anna", "Muster")), broken]);
    let decisions: BTreeMap<usize, Decision> = [(2, Decision::Merge { id: existing.id })]
        .into_iter()
        .collect();
    assert!(apply_persons(&mut conn, &list, &decisions, today()).is_err());
    assert_eq!(table_counts(&conn), before);
}
