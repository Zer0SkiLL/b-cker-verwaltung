mod common;
use common::{d, raw_person, test_conn};
use rusqlite::Connection;
use verwaltung_core::repo::appointments::open::{open_counts, OpenCounts};
use verwaltung_core::repo::appointments::participants::{self, Flag};
use verwaltung_core::repo::appointments::transfer::{preview_transfer, transfer_year};
use verwaltung_core::repo::appointments::{self, checks, AppointmentInput};

fn input(name: &str, recurring: bool) -> AppointmentInput {
    AppointmentInput {
        name: name.into(),
        kind_id: None,
        date: None,
        time_from: None,
        time_to: None,
        all_day: false,
        recurring,
        location: None,
        reservation_confirmed: false,
        notes: None,
        group_name: None,
        end_date: None,
    }
}

fn kind_id(conn: &Connection, name: &str) -> i64 {
    conn.query_row(
        "SELECT id FROM lookup_values WHERE kind = 'appointment_kind' AND name = ?1",
        [name],
        |r| r.get(0),
    )
    .unwrap()
}

/// 2027: „Vorstand“ (voll ausgestattet) und „Jubiläum“ (einmalig).
fn seed(conn: &Connection) -> i64 {
    let vorstand = AppointmentInput {
        kind_id: Some(kind_id(conn, "Prüfung")),
        date: Some(d(2027, 3, 4)),
        end_date: Some(d(2027, 3, 5)),
        time_from: Some("18:00".into()),
        time_to: Some("20:00".into()),
        location: Some("Wil".into()),
        reservation_confirmed: true,
        notes: Some("Bitte pünktlich".into()),
        ..input("Vorstand", true)
    };
    let a = appointments::create(conn, 2027, &vorstand).unwrap().id;
    appointments::create(conn, 2027, &input("Jubiläum", false)).unwrap();
    let people = [raw_person(conn, "Muster"), raw_person(conn, "Beispiel")];
    participants::add_people(conn, a, &people).unwrap();
    for p in participants::list(conn, a).unwrap() {
        for flag in [
            Flag::Invited,
            Flag::Attended,
            Flag::FeePaid,
            Flag::MinutesSent,
        ] {
            participants::set_flag(conn, p.id, flag, true).unwrap();
        }
    }
    let c = checks::add(conn, a, "Apéro").unwrap();
    checks::set_done(conn, c.id, true).unwrap();
    a
}

#[test]
fn transfer_copies_recurring_only() {
    let conn = test_conn();
    let old = seed(&conn);
    let r = transfer_year(&conn, 2027).unwrap();
    assert_eq!((r.to_year, r.create, r.skipped_existing), (2028, 1, 0));
    let list = appointments::list_year(&conn, 2028).unwrap();
    assert_eq!(list.len(), 1);
    let n = &list[0];
    let o = appointments::get(&conn, old).unwrap();
    assert_eq!(n.name, "Vorstand");
    assert_eq!(n.kind_id, o.kind_id);
    assert!(n.recurring);
    assert_eq!(n.location.as_deref(), Some("Wil"));
    assert_eq!(
        (n.date, n.end_date, &n.time_from, &n.time_to, n.all_day),
        (None, None, &None, &None, false)
    );
    assert!(!n.reservation_confirmed);
    assert_eq!(n.notes, None);
    assert_eq!(n.copied_from_id, Some(old));
    let ps = participants::list(&conn, n.id).unwrap();
    assert_eq!(ps.len(), 2);
    assert!(ps.iter().all(|p| p.person_id.is_some()
        && !p.invited
        && !p.attended
        && !p.fee_paid
        && !p.minutes_sent));
    let cs = checks::list(&conn, n.id).unwrap();
    assert_eq!(cs.len(), 1);
    assert_eq!((cs[0].name.as_str(), cs[0].done), ("Apéro", false));
}

#[test]
fn transfer_twice_creates_nothing() {
    let conn = test_conn();
    seed(&conn);
    transfer_year(&conn, 2027).unwrap();
    let r = transfer_year(&conn, 2027).unwrap();
    assert_eq!((r.create, r.skipped_existing), (0, 1));
    assert_eq!(appointments::list_year(&conn, 2028).unwrap().len(), 1);
}

#[test]
fn transfer_skips_same_name_in_target_year() {
    let conn = test_conn();
    seed(&conn);
    appointments::create(&conn, 2028, &input("vorstand", true)).unwrap();
    let r = transfer_year(&conn, 2027).unwrap();
    assert_eq!((r.create, r.skipped_existing), (0, 1));
    assert_eq!(appointments::list_year(&conn, 2028).unwrap().len(), 1);
}

