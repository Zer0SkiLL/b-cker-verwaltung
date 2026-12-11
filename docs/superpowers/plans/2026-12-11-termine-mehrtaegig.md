# Mehrtägige Termine Implementation Plan

**Goal:** Termine können optional über mehrere Tage gehen und bleiben an den ersten Tag gebunden.

**Spec:** `docs/superpowers/specs/2026-12-11-termine-mehrtaegig-design.md`

## Global Constraints
- Texte deutsch, Schweizer Schreibweise; Handbuch in Sie-Form; Feldname wörtlich **Letzter Tag**.
- Fehlertexte wörtlich: „Der letzte Tag braucht ein Datum.“, „Der letzte Tag liegt vor dem Datum.“

## Review Focus
- Datum wird gelöscht, Letzter Tag bleibt stehen → Fehler beim Feld Letzter Tag, nichts gespeichert.
- Letzter Tag gleich Datum → als eintägig gespeichert.
- Letzter Tag im Folgejahr → erlaubt, Termin bleibt im Jahr des ersten Tages.
- Übertragen ins nächste Jahr → Letzter Tag leer.
- Bestehende Datei mit Schema 6 → Migration 0007 läuft, alte Termine eintägig.

### Task 1: Kern (Migration, Repo, Prüfung, Gesamtexport)
- `crates/core/src/db/0007_termine_mehrtaegig.sql`: `ALTER TABLE appointments ADD COLUMN end_date TEXT;`, in `db/mod.rs` eintragen; `db_test` erwartet 7.
- `Appointment.end_date`, `AppointmentInput.end_date: Option<NaiveDate>` (`#[serde(default)]`), in `COLUMNS`, `create`, `update`, `from_row`; `check` setzt die Regeln oben um.
- `export_full`: Spalte „Letzter Tag“ nach „Datum“, als Datum formatiert.
- Tests in `appointments_test.rs`, `appointment_transfer_test.rs`, `export_full_test.rs`.

### Task 2: Oberfläche und Handbuch
- `types.ts`, `appointmentForm.ts` (Feld `endDate`, Fehler-Schlüssel `endDate`, `errorField` erkennt „letzte Tag“), `AppointmentDetail.svelte` (Feld nach Datum), `Appointments.svelte` (neuer Termin), `appointments.ts` `whenLabel` mit Zeitraum.
- Tests in `appointmentForm.test.ts`, `appointments.test.ts`, `AppointmentDetail.test.ts`.
- Handbuch `14b-termine.md`: Feld **Letzter Tag**, Einordnung nach dem ersten Tag, Übertragen, Gesamtexport.
