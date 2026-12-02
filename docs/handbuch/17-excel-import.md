# Excel-Import

Mit dem Excel-Import übernehmen Sie die bisherige Mitgliederliste aus Excel ins Programm. Statt einer Excel-Datei geht auch eine **CSV-Datei** (in Excel: **Speichern unter** › „CSV UTF-8“ oder „CSV (Trennzeichen-getrennt)“).

Sie finden die Seite unter **Einstellungen** › **Excel-Import**. Der Import ist für den Umstieg gedacht und funktioniert nur in eine **leere Datei** – vorhandene Daten können also nie überschrieben werden.

![Die Seite Excel-Import](bilder/einstellungen-import.png)

## Empfohlener Ablauf: zuerst eine Testdatei

1. Auf der Startseite mit **Neue Datei anlegen…** eine Testdatei anlegen, zum Beispiel „Test.sqlite“.
2. Dort importieren (siehe unten) und sich in Ruhe umsehen: Stimmen Betriebe, Personen, Kategorien und Labels?
3. Passt alles, die Testdatei schliessen und löschen, die echte Datei anlegen (siehe [Einrichten: allein oder zu mehreren](02b-einrichten.md)) und dort importieren.

## Schritt für Schritt

1. **1. Excel-Datei wählen…**: Wählen Sie die Excel- oder CSV-Datei. Das Programm liest das erste Tabellenblatt. Die erste Zeile muss die Spaltennamen enthalten.
2. **2. Spalten zuordnen**: Die Spalten der Mitgliederliste werden automatisch erkannt. Die Überschrift nennt, wie viele Spalten es sind und wie viele nicht übernommen werden. Nur wenn eine Spalte falsch erkannt wurde, klappen Sie den Bereich auf und ändern die Zuordnung; die Vorschau passt sich sofort an.
3. Darunter steht eine **Zusammenfassung**, zum Beispiel „290 Zeilen → 210 Betriebe (davon 15 aus mehreren Zeilen zusammengefasst), 240 Personen, 12 Einzelmitglieder, 0 Zeilen übersprungen“, und was **neu angelegt** würde (Kategorien, Kantonalverbände, Funktionen, Labels).
4. Die **Vorschau** zeigt jeden Betrieb mit seinen Personen, danach die Einzelmitglieder und übersprungene Zeilen – mit der Zeilennummer aus der Excel-Datei. Mit **Nur mit Hinweisen** sehen Sie nur, was Sie ansehen sollten.
5. **Vorschau als Excel speichern…** (in der Zusammenfassung) legt eine Liste an, Zeile für Zeile, zum Vergleich mit der Originalliste.
6. **Übernehmen** (ebenfalls in der Zusammenfassung): Das Programm fragt mit den Zahlen nach („… anlegen?“). Erst jetzt wird gespeichert, und zwar alles oder nichts.

![Die Import-Seite nach dem Wählen der Excel-Datei](bilder/import-vorschau.png)

![Die Vorschau, nur Einträge mit Hinweisen](bilder/import-hinweise.png)

Ganz unten steht der eingeklappte **Import-Bericht** mit allen Hinweisen als Liste; **Bericht als CSV speichern…** speichert ihn zum Nacharbeiten.

## Rückgängig machen

Unmittelbar vor dem Import legt das Programm eine Sicherung an. Nach dem Import steht **Import rückgängig machen** bereit: Nach einer Rückfrage ist die Datei wieder auf dem Stand davor. Haben Sie die Seite schon verlassen, finden Sie dieselbe Sicherung unter **Einstellungen** › **Datensicherung** (am Zeitpunkt des Imports erkennbar). Wegen der Aufbewahrung bleibt sie dort aber nur etwa bis zum übernächsten Arbeitstag einzeln erhalten – prüfen Sie den Import darum gleich danach.

## Wie die Liste gelesen wird

