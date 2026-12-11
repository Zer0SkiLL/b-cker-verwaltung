mod common;
use common::{d, test_conn};
use verwaltung_core::error::CoreError;
use verwaltung_core::repo::appointments::{self, AppointmentInput};

fn input(name: &str) -> AppointmentInput {
    AppointmentInput {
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
    }
}

fn validation(err: CoreError) -> String {
    match err {
        CoreError::Validation(m) => m,
        other => panic!("Validierungsfehler erwartet, war {other:?}"),
    }
}

#[test]
fn create_trims_and_defaults() {
    let conn = test_conn();
    let a = appointments::create(&conn, 2026, &input(" Vorstand ")).unwrap();
    assert_eq!(a.name, "Vorstand");
    assert_eq!(a.year, 2026);
    assert_eq!(a.copied_from_id, None);
    assert_eq!(appointments::get(&conn, a.id).unwrap(), a);
    let err = appointments::create(&conn, 2026, &input("  ")).unwrap_err();
    assert_eq!(validation(err), "Name darf nicht leer sein");
}

#[test]
fn date_must_match_year() {
    let conn = test_conn();
    let mut i = input("GV");
    i.date = Some(d(2026, 5, 2));
    let err = appointments::create(&conn, 2027, &i).unwrap_err();
    assert_eq!(validation(err), "Das Datum liegt nicht im Jahr 2027.");
    assert!(appointments::create(&conn, 2026, &i).is_ok());
}

#[test]
fn end_date_makes_a_multi_day_appointment_filed_under_its_first_day() {
    let conn = test_conn();
    let mut i = input("LAP");
    i.date = Some(d(2026, 6, 15));
    i.end_date = Some(d(2026, 6, 16));
    let a = appointments::create(&conn, 2026, &i).unwrap();
    assert_eq!(a.date, Some(d(2026, 6, 15)));
    assert_eq!(a.end_date, Some(d(2026, 6, 16)));
    assert_eq!(
        appointments::get(&conn, a.id).unwrap().end_date,
        Some(d(2026, 6, 16))
    );
}

#[test]
fn end_date_rules() {
    let conn = test_conn();
    let mut i = input("LAP");
    i.end_date = Some(d(2026, 6, 16));
    let err = appointments::create(&conn, 2026, &i).unwrap_err();
    assert_eq!(validation(err), "Der letzte Tag braucht ein Datum.");

    i.date = Some(d(2026, 6, 15));
    i.end_date = Some(d(2026, 6, 14));
    let err = appointments::create(&conn, 2026, &i).unwrap_err();
    assert_eq!(validation(err), "Der letzte Tag liegt vor dem Datum.");

    i.end_date = Some(d(2026, 6, 15));
    let same = appointments::create(&conn, 2026, &i).unwrap();
    assert_eq!(same.end_date, None, "gleich wie das Datum heisst eintägig");
}

#[test]
fn end_date_may_reach_into_next_year_and_year_stays() {
    let conn = test_conn();
    let mut i = input("Silvesterkurs");
    i.date = Some(d(2026, 12, 30));
    i.end_date = Some(d(2027, 1, 2));
    let a = appointments::create(&conn, 2026, &i).unwrap();
    assert_eq!(a.year, 2026);
    assert_eq!(a.end_date, Some(d(2027, 1, 2)));
}

#[test]
fn update_can_clear_end_date() {
    let conn = test_conn();
    let mut i = input("LAP");
    i.date = Some(d(2026, 6, 15));
    i.end_date = Some(d(2026, 6, 17));
    let a = appointments::create(&conn, 2026, &i).unwrap();
    i.end_date = None;
    assert_eq!(
        appointments::update(&conn, a.id, &i).unwrap().end_date,
        None
    );
}

