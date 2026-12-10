mod common;
use common::test_conn;
use verwaltung_core::error::CoreError;
use verwaltung_core::repo::persons::{self, PersonInput};

fn input(first: Option<&str>, last: &str) -> PersonInput {
    PersonInput {
        first_name: first.map(String::from),
        last_name: last.into(),
        ..Default::default()
    }
}

#[test]
fn person_display_name() {
    let conn = test_conn();
    let p = persons::create(&conn, &input(Some(" Anna "), "Beispiel")).unwrap();
    assert_eq!(p.display_name(), "Anna Beispiel");
    let q = persons::create(&conn, &input(None, "Muster")).unwrap();
    assert_eq!(q.display_name(), "Muster");
}

#[test]
fn person_create_update_get_delete() {
    let conn = test_conn();
    let p = persons::create(
        &conn,
        &PersonInput {
            compensation: Some("CHF 300 / Prüfungstag".into()),
            ..input(Some("Hans"), "Muster")
        },
    )
    .unwrap();
    assert_eq!(p.compensation.as_deref(), Some("CHF 300 / Prüfungstag"));
    let u = persons::update(
        &conn,
        p.id,
        &PersonInput {
            city: Some("Thun".into()),
            ..input(Some("Hans"), "Müller")
        },
    )
    .unwrap();
    assert_eq!(u.last_name, "Müller");
    assert_eq!(u.compensation, None);
    let st: String = conn
        .query_row("SELECT search_text FROM persons", [], |r| r.get(0))
        .unwrap();
    assert_eq!(st, "hans müller thun");
    assert_eq!(persons::list(&conn).unwrap().len(), 1);
    persons::delete(&conn, p.id).unwrap();
    assert!(matches!(
        persons::get(&conn, p.id),
        Err(CoreError::NotFound { .. })
    ));
}

#[test]
fn empty_last_name_rejected() {
    let conn = test_conn();
    assert!(matches!(
        persons::create(&conn, &input(Some("A"), " ")),
        Err(CoreError::Validation(_))
    ));
}

#[test]
fn create_stores_birth_date_and_normalized_ahv() {
    let conn = test_conn();
    let p = persons::create(
        &conn,
        &PersonInput {
            birth_date: Some(common::d(1980, 2, 29)),
            ahv_number: Some(" 7561234567897 ".into()),
            ..input(Some("Anna"), "Beispiel")
        },
    )
    .unwrap();
    assert_eq!(p.birth_date, Some(common::d(1980, 2, 29)));
    assert_eq!(p.ahv_number.as_deref(), Some("756.1234.5678.97"));
    let raw: String = conn
        .query_row("SELECT birth_date FROM persons", [], |r| r.get(0))
        .unwrap();
    assert_eq!(raw, "1980-02-29");
    let u = persons::update(
        &conn,
        p.id,
        &PersonInput {
            ahv_number: Some("   ".into()),
            ..input(Some("Anna"), "Beispiel")
        },
    )
    .unwrap();
    assert_eq!(u.birth_date, None);
    assert_eq!(u.ahv_number, None);
}

#[test]
fn search_does_not_find_ahv() {
    use verwaltung_core::query::filter::{search, Filter};
    let conn = test_conn();
    persons::create(
        &conn,
        &PersonInput {
            ahv_number: Some("7561234567897".into()),
            ..input(Some("Anna"), "Beispiel")
        },
    )
    .unwrap();
    let st: String = conn
        .query_row("SELECT search_text FROM persons", [], |r| r.get(0))
        .unwrap();
    assert_eq!(st, "anna beispiel");
    for q in ["1234", "756.1234", "7561234567897"] {
        let filter = Filter {
            text: Some(q.into()),
            ..Default::default()
        };
        assert!(
            search(&conn, &filter, common::d(2026, 6, 1))
                .unwrap()
                .is_empty(),
            "{q}"
        );
    }
}
