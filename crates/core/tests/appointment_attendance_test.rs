mod common;
use chrono::NaiveDate;
use common::{d, test_conn};
use rusqlite::Connection;
use verwaltung_core::repo::appointments::attendance;
use verwaltung_core::repo::appointments::participants::{self, Flag};
use verwaltung_core::repo::appointments::{self, AppointmentInput};

fn appointment(conn: &Connection, name: &str, date: Option<NaiveDate>, group: Option<&str>) -> i64 {
    let input = AppointmentInput {
        name: name.into(),
        kind_id: None,
        date,
        time_from: None,
        time_to: None,
        all_day: false,
        recurring: true,
        location: None,
        reservation_confirmed: false,
        notes: None,
        group_name: group.map(String::from),
        end_date: None,
    };
    appointments::create(conn, 2027, &input).unwrap().id
}

fn person(conn: &Connection, last: &str, first: &str) -> i64 {
    conn.execute(
        "INSERT INTO persons(last_name, first_name, search_text) VALUES (?1, ?2, ?1)",
        [last, first],
    )
    .unwrap();
    conn.last_insert_rowid()
}

/// Nimmt die Person in den Termin auf; `state` ist 0 = nur Teilnehmer, 1 = eingeladen,
/// 2 = anwesend.
fn join(conn: &Connection, appointment_id: i64, person_id: i64, state: u8) {
    participants::add_people(conn, appointment_id, &[person_id]).unwrap();
    let row = participants::list(conn, appointment_id)
        .unwrap()
        .into_iter()
        .find(|p| p.person_id == Some(person_id))
        .unwrap();
    if state >= 1 {
        participants::set_flag(conn, row.id, Flag::Invited, true).unwrap();
    }
    if state >= 2 {
        participants::set_flag(conn, row.id, Flag::Attended, true).unwrap();
        participants::set_flag(conn, row.id, Flag::FeePaid, true).unwrap();
        participants::set_flag(conn, row.id, Flag::MinutesSent, true).unwrap();
    }
}

#[test]
fn cells_are_anwesend_eingeladen_or_empty() {
    let conn = test_conn();
    let a = appointment(&conn, "Sitzung", Some(d(2027, 3, 14)), None);
    let b = appointment(&conn, "GV", None, None);
    let anna = person(&conn, "Muster", "Anna");
    let beat = person(&conn, "Meier", "Beat");
    let cora = person(&conn, "Keller", "Cora");
    join(&conn, a, anna, 2);
    join(&conn, a, beat, 1);
    join(&conn, a, cora, 0);
    join(&conn, b, anna, 0);
    let t = attendance::sheet(&conn, 2027).unwrap().table;
    assert_eq!(
        t.headers,
        [
            "Nachname",
            "Vorname",
            "GV",
            "14.03. Sitzung",
            "Anwesend total"
        ]
    );
    // Sortiert nach Nachname: Keller, Meier, Muster.
    assert_eq!(t.rows[0], ["Keller", "Cora", "", "", "0"]);
    assert_eq!(t.rows[1], ["Meier", "Beat", "", "eingeladen", "0"]);
    assert_eq!(t.rows[2], ["Muster", "Anna", "", "anwesend", "1"]);
}

#[test]
fn columns_follow_page_order_with_group_row() {
    let conn = test_conn();
    let late = appointment(&conn, "Spät", Some(d(2027, 9, 1)), Some("Ärzte"));
    let early = appointment(&conn, "Früh", Some(d(2027, 2, 1)), Some("Ärzte"));
    let lone = appointment(&conn, "Einzeln", Some(d(2027, 1, 5)), None);
    let boards = appointment(&conn, "Vorstand", Some(d(2027, 5, 5)), Some("bau"));
    let p = person(&conn, "Muster", "Anna");
    for id in [late, early, lone, boards] {
        join(&conn, id, p, 2);
    }
    let t = attendance::sheet(&conn, 2027).unwrap().table;
    // „Ärzte“ steht bei A, vor „bau“; ohne Gruppe zuletzt; innen nach Datum.
    assert_eq!(
        t.headers,
        [
            "Nachname",
            "Vorname",
            "01.02. Früh",
            "01.09. Spät",
            "05.05. Vorstand",
            "05.01. Einzeln",
            "Anwesend total"
        ]
    );
    assert_eq!(t.rows[0][6], "4");
}

#[test]
fn group_band_is_separate_from_data_rows() {
    let conn = test_conn();
    let a = appointment(&conn, "Spät", Some(d(2027, 9, 1)), Some("Ärzte"));
    let b = appointment(&conn, "Einzeln", Some(d(2027, 1, 5)), None);
    let p = person(&conn, "Muster", "Anna");
    join(&conn, a, p, 2);
    join(&conn, b, p, 2);
    let sheet = attendance::sheet(&conn, 2027).unwrap();
    assert_eq!(
        sheet.extras.band,
        Some(vec![
            "".into(),
            "".into(),
            "Ärzte".into(),
            "".into(),
            "".into()
        ])
    );
    assert_eq!(sheet.extras.numeric_columns, [4]);
    assert_eq!(sheet.table.rows.len(), 1);
    assert_eq!(sheet.table.rows[0][0], "Muster");
}

