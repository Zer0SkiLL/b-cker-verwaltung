# Termine – Nachtrag (alle anwählen, Gruppen, Termine einer Person, Export) – Design

## Anlass

Rückmeldung des Sekretariats zu 0.10.0:

1. „Kann ich eine ‚alle anwählen‘-Funktion haben für die Teilnehmer einer Sitzung? […] einfacher, erst alle Personen anwählen und dann ein paar abwählen.“
2. „Kann ich Sitzungsgruppen machen?“ Auf Rückfrage (2026-12-10): „Bessere Übersicht über die Gruppen. Also ja, zum Beispiel alle LAPs zusammen.“
3. „Eine Person aufrufen und sehen, an welchen Sitzungen sie teilgenommen hat.“
4. „Die Teilnehmer mit den Häkchen exportieren, so dass ich eine Tabelle habe, auf der man sieht, wer wo teilgenommen hat.“

## Ziele / Nicht-Ziele

- Ziel: weniger Klicks bei grossen Terminen; Teilnahme pro Person und pro Jahr auf einen Blick.
- Nicht-Ziel: Export über mehrere Jahre, Statistik, eine eigene Verwaltung der Gruppen (Liste in den Einstellungen).
- Anti-Ziel: „Alle anwählen“ umgeht die Regeln der Häkchen (Anwesend ohne Einladung, Honorar ohne Rückfrage entfernt).

## Ansätze

Für die Gruppen standen zwei Wege zur Wahl: (a) die Liste nach **Art** gruppieren und „LAP“ als Art anlegen – kein neuer Begriff, aber Art und Gruppe fallen zusammen, eine LAP wäre keine „Prüfung“ mehr; (b) ein eigenes Feld **Gruppe** pro Termin. Reto hat **b** gewählt (2026-12-10).

Für die übrigen Wünsche gibt es je eine naheliegende Umsetzung (siehe unten). Für den Export standen drei Zellinhalte zur Wahl: (a) „anwesend“ / „eingeladen“ / leer, (b) nur ✓ für anwesend, (c) ein Blatt pro Häkchen. Reto hat **a** gewählt (2026-12-10): zeigt auch, wer eingeladen war und fehlte, bleibt aber ein Blatt.

## Entscheide

### 1. Alle anwählen

- In der Kopfzeile der Teilnehmertabelle steht über jeder Häkchen-Spalte (Eingeladen, Anwesend, Honorar, Protokoll) ein Kontrollkästchen. Es ist gesetzt, wenn alle möglichen Zeilen gesetzt sind, halb (indeterminate), wenn einige, sonst leer.
- **Setzen** wirkt nur auf Zeilen, bei denen das Häkchen erlaubt ist: Anwesend nur bei Eingeladenen, Honorar nur bei Anwesenden. Gibt es keine solche Zeile, ist das Kästchen gesperrt.
- **Entfernen** entfernt auch die abhängigen Häkchen (wie einzeln). Ist dabei bei mindestens einer Person **Honorar überwiesen** betroffen, fragt das Programm einmal: „Bei N Personen ist das Honorar als überwiesen markiert. Trotzdem entfernen?“ Bei der Honorar-Spalte selbst fragt es ebenso.
- Ein neuer Command setzt das Häkchen für alle Teilnehmer eines Termins in **einer** Transaktion (`Session::write`), mit denselben Regeln wie `setParticipantFlag`. Gelöschte Personen (Zeilen ohne Person) zählen mit.
- Nur lesend: Kästchen gesperrt.

### 2. Gruppen

