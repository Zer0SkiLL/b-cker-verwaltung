# Personen-Import und Termine-Nachtrag – Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Termine bekommen Gruppen, „alle anwählen“, eine Teilnahme-Liste pro Person und einen Excel-Export; Personen bekommen Geburtsdatum und AHV-Nummer; der Excel-Import kann Personen zu einer bestehenden Datei hinzufügen, mit Abgleich, Labels aus Spaltenwerten und Import-Gruppe.

**Architecture:** Eine Migration `0006` für alle Schemaänderungen. Logik in `crates/core` (ohne Tauri, mit Integrationstests in `crates/core/tests`), Commands als Funktionen auf `Session` in `crates/app/src/commands` (Tests in `crates/app/tests`), dünne Wrapper in `crates/app/src/tauri_commands` + Registrierung in `crates/app/src/main.rs`. Oberfläche Svelte 5; reine Logik in `ui/src/lib/*.ts` mit Vitest.

**Tech Stack:** Rust (rusqlite, chrono, serde), Tauri 2, Svelte 5 Runes, TypeScript, Vitest, WebdriverIO (E2E nur Linux).

**Spec:** `docs/superpowers/specs/2026-12-10-termine-nachtrag-design.md` und `docs/superpowers/specs/2026-12-10-personen-import-design.md`. Beide lesen; dieser Plan nennt nur die Entscheide, die das Design dem Bauer nicht abnimmt.

## Global Constraints

- Alle Texte für Nutzer deutsch, Schweizer Schreibweise („ss“, nie „ß“); Handbuch in Sie-Form.
- Keine echten Personendaten im Repo; Testdaten erkennbar fiktiv. `docs/documentation/` nie lesen, nie committen.
- AHV-Nummer nie in Logs, Problembericht, Diagnosedaten, `search_text`, Adress-/Termine-Exporten; nur im Gesamtexport.
- Schreibende Aktionen nur über `Session::write`/`write_mut`; Oberfläche sperrt mit Store `readOnly`.
- TDD: zuerst fehlschlagender Test. Abdeckung `ui/src/lib` ≥ 80 %.
- Immutable Daten, Dateien < 400 Zeilen wo möglich, Funktionen < 50 Zeilen.
- Commits `<type>: <Beschreibung>`; bei `feat`/`fix`/`perf` deutsch aus Nutzersicht; Commits enden mit `Co-Authored-By: …` wie die Umgebung vorgibt.
- Prüfbefehle (alle grün vor Abschluss jeder Task, die den Bereich berührt): `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm --dir ui exec vitest run`, `pnpm --dir ui check`, `node --test 'scripts/*.test.mjs'`. `cargo` liegt in `~/.cargo/bin`.
- Arbeit auf Branch `feat/import-personen-termine` (besteht). Kein Push, kein Merge, kein Release ohne Zustimmung.

## Review Focus

1. **AHV-Nummer als Excel-Zahl** (Zelle `7561234567897` statt Text): wird zu `756.1234.5678.97` normalisiert, nicht zu „7.56e12“. → Test in Task 11.
2. **Geburtsdatum als Excel-Seriennummer** oder als Text „18.09.1987“: beide ergeben dasselbe Datum. → Test in Task 11.
3. **Spaltenzuordnung nach dem Ausfüllen der Wert→Label-Tabelle geändert** (andere Spalte wird „Labels aus Werten“): veraltete Werte werden ignoriert, keine Labels aus der falschen Spalte. → Test in Task 11 (Plan nutzt nur Werte der aktuell zugeordneten Spalte) und Task 15.
4. **Teilnehmer gelöschter Personen** (person_id NULL) bei „alle anwählen“ und im Export: zählen mit bzw. erscheinen mit gespeichertem Namen, kein Absturz. → Tests in Task 6 und Task 8.
5. **Nur lesend geöffnete Datei** (Sperre bei jemand anderem): Kopf-Kästchen, Gruppenfeld und „Übernehmen“ beim Personen-Import sind gesperrt bzw. liefern die bestehende Sperr-Meldung. → Tests in Task 6 (UI), Task 14 (Command).

---

## Teil A – Gemeinsame Grundlage

### Task 1: Migration 0006

**Files:**
- Create: `crates/core/src/db/0006_personen_gruppen.sql`
- Modify: `crates/core/src/db/mod.rs` (MIGRATIONS)
- Test: `crates/core/tests/db_test.rs`

**Interfaces:**
- Produces: Spalten `persons.birth_date TEXT` (ISO), `persons.ahv_number TEXT`, `appointments.group_name TEXT`; `SCHEMA_VERSION == 6`.

