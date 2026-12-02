# Mehrere Mails, Empfänger pro Gruppe, doppelte Personen – Umsetzungsplan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Betriebe erhalten mehrere Mails mit freier Bezeichnung, Gruppen merken sich pro Betrieb den Empfänger, und gleichnamige Personen lassen sich nach Rückfrage zusammenführen.

**Architecture:** Neue Tabellen per Migration `0004`; Logik in neuen Kern-Modulen `repo::org_emails`, `query::recipients`, `repo::duplicates`, ohne Tauri getestet. `crates/app` bekommt dünne Befehle auf `Session`, die Oberfläche neue Bausteine `EmailEditor`, `RecipientsDialog`, `MergeDialog` und den Einstellungs-Tab „Doppelte Personen“. Die Hauptmail bleibt in `organisations.email`, damit bestehende Filter, Suche und Exporte unverändert weiterlaufen.

**Tech Stack:** Rust (rusqlite), Tauri 2, Svelte 5 Runes, Vitest + testing-library, WebdriverIO (Bildschirmfotos).

**Spec:** `docs/superpowers/specs/2026-12-02-mails-gruppen-personen-design.md`

Branch: `feat/rueckmeldungen-0-8` (bestehend, nicht gemergt). Alles kommt in Version 0.8.0.

## Global Constraints

- Alle Texte für Nutzer deutsch, Schweizer Schreibweise („ss“, nie „ß“), neutrales Maskulinum, keine Genderformen.
- Repo ist öffentlich: nur erkennbar fiktive Beispieldaten (`.test`-Domains), `docs/documentation/` nie anfassen.
- Schreiben nur über `Session::write`/`write_mut`; Mehrschritt-Änderungen in einer Transaktion.
- TDD: zuerst ein fehlschlagender Test. `ui/src/lib` bleibt über 80 % Abdeckung.
- Commits `<type>: <Beschreibung>`; `feat`/`fix` deutsch aus Nutzersicht; Ende `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Tauri-Argumente aus JS in camelCase.
- Bestehende Dateien werden nur durch die Migration (neue, leere Tabellen/Spalte) oder einen Klick des Benutzers verändert.
- Knopf- und Menünamen im Handbuch wörtlich wie im Programm, fett.
- Prüfungen vor „fertig“: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm --dir ui exec vitest run`, `pnpm --dir ui check`, `node --test 'scripts/*.test.mjs'`, `cargo fmt --check`.

## Review Focus

1. **Gewählte Möglichkeit fällt weg** (Mail gelöscht, Verknüpfung beendet, Person zusammengeführt/gelöscht): Betrieb gilt als offen, es wird die Hauptmail verwendet, kein Fehler. → Tests in Task 4 und 5.
2. **Betrieb ohne jede Mail, aber mit Personen:** Möglichkeiten sind nur Personen; ohne Wahl bleibt die Mail leer (Zeile erscheint unter „ohne Mail“). → Task 4.
3. **Doppelte Mail** (gleiche Adresse als Hauptmail und weitere, andere Gross-/Kleinschreibung): wird abgelehnt mit verständlicher Meldung; in Listen nur einmal. → Task 1, Task 4.
4. **Zusammenführen bei gemeinsamen Beziehungen** (beide im selben Team, gleicher Betrieb mit gleicher Funktion, gleiches Label): kein UNIQUE-Fehler, Doppeltes nur einmal. → Task 5.
5. **Bemerkungen mit gemischten Zeilen** („Weitere Mail: a, b“ neben anderem Text, auch „Zeile 7: Mail x“): nur die Mail-Zeilen verschwinden, der Rest bleibt wörtlich. → Task 3.

---

### Task 1: Migration und weitere Mails im Datenkern

**Files:**
- Create: `crates/core/src/db/0004_mails_groups_duplicates.sql`
- Modify: `crates/core/src/db/mod.rs` (MIGRATIONS)
- Create: `crates/core/src/repo/org_emails.rs`; Modify: `crates/core/src/repo/mod.rs`
- Modify: `crates/core/src/repo/organisations.rs` (Feld `email_label`, `search_text` mit allen Mails)
- Test: `crates/core/tests/org_emails_test.rs`, bestehende `organisations_test.rs`, `db_test.rs`

