//! Teilnehmer eines Termins mit ihren vier Häkchen.

use std::collections::HashSet;

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use super::{
    from_row as from_appointment_row, get, Appointment, COLUMNS as APPOINTMENT_COLUMNS, YEAR_ORDER,
};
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
    let rows = stmt.query_map([appointment_id], |r| from_row_at(r, 0))?;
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

/// Ein Termin einer Person mit deren Häkchen darin.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonAppointment {
    pub appointment: Appointment,
    pub kind_name: Option<String>,
    pub participant: Participant,
}

/// Alle Termine, an denen die Person teilnimmt: Jahr absteigend, innerhalb des Jahres
/// wie auf der Termine-Seite.
pub fn for_person(conn: &Connection, person_id: i64) -> Result<Vec<PersonAppointment>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {}, {}, k.name FROM appointment_participants p \
         JOIN appointments a ON a.id = p.appointment_id \
         LEFT JOIN lookup_values k ON k.id = a.kind_id \
         WHERE p.person_id = ?1 ORDER BY a.year DESC, {YEAR_ORDER}",
        qualified("a", APPOINTMENT_COLUMNS),
        qualified("p", COLUMNS),
    ))?;
    let participant_at = APPOINTMENT_COLUMNS.split(',').count();
    let kind_at = participant_at + COLUMNS.split(',').count();
    let rows = stmt.query_map([person_id], |r| {
        Ok(PersonAppointment {
            appointment: from_appointment_row(r)?,
            participant: from_row_at(r, participant_at)?,
            kind_name: r.get(kind_at)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// „a, b“ wird zu „t.a, t.b“.
fn qualified(table: &str, columns: &str) -> String {
    columns
        .split(',')
        .map(|c| format!("{table}.{}", c.trim()))
        .collect::<Vec<_>>()
        .join(", ")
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
    let current = get_participant(conn, participant_id)?;
    check_allowed(&current, flag, value)?;
    let p = apply_flag(&current, flag, value);
    save_flags(conn, &p)?;
    Ok(p)
}

/// Setzt ein Häkchen bei allen Teilnehmern eines Termins, nach denselben Regeln wie
/// `set_flag`: Zeilen, bei denen das Setzen nicht erlaubt ist, bleiben unverändert.
/// Alles in einer Transaktion; Rückgabe ist die Anzahl tatsächlich geänderter Zeilen.
pub fn set_flag_all(
    conn: &Connection,
    appointment_id: i64,
    flag: Flag,
    value: bool,
) -> Result<usize> {
    get(conn, appointment_id)?;
    let tx = conn.unchecked_transaction()?;
    let mut changed = 0;
    for current in list(&tx, appointment_id)? {
        if check_allowed(&current, flag, value).is_err() {
            continue;
        }
        let next = apply_flag(&current, flag, value);
        if next != current {
            save_flags(&tx, &next)?;
            changed += 1;
        }
    }
    tx.commit()?;
    Ok(changed)
}

/// Voraussetzungen fürs Setzen: Anwesend braucht Einladung, Honorar Anwesenheit.
fn check_allowed(p: &Participant, flag: Flag, value: bool) -> Result<()> {
    match (flag, value) {
        (Flag::Attended, true) if !p.invited => {
            Err(validation("Anwesend setzt eine Einladung voraus."))
        }
        (Flag::FeePaid, true) if !p.attended => {
            Err(validation("Honorar setzt Anwesenheit voraus."))
        }
        _ => Ok(()),
    }
}

/// Neue Häkchen einer Zeile; das Entfernen nimmt die abhängigen Häkchen mit.
fn apply_flag(current: &Participant, flag: Flag, value: bool) -> Participant {
    let mut p = current.clone();
    match flag {
        Flag::Invited => {
            p.invited = value;
            if !value {
                p.attended = false;
                p.fee_paid = false;
            }
        }
        Flag::Attended => {
            p.attended = value;
            if !value {
                p.fee_paid = false;
            }
        }
        Flag::FeePaid => p.fee_paid = value,
        Flag::MinutesSent => p.minutes_sent = value,
    }
    p
}

fn save_flags(conn: &Connection, p: &Participant) -> Result<()> {
    conn.execute(
        "UPDATE appointment_participants SET invited = ?1, attended = ?2, fee_paid = ?3, \
         minutes_sent = ?4 WHERE id = ?5",
        params![p.invited, p.attended, p.fee_paid, p.minutes_sent, p.id],
    )?;
    Ok(())
}

fn get_participant(conn: &Connection, id: i64) -> Result<Participant> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM appointment_participants WHERE id = ?1"),
        [id],
        |r| from_row_at(r, 0),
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

/// Liest die Spalten von `COLUMNS`, die ab Spalte `at` der Zeile stehen.
fn from_row_at(row: &Row, at: usize) -> rusqlite::Result<Participant> {
    Ok(Participant {
        id: row.get(at)?,
        appointment_id: row.get(at + 1)?,
        person_id: row.get(at + 2)?,
        person_name: row.get(at + 3)?,
        invited: row.get(at + 4)?,
        attended: row.get(at + 5)?,
        fee_paid: row.get(at + 6)?,
        minutes_sent: row.get(at + 7)?,
    })
}
