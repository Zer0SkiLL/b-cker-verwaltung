//! Wiederkehrende Termine ins nächste Jahr übertragen.

use std::collections::HashSet;

use rusqlite::{params, Connection};
use serde::Serialize;

use super::{list_year, Appointment};
use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TransferPreview {
    pub to_year: i32,
    pub create: usize,
    pub skipped_existing: usize,
}

/// Zählt, was `transfer_year` anlegen würde, ohne etwas zu ändern.
pub fn preview_transfer(conn: &Connection, from_year: i32) -> Result<TransferPreview> {
    let (to_create, skipped) = select(conn, from_year)?;
    Ok(TransferPreview {
        to_year: from_year + 1,
        create: to_create.len(),
        skipped_existing: skipped,
    })
}

/// Überträgt alle wiederkehrenden Termine, die im Folgejahr noch keinen Nachfolger haben.
/// Alles in einer Transaktion.
pub fn transfer_year(conn: &Connection, from_year: i32) -> Result<TransferPreview> {
    let tx = conn.unchecked_transaction()?;
    let (to_create, skipped) = select(&tx, from_year)?;
    let to_year = from_year + 1;
    for source in &to_create {
        copy_one(&tx, source, to_year)?;
    }
    tx.commit()?;
    Ok(TransferPreview {
        to_year,
        create: to_create.len(),
        skipped_existing: skipped,
    })
}

/// Wiederkehrende Termine ohne Nachfolger und die Anzahl der übersprungenen.
/// Nachfolger: Verweis `copied_from_id` oder gleicher Name im Zieljahr
/// (in Rust verglichen, da SQLites `lower()` Umlaute nicht erfasst).
fn select(conn: &Connection, from_year: i32) -> Result<(Vec<Appointment>, usize)> {
    let target = list_year(conn, from_year + 1)?;
    let copied: HashSet<i64> = target.iter().filter_map(|a| a.copied_from_id).collect();
    let names: HashSet<String> = target.iter().map(|a| key(&a.name)).collect();
    let sources = list_year(conn, from_year)?
        .into_iter()
        .filter(|a| a.recurring);
    let (skipped, to_create): (Vec<_>, Vec<_>) =
        sources.partition(|a| copied.contains(&a.id) || names.contains(&key(&a.name)));
    Ok((to_create, skipped.len()))
}

fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

fn copy_one(conn: &Connection, source: &Appointment, to_year: i32) -> Result<()> {
    conn.execute(
        "INSERT INTO appointments(year, name, kind_id, recurring, location, copied_from_id, group_name) \
         VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6)",
        params![
            to_year,
            source.name,
            source.kind_id,
            source.location,
            source.id,
            source.group_name
        ],
    )?;
    let new_id = conn.last_insert_rowid();
    conn.execute(
        "INSERT INTO appointment_participants(appointment_id, person_id, person_name) \
         SELECT ?1, person_id, person_name FROM appointment_participants \
         WHERE appointment_id = ?2 AND person_id IS NOT NULL ORDER BY id",
        [new_id, source.id],
    )?;
    conn.execute(
        "INSERT INTO appointment_checks(appointment_id, name, sort) \
         SELECT ?1, name, sort FROM appointment_checks WHERE appointment_id = ?2 ORDER BY sort, id",
        [new_id, source.id],
    )?;
    Ok(())
}