**Interfaces:**
- Produces:
  - SQL: `ALTER TABLE organisations ADD COLUMN email_label TEXT;`
    `organisation_emails(id INTEGER PK, organisation_id INTEGER NOT NULL REFERENCES organisations(id) ON DELETE CASCADE, address TEXT NOT NULL, label TEXT, sort INTEGER NOT NULL DEFAULT 0)`;
    `group_recipients(id INTEGER PK, group_id INTEGER NOT NULL REFERENCES saved_groups(id) ON DELETE CASCADE, organisation_id INTEGER NOT NULL REFERENCES organisations(id) ON DELETE CASCADE, email_id INTEGER REFERENCES organisation_emails(id) ON DELETE CASCADE, person_id INTEGER REFERENCES persons(id) ON DELETE CASCADE, CHECK (email_id IS NULL OR person_id IS NULL), UNIQUE(group_id, organisation_id))` (beide NULL = Hauptmail);
    `not_duplicates(person_a INTEGER NOT NULL REFERENCES persons(id) ON DELETE CASCADE, person_b INTEGER NOT NULL REFERENCES persons(id) ON DELETE CASCADE, CHECK (person_a < person_b), PRIMARY KEY(person_a, person_b))`.
  - `OrganisationInput.email_label: Option<String>`, `Organisation.email_label: Option<String>`.
  - `pub struct OrgEmail { id: i64, organisation_id: i64, address: String, label: Option<String>, sort: i64 }` (Serialize/Deserialize).
  - `org_emails::list(conn, org_id) -> Result<Vec<OrgEmail>>` (nach `sort`, dann `id`)
  - `org_emails::add(conn, org_id, address: &str, label: Option<&str>) -> Result<OrgEmail>`
  - `org_emails::update(conn, id, address: &str, label: Option<&str>) -> Result<OrgEmail>`
  - `org_emails::remove(conn, id) -> Result<()>`
  - `org_emails::make_main(conn, id) -> Result<()>` (tauscht Adresse+Bezeichnung mit der Hauptmail; ist die Hauptmail leer, wird die weitere einfach zur Hauptmail und entfernt)
  - `org_emails::labels(conn) -> Result<Vec<String>>` (alle verwendeten Bezeichnungen, ohne Duplikate, sortiert ohne Gross/Klein)
  - `org_emails::all_addresses(conn, org_id) -> Result<Vec<String>>` (Hauptmail zuerst, dann weitere)
  - `organisations::refresh_search_text(conn, id) -> Result<()>`

- [ ] **Step 1: Failing tests** in `org_emails_test.rs`:
  - `add_lists_in_order_with_label`: zwei Mails hinzufügen → `list` liefert beide mit Bezeichnung in Reihenfolge.
  - `add_rejects_without_at`: `"keine-mail"` → `CoreError::Validation` mit Text „Bitte eine gültige Mailadresse eingeben.“
  - `add_rejects_duplicate_ignoring_case`: Hauptmail `info@beck.test`, `add("INFO@beck.test")` → Fehler „Diese Mail ist beim Betrieb bereits erfasst.“
  - `make_main_swaps_address_and_label`: danach `organisations::get(..).email == "laden@…"`, `email_label == Some("Laden")`, alte Hauptmail steht mit alter Bezeichnung in `list`.
  - `search_finds_extra_mail`: `filter::search` mit Text `buchhaltung` findet den Betrieb.
  - `labels_are_distinct_sorted`: Bezeichnungen „Rechnung“, „laden“, „Rechnung“ (auch `email_label`) → `["laden", "Rechnung"]`.
  - `deleting_org_removes_mails` (ON DELETE CASCADE).
  - In `db_test.rs`: Schema-Version ist 4.
- [ ] **Step 2:** `cargo test -p verwaltung_core --test org_emails_test` → FAIL (Modul fehlt).
- [ ] **Step 3:** Migration, Modul, `email_label` in COLUMNS/create/update/from_row, `search_text` erweitert um alle weiteren Mails (`refresh_search_text` nach jeder Änderung in `org_emails` und am Ende von `create`/`update`). Validierung in `org_emails` nutzt dieselbe Fehlerart wie `require_name`. Die Existenzprüfung des Betriebs gibt `NotFound("Betrieb")`.
- [ ] **Step 4:** `cargo test -p verwaltung_core` → PASS (bestehende Tests, die `OrganisationInput { .. }` vollständig aufbauen, um `email_label: None` ergänzen bzw. `..Default::default()`).
- [ ] **Step 5:** Commit `feat: Betriebe können mehrere Mails mit eigener Bezeichnung haben (Datenkern)`.

### Task 2: Weitere Mails in Liste und Export