| Spalte | Wird zu |
|---|---|
| Firma | Betrieb |
| Name oder Nachname, Vorname | Person, verknüpft mit dem Betrieb, Funktion **Kontaktperson** (danach änderbar) |
| Zusatz/Inhaber (Handelsregister) oder Zusatz/Inhaber | Zusatz des Betriebs |
| OBC-ID | Alt-ID des Betriebs |
| Kt Verband oder Kt, Adresse oder Strasse, PLZ, Ort, Mail, Home oder Homepage, Telefon, Filialen | Angaben des Betriebs |
| Mobiltelefon oder Mobil | Mobiltelefon der Person |
| Kategorie, Eintritt, Austritt | Mitgliedschaft |
| Mit Geschäft, Ohne Geschäft, Ohne SBC, Immog, Kein Mitglied | Kategorie (siehe unten) |
| Fr Bäck, Fr Conf, DH oder Fr DH | Labels in „Ausbildung Fachrichtung“ (bei „Lehrbetrieb“ bzw. „Lehrb.“ ohne Fachrichtung erscheint ein Hinweis) |
| Mandat | Labels in „Mandat“ – bei der Person der Zeile, sonst beim Betrieb; mehrere mit Komma trennen |
| Besonderes oder Bemerkungen | Bemerkungen |
| Handelsregister-Nr, Kostenstellen-Nr | gleichnamige Felder des Betriebs |
| Adresszusatz | wird nicht übernommen |

Dazu gelten diese Regeln:

- **Eine Zeile pro Person:** Hat ein Betrieb mehrere Ansprechpersonen, erhält jede Person eine eigene Zeile. Firma, Strasse und PLZ stehen in jeder dieser Zeilen gleich; Vorname, Nachname, Mail und Mobil gehören der Person.
- **Mehrere Zeilen derselben Firma** an derselben Adresse werden **ein** Betrieb mit mehreren Personen. Stimmen Firma und OBC-ID überein, wird auch bei abweichender Adresse zusammengefasst (zum Beispiel bei einem Tippfehler); der Bericht nennt die Abweichung.
- Weichen in einer weiteren Zeile **Mail, Telefon, Besonderes oder OBC-ID** vom Betrieb ab, gehören sie zur **Person dieser Zeile**. Hat die Zeile keine Person, wird eine abweichende Mail zur weiteren Mail des Betriebs. Weicht etwas ab, das nur einmal pro Betrieb gelten kann (zum Beispiel die Kategorie), gilt die erste Zeile, und der Bericht nennt die Abweichung.
- **Zeilen ohne Firma**, aber mit Name werden **Einzelmitglieder** (Person mit eigener Mitgliedschaft).
- Zeilen ganz ohne Firma und Name werden übersprungen und im Bericht genannt.
- Gleicher Firmenname an **anderer** Adresse (und ohne gleiche OBC-ID) ergibt einen eigenen Betrieb; der Bericht weist darauf hin.
- **Kategorie aus Ja/Nein-Spalten:** „Mit Geschäft“ wird zu „Mitglied mit Geschäft“, „Ohne Geschäft“ zu „Mitglied ohne Geschäft“, „Ohne SBC“ zu „Mitglied ohne SBC“, „Immog“ zu „Immobiliengesellschaft“ und „Kein Mitglied“ zu „Kein Mitglied“. Ist „Immog“ angekreuzt, gilt immer „Immobiliengesellschaft“, auch wenn eine zweite Spalte angekreuzt ist. Sind „Ohne Geschäft“ und „Ohne SBC“ angekreuzt, gilt „Mitglied ohne SBC“. Andere Mehrfachkreuze nennt der Bericht. Gibt es zusätzlich eine Spalte „Kategorie“, gilt diese.
- **Mehrere Mailadressen** in einer Zelle: Die erste wird zur Hauptmail des Betriebs, die weiteren werden als weitere Mails erfasst (siehe [Betrieb](11-betrieb.md)). Bei Einzelmitgliedern kommen weitere Mails in die Bemerkungen.
- **Gleichnamige Personen:** Nach dem Import nennt das Programm, wie viele Personen den gleichen Namen tragen. Prüfen Sie diese unter **Einstellungen › Doppelte Personen** (siehe [Doppelte Personen](12b-doppelte-personen.md)).
- Angaben, die es nur bei Betrieben gibt (zum Beispiel Kantonalverband oder Handelsregister-Nr), landen bei Einzelmitgliedern in den Bemerkungen.
- Kategorien und Listen werden ohne Rücksicht auf Gross- und Kleinschreibung erkannt: „kein Mitglied“ wird zu „Kein Mitglied“.

## Weitere Mails aus Bemerkungen übernehmen

Frühere Versionen schrieben weitere Mails beim Import in die Bemerkungen („Weitere Mail: …“). Gibt es solche Betriebe, steht im Tab **Excel-Import** der Knopf **Weitere Mails aus Bemerkungen übernehmen**. Nach einer Rückfrage verschiebt das Programm diese Mails in die Mailliste der Betriebe. Der übrige Text der Bemerkungen bleibt, wie er ist.
