//! Termine (Sitzungen, Prüfungen, Anlässe) eines Jahres.

use std::collections::HashSet;

use chrono::{Datelike, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use super::require_name;
use crate::error::{CoreError, Result};
use crate::text::clean;

pub mod attendance;
pub mod checks;
pub mod fill;
pub mod open;
pub mod participants;
pub mod transfer;

const ENTITY: &str = "Termin";

const COLUMNS: &str = "id, year, name, kind_id, date, time_from, time_to, all_day, recurring, \
                       location, reservation_confirmed, notes, copied_from_id, group_name, end_date";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Appointment {
    pub id: i64,
    pub year: i32,
    pub name: String,
    pub kind_id: Option<i64>,
    pub date: Option<NaiveDate>,
    pub time_from: Option<String>,
    pub time_to: Option<String>,
    pub all_day: bool,
    pub recurring: bool,
    pub location: Option<String>,
    pub reservation_confirmed: bool,
    pub notes: Option<String>,
    pub copied_from_id: Option<i64>,
    /// Gruppe als Freitext; `None` heisst „ohne Gruppe“.
    pub group_name: Option<String>,
    /// Letzter Tag eines mehrtägigen Termins; `None` heisst eintägig. Eingeordnet wird nach `date`.
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppointmentInput {
    pub name: String,
    pub kind_id: Option<i64>,
    pub date: Option<NaiveDate>,
    pub time_from: Option<String>,
    pub time_to: Option<String>,
    pub all_day: bool,
    pub recurring: bool,
    pub location: Option<String>,
    pub reservation_confirmed: bool,
    pub notes: Option<String>,
    pub group_name: Option<String>,
    #[serde(default)]
    pub end_date: Option<NaiveDate>,
}

/// Geprüfte und bereinigte Teile der Eingabe, bereit zum Speichern.
struct Checked {
    name: String,
    time_from: Option<String>,
    time_to: Option<String>,
    group_name: Option<String>,
    end_date: Option<NaiveDate>,
}

pub fn create(conn: &Connection, year: i32, input: &AppointmentInput) -> Result<Appointment> {
    let c = check(conn, year, None, input)?;
    conn.execute(
        "INSERT INTO appointments(year, name, kind_id, date, time_from, time_to, all_day, \
         recurring, location, reservation_confirmed, notes, group_name, end_date) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            year,
            c.name,
            input.kind_id,
            input.date,
            c.time_from,
            c.time_to,
            input.all_day,
            input.recurring,
            clean(&input.location),
            input.reservation_confirmed,
            clean(&input.notes),
            c.group_name,
            c.end_date,
        ],
    )?;
    get(conn, conn.last_insert_rowid())
}

/// Ändert einen Termin; das Jahr bleibt unverändert.
pub fn update(conn: &Connection, id: i64, input: &AppointmentInput) -> Result<Appointment> {
    let year = get(conn, id)?.year;
    let c = check(conn, year, Some(id), input)?;
    conn.execute(
        "UPDATE appointments SET name = ?1, kind_id = ?2, date = ?3, time_from = ?4, \
         time_to = ?5, all_day = ?6, recurring = ?7, location = ?8, \
         reservation_confirmed = ?9, notes = ?10, group_name = ?11, end_date = ?12 WHERE id = ?13",
        params![
            c.name,
            input.kind_id,
            input.date,
            c.time_from,
            c.time_to,
            input.all_day,
            input.recurring,
            clean(&input.location),
            input.reservation_confirmed,
            clean(&input.notes),
            c.group_name,
            c.end_date,
            id,
        ],
    )?;
    get(conn, id)
}

pub fn get(conn: &Connection, id: i64) -> Result<Appointment> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM appointments WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()?
    .ok_or(CoreError::NotFound { entity: ENTITY, id })
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    if conn.execute("DELETE FROM appointments WHERE id = ?1", [id])? == 0 {
        return Err(CoreError::NotFound { entity: ENTITY, id });
    }
    Ok(())
}

/// Reihenfolge der Termine innerhalb eines Jahres (Tabelle als `a` benannt): erst die ohne
/// Datum (nur nach Name), dann nach Datum, ganztags vor Uhrzeit. Gilt für die Termine-Seite
/// und die Termine einer Person.
const YEAR_ORDER: &str = "a.date IS NOT NULL, a.date, \
     CASE WHEN a.date IS NULL THEN 0 ELSE a.all_day END DESC, \
     CASE WHEN a.date IS NULL THEN NULL ELSE a.time_from END, a.name COLLATE NOCASE";

/// Termine eines Jahres in der Reihenfolge von [`YEAR_ORDER`].
pub fn list_year(conn: &Connection, year: i32) -> Result<Vec<Appointment>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM appointments a WHERE a.year = ?1 ORDER BY {YEAR_ORDER}"
    ))?;
    let rows = stmt.query_map([year], from_row)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Alle Jahre mit Terminen, aufsteigend.
