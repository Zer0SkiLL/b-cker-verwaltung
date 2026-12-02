# Rückmeldungen nach 0.7.0 – Design (Version 0.8.0)

## Anlass

Das Sekretariat hat nach dem ersten Import mit 0.7.0 zurückgemeldet:

1. In der Kategorie „Immobiliengesellschaft“ erscheint kein Betrieb, obwohl die Liste solche enthält. Bei diesen Zeilen war zusätzlich eine zweite Kategorie-Spalte angekreuzt.
2. Er findet keinen Weg, Betriebe in eine andere Kategorie zu verschieben.
3. Im Export und in der Liste fehlt der Kanton. Gemeint ist das Kürzel des Kantonalverbands, als eigene Spalte.
4. In Auswahllisten (Personen, Betriebe) möchte er tippen statt scrollen: „Es fangen so viele mit ‹B› an.“

Die übrigen Punkte (doppelte Personen zusammenführen, mehrere Mails pro Betrieb, Zuständige pro Gruppe) folgen in späteren Versionen.

## Entscheide

### 1. Immog geht vor

„Immog“ steht neu zuoberst in der Reihenfolge der Kategorie-Spalten. Immog plus genau eine weitere Spalte ist kein Widerspruch: kein Hinweis, die Kategorie wird „Immobiliengesellschaft“. Gleiches gilt weiterhin für „Ohne Geschäft“ plus „Ohne SBC“. Bei anderen Mehrfachkreuzen gilt die erste Kategorie, und der Bericht nennt es.

Bereits importierte Dateien korrigiert der Benutzer mit Punkt 2 (Filter auf die Betriebe, Kategorie ändern) oder durch einen neuen Import in eine leere Datei.

### 2. Kategorie ändern

**Im Eintrag:** Betrieb und Person zeigen oben „Kategorie“ als Auswahlfeld. Eine Auswahl ändert die aktive Mitgliedschaft. Gibt es keine Mitgliedschaft, entsteht eine neue ohne Eintrittsdatum. Ist nur noch eine beendete Mitgliedschaft vorhanden, ist das Feld gesperrt mit dem Hinweis „ausgetreten“. Die Mitgliedschaften mit Daten bleiben unten wie bisher.

**Für viele auf einmal:** In „Adressen“ gibt es **Kategorie ändern…** für alle Einträge der aktuellen Liste. Nach einer Rückfrage mit der Anzahl gilt für jeden Eintrag:

- Aktive Mitgliedschaft(en) → Kategorie wird ersetzt.
- Keine Mitgliedschaft: Betriebe und Personen ohne aktuellen Betrieb (Einzelmitglieder) erhalten eine neue Mitgliedschaft ohne Eintrittsdatum. Personen mit Betrieb werden übersprungen, denn sie sind über ihren Betrieb Mitglied.
- Nur beendete Mitgliedschaften → übersprungen.

Am Schluss steht eine Meldung: „12 geändert, 3 neu, 2 übersprungen“.

Eine Funktion im Datenkern erledigt beides: `memberships::set_category(conn, member, category_id, today) -> CategoryChange` mit `Changed`, `Created` oder `Skipped`.

### 3. Spalte „Kt.“

`ContactRow` erhält `cantonal` (Name des Kantonalverbands, z.B. „SG“). Betriebe zeigen ihren eigenen, Personen den ihres ersten aktuellen Betriebs, wie bei Adresse und Mail. Die Spalte erscheint in „Adressen“ (sortierbar) und im Excel- und CSV-Export nach „Ort“.

### 4. Suchen in Auswahllisten

Ein neuer Baustein `SearchSelect` ersetzt die langen Auswahllisten für Person und Betrieb (Person/Betrieb verknüpfen, Person zu Team hinzufügen). Man tippt; die Liste zeigt nur Einträge, bei denen ein Namensteil mit dem Getippten beginnt („mül“ findet „Hans Müller“ und „Müller-Beck AG“), ohne Rücksicht auf Gross-/Kleinschreibung. Pfeiltasten und Enter wählen, Escape schliesst. Die Logik (Filtern) liegt in `ui/src/lib/` und ist getestet.

## Nicht-Ziele

- Keine automatische Korrektur bestehender Dateien.
- Kein neues Feld „Kanton der Adresse“.
- Keine Mehrfachauswahl in `SearchSelect`.

## Vorgehen

Branch `feat/rueckmeldungen-0-8`, pro Punkt zuerst Tests (Rust in `crates/core/tests`, `crates/app/tests`; Vitest in `ui/src`). Handbuch (Adressen, Betrieb, Person, Import) anpassen, Bildschirmfotos neu erstellen, Review, Release 0.8.0.
