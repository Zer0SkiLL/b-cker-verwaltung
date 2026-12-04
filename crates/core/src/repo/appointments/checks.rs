//! Eigene Kontrollkästchen eines Termins (z. B. „Apéro bestellt“).

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;

use super::get;
use crate::error::{CoreError, Result};
use crate::repo::require_name;

const ENTITY: &str = "Kontrollkästchen";

const COLUMNS: &str = "id, appointment_id, name, done, sort";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    pub id: i64,
    pub appointment_id: i64,
    pub name: String,
    pub done: bool,
    pub sort: i64,
}

pub fn add(conn: &Connection, appointment_id: i64, name: &str) -> Result<Check> {
    get(conn, appointment_id)?;
    let name = require_name(name)?;
    ensure_unique(conn, appointment_id, &name, None)?;
    conn.execute(
        "INSERT INTO appointment_checks(appointment_id, name, sort) \
         VALUES (?1, ?2, (SELECT COALESCE(MAX(sort) + 1, 0) FROM appointment_checks \
                          WHERE appointment_id = ?1))",
        params![appointment_id, name],
    )?;
    get_check(conn, conn.last_insert_rowid())
}

pub fn rename(conn: &Connection, id: i64, name: &str) -> Result<Check> {
    let current = get_check(conn, id)?;
    let name = require_name(name)?;
    ensure_unique(conn, current.appointment_id, &name, Some(id))?;
    conn.execute(
        "UPDATE appointment_checks SET name = ?1 WHERE id = ?2",
        params![name, id],
    )?;
    get_check(conn, id)
}

pub fn set_done(conn: &Connection, id: i64, done: bool) -> Result<Check> {
    get_check(conn, id)?;
    conn.execute(
        "UPDATE appointment_checks SET done = ?1 WHERE id = ?2",
        params![done, id],
    )?;
    get_check(conn, id)
}

pub fn remove(conn: &Connection, id: i64) -> Result<()> {
    if conn.execute("DELETE FROM appointment_checks WHERE id = ?1", [id])? == 0 {
        return Err(CoreError::NotFound { entity: ENTITY, id });
    }
    Ok(())
}

pub fn list(conn: &Connection, appointment_id: i64) -> Result<Vec<Check>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM appointment_checks WHERE appointment_id = ?1 ORDER BY sort, id"
    ))?;
    let rows = stmt.query_map([appointment_id], from_row)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Namen sind je Termin eindeutig, ohne Beachtung von Gross-/Kleinschreibung
/// (in Rust verglichen, da SQLites `lower()` Umlaute und Akzente nicht erfasst).
fn ensure_unique(
    conn: &Connection,
    appointment_id: i64,
    name: &str,
    except: Option<i64>,
) -> Result<()> {
    let wanted = name.to_lowercase();
    let taken = list(conn, appointment_id)?
        .iter()
        .any(|c| Some(c.id) != except && c.name.to_lowercase() == wanted);
    if taken {
        return Err(CoreError::Validation(
            "Dieses Kontrollkästchen gibt es schon.".into(),
        ));
    }
    Ok(())
}

fn get_check(conn: &Connection, id: i64) -> Result<Check> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM appointment_checks WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()?
    .ok_or(CoreError::NotFound { entity: ENTITY, id })
}

fn from_row(row: &Row) -> rusqlite::Result<Check> {
    Ok(Check {
        id: row.get(0)?,
        appointment_id: row.get(1)?,
        name: row.get(2)?,
        done: row.get(3)?,
        sort: row.get(4)?,
    })
}
