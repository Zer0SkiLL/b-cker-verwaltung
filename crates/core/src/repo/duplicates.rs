//! Gleichnamige Personen finden, als „keine Doppelung“ markieren und zusammenführen.

use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde::Serialize;

use super::{affiliations, organisations, persons};
use crate::error::{CoreError, Result};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DuplicateEntry {
    pub id: i64,
    pub display_name: String,
    pub organisations: Vec<String>,
    pub city: Option<String>,
}

/// Vergleichsschlüssel: Gross/Klein, Leerzeichen und Umlaut-Schreibweise spielen keine Rolle.
pub fn name_key(first: Option<&str>, last: &str) -> String {
    let full = format!("{} | {}", first.unwrap_or(""), last).to_lowercase();
    let mut out = String::new();
    for c in full.chars() {
        match c {
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'é' | 'è' | 'ê' | 'ë' => out.push('e'),
            'à' | 'â' | 'á' => out.push('a'),
            'ô' | 'ó' => out.push('o'),
            'î' | 'ï' | 'í' => out.push('i'),
            'ç' => out.push('c'),
            c => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Gruppen gleichnamiger Personen; nur, wenn mindestens ein Paar nicht ausgeschlossen ist.
pub fn find(conn: &Connection, today: NaiveDate) -> Result<Vec<Vec<DuplicateEntry>>> {
    let dismissed = dismissed(conn)?;
    let mut groups = Vec::new();
    for ids in same_name_groups(conn)?.into_values() {
        let open = ids.iter().enumerate().any(|(i, a)| {
            ids[i + 1..]
                .iter()
                .any(|b| !dismissed.contains(&pair(*a, *b)))
        });
        if open {
            groups.push(
                ids.iter()
                    .map(|id| entry(conn, *id, today))
                    .collect::<Result<Vec<_>>>()?,
            );
        }
    }
    groups.sort_by_cached_key(|g| g[0].display_name.to_lowercase());
    Ok(groups)
}

/// Andere Personen mit gleichem Namen, ohne ausgeschlossene Paare.
pub fn for_person(conn: &Connection, id: i64, today: NaiveDate) -> Result<Vec<DuplicateEntry>> {
    let p = persons::get(conn, id)?;
    let key = name_key(p.first_name.as_deref(), &p.last_name);
    let dismissed = dismissed(conn)?;
    same_name_groups(conn)?
        .remove(&key)
        .unwrap_or_default()
        .into_iter()
        .filter(|other| *other != id && !dismissed.contains(&pair(id, *other)))
        .map(|other| entry(conn, other, today))
        .collect()
}

pub fn dismiss(conn: &Connection, a: i64, b: i64) -> Result<()> {
    let (low, high) = pair(a, b);
    conn.execute(
        "INSERT OR IGNORE INTO not_duplicates(person_a, person_b) VALUES (?1, ?2)",
        params![low, high],
    )?;
    Ok(())
}

/// Führt `remove` in `keep` zusammen und übernimmt dabei `input` als Daten von `keep`.
/// Der Aufrufer sorgt für die Transaktion.
pub fn merge(
    conn: &Connection,
    keep: i64,
    remove: i64,
    input: &persons::PersonInput,
) -> Result<persons::Person> {
    if keep == remove {
        return Err(CoreError::Validation(
            "Eine Person kann nicht mit sich selbst zusammengeführt werden.".into(),
        ));
    }
    persons::get(conn, remove)?;
    let kept = persons::update(conn, keep, input)?;
    let moves = [
        // Verknüpfungen: identische nicht doppelt.
        "DELETE FROM affiliations WHERE person_id = ?2 AND EXISTS (SELECT 1 FROM affiliations k \
         WHERE k.person_id = ?1 AND k.organisation_id = affiliations.organisation_id \
         AND k.function_id = affiliations.function_id \
         AND k.valid_from IS affiliations.valid_from AND k.valid_to IS affiliations.valid_to)",
        "DELETE FROM affiliations WHERE person_id = ?2 AND valid_to IS NULL AND EXISTS \
         (SELECT 1 FROM affiliations k WHERE k.person_id = ?1 \
         AND k.organisation_id = affiliations.organisation_id \
         AND k.function_id = affiliations.function_id AND k.valid_to IS NULL)",
        "UPDATE affiliations SET person_id = ?1 WHERE person_id = ?2",
        "UPDATE memberships SET person_id = ?1 WHERE person_id = ?2",
        "DELETE FROM label_assignments WHERE person_id = ?2 AND label_id IN \
         (SELECT label_id FROM label_assignments WHERE person_id = ?1)",
        "UPDATE label_assignments SET person_id = ?1 WHERE person_id = ?2",
        // Teams: ohne eigene Rolle gilt die Rolle der anderen Person.
        "UPDATE team_members SET role = (SELECT r.role FROM team_members r \
         WHERE r.person_id = ?2 AND r.team_id = team_members.team_id) \
         WHERE person_id = ?1 AND role IS NULL",
        "DELETE FROM team_members WHERE person_id = ?2 AND team_id IN \
         (SELECT team_id FROM team_members WHERE person_id = ?1)",
        "UPDATE team_members SET person_id = ?1 WHERE person_id = ?2",
        "UPDATE group_recipients SET person_id = ?1 WHERE person_id = ?2",
    ];
    for sql in moves {
        conn.execute(sql, params![keep, remove])?;
    }
    move_participations(conn, keep, remove, &kept.display_name())?;
    persons::delete(conn, remove)?;
    persons::get(conn, keep)
}

/// Termin-Teilnahmen: im selben Termin gelten die Häkchen beider, der Rest wird umgehängt.
fn move_participations(conn: &Connection, keep: i64, remove: i64, name: &str) -> Result<()> {
    conn.execute(
        "UPDATE appointment_participants SET \
         invited = MAX(appointment_participants.invited, r.invited), attended = MAX(appointment_participants.attended, r.attended), \
         fee_paid = MAX(appointment_participants.fee_paid, r.fee_paid), minutes_sent = MAX(appointment_participants.minutes_sent, r.minutes_sent) \
         FROM appointment_participants r \
         WHERE appointment_participants.person_id = ?1 AND r.person_id = ?2 \
         AND r.appointment_id = appointment_participants.appointment_id",
        params![keep, remove],
    )?;
    conn.execute(
        "DELETE FROM appointment_participants WHERE person_id = ?2 AND appointment_id IN \
         (SELECT appointment_id FROM appointment_participants WHERE person_id = ?1)",
        params![keep, remove],
    )?;
    conn.execute(
        "UPDATE appointment_participants SET person_id = ?1 WHERE person_id = ?2",
        params![keep, remove],
    )?;
    conn.execute(
        "UPDATE appointment_participants SET person_name = ?2 WHERE person_id = ?1",
        params![keep, name],
    )?;
    Ok(())
}

fn same_name_groups(conn: &Connection) -> Result<BTreeMap<String, Vec<i64>>> {
    let mut stmt = conn.prepare("SELECT id, first_name, last_name FROM persons ORDER BY id")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, Option<String>>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut groups: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for row in rows {
        let (id, first, last) = row?;
        groups
            .entry(name_key(first.as_deref(), &last))
            .or_default()
            .push(id);
    }
    groups.retain(|_, ids| ids.len() > 1);
    Ok(groups)
}

fn dismissed(conn: &Connection) -> Result<HashSet<(i64, i64)>> {
    let mut stmt = conn.prepare("SELECT person_a, person_b FROM not_duplicates")?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<HashSet<_>>>()?)
}

fn pair(a: i64, b: i64) -> (i64, i64) {
    (a.min(b), a.max(b))
}

fn entry(conn: &Connection, id: i64, today: NaiveDate) -> Result<DuplicateEntry> {
    let p = persons::get(conn, id)?;
    let organisations = affiliations::for_person(conn, id, false, today)?
        .iter()
        .map(|a| organisations::get(conn, a.organisation_id).map(|o| o.name))
        .collect::<Result<Vec<_>>>()?;
    Ok(DuplicateEntry {
        id,
        display_name: p.display_name(),
        organisations,
        city: p.city,
    })
}
