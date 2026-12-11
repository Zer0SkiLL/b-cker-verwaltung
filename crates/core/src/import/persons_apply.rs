//! „Personen hinzufügen“ übernehmen: neue Personen anlegen, bestehende ergänzen (nur leere
//! Felder füllen, nichts überschreiben), Labels zuweisen, Import-Label und Import-Gruppe anlegen.
//! Alles in einer Transaktion: bei jedem Fehler bleibt die Datenbank unverändert.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rusqlite::Connection;

use super::lookup::label_or_create;
use super::mapping::ReportEntry;
use super::matching::{check_decisions, match_rows, Decision};
use super::persons_merge::merged_input;
use super::persons_plan::{PersonsPlan, PlannedRow};
use crate::error::{CoreError, Result};
use crate::model::{AppliesTo, Label, MemberRef};
use crate::query::filter::Filter;
use crate::query::saved_groups;
use crate::repo::assignments::{self, AssignmentInput};
use crate::repo::{labels, persons};

/// Label-Gruppe, in der die Import-Labels liegen.
pub const IMPORT_GROUP: &str = "Importe";

#[derive(Debug, Clone, PartialEq)]
pub struct PersonsSummary {
    pub created: usize,
    pub merged: usize,
    pub label_name: String,
    pub group_id: i64,
    pub group_created: bool,
    /// Es gab schon eine gespeicherte Gruppe gleichen Namens, die nicht unser Import-Filter ist.
    pub group_foreign: bool,
    pub report: Vec<ReportEntry>,
}

/// Übernimmt die Liste. `decisions` kommt aus der Vorschau; Zeilen ohne Eintrag werden neu angelegt.
/// Der Abgleich läuft hier noch einmal, damit eine inzwischen geänderte Adresskartei auffällt.
pub fn apply_persons(
    conn: &mut Connection,
    plan: &PersonsPlan,
    decisions: &BTreeMap<usize, Decision>,
    today: NaiveDate,
) -> Result<PersonsSummary> {
    let tx = conn.transaction()?;
    let matches = match_rows(&tx, plan, today)?;
    check_decisions(&matches, decisions).map_err(CoreError::Import)?;
    let mut report = plan.report.clone();
    let import = import_label(&tx, today, &mut report)?;
    let (mut created, mut merged) = (0, 0);
    for row in &plan.rows {
        let person_id = match decisions.get(&row.line) {
            Some(Decision::Merge { id }) => {
                merge_row(&tx, *id, row, &mut report).map_err(|e| row_error(row, e))?;
                merged += 1;
                *id
            }
            _ => {
                let id = create_row(&tx, row).map_err(|e| row_error(row, e))?;
                created += 1;
                id
            }
        };
        assign_labels(&tx, person_id, row, &import).map_err(|e| row_error(row, e))?;
    }
    let group = import_group(&tx, &import, &mut report)?;
    tx.commit()?;
    report.sort_by_key(|r| r.line);
    log::info!("Personen-Import: {created} neu angelegt, {merged} ergänzt");
    Ok(PersonsSummary {
        created,
        merged,
        label_name: import.name,
        group_id: group.id,
        group_created: group.created,
        group_foreign: group.foreign,
        report,
    })
}

fn row_error(row: &PlannedRow, err: CoreError) -> CoreError {
    CoreError::Import(format!("Zeile {}: {err}", row.line))
}

fn create_row(conn: &Connection, row: &PlannedRow) -> Result<i64> {
    let input = persons::PersonInput {
        notes: super::persons_merge::append_notes(None, row),
        ..row.input.clone()
    };
    Ok(persons::create(conn, &input)?.id)
}

fn merge_row(
    conn: &Connection,
    id: i64,
    row: &PlannedRow,
    report: &mut Vec<ReportEntry>,
) -> Result<()> {
    let existing = persons::get(conn, id)?;
    let merged = merged_input(&existing, row);
    report.extend(merged.differences.into_iter().map(|message| ReportEntry {
        line: row.line,
        column: None,
        message,
    }));
    if merged.changed {
        persons::update(conn, id, &merged.input)?;
    }
    Ok(())
}

/// Weist die Labels der Zeile und das Import-Label zu; was die Person schon hat, bleibt einfach.
fn assign_labels(
    conn: &Connection,
    person_id: i64,
    row: &PlannedRow,
    import: &Label,
) -> Result<()> {
    let target = MemberRef::Person(person_id);
    let mut have: Vec<i64> = assignments::for_target(conn, &target)?
        .iter()
        .map(|a| a.label_id)
        .collect();
    for label_id in row.label_ids.iter().copied().chain([import.id]) {
        if have.contains(&label_id) {
            continue;
        }
        assignments::assign(
            conn,
            &AssignmentInput {
                label_id,
                target,
                assigned_on: None,
                note: None,
            },
        )?;
        have.push(label_id);
    }
    Ok(())
}

/// Label „Import vom TT.MM.JJJJ“ in der Gruppe „Importe“; die Gruppe gilt danach auch für Personen.
fn import_label(
    conn: &Connection,
    today: NaiveDate,
    report: &mut Vec<ReportEntry>,
) -> Result<Label> {
    let name = format!("Import vom {}", today.format("%d.%m.%Y"));
    let existing = labels::list_groups(conn)?
        .into_iter()
        .find(|g| g.name.trim().to_lowercase() == IMPORT_GROUP.to_lowercase());
    if let Some(group) = existing.filter(|g| g.applies_to == AppliesTo::Organisation) {
        conn.execute(
            "UPDATE label_groups SET applies_to = ?1 WHERE id = ?2",
            rusqlite::params![AppliesTo::Both.as_str(), group.id],
        )?;
        report.push(group_note(format!(
            "Label-Gruppe „{}“ galt nur für Betriebe und gilt jetzt auch für Personen.",
            group.name
        )));
    }
    label_or_create(conn, IMPORT_GROUP, AppliesTo::Person, &name)
}

/// Die gespeicherte Gruppe zum Import: neu angelegt, schon vorhanden oder eine fremde gleichen Namens.
struct ImportGroup {
    id: i64,
    created: bool,
    foreign: bool,
}

/// Gespeicherte Gruppe mit dem Namen des Import-Labels; eine gleichnamige bleibt unverändert.
fn import_group(
    conn: &Connection,
    import: &Label,
    report: &mut Vec<ReportEntry>,
) -> Result<ImportGroup> {
    let filter = Filter {
        label_ids: vec![import.id],
        ..Default::default()
    };
    let same_name = saved_groups::list(conn)?
        .into_iter()
        .find(|(_, name)| name.trim().to_lowercase() == import.name.to_lowercase());
    match same_name {
        Some((id, _)) => {
            let foreign = saved_groups::load(conn, id)? != filter;
            if foreign {
                report.push(group_note(format!(
                    "Gespeicherte Gruppe „{}“ gab es schon und bleibt unverändert.",
                    import.name
                )));
            }
            Ok(ImportGroup {
                id,
                created: false,
                foreign,
            })
        }
        None => Ok(ImportGroup {
            id: saved_groups::save(conn, &import.name, &filter)?,
            created: true,
            foreign: false,
        }),
    }
}

/// Hinweis, der zur ganzen Liste gehört, nicht zu einer Zeile (Zeile 0).
fn group_note(message: String) -> ReportEntry {
    ReportEntry {
        line: 0,
        column: None,
        message,
    }
}
