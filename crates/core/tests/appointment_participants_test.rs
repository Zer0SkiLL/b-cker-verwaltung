mod common;
use chrono::NaiveDate;
use common::{count, raw_person, test_conn};
use rusqlite::Connection;
use verwaltung_core::error::CoreError;
use verwaltung_core::model::LookupKind;
use verwaltung_core::repo::appointments::participants::{self, AddResult, Flag};
use verwaltung_core::repo::appointments::{self, checks, AppointmentInput};
use verwaltung_core::repo::lookups;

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

fn validation(err: CoreError) -> String {
    match err {
        CoreError::Validation(m) => m,
        other => panic!("Validierungsfehler erwartet, war {other:?}"),
    }
}

fn one_participant(conn: &Connection) -> (i64, i64) {
    let a = appointment(conn, "Vorstand");
    let p = raw_person(conn, "Muster");
    participants::add_people(conn, a, &[p]).unwrap();
    (a, participants::list(conn, a).unwrap()[0].id)
}

#[test]
fn add_people_skips_existing() {
    let conn = test_conn();
    let a = appointment(&conn, "Vorstand");
    let (p1, p2, p3) = (
        raw_person(&conn, "Bäcker"),
        raw_person(&conn, "Müller"),
        raw_person(&conn, "Zeller"),
    );
    let first = participants::add_people(&conn, a, &[p1, p2]).unwrap();
    assert_eq!(
        first,
        AddResult {
            added: 2,
            already: 0
        }
    );
    let second = participants::add_people(&conn, a, &[p2, p3]).unwrap();
    assert_eq!(
        second,
        AddResult {
            added: 1,
            already: 1
        }
    );
    let names: Vec<_> = participants::list(&conn, a)
        .unwrap()
        .into_iter()
        .map(|p| p.person_name)
        .collect();
    assert_eq!(names, ["Bäcker", "Müller", "Zeller"]);
}

#[test]
fn add_people_unknown_person_is_not_found_and_adds_nothing() {
    let conn = test_conn();
    let a = appointment(&conn, "Vorstand");
    let p = raw_person(&conn, "Muster");
    let err = participants::add_people(&conn, a, &[p, 9999]).unwrap_err();
    assert!(matches!(err, CoreError::NotFound { .. }));
    assert_eq!(count(&conn, "appointment_participants"), 0);
}

#[test]
fn attended_requires_invited() {
    let conn = test_conn();
    let (_, id) = one_participant(&conn);
    let err = participants::set_flag(&conn, id, Flag::Attended, true).unwrap_err();
    assert_eq!(validation(err), "Anwesend setzt eine Einladung voraus.");
    let err = participants::set_flag(&conn, id, Flag::FeePaid, true).unwrap_err();
    assert_eq!(validation(err), "Honorar setzt Anwesenheit voraus.");
    participants::set_flag(&conn, id, Flag::Invited, true).unwrap();
    let p = participants::set_flag(&conn, id, Flag::Attended, true).unwrap();
    assert!(p.invited && p.attended && !p.fee_paid);
}

#[test]
fn unsetting_invited_clears_attended_and_fee() {
    let conn = test_conn();
    let (_, id) = one_participant(&conn);
    for f in [
        Flag::Invited,
        Flag::Attended,
        Flag::FeePaid,
        Flag::MinutesSent,
    ] {
        participants::set_flag(&conn, id, f, true).unwrap();
    }
    let p = participants::set_flag(&conn, id, Flag::Invited, false).unwrap();
    assert!(!p.invited && !p.attended && !p.fee_paid);
    assert!(p.minutes_sent);
}

#[test]
fn unsetting_attended_clears_fee() {
    let conn = test_conn();
    let (_, id) = one_participant(&conn);
    for f in [Flag::Invited, Flag::Attended, Flag::FeePaid] {
        participants::set_flag(&conn, id, f, true).unwrap();
    }
    let p = participants::set_flag(&conn, id, Flag::Attended, false).unwrap();
    assert!(p.invited && !p.attended && !p.fee_paid);
}

#[test]
fn minutes_independent() {
    let conn = test_conn();
    let (_, id) = one_participant(&conn);
    let p = participants::set_flag(&conn, id, Flag::MinutesSent, true).unwrap();
    assert!(p.minutes_sent && !p.invited);
}

#[test]
fn remove_and_not_found() {
    let conn = test_conn();
    let (a, id) = one_participant(&conn);
    participants::remove(&conn, id).unwrap();
    assert!(participants::list(&conn, a).unwrap().is_empty());
    for err in [
        participants::remove(&conn, id).unwrap_err(),
        participants::set_flag(&conn, id, Flag::Invited, true).unwrap_err(),
    ] {
        assert_eq!(
            err.to_string(),
            format!("Teilnehmer mit ID {id} wurde nicht gefunden.")
        );
    }
}