pub fn years(conn: &Connection) -> Result<Vec<i32>> {
    let mut stmt = conn.prepare("SELECT DISTINCT year FROM appointments ORDER BY year")?;
    let rows = stmt.query_map([], |r| r.get(0))?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Sortierschlüssel für Gruppennamen: klein geschrieben, Umlaute und Akzente wie ihr
/// Grundbuchstabe („Ärzte“ steht bei A). Die Oberfläche sortiert gleich (`localeCompare`
/// mit `de-CH`, `sensitivity: 'base'`).
pub fn group_sort_key(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| match c {
            'ä' | 'à' | 'â' => 'a',
            'ö' => 'o',
            'ü' => 'u',
            'é' | 'è' | 'ê' => 'e',
            other => other,
        })
        .collect()
}

/// Alle bisher verwendeten Gruppen (alle Jahre), je einmal, alphabetisch ohne Gross/Klein
/// und Umlaute (siehe [`group_sort_key`]).
pub fn group_names(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT group_name FROM appointments WHERE group_name IS NOT NULL ORDER BY group_name",
    )?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let mut seen = HashSet::new();
    let mut names = Vec::new();
    for name in rows {
        let name = name?;
        if seen.insert(name.to_lowercase()) {
            names.push(name);
        }
    }
    names.sort_by_cached_key(|n| group_sort_key(n));
    Ok(names)
}

/// Bereinigt die Gruppe; gibt es sie schon (ohne Gross/Klein) in einem anderen Termin,
/// gilt deren Schreibweise. Verglichen wird in Rust, da SQLites `lower()` Umlaute nicht erfasst.
fn canonical_group(
    conn: &Connection,
    group: &Option<String>,
    own_id: Option<i64>,
) -> Result<Option<String>> {
    let Some(group) = clean(group) else {
        return Ok(None);
    };
    let wanted = group.to_lowercase();
    let mut stmt = conn.prepare(
        "SELECT group_name FROM appointments WHERE group_name IS NOT NULL AND id != ?1 ORDER BY id",
    )?;
    let existing = stmt
        .query_map([own_id.unwrap_or(-1)], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        .find(|g| g.to_lowercase() == wanted);
    Ok(Some(existing.unwrap_or(group)))
}

fn check(
    conn: &Connection,
    year: i32,
    own_id: Option<i64>,
    input: &AppointmentInput,
) -> Result<Checked> {
    let name = require_name(&input.name)?;
    let group_name = canonical_group(conn, &input.group_name, own_id)?;
    if input.date.is_some_and(|d| d.year() != year) {
        return Err(CoreError::Validation(format!(
            "Das Datum liegt nicht im Jahr {year}."
        )));
    }
    let end_date = check_end_date(input.date, input.end_date)?;
    if input.all_day {
        return Ok(Checked {
            name,
            time_from: None,
            time_to: None,
            group_name,
            end_date,
        });
    }
    let time_from = normalize_opt(&input.time_from)?;
    let time_to = normalize_opt(&input.time_to)?;
    if let (Some(f), Some(t)) = (&time_from, &time_to) {
        if t < f {
            return Err(CoreError::Validation(
                "Die Endzeit liegt vor der Startzeit.".into(),
            ));
        }
    }
    Ok(Checked {
        name,
        time_from,
        time_to,
        group_name,
        end_date,
    })
}

/// Der letzte Tag gilt nur mit Datum und nicht davor; gleich wie das Datum heisst eintägig.
fn check_end_date(date: Option<NaiveDate>, end: Option<NaiveDate>) -> Result<Option<NaiveDate>> {
    let Some(end) = end else { return Ok(None) };
    let Some(date) = date else {
        return Err(CoreError::Validation(
            "Der letzte Tag braucht ein Datum.".into(),
        ));
    };
    if end < date {
        return Err(CoreError::Validation(
            "Der letzte Tag liegt vor dem Datum.".into(),
        ));
    }
    Ok((end > date).then_some(end))
}

fn normalize_opt(value: &Option<String>) -> Result<Option<String>> {
    clean(value).map(|v| normalize_time(&v)).transpose()
}

/// Bringt „9:05“ in die Form „09:05“; alles andere als gültige Uhrzeit ist ein Fehler.
fn normalize_time(value: &str) -> Result<String> {
    let invalid = || CoreError::Validation("Ungültige Zeit (HH:MM)".into());
    let (h, m) = value.trim().split_once(':').ok_or_else(invalid)?;
    let digits = |s: &str, len: std::ops::RangeInclusive<usize>| {
        len.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
    };
    if !digits(h, 1..=2) || !digits(m, 2..=2) {
        return Err(invalid());
    }
    let h: u32 = h.parse().map_err(|_| invalid())?;
    let m: u32 = m.parse().map_err(|_| invalid())?;
    if h > 23 || m > 59 {
        return Err(invalid());
    }
    Ok(format!("{h:02}:{m:02}"))
}

fn from_row(row: &Row) -> rusqlite::Result<Appointment> {
    Ok(Appointment {
        id: row.get(0)?,
        year: row.get(1)?,
        name: row.get(2)?,
        kind_id: row.get(3)?,
        date: row.get(4)?,
        time_from: row.get(5)?,
        time_to: row.get(6)?,
        all_day: row.get(7)?,
        recurring: row.get(8)?,
        location: row.get(9)?,
        reservation_confirmed: row.get(10)?,
        notes: row.get(11)?,
        copied_from_id: row.get(12)?,
        group_name: row.get(13)?,
        end_date: row.get(14)?,
    })
}
