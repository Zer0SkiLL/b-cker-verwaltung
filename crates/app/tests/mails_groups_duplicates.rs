//! Befehle für weitere Mails, Empfänger pro Gruppe und doppelte Personen.
mod common;

use chrono::{Local, NaiveDate};
use common::{db_path, fresh_session, org_input, who};
use verwaltung_app::commands::addresses::{
    group_open_count, group_recipients, list_groups, load_group, save_group, search_addresses,
    set_group_recipients, ChoiceEntry,
};
use verwaltung_app::commands::duplicates::{
    dismiss_duplicate, list_duplicates, merge_persons, person_duplicates,
};
use verwaltung_app::commands::entities::{
    add_org_email, email_labels, mail_notes_candidates, make_main_email, move_mails_from_notes,
    organisation_detail, remove_org_email, update_org_email,
};
use verwaltung_app::session::{Session, READ_ONLY};
use verwaltung_core::query::filter::{EntryKind, Filter};
use verwaltung_core::query::recipients::ChoiceInput;
use verwaltung_core::repo::organisations;
use verwaltung_core::repo::persons::{self, PersonInput};
use verwaltung_core::storage::backup::{db_stem, list, local_backup_dir};

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()
}

fn org(s: &mut Session, name: &str, mail: &str) -> i64 {
    let mut input = org_input(name);
    input.email = Some(mail.into());
    s.write(|c| organisations::create(c, &input)).unwrap().id
}

fn person(s: &mut Session, first: &str, last: &str) -> i64 {
    let input = PersonInput {
        first_name: Some(first.into()),
        last_name: last.into(),
        ..Default::default()
    };
    s.write(|c| persons::create(c, &input)).unwrap().id
}

fn orgs_only() -> Filter {
    Filter {
        kinds: vec![EntryKind::Organisation],
        ..Default::default()
    }
}

#[test]
fn org_email_commands_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let id = org(&mut s, "Beck am Bach", "info@beck.test");
    let e = add_org_email(&mut s, id, "laden@beck.test", Some("Laden")).unwrap();
    let e = update_org_email(&mut s, e.id, "laden@beck.test", Some("Verkauf")).unwrap();
    assert_eq!(email_labels(&s).unwrap(), vec!["Verkauf"]);
    let detail = organisation_detail(&s, id, false, today()).unwrap();
    assert_eq!(detail.emails.len(), 1);
    make_main_email(&mut s, e.id).unwrap();
    let detail = organisation_detail(&s, id, false, today()).unwrap();
    assert_eq!(
        detail.organisation.email.as_deref(),
        Some("laden@beck.test")
    );
    remove_org_email(&mut s, detail.emails[0].id).unwrap();
    assert!(organisation_detail(&s, id, false, today())
        .unwrap()
        .emails
        .is_empty());
}

#[test]
fn move_mails_from_notes_command() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let mut input = org_input("Beck am Bach");
    input.notes = Some("Weitere Mail: laden@beck.test".into());
    s.write(|c| organisations::create(c, &input)).unwrap();
    assert_eq!(mail_notes_candidates(&s).unwrap(), 1);
    assert_eq!(move_mails_from_notes(&mut s).unwrap(), 1);
    assert_eq!(mail_notes_candidates(&s).unwrap(), 0);
}

#[test]
fn load_group_sets_group_id_and_search_counts_open() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let id = org(&mut s, "Beck am Bach", "info@beck.test");
    add_org_email(&mut s, id, "buchhaltung@beck.test", Some("Rechnung")).unwrap();
    let group = save_group(&mut s, "GV", &orgs_only()).unwrap();
    let filter = load_group(&s, group).unwrap();
    assert_eq!(filter.group_id, Some(group));
    assert_eq!(
        search_addresses(&s, &filter, today())
            .unwrap()
            .open_recipients,
        1
    );
    assert_eq!(
        search_addresses(&s, &orgs_only(), today())
            .unwrap()
            .open_recipients,
        0
    );
    assert_eq!(list_groups(&s).unwrap()[0].name, "GV");
    assert_eq!(group_open_count(&s, group, today()).unwrap(), 1);

    let list = group_recipients(&s, group, today()).unwrap();
    let invoice = list[0].options[1].choice;
    let verwaltung_core::query::recipients::RecipientChoice::Email { id: invoice_id } = invoice
    else {
        panic!("weitere Mail erwartet");
    };
    set_group_recipients(
        &mut s,
        group,
        vec![ChoiceEntry {
            organisation_id: id,
            choice: ChoiceInput::Email { id: invoice_id },
        }],
    )
    .unwrap();
    let result = search_addresses(&s, &filter, today()).unwrap();
    assert_eq!(result.open_recipients, 0);
    assert_eq!(result.joined_emails, "buchhaltung@beck.test");
    assert_eq!(group_open_count(&s, group, today()).unwrap(), 0);
}

#[test]
fn save_group_from_group_copies_choices() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let id = org(&mut s, "Beck am Bach", "info@beck.test");
    add_org_email(&mut s, id, "buchhaltung@beck.test", None).unwrap();
    let group = save_group(&mut s, "GV", &orgs_only()).unwrap();
    set_group_recipients(
        &mut s,
        group,
        vec![ChoiceEntry {
            organisation_id: id,
            choice: ChoiceInput::Main,
        }],
    )
    .unwrap();
    let filter = load_group(&s, group).unwrap();
    let copy = save_group(&mut s, "GV Kopie", &filter).unwrap();
    assert!(group_recipients(&s, copy, today()).unwrap()[0]
        .chosen
        .is_some());
}

#[test]
fn duplicates_listed_dismissed_and_merged_with_backup() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    let a = person(&mut s, "Hans", "Müller");
    let b = person(&mut s, "Hans", "Mueller");
    let c = person(&mut s, "Hans", "Müller");
    assert_eq!(list_duplicates(&s, today()).unwrap()[0].len(), 3);
    dismiss_duplicate(&mut s, a, c).unwrap();
    assert_eq!(person_duplicates(&s, a, today()).unwrap().len(), 1);

    let backups = |s: &Session| {
        let path = db_path(dir.path());
        let _ = s;
        list(&local_backup_dir(&path), &db_stem(&path))
            .unwrap()
            .len()
    };
    let before = backups(&s);
    let input = PersonInput {
        first_name: Some("Hans".into()),
        last_name: "Müller".into(),
        ..Default::default()
    };
    let merged = merge_persons(&mut s, a, b, &input, Local::now()).unwrap();
    assert_eq!(merged.id, a);
    assert_eq!(backups(&s), before + 1);
    assert!(s.read(|c| persons::get(c, b)).is_err());
}

#[test]
fn read_only_session_cannot_merge() {
    let dir = tempfile::tempdir().unwrap();
    let mut anna = fresh_session(dir.path());
    let a = person(&mut anna, "Hans", "Müller");
    let b = person(&mut anna, "Hans", "Müller");
    let mut ben = Session::default();
    ben.open(&db_path(dir.path()), &who("ben")).unwrap();
    let input = PersonInput {
        last_name: "Müller".into(),
        ..Default::default()
    };
    let err = merge_persons(&mut ben, a, b, &input, Local::now()).unwrap_err();
    assert_eq!(err.0, READ_ONLY);
}

#[test]
fn deleted_group_in_filter_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    org(&mut s, "Beck am Bach", "info@beck.test");
    let filter = Filter {
        group_id: Some(999),
        ..Default::default()
    };
    let result = search_addresses(&s, &filter, today()).unwrap();
    assert_eq!(result.rows.len(), 1);
    assert_eq!(result.open_recipients, 0);
}