**Files:**
- Modify: `crates/core/src/query/filter.rs` (`ContactRow.other_emails`), `crates/core/src/export.rs`, `crates/core/src/export_full.rs`
- Test: `crates/core/tests/filter_test.rs`, `export_test.rs`, `export_full_test.rs`

**Interfaces:**
- Consumes: `org_emails::all_addresses`.
- Produces: `ContactRow.other_emails: Vec<String>` (`#[serde(default)]`): beim Betrieb alle Mails ausser der in `email` gezeigten; bei Personen leer.

- [ ] **Step 1: Failing tests:**
  - `filter_test::organisation_row_has_other_emails`: Hauptmail + 2 weitere → `email` = Hauptmail, `other_emails` = die zwei.
  - `export_test::contact_table_has_weitere_mails_after_mail`: Kopfzeile enthält `"Weitere Mails"` direkt nach `"Mail"`, Zelle = `"a@x.test; b@x.test"`.
  - `export_full_test::full_export_contains_extra_mails`: Tabelle „Betriebe“ hat Spalte „Weitere Mails“ mit „Adresse (Bezeichnung)“, durch „; “ getrennt, Hauptmail-Bezeichnung in Spalte „Mail-Bezeichnung“ nach „Mail“.
- [ ] **Step 2:** Tests laufen → FAIL.
- [ ] **Step 3:** Umsetzen (Gesamtexport per SQL-Unterabfrage `group_concat`, Reihenfolge nach `sort, id`).
- [ ] **Step 4:** `cargo test -p verwaltung_core` → PASS.
- [ ] **Step 5:** Commit `feat: Export enthält die weiteren Mails eines Betriebs`.

### Task 3: Import und Übernahme aus den Bemerkungen

**Files:**
- Modify: `crates/core/src/import/plan.rs`, `crates/core/src/import/apply.rs`
- Modify: `crates/core/src/repo/org_emails.rs` (Übernahme aus Bemerkungen)
- Test: `crates/core/tests/import_new_list_test.rs`, `crates/core/tests/org_emails_test.rs`

**Interfaces:**
- Produces:
  - `RowData.more_emails: Vec<String>`; `PlannedOrganisation.extra_emails: Vec<String>`.
  - Regeln: Zeile wird Betrieb → weitere Mails in `extra_emails`. Weitere Zeile ohne Person mit abweichender Mail → Mail (und deren weitere) in `extra_emails` statt „Zeile N: Mail …“ in den Bemerkungen (ohne Duplikate, Gross/Klein egal). Weitere Zeile mit Person und Einzelmitglied → wie bisher „Weitere Mail: …“ in die Bemerkungen der Person.
  - Hinweistext neu: „Mehrere Mailadressen: erste als Hauptmail, weitere beim Betrieb erfasst“ (bei Personen bleibt der bisherige Text).
  - `org_emails::notes_candidates(conn) -> Result<usize>` (Anzahl Betriebe mit übernehmbaren Zeilen)
  - `org_emails::move_from_notes(conn) -> Result<usize>` (Anzahl übernommener Mails). Erkennt ganze Zeilen `Weitere Mail: a, b` und `Zeile <n>: Mail <adresse>`; entfernt nur diese Zeilen, leere Bemerkungen werden `NULL`; ungültige/doppelte Adressen bleiben als Zeile stehen.

- [ ] **Step 1: Failing tests:**
  - `import_new_list_test`: bestehender Fall „zwei Mails in einer Zelle“ erwartet jetzt Hauptmail + `org_emails::list` mit der zweiten Mail und **keine** „Weitere Mail“ in den Bemerkungen; Hinweis enthält „Mehrere Mailadressen“.
  - `merged_row_with_other_mail_goes_to_list`: zwei Zeilen gleicher Betrieb ohne Person, verschiedene Mails → zweite Mail in der Liste, Bemerkungen ohne „Zeile …: Mail“.
  - `individual_keeps_notes_for_more_mails`: Einzelmitglied mit zwei Mails → Bemerkung „Weitere Mail: …“ wie bisher.
  - `org_emails_test::move_from_notes_moves_only_mail_lines`: Bemerkungen `"Lehrbetrieb\nWeitere Mail: a@x.test, b@x.test\nZeile 7: Mail c@x.test"` → 3 Mails in der Liste, Bemerkungen `"Lehrbetrieb"`; `notes_candidates` vorher 1, nachher 0.
  - `move_from_notes_keeps_duplicates_as_text`: Zeile mit der Hauptmail bleibt stehen, Rückgabe 0.
