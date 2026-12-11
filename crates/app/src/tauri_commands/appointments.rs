use std::path::PathBuf;

use tauri::State;
use verwaltung_core::repo::appointments::checks::Check;
use verwaltung_core::repo::appointments::participants::{Flag, Participant, PersonAppointment};
use verwaltung_core::repo::appointments::transfer::TransferPreview;
use verwaltung_core::repo::appointments::{Appointment, AppointmentInput};

use super::{today, AppState};
use crate::commands::appointments as ap;
use crate::error::AppResult;

#[tauri::command(async)]
pub fn appointment_years(state: State<AppState>) -> AppResult<Vec<i32>> {
    state.with(|s| ap::appointment_years(s, today()))
}

#[tauri::command(async)]
pub fn list_appointments(
    state: State<AppState>,
    year: i32,
) -> AppResult<Vec<ap::AppointmentListItem>> {
    state.with(|s| ap::list_appointments(s, year))
}

#[tauri::command(async)]
pub fn export_attendance(state: State<AppState>, year: i32, path: String) -> AppResult<()> {
    state.with(|s| ap::export_attendance(s, year, &PathBuf::from(path)))
}

#[tauri::command(async)]
pub fn appointment_group_names(state: State<AppState>) -> AppResult<Vec<String>> {
    state.with(|s| ap::appointment_group_names(s))
}

#[tauri::command(async)]
pub fn appointment_detail(state: State<AppState>, id: i64) -> AppResult<ap::AppointmentDetail> {
    state.with(|s| ap::appointment_detail(s, id))
}

#[tauri::command(async)]
pub fn create_appointment(
    state: State<AppState>,
    year: i32,
    input: AppointmentInput,
) -> AppResult<Appointment> {
    state.with(|s| ap::create_appointment(s, year, &input))
}

#[tauri::command(async)]
pub fn update_appointment(
    state: State<AppState>,
    id: i64,
    input: AppointmentInput,
) -> AppResult<Appointment> {
    state.with(|s| ap::update_appointment(s, id, &input))
}

#[tauri::command(async)]
pub fn delete_appointment(state: State<AppState>, id: i64) -> AppResult<()> {
    state.with(|s| ap::delete_appointment(s, id))
}

#[tauri::command(async)]
pub fn add_participants(
    state: State<AppState>,
    appointment_id: i64,
    source: ap::ParticipantSource,
) -> AppResult<ap::AddReport> {
    state.with(|s| ap::add_participants(s, appointment_id, &source, today()))
}

#[tauri::command(async)]
pub fn remove_participant(state: State<AppState>, participant_id: i64) -> AppResult<()> {
    state.with(|s| ap::remove_participant(s, participant_id))
}

#[tauri::command(async)]
pub fn set_participant_flag(
    state: State<AppState>,
    participant_id: i64,
    flag: Flag,
    value: bool,
) -> AppResult<Participant> {
    state.with(|s| ap::set_participant_flag(s, participant_id, flag, value))
}

#[tauri::command(async)]
pub fn set_participant_flag_all(
    state: State<AppState>,
    appointment_id: i64,
    flag: Flag,
    value: bool,
) -> AppResult<usize> {
    state.with(|s| ap::set_participant_flag_all(s, appointment_id, flag, value))
}

#[tauri::command(async)]
pub fn add_check(state: State<AppState>, appointment_id: i64, name: String) -> AppResult<Check> {
    state.with(|s| ap::add_check(s, appointment_id, &name))
}

#[tauri::command(async)]
pub fn rename_check(state: State<AppState>, id: i64, name: String) -> AppResult<Check> {
    state.with(|s| ap::rename_check(s, id, &name))
}

#[tauri::command(async)]
pub fn set_check_done(state: State<AppState>, id: i64, done: bool) -> AppResult<Check> {
    state.with(|s| ap::set_check_done(s, id, done))
}

#[tauri::command(async)]
pub fn remove_check(state: State<AppState>, id: i64) -> AppResult<()> {
    state.with(|s| ap::remove_check(s, id))
}

#[tauri::command(async)]
pub fn preview_transfer(state: State<AppState>, from_year: i32) -> AppResult<TransferPreview> {
    state.with(|s| ap::preview_transfer(s, from_year))
}

#[tauri::command(async)]
pub fn transfer_year(state: State<AppState>, from_year: i32) -> AppResult<TransferPreview> {
    state.with(|s| ap::transfer_year(s, from_year))
}

#[tauri::command(async)]
pub fn appointment_mail(
    state: State<AppState>,
    id: i64,
    audience: ap::MailAudience,
) -> AppResult<ap::AppointmentMail> {
    state.with(|s| ap::appointment_mail(s, id, audience))
}

#[tauri::command(async)]
pub fn person_appointment_count(state: State<AppState>, person_id: i64) -> AppResult<i64> {
    state.with(|s| ap::person_appointment_count(s, person_id))
}

#[tauri::command(async)]
pub fn person_appointments(
    state: State<AppState>,
    person_id: i64,
) -> AppResult<Vec<PersonAppointment>> {
    state.with(|s| ap::person_appointments(s, person_id))
}
