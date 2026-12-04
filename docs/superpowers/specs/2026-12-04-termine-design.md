# Termine – Design

## Anlass

Wunsch des Sekretariats (nach 0.9.1): Übers Jahr sind viele Sitzungen, Prüfungen und Anlässe zu organisieren. Das Programm soll eine Oberfläche bieten, um jeden Termin zu verwalten: wer eingeladen ist, wer da war, ob das Honorar bezahlt und das Protokoll verschickt ist, dazu eigene Kontrollkästchen. Bisher führt er das ausserhalb des Programms.

Aus seinen Worten:

- Neuer Reiter **Termine** links unter **Gruppen**.
- Jahresweise ablegen: ein Jahr öffnen und darin arbeiten.
- Termine nach Datum sortiert.
- „Sitzung 2026 ist die Vorlage für Sitzung 2027“: Name, Teilnehmer und eigene Kontrollkästchen kommen ins nächste Jahr mit, der Rest nicht. Einmalige Termine kommen nicht mit.
- Teilnehmer: „Personen einzeln oder Teams oder Gruppen wählen“.
- „Sitzung ist wohl die Standardform, alles andere sind Varianten davon.“

## Ziele

- Ein Ort pro Jahr, an dem alle Termine mit ihrem Stand sichtbar sind.
- Pro Termin auf einen Blick: was ist noch offen (Einladung, Honorar, Protokoll, eigene Kontrollkästchen, Reservation).
- Das nächste Jahr ist mit einem Klick vorbereitet.
- Teilnehmer kommen aus den bestehenden Personen, Teams und Gruppen; nichts wird doppelt erfasst.

## Nicht-Ziele

- Kein Kalender (Monats-/Wochenansicht), keine Erinnerungen, kein Kalender-Export.
- Keine Einladungen oder Protokolle als Dokumente; das Programm verschickt nichts selbst.
- Keine Buchhaltung: „Honorar überwiesen“ ist ein Häkchen, kein Betrag.
- Keine eigenen Felder je Art (Prüfung hat dieselben Angaben wie Sitzung).

## Anti-Ziele (wäre ein Misserfolg, auch wenn es technisch läuft)

- Vergangene Jahre verändern sich nachträglich, z.B. weil ein Team neue Mitglieder bekommt oder eine Person gelöscht wird.
- Das Sekretariat muss eine zweite Liste (Vorlagen) neben den Terminen pflegen.
- Die Seite verlangt Angaben, die er beim Anlegen noch nicht hat (z.B. das Datum fürs nächste Jahr).

## Ansätze

| Ansatz | Kurz | Abwägung |
|---|---|---|
| **A. Letztes Jahr ist die Vorlage (gewählt)** | **Jahr übertragen** legt aus allen wiederkehrenden Terminen eines Jahres die Termine des nächsten an | Entspricht seiner Sicht („Sitzung 2026 ist die Vorlage“). Nur ein Begriff. |
| B. Eigene Vorlagen | Vorlagen pflegen, daraus Termine erzeugen | Zwei Ebenen, die auseinanderlaufen; eine Änderung 2027 erreicht die Vorlage nicht. |
| C. Teilnehmer live aus Teams | Termin folgt den aktuellen Teammitgliedern | Immer aktuell, aber vergangene Termine ändern sich still mit. |

Reto hat A gewählt (2026-12-04). Teams und Gruppen dienen nur zum **Befüllen**: Ihre Personen werden beim Hinzufügen einzeln übernommen (Momentaufnahme).

## Entscheide

### Datenmodell (Migration `0005_termine.sql`)

