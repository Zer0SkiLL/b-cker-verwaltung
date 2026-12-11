use verwaltung_core::db::{open_connection, schema_version, SCHEMA_VERSION};
use verwaltung_core::error::CoreError;
use verwaltung_core::model::LookupKind;

fn tmp_db() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("d.sqlite");
    (dir, path)
}

#[test]
fn creates_file_with_current_schema_version() {
    let (_d, path) = tmp_db();
    let conn = open_connection(&path, false).unwrap();
    assert!(path.exists());
    assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
}

#[test]
fn uses_delete_journal_and_foreign_keys() {
    let (_d, path) = tmp_db();
    let conn = open_connection(&path, false).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "delete");
    assert_eq!(fk, 1);
}

#[test]
fn migrate_is_idempotent() {
    let (_d, path) = tmp_db();
    drop(open_connection(&path, false).unwrap());
    let conn = open_connection(&path, false).unwrap();
    assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
}

#[test]
fn read_only_connection_rejects_writes() {
    let (_d, path) = tmp_db();
    drop(open_connection(&path, false).unwrap());
    let conn = open_connection(&path, true).unwrap();
    let err = conn
        .execute("INSERT INTO teams(name) VALUES ('A')", [])
        .map_err(CoreError::from)
        .unwrap_err();
    assert!(matches!(err, CoreError::ReadOnly), "got {err:?}");
}

#[test]
fn migration_adds_org_numbers_to_existing_file() {
    let (_d, path) = tmp_db();
    {
        let conn = verwaltung_core::db::open_unmigrated(&path, false).unwrap();
        conn.execute_batch(include_str!("../src/db/0001_init.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../src/db/0002_settings.sql"))
            .unwrap();
        conn.execute_batch("PRAGMA user_version = 2").unwrap();
        conn.execute(
            "INSERT INTO organisations(name, search_text) VALUES ('Alt AG', 'alt ag')",
            [],
        )
        .unwrap();
    }
    let conn = open_connection(&path, false).unwrap();
    let (hr, cc): (Option<String>, Option<String>) = conn
        .query_row(
            "SELECT commercial_register_no, cost_center_no FROM organisations",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((hr, cc), (None, None));
}

#[test]
fn read_only_open_of_older_file_sees_current_schema_without_changing_it() {
    let (_d, path) = tmp_db();
    {
        let conn = verwaltung_core::db::open_unmigrated(&path, false).unwrap();
        verwaltung_core::db::migrate_up_to(&conn, 3).unwrap();
        conn.execute(
            "INSERT INTO organisations(name, email, search_text) VALUES ('Beck AG', 'info@beck.test', 'beck ag')",
            [],
        )
        .unwrap();
    }
    let before = std::fs::read(&path).unwrap();
    let conn = open_connection(&path, true).unwrap();
    assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
    let orgs = verwaltung_core::repo::organisations::list(&conn).unwrap();
    assert_eq!(orgs[0].email.as_deref(), Some("info@beck.test"));
    drop(conn);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "die Datei selbst bleibt unverändert"
    );
}

type LookupRef = (String, String, i64, String);

/// Alle Verweise auf Listeneinträge: (Tabelle, Spalte, Zeile, Name des Eintrags).
fn lookup_refs(conn: &rusqlite::Connection) -> Vec<LookupRef> {
    let sql = "
        SELECT 'organisations', 'org_type_id', o.id, l.name
          FROM organisations o JOIN lookup_values l ON l.id = o.org_type_id
        UNION ALL
        SELECT 'organisations', 'cantonal_association_id', o.id, l.name
          FROM organisations o JOIN lookup_values l ON l.id = o.cantonal_association_id
        UNION ALL
        SELECT 'affiliations', 'function_id', a.id, l.name
          FROM affiliations a JOIN lookup_values l ON l.id = a.function_id
        UNION ALL
        SELECT 'memberships', 'category_id', m.id, l.name
          FROM memberships m JOIN lookup_values l ON l.id = m.category_id
        ORDER BY 1, 2, 3";
    let mut stmt = conn.prepare(sql).unwrap();
    let rows = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap();
    rows.collect::<rusqlite::Result<Vec<_>>>().unwrap()
}

fn kind_names(conn: &rusqlite::Connection) -> Vec<String> {
    verwaltung_core::repo::lookups::list(conn, LookupKind::AppointmentKind)
        .unwrap()
        .into_iter()
        .map(|v| v.name)
        .collect()
}

/// Datei auf Version 4 mit Betrieb (Typ, Kantonalverband), Person mit Funktion und Mitgliedschaft.
fn fill_v4(conn: &rusqlite::Connection) {
    conn.execute_batch(
        "INSERT INTO lookup_values(id, kind, name, sort) VALUES
             (10, 'org_type', 'Mitgliedsbetrieb', 0),
             (11, 'cantonal_association', 'Bern', 0),
             (12, 'function', 'Inhaber', 0),
             (13, 'membership_category', 'Mitglied mit Geschäft', 0),
             (14, 'membership_category', 'Kein Mitglied', 1);
         INSERT INTO organisations(id, name, search_text, org_type_id, cantonal_association_id)
             VALUES (1, 'Beck AG', 'beck ag', 10, 11);
         INSERT INTO persons(id, last_name, search_text) VALUES (1, 'Muster', 'muster');
         INSERT INTO affiliations(person_id, organisation_id, function_id) VALUES (1, 1, 12);
         INSERT INTO memberships(organisation_id, category_id) VALUES (1, 13);
         INSERT INTO memberships(person_id, category_id) VALUES (1, 14);",
    )
    .unwrap();
}