#[test]
fn check_names_unique_per_appointment() {
    let conn = test_conn();
    let (a, b) = (appointment(&conn, "A"), appointment(&conn, "B"));
    checks::add(&conn, a, "Apéro").unwrap();
    let err = checks::add(&conn, a, "apéro ").unwrap_err();
    assert_eq!(validation(err), "Dieses Kontrollkästchen gibt es schon.");
    checks::add(&conn, b, "apéro").unwrap();
    let other = checks::add(&conn, a, "Raum").unwrap();
    let err = checks::rename(&conn, other.id, " APÉRO").unwrap_err();
    assert_eq!(validation(err), "Dieses Kontrollkästchen gibt es schon.");
    let same = checks::rename(&conn, other.id, " Raum ").unwrap();
    assert_eq!(same.name, "Raum");
}

#[test]
fn checks_sort_done_and_remove() {
    let conn = test_conn();
    let a = appointment(&conn, "A");
    let c1 = checks::add(&conn, a, "Eins").unwrap();
    let c2 = checks::add(&conn, a, "Zwei").unwrap();
    assert_eq!((c1.sort, c2.sort), (0, 1));
    assert!(checks::set_done(&conn, c1.id, true).unwrap().done);
    checks::remove(&conn, c1.id).unwrap();
    let c3 = checks::add(&conn, a, "Drei").unwrap();
    assert_eq!(c3.sort, 2);
    let names: Vec<_> = checks::list(&conn, a)
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, ["Zwei", "Drei"]);
    let err = checks::add(&conn, a, "  ").unwrap_err();
    assert_eq!(validation(err), "Name darf nicht leer sein");
    let err = checks::remove(&conn, c1.id).unwrap_err();
    assert_eq!(
        err.to_string(),
        format!("Kontrollkästchen mit ID {} wurde nicht gefunden.", c1.id)
    );
}

#[test]
fn deleting_appointment_removes_participants_and_checks() {
    let conn = test_conn();
    let (a, _) = one_participant(&conn);
    checks::add(&conn, a, "Apéro").unwrap();
    appointments::delete(&conn, a).unwrap();
    assert_eq!(count(&conn, "appointment_participants"), 0);
    assert_eq!(count(&conn, "appointment_checks"), 0);
    assert_eq!(count(&conn, "persons"), 1);
}

fn three_participants(conn: &Connection) -> (i64, Vec<i64>) {
    let a = appointment(conn, "Vorstand");
    let people: Vec<i64> = ["Bäcker", "Müller", "Zeller"]
        .iter()
        .map(|n| raw_person(conn, n))
        .collect();
    participants::add_people(conn, a, &people).unwrap();
    let ids = participants::list(conn, a)
        .unwrap()
        .into_iter()
        .map(|p| p.id)
        .collect();
    (a, ids)
}

#[test]
fn set_all_attended_only_on_invited() {
    let conn = test_conn();
    let (a, ids) = three_participants(&conn);
    participants::set_flag(&conn, ids[0], Flag::Invited, true).unwrap();
    participants::set_flag(&conn, ids[1], Flag::Invited, true).unwrap();
    let n = participants::set_flag_all(&conn, a, Flag::Attended, true).unwrap();
    assert_eq!(n, 2);
    let rows = participants::list(&conn, a).unwrap();
    assert_eq!(
        rows.iter().map(|p| p.attended).collect::<Vec<_>>(),
        [true, true, false]
    );
    // zweiter Lauf ändert nichts mehr
    assert_eq!(
        participants::set_flag_all(&conn, a, Flag::Attended, true).unwrap(),
        0
    );
}

#[test]
fn set_all_fee_only_on_attended() {
    let conn = test_conn();
    let (a, ids) = three_participants(&conn);
    participants::set_flag_all(&conn, a, Flag::Invited, true).unwrap();
    participants::set_flag(&conn, ids[2], Flag::Attended, true).unwrap();
    let n = participants::set_flag_all(&conn, a, Flag::FeePaid, true).unwrap();
    assert_eq!(n, 1);
    let rows = participants::list(&conn, a).unwrap();
    assert_eq!(
        rows.iter().map(|p| p.fee_paid).collect::<Vec<_>>(),
        [false, false, true]
    );
}

#[test]
fn unset_all_invited_clears_attended_and_fee() {
    let conn = test_conn();
    let (a, ids) = three_participants(&conn);
    participants::set_flag_all(&conn, a, Flag::Invited, true).unwrap();
    participants::set_flag_all(&conn, a, Flag::Attended, true).unwrap();
    participants::set_flag_all(&conn, a, Flag::FeePaid, true).unwrap();
    participants::set_flag(&conn, ids[0], Flag::MinutesSent, true).unwrap();
    let n = participants::set_flag_all(&conn, a, Flag::Invited, false).unwrap();
    assert_eq!(n, 3);
    for p in participants::list(&conn, a).unwrap() {
        assert!(!p.invited && !p.attended && !p.fee_paid);
    }
    assert!(participants::list(&conn, a).unwrap()[0].minutes_sent);
}