```sql
CREATE TABLE appointments (
    id INTEGER PRIMARY KEY,
    year INTEGER NOT NULL,
    name TEXT NOT NULL,
    kind_id INTEGER REFERENCES lookup_values (id) ON DELETE SET NULL,  -- Art; leer = „Sitzung“
    date TEXT,                                 -- ISO, freiwillig (übertragene Termine haben keins)
    time_from TEXT,                            -- 'HH:MM', leer = ganztags oder unbekannt
    time_to TEXT,
    all_day INTEGER NOT NULL DEFAULT 0,
    recurring INTEGER NOT NULL DEFAULT 1,      -- 1 = repetitiv, 0 = einmalig
    location TEXT,
    reservation_confirmed INTEGER NOT NULL DEFAULT 0,
    notes TEXT,
    copied_from_id INTEGER REFERENCES appointments (id) ON DELETE SET NULL
);
CREATE INDEX idx_appointments_year ON appointments (year);

CREATE TABLE appointment_participants (
    id INTEGER PRIMARY KEY,
    appointment_id INTEGER NOT NULL REFERENCES appointments (id) ON DELETE CASCADE,
    person_id INTEGER REFERENCES persons (id) ON DELETE SET NULL,
    person_name TEXT NOT NULL,                 -- Name beim Hinzufügen; bleibt, wenn die Person gelöscht wird
    invited INTEGER NOT NULL DEFAULT 0,
    attended INTEGER NOT NULL DEFAULT 0,
    fee_paid INTEGER NOT NULL DEFAULT 0,
    minutes_sent INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX idx_participants_unique ON appointment_participants (appointment_id, person_id)
    WHERE person_id IS NOT NULL;

CREATE TABLE appointment_checks (
    id INTEGER PRIMARY KEY,
    appointment_id INTEGER NOT NULL REFERENCES appointments (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    done INTEGER NOT NULL DEFAULT 0,
    sort INTEGER NOT NULL DEFAULT 0
);
```

- Ist ein Datum gesetzt, muss sein Jahr gleich `year` sein (Fehlermeldung: „Das Datum liegt nicht im Jahr 2027.“). Das Jahr eines Termins ist nicht änderbar.
- Zeiten: `time_to` vor `time_from` wird abgelehnt („Die Endzeit liegt vor der Startzeit.“). **Ganztags** leert und sperrt die Zeitfelder.
- Namen der eigenen Kontrollkästchen sind pro Termin eindeutig (ohne Gross/Klein); ein doppelter Name wird abgelehnt.
- `person_name` wird beim Hinzufügen gesetzt und bei Änderungen am Namen der Person aufgefrischt, solange `person_id` besteht. Angezeigt wird der aktuelle Name; nur ohne Person der gespeicherte.
- Eigene Kontrollkästchen gehören **zum Termin**, nicht zu einzelnen Personen (im Wunsch steht nur bei den anderen Angaben „bei jeder Person“). *Unser Vorschlag.*
- **Art** ist eine eigene Auswahlliste, die das Sekretariat unter **Einstellungen › Auswahllisten** pflegt (neuer Tab **Termin-Arten**, wie Funktionen oder Kategorien: anlegen, umbenennen, löschen). Dafür bekommt `lookup_values.kind` den Wert `appointment_kind`. *Auf Retos Wunsch (2026-12-04).*
  - Ohne Art gilt ein Termin als **Sitzung** (die „Standardform“); „Sitzung“ ist deshalb kein Eintrag der Liste, sondern die Anzeige für „leer“.
  - Vorgaben: Neue Dateien erhalten „Prüfung“ und „Anlass“ (`defaults.rs`). Bestehende Dateien erhalten sie mit der Migration; das ändert keine vorhandenen Daten, es ergänzt nur die neue Liste. *Unser Vorschlag.*
  - Löschen einer verwendeten Art: die bestehende Rückfrage mit Anzahl (`usage_count` zählt auch Termine); betroffene Termine werden zu Sitzungen.
  - Die Art ändert keine Felder, nur die Anzeige.
  - Technisch: SQLite kann einen `CHECK` nicht ändern; `lookup_values` muss in der Migration neu aufgebaut werden, obwohl viele Tabellen darauf verweisen. Vorgehen dem Bauer überlassen (z.B. `PRAGMA defer_foreign_keys`, neue Tabelle, kopieren, umbenennen), aber mit Test gegen eine Datei mit Version 4 und vollständigen Verweisen.
- **Ort** und **Bemerkungen** sind nicht verlangt, aber zu einer Reservation gehört meist ein Ort. *Unser Vorschlag;* beide freiwillig.
- Code nach dem bestehenden Muster: `crates/core/src/repo/appointments.rs` (+ ggf. Unterteilung), Logik in `crates/app/src/commands/appointments.rs`, dünne Wrapper in `tauri_commands`, schreibende Aktionen über `Session::write`.

### Seite Termine

Neuer Eintrag **Termine** in der Sidebar unter **Gruppen**, Route `{ page: 'termine'; year?: number; id?: number }`. Aufbau wie **Teams**: links die Liste des Jahres, rechts der gewählte Termin.

