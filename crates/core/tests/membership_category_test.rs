//! Kategorie eines Mitglieds ändern (im Eintrag und für viele auf einmal).
mod common;
use common::{d, function, raw_org, raw_person, test_conn};
use rusqlite::Connection;
use verwaltung_core::model::{LookupKind, MemberRef};
use verwaltung_core::repo::affiliations::{self, AffiliationInput};
use verwaltung_core::repo::lookups;
use verwaltung_core::repo::memberships::{self, CategoryChange, MembershipInput};

fn today() -> chrono::NaiveDate {
    d(2026, 12, 2)
}

fn category(conn: &Connection, name: &str) -> i64 {
    lookups::create(conn, LookupKind::MembershipCategory, name)
        .unwrap()
        .id
}

fn member(
    conn: &Connection,
    m: MemberRef,
    cat: Option<i64>,
    left: Option<chrono::NaiveDate>,
) -> i64 {
    memberships::create(
        conn,
        &MembershipInput {
            member: m,
            category_id: cat,
            joined_on: Some(d(2000, 1, 1)),
            left_on: left,
        },
    )
    .unwrap()
    .id
}

#[test]
fn active_membership_gets_new_category_and_past_ones_stay() {
    let conn = test_conn();
    let (alt, neu) = (category(&conn, "Alt"), category(&conn, "Neu"));
    let org = MemberRef::Organisation(raw_org(&conn, "A"));
    let past = member(&conn, org, Some(alt), Some(d(2010, 1, 1)));
    let active = member(&conn, org, Some(alt), None);
    assert_eq!(
        memberships::set_category(&conn, &org, Some(neu), today()).unwrap(),
        CategoryChange::Changed
    );
    assert_eq!(
        memberships::get(&conn, active).unwrap().category_id,
        Some(neu)
    );
    assert_eq!(
        memberships::get(&conn, active).unwrap().joined_on,
        Some(d(2000, 1, 1))
    );
    assert_eq!(
        memberships::get(&conn, past).unwrap().category_id,
        Some(alt)
    );
}

#[test]
fn organisation_without_membership_gets_one() {
    let conn = test_conn();
    let neu = category(&conn, "Neu");
    let org = MemberRef::Organisation(raw_org(&conn, "A"));
    assert_eq!(
        memberships::set_category(&conn, &org, Some(neu), today()).unwrap(),
        CategoryChange::Created
    );
    let list = memberships::for_member(&conn, &org).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].category_id, Some(neu));
    assert_eq!(list[0].joined_on, None);
}

#[test]
fn individual_without_membership_gets_one() {
    let conn = test_conn();
    let neu = category(&conn, "Neu");
    let p = MemberRef::Person(raw_person(&conn, "Einzeln"));
    assert_eq!(
        memberships::set_category(&conn, &p, Some(neu), today()).unwrap(),
        CategoryChange::Created
    );
}

#[test]
fn person_of_a_current_organisation_is_skipped() {
    let conn = test_conn();
    let neu = category(&conn, "Neu");
    let org = raw_org(&conn, "A");
    let p = raw_person(&conn, "Kontakt");
    affiliations::create(
        &conn,
        &AffiliationInput {
            person_id: p,
            organisation_id: org,
            function_id: function(&conn, "Inhaber"),
            valid_from: None,
            valid_to: None,
        },
    )
    .unwrap();
    let p = MemberRef::Person(p);
    assert_eq!(
        memberships::set_category(&conn, &p, Some(neu), today()).unwrap(),
        CategoryChange::Skipped
    );
    assert!(memberships::for_member(&conn, &p).unwrap().is_empty());
}

#[test]
fn exited_member_is_skipped() {
    let conn = test_conn();
    let (alt, neu) = (category(&conn, "Alt"), category(&conn, "Neu"));
    let org = MemberRef::Organisation(raw_org(&conn, "A"));
    let past = member(&conn, org, Some(alt), Some(d(2020, 1, 1)));
    assert_eq!(
        memberships::set_category(&conn, &org, Some(neu), today()).unwrap(),
        CategoryChange::Skipped
    );
    assert_eq!(
        memberships::get(&conn, past).unwrap().category_id,
        Some(alt)
    );
}
