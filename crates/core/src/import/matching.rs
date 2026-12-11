//! Abgleich der Zeilen einer Personenliste mit den Personen der Adresskartei:
//! gleicher Name (Gross/Klein, Leerzeichen und Umlaut-Schreibweise egal) = Kandidat.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::NaiveDate;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::persons_plan::PersonsPlan;
use crate::error::Result;
use crate::repo::duplicates::name_key;
use crate::repo::persons::{self, Person};
use crate::repo::{affiliations, organisations};

const STALE: &str = "Die Adresskartei hat sich seit der Vorschau geändert. Bitte erneut prüfen.";
const TWICE: &str = "Eine Person kann nur von einer Zeile ergänzt werden.";

/// Was mit einer Zeile geschieht: neue Person anlegen oder eine bestehende ergänzen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Decision {
    New,
    Merge { id: i64 },
}

/// Eine bestehende Person, die zur Zeile passen könnte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub id: i64,
    pub display_name: String,
    pub city: Option<String>,
    /// Betriebe, bei denen die Person heute zugehört.
    pub organisations: Vec<String>,
    pub birth_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RowMatch {
    pub line: usize,
    pub candidates: Vec<Candidate>,
    pub default: Decision,
}

/// Zeilen mit mindestens einem Kandidaten. Vorgabe `Merge` nur bei genau einem Kandidaten,
/// den noch keine frühere Zeile als Vorgabe genommen hat.
pub fn match_rows(
    conn: &Connection,
    plan: &PersonsPlan,
    today: NaiveDate,
) -> Result<Vec<RowMatch>> {
    let by_name = persons_by_name(conn)?;
    let mut taken: HashSet<i64> = HashSet::new();
    let mut out = Vec::new();
    for row in &plan.rows {
        let key = name_key(row.input.first_name.as_deref(), &row.input.last_name);
        let Some(found) = by_name.get(&key) else {
            continue;
        };
        let default = match found.as_slice() {
            [only] if !taken.contains(&only.id) => {
                taken.insert(only.id);
                Decision::Merge { id: only.id }
            }
            _ => Decision::New,
        };
        out.push(RowMatch {
            line: row.line,
            candidates: found
                .iter()
                .map(|p| candidate(conn, p, today))
                .collect::<Result<Vec<_>>>()?,
            default,
        });
    }
    Ok(out)
}

/// Prüft die Entscheidungen des Benutzers gegen die Vorschau. Jede Zeile mit Treffer braucht
/// genau einen Eintrag, und es darf keine Entscheidung zu einer Zeile ohne Treffer geben;
/// sonst hat sich die Adresskartei seit der Vorschau geändert.
pub fn check_decisions(
    matches: &[RowMatch],
    decisions: &BTreeMap<usize, Decision>,
) -> std::result::Result<(), String> {
    let lines: HashSet<usize> = matches.iter().map(|m| m.line).collect();
    if decisions.len() != lines.len() || decisions.keys().any(|line| !lines.contains(line)) {
        return Err(STALE.into());
    }
    let mut used: HashSet<i64> = HashSet::new();
    let mut twice = false;
    for (line, decision) in decisions {
        let Decision::Merge { id } = decision else {
            continue;
        };
        let is_candidate = matches
            .iter()
            .find(|m| m.line == *line)
            .is_some_and(|m| m.candidates.iter().any(|c| c.id == *id));
        if !is_candidate {
            return Err(STALE.into());
        }
        twice |= !used.insert(*id);
    }
    if twice {
        return Err(TWICE.into());
    }
    Ok(())
}

/// Alle Personen in einem Durchgang, nach Namensschlüssel gruppiert (Reihenfolge nach ID).
fn persons_by_name(conn: &Connection) -> Result<HashMap<String, Vec<Person>>> {
    let mut all = persons::list(conn)?;
    all.sort_by_key(|p| p.id);
    let mut map: HashMap<String, Vec<Person>> = HashMap::new();
    for p in all {
        map.entry(name_key(p.first_name.as_deref(), &p.last_name))
            .or_default()
            .push(p);
    }
    Ok(map)
}

fn candidate(conn: &Connection, p: &Person, today: NaiveDate) -> Result<Candidate> {
    let mut names: Vec<String> = Vec::new();
    for a in affiliations::for_person(conn, p.id, false, today)? {
        let name = organisations::get(conn, a.organisation_id)?.name;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Ok(Candidate {
        id: p.id,
        display_name: p.display_name(),
        city: p.city.clone(),
        organisations: names,
        birth_date: p.birth_date,
    })
}