```
Termine                                   Jahr [2027 ▾]   [Ins Jahr 2028 übertragen]

 Datum offen                              │  Vorstandssitzung März          Sitzung · repetitiv
  Prüfungsexperten-Treffen      3 offen   │  Datum [  .  .2027]  Zeit [  :  ]–[  :  ]  ☐ ganztags
 ─────────────                            │  Ort [ Hotel Bahnhof, Wil ]   ☑ Reservation bestätigt
  14.03.  Vorstandssitzung März 2 offen   │
  02.05.  GV                    5 offen   │  Teilnehmer                 Eingeladen Anwesend Honorar Protokoll
  ganzt. 18.06. LAP Praxis      ✓         │  Anna Muster                   ☑         ☑        ☐       ☐
                                          │  Beat Beispiel                 ☑         ☐        –       ☐
 [+ Neuer Termin]                         │  [Person, Team oder Gruppe hinzufügen…]   [Hinzufügen]
                                          │
                                          │  Eigene Kontrollkästchen
                                          │  ☑ Apéro bestellt   ☐ Unterlagen gedruckt   [+ Kontrollkästchen]
                                          │
                                          │  [Mails kopieren ▾] [Mail schreiben ▾]   [Termin löschen]
```

- **Jahr:** Auswahl aus allen Jahren mit Terminen plus dem aktuellen Jahr; geöffnet wird das aktuelle Jahr. **Neuer Termin** legt ihn im gewählten Jahr an.
- **Sortierung:** zuerst „Datum offen“ (nach Name), dann nach Datum und Startzeit; ganztags vor Terminen mit Zeit am selben Tag.
- **Listeneintrag:** Datum, Name, und „N offen“ bzw. ✓, wenn nichts offen ist.
- Felder speichern beim Verlassen (wie die Rolle bei Teams); Häkchen sofort.
- Nur lesend: alles sichtbar, nichts änderbar (Store `readOnly`).

### Was „offen“ heisst

Gezählt werden einzelne offene Punkte; bei Teilnehmern ein Punkt pro Person. „2 offen“ heisst also z.B. ein Honorar und ein Protokoll. Ein Termin ohne Teilnehmer zählt nur Reservation und eigene Kontrollkästchen. Offene Punkte:

- Reservation nicht bestätigt (nur wenn ein Ort eingetragen ist),
- Teilnehmer ohne Einladung,
- anwesend, aber Honorar nicht überwiesen,
- Protokoll nicht versendet (bei allen Teilnehmern, auch Abwesenden, wie gewünscht; ein Vorstand erhält das Protokoll meist auch, wenn er fehlte),
- eigene Kontrollkästchen nicht abgehakt.

Eine Übersicht oben auf der Seite zeigt die Summe des Jahres („Honorar offen: 4 · Protokoll offen: 7 …“). Ein Klick darauf filtert die Liste auf Termine mit diesem offenen Punkt. *Unser Vorschlag;* das ist der Hauptnutzen gegenüber der bisherigen Liste.

### Regeln für die Häkchen

- **Anwesend** lässt sich nur setzen, wenn **Einladung** gesetzt ist; **Honorar überwiesen** nur, wenn **Anwesend** gesetzt ist. Sonst ist das Feld gesperrt („–“).
- Wird eine Voraussetzung entfernt, werden die abhängigen Häkchen ebenfalls entfernt. Ist dabei **Honorar überwiesen** betroffen, fragt das Programm zuerst („Honorar ist als überwiesen markiert. Trotzdem entfernen?“).
- **Protokoll versendet** ist unabhängig.
- Neben **Honorar** steht als Hinweis der Wert aus **Honorar / Lohn** der Person, falls vorhanden (z.B. „CHF 300 / Prüfungstag“).

### Teilnehmer hinzufügen

Ein Suchfeld (wie **SearchSelect**) mit drei Abschnitten: Personen, Teams, Gruppen.