#[test]
fn time_order_and_format() {
    let conn = test_conn();
    let mut i = input("Sitzung");
    i.time_from = Some("14:00".into());
    i.time_to = Some("13:30".into());
    let err = appointments::create(&conn, 2026, &i).unwrap_err();
    assert_eq!(validation(err), "Die Endzeit liegt vor der Startzeit.");
    for bad in ["25:00", "9 Uhr"] {
        i.time_from = Some(bad.into());
        i.time_to = None;
        let err = appointments::create(&conn, 2026, &i).unwrap_err();
        assert_eq!(validation(err), "Ungültige Zeit (HH:MM)");
    }
    i.time_from = Some("9:05".into());
    let a = appointments::create(&conn, 2026, &i).unwrap();
    assert_eq!(a.time_from.as_deref(), Some("09:05"));
}

#[test]
fn all_day_clears_times() {
    let conn = test_conn();
    let mut i = input("Ausflug");
    i.all_day = true;
    i.time_from = Some("09:00".into());
    i.time_to = Some("12:00".into());
    let a = appointments::create(&conn, 2026, &i).unwrap();
    assert!(a.all_day);
    assert_eq!((a.time_from, a.time_to), (None, None));
}

#[test]
fn update_keeps_year_and_get_unknown_fails() {
    let conn = test_conn();
    let a = appointments::create(&conn, 2026, &input("Alt")).unwrap();
    let mut i = input("Neu");
    i.date = Some(d(2026, 6, 1));
    let u = appointments::update(&conn, a.id, &i).unwrap();
    assert_eq!((u.year, u.name.as_str()), (2026, "Neu"));
    assert!(matches!(
        appointments::update(&conn, 999, &i),
        Err(CoreError::NotFound {
            entity: "Termin",
            ..
        })
    ));
    assert!(matches!(
        appointments::get(&conn, 999),
        Err(CoreError::NotFound {
            entity: "Termin",
            ..
        })
    ));
}

#[test]
fn list_year_sorts_undated_first_then_date_time() {
    let conn = test_conn();
    let mk = |name: &str, date, time: Option<&str>, all_day| {
        let mut i = input(name);
        i.date = date;
        i.time_from = time.map(String::from);
        i.all_day = all_day;
        appointments::create(&conn, 2026, &i).unwrap();
    };
    mk("B ohne Datum", None, None, false);
    mk("A ohne Datum", None, None, false);
    mk("14.03. 10:00", Some(d(2026, 3, 14)), Some("10:00"), false);
    mk("14.03. ganztags", Some(d(2026, 3, 14)), None, true);
    mk("02.02.", Some(d(2026, 2, 2)), None, false);
    appointments::create(&conn, 2027, &input("Anderes Jahr")).unwrap();
    let names: Vec<String> = appointments::list_year(&conn, 2026)
        .unwrap()
        .into_iter()
        .map(|a| a.name)
        .collect();
    assert_eq!(
        names,
        [
            "A ohne Datum",
            "B ohne Datum",
            "02.02.",
            "14.03. ganztags",
            "14.03. 10:00"
        ]
    );
}

#[test]
fn years_lists_distinct_years() {
    let conn = test_conn();
    for y in [2027, 2026, 2027] {
        appointments::create(&conn, y, &input("T")).unwrap();
    }
    assert_eq!(appointments::years(&conn).unwrap(), vec![2026, 2027]);
}

#[test]
fn delete_removes_and_unknown_id_is_not_found() {
    let conn = test_conn();
    let a = appointments::create(&conn, 2026, &input("Weg")).unwrap();
    appointments::delete(&conn, a.id).unwrap();
    assert!(matches!(
        appointments::delete(&conn, a.id),
        Err(CoreError::NotFound {
            entity: "Termin",
            ..
        })
    ));
}

#[test]
fn undated_are_ordered_purely_by_name() {
    let conn = test_conn();
    let mut late = input("Zeta");
    late.all_day = true;
    let mut timed = input("Mitte");
    timed.time_from = Some("08:00".into());
    appointments::create(&conn, 2026, &late).unwrap();
    appointments::create(&conn, 2026, &timed).unwrap();
    appointments::create(&conn, 2026, &input("alpha")).unwrap();
    let names: Vec<_> = appointments::list_year(&conn, 2026)
        .unwrap()
        .into_iter()
        .map(|a| a.name)
        .collect();
    assert_eq!(names, ["alpha", "Mitte", "Zeta"]);
}

