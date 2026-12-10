# Termine – Nachtrag (alle anwählen, Termine einer Person, Export) – Design

## Anlass

Rückmeldung des Sekretariats zu 0.10.0:

1. „Kann ich eine ‚alle anwählen‘-Funktion haben für die Teilnehmer einer Sitzung? […] einfacher, erst alle Personen anwählen und dann ein paar abwählen.“
2. „Kann ich Sitzungsgruppen machen?“ → **unklar, Rückfrage offen**, nicht Teil dieses Designs.
3. „Eine Person aufrufen und sehen, an welchen Sitzungen sie teilgenommen hat.“
4. „Die Teilnehmer mit den Häkchen exportieren, so dass ich eine Tabelle habe, auf der man sieht, wer wo teilgenommen hat.“

## Ziele / Nicht-Ziele

- Ziel: weniger Klicks bei grossen Terminen; Teilnahme pro Person und pro Jahr auf einen Blick.
- Nicht-Ziel: Sitzungsgruppen (bis zur Antwort), Export über mehrere Jahre, Statistik.
- Anti-Ziel: „Alle anwählen“ umgeht die Regeln der Häkchen (Anwesend ohne Einladung, Honorar ohne Rückfrage entfernt).

## Ansätze

Pro Wunsch gibt es eine naheliegende Umsetzung (siehe unten). Für den Export standen drei Zellinhalte zur Wahl: (a) „anwesend“ / „eingeladen“ / leer, (b) nur ✓ für anwesend, (c) ein Blatt pro Häkchen. Reto hat **a** gewählt (2026-12-10): zeigt auch, wer eingeladen war und fehlte, bleibt aber ein Blatt.

## Entscheide

### 1. Alle anwählen

- In der Kopfzeile der Teilnehmertabelle steht über jeder Häkchen-Spalte (Eingeladen, Anwesend, Honorar, Protokoll) ein Kontrollkästchen. Es ist gesetzt, wenn alle möglichen Zeilen gesetzt sind, halb (indeterminate), wenn einige, sonst leer.
- **Setzen** wirkt nur auf Zeilen, bei denen das Häkchen erlaubt ist: Anwesend nur bei Eingeladenen, Honorar nur bei Anwesenden. Gibt es keine solche Zeile, ist das Kästchen gesperrt.
- **Entfernen** entfernt auch die abhängigen Häkchen (wie einzeln). Ist dabei bei mindestens einer Person **Honorar überwiesen** betroffen, fragt das Programm einmal: „Bei N Personen ist das Honorar als überwiesen markiert. Trotzdem entfernen?“ Bei der Honorar-Spalte selbst fragt es ebenso.
- Ein neuer Command setzt das Häkchen für alle Teilnehmer eines Termins in **einer** Transaktion (`Session::write`), mit denselben Regeln wie `setParticipantFlag`. Gelöschte Personen (Zeilen ohne Person) zählen mit.
- Nur lesend: Kästchen gesperrt.

### 3. Termine auf der Personenseite

- Neuer Abschnitt **Termine** auf der Seite einer Person (unter Teams), nur sichtbar, wenn sie in mindestens einem Termin vorkommt.
- Nach Jahr gruppiert, neuestes zuerst; innerhalb des Jahres die Sortierung der Termine-Seite.
- Pro Zeile: Datum (oder „Datum offen“), Name (Link auf den Termin, Route `termine` mit Jahr und ID), Art, und die Häkchen der Person als Text: „eingeladen · anwesend · Honorar · Protokoll“ (nur die gesetzten), sonst „nicht eingeladen“.
- Nur Anzeige; geändert wird im Termin.

### 4. Export pro Jahr

- Knopf **Teilnahme exportieren…** auf der Seite Termine neben dem Jahr. Speichert eine Excel-Datei (Vorschlag: `Teilnahme {Jahr}.xlsx`), über den bestehenden Speichern-Dialog und `write_xlsx`.
- Ein Blatt „Teilnahme {Jahr}“. Zeilen: alle Personen, die in mindestens einem Termin des Jahres vorkommen, sortiert nach Nachname, Vorname. Spalten: Nachname, Vorname, dann ein Termin pro Spalte in der Reihenfolge der Termine-Seite. Kopfzeile des Termins: „TT.MM. Name“ (ohne Datum nur der Name). Am Schluss die Spalte **Anwesend total**.
- Zelle: „anwesend“, wenn Anwesend gesetzt; sonst „eingeladen“, wenn Eingeladen gesetzt; sonst leer (auch wenn die Person im Termin nicht vorkommt). Honorar und Protokoll erscheinen nicht.
- Gelöschte Personen erscheinen mit dem gespeicherten Namen (alles in der Spalte Nachname).
- Ein Jahr ohne Termine: Knopf gesperrt.

### Handbuch

- Kapitel `14b-termine.md`: „Alle anwählen“ und „Teilnahme exportieren“. Kapitel zur Person: Abschnitt **Termine**.
- Bildschirmfotos werden mit dem nächsten Lauf aktualisiert (Termine-Motiv zeigt die neuen Kästchen).

## Dem Bauer überlassen

- Namen der Commands, ob die Personen-Termine ein eigener Command sind oder Teil der Personenansicht.
- Genaue Darstellung der Häkchen-Zusammenfassung auf der Personenseite.