- [ ] **Step 1: Failing tests** in `db_test.rs`: `schema_version_is_6` (`assert_eq!(SCHEMA_VERSION, 6)`); `migration_6_keeps_existing_rows`: Datei mit `migrate_up_to(conn, 5)`, je eine Person und ein Termin anlegen (SQL), dann `migrate`, prüfen: Zeilen unverändert, neue Spalten `NULL`.
- [ ] **Step 2:** `cargo test -p verwaltung_core --test db_test` → FAIL.
- [ ] **Step 3:** SQL-Datei mit drei `ALTER TABLE … ADD COLUMN` (Kommentar oben: wofür), in `MIGRATIONS` eintragen.
- [ ] **Step 4:** Test → PASS; ganzer `cargo test --workspace` (bestehende Versions-Tests ggf. auf 6 anheben).
- [ ] **Step 5:** Commit `chore: Migration 0006 (Geburtsdatum, AHV-Nummer, Termin-Gruppe)`.

---

## Teil B – Personenfelder

### Task 2: Geburtsdatum und AHV-Nummer im Kern

**Files:**
- Create: `crates/core/src/ahv.rs` (+ `pub mod ahv;` in `lib.rs`)
- Modify: `crates/core/src/repo/persons.rs`, `crates/core/src/export_full.rs`, alle Stellen, die `PersonInput { … }` ohne `..Default::default()` bauen (Compiler zeigt sie)
- Test: `crates/core/tests/ahv_test.rs`, `crates/core/tests/persons_test.rs`, `crates/core/tests/export_full_test.rs`

**Interfaces:**
- Produces:
  - `ahv::normalize(raw: &str) -> String` — nur Ziffern behalten; bei genau 13 Ziffern `"756.1234.5678.97"`-Format, sonst Eingabe getrimmt unverändert.
  - `ahv::is_valid(raw: &str) -> bool` — 13 Ziffern, beginnt mit 756, EAN-13-Prüfziffer stimmt.
  - `PersonInput.birth_date: Option<NaiveDate>`, `PersonInput.ahv_number: Option<String>`; dieselben Felder in `Person`. `persons::create/update` speichern `ahv_number` normalisiert. `search_text` unverändert (ohne AHV, ohne Geburtsdatum).

- [ ] **Step 1: Failing tests.** `ahv_test.rs`: `normalize("7561234567897") == "756.1234.5678.97"`; `normalize(" 756.1234.5678.97 ") == "756.1234.5678.97"`; `normalize("12345") == "12345"`; `is_valid` true für eine im Test berechnete gültige Nummer (Hilfsfunktion im Test, die die EAN-13-Ziffer an `756123456789` anhängt), false bei falscher Prüfziffer, falschem Präfix, 12 Ziffern. `persons_test.rs`: `create_stores_birth_date_and_normalized_ahv`; `search_does_not_find_ahv` (`query::filter::search` bzw. bestehende Suchfunktion mit Teilstring der AHV liefert nichts). `export_full_test.rs`: Blatt Personen hat Spalten „Geburtsdatum“ (TT.MM.JJJJ) und „AHV-Nummer“.
- [ ] **Step 2:** `cargo test -p verwaltung_core` → FAIL.
- [ ] **Step 3:** Implementieren. EAN-13: Gewichte 1,3,1,3… über die ersten 12 Ziffern von links, Prüfziffer = (10 − Summe mod 10) mod 10.
- [ ] **Step 4:** Tests → PASS; clippy.
- [ ] **Step 5:** Commit `feat: Personen haben Geburtsdatum und AHV-Nummer`.

### Task 3: Personenfelder in der Oberfläche

**Files:**
- Create: `ui/src/lib/ahv.ts`, `ui/src/lib/ahv.test.ts`
- Modify: `ui/src/lib/types.ts` (PersonInput, Person), `ui/src/components/PersonFields.svelte`, `crates/app` DTOs falls Personen dort gespiegelt werden, `docs/handbuch/` Kapitel zur Person (Datei per `rg -l "Honorar / Lohn" docs/handbuch`), `ui/src/components/MergeDialog.svelte` falls es Felder einzeln auflistet
- Test: `ui/src/components/` bestehende PersonFields-/PersonDetail-Tests erweitern

**Interfaces:**
- Consumes: Task 2 (Serde-Namen `birth_date` ISO-String, `ahv_number`).
- Produces: `ahvWarning(raw: string | null): string | null` in `ahv.ts` → `"AHV-Nummer scheint nicht gültig zu sein."` oder `null` (leer = null). Gleiche Regeln wie `ahv::is_valid`.

- [ ] **Step 1: Failing tests:** `ahv.test.ts` (gültig → null, falsche Prüfziffer → Text, leer → null, mit/ohne Punkte gleich). Komponententest: Formular zeigt Felder **Geburtsdatum** und **AHV-Nummer**; ungültige Nummer zeigt den Hinweis, Speichern bleibt möglich.
- [ ] **Step 2:** `pnpm --dir ui exec vitest run ahv PersonDetail` → FAIL.
- [ ] **Step 3:** Implementieren; Geburtsdatum mit `DateInput`; Felder unter den Kontaktangaben. MergeDialog: beide Felder wie die übrigen.
- [ ] **Step 4:** Vitest + `pnpm --dir ui check` → PASS. Handbuch-Kapitel ergänzt; `node --test 'scripts/*.test.mjs'` grün.
- [ ] **Step 5:** Commit `feat: Geburtsdatum und AHV-Nummer im Personenformular`.

