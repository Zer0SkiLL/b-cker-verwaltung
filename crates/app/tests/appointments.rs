//! Befehle für Termine.
mod common;

use chrono::{Datelike, NaiveDate};
use common::{db_path, fresh_session, org_input, who};
use verwaltung_app::commands::appointments::{
    add_check, add_participants, appointment_detail, appointment_group_names, appointment_mail,
    appointment_years, create_appointment, export_attendance, list_appointments,
    person_appointment_count, person_appointments, set_participant_flag, set_participant_flag_all,
    transfer_year, AddReport, MailAudience, ParticipantSource,
};
use verwaltung_app::session::{Session, READ_ONLY};
use verwaltung_core::query::filter::Filter;
use verwaltung_core::query::saved_groups;
use verwaltung_core::repo::appointments::participants::Flag;
use verwaltung_core::repo::appointments::AppointmentInput;
use verwaltung_core::repo::persons::PersonInput;
use verwaltung_core::repo::{organisations, persons};

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()
}

fn input(name: &str) -> AppointmentInput {
    AppointmentInput {
        name: name.into(),
        kind_id: None,
        date: None,
        time_from: None,
        time_to: None,
        all_day: false,
        recurring: false,
        location: None,
        reservation_confirmed: false,
        notes: None,
        group_name: None,
        end_date: None,
    }
}

fn person(s: &mut Session, first: &str, last: &str, mail: Option<&str>, pay: Option<&str>) -> i64 {
    let p = PersonInput {
        first_name: Some(first.into()),
        last_name: last.into(),
        email: mail.map(Into::into),
        compensation: pay.map(Into::into),
        ..Default::default()
    };
    s.write(|c| persons::create(c, &p)).unwrap().id
}

#[test]
fn years_include_current_year() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let this_year = today().year();
    assert_eq!(
        appointment_years(&s, today()).unwrap(),
        vec![this_year, this_year + 1]
    );
    create_appointment(&mut s, 2024, &input("Alt")).unwrap();
    create_appointment(&mut s, 2028, &input("Neu")).unwrap();
    assert_eq!(
        appointment_years(&s, today()).unwrap(),
        vec![2024, this_year, this_year + 1, 2028]
    );
    let items = list_appointments(&s, 2024).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].appointment.name, "Alt");
}

#[test]
fn detail_shows_names_mail_and_compensation() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let a = create_appointment(&mut s, 2026, &input("Sitzung")).unwrap();
    let anna = person(
        &mut s,
        "Anna",
        "Muster",
        Some("anna@test.example"),
        Some("CHF 300"),
    );
    let beat = person(&mut s, "Beat", "Keller", None, None);
    add_participants(
        &mut s,
        a.id,
        &ParticipantSource::Person { id: anna },
        today(),
    )
    .unwrap();
    add_participants(
        &mut s,
        a.id,
        &ParticipantSource::Person { id: beat },
        today(),
    )
    .unwrap();
    add_check(&mut s, a.id, "Raum reservieren").unwrap();
    s.write(|c| persons::delete(c, beat)).unwrap();
    let d = appointment_detail(&s, a.id).unwrap();
    assert_eq!(d.participants.len(), 2);
    let anna_v = &d.participants[0];
    assert_eq!(anna_v.name, "Anna Muster");
    assert_eq!(anna_v.email.as_deref(), Some("anna@test.example"));
    assert_eq!(anna_v.compensation.as_deref(), Some("CHF 300"));
    assert!(!anna_v.deleted);
    let beat_v = &d.participants[1];
    assert!(beat_v.deleted);
    assert_eq!(beat_v.name, "Beat Keller");
    assert_eq!(beat_v.email, None);
    assert_eq!(d.checks.len(), 1);
    assert_eq!(d.open.checks, 1);
    assert_eq!(person_appointment_count(&s, anna).unwrap(), 1);
    let own = person_appointments(&s, anna).unwrap();
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].appointment.id, a.id);
    assert_eq!(own[0].participant.person_id, Some(anna));
}