#[test]
fn unset_all_attended_clears_fee_and_keeps_minutes() {
    let conn = test_conn();
    let (a, ids) = three_participants(&conn);
    participants::set_flag_all(&conn, a, Flag::Invited, true).unwrap();
    participants::set_flag_all(&conn, a, Flag::Attended, true).unwrap();
    participants::set_flag_all(&conn, a, Flag::FeePaid, true).unwrap();
    participants::set_flag(&conn, ids[0], Flag::MinutesSent, true).unwrap();
    let n = participants::set_flag_all(&conn, a, Flag::Attended, false).unwrap();
    assert_eq!(n, 3);
    let rows = participants::list(&conn, a).unwrap();
    for p in &rows {
        assert!(p.invited && !p.attended && !p.fee_paid);
    }
    assert!(rows[0].minutes_sent);
}

#[test]
fn set_all_counts_rows_of_deleted_persons() {
    let conn = test_conn();
    let (a, _) = three_participants(&conn);
    conn.execute(
        "DELETE FROM persons WHERE id = (SELECT person_id FROM appointment_participants \
         WHERE appointment_id = ?1 AND person_name = 'Müller')",
        [a],
    )
    .unwrap();
    let n = participants::set_flag_all(&conn, a, Flag::MinutesSent, true).unwrap();
    assert_eq!(n, 3);
    let rows = participants::list(&conn, a).unwrap();
    assert!(rows.iter().any(|p| p.person_id.is_none()));
    assert!(rows.iter().all(|p| p.minutes_sent));
}

#[test]
fn set_all_only_touches_the_given_appointment() {
    let conn = test_conn();
    let (a, _) = three_participants(&conn);
    let (b, _) = three_participants(&conn);
    participants::set_flag_all(&conn, a, Flag::Invited, true).unwrap();
    assert!(participants::list(&conn, b)
        .unwrap()
        .iter()
        .all(|p| !p.invited));
}

#[test]
fn set_all_unknown_appointment_is_not_found() {
    let conn = test_conn();
    let err = participants::set_flag_all(&conn, 9999, Flag::Invited, true).unwrap_err();
    assert!(matches!(err, CoreError::NotFound { .. }));
}

fn placed(
    conn: &Connection,
    year: i32,
    name: &str,
    date: Option<&str>,
    all_day: bool,
    time_from: Option<&str>,
    kind_id: Option<i64>,
) -> i64 {
    let input = AppointmentInput {
        name: name.into(),
        kind_id,
        date: date.map(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").unwrap()),
        time_from: time_from.map(Into::into),
        time_to: None,
        all_day,
        recurring: false,
        location: None,
        reservation_confirmed: false,
        notes: None,
        group_name: None,
        end_date: None,
    };
    appointments::create(conn, year, &input).unwrap().id
}

#[test]
fn for_person_sorted_newest_year_first() {
    let conn = test_conn();
    let person = raw_person(&conn, "Muster");
    let other = raw_person(&conn, "Anders");
    let kind = lookups::find_or_create(&conn, LookupKind::AppointmentKind, "Anlass")
        .unwrap()
        .id;
    let a2025 = placed(&conn, 2025, "Alt", Some("2025-05-01"), false, None, None);
    let open_b = placed(&conn, 2026, "Zweiter ohne Datum", None, false, None, None);
    let open_a = placed(&conn, 2026, "Erster ohne Datum", None, false, None, None);
    let late = placed(
        &conn,
        2026,
        "Spät",
        Some("2026-03-01"),
        false,
        Some("18:00"),
        Some(kind),
    );
    let early = placed(
        &conn,
        2026,
        "Früh",
        Some("2026-03-01"),
        false,
        Some("08:00"),
        None,
    );
    let all_day = placed(
        &conn,
        2026,
        "Ganztags",
        Some("2026-03-01"),
        true,
        None,
        None,
    );
    let earlier = placed(
        &conn,
        2026,
        "Früher Tag",
        Some("2026-02-01"),
        false,
        None,
        None,
    );
    let not_member = placed(&conn, 2026, "Ohne sie", None, false, None, None);
    for id in [a2025, open_b, open_a, late, early, all_day, earlier] {
        participants::add_people(&conn, id, &[person]).unwrap();
    }
    participants::add_people(&conn, not_member, &[other]).unwrap();
    let flags = participants::list(&conn, late).unwrap()[0].id;
    participants::set_flag(&conn, flags, Flag::Invited, true).unwrap();

    let rows = participants::for_person(&conn, person).unwrap();

    let ids: Vec<i64> = rows.iter().map(|r| r.appointment.id).collect();
    assert_eq!(ids, [open_a, open_b, earlier, all_day, early, late, a2025]);
    let late_row = rows.iter().find(|r| r.appointment.id == late).unwrap();
    assert_eq!(late_row.kind_name.as_deref(), Some("Anlass"));
    assert!(late_row.participant.invited);
    assert_eq!(late_row.participant.person_id, Some(person));
    assert_eq!(rows[0].kind_name, None);
}

#[test]
fn for_person_without_appointments_is_empty() {
    let conn = test_conn();
    let person = raw_person(&conn, "Muster");
    assert!(participants::for_person(&conn, person).unwrap().is_empty());
}
