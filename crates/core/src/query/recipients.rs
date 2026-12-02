//! Empfänger pro Gruppe: welche Mail oder Person bei Betrieben mit mehreren Möglichkeiten gilt.
//! Ohne (gültige) Wahl gilt die Hauptmail; solche Betriebe zählen als „offen“.

use chrono::NaiveDate;
use std::collections::HashMap;

use rusqlite::{named_params, params, Connection};
use serde::{Deserialize, Serialize};

use super::filter::{search, ContactRow, EntryKind};
use super::saved_groups;
use crate::error::Result;
use crate::repo::affiliations::CURRENT_SQL;
use crate::repo::{org_emails, organisations};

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
    /// Ort, damit gleich klingende Betriebe im Fenster unterscheidbar sind.
    pub city: Option<String>,
    pub options: Vec<RecipientOption>,
    pub chosen: Option<RecipientChoice>,
}

/// Alle Angaben für die Möglichkeiten, mit wenigen Abfragen auf einmal geladen.
struct Index {
    main: HashMap<i64, (Option<String>, Option<String>)>,
    extras: HashMap<i64, Vec<(i64, String, Option<String>)>>,
    people: HashMap<i64, Vec<(i64, String, String, String)>>,
    stored: HashMap<i64, RecipientChoice>,
}

impl Index {
    fn load(conn: &Connection, group_id: Option<i64>, today: NaiveDate) -> Result<Index> {
        let mut main = HashMap::new();
        let mut stmt = conn.prepare("SELECT id, email, email_label FROM organisations")?;
        for row in stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))? {
            let (id, mail, label): (i64, Option<String>, Option<String>) = row?;
            main.insert(id, (mail, label));
        }
        let mut extras: HashMap<i64, Vec<_>> = HashMap::new();
        let mut stmt = conn.prepare(
            "SELECT organisation_id, id, address, label FROM organisation_emails ORDER BY sort, id",
        )?;
        for row in stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))? {
            let (org, id, address, label): (i64, i64, String, Option<String>) = row?;
            extras.entry(org).or_default().push((id, address, label));
        }
        let mut people: HashMap<i64, Vec<_>> = HashMap::new();
        let sql = format!(
            "SELECT a.organisation_id, p.id, trim(coalesce(p.first_name || ' ', '') || p.last_name), \
             p.email, f.name FROM affiliations a JOIN persons p ON p.id = a.person_id \
             JOIN lookup_values f ON f.id = a.function_id \
             WHERE p.email IS NOT NULL AND {CURRENT_SQL} ORDER BY a.id"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(named_params! { ":today": today }, |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?;
        for row in rows {
            let (org, id, name, mail, function): (i64, i64, String, String, String) = row?;
            people
                .entry(org)
                .or_default()
                .push((id, name, mail, function));
        }
        let mut stored = HashMap::new();
        if let Some(group_id) = group_id {
            let mut stmt = conn.prepare(
                "SELECT organisation_id, email_id, person_id FROM group_recipients WHERE group_id = ?1",
            )?;
            for row in stmt.query_map([group_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))? {
                let (org, email, person): (i64, Option<i64>, Option<i64>) = row?;
                stored.insert(org, choice_of(email, person));
            }
        }
        Ok(Index {
            main,
            extras,
            people,
            stored,
        })
    }

    /// Hauptmail, weitere Mails und aktuell verknüpfte Personen mit eigener, noch nicht genannter Mail.
    fn options(&self, org_id: i64) -> Vec<RecipientOption> {
        let mut options = Vec::new();
        if let Some((Some(main), label)) = self.main.get(&org_id) {
            options.push(RecipientOption {
                choice: RecipientChoice::Main,
                label: with_label(main, label.as_deref(), true),
                email: main.clone(),
                main: true,
            });
        }
        for (id, address, label) in self.extras.get(&org_id).into_iter().flatten() {
            options.push(RecipientOption {
                choice: RecipientChoice::Email { id: *id },
                label: with_label(address, label.as_deref(), false),
                email: address.clone(),
                main: false,
            });
        }
        for (id, name, mail, function) in self.people.get(&org_id).into_iter().flatten() {
            let choice = RecipientChoice::Person { id: *id };
            let known = options
                .iter()
                .any(|o| o.choice == choice || o.email.to_lowercase() == mail.to_lowercase());
            if !known {
                options.push(RecipientOption {
                    choice,
                    label: format!("{name} – {function} – {mail}"),
                    email: mail.clone(),
                    main: false,
                });
            }
        }
        options
    }

    /// Gültige gespeicherte Wahl; ohne Hauptmail gilt eine einzige Möglichkeit ohne Frage.
    fn chosen(&self, org_id: i64, options: &[RecipientOption]) -> Option<RecipientOption> {
        let stored = self
            .stored
            .get(&org_id)
            .and_then(|c| options.iter().find(|o| &o.choice == c));
        match (stored, options) {
            (Some(o), _) => Some(o.clone()),
            (None, [only]) if !only.main => Some(only.clone()),
            _ => None,
        }
    }
}

