# Änderungen

Hier steht, was in jeder Version neu ist. Die neueste Version steht oben.

## [0.11.0] – 11.12.2026

### Neu

- Personen haben Geburtsdatum und AHV-Nummer
- Geburtsdatum und AHV-Nummer im Personenformular
- Termine lassen sich in Gruppen einteilen
- Termine-Liste nach Gruppen, auf- und zuklappbar
- Teilnehmer: alle auf einmal anwählen oder abwählen
- Auf der Personenseite stehen ihre Termine
- Teilnahme eines Jahres als Excel-Tabelle exportieren
- Excel-Import kennt Anrede, Natel, Geburtsdatum und AHV-Nummer
- Personenliste für den Import vorbereiten (Labels aus Werten)
- Import meldet ungültige AHV-Nummern
- Import erkennt Personen, die schon in der Adresskartei sind
- Personen-Import ergänzt bestehende Personen und legt eine Import-Gruppe an
- Personen zu einer bestehenden Datei importieren, mit Rückgängig
- Import-Seite: Personen hinzufügen mit Abgleich und Labels aus Werten
- Import nennt gleichnamige Zeilen der Liste
- Termine können über mehrere Tage gehen (Feld „Letzter Tag“) und bleiben beim ersten Tag eingeordnet

### Behoben

- Teilnahme-Export: Gruppenzeile über der Kopfzeile, Summe als Zahl
- Personen-Import weist auf nicht übernommene Firma-Spalte hin, Rückgängig erlischt nach Wiederherstellen und Übernehmen
- Personen-Import: Rückgängig, gleiche Datei und Gruppen-Hinweis zuverlässig
- Beim Zusammenführen bleibt die Adresse zusammen und Bemerkungen werden zeilenweise verglichen
- Import-Bericht als CSV lässt die Zeilennummer bei Hinweisen zur ganzen Liste leer
- Termine: Person zeigt nie veraltete Termine, neuer Termin ist sofort sichtbar
- Excel-Import: „Neue Datei füllen“ ist in einer Datei mit Adressen schon vor der Dateiwahl gesperrt
- Termin: eine Fehlermeldung verschwindet, sobald das Feld wieder den gespeicherten Wert hat

## [0.10.0] – 04.12.2026

### Neu

- Termin-Arten unter Einstellungen › Listen und Labels pflegen
- Neue Seite Termine mit Jahresliste, Übersicht offener Punkte und Übertragen ins nächste Jahr
- Termin bearbeiten: Angaben, Teilnehmer mit Häkchen, Kontrollkästchen und Mails
- Beim Löschen einer Person steht, in wie vielen Terminen sie vorkommt

## [0.9.1] – 03.12.2026

### Behoben

- „Teams bearbeiten“ nimmt die Person mit; ein neues Team enthält sie direkt

## [0.9.0] – 03.12.2026

### Neu

- Teams direkt auf der Seite einer Person zuordnen und entfernen
- OBC-Logo oben links

## [0.8.0] – 02.12.2026

### Neu

- Mehrere Mails pro Betrieb, jede mit eigener Bezeichnung (z.B. „Rechnung“, „Laden“); eine davon ist die Hauptmail
- Beim Speichern einer Gruppe festlegen, wer bei Betrieben mit mehreren Mails die Post erhält; nachträglich unter „Gruppen › Empfänger…“ änderbar
- Doppelte Personen anzeigen und nach Rückfrage zusammenführen (Einstellungen › Doppelte Personen)
- Import übernimmt alle Mails eines Betriebs; weitere Mails aus früheren Importen lassen sich aus den Bemerkungen übernehmen
- Kategorie direkt im Eintrag wählen und für die ganze Adressliste ändern
- Spalte „Kt.“ (Kantonalverband) in Adressen und im Excel- und CSV-Export, dazu „Weitere Mails“ im Export
- Personen und Betriebe in Auswahlfeldern per Tippen suchen (Namensteil genügt)
- Betriebe und Personen in der Adressliste an Symbol und fettem Namen erkennbar

### Behoben

- Import ordnet Zeilen mit „Immog“ immer der Immobiliengesellschaft zu, auch bei einem zweiten Kreuz
- Ältere Datei lässt sich auch nur lesend öffnen, ohne Fehlermeldung zu fehlenden Spalten

## [0.7.0] – 01.12.2026

### Neu

- Import liest auch CSV-Dateien (UTF-8 oder Windows-1252, Trennzeichen wird erkannt)
- Import erkennt die neuen Spalten der umgebauten Liste, Kategorie aus Ja/Nein-Spalten und mehrere Mailadressen
- Neue Dateien enthalten die Kategorie „Immobiliengesellschaft“

