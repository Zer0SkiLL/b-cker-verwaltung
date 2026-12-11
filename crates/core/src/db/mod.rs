use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use crate::error::{CoreError, Result};

const MIGRATIONS: &[&str] = &[
    include_str!("0001_init.sql"),
    include_str!("0002_settings.sql"),
    include_str!("0003_org_numbers.sql"),
    include_str!("0004_mails_groups_duplicates.sql"),
    include_str!("0005_termine.sql"),
    include_str!("0006_personen_gruppen.sql"),
    include_str!("0007_termine_mehrtaegig.sql"),
];

/// Aktuelle Schema-Version (Anzahl Migrationen).
pub const SCHEMA_VERSION: i64 = MIGRATIONS.len() as i64;

/// Öffnet die Datenbank ohne Migration. Setzt Journal-Modus DELETE (nur schreibend) und Fremdschlüssel.
pub fn open_unmigrated(path: &Path, read_only: bool) -> Result<Connection> {
    let flags = if read_only {
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX
    } else {
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
    };
    let conn = Connection::open_with_flags(path, flags)?;
    configure(&conn, read_only)?;
    Ok(conn)
}

/// Öffnet die Datenbank und migriert sie (ausser schreibgeschützt).
/// Eine ältere Datei wird schreibgeschützt als migrierte Kopie im Speicher geöffnet: Die Datei
/// selbst bleibt unverändert, das Programm sieht trotzdem den aktuellen Aufbau.
pub fn open_connection(path: &Path, read_only: bool) -> Result<Connection> {
    let conn = open_unmigrated(path, read_only)?;
    if !read_only {
        migrate(&conn)?;
        return Ok(conn);
    }
    if schema_version(&conn)? >= SCHEMA_VERSION {
        return Ok(conn);
    }
    let mut copy = Connection::open_in_memory()?;
    rusqlite::backup::Backup::new(&conn, &mut copy)?.run_to_completion(
        256,
        std::time::Duration::ZERO,
        None,
    )?;
    copy.pragma_update(None, "foreign_keys", "ON")?;
    migrate(&copy)?;
    log::info!(
        "Ältere Datei nur lesend geöffnet: Kopie im Speicher auf den aktuellen Stand gebracht"
    );
    Ok(copy)
}

/// Migrierte In-Memory-Datenbank (für Tests).
pub fn open_in_memory() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrate(&conn)?;
    Ok(conn)
}

pub fn schema_version(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

/// Wendet alle noch fehlenden Migrationen an, jede in einer eigenen Transaktion.
pub fn migrate(conn: &Connection) -> Result<()> {
    migrate_up_to(conn, SCHEMA_VERSION)
}

/// Migriert bis einschliesslich `target` (für Tests mit älteren Dateien).
///
/// Fremdschlüssel sind während der Migrationen aus, damit eine Migration eine Tabelle neu aufbauen
/// kann, auf die andere verweisen (SQLite kann z.B. einen `CHECK` nicht ändern). `PRAGMA
/// foreign_keys` wirkt nicht innerhalb einer Transaktion, darum steht der Schalter um die Schleife.
/// Jede Migration darf keine neuen defekten Verweise hinterlassen (Vergleich vor/nach); danach sind die Fremdschlüssel wieder an,
/// auch im Fehlerfall.
pub fn migrate_up_to(conn: &Connection, target: i64) -> Result<()> {
    apply_migrations(conn, MIGRATIONS, target)
}

fn apply_migrations(conn: &Connection, migrations: &[&str], target: i64) -> Result<()> {
    let current = schema_version(conn)?;
    if current > migrations.len() as i64 {
        return Err(CoreError::Validation(
            "Die Datei stammt von einer neueren Programmversion. Bitte das Programm aktualisieren."
                .into(),
        ));
    }
    if current >= target.min(migrations.len() as i64) {
        return Ok(());
    }
    conn.pragma_update(None, "foreign_keys", "OFF")?;
    let result = run_migrations(conn, migrations, current, target);
    let restored = conn.pragma_update(None, "foreign_keys", "ON");
    match (result, restored) {
        (Err(migration), Err(restore)) => {
            // Der Migrationsfehler ist der wichtigere; den zweiten nicht verschlucken.
            log::error!("Fremdschlüssel konnten nach fehlgeschlagener Migration nicht wieder eingeschaltet werden: {restore}");
            Err(migration)
        }
        (Err(migration), Ok(())) => Err(migration),
        (Ok(()), restored) => Ok(restored?),
    }
}

fn run_migrations(conn: &Connection, migrations: &[&str], current: i64, target: i64) -> Result<()> {
    for (index, sql) in migrations.iter().enumerate() {
        let version = index as i64 + 1;
        if version <= current || version > target {
            continue;
        }
        // Bei einem Fehler rollt `tx` beim Verlassen zurück.
        let tx = conn.unchecked_transaction()?;
        // Nur neue defekte Verweise zählen: alte (z.B. aus einer früheren Version) sollen das
        // Öffnen der Datei nicht verhindern.
        let broken_before = broken_references(&tx)?;
        tx.execute_batch(sql)?;
        let broken_after = broken_references(&tx)?;
        if broken_after > broken_before {
            log::error!(
                "Migration {version}: {} neue defekte Verweise, nicht übernommen",
                broken_after - broken_before
            );
            return Err(CoreError::Validation(
                "Die Datei konnte nicht auf den neuen Stand gebracht werden (Verweise defekt)."
                    .into(),
            ));
        }
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
    }
    Ok(())
}

fn broken_references(conn: &Connection) -> Result<i64> {
    Ok(
        conn.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })?,
    )
}

fn configure(conn: &Connection, read_only: bool) -> Result<()> {
    if !read_only {
        let _mode: String = conn.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))?;
    }
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "CREATE TABLE parents (id INTEGER PRIMARY KEY);
        CREATE TABLE children (id INTEGER PRIMARY KEY, parent_id INTEGER REFERENCES parents (id));
        INSERT INTO parents (id) VALUES (1);
        INSERT INTO children (parent_id) VALUES (1);";
    const BREAKS_REFERENCE: &str = "DELETE FROM parents WHERE id = 1;";

    #[test]
    fn migration_that_breaks_references_rolls_back_and_restores_foreign_keys() {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        apply_migrations(&conn, &[BASE, BREAKS_REFERENCE], 1).unwrap();
        let err = apply_migrations(&conn, &[BASE, BREAKS_REFERENCE], 2).unwrap_err();
        assert!(
            matches!(err, CoreError::Validation(ref m)
                if m == "Die Datei konnte nicht auf den neuen Stand gebracht werden (Verweise defekt)."),
            "got {err:?}"
        );
        assert_eq!(schema_version(&conn).unwrap(), 1);
        let parents: i64 = conn
            .query_row("SELECT COUNT(*) FROM parents", [], |r| r.get(0))
            .unwrap();
        assert_eq!(parents, 1, "die Migration ist zurückgerollt");
        let fk: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .unwrap();
        assert_eq!(fk, 1);
    }
}