#[test]
fn no_band_when_year_has_no_groups() {
    let conn = test_conn();
    let a = appointment(&conn, "Sitzung", Some(d(2027, 3, 14)), None);
    let p = person(&conn, "Muster", "Anna");
    join(&conn, a, p, 2);
    let sheet = attendance::sheet(&conn, 2027).unwrap();
    assert_eq!(sheet.extras.band, None);
    assert_eq!(sheet.table.rows.len(), 1);
    assert_eq!(sheet.table.rows[0][0], "Muster");
}

#[test]
fn total_counts_attended() {
    let conn = test_conn();
    let ids: Vec<i64> = (1..=4)
        .map(|m| appointment(&conn, &format!("T{m}"), Some(d(2027, m, 1)), None))
        .collect();
    let p = person(&conn, "Muster", "Anna");
    join(&conn, ids[0], p, 2);
    join(&conn, ids[1], p, 2);
    join(&conn, ids[2], p, 1);
    join(&conn, ids[3], p, 0);
    let t = attendance::sheet(&conn, 2027).unwrap().table;
    assert_eq!(t.rows[0].last().unwrap(), "2");
}

#[test]
fn deleted_person_listed_by_stored_name() {
    let conn = test_conn();
    let a = appointment(&conn, "Sitzung", Some(d(2027, 3, 14)), None);
    let b = appointment(&conn, "GV", Some(d(2027, 4, 1)), None);
    let gone = person(&conn, "Weg", "Walter");
    let live = person(&conn, "Alt", "Anna");
    join(&conn, a, gone, 2);
    join(&conn, b, gone, 1);
    join(&conn, a, live, 1);
    conn.execute("DELETE FROM persons WHERE id = ?1", [gone])
        .unwrap();
    let t = attendance::sheet(&conn, 2027).unwrap().table;
    assert_eq!(
        t.rows.len(),
        2,
        "gelöschte Person nur einmal, auch in zwei Terminen"
    );
    assert_eq!(t.rows[0][0], "Alt");
    // Der gespeicherte Name steht ganz in „Nachname“, der Vorname bleibt leer.
    let stored = &t.rows[1];
    assert_ne!(stored[0], "");
    assert!(
        stored[0].contains("Walter") && stored[0].contains("Weg"),
        "{stored:?}"
    );
    assert_eq!(stored[1], "");
    assert_eq!(&stored[2..], ["anwesend", "eingeladen", "1"]);
}

#[test]
fn rows_sorted_by_last_then_first_name() {
    let conn = test_conn();
    let a = appointment(&conn, "Sitzung", Some(d(2027, 3, 14)), None);
    for (last, first) in [
        ("Müller", "Zoe"),
        ("Meier", "Beat"),
        ("Müller", "Anna"),
        ("Ammann", "Ida"),
    ] {
        let p = person(&conn, last, first);
        join(&conn, a, p, 1);
    }
    let t = attendance::sheet(&conn, 2027).unwrap().table;
    let names: Vec<String> = t
        .rows
        .iter()
        .map(|r| format!("{} {}", r[0], r[1]))
        .collect();
    assert_eq!(
        names,
        ["Ammann Ida", "Meier Beat", "Müller Anna", "Müller Zoe"]
    );
}

#[test]
fn header_is_date_and_name_or_name_only() {
    let conn = test_conn();
    appointment(&conn, "Sitzung März", Some(d(2027, 3, 14)), None);
    appointment(&conn, "GV", None, None);
    let t = attendance::sheet(&conn, 2027).unwrap().table;
    assert_eq!(&t.headers[2..4], ["GV", "14.03. Sitzung März"]);
    assert!(t.rows.is_empty(), "ohne Teilnehmer keine Personenzeilen");
}

#[test]
fn only_people_of_that_year_appear() {
    let conn = test_conn();
    let a = appointment(&conn, "Sitzung", Some(d(2027, 3, 14)), None);
    let other = appointments::create(
        &conn,
        2026,
        &AppointmentInput {
            name: "Alt".into(),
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
        },
    )
    .unwrap()
    .id;
    let p = person(&conn, "Muster", "Anna");
    let q = person(&conn, "Nur", "Letztes");
    join(&conn, a, p, 1);
    join(&conn, other, q, 2);
    let t = attendance::sheet(&conn, 2027).unwrap().table;
    assert_eq!(t.rows.len(), 1);
    assert_eq!(t.rows[0][0], "Muster");
}

#[test]
fn same_name_deleted_people_keep_anwesend() {
    let conn = test_conn();
    let a = appointment(&conn, "Sitzung", Some(d(2027, 3, 14)), None);
    let first = person(&conn, "Weg", "Walter");
    let second = person(&conn, "Weg", "Walter");
    join(&conn, a, first, 2);
    join(&conn, a, second, 1);
    conn.execute("DELETE FROM persons", []).unwrap();
    let t = attendance::sheet(&conn, 2027).unwrap().table;
    assert_eq!(t.rows.len(), 1);
    assert_eq!(&t.rows[0][2..], ["anwesend", "1"]);
}