#[test]
fn migration_5_keeps_lookup_references_and_adds_kinds() {
    let (_d, path) = tmp_db();
    let conn = verwaltung_core::db::open_unmigrated(&path, false).unwrap();
    verwaltung_core::db::migrate_up_to(&conn, 4).unwrap();
    fill_v4(&conn);
    let refs_before = lookup_refs(&conn);
    assert_eq!(refs_before.len(), 5);
    verwaltung_core::db::migrate(&conn).unwrap();
    assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
    assert_eq!(lookup_refs(&conn), refs_before);
    let broken: i64 = conn
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(broken, 0);
    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fk, 1);
    assert_eq!(kind_names(&conn), vec!["Prüfung", "Anlass"]);
    // Fremdschlüssel wirken nach der Migration weiterhin auf die neue Tabelle.
    let err = conn
        .execute("DELETE FROM lookup_values WHERE id = 12", [])
        .unwrap_err();
    assert!(err.to_string().contains("FOREIGN KEY"), "got {err}");
}

#[test]
fn pre_existing_orphan_reference_does_not_block_migration() {
    let (_d, path) = tmp_db();
    let conn = verwaltung_core::db::open_unmigrated(&path, false).unwrap();
    verwaltung_core::db::migrate_up_to(&conn, 4).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO organisations(name, search_text, org_type_id) VALUES ('Kaputt AG', 'kaputt ag', 999);
         PRAGMA foreign_keys = ON;",
    )
    .unwrap();
    let orphans = |c: &rusqlite::Connection| -> i64 {
        c.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })
        .unwrap()
    };
    assert_eq!(orphans(&conn), 1);
    verwaltung_core::db::migrate(&conn).unwrap();
    assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
    assert_eq!(
        orphans(&conn),
        1,
        "der alte Verweis bleibt gemeldet, kein neuer kommt dazu"
    );
    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fk, 1);
}

#[test]
fn read_only_v4_file_opens_with_termine_tables() {
    let (_d, path) = tmp_db();
    {
        let conn = verwaltung_core::db::open_unmigrated(&path, false).unwrap();
        verwaltung_core::db::migrate_up_to(&conn, 4).unwrap();
        fill_v4(&conn);
    }
    let conn = open_connection(&path, true).unwrap();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM appointments", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
    assert_eq!(kind_names(&conn), vec!["Prüfung", "Anlass"]);
    drop(conn);
    let file = verwaltung_core::db::open_unmigrated(&path, true).unwrap();
    assert_eq!(schema_version(&file).unwrap(), 4);
}

#[test]
fn schema_version_is_7() {
    assert_eq!(SCHEMA_VERSION, 7);
}

#[test]
fn migration_6_keeps_existing_rows_and_adds_empty_columns() {
    let (_d, path) = tmp_db();
    let conn = verwaltung_core::db::open_unmigrated(&path, false).unwrap();
    verwaltung_core::db::migrate_up_to(&conn, 5).unwrap();
    conn.execute_batch(
        "INSERT INTO persons(id, last_name, first_name, search_text) VALUES (1, 'Muster', 'Anna', 'muster anna');
         INSERT INTO appointments(id, year, name, date) VALUES (1, 2026, 'Sitzung Frühling', '2026-03-12');",
    )
    .unwrap();
    let person_before: (i64, String, Option<String>, String) = conn
        .query_row(
            "SELECT id, last_name, first_name, search_text FROM persons WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    let appointment_before: (i64, String, Option<String>) = conn
        .query_row(
            "SELECT id, name, date FROM appointments WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();

    verwaltung_core::db::migrate(&conn).unwrap();

    assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
    let person_after: (i64, String, Option<String>, String) = conn
        .query_row(
            "SELECT id, last_name, first_name, search_text FROM persons WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(person_after, person_before);
    let appointment_after: (i64, String, Option<String>) = conn
        .query_row(
            "SELECT id, name, date FROM appointments WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(appointment_after, appointment_before);
    let new_columns: (Option<String>, Option<String>, Option<String>) = conn
        .query_row(
            "SELECT p.birth_date, p.ahv_number, a.group_name
               FROM persons p, appointments a WHERE p.id = 1 AND a.id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(new_columns, (None, None, None));
}

#[test]
fn migration_7_keeps_appointments_single_day() {
    let (_d, path) = tmp_db();
    let conn = verwaltung_core::db::open_unmigrated(&path, false).unwrap();
    verwaltung_core::db::migrate_up_to(&conn, 6).unwrap();
    conn.execute(
        "INSERT INTO appointments(id, year, name, date, group_name) VALUES (1, 2026, 'LAP', '2026-06-15', 'LAP')",
        [],
    )
    .unwrap();
    verwaltung_core::db::migrate(&conn).unwrap();
    assert_eq!(schema_version(&conn).unwrap(), 7);
    let row: (String, Option<String>, Option<String>) = conn
        .query_row(
            "SELECT date, group_name, end_date FROM appointments WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(row, ("2026-06-15".into(), Some("LAP".into()), None));
}