---

## Teil C – Termine

### Task 4: Termin-Gruppe im Kern

**Files:**
- Modify: `crates/core/src/repo/appointments/mod.rs`, `…/appointments/transfer.rs`, `crates/core/src/export_full.rs`, `crates/core/examples/beispieldaten.rs` (zwei Gruppen, z.B. „LAP“, „Vorstand“)
- Test: `crates/core/tests/appointments_test.rs`, `appointment_transfer_test.rs`, `export_full_test.rs`

**Interfaces:**
- Produces: `Appointment.group_name: Option<String>`, `AppointmentInput.group_name: Option<String>`; `appointments::group_names(conn) -> Result<Vec<String>>` (alle Jahre, eindeutig, alphabetisch ohne Gross/Klein).

- [ ] **Step 1: Failing tests:** `group_name_is_trimmed_and_empty_is_none`; `existing_spelling_wins` (Termin A mit „LAP“, Termin B gespeichert mit „lap“ → B hat „LAP“); `group_names_lists_each_once`; Transfer: `transfer_copies_group`; Gesamtexport: Spalte „Gruppe“ im Blatt Termine.
- [ ] **Step 2:** `cargo test -p verwaltung_core --test appointments_test --test appointment_transfer_test` → FAIL.
- [ ] **Step 3:** In `create`/`update`: `clean()`, dann bestehende Schreibweise per `SELECT group_name FROM appointments WHERE lower(group_name) = lower(?1) AND id != ?2 LIMIT 1` übernehmen. Transfer kopiert die Spalte.
- [ ] **Step 4:** Tests → PASS.
- [ ] **Step 5:** Commit `feat: Termine lassen sich in Gruppen einteilen`.

### Task 5: Gruppen in der Oberfläche

**Files:**
- Create: `ui/src/lib/appointmentGroups.ts`, `ui/src/lib/appointmentGroups.test.ts`
- Modify: `ui/src/lib/types.ts`, `ui/src/lib/api.ts` (`appointmentGroupNames()`), `ui/src/components/AppointmentDetail.svelte`, `ui/src/pages/Appointments.svelte`, `crates/app/src/commands/appointments.rs` (`appointment_group_names(s) -> AppResult<Vec<String>>`), Wrapper + `main.rs`
- Test: `ui/src/pages/Appointments.test.ts`, `ui/src/components/AppointmentDetail.test.ts`

**Interfaces:**
- Consumes: Task 4.
- Produces: `groupSections(items: AppointmentListItem[]): { name: string | null; items: AppointmentListItem[]; open: number }[]` — Reihenfolge der Items unverändert innerhalb der Gruppe; Gruppen alphabetisch (`localeCompare` de-CH, ohne Gross/Klein), `null` („Ohne Gruppe“) zuletzt; hat kein Item eine Gruppe → genau ein Abschnitt mit `name: null`, den die Seite **ohne** Kopfzeile zeigt. `open` = Summe `open.total`.

- [ ] **Step 1: Failing tests:** `groupSections` (Sortierung, „Ohne Gruppe“ zuletzt, keine Gruppen → ein kopfloser Abschnitt, Summe offen). Seite: Kopfzeile „LAP (2)“ klappt zu/auf; Filter der Jahresübersicht blendet leere Abschnitte aus. Detail: Feld **Gruppe** mit `<datalist>`-Vorschlägen; gesperrt bei `readOnly`.
- [ ] **Step 2:** Vitest → FAIL.
- [ ] **Step 3:** Implementieren. Zuklapp-Zustand als `Set<string>` in einem Modul-Store (bleibt bis Programmende, nicht gespeichert). Feld speichert beim Verlassen wie die übrigen.
- [ ] **Step 4:** Vitest, `pnpm --dir ui check`, `cargo test -p verwaltung_app` → PASS.
- [ ] **Step 5:** Commit `feat: Termine-Liste nach Gruppen, auf- und zuklappbar`.

### Task 6: Alle anwählen

**Files:**
- Modify: `crates/core/src/repo/appointments/participants.rs`, `crates/app/src/commands/appointments.rs`, `crates/app/src/tauri_commands/appointments.rs`, `crates/app/src/main.rs`, `ui/src/lib/appointments.ts`, `ui/src/lib/api.ts`, `ui/src/components/ParticipantTable.svelte`
- Test: `crates/core/tests/appointment_participants_test.rs`, `crates/app/tests/appointments.rs`, `ui/src/lib/appointments.test.ts`, `ui/src/components/ParticipantTable.test.ts`

