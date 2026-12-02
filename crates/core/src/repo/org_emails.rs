//! Weitere Mailadressen eines Betriebs, je mit freier Bezeichnung.
//! Die Hauptmail bleibt in `organisations.email` (mit `email_label`).

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use super::organisations;
use crate::error::{CoreError, Result};
use crate::text::clean;

const ENTITY: &str = "Mail";
const INVALID: &str = "Bitte eine gültige Mailadresse eingeben.";
const DUPLICATE: &str = "Diese Mail ist beim Betrieb bereits erfasst.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrgEmail {
    pub id: i64,
    pub organisation_id: i64,
    pub address: String,
    pub label: Option<String>,
    pub sort: i64,
}

pub fn list(conn: &Connection, organisation_id: i64) -> Result<Vec<OrgEmail>> {
    let mut stmt = conn.prepare(
        "SELECT id, organisation_id, address, label, sort FROM organisation_emails \
         WHERE organisation_id = ?1 ORDER BY sort, id",
    )?;
    let rows = stmt.query_map([organisation_id], from_row)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn get(conn: &Connection, id: i64) -> Result<OrgEmail> {
    conn.query_row(
        "SELECT id, organisation_id, address, label, sort FROM organisation_emails WHERE id = ?1",
        [id],
        from_row,
    )
    .optional()?
    .ok_or(CoreError::NotFound { entity: ENTITY, id })
}

/// Hauptmail zuerst, dann die weiteren Mails in ihrer Reihenfolge.
pub fn all_addresses(conn: &Connection, organisation_id: i64) -> Result<Vec<String>> {
    let main = organisations::get(conn, organisation_id)?.email;
    Ok(main
        .into_iter()
        .chain(list(conn, organisation_id)?.into_iter().map(|e| e.address))
        .collect())
}

pub fn add(
    conn: &Connection,
    organisation_id: i64,
    address: &str,
    label: Option<&str>,
) -> Result<OrgEmail> {
    let address = valid_address(address)?;
    ensure_new(conn, organisation_id, &address, None)?;
    let sort: i64 = conn.query_row(
        "SELECT COALESCE(MAX(sort), -1) + 1 FROM organisation_emails WHERE organisation_id = ?1",
        [organisation_id],
        |r| r.get(0),
    )?;
    conn.execute(
        "INSERT INTO organisation_emails(organisation_id, address, label, sort) VALUES (?1, ?2, ?3, ?4)",
        params![organisation_id, address, clean_label(label), sort],
    )?;
    let created = get(conn, conn.last_insert_rowid())?;
    organisations::refresh_search_text(conn, organisation_id)?;
    Ok(created)
}

pub fn update(conn: &Connection, id: i64, address: &str, label: Option<&str>) -> Result<OrgEmail> {
    let current = get(conn, id)?;
    let address = valid_address(address)?;
    ensure_new(conn, current.organisation_id, &address, Some(id))?;
    conn.execute(
        "UPDATE organisation_emails SET address = ?1, label = ?2 WHERE id = ?3",
        params![address, clean_label(label), id],
    )?;
    organisations::refresh_search_text(conn, current.organisation_id)?;
    get(conn, id)
}

pub fn remove(conn: &Connection, id: i64) -> Result<()> {
    let current = get(conn, id)?;
    conn.execute("DELETE FROM organisation_emails WHERE id = ?1", [id])?;
    organisations::refresh_search_text(conn, current.organisation_id)
}

/// Macht eine weitere Mail zur Hauptmail; die bisherige Hauptmail wird zur weiteren Mail.
pub fn make_main(conn: &Connection, id: i64) -> Result<()> {
    let extra = get(conn, id)?;
    let org = organisations::get(conn, extra.organisation_id)?;
    match org.email {
        Some(old) => {
            conn.execute(
                "UPDATE organisation_emails SET address = ?1, label = ?2 WHERE id = ?3",
                params![old, org.email_label, id],
            )?;
        }
        None => {
            conn.execute("DELETE FROM organisation_emails WHERE id = ?1", [id])?;
        }
    }
    conn.execute(
        "UPDATE organisations SET email = ?1, email_label = ?2 WHERE id = ?3",
        params![extra.address, extra.label, org.id],
    )?;
    organisations::refresh_search_text(conn, org.id)
}

/// Alle verwendeten Bezeichnungen (für Vorschläge beim Tippen), ohne Duplikate.
pub fn labels(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT label FROM organisation_emails WHERE label IS NOT NULL \
         UNION SELECT email_label FROM organisations WHERE email_label IS NOT NULL",
    )?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let mut labels = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    labels.sort_by_key(|l| l.to_lowercase());
    labels.dedup_by_key(|l| l.to_lowercase());
    Ok(labels)
}

fn valid_address(address: &str) -> Result<String> {
    let trimmed = address.trim();
    if !trimmed.contains('@') || trimmed.contains(char::is_whitespace) {
        return Err(CoreError::Validation(INVALID.into()));
    }
    Ok(trimmed.to_string())
}

fn ensure_new(
    conn: &Connection,
    organisation_id: i64,
    address: &str,
    except: Option<i64>,
) -> Result<()> {
    let main = organisations::get(conn, organisation_id)?.email;
    let lower = address.to_lowercase();
    let taken = main.is_some_and(|m| m.to_lowercase() == lower)
        || list(conn, organisation_id)?
            .iter()
            .any(|e| Some(e.id) != except && e.address.to_lowercase() == lower);
    if taken {
        return Err(CoreError::Validation(DUPLICATE.into()));
    }
    Ok(())
}

fn clean_label(label: Option<&str>) -> Option<String> {
    clean(&label.map(String::from))
}

fn from_row(row: &Row) -> rusqlite::Result<OrgEmail> {
    Ok(OrgEmail {
        id: row.get(0)?,
        organisation_id: row.get(1)?,
        address: row.get(2)?,
        label: row.get(3)?,
        sort: row.get(4)?,
    })
}
