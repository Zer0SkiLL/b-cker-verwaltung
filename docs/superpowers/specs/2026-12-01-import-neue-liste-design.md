# Import der umgebauten Mitgliederliste – Design

## Anlass

Das Sekretariat hat die Excel-Liste von sich aus umgebaut und als CSV geschickt (fiktives Beispiel mit 5 Zeilen). Die Antworten auf unsere Rückfragen:

1. „Immog“ heisst Immobiliengesellschaft.
2. „Ohne SBC“ sind Personen, die aus dem Zentralverband ausgetreten sind, aber gesellig dabeibleiben. Das ist eine Unterart von „Ohne Geschäft“.
3. Mehrere Personen pro Betrieb: Heute hat ein Betrieb teils zwei Zeilen. „Jede natürliche Person einzeln ist besser.“ Der User hat entschieden, dass wir das ohne Telefonat nach bestem Wissen lösen.
4. CSV ist für das Sekretariat in Ordnung.

**Ziel:** Die neue Liste lässt sich ohne Umbenennen von Spalten importieren, als Excel oder als CSV.

## Entscheide (unsere Wahl, das Sekretariat hat nicht mitentschieden)

### 1. Spaltennamen

Die neuen Überschriften kommen als zusätzliche Namen dazu, die alten bleiben gültig:

| Neue Überschrift | Feld |
|---|---|
| Nachname | Nachname |
| Strasse | Adresse |
| Kt | Kantonalverband |
| Zusatz/Inhaber | Zusatz |
| Lehrb. | Lehrbetrieb |
| Fr DH | DH |
| Homepage | Website |
| Mobil | Mobiltelefon |
| Bemerkungen | Bemerkungen |

### 2. Kategorie aus Ja/Nein-Spalten

Fünf neue Felder: „Mit Geschäft“, „Ohne Geschäft“, „Ohne SBC“, „Immog“ und „Kein Mitglied“. Daraus entsteht die Kategorie:

- Mit Geschäft → „Mitglied mit Geschäft“
- Ohne SBC → „Mitglied ohne SBC“. Kommt zusammen mit „Ohne Geschäft“ vor: kein Hinweis, Ohne SBC gilt.
- Ohne Geschäft → „Mitglied ohne Geschäft“
- Immog → „Immobiliengesellschaft“ (neue Kategorie)
- Kein Mitglied → „Kein Mitglied“

Bei anderen Mehrfachkreuzen gilt die erste Kategorie in der Reihenfolge oben, und der Bericht nennt den Konflikt. Gibt es zusätzlich eine Spalte „Kategorie“ mit Inhalt, gilt diese; weicht sie ab, erscheint ein Hinweis.

Neue Dateien bringen „Immobiliengesellschaft“ als fünfte Kategorie mit. Bestehende Dateien bleiben unverändert; beim Import legt das Programm die Kategorie wie bisher bei Bedarf an.

### 3. Mehrere Personen pro Betrieb

**Regel für das Sekretariat:** eine Zeile pro Person. In jeder Zeile stehen Firma, Strasse und PLZ gleich; Vorname, Nachname, Mail und Mobil gehören der Person. Das Zusammenfassen gibt es schon heute.

Neu: Zeilen mit **gleicher OBC-ID und gleichem Firmennamen** werden auch dann zusammengefasst, wenn sich die Adresse unterscheidet, etwa wegen eines Tippfehlers. Der Bericht nennt die abweichende Adresse. Nach der ID allein fassen wir nicht zusammen, damit eine falsch kopierte ID nicht zwei Betriebe verschmilzt.

Personen aus dem Freitext in „Zusatz/Inhaber“ zu lesen ist zu unsicher. Das Feld bleibt der Zusatz des Betriebs.

### 4. Mehrere Mailadressen in einer Zelle

„a@x.ch, b@x.ch“ (getrennt mit Komma, Strichpunkt oder Leerzeichen): Die erste Adresse wird übernommen, die weiteren kommen in die Bemerkungen („Weitere Mail: …“). Der Bericht weist darauf hin, damit beim Mailversand keine kaputte Adresse entsteht.

### 5. CSV

- `.csv` ist beim Wählen der Datei erlaubt.
- Trennzeichen: das häufigste von `;`, `,` und Tab in der Kopfzeile.
- Kodierung: Ein UTF-8-BOM wird entfernt. Gültiges UTF-8 wird als UTF-8 gelesen, sonst als Windows-1252, denn so speichert Excel „CSV (Trennzeichen-getrennt)“ unter Windows.
- Alle Zellen sind Text. „WAHR/FALSCH“, Daten wie „15.03.1995“ und Zahlen deuten die bestehenden Regeln schon heute.

### 6. Oberfläche und Handbuch

- Die Seite heisst weiterhin „Excel-Import“, der Knopf bleibt „1. Excel-Datei wählen…“ (Bildschirmfotos bleiben gültig). Der Einleitungstext und die Dateiauswahl nennen CSV.
- Das Kapitel 17 bekommt die neuen Spalten, die Kategorie-Regel, CSV und die Regel „eine Zeile pro Person“.

## Nicht-Ziele

- Kein Erkennen von Personen in „Zusatz/Inhaber“.
- Keine Änderung bestehender Dateien (zum Beispiel Kategorie nachträglich anlegen).
- Kein eigener Import-Assistent für CSV; derselbe Ablauf wie bei Excel.

## Vorgehen

Ein Branch `feat/import-neue-liste`. Pro Punkt zuerst ein fehlschlagender Test in `crates/core/tests/import_*` bzw. `ui/src/lib/importMapping.test.ts`, dann der Code. Am Schluss ein Durchlauf mit der echten Beispieldatei (lokal, nicht im Repo) und ein Review.
