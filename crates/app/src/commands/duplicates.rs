//! Gleichnamige Personen anzeigen, ausschliessen und zusammenführen.

use chrono::{DateTime, Local, NaiveDate};
use verwaltung_core::repo::duplicates::{self, DuplicateEntry};
use verwaltung_core::repo::persons::{Person, PersonInput};
use verwaltung_core::storage::backup::{backup_to_dir, db_stem, local_backup_dir};

use crate::error::AppResult;
use crate::session::Session;

pub fn list_duplicates(s: &Session, today: NaiveDate) -> AppResult<Vec<Vec<DuplicateEntry>>> {
    s.read(|c| duplicates::find(c, today))
}

pub fn person_duplicates(s: &Session, id: i64, today: NaiveDate) -> AppResult<Vec<DuplicateEntry>> {
    s.read(|c| duplicates::for_person(c, id, today))
}

pub fn dismiss_duplicate(s: &mut Session, a: i64, b: i64) -> AppResult<()> {
    s.write(|c| duplicates::dismiss(c, a, b))
}

/// Legt zuerst eine Sicherung an (kein Rückgängig), dann wird in einer Transaktion zusammengeführt.
pub fn merge_persons(
    s: &mut Session,
    keep: i64,
    remove: i64,
    input: &PersonInput,
    now: DateTime<Local>,
) -> AppResult<Person> {
    let ws = s.writable()?;
    backup_to_dir(
        &ws.conn,
        &local_backup_dir(ws.path()),
        &db_stem(ws.path()),
        now,
    )?;
    let merged = s.write_mut(|c| {
        let tx = c.transaction()?;
        let merged = duplicates::merge(&tx, keep, remove, input)?;
        tx.commit()?;
        Ok(merged)
    })?;
    log::info!("Personen zusammengeführt");
    Ok(merged)
}
