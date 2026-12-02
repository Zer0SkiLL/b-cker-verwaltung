//! Empfänger pro Gruppe: welche Mail oder Person bei Betrieben mit mehreren Möglichkeiten gilt.
//! Ohne (gültige) Wahl gilt die Hauptmail; solche Betriebe zählen als „offen“.

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use super::filter::{search, ContactRow, EntryKind};
use super::saved_groups;
use crate::error::Result;
use crate::repo::{affiliations, lookups, org_emails, organisations, persons};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum RecipientChoice {
    Main,
    Email { id: i64 },
    Person { id: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum ChoiceInput {
    Main,
    Email {
        id: i64,
    },
    Person {
        id: i64,
    },
    New {
        address: String,
        label: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecipientOption {
    pub choice: RecipientChoice,
    pub email: String,
    pub label: String,
    pub main: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OrgRecipients {
    pub organisation_id: i64,
    pub name: String,
    pub options: Vec<RecipientOption>,
    pub chosen: Option<RecipientChoice>,
}

/// Hauptmail, weitere Mails und aktuell verknüpfte Personen mit eigener Mail.
pub fn options(conn: &Connection, org_id: i64, today: NaiveDate) -> Result<Vec<RecipientOption>> {
    let org = organisations::get(conn, org_id)?;
    let mut options = Vec::new();
    if let Some(main) = org.email {
        options.push(RecipientOption {
            choice: RecipientChoice::Main,
            label: with_label(&main, org.email_label.as_deref(), true),
            email: main,
            main: true,
        });
    }
    for e in org_emails::list(conn, org_id)? {
        options.push(RecipientOption {
            choice: RecipientChoice::Email { id: e.id },
            label: with_label(&e.address, e.label.as_deref(), false),
            email: e.address,
            main: false,
        });
    }
    for a in affiliations::for_organisation(conn, org_id, false, today)? {
        let p = persons::get(conn, a.person_id)?;
        let Some(mail) = p.email.clone() else {
            continue;
        };
        if options
            .iter()
            .any(|o| o.choice == RecipientChoice::Person { id: p.id })
        {
            continue;
        }
        let function = lookups::get(conn, a.function_id)?.name;
        options.push(RecipientOption {
            choice: RecipientChoice::Person { id: p.id },
            label: format!("{} – {function} – {mail}", p.display_name()),
            email: mail,
            main: false,
        });
    }
    Ok(options)
}

/// Betriebe der Gruppe mit mehr als einer Möglichkeit; offene zuerst, dann nach Name.
pub fn for_group(conn: &Connection, group_id: i64, today: NaiveDate) -> Result<Vec<OrgRecipients>> {
    let mut list = Vec::new();
    for row in group_rows(conn, group_id, today)? {
        let options = options(conn, row.id, today)?;
        if options.len() < 2 {
            continue;
        }
        let chosen = stored(conn, group_id, row.id)?.filter(|c| is_valid(&options, c));
        list.push(OrgRecipients {
            organisation_id: row.id,
            name: row.display_name,
            options,
            chosen,
        });
    }
    list.sort_by_cached_key(|o| (o.chosen.is_some(), o.name.to_lowercase()));
    Ok(list)
}

pub fn open_count(conn: &Connection, group_id: i64, today: NaiveDate) -> Result<usize> {
    Ok(for_group(conn, group_id, today)?
        .iter()
        .filter(|o| o.chosen.is_none())
        .count())
}

/// Speichert die Wahl pro Betrieb; „Andere Mail“ wird beim Betrieb als weitere Mail erfasst.
pub fn set(conn: &Connection, group_id: i64, choices: &[(i64, ChoiceInput)]) -> Result<()> {
    for (org_id, input) in choices {
        let choice = match input {
            ChoiceInput::Main => RecipientChoice::Main,
            ChoiceInput::Email { id } => RecipientChoice::Email { id: *id },
            ChoiceInput::Person { id } => RecipientChoice::Person { id: *id },
            ChoiceInput::New { address, label } => RecipientChoice::Email {
                id: org_emails::add(conn, *org_id, address, label.as_deref())?.id,
            },
        };
        let (email_id, person_id) = match choice {
            RecipientChoice::Main => (None, None),
            RecipientChoice::Email { id } => (Some(id), None),
            RecipientChoice::Person { id } => (None, Some(id)),
        };
        conn.execute(
            "INSERT INTO group_recipients(group_id, organisation_id, email_id, person_id) \
             VALUES (?1, ?2, ?3, ?4) ON CONFLICT(group_id, organisation_id) \
             DO UPDATE SET email_id = excluded.email_id, person_id = excluded.person_id",
            params![group_id, org_id, email_id, person_id],
        )?;
    }
    Ok(())
}

/// Übernimmt die Wahl einer Gruppe für eine andere (bestehende Wahl dort wird ersetzt).
pub fn copy(conn: &Connection, from_group: i64, to_group: i64) -> Result<()> {
    if from_group == to_group {
        return Ok(());
    }
    conn.execute(
        "INSERT INTO group_recipients(group_id, organisation_id, email_id, person_id) \
         SELECT ?2, organisation_id, email_id, person_id FROM group_recipients WHERE group_id = ?1 \
         ON CONFLICT(group_id, organisation_id) \
         DO UPDATE SET email_id = excluded.email_id, person_id = excluded.person_id",
        params![from_group, to_group],
    )?;
    Ok(())
}

/// Setzt bei Betriebszeilen die gewählte Mail; gibt die Anzahl offener Betriebe zurück.
pub fn resolve(
    conn: &Connection,
    group_id: i64,
    rows: &mut [ContactRow],
    today: NaiveDate,
) -> Result<usize> {
    let mut open = 0;
    for row in rows
        .iter_mut()
        .filter(|r| r.kind == EntryKind::Organisation)
    {
        let options = options(conn, row.id, today)?;
        let chosen =
            stored(conn, group_id, row.id)?.and_then(|c| options.iter().find(|o| o.choice == c));
        match chosen {
            Some(option) => {
                let lower = option.email.to_lowercase();
                row.other_emails = org_emails::all_addresses(conn, row.id)?
                    .into_iter()
                    .filter(|a| a.to_lowercase() != lower)
                    .collect();
                row.email = Some(option.email.clone());
            }
            None if options.len() > 1 => open += 1,
            None => {}
        }
    }
    Ok(open)
}

fn group_rows(conn: &Connection, group_id: i64, today: NaiveDate) -> Result<Vec<ContactRow>> {
    let filter = saved_groups::load(conn, group_id)?;
    Ok(search(conn, &filter, today)?
        .into_iter()
        .filter(|r| r.kind == EntryKind::Organisation)
        .collect())
}

fn stored(conn: &Connection, group_id: i64, org_id: i64) -> Result<Option<RecipientChoice>> {
    let row: Option<(Option<i64>, Option<i64>)> = conn
        .query_row(
            "SELECT email_id, person_id FROM group_recipients \
             WHERE group_id = ?1 AND organisation_id = ?2",
            params![group_id, org_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    Ok(row.map(|ids| match ids {
        (Some(id), _) => RecipientChoice::Email { id },
        (None, Some(id)) => RecipientChoice::Person { id },
        (None, None) => RecipientChoice::Main,
    }))
}

fn is_valid(options: &[RecipientOption], choice: &RecipientChoice) -> bool {
    options.iter().any(|o| &o.choice == choice)
}

fn with_label(address: &str, label: Option<&str>, main: bool) -> String {
    match (label, main) {
        (Some(l), true) => format!("{address} – {l} (Hauptmail)"),
        (None, true) => format!("{address} (Hauptmail)"),
        (Some(l), false) => format!("{address} – {l}"),
        (None, false) => address.to_string(),
    }
}