#[test]
fn add_from_group_reports_skips() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    person(&mut s, "Anna", "Eins", None, None);
    person(&mut s, "Beat", "Zwei", None, None);
    s.write(|c| organisations::create(c, &org_input("Betrieb Eins")))
        .unwrap();
    s.write(|c| organisations::create(c, &org_input("Betrieb Zwei")))
        .unwrap();
    let group = s
        .write(|c| saved_groups::save(c, "Alle", &Filter::default()))
        .unwrap();
    let a = create_appointment(&mut s, 2026, &input("GV")).unwrap();
    let report = add_participants(
        &mut s,
        a.id,
        &ParticipantSource::Group { id: group },
        today(),
    )
    .unwrap();
    assert_eq!(
        report,
        AddReport {
            added: 2,
            already: 0,
            skipped_organisations: 2
        }
    );
    let again = add_participants(
        &mut s,
        a.id,
        &ParticipantSource::Group { id: group },
        today(),
    )
    .unwrap();
    assert_eq!((again.added, again.already), (0, 2));
}

#[test]
fn mail_audiences() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let a = create_appointment(&mut s, 2026, &input("Prüfung")).unwrap();
    let p1 = person(&mut s, "Anna", "Eins", Some("anna@test.example"), None);
    let p2 = person(&mut s, "Beat", "Zwei", Some("beat@test.example"), None);
    let p3 = person(&mut s, "Cleo", "Drei", None, None);
    let p4 = person(&mut s, "Dora", "Vier", Some("ANNA@test.example"), None);
    for id in [p1, p2, p3, p4] {
        add_participants(&mut s, a.id, &ParticipantSource::Person { id }, today()).unwrap();
    }
    let pid = |s: &Session, person: i64| {
        verwaltung_app::commands::appointments::appointment_detail(s, a.id)
            .unwrap()
            .participants
            .iter()
            .find(|p| p.participant.person_id == Some(person))
            .unwrap()
            .participant
            .id
    };
    for p in [p1, p2, p3] {
        let id = pid(&s, p);
        set_participant_flag(&mut s, id, Flag::Invited, true).unwrap();
    }
    let id = pid(&s, p1);
    set_participant_flag(&mut s, id, Flag::Attended, true).unwrap();
    set_participant_flag(&mut s, id, Flag::MinutesSent, true).unwrap();

    let all = appointment_mail(&s, a.id, MailAudience::All).unwrap();
    assert_eq!(all.joined, "anna@test.example; beat@test.example");
    assert_eq!(all.count, 2);
    assert_eq!(all.missing, vec!["Cleo Drei"]);
    assert!(all.mailto.unwrap().starts_with("mailto:?bcc="));

    let invited = appointment_mail(&s, a.id, MailAudience::Invited).unwrap();
    assert_eq!(invited.joined, "anna@test.example; beat@test.example");
    assert_eq!(invited.missing, vec!["Cleo Drei"]);

    let attended = appointment_mail(&s, a.id, MailAudience::Attended).unwrap();
    assert_eq!(attended.joined, "anna@test.example");
    assert!(attended.missing.is_empty());

    let open = appointment_mail(&s, a.id, MailAudience::MinutesOpen).unwrap();
    assert_eq!(open.joined, "beat@test.example; ANNA@test.example");
    assert_eq!(open.missing, vec!["Cleo Drei"]);
    assert_eq!(open.count, 2);
}

#[test]
fn transfer_year_creates_successors() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let mut i = input("GV");
    i.recurring = true;
    create_appointment(&mut s, 2025, &i).unwrap();
    let p = verwaltung_app::commands::appointments::preview_transfer(&s, 2025).unwrap();
    assert_eq!((p.to_year, p.create), (2026, 1));
    transfer_year(&mut s, 2025).unwrap();
    assert_eq!(list_appointments(&s, 2026).unwrap().len(), 1);
}

#[test]
fn writes_fail_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let _anna = fresh_session(dir.path());
    let mut ben = Session::default();
    ben.open(&db_path(dir.path()), &who("ben")).unwrap();
    let err = create_appointment(&mut ben, 2026, &input("X")).unwrap_err();
    assert_eq!(err.0, READ_ONLY);
}