- [ ] **Step 2:** → FAIL.
- [ ] **Step 3:** Umsetzen; `apply::import_organisation` ruft nach `create` für jede `extra_emails` `org_emails::add` (Fehler „bereits erfasst“ überspringen).
- [ ] **Step 4:** `cargo test -p verwaltung_core` und `MV_MUSTERDATEI=testdaten/Test-0.8.csv cargo test -p verwaltung_app --test import musterdatei -- --ignored --nocapture` → PASS, Ausgabe zeigt „Mehrere Mailadressen“ bei Beck am Bach.
- [ ] **Step 5:** Commit `feat: Import übernimmt alle Mails eines Betriebs; weitere Mails lassen sich aus den Bemerkungen übernehmen`.

### Task 4: Empfänger pro Gruppe im Datenkern

**Files:**
- Modify: `crates/core/src/query/filter.rs` (`Filter.group_id`, Anwenden der Wahl in `search`)
- Modify: `crates/core/src/query/saved_groups.rs` (`group_id` nie speichern)
- Create: `crates/core/src/query/recipients.rs`; Modify: `crates/core/src/query/mod.rs`
- Test: `crates/core/tests/recipients_test.rs`, `saved_groups_test.rs`

**Interfaces:**
- Produces:
  - `Filter.group_id: Option<i64>` (`#[serde(default)]`). `saved_groups::save` speichert mit `group_id: None`; `load` liefert `group_id: None`.
  - `#[serde(tag = "kind")] pub enum RecipientChoice { Main, Email { id: i64 }, Person { id: i64 } }`
  - `pub struct RecipientOption { choice: RecipientChoice, email: String, label: String, main: bool }` – `label` z.B. „buchhaltung@x.test – Rechnung“ bzw. „Hans Müller – Inhaber – hans@x.test“ bzw. „info@x.test (Hauptmail)“.
  - `pub struct OrgRecipients { organisation_id: i64, name: String, options: Vec<RecipientOption>, chosen: Option<RecipientChoice> }` – `chosen` nur, wenn gespeichert und noch gültig.
  - `#[serde(tag = "kind")] pub enum ChoiceInput { Main, Email { id: i64 }, Person { id: i64 }, New { address: String, label: Option<String> } }`
  - `recipients::options(conn, org_id, today) -> Result<Vec<RecipientOption>>`: Hauptmail (falls vorhanden), weitere Mails, aktuell verknüpfte Personen mit eigener Mail (Funktion aus der Verknüpfung).
  - `recipients::for_group(conn, group_id, today) -> Result<Vec<OrgRecipients>>`: alle Betriebe der Gruppe mit mehr als einer Möglichkeit; offene zuerst, dann nach Name.
  - `recipients::open_count(conn, group_id, today) -> Result<usize>`
  - `recipients::set(conn, group_id, choices: &[(i64, ChoiceInput)]) -> Result<()>` (ersetzt pro Betrieb; `New` legt per `org_emails::add` an und speichert `Email`)
  - `recipients::copy(conn, from_group, to_group) -> Result<()>`
  - `recipients::resolve(conn, group_id, rows: &mut [ContactRow], today) -> Result<usize>` (setzt `email`/`other_emails` der Betriebszeilen gemäss Wahl, gibt Anzahl offener Betriebe zurück); `filter::search` ruft es auf, wenn `group_id` gesetzt ist.

- [ ] **Step 1: Failing tests** in `recipients_test.rs` (Betrieb „Beck am Bach“ mit Hauptmail, weiterer Mail „Rechnung“, Person Hans Müller mit Mail; Gruppe über Text-Filter):
  - `single_option_is_not_listed`: Betrieb mit nur Hauptmail erscheint nicht in `for_group`, `open_count` 0.
  - `multi_option_is_open_until_chosen`: `open_count` 1, `chosen` None; nach `set(Email)` → 0, `chosen == Email`.
  - `search_with_group_uses_chosen_mail`: `search` mit `group_id` → Zeile hat Rechnungsmail in `email`, Hauptmail in `other_emails`.
  - `person_choice_uses_person_mail`.
  - `new_mail_is_added_to_organisation`: `ChoiceInput::New` → `org_emails::list` enthält sie, Gruppe nutzt sie.
  - `removed_mail_makes_choice_open`: gewählte weitere Mail entfernen → `open_count` 1, `search` zeigt Hauptmail.
  - `ended_affiliation_makes_choice_open`: Verknüpfung mit `valid_to` gestern → offen.
  - `org_without_mail_only_persons`: zwei Personen, keine Betriebsmail, ohne Wahl → `email` None.
  - `copy_takes_choices`; `deleting_group_removes_choices`.
  - `saved_groups_test::group_id_is_not_stored`.
