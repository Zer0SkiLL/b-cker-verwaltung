//! „Personen hinzufügen“ (Excel oder CSV): Vorschau, Übernehmen in eine bestehende Datei.
//! Rückgängig läuft über [`super::import::import_undo`] (dieselbe Sicherung vor dem Import).

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{DateTime, Local, NaiveDate};
use rusqlite::Connection;
use serde::Serialize;
use verwaltung_core::import::mapping::{persons_mode_fields, Field, Mapping, ReportEntry};
use verwaltung_core::import::matching::{match_rows, Decision, RowMatch};
use verwaltung_core::import::persons_apply::apply_persons;
use verwaltung_core::import::persons_plan::{
    plan_persons, LabelMap, PersonsPlan, ValueCount, COMPANY_IGNORED,
};
use verwaltung_core::import::sheet::{read_first_sheet, Sheet};
use verwaltung_core::import::values::as_text;
use verwaltung_core::model::AppliesTo;
use verwaltung_core::repo::labels;
use verwaltung_core::storage::backup::{backup_to_dir, db_stem, local_backup_dir};

use super::import::{build_mapping, field_key, MAPPING_MISMATCH};
use super::import_preview::{person_name, report_dtos, ReportEntryDto, SkippedDto};
use crate::error::{AppError, AppResult};
use crate::session::Session;

pub const NO_PERSONS: &str = "Die Liste enthält keine Personen zum Hinzufügen.";

/// Ein Label zur Auswahl; `display` ist „Gruppe: Label“.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelOption {
    pub id: i64,
    pub group: String,
    pub name: String,
    pub display: String,
}

