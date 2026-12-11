mod common;
use chrono::NaiveDate;
use common::{count, test_conn};
use rusqlite::Connection;
use verwaltung_core::db::SCHEMA_VERSION;
use verwaltung_core::error::CoreError;
use verwaltung_core::query::filter::{search, Filter};
use verwaltung_core::repo::org_emails;
use verwaltung_core::repo::organisations::{self, OrganisationInput};

fn org(conn: &Connection, mail: Option<&str>) -> i64 {
    organisations::create(
        conn,
        &OrganisationInput {
            name: "Beck am Bach".into(),
            email: mail.map(String::from),
            ..Default::default()
        },
    )
    .unwrap()
    .id
}

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()
}

fn message(err: CoreError) -> String {
    match err {
        CoreError::Validation(m) => m,
        other => panic!("Validierungsfehler erwartet, war {other:?}"),
    }
}

#[test]
fn schema_has_version_seven() {
    assert_eq!(SCHEMA_VERSION, 7);
}

#[test]
fn add_lists_in_order_with_label() {
    let conn = test_conn();
    let id = org(&conn, Some("info@beck.test"));
    org_emails::add(&conn, id, " laden@beck.test ", Some("Laden")).unwrap();
    org_emails::add(&conn, id, "buchhaltung@beck.test", Some(" Rechnung ")).unwrap();
    let list = org_emails::list(&conn, id).unwrap();
    let pairs: Vec<(&str, Option<&str>)> = list
        .iter()
        .map(|e| (e.address.as_str(), e.label.as_deref()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("laden@beck.test", Some("Laden")),
            ("buchhaltung@beck.test", Some("Rechnung"))
        ]
    );
    assert_eq!(
        org_emails::all_addresses(&conn, id).unwrap(),
        vec!["info@beck.test", "laden@beck.test", "buchhaltung@beck.test"]
    );
}

#[test]
fn add_rejects_without_at() {
    let conn = test_conn();
    let id = org(&conn, None);
    let err = org_emails::add(&conn, id, "keine-mail", None).unwrap_err();
    assert_eq!(message(err), "Bitte eine gültige Mailadresse eingeben.");
}

#[test]
fn add_rejects_duplicate_ignoring_case() {
    let conn = test_conn();
    let id = org(&conn, Some("info@beck.test"));
    let err = org_emails::add(&conn, id, "INFO@beck.test", None).unwrap_err();
    assert_eq!(message(err), "Diese Mail ist beim Betrieb bereits erfasst.");
    org_emails::add(&conn, id, "laden@beck.test", None).unwrap();
    let err = org_emails::add(&conn, id, "Laden@Beck.test", None).unwrap_err();
    assert_eq!(message(err), "Diese Mail ist beim Betrieb bereits erfasst.");
}

#[test]
fn add_to_unknown_org_is_not_found() {
    let conn = test_conn();
    assert!(matches!(
        org_emails::add(&conn, 999, "a@b.test", None),
        Err(CoreError::NotFound { .. })
    ));
}

#[test]
fn update_and_remove() {
    let conn = test_conn();
    let id = org(&conn, None);
    let e = org_emails::add(&conn, id, "a@beck.test", None).unwrap();
    let e = org_emails::update(&conn, e.id, "b@beck.test", Some("Kurse")).unwrap();
    assert_eq!(e.address, "b@beck.test");
    assert_eq!(e.label.as_deref(), Some("Kurse"));
    org_emails::remove(&conn, e.id).unwrap();
    assert!(org_emails::list(&conn, id).unwrap().is_empty());
}

#[test]
fn make_main_swaps_address_and_label() {
    let conn = test_conn();
    let id = organisations::create(
        &conn,
        &OrganisationInput {
            name: "Beck am Bach".into(),
            email: Some("info@beck.test".into()),
            email_label: Some("Allgemein".into()),
            ..Default::default()
        },
    )
    .unwrap()
    .id;
    let extra = org_emails::add(&conn, id, "laden@beck.test", Some("Laden")).unwrap();
    org_emails::make_main(&conn, extra.id).unwrap();
    let o = organisations::get(&conn, id).unwrap();
    assert_eq!(o.email.as_deref(), Some("laden@beck.test"));
    assert_eq!(o.email_label.as_deref(), Some("Laden"));
    let list = org_emails::list(&conn, id).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].address, "info@beck.test");
    assert_eq!(list[0].label.as_deref(), Some("Allgemein"));
}

#[test]
fn make_main_without_main_moves_mail() {
    let conn = test_conn();
    let id = org(&conn, None);
    let extra = org_emails::add(&conn, id, "laden@beck.test", Some("Laden")).unwrap();
    org_emails::make_main(&conn, extra.id).unwrap();
    let o = organisations::get(&conn, id).unwrap();
    assert_eq!(o.email.as_deref(), Some("laden@beck.test"));
    assert!(org_emails::list(&conn, id).unwrap().is_empty());
}

