use std::collections::BTreeMap;
use std::path::PathBuf;
use verwaltung_core::import::matching::Decision;
use verwaltung_core::import::persons_plan::LabelMap;
use verwaltung_core::storage::retention::RetentionPolicy;

use chrono::{Local, Utc};
use tauri::State;
use verwaltung_core::query::filter::Filter;

use super::{today, AppState};
use crate::commands::addresses::{self as adr, ExportFormat};
use crate::commands::{backup as bk, import as imp, import_persons as imp_persons};
use crate::error::AppResult;

#[tauri::command(async)]
pub fn search_addresses(state: State<AppState>, filter: Filter) -> AppResult<adr::SearchResult> {
    state.with(|s| adr::search_addresses(s, &filter, today()))
}

#[tauri::command(async)]
pub fn count_active_members(state: State<AppState>) -> AppResult<i64> {
    state.with(|s| adr::count_active_members(s, today()))
}

#[tauri::command(async)]
pub fn export_addresses(
    state: State<AppState>,
    filter: Filter,
    path: String,
    format: ExportFormat,
) -> AppResult<()> {
    state.with(|s| adr::export_addresses(s, &filter, today(), &PathBuf::from(path), format))
}

#[tauri::command(async)]
pub fn change_category(
    state: State<AppState>,
    filter: Filter,
    category_id: Option<i64>,
) -> AppResult<adr::CategorySummary> {
    state.with(|s| adr::change_category(s, &filter, category_id, today()))
}

#[tauri::command(async)]
pub fn list_groups(state: State<AppState>) -> AppResult<Vec<adr::GroupDto>> {
    state.with(|s| adr::list_groups(s))
}

#[tauri::command(async)]
pub fn save_group(state: State<AppState>, name: String, filter: Filter) -> AppResult<i64> {
    state.with(|s| adr::save_group(s, &name, &filter))
}

#[tauri::command(async)]
pub fn load_group(state: State<AppState>, id: i64) -> AppResult<Filter> {
    state.with(|s| adr::load_group(s, id))
}

#[tauri::command(async)]
pub fn delete_group(state: State<AppState>, id: i64) -> AppResult<()> {
    state.with(|s| adr::delete_group(s, id))
}

#[tauri::command(async)]
pub fn filter_options(state: State<AppState>) -> AppResult<adr::FilterOptions> {
    state.with(|s| adr::filter_options(s))
}

#[tauri::command(async)]
pub fn backup_overview(state: State<AppState>) -> AppResult<bk::BackupOverview> {
    state.with(|s| bk::backup_overview(s, Utc::now()))
}

#[tauri::command(async)]
pub fn set_secondary_dir(state: State<AppState>, dir: Option<String>) -> AppResult<()> {
    let dir = dir.map(PathBuf::from);
    state.with(|s| bk::set_secondary_dir(s, dir.as_deref()))
}

#[tauri::command(async)]
pub fn backup_now(state: State<AppState>) -> AppResult<bk::BackupNowDto> {
    state.with(|s| bk::backup_now(s, Local::now()))
}

#[tauri::command(async)]
pub fn backup_if_changed(state: State<AppState>) -> AppResult<Option<bk::BackupNowDto>> {
    state.with(|s| bk::backup_if_changed(s, Local::now()))
}

#[tauri::command(async)]
pub fn get_retention(state: State<AppState>) -> AppResult<RetentionPolicy> {
    state.with(|s| bk::get_retention(s))
}

#[tauri::command(async)]
pub fn set_retention(state: State<AppState>, policy: RetentionPolicy) -> AppResult<()> {
    state.with(|s| bk::set_retention(s, &policy))
}

#[tauri::command(async)]
pub fn restore_backup(state: State<AppState>, path: String) -> AppResult<()> {
    state.with(|s| bk::restore_backup(s, &PathBuf::from(path), Local::now()))
}

#[tauri::command(async)]
pub fn export_all(state: State<AppState>, path: String) -> AppResult<()> {
    state.with(|s| bk::export_all(s, &PathBuf::from(path)))
}

#[tauri::command(async)]
pub fn import_database_empty(state: State<AppState>) -> AppResult<bool> {
    state.with(imp::database_empty)
}