/// Eine Person der Liste in der Vorschau. Bewusst ohne AHV-Nummer und Geburtsdatum.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewPersonRow {
    pub line: usize,
    pub name: String,
    pub city: Option<String>,
    /// „Gruppe: Label“ der Labels, die die Zeile bekommt.
    pub labels: Vec<String>,
    pub has_extra_notes: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonsPreviewDto {
    pub headers: Vec<String>,
    pub mapping: Vec<String>,
    pub fields: Vec<String>,
    /// Nicht leere Datenzeilen der Datei.
    pub rows: usize,
    pub persons: Vec<PreviewPersonRow>,
    pub values: Vec<ValueCount>,
    pub matches: Vec<RowMatch>,
    pub skipped: Vec<SkippedDto>,
    /// Zeilen mit `line == 0` sind Hinweise zur ganzen Liste.
    pub report: Vec<ReportEntryDto>,
    pub label_options: Vec<LabelOption>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonsSummaryDto {
    pub created: usize,
    pub merged: usize,
    pub label_name: String,
    pub group_id: i64,
    pub group_created: bool,
    /// Eine gespeicherte Gruppe gleichen Namens gab es schon und blieb unverändert.
    pub group_foreign: bool,
    pub report: Vec<ReportEntryDto>,
    /// Sicherung von unmittelbar vor dem Import (für „Import rückgängig machen“).
    pub undo_backup: String,
}

/// Standard-Zuordnung, wo nur Felder des Personen-Modus vorkommen (Betriebsfelder werden ignoriert).
fn default_mapping(sheet: &Sheet) -> Mapping {
    let columns = Mapping::default_for(&sheet.headers)
        .columns
        .into_iter()
        .map(|(header, field)| {
            let field = if persons_mode_fields().contains(&field) {
                field
            } else {
                Field::Ignore
            };
            (header, field)
        })
        .collect();
    Mapping { columns }
}

fn persons_mapping(sheet: &Sheet, keys: Option<Vec<String>>) -> AppResult<Mapping> {
    let Some(keys) = keys else {
        return Ok(default_mapping(sheet));
    };
    let mapping = build_mapping(sheet, &keys)?;
    if mapping
        .columns
        .iter()
        .any(|(_, field)| !persons_mode_fields().contains(field))
    {
        return Err(AppError::new(MAPPING_MISMATCH));
    }
    Ok(mapping)
}

/// Hinweis (Zeile 0) für eine Firma-Spalte mit Inhalt, die nicht übernommen wird.
/// Der Kern meldet das nur bei einer Firma-Zuordnung, die der Personen-Modus nie zulässt.
fn company_notice(sheet: &Sheet, mapping: &Mapping, report: &[ReportEntry]) -> Option<ReportEntry> {
    if report.iter().any(|r| r.message == COMPANY_IGNORED) {
        return None;
    }
    let defaults = Mapping::default_for(&sheet.headers);
    let header = defaults
        .columns
        .iter()
        .enumerate()
        .find_map(|(i, (header, field))| {
            let dropped = *field == Field::Company
                && mapping.columns.get(i).map(|c| c.1) == Some(Field::Ignore);
            let filled = sheet
                .rows
                .iter()
                .any(|row| row.cells.get(i).and_then(as_text).is_some());
            (dropped && filled).then_some(header)
        })?;
    Some(ReportEntry {
        line: 0,
        column: Some(header.clone()),
        message: COMPANY_IGNORED.into(),
    })
}

fn planned(
    path: &Path,
    mapping: Option<Vec<String>>,
    label_map: &LabelMap,
) -> AppResult<(Sheet, Mapping, PersonsPlan)> {
    let sheet = read_first_sheet(path)?;
    let mapping = persons_mapping(&sheet, mapping)?;
    let mut plan = plan_persons(&sheet, &mapping, label_map);
    if let Some(notice) = company_notice(&sheet, &mapping, &plan.report) {
        plan.report.insert(0, notice);
    }
    Ok((sheet, mapping, plan))
}

/// Alle Labels mit ihrer Gruppe und der Eintragsart der Gruppe.
fn all_labels(conn: &Connection) -> verwaltung_core::Result<Vec<(LabelOption, AppliesTo)>> {
    let mut out = Vec::new();
    for group in labels::list_groups(conn)? {
        for label in labels::list_labels(conn, group.id)? {
            let display = format!("{}: {}", group.name, label.name);
            let option = LabelOption {
                id: label.id,
                group: group.name.clone(),
                name: label.name,
                display,
            };
            out.push((option, group.applies_to));
        }
    }
    Ok(out)
}

fn label_options(all: &[(LabelOption, AppliesTo)]) -> Vec<LabelOption> {
    all.iter()
        .filter(|(_, applies)| *applies != AppliesTo::Organisation)
        .map(|(option, _)| option.clone())
        .collect()
}

fn preview_rows(plan: &PersonsPlan, all: &[(LabelOption, AppliesTo)]) -> Vec<PreviewPersonRow> {
    plan.rows
        .iter()
        .map(|row| PreviewPersonRow {
            line: row.line,
            name: person_name(&row.input),
            city: row.input.city.clone(),
            labels: row
                .label_ids
                .iter()
                .filter_map(|id| all.iter().find(|(o, _)| o.id == *id))
                .map(|(o, _)| o.display.clone())
                .collect(),
            has_extra_notes: !row.extra_notes.is_empty(),
        })
        .collect()
}

/// Probelauf: liest die Datei, ordnet zu, gleicht mit der Adresskartei ab, ändert nichts.
pub fn persons_import_preview(
    s: &Session,
    path: &Path,
    mapping: Option<Vec<String>>,
    label_map: LabelMap,
    today: NaiveDate,
) -> AppResult<PersonsPreviewDto> {
    let (sheet, mapping, plan) = planned(path, mapping, &label_map)?;
    let (matches, all) = s.read(|c| Ok((match_rows(c, &plan, today)?, all_labels(c)?)))?;
    Ok(PersonsPreviewDto {
        headers: sheet.headers.clone(),
        mapping: mapping
            .columns
            .iter()
            .map(|(_, f)| field_key(*f).to_string())
            .collect(),
        fields: persons_mode_fields()
            .iter()
            .map(|f| field_key(*f).to_string())
            .collect(),
        rows: plan.data_rows,
        persons: preview_rows(&plan, &all),
        values: plan.values.clone(),
        matches,
        skipped: plan
            .skipped
            .iter()
            .map(|s| SkippedDto {
                line: s.line,
                reason: s.reason.clone(),
            })
            .collect(),
        report: report_dtos(&plan.report),
        label_options: label_options(&all),
    })
}

/// Plant erneut, sichert die Datei und übernimmt alles oder nichts, auch in eine Datei mit Daten.
pub fn persons_import_apply(
    s: &mut Session,
    path: &Path,
    mapping: Vec<String>,
    label_map: LabelMap,
    decisions: BTreeMap<usize, Decision>,
    now: DateTime<Local>,
) -> AppResult<PersonsSummaryDto> {
    let (_, _, plan) = planned(path, Some(mapping), &label_map)?;
    if plan.rows.is_empty() {
        return Err(AppError::new(NO_PERSONS));
    }
    let ws = s.writable()?;
    let backup = backup_to_dir(
        &ws.conn,
        &local_backup_dir(ws.path()),
        &db_stem(ws.path()),
        now,
    )?;
    let summary = s.write_mut(|c| apply_persons(c, &plan, &decisions, now.date_naive()))?;
    // Erst nach dem Schreiben merken: jede schreibende Aktion vergisst die Import-Sicherung.
    s.remember_import_backup(backup.clone());
    Ok(PersonsSummaryDto {
        created: summary.created,
        merged: summary.merged,
        label_name: summary.label_name,
        group_id: summary.group_id,
        group_created: summary.group_created,
        group_foreign: summary.group_foreign,
        report: report_dtos(&summary.report),
        undo_backup: backup.display().to_string(),
    })
}