#[test]
fn set_flag_all_writes_and_fails_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let a = create_appointment(&mut s, 2026, &input("Vorstand")).unwrap();
    let p1 = person(&mut s, "Anna", "Eins", None, None);
    let p2 = person(&mut s, "Beat", "Zwei", None, None);
    for id in [p1, p2] {
        add_participants(&mut s, a.id, &ParticipantSource::Person { id }, today()).unwrap();
    }
    assert_eq!(
        set_participant_flag_all(&mut s, a.id, Flag::Invited, true).unwrap(),
        2
    );
    let detail = verwaltung_app::commands::appointments::appointment_detail(&s, a.id).unwrap();
    assert!(detail.participants.iter().all(|v| v.participant.invited));

    let mut ben = Session::default();
    ben.open(&db_path(dir.path()), &who("ben")).unwrap();
    let err = set_participant_flag_all(&mut ben, a.id, Flag::Invited, false).unwrap_err();
    assert_eq!(err.0, READ_ONLY);
}

#[test]
fn group_names_lists_groups_of_all_years() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    assert!(appointment_group_names(&s).unwrap().is_empty());
    let grouped = |name: &str, group: &str| AppointmentInput {
        group_name: Some(group.into()),
        end_date: None,
        ..input(name)
    };
    create_appointment(&mut s, 2026, &grouped("A", "LAP")).unwrap();
    create_appointment(&mut s, 2027, &grouped("B", "Ärzte")).unwrap();
    create_appointment(&mut s, 2027, &input("C")).unwrap();
    assert_eq!(appointment_group_names(&s).unwrap(), vec!["Ärzte", "LAP"]);
}

#[test]
fn export_attendance_writes_band_header_and_numeric_total() {
    use calamine::{open_workbook, Data, Reader, Xlsx};
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let grouped = AppointmentInput {
        group_name: Some("LAP".into()),
        end_date: None,
        ..input("Prüfung")
    };
    let a = create_appointment(&mut s, 2027, &grouped).unwrap();
    let p = person(&mut s, "Anna", "Muster", None, None);
    add_participants(&mut s, a.id, &ParticipantSource::Person { id: p }, today()).unwrap();
    let target = dir.path().join("teilnahme.xlsx");
    export_attendance(&s, 2027, &target).unwrap();
    let mut book: Xlsx<_> = open_workbook(&target).unwrap();
    assert_eq!(book.sheet_names(), vec!["Teilnahme 2027".to_string()]);
    let range = book.worksheet_range("Teilnahme 2027").unwrap();
    let text = |r: u32, c: u32| range.get_value((r, c)).map(|v| v.to_string());
    // Zeile 0: Gruppenband; Zeile 1: Kopfzeile; Zeile 2: erste Person.
    assert_eq!(text(0, 2).as_deref(), Some("LAP"));
    assert_eq!(text(1, 0).as_deref(), Some("Nachname"));
    assert_eq!(text(1, 2).as_deref(), Some("Prüfung"));
    assert_eq!(text(2, 0).as_deref(), Some("Muster"));
    assert_eq!(range.get_value((2, 3)), Some(&Data::Float(0.0)));
}

#[test]
fn export_attendance_without_groups_has_no_band() {
    use calamine::{open_workbook, Data, Reader, Xlsx};
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let a = create_appointment(&mut s, 2027, &input("Sitzung")).unwrap();
    let p = person(&mut s, "Anna", "Muster", None, None);
    add_participants(&mut s, a.id, &ParticipantSource::Person { id: p }, today()).unwrap();
    let target = dir.path().join("teilnahme.xlsx");
    export_attendance(&s, 2027, &target).unwrap();
    let mut book: Xlsx<_> = open_workbook(&target).unwrap();
    let range = book.worksheet_range("Teilnahme 2027").unwrap();
    assert_eq!(
        range.get_value((0, 0)),
        Some(&Data::String("Nachname".into()))
    );
    assert_eq!(
        range.get_value((1, 0)),
        Some(&Data::String("Muster".into()))
    );
    assert_eq!(range.get_size(), (2, 4));
}