- [ ] **Step 2:** → FAIL.
- [ ] **Step 3:** Umsetzen.
- [ ] **Step 4:** `cargo test -p verwaltung_core` → PASS.
- [ ] **Step 5:** Commit `feat: Gruppen merken sich pro Betrieb, welche Mail oder Person die Post erhält (Datenkern)`.

### Task 5: Doppelte Personen im Datenkern

**Files:**
- Create: `crates/core/src/repo/duplicates.rs`; Modify: `crates/core/src/repo/mod.rs`
- Test: `crates/core/tests/duplicates_test.rs`

**Interfaces:**
- Produces:
  - `duplicates::name_key(first: Option<&str>, last: &str) -> String`: klein, getrimmt, Leerzeichen zusammengefasst, `ä/ae ö/oe ü/ue` gleichgesetzt (auf `ae/oe/ue` abbilden), `é è ê → e`, `à â → a`.
  - `pub struct DuplicateEntry { id: i64, display_name: String, organisations: Vec<String>, city: Option<String> }`
  - `duplicates::find(conn, today) -> Result<Vec<Vec<DuplicateEntry>>>`: Gruppen ab 2 Personen; eine Gruppe erscheint nur, wenn mindestens ein Paar darin nicht als „Keine Doppelung“ markiert ist. Sortiert nach Name.
  - `duplicates::for_person(conn, id, today) -> Result<Vec<DuplicateEntry>>` (andere Personen gleichen Namens, nicht ausgeschlossen)
  - `duplicates::dismiss(conn, a, b) -> Result<()>` (speichert `min, max`; doppelt ist kein Fehler)
  - `duplicates::merge(conn, keep: i64, remove: i64, input: &PersonInput) -> Result<Person>`: setzt `keep` auf `input`; verschiebt Verknüpfungen (identische Betrieb+Funktion+Daten nur einmal), Mitgliedschaften, Labels (gleiches Label nur einmal), Teams (gleiches Team nur einmal, Rolle von `keep` gilt, sonst die von `remove`), `group_recipients.person_id`; löscht `remove`. Fehler bei `keep == remove`: „Eine Person kann nicht mit sich selbst zusammengeführt werden.“ Der Aufrufer sorgt für die Transaktion.

- [ ] **Step 1: Failing tests:**
  - `name_key_ignores_case_space_umlaut`: `("Hans", "Müller")`, `(" hans ", "MUELLER")` gleich; `("Hanna", "Müller-Beck")` anders.
  - `find_groups_same_name`; `dismissed_pair_is_hidden`; `three_with_one_dismissed_pair_still_listed`.
  - `merge_moves_everything`: Person B hat Verknüpfung zu Brotkorb, Label, Team, Mitgliedschaft, Gruppen-Wahl → alles bei A, B gelöscht.
  - `merge_dedupes_shared_relations`: beide im selben Team, gleiches Label, gleicher Betrieb mit gleicher Funktion → je genau ein Eintrag, kein Fehler.
  - `merge_applies_chosen_values`: Mobile aus B, Mail aus A gemäss `input`.
  - `merge_rejects_same_person`.
- [ ] **Step 2:** → FAIL.
- [ ] **Step 3:** Umsetzen.
- [ ] **Step 4:** `cargo test -p verwaltung_core` → PASS.
- [ ] **Step 5:** Commit `feat: gleichnamige Personen finden und zusammenführen (Datenkern)`.

### Task 6: Befehle im Programm (crates/app)

**Files:**
- Modify: `crates/app/src/commands/addresses.rs` (Gruppen, Suche), `crates/app/src/commands/entities/detail.rs` (`OrganisationDetail.emails`), `crates/app/src/commands/entities/write.rs` (Mails), `crates/app/src/commands/import.rs` (`same_name_persons`, Übernahme)
- Create: `crates/app/src/commands/duplicates.rs`; Modify: `crates/app/src/commands/mod.rs`
- Modify: `crates/app/src/tauri_commands/{data,entities}.rs`, `crates/app/src/main.rs` (registrieren)
- Test: `crates/app/tests/addresses.rs`, `entities_write.rs`, `import.rs`, Create `crates/app/tests/duplicates.rs`