#[tauri::command(async)]
pub fn import_preview(
    state: State<AppState>,
    path: String,
    mapping: Option<Vec<String>>,
) -> AppResult<imp::ImportPreview> {
    state.with(|s| imp::import_preview(s, &PathBuf::from(path), mapping))
}

#[tauri::command(async)]
pub fn import_apply(
    state: State<AppState>,
    path: String,
    mapping: Vec<String>,
) -> AppResult<imp::ImportSummaryDto> {
    state.with(|s| imp::import_apply(s, &PathBuf::from(path), mapping, Local::now()))
}

#[tauri::command(async)]
pub fn persons_import_preview(
    state: State<AppState>,
    path: String,
    mapping: Option<Vec<String>>,
    labels: LabelMap,
) -> AppResult<imp_persons::PersonsPreviewDto> {
    state.with(|s| {
        imp_persons::persons_import_preview(s, &PathBuf::from(path), mapping, labels, today())
    })
}

#[tauri::command(async)]
pub fn persons_import_apply(
    state: State<AppState>,
    path: String,
    mapping: Vec<String>,
    labels: LabelMap,
    decisions: BTreeMap<usize, Decision>,
) -> AppResult<imp_persons::PersonsSummaryDto> {
    state.with(|s| {
        imp_persons::persons_import_apply(
            s,
            &PathBuf::from(path),
            mapping,
            labels,
            decisions,
            Local::now(),
        )
    })
}

#[tauri::command(async)]
pub fn import_undo(state: State<AppState>, backup: String) -> AppResult<()> {
    state.with(|s| imp::import_undo(s, &PathBuf::from(backup), Local::now()))
}

#[tauri::command(async)]
pub fn export_import_preview(
    state: State<AppState>,
    path: String,
    mapping: Option<Vec<String>>,
    out: String,
) -> AppResult<()> {
    state.with(|s| imp::export_preview(s, &PathBuf::from(path), mapping, &PathBuf::from(out)))
}

#[tauri::command(async)]
pub fn export_report(report: Vec<imp::ReportEntryDto>, path: String) -> AppResult<()> {
    imp::export_report(&report, &PathBuf::from(path))
}

#[tauri::command(async)]
pub fn rename_group(state: State<AppState>, id: i64, name: String) -> AppResult<()> {
    state.with(|s| adr::rename_group(s, id, &name))
}

#[tauri::command(async)]
pub fn group_recipients(
    state: State<AppState>,
    group_id: i64,
) -> AppResult<Vec<verwaltung_core::query::recipients::OrgRecipients>> {
    state.with(|s| adr::group_recipients(s, group_id, today()))
}

#[tauri::command(async)]
pub fn set_group_recipients(
    state: State<AppState>,
    group_id: i64,
    choices: Vec<adr::ChoiceEntry>,
) -> AppResult<()> {
    state.with(|s| adr::set_group_recipients(s, group_id, choices))
}

#[tauri::command(async)]
pub fn list_duplicates(
    state: State<AppState>,
) -> AppResult<Vec<Vec<verwaltung_core::repo::duplicates::DuplicateEntry>>> {
    state.with(|s| crate::commands::duplicates::list_duplicates(s, today()))
}

#[tauri::command(async)]
pub fn person_duplicates(
    state: State<AppState>,
    id: i64,
) -> AppResult<Vec<verwaltung_core::repo::duplicates::DuplicateEntry>> {
    state.with(|s| crate::commands::duplicates::person_duplicates(s, id, today()))
}

#[tauri::command(async)]
pub fn dismiss_duplicate(state: State<AppState>, a: i64, b: i64) -> AppResult<()> {
    state.with(|s| crate::commands::duplicates::dismiss_duplicate(s, a, b))
}

#[tauri::command(async)]
pub fn merge_persons(
    state: State<AppState>,
    keep: i64,
    remove: i64,
    input: verwaltung_core::repo::persons::PersonInput,
) -> AppResult<verwaltung_core::repo::persons::Person> {
    state
        .with(|s| crate::commands::duplicates::merge_persons(s, keep, remove, &input, Local::now()))
}

#[tauri::command(async)]
pub fn group_open_count(state: State<AppState>, group_id: i64) -> AppResult<usize> {
    state.with(|s| adr::group_open_count(s, group_id, today()))
}
