mod common;
use common::{d, function, raw_org, raw_person, test_conn};
use rusqlite::Connection;
use verwaltung_core::model::MemberRef;
use verwaltung_core::query::filter::{EntryKind, Filter, MembershipStatus};
use verwaltung_core::query::recipients::{self, ChoiceInput};
use verwaltung_core::query::saved_groups;
use verwaltung_core::repo::affiliations::{self, AffiliationInput};
use verwaltung_core::repo::appointments::fill;
use verwaltung_core::repo::memberships::{self, MembershipInput};
use verwaltung_core::repo::org_emails;
use verwaltung_core::repo::teams;

fn today() -> chrono::NaiveDate {
    d(2026, 12, 2)
}

fn sorted(mut ids: Vec<i64>) -> Vec<i64> {
    ids.sort();
    ids
}

#[test]
fn team_people_returns_all_members() {
    let conn = test_conn();
    let team = teams::create(&conn, "Vorstand", None).unwrap().id;
    let a = raw_person(&conn, "Anna");
    let b = raw_person(&conn, "Beat");
    teams::add_member(&conn, team, a, Some("Präsidentin")).unwrap();
    teams::add_member(&conn, team, b, None).unwrap();
    let ids = fill::team_people(&conn, team).unwrap();
    assert_eq!(ids, vec![a, b]);
}

fn link(conn: &Connection, person_id: i64, organisation_id: i64) {
    affiliations::create(
        conn,
        &AffiliationInput {
            person_id,
            organisation_id,
            function_id: function(conn, "Inhaber"),
            valid_from: None,
            valid_to: None,
        },
    )
    .unwrap();
}

#[test]
fn group_people_takes_persons_and_chosen_recipients() {
    let conn = test_conn();
    let p1 = raw_person(&conn, "Eins");
    let p2 = raw_person(&conn, "Zwei");
    let b1 = raw_org(&conn, "Betrieb Eins");
    let b2 = raw_org(&conn, "Betrieb Zwei");
    let b3 = raw_org(&conn, "Betrieb Drei");
    link(&conn, p2, b1);
    let mail = org_emails::add(&conn, b2, "laden@zwei.test", None)
        .unwrap()
        .id;
    let group = saved_groups::save(&conn, "Alle", &Filter::default()).unwrap();
    recipients::set(
        &conn,
        group,
        &[
            (b1, ChoiceInput::Person { id: p2 }),
            (b2, ChoiceInput::Email { id: mail }),
        ],
    )
    .unwrap();
    let _ = b3;
    let result = fill::group_people(&conn, group, today()).unwrap();
    assert_eq!(sorted(result.person_ids), vec![p1, p2]);
    assert_eq!(result.skipped_organisations, 2);
}

#[test]
fn group_people_respects_membership_filter() {
    let conn = test_conn();
    let active = raw_person(&conn, "Aktiv");
    let exited = raw_person(&conn, "Ausgetreten");
    for (p, left) in [(active, None), (exited, Some(d(2025, 1, 1)))] {
        memberships::create(
            &conn,
            &MembershipInput {
                member: MemberRef::Person(p),
                category_id: None,
                joined_on: None,
                left_on: left,
            },
        )
        .unwrap();
    }
    let filter = Filter {
        kinds: vec![EntryKind::Person],
        membership: MembershipStatus::Active,
        ..Default::default()
    };
    let group = saved_groups::save(&conn, "Aktive", &filter).unwrap();
    let result = fill::group_people(&conn, group, today()).unwrap();
    assert_eq!(result.person_ids, vec![active]);
    assert_eq!(result.skipped_organisations, 0);
}
