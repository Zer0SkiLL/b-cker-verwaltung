mod common;
use chrono::NaiveDate;
use common::{count, function, test_conn};
use rusqlite::Connection;
use verwaltung_core::query::filter::{search, Filter};
use verwaltung_core::query::recipients::{self, ChoiceInput, RecipientChoice};
use verwaltung_core::query::saved_groups;
use verwaltung_core::repo::affiliations::{self, AffiliationInput};
use verwaltung_core::repo::org_emails;
use verwaltung_core::repo::organisations::{self, OrganisationInput};
use verwaltung_core::repo::persons::{self, PersonInput};

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()
}

struct Fixture {
    conn: Connection,
    org: i64,
    invoice: i64,
    person: i64,
    affiliation: i64,
    group: i64,
}

fn org(conn: &Connection, name: &str, mail: Option<&str>) -> i64 {
    organisations::create(
        conn,
        &OrganisationInput {
            name: name.into(),
            email: mail.map(String::from),
            ..Default::default()
        },
    )
    .unwrap()
    .id
}

fn person(conn: &Connection, first: &str, last: &str, mail: Option<&str>) -> i64 {
    persons::create(
        conn,
        &PersonInput {
            first_name: Some(first.into()),
            last_name: last.into(),
            email: mail.map(String::from),
            ..Default::default()
        },
    )
    .unwrap()
    .id
}

fn link(
    conn: &Connection,
    person_id: i64,
    organisation_id: i64,
    valid_to: Option<NaiveDate>,
) -> i64 {
    affiliations::create(
        conn,
        &AffiliationInput {
            person_id,
            organisation_id,
            function_id: function(conn, "Inhaber"),
            valid_from: None,
            valid_to,
        },
    )
    .unwrap()
    .id
}

fn group_of_orgs(conn: &Connection) -> i64 {
    let filter = Filter {
        kinds: vec![verwaltung_core::query::filter::EntryKind::Organisation],
        ..Default::default()
    };
    saved_groups::save(conn, "Lehrbetriebe GV", &filter).unwrap()
}

fn fixture() -> Fixture {
    let conn = test_conn();
    let org = org(&conn, "Beck am Bach", Some("info@beck.test"));
    conn.execute(
        "UPDATE organisations SET city = 'Chur' WHERE id = ?1",
        [org],
    )
    .unwrap();
    let invoice = org_emails::add(&conn, org, "buchhaltung@beck.test", Some("Rechnung"))
        .unwrap()
        .id;
    let person = person(&conn, "Hans", "Müller", Some("hans@beck.test"));
    let affiliation = link(&conn, person, org, None);
    let group = group_of_orgs(&conn);
    Fixture {
        conn,
        org,
        invoice,
        person,
        affiliation,
        group,
    }
}

fn group_filter(group: i64) -> Filter {
    Filter {
        kinds: vec![verwaltung_core::query::filter::EntryKind::Organisation],
        group_id: Some(group),
        ..Default::default()
    }
}

fn row_mail(conn: &Connection, group: i64, name: &str) -> (Option<String>, Vec<String>) {
    let rows = search(conn, &group_filter(group), today()).unwrap();
    let row = rows.into_iter().find(|r| r.display_name == name).unwrap();
    (row.email, row.other_emails)
}

#[test]
fn options_list_mails_and_linked_persons() {
    let f = fixture();
    let options = recipients::options(&f.conn, f.org, today()).unwrap();
    let labels: Vec<&str> = options.iter().map(|o| o.label.as_str()).collect();
    assert_eq!(
        labels,
        vec![
            "info@beck.test (Hauptmail)",
            "buchhaltung@beck.test – Rechnung",
            "Hans Müller – Inhaber – hans@beck.test"
        ]
    );
    assert_eq!(options[0].choice, RecipientChoice::Main);
    assert!(options[0].main);
    assert_eq!(options[1].choice, RecipientChoice::Email { id: f.invoice });
    assert_eq!(options[2].choice, RecipientChoice::Person { id: f.person });
}

#[test]
fn single_option_is_not_listed() {
    let conn = test_conn();
    org(&conn, "Brotkorb Probe", Some("info@brotkorb.test"));
    let group = group_of_orgs(&conn);
    assert!(recipients::for_group(&conn, group, today())
        .unwrap()
        .is_empty());
    assert_eq!(recipients::open_count(&conn, group, today()).unwrap(), 0);
}

#[test]
fn multi_option_is_open_until_chosen() {
    let f = fixture();
    assert_eq!(
        recipients::open_count(&f.conn, f.group, today()).unwrap(),
        1
    );
    let list = recipients::for_group(&f.conn, f.group, today()).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Beck am Bach");
    assert_eq!(list[0].city.as_deref(), Some("Chur"));
    assert_eq!(list[0].chosen, None);
    recipients::set(
        &f.conn,
        f.group,
        &[(f.org, ChoiceInput::Email { id: f.invoice })],
    )
    .unwrap();
    assert_eq!(
        recipients::open_count(&f.conn, f.group, today()).unwrap(),
        0
    );
    let list = recipients::for_group(&f.conn, f.group, today()).unwrap();
    assert_eq!(
        list[0].chosen,
        Some(RecipientChoice::Email { id: f.invoice })
    );
}