**Interfaces:**
- Produces:
  - `participants::set_flag_all(conn: &Connection, appointment_id: i64, flag: Flag, value: bool) -> Result<usize>` — Anzahl geänderter Zeilen. Setzen nur auf erlaubte Zeilen (Attended: nur `invited`; FeePaid: nur `attended`); Entfernen mit Abhängigen wie `set_flag`. Läuft in einer Transaktion (Savepoint, da `&Connection`).
  - Command `set_participant_flag_all(s: &mut Session, appointment_id: i64, flag: Flag, value: bool) -> AppResult<usize>`; TS `api.setParticipantFlagAll(appointmentId, flag, value): Promise<number>`.
  - TS `headerState(rows: Participant[], flag: ParticipantFlag): 'all' | 'some' | 'none' | 'disabled'` (nur erlaubte Zeilen zählen; keine erlaubte → `'disabled'`) und `feeLossCount(rows: Participant[], flag: ParticipantFlag, value: boolean): number` (Anzahl `fee_paid`-Zeilen, die das Entfernen träfe).

- [ ] **Step 1: Failing tests (Kern):** `set_all_attended_only_on_invited`; `unset_all_invited_clears_attended_and_fee`; `set_all_counts_rows_of_deleted_persons` (Zeile mit `person_id NULL` wird gesetzt); `set_all_fee_only_on_attended`.
- [ ] **Step 2:** `cargo test -p verwaltung_core --test appointment_participants_test` → FAIL.
- [ ] **Step 3:** Implementieren; Command + Wrapper. App-Test: `set_participant_flag_all` bei nur lesender Session liefert die bestehende Sperr-Meldung.
- [ ] **Step 4: Failing tests (UI):** `headerState`, `feeLossCount`; Komponente: Kopf-Kästchen pro Spalte, halb gesetzt bei teilweise; Entfernen mit Honorar fragt „Bei 3 Personen ist das Honorar als überwiesen markiert. Trotzdem entfernen?“ (bei 1: „Bei 1 Person ist …“); `readOnly` sperrt.
- [ ] **Step 5:** Implementieren (`indeterminate` per Action/Effect setzen); alle Prüfungen → PASS.
- [ ] **Step 6:** Commit `feat: Teilnehmer: alle auf einmal anwählen oder abwählen`.

### Task 7: Termine auf der Personenseite

**Files:**
- Modify: `crates/core/src/repo/appointments/participants.rs`, `crates/app/src/commands/appointments.rs`, Wrapper, `main.rs`, `ui/src/lib/api.ts`, `ui/src/lib/types.ts`, `ui/src/pages/PersonDetail.svelte`
- Create: `ui/src/components/PersonAppointments.svelte`
- Test: `crates/core/tests/appointment_participants_test.rs`, `ui/src/pages/PersonDetail.test.ts`

**Interfaces:**
- Produces: `participants::for_person(conn, person_id) -> Result<Vec<PersonAppointment>>` mit `PersonAppointment { appointment: Appointment, kind_name: Option<String>, participant: Participant }`, sortiert Jahr absteigend, innerhalb des Jahres wie die Termine-Seite (Datum offen zuerst nach Name, dann Datum, ganztags vor Zeit, dann Startzeit). Command `person_appointments(s, person_id) -> AppResult<Vec<PersonAppointment>>`; TS `api.personAppointments(personId)`.
- Produces (TS): `tickSummary(p: Participant): string` in `ui/src/lib/appointments.ts` → gesetzte von „eingeladen · anwesend · Honorar · Protokoll“, oder „nicht eingeladen“, wenn keines gesetzt ist; ist nur Protokoll gesetzt: „Protokoll“.

- [ ] **Step 1: Failing tests:** Kern `for_person_sorted_newest_year_first`; UI `tickSummary`; PersonDetail zeigt Abschnitt **Termine** nur, wenn Einträge da sind, nach Jahr gruppiert, Name verlinkt auf Route `{ page: 'termine', year, id }`.
- [ ] **Step 2:** → FAIL.
- [ ] **Step 3:** Implementieren (Sortierung im Kern wiederverwenden, falls `list_year` sie schon hat – sonst eine gemeinsame Sortierfunktion extrahieren).
- [ ] **Step 4:** → PASS.
- [ ] **Step 5:** Commit `feat: Auf der Personenseite stehen ihre Termine`.

### Task 8: Teilnahme exportieren

**Files:**
- Create: `crates/core/src/repo/appointments/attendance.rs`
- Modify: `…/appointments/mod.rs` (`pub mod attendance;`), `crates/app/src/commands/appointments.rs`, Wrapper, `main.rs`, `ui/src/lib/api.ts`, `ui/src/pages/Appointments.svelte`
- Test: `crates/core/tests/appointment_attendance_test.rs`, `ui/src/pages/Appointments.test.ts`

**Interfaces:**
- Consumes: Task 4 (Gruppen-Reihenfolge), `export::{Table, write_xlsx}`.
- Produces: `attendance::table(conn, year) -> Result<Table>`; Command `export_attendance(s: &Session, year: i32, path: &Path) -> AppResult<()>` (schreibt Blatt „Teilnahme {year}“); TS `api.exportAttendance(year, path)`.
  - Hat das Jahr Gruppen, ist die **erste** Tabellenzeile die Gruppenzeile (Gruppenname über jeder Terminspalte, leer über Nachname/Vorname/Total), die zweite die Kopfzeile. Prüfen, ob `Table` eine zusätzliche Kopfzeile darstellen kann; sonst die Gruppenzeile als erste Datenzeile.

