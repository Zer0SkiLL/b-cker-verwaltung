//! Offene Punkte eines Termins (Reservation, Einladung, Honorar, Protokoll, Kontrollkästchen).

use rusqlite::Connection;
use serde::Serialize;

use super::get;
use crate::error::Result;

#[derive(Serialize, Default, Clone, PartialEq, Debug)]
pub struct OpenCounts {
    pub reservation: i64,
    pub invitation: i64,
    pub fee: i64,
    pub minutes: i64,
    pub checks: i64,
}

impl OpenCounts {
    pub fn total(&self) -> i64 {
        self.reservation + self.invitation + self.fee + self.minutes + self.checks
    }
}

/// Zählt die offenen Punkte; die Reservation zählt nur, wenn ein Ort eingetragen ist.
pub fn open_counts(conn: &Connection, appointment_id: i64) -> Result<OpenCounts> {
    get(conn, appointment_id)?;
    let counts = conn.query_row(
        "SELECT \
           (SELECT COUNT(*) FROM appointments \
             WHERE id = ?1 AND reservation_confirmed = 0 \
               AND location IS NOT NULL AND trim(location) <> ''), \
           COALESCE(SUM(CASE WHEN invited = 0 THEN 1 ELSE 0 END), 0), \
           COALESCE(SUM(CASE WHEN attended = 1 AND fee_paid = 0 THEN 1 ELSE 0 END), 0), \
           COALESCE(SUM(CASE WHEN minutes_sent = 0 THEN 1 ELSE 0 END), 0), \
           (SELECT COUNT(*) FROM appointment_checks WHERE appointment_id = ?1 AND done = 0) \
         FROM appointment_participants WHERE appointment_id = ?1",
        [appointment_id],
        |r| {
            Ok(OpenCounts {
                reservation: r.get(0)?,
                invitation: r.get(1)?,
                fee: r.get(2)?,
                minutes: r.get(3)?,
                checks: r.get(4)?,
            })
        },
    )?;
    Ok(counts)
}
