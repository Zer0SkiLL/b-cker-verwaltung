//! Teilnehmer eines Termins mit ihren vier Häkchen.

use std::collections::HashSet;

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use super::get;
use crate::error::{CoreError, Result};
use crate::repo::persons;

const ENTITY: &str = "Teilnehmer";

const COLUMNS: &str = "id, appointment_id, person_id, person_name, invited, attended, \
                       fee_paid, minutes_sent";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Participant {
    pub id: i64,
    pub appointment_id: i64,
    pub person_id: Option<i64>,
    pub person_name: String,
    pub invited: bool,
    pub attended: bool,
    pub fee_paid: bool,
    pub minutes_sent: bool,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum Flag {
    Invited,
    Attended,
    FeePaid,
    MinutesSent,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AddResult {
    pub added: usize,
    pub already: usize,
}

/// Fügt Personen als Teilnehmer hinzu; bereits vorhandene werden übersprungen.
/// Alles oder nichts: eine unbekannte Person bricht den ganzen Aufruf ab.
pub fn add_people(conn: &Connection, appointment_id: i64, person_ids: &[i64]) -> Result<AddResult> {
    get(conn, appointment_id)?;
    let tx = conn.unchecked_transaction()?;
    let mut present = existing_person_ids(&tx, appointment_id)?;
    let mut added = 0;
    let mut already = 0;
    for &person_id in person_ids {
        if !present.insert(person_id) {
            already += 1;
            continue;
        }
        let name = persons::get(&tx, person_id)?.display_name();
        tx.execute(
            "INSERT INTO appointment_participants(appointment_id, person_id, person_name) \
             VALUES (?1, ?2, ?3)",
            params![appointment_id, person_id, name],
        )?;
        added += 1;
    }
    tx.commit()?;
    Ok(AddResult { added, already })
}

fn existing_person_ids(conn: &Connection, appointment_id: i64) -> Result<HashSet<i64>> {
    let mut stmt = conn.prepare(
        "SELECT person_id FROM appointment_participants \
         WHERE appointment_id = ?1 AND person_id IS NOT NULL",
    )?;
    let rows = stmt.query_map([appointment_id], |r| r.get(0))?;
    Ok(rows.collect::<rusqlite::Result<HashSet<_>>>()?)
}

pub fn list(conn: &Connection, appointment_id: i64) -> Result<Vec<Participant>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM appointment_participants WHERE appointment_id = ?1 \
         ORDER BY person_name COLLATE NOCASE, id"
    ))?;
    let rows = stmt.query_map([appointment_id], from_row)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Anzahl Termine, an denen die Person teilnimmt.
pub fn count_for_person(conn: &Connection, person_id: i64) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(DISTINCT appointment_id) FROM appointment_participants WHERE person_id = ?1",
        [person_id],
        |r| r.get(0),
    )?)
}

pub fn remove(conn: &Connection, participant_id: i64) -> Result<()> {
    let n = conn.execute(
        "DELETE FROM appointment_participants WHERE id = ?1",
        [participant_id],
    )?;
    if n == 0 {
        return Err(not_found(participant_id));
    }
    Ok(())
}

/// Setzt ein Häkchen. Anwesend setzt eine Einladung voraus, Honorar Anwesenheit;
/// das Entfernen einer Voraussetzung entfernt die davon abhängigen Häkchen.
pub fn set_flag(
    conn: &Connection,
    participant_id: i64,
    flag: Flag,
    value: bool,
) -> Result<Participant> {
    let mut p = get_participant(conn, participant_id)?;
    match (flag, value) {
        (Flag::Invited, v) => {
            p.invited = v;
            if !v {
                p.attended = false;
                p.fee_paid = false;
            }
        }
        (Flag::Attended, true) if !p.invited => {
            return Err(validation("Anwesend setzt eine Einladung voraus."));
        }
        (Flag::Attended, v) => {
            p.attended = v;
            if !v {
                p.fee_paid = false;
            }
        }
        (Flag::FeePaid, true) if !p.attended => {
            return Err(validation("Honorar setzt Anwesenheit voraus."));
        }
        (Flag::FeePaid, v) => p.fee_paid = v,
        (Flag::MinutesSent, v) => p.minutes_sent = v,
    }
    conn.execute(
        "UPDATE appointment_participants SET invited = ?1, attended = ?2, fee_paid = ?3, \
         minutes_sent = ?4 WHERE id = ?5",
        params![
            p.invited,
            p.attended,
            p.fee_paid,
            p.minutes_sent,
            participant_id
        ],
    )?;
    Ok(p)
}

fn get_participant(conn: &Connection, id: i64) -> Result<Participant> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM appointment_participants WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()?
    .ok_or_else(|| not_found(id))
}

fn not_found(id: i64) -> CoreError {
    CoreError::NotFound { entity: ENTITY, id }
}

fn validation(message: &str) -> CoreError {
    CoreError::Validation(message.into())
}

fn from_row(row: &Row) -> rusqlite::Result<Participant> {
    Ok(Participant {
        id: row.get(0)?,
        appointment_id: row.get(1)?,
        person_id: row.get(2)?,
        person_name: row.get(3)?,
        invited: row.get(4)?,
        attended: row.get(5)?,
        fee_paid: row.get(6)?,
        minutes_sent: row.get(7)?,
    })
}