- [ ] **Step 1: Failing tests:** `cells_are_anwesend_eingeladen_or_empty`; `columns_follow_page_order_with_group_row`; `total_counts_attended`; `deleted_person_listed_by_stored_name` (Name ganz in Spalte Nachname); `rows_sorted_by_last_then_first_name`; `header_is_date_and_name_or_name_only` („14.03. Sitzung März“, ohne Datum „GV“).
- [ ] **Step 2:** → FAIL.
- [ ] **Step 3:** Implementieren. Spaltenreihenfolge = Reihenfolge von `groupSections` (Gruppen alphabetisch, ohne Gruppe zuletzt, innen Seiten-Sortierung) – im Kern nachbauen, gleiche Regel.
- [ ] **Step 4:** UI: Knopf **Teilnahme exportieren…** neben der Jahresauswahl, gesperrt ohne Termine, Speichern-Dialog mit Vorschlag `Teilnahme {Jahr}.xlsx` (bestehendes Dialog-Muster aus anderen Exporten übernehmen). Test → PASS.
- [ ] **Step 5:** Commit `feat: Teilnahme eines Jahres als Excel-Tabelle exportieren`.

### Task 9: Handbuch Termine

**Files:**
- Modify: `docs/handbuch/14b-termine.md`, `e2e/specs/90-bildschirmfotos.e2e.mjs` (Termine-Motiv zeigt Gruppen; keine neuen PNGs committen ohne Lauf)
- [ ] **Step 1:** Abschnitte Gruppen, „Alle anwählen“, „Teilnahme exportieren“; Kapitel zur Person: Abschnitt **Termine**. Knopfnamen wörtlich und fett.
- [ ] **Step 2:** `node --test 'scripts/*.test.mjs'` → PASS.
- [ ] **Step 3:** Commit `docs: Handbuch: Termine-Gruppen, alle anwählen, Teilnahme-Export`.

---

## Teil D – Personen-Import

### Task 10: Neue Import-Felder

**Files:**
- Modify: `crates/core/src/import/mapping.rs`, `crates/app/src/commands/import.rs` (`ALL_FIELDS`, `field_key`), `ui/src/lib/importMapping.ts` (Feldnamen für die Anzeige)
- Test: `crates/core/tests/import_new_list_test.rs` (oder neue `import_persons_test.rs`), `ui/src/lib/importMapping.test.ts`

**Interfaces:**
- Produces: `Field::{Salutation, BirthDate, AhvNumber, LabelValues, NotesExtra}`; Keys `salutation`, `birth_date`, `ahv_number`, `label_values`, `notes_extra`; Anzeige „Anrede“, „Geburtsdatum“, „AHV-Nummer“, „Labels aus Werten“, „In Bemerkungen“. Vorgaben: `anrede`→Salutation, `natel`→Mobile, `geburtsdatum`→BirthDate, `ahv nummer`/`ahv-nummer`/`ahv-nr.`→AhvNumber, `mitglied verband`→NotesExtra. `column_index` lässt NotesExtra mehrfach zu: zusätzlich `pub(crate) fn columns_of(sheet, mapping, Field) -> Vec<(usize, String)>`.
- Produces: `pub fn persons_mode_fields() -> &'static [Field]` — erlaubte Felder im Modus „Personen hinzufügen“: Salutation, FirstName, LastName, Street, Zip, City, Phone, Mobile, Email, Notes, BirthDate, AhvNumber, LabelValues, NotesExtra, Ignore.
- Der bestehende Mitgliederlisten-Plan ignoriert die fünf neuen Felder (keine Hinweise).

- [ ] **Step 1: Failing tests:** Vorgabe-Zuordnung der Expertenliste-Kopfzeilen (`B/C` bleibt Ignore; alle anderen wie oben; `Bemerkungen`→Notes); `parse_field(field_key(f)) == Some(f)` für alle; bestehende Import-Tests unverändert grün.
- [ ] **Step 2:** → FAIL. **Step 3:** Implementieren. **Step 4:** → PASS.
- [ ] **Step 5:** Commit `feat: Excel-Import kennt Anrede, Natel, Geburtsdatum und AHV-Nummer`.

### Task 11: Plan „Personen hinzufügen“

**Files:**
- Create: `crates/core/src/import/persons_plan.rs` (+ `mod.rs`)
- Test: `crates/core/tests/import_persons_test.rs`