#[test]
fn transfer_skips_same_name_with_umlaut() {
    let conn = test_conn();
    appointments::create(&conn, 2027, &input("Ärzte-Treffen", true)).unwrap();
    appointments::create(&conn, 2028, &input("ärzte-treffen", true)).unwrap();
    assert_eq!(preview_transfer(&conn, 2027).unwrap().create, 0);
}

#[test]
fn transfer_recreates_deleted_successor() {
    let conn = test_conn();
    seed(&conn);
    transfer_year(&conn, 2027).unwrap();
    let successor = appointments::list_year(&conn, 2028).unwrap()[0].id;
    appointments::delete(&conn, successor).unwrap();
    let r = transfer_year(&conn, 2027).unwrap();
    assert_eq!((r.create, r.skipped_existing), (1, 0));
    assert_eq!(appointments::list_year(&conn, 2028).unwrap().len(), 1);
}

#[test]
fn transfer_drops_deleted_persons() {
    let conn = test_conn();
    let a = seed(&conn);
    conn.execute(
        "DELETE FROM persons WHERE id = (SELECT person_id FROM appointment_participants \
         WHERE appointment_id = ?1 LIMIT 1)",
        [a],
    )
    .unwrap();
    transfer_year(&conn, 2027).unwrap();
    let n = appointments::list_year(&conn, 2028).unwrap()[0].id;
    assert_eq!(participants::list(&conn, n).unwrap().len(), 1);
}

#[test]
fn preview_matches_transfer_and_changes_nothing() {
    let conn = test_conn();
    seed(&conn);
    let p = preview_transfer(&conn, 2027).unwrap();
    assert!(appointments::list_year(&conn, 2028).unwrap().is_empty());
    assert_eq!(p, transfer_year(&conn, 2027).unwrap());
}

#[test]
fn open_counts_rules() {
    let conn = test_conn();
    let a = appointments::create(
        &conn,
        2027,
        &AppointmentInput {
            location: Some("Wil".into()),
            ..input("Vorstand", true)
        },
    )
    .unwrap()
    .id;
    let people = [
        raw_person(&conn, "A"),
        raw_person(&conn, "B"),
        raw_person(&conn, "C"),
    ];
    participants::add_people(&conn, a, &people).unwrap();
    let ps = participants::list(&conn, a).unwrap();
    let (b, c) = (ps[1].id, ps[2].id);
    for f in [Flag::Invited, Flag::Attended, Flag::MinutesSent] {
        participants::set_flag(&conn, b, f, true).unwrap();
    }
    participants::set_flag(&conn, c, Flag::Invited, true).unwrap();
    checks::add(&conn, a, "Apéro").unwrap();
    let done = checks::add(&conn, a, "Saal").unwrap();
    checks::set_done(&conn, done.id, true).unwrap();

    let counts = open_counts(&conn, a).unwrap();
    assert_eq!(
        counts,
        OpenCounts {
            reservation: 1,
            invitation: 1,
            fee: 1,
            minutes: 2,
            checks: 1
        }
    );
    assert_eq!(counts.total(), 6);

    conn.execute("UPDATE appointments SET location = NULL WHERE id = ?1", [a])
        .unwrap();
    assert_eq!(open_counts(&conn, a).unwrap().reservation, 0);
}

#[test]
fn open_counts_without_participants() {
    let conn = test_conn();
    let a = appointments::create(
        &conn,
        2027,
        &AppointmentInput {
            location: Some("Wil".into()),
            ..input("Vorstand", true)
        },
    )
    .unwrap()
    .id;
    checks::add(&conn, a, "Apéro").unwrap();
    let c = open_counts(&conn, a).unwrap();
    assert_eq!(
        c,
        OpenCounts {
            reservation: 1,
            checks: 1,
            ..Default::default()
        }
    );
    assert_eq!(c.total(), 2);
}

#[test]
fn transfer_copies_group() {
    let conn = test_conn();
    let source = AppointmentInput {
        group_name: Some("LAP".into()),
        end_date: None,
        ..input("LAP Praxis", true)
    };
    appointments::create(&conn, 2027, &source).unwrap();
    appointments::create(&conn, 2027, &input("Vorstand", true)).unwrap();
    transfer_year(&conn, 2027).unwrap();
    let next = appointments::list_year(&conn, 2028).unwrap();
    let group = |name: &str| {
        next.iter()
            .find(|a| a.name == name)
            .unwrap()
            .group_name
            .clone()
    };
    assert_eq!(group("LAP Praxis").as_deref(), Some("LAP"));
    assert_eq!(group("Vorstand"), None);
}