**Interfaces:**
- Produces (Session-Funktionen; Tauri-Wrapper gleichen Namens):
  - `add_org_email(s, organisation_id, address, label) -> OrgEmail`, `update_org_email(s, id, address, label) -> OrgEmail`, `remove_org_email(s, id)`, `make_main_email(s, id)`, `email_labels(s) -> Vec<String>`
  - `OrganisationDetail.emails: Vec<OrgEmail>`
  - `GroupDto { id, name, open: usize }`; `SearchResult.open_recipients: usize` (camelCase `openRecipients`, 0 ohne `group_id`)
  - `load_group(s, id) -> Filter` mit `group_id = Some(id)`
  - `save_group(s, name, filter) -> i64`: kopiert die Wahl, wenn `filter.group_id` gesetzt ist
  - `group_recipients(s, group_id, today) -> Vec<OrgRecipients>`, `set_group_recipients(s, group_id, choices: Vec<ChoiceEntry { organisation_id, choice: ChoiceInput }>)` (Transaktion)
  - `list_duplicates(s, today)`, `person_duplicates(s, id, today)`, `dismiss_duplicate(s, a, b)`, `merge_persons(s, keep, remove, input, now) -> Person`: zuerst `s.writable()?.backup_now(now)`, dann Zusammenführen in einer Transaktion.
  - `ImportSummaryDto.same_name_persons: usize` (camelCase `sameNamePersons`) = Anzahl Personen in `duplicates::find` nach dem Import.
  - `mail_notes_candidates(s) -> usize`, `move_mails_from_notes(s) -> usize`
- [ ] **Step 1: Failing tests** (je ein Test pro Befehl, über `common`-Hilfen wie in den bestehenden Tests): u.a. `merge_persons_creates_backup_first` (Sicherungsordner hat danach eine Datei mehr), `read_only_session_cannot_merge` (Fehler wie bei anderen Schreibbefehlen), `load_group_sets_group_id`, `save_group_from_group_copies_choices`, `search_result_counts_open_recipients`, `import_reports_same_name_persons`.
- [ ] **Step 2:** `cargo test -p verwaltung_app` → FAIL.
- [ ] **Step 3:** Umsetzen, Tauri-Wrapper und Registrierung in `main.rs`.
- [ ] **Step 4:** `cargo test -p verwaltung_app && cargo clippy --workspace --all-targets -- -D warnings` → PASS.
- [ ] **Step 5:** Commit `chore: Befehle für Mails, Gruppen-Empfänger und doppelte Personen`.

### Task 7: Oberfläche – Mails beim Betrieb

**Files:**
- Modify: `ui/src/lib/types.ts`, `ui/src/lib/api.ts`
- Create: `ui/src/components/EmailEditor.svelte`, Test `EmailEditor.test.ts`
- Modify: `ui/src/components/OrganisationFields.svelte` (Feld „Bezeichnung“ neben „Mail“, `id="org-email-label"`, `<datalist>` mit `email_labels`), `ui/src/pages/OrganisationDetail.svelte` (EmailEditor unter dem Formular, nur bei bestehendem Betrieb)
- Modify: Fixtures mit `ContactRow` (`other_emails: []`) in bestehenden Tests

**Interfaces:**
- Consumes: Task 6 (`addOrgEmail`, `updateOrgEmail`, `removeOrgEmail`, `makeMainEmail`, `emailLabels`).
- Produces: `EmailEditor` Props `{ organisationId: number; emails: OrgEmail[]; labels: string[] }`; Knöpfe **+ Weitere Mail**, **Als Hauptmail**, **Entfernen** (Rückfrage „Mail „x“ entfernen?“), Bezeichnung speichert beim Verlassen des Feldes; gesperrt bei `readOnly`.

- [ ] **Step 1: Failing tests** `EmailEditor.test.ts`: listet Mails mit Bezeichnung; **+ Weitere Mail** → Eingabe + **Hinzufügen** ruft `addOrgEmail(id, address, label)`; **Als Hauptmail** ruft `makeMainEmail`; bei `readOnly` keine Knöpfe; Fehlermeldung aus dem Kern wird angezeigt.
- [ ] **Step 2:** `pnpm --dir ui exec vitest run src/components/EmailEditor.test.ts` → FAIL.
- [ ] **Step 3:** Umsetzen (Schreiben über `runWrite`, danach Detail neu laden wie bei `AffiliationEditor`).
- [ ] **Step 4:** `pnpm --dir ui exec vitest run && pnpm --dir ui check` → PASS.
- [ ] **Step 5:** Commit `feat: weitere Mails mit Bezeichnung beim Betrieb erfassen`.