**Interfaces:**
- Consumes: Task 10, `RowCtx`, `ahv::normalize`.
- Produces:
  ```rust
  pub type LabelMap = BTreeMap<String, Vec<i64>>;          // Schlüssel = value_key(Wert)
  pub fn value_key(raw: &str) -> String;                  // klein, ohne jedes Leerzeichen
  pub struct PlannedRow { pub line: usize, pub input: PersonInput, pub label_ids: Vec<i64>, pub extra_notes: Vec<String> }
  pub struct ValueCount { pub value: String, pub key: String, pub rows: usize }
  pub struct PersonsPlan { pub data_rows: usize, pub rows: Vec<PlannedRow>, pub skipped: Vec<SkippedRow>,
                           pub values: Vec<ValueCount>, pub report: Vec<ReportEntry> }
  pub fn plan_persons(sheet: &Sheet, mapping: &Mapping, labels: &LabelMap) -> PersonsPlan;
  ```
  `extra_notes` = Zeilen „{Kopfzeile}: {Wert}“ aus NotesExtra-Spalten; `input.notes` = Bemerkungen-Spalte. `values` nur aus der aktuell als LabelValues zugeordneten Spalte, erste Schreibweise je Schlüssel, nach Häufigkeit absteigend. Sammelhinweis je Wert ohne Labels: „Wert ‚X‘ in N Zeilen ohne Label“. Spalte „Firma“ mit Inhalt → ein Hinweis „Spalte ‚Firma‘ wird beim Hinzufügen von Personen nicht übernommen.“ Nur eine LabelValues-Spalte: weitere → Hinweis, ignoriert.

- [ ] **Step 1: Failing tests** (fiktive Daten, Blatt im Test gebaut wie in bestehenden `import_*`-Tests): eine Zeile pro Person, keine Mitgliedschaft; Zeile ohne Nachname übersprungen (`SKIP_NO_NAME`-ähnlicher Text „Kein Nachname, Zeile übersprungen“); `value_key("b + c") == value_key("B+C")`; Werte-Zählung; Labels aus LabelMap auf der Zeile; **AHV als Zahl-Zelle** `7561234567897.0` → `"756.1234.5678.97"`; **Geburtsdatum** als Excel-Datum und als Text gleich; NotesExtra „Mitglied Verband: TG“; Zuordnung umgestellt → `values` nur aus neuer Spalte.
- [ ] **Step 2:** → FAIL. **Step 3:** Implementieren. **Step 4:** → PASS.
- [ ] **Step 5:** Commit `feat: Personenliste für den Import vorbereiten (Labels aus Werten)`.

### Task 12: Abgleich mit bestehenden Personen

**Files:**
- Create: `crates/core/src/import/matching.rs`
- Test: `crates/core/tests/import_persons_test.rs`

**Interfaces:**
- Consumes: `duplicates::name_key`, Task 11.
- Produces:
  ```rust
  #[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] #[serde(tag = "kind")]
  pub enum Decision { New, Merge { id: i64 } }
  pub struct Candidate { pub id: i64, pub display_name: String, pub city: Option<String>,
                         pub organisations: Vec<String>, pub birth_date: Option<NaiveDate> }
  pub struct RowMatch { pub line: usize, pub candidates: Vec<Candidate>, pub default: Decision }
  pub fn match_rows(conn: &Connection, plan: &PersonsPlan, today: NaiveDate) -> Result<Vec<RowMatch>>;
  pub fn check_decisions(matches: &[RowMatch], decisions: &BTreeMap<usize, Decision>) -> std::result::Result<(), String>;
  ```
  Nur Zeilen mit ≥ 1 Kandidat erscheinen. Vorgabe: genau ein Kandidat und noch von keiner früheren Zeile als Vorgabe genommen → `Merge`; sonst `New`. `check_decisions`: jede Merge-ID muss Kandidat ihrer Zeile sein und darf nur einmal vorkommen; Fehlertext „Die Adresskartei hat sich seit der Vorschau geändert. Bitte erneut prüfen.“ wenn eine ID kein Kandidat (mehr) ist, „Eine Person kann nur von einer Zeile ergänzt werden.“ bei doppelter ID. Zeilen ohne Eintrag in `decisions` gelten als `New`.

- [ ] **Step 1: Failing tests:** ein Treffer → Merge; zwei Treffer → New mit beiden Kandidaten (mit Ort und Betrieb); zwei Zeilen, ein Treffer → erste Merge, zweite New; Zeile ohne Vorname trifft nur Person ohne Vorname; Umlaut-Schreibweise („Mueller“ = „Müller“) trifft; `check_decisions` beide Fehlertexte.
- [ ] **Step 2–4:** FAIL → implementieren → PASS.
- [ ] **Step 5:** Commit `feat: Import erkennt Personen, die schon in der Adresskartei sind`.

### Task 13: Übernehmen (ergänzen, anlegen, Import-Label und Gruppe)

**Files:**
- Create: `crates/core/src/import/persons_apply.rs`
- Test: `crates/core/tests/import_persons_test.rs`