- Migration (gemeinsam mit den Personenfeldern des Personen-Imports in **einer** Migration `0006`): `ALTER TABLE appointments ADD COLUMN group_name TEXT;` (leer = ohne Gruppe).
- Im Termin ein Feld **Gruppe** neben der Art: Freitext mit Vorschlägen aus allen bisher verwendeten Gruppen (alle Jahre). Speichert beim Verlassen wie die übrigen Felder. Rand-Leerzeichen werden entfernt; ein leeres Feld heisst „ohne Gruppe“.
- Gleiche Gruppe ohne Gross/Klein: Wer „lap“ tippt, während „LAP“ schon besteht, bekommt „LAP“ (die bestehende Schreibweise gilt). *Unsere Wahl*, damit keine zwei Abschnitte „LAP“ und „lap“ entstehen.
- **Liste:** ein Abschnitt pro Gruppe, alphabetisch, „Ohne Gruppe“ zuletzt. Kopfzeile „▾ LAP (3)“, dazu „N offen“ der Gruppe. Abschnitte lassen sich auf- und zuklappen; beim Start sind alle offen, der Zustand gilt bis zum Schliessen des Programms. Innerhalb eines Abschnitts die bisherige Sortierung (Datum offen zuerst, dann Datum/Zeit). Hat das Jahr keine Termine mit Gruppe, sieht die Liste aus wie heute (kein Abschnitt „Ohne Gruppe“).
- Der Filter aus der Jahresübersicht wirkt in allen Abschnitten; leere Abschnitte werden dann ausgeblendet.
- **Neuer Termin**, während ein Termin einer Gruppe gewählt ist: Die Gruppe ist nicht vorbelegt. *Unsere Wahl*, einfach und vorhersehbar.
- **Übertragen** ins nächste Jahr übernimmt die Gruppe.
- Umbenennen einer Gruppe heisst: das Feld in jedem Termin ändern. Kein eigener Knopf. *Unsere Wahl;* es sind wenige Termine.
- Gesamtexport: Spalte **Gruppe** im Blatt Termine.

### 3. Termine auf der Personenseite

- Neuer Abschnitt **Termine** auf der Seite einer Person (unter Teams), nur sichtbar, wenn sie in mindestens einem Termin vorkommt.
- Nach Jahr gruppiert, neuestes zuerst; innerhalb des Jahres die Sortierung der Termine-Seite.
- Pro Zeile: Datum (oder „Datum offen“), Name (Link auf den Termin, Route `termine` mit Jahr und ID), Art, und die Häkchen der Person als Text: „eingeladen · anwesend · Honorar · Protokoll“ (nur die gesetzten), sonst „nicht eingeladen“.
- Nur Anzeige; geändert wird im Termin.

### 4. Export pro Jahr

- Knopf **Teilnahme exportieren…** auf der Seite Termine neben dem Jahr. Speichert eine Excel-Datei (Vorschlag: `Teilnahme {Jahr}.xlsx`), über den bestehenden Speichern-Dialog und `write_xlsx`.
- Ein Blatt „Teilnahme {Jahr}“. Zeilen: alle Personen, die in mindestens einem Termin des Jahres vorkommen, sortiert nach Nachname, Vorname. Spalten: Nachname, Vorname, dann ein Termin pro Spalte in der Reihenfolge der Termine-Seite (also nach Gruppen). Kopfzeile des Termins: „TT.MM. Name“ (ohne Datum nur der Name); gibt es Gruppen, steht darüber eine Zeile mit dem Gruppennamen. Am Schluss die Spalte **Anwesend total**.
- Zelle: „anwesend“, wenn Anwesend gesetzt; sonst „eingeladen“, wenn Eingeladen gesetzt; sonst leer (auch wenn die Person im Termin nicht vorkommt). Honorar und Protokoll erscheinen nicht.
- Gelöschte Personen erscheinen mit dem gespeicherten Namen (alles in der Spalte Nachname).
- Ein Jahr ohne Termine: Knopf gesperrt.

### Handbuch

- Kapitel `14b-termine.md`: Gruppen, „Alle anwählen“ und „Teilnahme exportieren“. Kapitel zur Person: Abschnitt **Termine**.
- Bildschirmfotos werden mit dem nächsten Lauf aktualisiert (Termine-Motiv zeigt die neuen Kästchen).

## Dem Bauer überlassen

- Namen der Commands, ob die Personen-Termine ein eigener Command sind oder Teil der Personenansicht.
- Genaue Darstellung der Häkchen-Zusammenfassung auf der Personenseite.
