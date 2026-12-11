mod common;
use common::{count, test_conn};
use rusqlite::Connection;
use verwaltung_core::repo::appointments::participants::{self, Flag};
use verwaltung_core::repo::appointments::{self, AppointmentInput};
use verwaltung_core::repo::duplicates;
use verwaltung_core::repo::persons::{self, PersonInput};

fn appointment(conn: &Connection, name: &str) -> i64 {
    let input = AppointmentInput {
        name: name.into(),
        kind_id: None,
        date: None,
        time_from: None,
        time_to: None,
        all_day: false,
        recurring: true,
        location: None,
        reservation_confirmed: false,
        notes: None,
        group_name: None,
        end_date: None,
    };
    appointments::create(conn, 2026, &input).unwrap().id
}

fn person_input(first: &str, last: &str) -> PersonInput {
    PersonInput {
        first_name: Some(first.into()),
        last_name: last.into(),
        ..Default::default()
    }
}

fn person(conn: &Connection, first: &str, last: &str) -> i64 {
    persons::create(conn, &person_input(first, last))
        .unwrap()
        .id
}

fn flag(conn: &Connection, appointment_id: i64, person_id: i64, f: Flag) {
    let row = participants::list(conn, appointment_id)
        .unwrap()
        .into_iter()
        .find(|p| p.person_id == Some(person_id))
        .unwrap();
    participants::set_flag(conn, row.id, f, true).unwrap();
}

#[test]
fn renaming_person_updates_participant_name() {
    let conn = test_conn();
    let a = appointment(&conn, "Vorstand");
    let p = person(&conn, "Hans", "Muster");
    participants::add_people(&conn, a, &[p]).unwrap();
    persons::update(&conn, p, &person_input("Heinz", "Muster")).unwrap();
    assert_eq!(
        participants::list(&conn, a).unwrap()[0].person_name,
        "Heinz Muster"
    );
}

#[test]
fn deleting_person_keeps_row_with_name() {
    let conn = test_conn();
    let a = appointment(&conn, "Vorstand");
    let p = person(&conn, "Hans", "Muster");
    participants::add_people(&conn, a, &[p]).unwrap();
    flag(&conn, a, p, Flag::Invited);
    persons::delete(&conn, p).unwrap();
    let rows = participants::list(&conn, a).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].person_id, None);
    assert_eq!(rows[0].person_name, "Hans Muster");
    assert!(rows[0].invited);
}

#[test]
fn merge_moves_participation_and_unions_flags() {
    let conn = test_conn();
    let (a1, a2) = (appointment(&conn, "Vorstand"), appointment(&conn, "GV"));
    let keep = person(&conn, "Hans", "Muster");
    let remove = person(&conn, "Hans", "Muster");
    participants::add_people(&conn, a1, &[keep, remove]).unwrap();
    participants::add_people(&conn, a2, &[remove]).unwrap();
    flag(&conn, a1, keep, Flag::Invited);
    for f in [Flag::Invited, Flag::Attended, Flag::FeePaid] {
        flag(&conn, a1, remove, f);
    }
    duplicates::merge(&conn, keep, remove, &person_input("Johann", "Muster")).unwrap();

    let first = participants::list(&conn, a1).unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].person_id, Some(keep));
    assert!(first[0].invited && first[0].attended && first[0].fee_paid);
    assert!(!first[0].minutes_sent);
    let second = participants::list(&conn, a2).unwrap();
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].person_id, Some(keep));
    assert_eq!(second[0].person_name, "Johann Muster");
    assert_eq!(first[0].person_name, "Johann Muster");
    assert_eq!(count(&conn, "appointment_participants"), 2);
}

#[test]
fn count_for_person_counts_appointments() {
    let conn = test_conn();
    let (a1, a2) = (appointment(&conn, "Vorstand"), appointment(&conn, "GV"));
    let p = person(&conn, "Hans", "Muster");
    assert_eq!(participants::count_for_person(&conn, p).unwrap(), 0);
    participants::add_people(&conn, a1, &[p]).unwrap();
    participants::add_people(&conn, a2, &[p]).unwrap();
    assert_eq!(participants::count_for_person(&conn, p).unwrap(), 2);
}