**Interfaces:**
- Consumes: Tasks 11–12, `persons`, `labels`/`assignments`-Repos, `query::saved_groups`.
- Produces:
  ```rust
  pub struct PersonsSummary { pub created: usize, pub merged: usize, pub label_name: String,
                              pub group_id: i64, pub group_created: bool, pub report: Vec<ReportEntry> }
  pub fn apply_persons(conn: &mut Connection, plan: &PersonsPlan, decisions: &BTreeMap<usize, Decision>,
                       today: NaiveDate) -> Result<PersonsSummary>;
  ```
  Ablauf in einer Transaktion: `match_rows` neu, `check_decisions` (Fehler → `CoreError::Import(text)`), dann pro Zeile anlegen oder ergänzen, Labels zuweisen (bestehende nicht doppelt), Import-Label „Import vom TT.MM.JJJJ“ in Label-Gruppe „Importe“ (anlegen; `applies_to='organisation'` → auf `'both'` erweitern + Hinweis), gespeicherte Gruppe gleichen Namens mit Filter `label_ids=[import_label]` anlegen, falls kein Name gleich (sonst unverändert + Hinweis).
  Ergänzen: leere Felder füllen; abweichende (vereinheitlicht verglichen: Text ohne Gross/Klein und Rand-Leerzeichen, AHV nach `normalize`, Datum als Datum) → Hinweis „{Feld}: in der Liste {neu}, behalten {alt}“; Bemerkungen + `extra_notes`: jede Zeile anhängen, die nicht schon als Teilstring in den Bemerkungen steht.

- [ ] **Step 1: Failing tests:** neu angelegt mit Labels + Import-Label; ergänzt füllt leere Felder, behält abweichende und meldet sie; Bemerkungen zweimal importiert → keine Doppelung; zweiter Import am selben Tag nutzt Label und Gruppe wieder (`group_created == false`); Label-Gruppe „Importe“ nur für Betriebe → wird „both“ + Hinweis; gespeicherte Gruppe mit gleichem Namen bleibt unverändert; Kandidat inzwischen gelöscht → Fehler, Datenbank unverändert (Zählung vor/nach).
- [ ] **Step 2–4:** FAIL → implementieren → PASS.
- [ ] **Step 5:** Commit `feat: Personen-Import ergänzt bestehende Personen und legt eine Import-Gruppe an`.

### Task 14: Commands Personen-Import und Rückgängig

**Files:**
- Create: `crates/app/src/commands/import_persons.rs`
- Modify: `crates/app/src/commands/mod.rs`, `crates/app/src/session.rs` (`write`/`write_mut` vergessen `import_backup`), `crates/app/src/commands/import.rs` (`import_apply` merkt die Sicherung **nach** `write_mut` – Reihenfolge prüfen), Wrapper in `tauri_commands/data.rs` (oder wo `import_apply` liegt), `main.rs`
- Test: `crates/app/tests/import.rs`

**Interfaces:**
- Produces:
  ```rust
  pub struct PersonsPreviewDto { headers: Vec<String>, mapping: Vec<String>, fields: Vec<String>, rows: usize,
      persons: Vec<PreviewPersonRow>, values: Vec<ValueCount>, matches: Vec<RowMatch>,
      skipped: Vec<SkippedDto>, report: Vec<ReportEntryDto>, label_options: Vec<LabelOption> }
  pub struct PersonsSummaryDto { created: usize, merged: usize, label_name: String, group_id: i64,
      group_created: bool, report: Vec<ReportEntryDto>, undo_backup: String }
  pub fn persons_import_preview(s: &Session, path: &Path, mapping: Option<Vec<String>>, labels: LabelMap, today: NaiveDate) -> AppResult<PersonsPreviewDto>;
  pub fn persons_import_apply(s: &mut Session, path: &Path, mapping: Vec<String>, labels: LabelMap,
      decisions: BTreeMap<usize, Decision>, now: DateTime<Local>) -> AppResult<PersonsSummaryDto>;
  ```
  (alle Felder `pub`, `#[serde(rename_all = "camelCase")]`). `label_options`: Labels mit Gruppe für Personen/beide, Anzeige „Gruppe: Label“. Mapping-Keys ausserhalb `persons_mode_fields()` → `MAPPING_MISMATCH`. Apply: Sicherung wie `import_apply`, dann `write_mut(apply_persons)`, dann `remember_import_backup`.

- [ ] **Step 1: Failing tests:** Vorschau liefert Matches und Werte; Apply in nicht leere Datei klappt; `import_undo` danach stellt Stand vor Import her; **nach einer anderen schreibenden Aktion** (z.B. Person ändern) liefert `import_undo` `UNDO_INVALID`; nur lesende Session → Sperr-Meldung; bestehender Leer-Datei-Import und sein Rückgängig weiter grün.
- [ ] **Step 2–4:** FAIL → implementieren → PASS.
- [ ] **Step 5:** Commit `feat: Personen zu einer bestehenden Datei importieren, mit Rückgängig`.

### Task 15: Import-Seite: Betriebsart, Labels aus Werten, Abgleich