#[test]
fn open_entries_come_first() {
    let f = fixture();
    let other = org(&f.conn, "Aebi Brot", Some("info@aebi.test"));
    org_emails::add(&f.conn, other, "laden@aebi.test", None).unwrap();
    recipients::set(&f.conn, f.group, &[(other, ChoiceInput::Main)]).unwrap();
    let names: Vec<String> = recipients::for_group(&f.conn, f.group, today())
        .unwrap()
        .into_iter()
        .map(|o| o.name)
        .collect();
    assert_eq!(names, vec!["Beck am Bach", "Aebi Brot"]);
}

#[test]
fn search_with_group_uses_chosen_mail() {
    let f = fixture();
    recipients::set(
        &f.conn,
        f.group,
        &[(f.org, ChoiceInput::Email { id: f.invoice })],
    )
    .unwrap();
    let (email, others) = row_mail(&f.conn, f.group, "Beck am Bach");
    assert_eq!(email.as_deref(), Some("buchhaltung@beck.test"));
    assert_eq!(others, vec!["info@beck.test"]);
    // Ohne Gruppe gilt die Hauptmail.
    let rows = search(&f.conn, &Filter::default(), today()).unwrap();
    let row = rows
        .iter()
        .find(|r| r.display_name == "Beck am Bach")
        .unwrap();
    assert_eq!(row.email.as_deref(), Some("info@beck.test"));
}

#[test]
fn person_choice_uses_person_mail() {
    let f = fixture();
    recipients::set(
        &f.conn,
        f.group,
        &[(f.org, ChoiceInput::Person { id: f.person })],
    )
    .unwrap();
    let (email, others) = row_mail(&f.conn, f.group, "Beck am Bach");
    assert_eq!(email.as_deref(), Some("hans@beck.test"));
    assert_eq!(others, vec!["info@beck.test", "buchhaltung@beck.test"]);
}

#[test]
fn new_mail_is_added_to_organisation() {
    let f = fixture();
    recipients::set(
        &f.conn,
        f.group,
        &[(
            f.org,
            ChoiceInput::New {
                address: "kurse@beck.test".into(),
                label: Some("Kurse".into()),
            },
        )],
    )
    .unwrap();
    let extras = org_emails::list(&f.conn, f.org).unwrap();
    let added = extras
        .iter()
        .find(|e| e.address == "kurse@beck.test")
        .unwrap();
    assert_eq!(added.label.as_deref(), Some("Kurse"));
    assert_eq!(
        row_mail(&f.conn, f.group, "Beck am Bach").0.as_deref(),
        Some("kurse@beck.test")
    );
}

#[test]
fn removed_mail_makes_choice_open() {
    let f = fixture();
    recipients::set(
        &f.conn,
        f.group,
        &[(f.org, ChoiceInput::Email { id: f.invoice })],
    )
    .unwrap();
    org_emails::remove(&f.conn, f.invoice).unwrap();
    assert_eq!(
        recipients::open_count(&f.conn, f.group, today()).unwrap(),
        1
    );
    assert_eq!(
        row_mail(&f.conn, f.group, "Beck am Bach").0.as_deref(),
        Some("info@beck.test")
    );
}

#[test]
fn ended_affiliation_makes_choice_open() {
    let f = fixture();
    recipients::set(
        &f.conn,
        f.group,
        &[(f.org, ChoiceInput::Person { id: f.person })],
    )
    .unwrap();
    let a = affiliations::get(&f.conn, f.affiliation).unwrap();
    affiliations::update(
        &f.conn,
        a.id,
        &AffiliationInput {
            person_id: a.person_id,
            organisation_id: a.organisation_id,
            function_id: a.function_id,
            valid_from: None,
            valid_to: Some(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()),
        },
    )
    .unwrap();
    assert_eq!(
        recipients::open_count(&f.conn, f.group, today()).unwrap(),
        1
    );
    assert_eq!(
        row_mail(&f.conn, f.group, "Beck am Bach").0.as_deref(),
        Some("info@beck.test")
    );
}

#[test]
fn org_without_mail_only_persons() {
    let conn = test_conn();
    let o = org(&conn, "Ohne Mail AG", None);
    let a = person(&conn, "Anna", "Aebi", Some("anna@ohne.test"));
    let b = person(&conn, "Beat", "Baumann", Some("beat@ohne.test"));
    link(&conn, a, o, None);
    link(&conn, b, o, None);
    let group = group_of_orgs(&conn);
    assert_eq!(recipients::open_count(&conn, group, today()).unwrap(), 1);
    assert_eq!(row_mail(&conn, group, "Ohne Mail AG").0, None);
    recipients::set(&conn, group, &[(o, ChoiceInput::Person { id: b })]).unwrap();
    assert_eq!(
        row_mail(&conn, group, "Ohne Mail AG").0.as_deref(),
        Some("beat@ohne.test")
    );
}

