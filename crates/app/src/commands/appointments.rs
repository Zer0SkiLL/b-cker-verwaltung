//! Termine: Liste, Teilnehmer, Kontrollkästchen, Jahreswechsel und Mails.

use std::collections::HashSet;
use std::path::Path;

use chrono::{Datelike, NaiveDate};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use verwaltung_core::contact::mailto_bcc;
use verwaltung_core::error::Result as CoreResult;
use verwaltung_core::export::write_xlsx_with;
use verwaltung_core::repo::appointments::attendance;
use verwaltung_core::repo::appointments::checks::{self, Check};
use verwaltung_core::repo::appointments::fill;
use verwaltung_core::repo::appointments::open::{open_counts, OpenCounts};
use verwaltung_core::repo::appointments::participants::{
    self, Flag, Participant, PersonAppointment,
};
use verwaltung_core::repo::appointments::transfer::{self, TransferPreview};
use verwaltung_core::repo::appointments::{self as appts, Appointment, AppointmentInput};
use verwaltung_core::repo::{lookups, persons};

use crate::error::AppResult;
use crate::session::Session;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppointmentListItem {
    pub appointment: Appointment,
    pub kind_name: Option<String>,
    pub open: OpenCounts,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticipantView {
    pub participant: Participant,
    pub name: String,
    pub email: Option<String>,
    pub compensation: Option<String>,
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppointmentDetail {
    pub appointment: Appointment,
    pub kind_name: Option<String>,
    pub participants: Vec<ParticipantView>,
    pub checks: Vec<Check>,
    pub open: OpenCounts,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind")]
pub enum ParticipantSource {
    Person { id: i64 },
    Team { id: i64 },
    Group { id: i64 },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddReport {
    pub added: usize,
    pub already: usize,
    pub skipped_organisations: usize,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum MailAudience {
    All,
    Invited,
    Attended,
    MinutesOpen,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppointmentMail {
    pub joined: String,
    pub mailto: Option<String>,
    pub count: usize,
    pub missing: Vec<String>,
}

/// Jahre mit Terminen plus das aktuelle und das nächste Jahr, aufsteigend.
pub fn appointment_years(s: &Session, today: NaiveDate) -> AppResult<Vec<i32>> {
    let mut years = s.read(appts::years)?;
    for y in [today.year(), today.year() + 1] {
        if !years.contains(&y) {
            years.push(y);
        }
    }
    years.sort_unstable();
    Ok(years)
}

fn kind_name(conn: &Connection, a: &Appointment) -> CoreResult<Option<String>> {
    a.kind_id
        .map(|id| lookups::get(conn, id).map(|k| k.name))
        .transpose()
}

pub fn list_appointments(s: &Session, year: i32) -> AppResult<Vec<AppointmentListItem>> {
    s.read(|c| {
        appts::list_year(c, year)?
            .into_iter()
            .map(|appointment| {
                Ok(AppointmentListItem {
                    kind_name: kind_name(c, &appointment)?,
                    open: open_counts(c, appointment.id)?,
                    appointment,
                })
            })
            .collect()
    })
}

fn view(c: &Connection, participant: Participant) -> CoreResult<ParticipantView> {
    let person = match participant.person_id {
        Some(id) => Some(persons::get(c, id)?),
        None => None,
    };
    Ok(ParticipantView {
        name: person
            .as_ref()
            .map_or_else(|| participant.person_name.clone(), |p| p.display_name()),
        email: person.as_ref().and_then(|p| p.email.clone()),
        compensation: person.as_ref().and_then(|p| p.compensation.clone()),
        deleted: person.is_none(),
        participant,
    })
}

pub fn appointment_detail(s: &Session, id: i64) -> AppResult<AppointmentDetail> {
    s.read(|c| {
        let appointment = appts::get(c, id)?;
        Ok(AppointmentDetail {
            kind_name: kind_name(c, &appointment)?,
            participants: participants::list(c, id)?
                .into_iter()
                .map(|p| view(c, p))
                .collect::<CoreResult<_>>()?,
            checks: checks::list(c, id)?,
            open: open_counts(c, id)?,
            appointment,
        })
    })
}

pub fn create_appointment(
    s: &mut Session,
    year: i32,
    input: &AppointmentInput,
) -> AppResult<Appointment> {
    s.write(|c| appts::create(c, year, input))
}

pub fn update_appointment(
    s: &mut Session,
    id: i64,
    input: &AppointmentInput,
) -> AppResult<Appointment> {
    s.write(|c| appts::update(c, id, input))
}

pub fn delete_appointment(s: &mut Session, id: i64) -> AppResult<()> {
    s.write(|c| appts::delete(c, id))
}

pub fn add_participants(
    s: &mut Session,
    appointment_id: i64,
    source: &ParticipantSource,
    today: NaiveDate,
) -> AppResult<AddReport> {
    s.write(|c| {
        let (ids, skipped_organisations) = match source {
            ParticipantSource::Person { id } => (vec![*id], 0),
            ParticipantSource::Team { id } => (fill::team_people(c, *id)?, 0),
            ParticipantSource::Group { id } => {
                let g = fill::group_people(c, *id, today)?;
                (g.person_ids, g.skipped_organisations)
            }
        };
        let r = participants::add_people(c, appointment_id, &ids)?;
        Ok(AddReport {
            added: r.added,
            already: r.already,
            skipped_organisations,
        })
    })
}

pub fn remove_participant(s: &mut Session, participant_id: i64) -> AppResult<()> {
    s.write(|c| participants::remove(c, participant_id))
}

pub fn set_participant_flag(
    s: &mut Session,
    participant_id: i64,
    flag: Flag,
    value: bool,
) -> AppResult<Participant> {
    s.write(|c| participants::set_flag(c, participant_id, flag, value))
}

pub fn set_participant_flag_all(
    s: &mut Session,
    appointment_id: i64,
    flag: Flag,
    value: bool,
) -> AppResult<usize> {
    s.write(|c| participants::set_flag_all(c, appointment_id, flag, value))
}

pub fn add_check(s: &mut Session, appointment_id: i64, name: &str) -> AppResult<Check> {
    s.write(|c| checks::add(c, appointment_id, name))
}

pub fn rename_check(s: &mut Session, id: i64, name: &str) -> AppResult<Check> {
    s.write(|c| checks::rename(c, id, name))
}

pub fn set_check_done(s: &mut Session, id: i64, done: bool) -> AppResult<Check> {
    s.write(|c| checks::set_done(c, id, done))
}

pub fn remove_check(s: &mut Session, id: i64) -> AppResult<()> {
    s.write(|c| checks::remove(c, id))
}

pub fn preview_transfer(s: &Session, from_year: i32) -> AppResult<TransferPreview> {
    s.read(|c| transfer::preview_transfer(c, from_year))
}

/// Die Übertragung läuft im Kern in einer eigenen Transaktion.
pub fn transfer_year(s: &mut Session, from_year: i32) -> AppResult<TransferPreview> {
    s.write(|c| transfer::transfer_year(c, from_year))
}

fn in_audience(p: &Participant, audience: MailAudience) -> bool {
    match audience {
        MailAudience::All => true,
        MailAudience::Invited => p.invited,
        MailAudience::Attended => p.attended,
        MailAudience::MinutesOpen => !p.minutes_sent,
    }
}

pub fn appointment_mail(
    s: &Session,
    id: i64,
    audience: MailAudience,
) -> AppResult<AppointmentMail> {
    let detail = appointment_detail(s, id)?;
    let mut seen = HashSet::new();
    let mut addresses = Vec::new();
    let mut missing = Vec::new();
    for v in detail
        .participants
        .iter()
        .filter(|v| in_audience(&v.participant, audience))
    {
        match v
            .email
            .as_deref()
            .map(str::trim)
            .filter(|e| e.contains('@'))
        {
            Some(mail) if seen.insert(mail.to_lowercase()) => addresses.push(mail.to_string()),
            Some(_) => {}
            None => missing.push(v.name.clone()),
        }
    }
    Ok(AppointmentMail {
        joined: addresses.join("; "),
        mailto: if addresses.is_empty() {
            None
        } else {
            mailto_bcc(&addresses)
        },
        count: addresses.len(),
        missing,
    })
}

/// Alle bisher verwendeten Gruppen (alle Jahre) als Vorschläge für das Feld „Gruppe“.
pub fn appointment_group_names(s: &Session) -> AppResult<Vec<String>> {
    s.read(appts::group_names)
}

/// Teilnahme eines Jahres als Excel-Datei (Blatt „Teilnahme {Jahr}“).
pub fn export_attendance(s: &Session, year: i32, path: &Path) -> AppResult<()> {
    let sheet = s.read(|c| attendance::sheet(c, year))?;
    let name = format!("Teilnahme {year}");
    Ok(write_xlsx_with(&sheet.table, &sheet.extras, path, &name)?)
}

pub fn person_appointment_count(s: &Session, person_id: i64) -> AppResult<i64> {
    s.read(|c| participants::count_for_person(c, person_id))
}

/// Die Termine einer Person mit ihren Häkchen, neuestes Jahr zuerst.
pub fn person_appointments(s: &Session, person_id: i64) -> AppResult<Vec<PersonAppointment>> {
    s.read(|c| participants::for_person(c, person_id))
}
