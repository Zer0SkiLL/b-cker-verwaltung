mod common;
use chrono::NaiveDate;
use common::{count, function, test_conn};
use rusqlite::Connection;
use verwaltung_core::error::CoreError;
use verwaltung_core::model::{AppliesTo, MemberRef};
use verwaltung_core::query::filter::Filter;
use verwaltung_core::query::recipients::{self, ChoiceInput};
use verwaltung_core::query::saved_groups;
use verwaltung_core::repo::affiliations::{self, AffiliationInput};
use verwaltung_core::repo::assignments::{self, AssignmentInput};
use verwaltung_core::repo::duplicates::{self, name_key};
use verwaltung_core::repo::memberships::{self, MembershipInput};
use verwaltung_core::repo::organisations::{self, OrganisationInput};
use verwaltung_core::repo::persons::{self, PersonInput};
use verwaltung_core::repo::{labels, teams};

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()
}

fn person(conn: &Connection, first: &str, last: &str) -> i64 {
    persons::create(
        conn,
        &PersonInput {
            first_name: Some(first.into()),
            last_name: last.into(),
            ..Default::default()
        },
    )
    .unwrap()
    .id
}

fn org(conn: &Connection, name: &str) -> i64 {
    organisations::create(
        conn,
        &OrganisationInput {
            name: name.into(),
            ..Default::default()
        },
    )
    .unwrap()
    .id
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

fn label(conn: &Connection, target: MemberRef) {
    let l = labels::find_or_create_label(conn, "Verbandsfunktion", AppliesTo::Person, "Vorstand")
        .unwrap();
    assignments::assign(
        conn,
        &AssignmentInput {
            label_id: l.id,
            target,
            assigned_on: None,
            note: None,
        },
    )
    .unwrap();
}

fn ids(groups: &[Vec<duplicates::DuplicateEntry>]) -> Vec<Vec<i64>> {
    groups
        .iter()
        .map(|g| g.iter().map(|e| e.id).collect())
        .collect()
}

#[test]
fn name_key_ignores_case_space_umlaut() {
    assert_eq!(
        name_key(Some("Hans"), "Müller"),
        name_key(Some(" hans "), "MUELLER")
    );
    assert_eq!(
        name_key(Some("René"), "Bär"),
        name_key(Some("rene"), "baer")
    );
    assert_eq!(
        name_key(Some("Anna  Lena"), "Aebi"),
        name_key(Some("anna lena"), "aebi")
    );
    assert_ne!(
        name_key(Some("Hanna"), "Müller-Beck"),
        name_key(Some("Hans"), "Müller")
    );
    assert_ne!(name_key(None, "Müller"), name_key(Some("Hans"), "Müller"));
}

#[test]
fn find_groups_same_name() {
    let conn = test_conn();
    let a = person(&conn, "Hans", "Müller");
    let b = person(&conn, "Hans", "Mueller");
    person(&conn, "Hanna", "Müller-Beck");
    let o = org(&conn, "Brotkorb Probe");
    link(&conn, b, o);
    let groups = duplicates::find(&conn, today()).unwrap();
    assert_eq!(ids(&groups), vec![vec![a, b]]);
    assert_eq!(groups[0][1].organisations, vec!["Brotkorb Probe"]);
    assert_eq!(groups[0][1].display_name, "Hans Mueller");
}

#[test]
fn dismissed_pair_is_hidden() {
    let conn = test_conn();
    let a = person(&conn, "Hans", "Müller");
    let b = person(&conn, "Hans", "Müller");
    duplicates::dismiss(&conn, b, a).unwrap();
    duplicates::dismiss(&conn, a, b).unwrap();
    assert!(duplicates::find(&conn, today()).unwrap().is_empty());
    assert!(duplicates::for_person(&conn, a, today())
        .unwrap()
        .is_empty());
}

#[test]
fn three_with_one_dismissed_pair_still_listed() {
    let conn = test_conn();
    let a = person(&conn, "Hans", "Müller");
    let b = person(&conn, "Hans", "Müller");
    let c = person(&conn, "Hans", "Müller");
    duplicates::dismiss(&conn, a, b).unwrap();
    assert_eq!(
        ids(&duplicates::find(&conn, today()).unwrap()),
        vec![vec![a, b, c]]
    );
    let others: Vec<i64> = duplicates::for_person(&conn, a, today())
        .unwrap()
        .iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(others, vec![c]);
}

#[test]
fn merge_moves_everything() {
    let conn = test_conn();
    let a = person(&conn, "Hans", "Müller");
    let b = person(&conn, "Hans", "Müller");
    let o = org(&conn, "Brotkorb Probe");
    link(&conn, b, o);
    label(&conn, MemberRef::Person(b));
    let t = teams::create(&conn, "Prüfungen", None).unwrap();
    teams::add_member(&conn, t.id, b, Some("Experte")).unwrap();
    memberships::create(
        &conn,
        &MembershipInput {
            member: MemberRef::Person(b),
            category_id: None,
            joined_on: None,
            left_on: None,
        },
    )
    .unwrap();
    conn.execute(
        "UPDATE persons SET email = 'hans@brotkorb.test' WHERE id = ?1",
        [b],
    )
    .unwrap();
    verwaltung_core::repo::org_emails::add(&conn, o, "info@brotkorb.test", None).unwrap();
    let group = saved_groups::save(&conn, "Alle", &Filter::default()).unwrap();
    recipients::set(&conn, group, &[(o, ChoiceInput::Person { id: b })]).unwrap();

    let input = persons::get(&conn, a).unwrap();
    let merged = duplicates::merge(
        &conn,
        a,
        b,
        &PersonInput {
            first_name: input.first_name,
            last_name: input.last_name,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(merged.id, a);
    assert!(persons::get(&conn, b).is_err());
    assert_eq!(
        affiliations::for_person(&conn, a, true, today())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        assignments::for_target(&conn, &MemberRef::Person(a))
            .unwrap()
            .len(),
        1
    );
    assert_eq!(teams::members(&conn, t.id).unwrap().len(), 1);
    assert_eq!(teams::members(&conn, t.id).unwrap()[0].person_id, a);
    assert_eq!(
        memberships::for_member(&conn, &MemberRef::Person(a))
            .unwrap()
            .len(),
        1
    );
    let person_choice: i64 = conn
        .query_row("SELECT person_id FROM group_recipients", [], |r| r.get(0))
        .unwrap();
    assert_eq!(person_choice, a);
}

#[test]
fn merge_dedupes_shared_relations() {
    let conn = test_conn();
    let a = person(&conn, "Hans", "Müller");
    let b = person(&conn, "Hans", "Müller");
    let o = org(&conn, "Beck am Bach");
    link(&conn, a, o);
    link(&conn, b, o);
    label(&conn, MemberRef::Person(a));
    label(&conn, MemberRef::Person(b));
    let t = teams::create(&conn, "Prüfungen", None).unwrap();
    teams::add_member(&conn, t.id, a, None).unwrap();
    teams::add_member(&conn, t.id, b, Some("Experte")).unwrap();
    duplicates::dismiss(&conn, a, b).unwrap();
    duplicates::merge(
        &conn,
        a,
        b,
        &PersonInput {
            first_name: Some("Hans".into()),
            last_name: "Müller".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(count(&conn, "affiliations"), 1);
    assert_eq!(count(&conn, "label_assignments"), 1);
    assert_eq!(count(&conn, "team_members"), 1);
    assert_eq!(count(&conn, "not_duplicates"), 0);
    // Ohne eigene Rolle übernimmt die verbleibende Person die Rolle der anderen.
    assert_eq!(
        teams::members(&conn, t.id).unwrap()[0].role.as_deref(),
        Some("Experte")
    );
}

#[test]
fn merge_applies_chosen_values() {
    let conn = test_conn();
    let a = person(&conn, "Hans", "Müller");
    let b = person(&conn, "Hans", "Müller");
    let merged = duplicates::merge(
        &conn,
        a,
        b,
        &PersonInput {
            first_name: Some("Hans".into()),
            last_name: "Müller".into(),
            mobile: Some("079 000 00 00".into()),
            email: Some("hans@beck.test".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(merged.mobile.as_deref(), Some("079 000 00 00"));
    assert_eq!(merged.email.as_deref(), Some("hans@beck.test"));
}

#[test]
fn merge_rejects_same_person() {
    let conn = test_conn();
    let a = person(&conn, "Hans", "Müller");
    let err = duplicates::merge(
        &conn,
        a,
        a,
        &PersonInput {
            last_name: "Müller".into(),
            ..Default::default()
        },
    )
    .unwrap_err();
    match err {
        CoreError::Validation(m) => assert_eq!(
            m,
            "Eine Person kann nicht mit sich selbst zusammengeführt werden."
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn merge_dedupes_current_affiliation_with_other_dates() {
    let conn = test_conn();
    let a = person(&conn, "Hans", "Müller");
    let b = person(&conn, "Hans", "Müller");
    let o = org(&conn, "Beck am Bach");
    link(&conn, a, o);
    affiliations::create(
        &conn,
        &AffiliationInput {
            person_id: b,
            organisation_id: o,
            function_id: function(&conn, "Inhaber"),
            valid_from: NaiveDate::from_ymd_opt(2001, 1, 1),
            valid_to: None,
        },
    )
    .unwrap();
    duplicates::merge(
        &conn,
        a,
        b,
        &PersonInput {
            first_name: Some("Hans".into()),
            last_name: "Müller".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(count(&conn, "affiliations"), 1);
}
