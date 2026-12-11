//! Teilnahme eines Jahres als Tabelle (Excel-Export): eine Zeile pro Person, eine Spalte
//! pro Termin, am Schluss die Zahl der Anwesenheiten.

use std::collections::HashMap;

use rusqlite::Connection;

use super::{group_sort_key, list_year, Appointment};
use crate::error::Result;
use crate::export::{SheetExtras, Table};

const PRESENT: &str = "anwesend";
const INVITED: &str = "eingeladen";
const TOTAL_HEADER: &str = "Anwesend total";

/// Eine Person der Tabelle: lebende über ihre Nummer, gelöschte über den gespeicherten Namen.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum PersonKey {
    Live(i64),
    Deleted(String),
}

struct Row {
    last_name: String,
    first_name: String,
    /// Termin-Nummer zu Zelle („anwesend“ oder „eingeladen“).
    cells: HashMap<i64, &'static str>,
}

/// Teilnahme eines Jahres, bereit zum Schreiben.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    pub table: Table,
    /// Gruppenzeile über der Kopfzeile (nur wenn das Jahr Gruppen hat) und die Zahlenspalte.
    pub extras: SheetExtras,
}

/// Teilnahme des Jahres. Spalten: Nachname, Vorname, die Termine (Reihenfolge der
/// Termine-Seite: Gruppen alphabetisch, ohne Gruppe zuletzt, innen wie `list_year`),
/// „Anwesend total“ (als Zahl). Hat das Jahr Gruppen, steht eine Gruppenzeile über der
/// Kopfzeile (`extras.band`). Honorar und Protokoll fehlen bewusst.
pub fn sheet(conn: &Connection, year: i32) -> Result<Sheet> {
    let columns = ordered(list_year(conn, year)?);
    let people = load_people(conn, year)?;
    let mut headers = vec!["Nachname".to_string(), "Vorname".to_string()];
    headers.extend(columns.iter().map(header));
    headers.push(TOTAL_HEADER.to_string());
    let band = columns
        .iter()
        .any(|a| a.group_name.is_some())
        .then(|| group_band(&columns));
    let rows = people.iter().map(|p| person_row(p, &columns)).collect();
    Ok(Sheet {
        extras: SheetExtras {
            band,
            numeric_columns: vec![headers.len() - 1],
        },
        table: Table { headers, rows },
    })
}

/// Termine nach Gruppe: Gruppen nach `group_sort_key` (gleiche Regel wie `groupSections`
/// der Oberfläche), ohne Gruppe zuletzt, innerhalb einer Gruppe die Reihenfolge der Eingabe.
fn ordered(appointments: Vec<Appointment>) -> Vec<Appointment> {
    let mut names: Vec<String> = Vec::new();
    for name in appointments.iter().filter_map(|a| a.group_name.as_ref()) {
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    names.sort_by_cached_key(|n| group_sort_key(n));
    let mut sorted: Vec<Appointment> = names
        .iter()
        .flat_map(|n| {
            appointments
                .iter()
                .filter(|a| a.group_name.as_ref() == Some(n))
        })
        .cloned()
        .collect();
    sorted.extend(
        appointments
            .iter()
            .filter(|a| a.group_name.is_none())
            .cloned(),
    );
    sorted
}

fn header(a: &Appointment) -> String {
    match a.date {
        Some(date) => format!("{} {}", date.format("%d.%m."), a.name),
        None => a.name.clone(),
    }
}

fn group_band(columns: &[Appointment]) -> Vec<String> {
    let mut row = vec![String::new(), String::new()];
    row.extend(
        columns
            .iter()
            .map(|a| a.group_name.clone().unwrap_or_default()),
    );
    row.push(String::new());
    row
}

fn person_row(person: &Row, columns: &[Appointment]) -> Vec<String> {
    let mut row = vec![person.last_name.clone(), person.first_name.clone()];
    let mut present = 0;
    for a in columns {
        let cell = person.cells.get(&a.id).copied().unwrap_or("");
        if cell == PRESENT {
            present += 1;
        }
        row.push(cell.to_string());
    }
    row.push(present.to_string());
    row
}

/// Alle Personen mit mindestens einer Teilnahme im Jahr, sortiert nach Nachname, Vorname.
fn load_people(conn: &Connection, year: i32) -> Result<Vec<Row>> {
    let mut stmt = conn.prepare(
        "SELECT p.appointment_id, p.person_id, p.person_name, p.invited, p.attended, \
                pe.last_name, pe.first_name \
         FROM appointment_participants p \
         JOIN appointments a ON a.id = p.appointment_id \
         LEFT JOIN persons pe ON pe.id = p.person_id \
         WHERE a.year = ?1 ORDER BY p.id",
    )?;
    let found = stmt.query_map([year], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, Option<i64>>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, bool>(3)?,
            r.get::<_, bool>(4)?,
            r.get::<_, Option<String>>(5)?,
            r.get::<_, Option<String>>(6)?,
        ))
    })?;
    let mut order: Vec<PersonKey> = Vec::new();
    let mut by_key: HashMap<PersonKey, Row> = HashMap::new();
    for entry in found {
        let (appointment_id, person_id, stored, invited, attended, last, first) = entry?;
        let (key, last_name, first_name) = match (person_id, last) {
            (Some(id), Some(last)) => (PersonKey::Live(id), last, first.unwrap_or_default()),
            _ => (PersonKey::Deleted(stored.clone()), stored, String::new()),
        };
        let row = by_key.entry(key.clone()).or_insert_with(|| {
            order.push(key.clone());
            Row {
                last_name,
                first_name,
                cells: HashMap::new(),
            }
        });
        if attended {
            row.cells.insert(appointment_id, PRESENT);
        } else if invited {
            // Eine schon eingetragene Anwesenheit (gleichnamige gelöschte Person) bleibt.
            row.cells.entry(appointment_id).or_insert(INVITED);
        }
    }
    let mut rows: Vec<Row> = order.iter().filter_map(|k| by_key.remove(k)).collect();
    rows.sort_by_cached_key(|r| (group_sort_key(&r.last_name), group_sort_key(&r.first_name)));
    Ok(rows)
}