#[test]
fn copy_takes_choices() {
    let f = fixture();
    recipients::set(
        &f.conn,
        f.group,
        &[(f.org, ChoiceInput::Email { id: f.invoice })],
    )
    .unwrap();
    let other = saved_groups::save(&f.conn, "Kopie", &Filter::default()).unwrap();
    recipients::copy(&f.conn, f.group, other).unwrap();
    assert_eq!(recipients::open_count(&f.conn, other, today()).unwrap(), 0);
}

#[test]
fn deleting_group_removes_choices() {
    let f = fixture();
    recipients::set(&f.conn, f.group, &[(f.org, ChoiceInput::Main)]).unwrap();
    saved_groups::delete(&f.conn, f.group).unwrap();
    assert_eq!(count(&f.conn, "group_recipients"), 0);
}

#[test]
fn group_id_is_not_stored() {
    let f = fixture();
    let id = saved_groups::save(&f.conn, "Mit Nummer", &group_filter(f.group)).unwrap();
    assert_eq!(saved_groups::load(&f.conn, id).unwrap().group_id, None);
}

// ---------- Fix-Durchgang nach dem Review ----------

#[test]
fn make_main_keeps_group_recipients() {
    let f = fixture();
    let other = saved_groups::save(&f.conn, "Zweite", &Filter::default()).unwrap();
    recipients::set(
        &f.conn,
        f.group,
        &[(f.org, ChoiceInput::Email { id: f.invoice })],
    )
    .unwrap();
    recipients::set(&f.conn, other, &[(f.org, ChoiceInput::Main)]).unwrap();
    org_emails::make_main(&f.conn, f.invoice).unwrap();
    assert_eq!(
        row_mail(&f.conn, f.group, "Beck am Bach").0.as_deref(),
        Some("buchhaltung@beck.test")
    );
    let rows = search(
        &f.conn,
        &Filter {
            group_id: Some(other),
            ..Default::default()
        },
        today(),
    )
    .unwrap();
    let row = rows
        .iter()
        .find(|r| r.display_name == "Beck am Bach")
        .unwrap();
    assert_eq!(row.email.as_deref(), Some("info@beck.test"));
}

#[test]
fn make_main_without_main_keeps_choice() {
    let conn = test_conn();
    let o = org(&conn, "Nur Weitere AG", None);
    let e = org_emails::add(&conn, o, "a@nur.test", None).unwrap();
    org_emails::add(&conn, o, "b@nur.test", None).unwrap();
    let group = group_of_orgs(&conn);
    recipients::set(&conn, group, &[(o, ChoiceInput::Email { id: e.id })]).unwrap();
    org_emails::make_main(&conn, e.id).unwrap();
    assert_eq!(recipients::open_count(&conn, group, today()).unwrap(), 0);
    assert_eq!(
        row_mail(&conn, group, "Nur Weitere AG").0.as_deref(),
        Some("a@nur.test")
    );
}

#[test]
fn person_with_same_mail_is_no_extra_option() {
    let conn = test_conn();
    let o = org(&conn, "Gleich AG", Some("info@gleich.test"));
    let p = person(&conn, "Hans", "Gleich", Some("INFO@gleich.test"));
    link(&conn, p, o, None);
    let group = group_of_orgs(&conn);
    assert_eq!(recipients::options(&conn, o, today()).unwrap().len(), 1);
    assert_eq!(recipients::open_count(&conn, group, today()).unwrap(), 0);
}

#[test]
fn single_person_option_is_used_without_question() {
    let conn = test_conn();
    let o = org(&conn, "Ohne Mail AG", None);
    let p = person(&conn, "Anna", "Aebi", Some("anna@ohne.test"));
    link(&conn, p, o, None);
    let group = group_of_orgs(&conn);
    assert_eq!(recipients::open_count(&conn, group, today()).unwrap(), 0);
    assert_eq!(
        row_mail(&conn, group, "Ohne Mail AG").0.as_deref(),
        Some("anna@ohne.test")
    );
}

#[test]
fn new_mail_that_exists_maps_to_existing_option() {
    let f = fixture();
    recipients::set(
        &f.conn,
        f.group,
        &[(
            f.org,
            ChoiceInput::New {
                address: "BUCHHALTUNG@beck.test".into(),
                label: None,
            },
        )],
    )
    .unwrap();
    assert_eq!(org_emails::list(&f.conn, f.org).unwrap().len(), 1);
    let list = recipients::for_group(&f.conn, f.group, today()).unwrap();
    assert_eq!(
        list[0].chosen,
        Some(RecipientChoice::Email { id: f.invoice })
    );
}

#[test]
fn search_with_open_counts_visible_rows() {
    let f = fixture();
    let (rows, open) =
        verwaltung_core::query::filter::search_with_open(&f.conn, &group_filter(f.group), today())
            .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(open, 1);
}

#[test]
fn deleted_person_makes_choice_open() {
    let f = fixture();
    recipients::set(
        &f.conn,
        f.group,
        &[(f.org, ChoiceInput::Person { id: f.person })],
    )
    .unwrap();
    persons::delete(&f.conn, f.person).unwrap();
    assert_eq!(
        recipients::open_count(&f.conn, f.group, today()).unwrap(),
        1
    );
}