#[test]
fn search_finds_extra_mail() {
    let conn = test_conn();
    let id = org(&conn, Some("info@beck.test"));
    org_emails::add(&conn, id, "buchhaltung@beck.test", None).unwrap();
    let filter = Filter {
        text: Some("buchhaltung".into()),
        ..Default::default()
    };
    let rows = search(&conn, &filter, today()).unwrap();
    assert_eq!(rows.len(), 1);
    // Auch nach dem Speichern des Betriebs bleibt die weitere Mail auffindbar.
    let o = organisations::get(&conn, id).unwrap();
    organisations::update(
        &conn,
        id,
        &OrganisationInput {
            name: o.name,
            email: o.email,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(search(&conn, &filter, today()).unwrap().len(), 1);
}

#[test]
fn labels_are_distinct_sorted() {
    let conn = test_conn();
    let id = organisations::create(
        &conn,
        &OrganisationInput {
            name: "Beck".into(),
            email: Some("info@beck.test".into()),
            email_label: Some("Rechnung".into()),
            ..Default::default()
        },
    )
    .unwrap()
    .id;
    org_emails::add(&conn, id, "a@beck.test", Some("laden")).unwrap();
    org_emails::add(&conn, id, "b@beck.test", Some("Rechnung")).unwrap();
    assert_eq!(
        org_emails::labels(&conn).unwrap(),
        vec!["laden", "Rechnung"]
    );
}

#[test]
fn deleting_org_removes_mails() {
    let conn = test_conn();
    let id = org(&conn, None);
    org_emails::add(&conn, id, "a@beck.test", None).unwrap();
    organisations::delete(&conn, id).unwrap();
    assert_eq!(count(&conn, "organisation_emails"), 0);
}

fn org_with_notes(conn: &Connection, notes: &str) -> i64 {
    organisations::create(
        conn,
        &OrganisationInput {
            name: "Beck am Bach".into(),
            email: Some("info@beck.test".into()),
            notes: Some(notes.into()),
            ..Default::default()
        },
    )
    .unwrap()
    .id
}

#[test]
fn move_from_notes_moves_only_mail_lines() {
    let conn = test_conn();
    let id = org_with_notes(
        &conn,
        "Lehrbetrieb\nWeitere Mail: a@x.test, b@x.test\nZeile 7: Mail c@x.test",
    );
    assert_eq!(org_emails::notes_candidates(&conn).unwrap(), 1);
    assert_eq!(org_emails::move_from_notes(&conn).unwrap(), 3);
    let list: Vec<String> = org_emails::list(&conn, id)
        .unwrap()
        .into_iter()
        .map(|e| e.address)
        .collect();
    assert_eq!(list, vec!["a@x.test", "b@x.test", "c@x.test"]);
    assert_eq!(
        organisations::get(&conn, id).unwrap().notes.as_deref(),
        Some("Lehrbetrieb")
    );
    assert_eq!(org_emails::notes_candidates(&conn).unwrap(), 0);
}

#[test]
fn move_from_notes_clears_empty_notes() {
    let conn = test_conn();
    let id = org_with_notes(&conn, "Weitere Mail: a@x.test");
    assert_eq!(org_emails::move_from_notes(&conn).unwrap(), 1);
    assert_eq!(organisations::get(&conn, id).unwrap().notes, None);
}

#[test]
fn move_from_notes_keeps_duplicates_as_text() {
    let conn = test_conn();
    let id = org_with_notes(&conn, "Weitere Mail: INFO@beck.test");
    assert_eq!(org_emails::move_from_notes(&conn).unwrap(), 0);
    assert_eq!(
        organisations::get(&conn, id).unwrap().notes.as_deref(),
        Some("Weitere Mail: INFO@beck.test")
    );
    assert_eq!(org_emails::notes_candidates(&conn).unwrap(), 0);
}

#[test]
fn main_mail_may_not_repeat_an_extra() {
    let conn = test_conn();
    let id = org(&conn, Some("info@beck.test"));
    org_emails::add(&conn, id, "laden@beck.test", None).unwrap();
    let err = organisations::update(
        &conn,
        id,
        &OrganisationInput {
            name: "Beck am Bach".into(),
            email: Some("LADEN@beck.test".into()),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(message(err), "Diese Mail ist beim Betrieb bereits erfasst.");
}

#[test]
fn row_without_main_shows_first_extra() {
    let conn = test_conn();
    let id = org(&conn, None);
    org_emails::add(&conn, id, "a@beck.test", None).unwrap();
    org_emails::add(&conn, id, "b@beck.test", None).unwrap();
    let rows = search(&conn, &Filter::default(), today()).unwrap();
    assert_eq!(rows[0].email.as_deref(), Some("a@beck.test"));
    assert_eq!(rows[0].other_emails, vec!["b@beck.test"]);
}

#[test]
fn move_from_notes_leaves_other_notes_untouched() {
    let conn = test_conn();
    let untouched = org_with_notes(&conn, "x");
    let moved = org_with_notes(&conn, "x");
    let raw = |id: i64, notes: &str| {
        conn.execute(
            "UPDATE organisations SET notes = ?1 WHERE id = ?2",
            rusqlite::params![notes, id],
        )
        .unwrap();
    };
    raw(untouched, "Mail nur am Montag\r\nZweite Zeile\r\n");
    raw(moved, "Erste\r\nWeitere Mail: x@y.test\r\nLetzte\r\n");
    org_emails::move_from_notes(&conn).unwrap();
    assert_eq!(
        organisations::get(&conn, untouched)
            .unwrap()
            .notes
            .as_deref(),
        Some("Mail nur am Montag\r\nZweite Zeile\r\n")
    );
    assert_eq!(
        organisations::get(&conn, moved).unwrap().notes.as_deref(),
        Some("Erste\r\nLetzte\r\n")
    );
}
