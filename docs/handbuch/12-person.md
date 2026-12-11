# Person

Auf der Seite einer Person pflegen Sie Kontaktdaten, Betriebe, Funktionen, Labels und Teams.

![Die Seite einer Person](bilder/person.png)

## Felder

**Nachname** ist Pflicht. Dazu kommen Anrede, Vorname, Adresse, PLZ, Ort, Telefon, Mobiltelefon, Mail, **Geburtsdatum**, **AHV-Nummer**, Honorar / Lohn (Info) und Bemerkungen.

- **Geburtsdatum:** Tragen Sie es als TT.MM.JJJJ ein, zum Beispiel 05.03.1980. Ein ungültiges Datum meldet das Programm beim Speichern.
- **AHV-Nummer:** Sie dürfen die Nummer mit oder ohne Punkte eingeben, das Programm schreibt sie beim Speichern einheitlich als 756.1234.5678.97. Sieht die Nummer nicht gültig aus, erscheint der Hinweis „AHV-Nummer scheint nicht gültig zu sein.“. Sie können trotzdem speichern.

Die AHV-Nummer ist eine vertrauliche Angabe. Sie steht nur in der Datei selbst und im Gesamtexport, nicht in der Suche, in den Adress- und Termine-Exporten oder im Problembericht.

## Gleichnamige Personen

Gibt es eine weitere Person mit gleichem Namen, steht unter dem Namen ein Hinweis mit **Zusammenführen…**. Siehe [Doppelte Personen](12b-doppelte-personen.md).

## Kategorie

Gleich unter dem Namen steht die **Kategorie**, wie beim [Betrieb](11-betrieb.md). Sie gilt für Einzelmitglieder. Ist die Person über ihren Betrieb dabei, ändern Sie die Kategorie beim Betrieb; das Programm weist darauf hin.

## Bereiche

- **Betriebe und Funktionen:** Bei welchen Betrieben die Person tätig ist. **Betrieb verknüpfen** fügt einen Betrieb hinzu.
- **Mitgliedschaft (Einzelmitglied):** Nur für Personen, die selbst Mitglied sind, ohne Betrieb. Die Mitgliedschaft eines Betriebs gehört auf die Seite des Betriebs.
- **Labels:** wie beim Betrieb, zum Beispiel „Vorstand“.
- **Teams:** In welchen Teams die Person ist. Wählen Sie bei **Team hinzufügen…** ein Team, geben Sie wenn gewünscht eine **Rolle** ein und klicken Sie auf **Hinzufügen**. Das **×** nimmt die Person aus dem Team. Gibt es noch kein passendes Team, klicken Sie auf **Teams bearbeiten**: Die Seite [Teams](14-teams.md) öffnet sich und schlägt die Person zum Zuordnen vor.

## Termine

Wenn die Person bei mindestens einem Termin als Teilnehmerin eingetragen ist, zeigt ihre Seite unten den Abschnitt **Termine**. Kommt sie bei keinem Termin vor, fehlt der Abschnitt.

- Die Termine sind nach Jahr geordnet, das neueste Jahr zuerst. Innerhalb eines Jahres gilt die Reihenfolge der Seite [Termine](14b-termine.md), Termine ohne Datum zuerst („Datum offen“).
- Jede Zeile zeigt Datum und Zeit, zum Beispiel „14.03. 18:00–20:00“, „14.03. ganztags“ oder nur „14.03.“ (ohne Datum steht „Datum offen“), den Namen des Termins, die Art und die Häkchen der Person: „eingeladen · anwesend · Honorar · Protokoll“, wobei nur die gesetzten erscheinen. Ist gar nichts gesetzt, steht „nicht eingeladen“.
- Ein Klick auf den Namen öffnet den Termin auf der Seite **Termine**, im richtigen Jahr.
- Der Abschnitt ist nur eine Anzeige. Ändern können Sie die Häkchen im Termin selbst.

Eine Übersicht über alle Personen und Termine eines Jahres erhalten Sie mit **Teilnahme exportieren…** (siehe [Termine](14b-termine.md#teilnahme-exportieren)).

## Löschen

**Person löschen** entfernt die Person mit allen Verknüpfungen, nach einer Rückfrage. War die Person bei Terminen dabei, nennt die Rückfrage die Anzahl: In diesen Terminen bleibt sie als Name erhalten (siehe [Termine](14b-termine.md)).