**Files:**
- Create: `ui/src/lib/importPersons.ts`, `ui/src/lib/importPersons.test.ts`, `ui/src/pages/settings/ImportPersons.svelte`, `ui/src/components/ValueLabelTable.svelte`, `ui/src/components/MatchTable.svelte`
- Modify: `ui/src/pages/settings/ImportWizard.svelte` (Betriebsart-Wahl oben; Modus „Neue Datei füllen“ unverändert), `ui/src/lib/api.ts`, `ui/src/lib/types.ts`
- Test: `ui/src/pages/settings/ImportPersons.test.ts` (neu)

**Interfaces:**
- Consumes: Task 14.
- Produces (TS, rein):
  - `defaultLabelMap(values: ValueCount[], options: LabelOption[]): Record<string, number[]>` — Wert, der (ohne Gross/Klein) genau wie ein Label heisst, ist vorbelegt; sonst leer.
  - `initialDecisions(matches: RowMatch[]): Record<number, Decision>` aus `default`.
  - `takenTargets(decisions, exceptLine: number): Set<number>` — IDs, die eine andere Zeile gewählt hat (in der Auswahl gesperrt).
  - `setAll(matches, kind: 'merge' | 'new'): Record<number, Decision>` — „Alle zusammenführen“ wählt pro Zeile den ersten freien Kandidaten, bei mehreren Kandidaten bleibt `New`.
  - `summaryText(s: PersonsSummaryDto): string` → „82 Personen: 73 neu angelegt, 9 zusammengeführt. Gruppe ‚Import vom 10.12.2026‘ angelegt.“ (bei `groupCreated == false`: „… Gruppe ‚…‘ ergänzt.“; Einzahl „1 Person: …“).

- [ ] **Step 1: Failing tests** für alle fünf Funktionen (inkl. Einzahl, gesperrte Ziele, Alle zusammenführen bei Konflikt).
- [ ] **Step 2:** → FAIL. **Step 3:** Funktionen implementieren → PASS.
- [ ] **Step 4: Failing Komponententests:** Datei nicht leer → „Personen hinzufügen“ vorgewählt, „Neue Datei füllen“ gesperrt; Wert→Label-Tabelle erscheint bei Zuordnung „Labels aus Werten“ und lädt die Vorschau mit der Tabelle neu; Abgleich „3. Abgleich – N Personen sind schon in der Adresskartei“ mit Auswahl pro Zeile; „Übernehmen“ sendet Entscheide; nach Erfolg Zusammenfassung + Knopf **Gruppe öffnen** (navigiert zur Gruppe `groupId`) + **Rückgängig** mit Rückfrage „Import rückgängig machen? Die Adresskartei wird auf den Stand vor dem Import zurückgesetzt.“; `readOnly` sperrt Übernehmen.
- [ ] **Step 5:** Implementieren (Label-Auswahl mit vorhandener `MultiSelect`) → alle UI-Prüfungen PASS.
- [ ] **Step 6:** Commit `feat: Import-Seite: Personen hinzufügen mit Abgleich und Labels aus Werten`.

### Task 16: Testliste, Handbuch, Bildschirmfoto

**Files:**
- Modify: `crates/core/examples/musterliste.rs` (zusätzlich `testdaten/expertenliste.xlsx`: Spalten wie im Design, ~12 fiktive Zeilen, 3 Namen aus `beispieldaten.rs`, Werte B / C / B+C, AHV-Nummern mit **ungültiger** Prüfziffer, damit sie nicht echt wirken), `docs/handbuch/17-*.md` (Abschnitt „Personen hinzufügen“), `e2e/specs/90-bildschirmfotos.e2e.mjs` (Motiv „Abgleich“), `docs/handbuch/bilder/` erst nach Workflow-Lauf
- [ ] **Step 1:** `pnpm testdaten` erzeugt die Datei; manuell im Programm (`pnpm tauri dev`, Datei aus `beispieldaten`) durchspielen: Vorschau, Abgleich, Übernehmen, Gruppe öffnen, Rückgängig. Ergebnis mit Bildschirmfoto belegen.
- [ ] **Step 2:** Handbuch schreiben; `node --test 'scripts/*.test.mjs'` → PASS (neues Bild erst referenzieren, wenn es existiert).
- [ ] **Step 3:** Commit `docs: Handbuch: Personen hinzufügen; Testliste der Experten`.

### Task 17: Abschluss

- [ ] **Step 1:** Alle Prüfbefehle aus „Global Constraints“ → grün; Ausgabe festhalten.
- [ ] **Step 2:** `rg -n "ahv" crates/app/src/commands/diagnose crates/app/src/commands/logfile.rs crates/app/src/commands/diagnostics.rs` → keine Treffer, die Personendaten ausgeben.
- [ ] **Step 3:** Review der ganzen Arbeit (superpowers:requesting-code-review), Befunde beheben.
- [ ] **Step 4:** Reto fragen: Push, Bildschirmfoto-Workflow, Merge, Release 0.11.0.