## [0.6.0] – 27.11.2026

### Neu

- Problembericht übersichtlicher und als Datei speicherbar
- Programm prüft sich beim Öffnen und meldet Auffälligkeiten
- Analysedaten in der Einführungsphase, abschaltbar unter Über das Programm

### Behoben

- Arbeitsspeicher des Programms im Problembericht unter Linux nicht mehr vielfach gezählt

## [0.5.0] – 26.11.2026

### Neu

- Der Ofen ist jetzt richtig vorgeheizt

## [0.4.0] – 26.11.2026

### Neu

- Adressliste per Klick auf die Spaltenköpfe sortieren
- Bilder in der Hilfe per Klick vergrössern, Hilfe breiter oder schmaler stellen

## [0.3.2] – 26.11.2026

### Behoben

- Import-Seite übersichtlicher: Spaltenzuordnung und Bericht eingeklappt, Übernehmen oben, kein Scrollen in Teilbereichen, Hinweise nicht doppelt

## [0.3.1] – 25.11.2026

### Behoben

- Abgebrochene Sicherungen hinterlassen keine halben Dateien, und schreibgeschützte Sicherungen lassen sich wiederherstellen
- Hilfe zeigt bei „Zurück“ den Suchbegriff wieder, und Esc im Suchfeld leert zuerst die Suche
- Wird die Datei beim Umbenennen nur lesend, verschwindet die Eingabe

## [0.3.0] – 25.11.2026

### Neu

- Vor dem Update fragt das Programm, ob alle Änderungen gespeichert sind
- Betriebe haben Felder für Handelsregister-Nr und Kostenstellen-Nr
- Excel-Import versteht Firma, Personen und Einzelmitglieder der Mitgliederliste
- Import-Seite mit Zusammenfassung, Filter, Rückfrage und Rückgängig
- Sicherungen werden nach Alter ausgedünnt (einstellbar)
- Sicherung während der Arbeit und sofortiger Hinweis, wenn der zweite Sicherungsort fehlt
- Das Programm führt ein Protokoll für Problemberichte
- Problem melden erstellt einen Bericht zum Kopieren

### Behoben

- Erneuter Klick auf „?“ oder „Hilfe“ schliesst die Hilfe wieder
- Datensicherung beschreibt die neue Aufbewahrung statt „die letzten 20“
- Import verliert bei Einzelmitgliedern keine Angaben und zeigt alle Hinweise; Hinweis zum zweiten Sicherungsort verschwindet zuverlässig
- Nach Wiederherstellen, Übernehmen oder „Jetzt sichern“ entsteht keine überflüssige Sicherung mehr
- Pausen oder eine falsch gehende Uhr löschen keine älteren Sicherungen mehr
- Import nennt bei abweichenden Angaben beide Werte und übernimmt doppelte Mandate nur einmal
- Import rückgängig machen nimmt nur die Sicherung dieses Imports; Öffnen und Schliessen stehen im Protokoll

## [0.2.0] – 25.11.2026

### Neu

- Neue Dateien enthalten die Mitgliederkategorien und das Label „provisorisch“
- Handbuch-Kapitel werden ins Programm eingebunden
- Hilfe-Seitenleiste mit Inhaltsverzeichnis, Suche und „?“ auf jeder Seite
- Hinweise bei leeren Listen und Tooltips erklären den nächsten Schritt
- Handbuch als PDF bei jedem Release

### Behoben

- Suche im Handbuch findet auch Wortteile wie „eintritt“ in „Neueintritt“

## [0.1.1] – 24.11.2026

### Neu

- Link zum Projekt unter „Über das Programm“ öffnet sich im Browser

## [0.1.0] – 24.11.2026

Erste Version der Mitgliederverwaltung als Ersatz für die Excel-Liste.

### Neu

- Betriebe und Personen erfassen, Personen mit Funktion und Zeitraum mit Betrieben verknüpfen
- Mitgliedschaften für Betriebe und Einzelpersonen (Kategorie, Eintritt, Austritt)
- Selbst pflegbare Labels (z.B. Prüfungsexperte, Vorstand, Lehrbetrieb) und Auswahllisten
- Teams für Themen, mit Rollen
- Adressliste mit Suche und Filtern; Filter als Gruppe speichern
- Mails kopieren (für Outlook-BCC), Mailprogramm öffnen, Excel/CSV für Serienbriefe
- Excel-Import der bisherigen Mitgliederliste mit Probelauf und Bericht
- Gesamtexport aller Daten als Excel-Datei
- Automatische Sicherung beim Öffnen, zweiter Sicherungsort, Wiederherstellen
- Gemeinsames Arbeiten: Wer die Datei als Zweite öffnet, kann nur lesen oder übernehmen