fn in_group(name: &str, group: &str) -> AppointmentInput {
    AppointmentInput {
        group_name: Some(group.into()),
        end_date: None,
        ..input(name)
    }
}

#[test]
fn group_name_is_trimmed_and_empty_is_none() {
    let conn = test_conn();
    let a = appointments::create(&conn, 2026, &in_group("LAP 1", "  LAP  ")).unwrap();
    assert_eq!(a.group_name.as_deref(), Some("LAP"));
    let b = appointments::create(&conn, 2026, &in_group("Ohne", "   ")).unwrap();
    assert_eq!(b.group_name, None);
    let c = appointments::update(&conn, a.id, &in_group("LAP 1", "")).unwrap();
    assert_eq!(c.group_name, None);
}

#[test]
fn existing_spelling_wins() {
    let conn = test_conn();
    appointments::create(&conn, 2026, &in_group("A", "LAP")).unwrap();
    let b = appointments::create(&conn, 2026, &in_group("B", "lap")).unwrap();
    assert_eq!(b.group_name.as_deref(), Some("LAP"));
    let c = appointments::create(&conn, 2027, &in_group("C", " Lap ")).unwrap();
    assert_eq!(c.group_name.as_deref(), Some("LAP"));
    // Beim Ändern gewinnt ebenfalls die Schreibweise der übrigen Termine.
    let d = appointments::create(&conn, 2026, &in_group("D", "Vorstand")).unwrap();
    let d = appointments::update(&conn, d.id, &in_group("D", "lAp")).unwrap();
    assert_eq!(d.group_name.as_deref(), Some("LAP"));
}

#[test]
fn existing_spelling_wins_with_umlauts() {
    let conn = test_conn();
    appointments::create(&conn, 2026, &in_group("A", "Ärzte")).unwrap();
    let b = appointments::create(&conn, 2026, &in_group("B", "ärzte")).unwrap();
    assert_eq!(b.group_name.as_deref(), Some("Ärzte"));
}

#[test]
fn own_spelling_can_be_changed_when_alone() {
    let conn = test_conn();
    let a = appointments::create(&conn, 2026, &in_group("A", "LAP")).unwrap();
    let a = appointments::update(&conn, a.id, &in_group("A", "lap")).unwrap();
    assert_eq!(a.group_name.as_deref(), Some("lap"));
}

#[test]
fn group_names_lists_each_once() {
    let conn = test_conn();
    assert!(appointments::group_names(&conn).unwrap().is_empty());
    appointments::create(&conn, 2026, &in_group("A", "Vorstand")).unwrap();
    appointments::create(&conn, 2026, &in_group("B", "LAP")).unwrap();
    appointments::create(&conn, 2027, &in_group("C", "LAP")).unwrap();
    appointments::create(&conn, 2027, &in_group("D", "beta")).unwrap();
    appointments::create(&conn, 2027, &input("Ohne Gruppe")).unwrap();
    assert_eq!(
        appointments::group_names(&conn).unwrap(),
        vec!["beta", "LAP", "Vorstand"]
    );
}

#[test]
fn group_names_sort_umlauts_with_their_base_letter() {
    let conn = test_conn();
    appointments::create(&conn, 2026, &in_group("A", "Beta")).unwrap();
    appointments::create(&conn, 2026, &in_group("B", "Ärzte")).unwrap();
    appointments::create(&conn, 2026, &in_group("C", "zeta")).unwrap();
    appointments::create(&conn, 2026, &in_group("D", "Öffentlichkeit")).unwrap();
    assert_eq!(
        appointments::group_names(&conn).unwrap(),
        vec!["Ärzte", "Beta", "Öffentlichkeit", "zeta"]
    );
}

#[test]
fn group_sort_key_folds_case_and_accents() {
    assert_eq!(appointments::group_sort_key("Ärzte"), "arzte");
    assert_eq!(appointments::group_sort_key("Über"), "uber");
    assert_eq!(appointments::group_sort_key("Café Èté Âge"), "cafe ete age");
    assert!(appointments::group_sort_key("Ärzte") < appointments::group_sort_key("Beta"));
}