### Task 8: Oberfläche – Empfänger festlegen

**Files:**
- Create: `ui/src/lib/recipients.ts` (+ Test), `ui/src/components/RecipientsDialog.svelte` (+ Test)
- Modify: `ui/src/pages/Groups.svelte` (+ Test), `ui/src/pages/Addresses.svelte` (+ Test `Addresses.recipients.test.ts`), `ui/src/lib/filters.ts` (`emptyFilter` mit `group_id: null`, `activeFilterCount` zählt `group_id` nicht)

**Interfaces:**
- Consumes: `groupRecipients`, `setGroupRecipients`, `GroupDto.open`, `SearchResult.openRecipients`.
- Produces:
  - `recipients.ts`: `initialSelection(list: OrgRecipients[]): Record<number, ChoiceInput>` (gespeicherte Wahl, sonst Hauptmail, sonst erste Möglichkeit), `choicesToSave(selection, list): ChoiceEntry[]` (nur geänderte oder offene; `New` nur mit gültiger Adresse), `openHint(n): string` → „1 Betrieb ohne festgelegten Empfänger – Hauptmail wird verwendet“ / „3 Betriebe …“.
  - `RecipientsDialog` Props `{ groupId: number; groupName: string; onclose: () => void }`; Titel „Empfänger festlegen – Gruppe „X““, Text „N Betriebe haben mehrere Mails oder Personen. Wer soll die Mails dieser Gruppe erhalten?“, Radio pro Möglichkeit, Option **Andere Mail:** mit Feldern Mail und Bezeichnung, Knöpfe **Später** und **Übernehmen**.
  - Groups: Knopf **Empfänger…** pro Gruppe, Hinweis „N offen“ wenn `open > 0`.
  - Addresses: nach **Als Gruppe speichern** → `groupRecipients(newId)`; nicht leer → Dialog. Mit `filter.group_id` und `openRecipients > 0` → Hinweisleiste `openHint` mit **Festlegen…**. **Zurücksetzen** entfernt `group_id`.

- [ ] **Step 1: Failing tests:** `recipients.test.ts` (alle drei Funktionen inkl. Einzahl/Mehrzahl); `RecipientsDialog.test.ts` (zeigt Möglichkeiten, Auswahl + **Übernehmen** ruft `setGroupRecipients` mit `{ organisationId, choice }`, **Später** schliesst ohne Aufruf, **Andere Mail** sendet `New`); `Groups.test.ts` („2 offen“, **Empfänger…** öffnet Dialog); `Addresses.recipients.test.ts` (Hinweis bei `openRecipients: 3`, Dialog nach Speichern).
- [ ] **Step 2:** → FAIL.
- [ ] **Step 3:** Umsetzen.
- [ ] **Step 4:** `pnpm --dir ui exec vitest run && pnpm --dir ui check` → PASS.
- [ ] **Step 5:** Commit `feat: beim Speichern einer Gruppe festlegen, wer bei Betrieben mit mehreren Mails die Post erhält`.

### Task 9: Oberfläche – Doppelte Personen und Übernahme aus Bemerkungen

**Files:**
- Modify: `ui/src/lib/router.ts` (`SettingsTab` + `'duplicates'`), `ui/src/pages/Settings.svelte` (Tab „Doppelte Personen“), `ui/src/lib/handbook.ts` (`duplicates: '12b-doppelte-personen'`)
- Create: `ui/src/lib/merge.ts` (+ Test), `ui/src/components/MergeDialog.svelte` (+ Test), `ui/src/pages/settings/Duplicates.svelte` (+ Test)
- Modify: `ui/src/pages/PersonDetail.svelte` (Hinweis), `ui/src/pages/settings/ImportWizard.svelte` bzw. Import-Tab (Knopf), `ui/src/pages/settings/ImportReport.svelte` (Hinweis gleichnamige Personen)