- **Person:** eine Zeile.
- **Team:** alle aktuellen Mitglieder als einzelne Zeilen.
- **Gruppe:** Eine Gruppe ist ein gespeicherter Filter. Er wird beim Hinzufügen mit `query::filter::search` (heutiges Datum, Mitgliedschaftsfilter der Gruppe) ausgewertet. Personenzeilen kommen direkt dazu. Bei Betriebszeilen gilt die in der Gruppe gewählte Person (`group_recipients.person_id`, gesetzt über **Empfänger…**). Ist dort eine Mail statt einer Person gewählt oder nichts, wird der Betrieb übersprungen. Personen, die nur über einen Betrieb verknüpft sind, kommen nicht automatisch dazu.
- Schon vorhandene Personen werden nicht doppelt hinzugefügt.
- Danach eine Meldung: „7 Personen hinzugefügt, 2 waren schon dabei, 3 Betriebe ohne Person übersprungen.“
- **Entfernen** pro Zeile; die Person selbst bleibt bestehen.
- Der Name ist ein Link zur Person.

### Ins nächste Jahr übertragen

Knopf **Ins Jahr {Jahr+1} übertragen**. Nach einer Rückfrage mit Anzahl („5 wiederkehrende Termine nach 2028 übertragen?“) legt das Programm für jeden **repetitiven** Termin des Jahres einen neuen an:

- **übernommen:** Name, Art (Verweis), repetitiv, Ort, Teilnehmer (nur noch bestehende Personen), Namen der eigenen Kontrollkästchen;
- **leer:** Datum, Zeit, ganztags, Reservation, Bemerkungen, alle Häkchen;
- `copied_from_id` zeigt auf den alten Termin.

Der Knopf darf mehrmals gedrückt werden. Übersprungen werden Termine, die im Zieljahr schon einen Nachfolger haben (`copied_from_id`), und solche, deren Name im Zieljahr schon vorkommt (ohne Gross/Klein; z.B. von Hand angelegt). Die Rückfrage nennt beide Zahlen. Wurde ein Nachfolger gelöscht, wird er neu angelegt. So kann er später angelegte Termine nachziehen. Danach öffnet die Seite das neue Jahr. Alles in einer Transaktion.

### Mails

**Mails kopieren** und **Mail schreiben** mit Auswahl: Alle Teilnehmer · Eingeladene · Anwesende · Protokoll offen. Es gelten die Mails der Personen; Personen ohne Mail werden gemeldet. Bestehendes verwenden: `copyText`, `openMail` aus `lib/desktop`.

### Personen löschen und zusammenführen

- Personen werden wirklich gelöscht (es gibt kein Archiv; „Austritt“ betrifft nur die Mitgliedschaft und ändert an Terminen nichts). Teams haben keine beendeten Mitglieder, ein Team fügt also alle seine Mitglieder hinzu.
- **Löschen:** Teilnehmerzeilen bleiben mit dem gespeicherten Namen (grau, ohne Link). Die Rückfrage beim Löschen nennt die Anzahl Termine.
- **Zusammenführen** (`duplicates::merge`): Teilnehmerzeilen gehen an die verbleibende Person. Ist sie im selben Termin schon dabei, wird zu einer Zeile zusammengefasst; ein Häkchen bleibt gesetzt, wenn es bei einer der beiden gesetzt war.

### Gesamtexport

Neue Blätter **Termine**, **Termin-Teilnehmer**, **Termin-Kontrollkästchen** in `export_full.rs` (Ja/Nein für Häkchen, Datum TT.MM.JJJJ).

### Handbuch und Bilder

- Neues Kapitel `docs/handbuch/14b-termine.md` (Sie-Form), Eintrag in `inhalt.json`, `chapterForRoute` für `termine`.
- Bildschirmfoto: Motiv in `e2e/specs/90-bildschirmfotos.e2e.mjs`; Beispieldaten (`beispieldaten.rs`) bekommen zwei Jahre mit fiktiven Terminen.

### Version

Neue Funktion → Minor (0.10.0). Die Migration macht die Datei für ältere Programmversionen unlesbar (bestehende Meldung „neuere Programmversion“). Das betrifft eine Ferienvertretung mit altem Programm; der Update-Hinweis deckt das ab. Vor jeder Migration legt das Programm schon heute eine Sicherung an (`Workspace::open_read_write`).

## Dem Bauer überlassen

- Aufteilung in Komponenten und Dateien, Namen der Tauri-Commands.
- Genaue Darstellung von Zeit/Ganztags-Eingabe (vorhandene `DateInput` nutzen).
- Ob die Zusammenfassung „offen“ in SQL oder in Rust gerechnet wird.
- Reihenfolge und Umbenennen der eigenen Kontrollkästchen (Umbenennen ja, Sortieren per Ziehen nicht nötig).