/// Hauptmail, weitere Mails und aktuell verknüpfte Personen mit eigener Mail.
pub fn options(conn: &Connection, org_id: i64, today: NaiveDate) -> Result<Vec<RecipientOption>> {
    organisations::get(conn, org_id)?;
    Ok(Index::load(conn, None, today)?.options(org_id))
}

/// Betriebe der Gruppe mit mehr als einer Möglichkeit; offene zuerst, dann nach Name.
pub fn for_group(conn: &Connection, group_id: i64, today: NaiveDate) -> Result<Vec<OrgRecipients>> {
    let index = Index::load(conn, Some(group_id), today)?;
    let mut list = Vec::new();
    for row in group_rows(conn, group_id, today)? {
        let options = index.options(row.id);
        if options.len() < 2 {
            continue;
        }
        let chosen = index.chosen(row.id, &options).map(|o| o.choice);
        list.push(OrgRecipients {
            organisation_id: row.id,
            name: row.display_name,
            city: row.city,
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
            ChoiceInput::New { address, label } => existing(conn, *org_id, address)?.map_or_else(
                || {
                    org_emails::add(conn, *org_id, address, label.as_deref())
                        .map(|e| RecipientChoice::Email { id: e.id })
                },
                Ok,
            )?,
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
    let index = Index::load(conn, Some(group_id), today)?;
    let mut open = 0;
    for row in rows
        .iter_mut()
        .filter(|r| r.kind == EntryKind::Organisation)
    {
        let options = index.options(row.id);
        match index.chosen(row.id, &options) {
            Some(option) => {
                let lower = option.email.to_lowercase();
                let mut all: Vec<String> = row.email.take().into_iter().collect();
                all.append(&mut row.other_emails);
                row.other_emails = all
                    .into_iter()
                    .filter(|a| a.to_lowercase() != lower)
                    .collect();
                row.email = Some(option.email);
            }
            None if options.len() > 1 => open += 1,
            None => {}
        }
    }
    Ok(open)
}

/// Gibt es die Adresse beim Betrieb schon, gilt diese Möglichkeit statt einer neuen Mail.
fn existing(conn: &Connection, org_id: i64, address: &str) -> Result<Option<RecipientChoice>> {
    let lower = address.trim().to_lowercase();
    if organisations::get(conn, org_id)?
        .email
        .is_some_and(|m| m.to_lowercase() == lower)
    {
        return Ok(Some(RecipientChoice::Main));
    }
    Ok(org_emails::list(conn, org_id)?
        .into_iter()
        .find(|e| e.address.to_lowercase() == lower)
        .map(|e| RecipientChoice::Email { id: e.id }))
}

fn group_rows(conn: &Connection, group_id: i64, today: NaiveDate) -> Result<Vec<ContactRow>> {
    let filter = saved_groups::load(conn, group_id)?;
    Ok(search(conn, &filter, today)?
        .into_iter()
        .filter(|r| r.kind == EntryKind::Organisation)
        .collect())
}

fn choice_of(email: Option<i64>, person: Option<i64>) -> RecipientChoice {
    match (email, person) {
        (Some(id), _) => RecipientChoice::Email { id },
        (None, Some(id)) => RecipientChoice::Person { id },
        (None, None) => RecipientChoice::Main,
    }
}

fn with_label(address: &str, label: Option<&str>, main: bool) -> String {
    match (label, main) {
        (Some(l), true) => format!("{address} – {l} (Hauptmail)"),
        (None, true) => format!("{address} (Hauptmail)"),
        (Some(l), false) => format!("{address} – {l}"),
        (None, false) => address.to_string(),
    }
}
