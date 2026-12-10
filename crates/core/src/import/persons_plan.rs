//! Probelauf für „Personen hinzufügen“: eine Zeile ergibt eine Person ohne Mitgliedschaft,
//! Labels entstehen aus den Werten einer Spalte. Speichert nichts.

use std::collections::BTreeMap;

use serde::Serialize;

use super::mapping::{column_index, columns_of, Field, Index, Mapping, ReportEntry, RowCtx};
use super::plan::SkippedRow;
use super::sheet::{Sheet, SheetRow};
use super::values::as_text;
use crate::ahv;
use crate::repo::duplicates::name_key;
use crate::repo::persons::PersonInput;

/// Schlüssel = `value_key(Wert)`, Inhalt = die Labels (IDs), die dieser Wert bekommt.
pub type LabelMap = BTreeMap<String, Vec<i64>>;

pub const SKIP_NO_LAST_NAME: &str = "Kein Nachname, Zeile übersprungen";
pub const AHV_INVALID: &str = "AHV-Nummer scheint nicht gültig zu sein.";
pub const COMPANY_IGNORED: &str =
    "Spalte „Firma“ wird beim Hinzufügen von Personen nicht übernommen.";

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedRow {
    pub line: usize,
    pub input: PersonInput,
    pub label_ids: Vec<i64>,
    /// Zeilen „{Kopfzeile}: {Wert}“ aus den Spalten „In Bemerkungen“.
    pub extra_notes: Vec<String>,
}

/// Ein Wert der Label-Spalte (erste Schreibweise) und die Zahl der Zeilen mit diesem Wert.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValueCount {
    pub value: String,
    pub key: String,
    pub rows: usize,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PersonsPlan {
    /// Anzahl nicht leerer Datenzeilen der Datei.
    pub data_rows: usize,
    pub rows: Vec<PlannedRow>,
    pub skipped: Vec<SkippedRow>,
    /// Werte der Label-Spalte, häufigste zuerst.
    pub values: Vec<ValueCount>,
    pub report: Vec<ReportEntry>,
}