**Interfaces:**
- Consumes: `listDuplicates`, `personDuplicates`, `dismissDuplicate`, `mergePersons`, `personDetail`, `mailNotesCandidates`, `moveMailsFromNotes`.
- Produces:
  - `merge.ts`: `differingFields(a: Person, b: Person): FieldDiff[]` (Felder Anrede, Vorname, Nachname, Adresse, PLZ, Ort, Telefon, Mobile, Mail, Entschädigung; nur unterschiedliche; `preferred` = 'a' wenn a ausgefüllt, sonst 'b'), `mergedInput(a, b, picks): PersonInput` (Bemerkungen: beide, durch Leerzeile getrennt, ohne doppelte gleiche Texte).
  - `MergeDialog` Props `{ keep: number; remove: number; onclose }`: Spalten wie in der Skizze, Text „Vorher wird eine Sicherung erstellt.“, Knöpfe **Abbrechen**, **Zusammenführen**; nach Erfolg Navigation zur verbleibenden Person.
  - `Duplicates.svelte`: Liste der Gruppen; pro Paar **Zusammenführen…** und **Keine Doppelung**; leer: „Keine gleichnamigen Personen gefunden.“
  - PersonDetail: „Es gibt 1 weitere Person mit gleichem Namen: Hans Müller (Brotkorb Probe).“ bzw. „Es gibt 2 weitere Personen …“ + **Zusammenführen…** (bei mehreren: Auswahl).
  - Import-Tab: **Weitere Mails aus Bemerkungen übernehmen** nur sichtbar bei `mailNotesCandidates() > 0`; Rückfrage „Bei N Betrieben stehen weitere Mails in den Bemerkungen. In die Mailliste übernehmen?“; Meldung „N Mails übernommen.“
  - ImportReport: bei `sameNamePersons > 0` „N gleichnamige Personen gefunden – prüfen unter Einstellungen › Doppelte Personen.“

- [ ] **Step 1: Failing tests** für `merge.ts`, `MergeDialog`, `Duplicates`, PersonDetail-Hinweis, Import-Knopf, ImportReport-Hinweis, `handbook.test.ts` (jeder Tab hat Kapitel).
- [ ] **Step 2:** → FAIL.
- [ ] **Step 3:** Umsetzen.
- [ ] **Step 4:** `pnpm --dir ui exec vitest run && pnpm --dir ui check` → PASS.
- [ ] **Step 5:** Commit `feat: doppelte Personen anzeigen und nach Rückfrage zusammenführen` und `feat: weitere Mails aus den Bemerkungen in die Mailliste übernehmen`.

### Task 10: Handbuch, Testdaten, Bildschirmfotos

**Files:**
- Modify: `docs/handbuch/11-betrieb.md`, `12-person.md`, `13-gruppen.md`, `07-versand.md`, `17-excel-import.md`, `10-adressen.md`; Create `docs/handbuch/12b-doppelte-personen.md`; Modify `docs/handbuch/inhalt.json`
- Modify: `crates/core/examples/beispieldaten.rs` (ein Betrieb mit zwei weiteren Mails und Bezeichnung, eine Gruppe mit offenem Empfänger, ein gleichnamiges Personenpaar – alles fiktiv)
- Modify: `e2e/specs/90-bildschirmfotos.e2e.mjs` (Motive: Betrieb mit Mailliste, Empfänger-Dialog, Doppelte Personen)
- Modify: `testdaten/TEST-0.8.md` (gitignoriert; Abschnitte für die neuen Punkte)

- [ ] **Step 1:** Kapitel schreiben (Sie-Form, Knopfnamen fett und wörtlich), Bildreferenzen auf neue Bilder.
- [ ] **Step 2:** `node --test 'scripts/*.test.mjs'` → meldet fehlende Bilder (erwartet), sonst nichts.
- [ ] **Step 3:** Beispieldaten und E2E-Motive ergänzen; `cargo run -p verwaltung_core --example beispieldaten -- /tmp/beispiel.sqlite` läuft.
- [ ] **Step 4:** Commit `docs: Handbuch für mehrere Mails, Gruppen-Empfänger und doppelte Personen`; Workflow **Bildschirmfotos** auf dem Branch starten, Bilder holen, ansehen, Commit `docs: Bildschirmfotos aktualisieren`; danach `node --test 'scripts/*.test.mjs'` → PASS.

### Task 11: Gesamtprüfung und Review

- [ ] **Step 1:** Alle Prüfungen aus den Global Constraints laufen lassen, Ausgabe lesen.
- [ ] **Step 2:** Review der ganzen Branch-Änderung (frischer Reviewer), Funde Critical/Important mit Test beheben.
- [ ] **Step 3:** `testdaten/Test-0.8.csv` um einen Fall „gleiche Person in zwei Betrieben“ erweitern, Probelauf, Checkliste aktualisieren. Dem User zum gemeinsamen Test übergeben; kein Merge, kein Release ohne Zustimmung.