/// Vergleichsschlüssel eines Werts: klein, ohne jedes Leerzeichen („b + c“ = „B+C“).
pub fn value_key(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Wert der Label-Spalte, wie er beim Zählen und im Bericht gebraucht wird.
struct Tally {
    value: String,
    key: String,
    rows: usize,
    first_line: usize,
}

pub fn plan_persons(sheet: &Sheet, mapping: &Mapping, labels: &LabelMap) -> PersonsPlan {
    let index = column_index(sheet, mapping);
    let extra_columns = columns_of(sheet, mapping, Field::NotesExtra);
    let mut plan = PersonsPlan {
        data_rows: sheet.rows.len(),
        ..Default::default()
    };
    let mut tallies: Vec<Tally> = Vec::new();
    let mut company_noted = false;
    let mut first_lines: BTreeMap<String, usize> = BTreeMap::new();
    for row in &sheet.rows {
        let mut ctx = RowCtx {
            row,
            index: &index,
            report: &mut plan.report,
        };
        if !company_noted && ctx.text(Field::Company).is_some() {
            company_noted = true;
            ctx.note(Some(Field::Company), COMPANY_IGNORED.into());
        }
        let Some(input) = read_person(&mut ctx) else {
            ctx.note(Some(Field::LastName), SKIP_NO_LAST_NAME.into());
            plan.skipped.push(SkippedRow {
                line: row.line,
                reason: SKIP_NO_LAST_NAME.into(),
            });
            continue;
        };
        note_same_name(&mut first_lines, &input, row.line, ctx.report);
        let value = ctx.text(Field::LabelValues);
        let label_ids = value
            .as_deref()
            .map(|v| count_value(&mut tallies, v, row.line))
            .and_then(|key| labels.get(&key).cloned())
            .unwrap_or_default();
        plan.rows.push(PlannedRow {
            line: row.line,
            input,
            label_ids,
            extra_notes: extra_notes(row, &extra_columns),
        });
    }
    note_ignored_label_columns(sheet, mapping, &mut plan);
    note_values_without_labels(&tallies, labels, &index, &mut plan.report);
    plan.values = value_counts(tallies);
    plan.report.sort_by_key(|r| r.line);
    plan
}

/// Gleichnamige Zeilen der Liste werden beide angelegt; die spätere nennt die erste im Bericht.
fn note_same_name(
    first_lines: &mut BTreeMap<String, usize>,
    input: &PersonInput,
    line: usize,
    report: &mut Vec<ReportEntry>,
) {
    let key = name_key(input.first_name.as_deref(), &input.last_name);
    match first_lines.get(&key) {
        Some(first) => report.push(ReportEntry {
            line,
            column: None,
            message: format!("Gleicher Name wie Zeile {first}."),
        }),
        None => {
            first_lines.insert(key, line);
        }
    }
}

/// Person der Zeile; `None` ohne Nachname.
fn read_person(ctx: &mut RowCtx) -> Option<PersonInput> {
    let last_name = ctx.text(Field::LastName)?;
    let ahv_number = read_ahv(ctx);
    Some(PersonInput {
        salutation: ctx.text(Field::Salutation),
        first_name: ctx.text(Field::FirstName),
        last_name,
        street: ctx.text(Field::Street),
        zip: ctx.text(Field::Zip),
        city: ctx.text(Field::City),
        phone: ctx.text(Field::Phone),
        mobile: ctx.text(Field::Mobile),
        email: ctx.text(Field::Email),
        notes: ctx.text(Field::Notes),
        birth_date: ctx.date(Field::BirthDate),
        ahv_number,
        ..Default::default()
    })
}

/// AHV-Nummer normalisiert übernommen; bei ungültiger Prüfziffer ein Hinweis ohne die Nummer.
fn read_ahv(ctx: &mut RowCtx) -> Option<String> {
    let raw = ctx.text(Field::AhvNumber)?;
    if !ahv::is_valid(&raw) {
        ctx.note(Some(Field::AhvNumber), AHV_INVALID.into());
    }
    Some(ahv::normalize(&raw))
}

fn extra_notes(row: &SheetRow, columns: &[(usize, String)]) -> Vec<String> {
    columns
        .iter()
        .filter_map(|(i, header)| {
            let value = as_text(row.cells.get(*i)?)?;
            Some(format!("{header}: {value}"))
        })
        .collect()
}

/// Zählt den Wert und gibt seinen Schlüssel zurück.
fn count_value(tallies: &mut Vec<Tally>, value: &str, line: usize) -> String {
    let key = value_key(value);
    match tallies.iter_mut().find(|t| t.key == key) {
        Some(tally) => tally.rows += 1,
        None => tallies.push(Tally {
            value: value.to_string(),
            key: key.clone(),
            rows: 1,
            first_line: line,
        }),
    }
    key
}

/// Nur die erste Spalte „Labels aus Werten“ gilt; weitere werden gemeldet.
fn note_ignored_label_columns(sheet: &Sheet, mapping: &Mapping, plan: &mut PersonsPlan) {
    let line = sheet.rows.first().map_or(1, |r| r.line);
    for (_, header) in columns_of(sheet, mapping, Field::LabelValues)
        .into_iter()
        .skip(1)
    {
        plan.report.push(ReportEntry {
            line,
            column: Some(header.clone()),
            message: format!("Weitere Spalte „{header}“ mit Labels aus Werten wird ignoriert."),
        });
    }
}

fn note_values_without_labels(
    tallies: &[Tally],
    labels: &LabelMap,
    index: &Index,
    report: &mut Vec<ReportEntry>,
) {
    let column = index.get(&Field::LabelValues).map(|(_, h)| h.clone());
    for tally in tallies
        .iter()
        .filter(|t| labels.get(&t.key).is_none_or(Vec::is_empty))
    {
        report.push(ReportEntry {
            line: tally.first_line,
            column: column.clone(),
            message: format!(
                "Wert ‚{}‘ in {} ohne Label",
                tally.value,
                rows_text(tally.rows)
            ),
        });
    }
}

/// „1 Zeile“, „2 Zeilen“.
fn rows_text(rows: usize) -> String {
    match rows {
        1 => "1 Zeile".into(),
        n => format!("{n} Zeilen"),
    }
}

/// Häufigste zuerst; bei gleicher Zahl bleibt die Reihenfolge der Datei.
fn value_counts(tallies: Vec<Tally>) -> Vec<ValueCount> {
    let mut counts: Vec<ValueCount> = tallies
        .into_iter()
        .map(|t| ValueCount {
            value: t.value,
            key: t.key,
            rows: t.rows,
        })
        .collect();
    counts.sort_by_key(|c| std::cmp::Reverse(c.rows));
    counts
}
