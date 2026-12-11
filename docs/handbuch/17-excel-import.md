# Excel-Import

Mit dem Excel-Import übernehmen Sie die bisherige Mitgliederliste aus Excel ins Programm. Statt einer Excel-Datei geht auch eine **CSV-Datei** (in Excel: **Speichern unter** › „CSV UTF-8“ oder „CSV (Trennzeichen-getrennt)“).

Sie finden die Seite unter **Einstellungen** › **Excel-Import**. Die Mitgliederliste (**Neue Datei füllen**) ist für den Umstieg gedacht und funktioniert nur in eine **leere Datei** – vorhandene Daten können also nie überschrieben werden. Eine Liste mit Personen, zum Beispiel von Prüfungsexperten, fügen Sie dagegen zu einer Datei mit Adressen hinzu (siehe den Abschnitt „Personen hinzufügen“ weiter unten).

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

## Personen hinzufügen

Mit **Personen hinzufügen** übernehmen Sie eine Liste von Personen, zum Beispiel die Prüfungsexperten, in eine Datei, in der schon Adressen stehen. Es entstehen nur Personen, keine Betriebe und keine Mitgliedschaften. Personen, die schon in der Adresskartei sind, werden als Vorgabe nicht doppelt angelegt, sondern ergänzt; Sie können aber auch **Neu anlegen** wählen.

Oben auf der Seite **Einstellungen** › **Excel-Import** wählen Sie unter „Was möchten Sie importieren?“ den Eintrag **Personen hinzufügen**. Enthält die Datei schon Adressen, ist **Personen hinzufügen** beim Öffnen der Seite schon gewählt, und **Neue Datei füllen** ist gesperrt. Die Liste muss wie bei der Mitgliederliste Spaltennamen in der ersten Zeile haben. Eine Spalte „Firma“ wird nicht übernommen; der Import-Bericht weist darauf hin. Zeilen ohne Nachname werden übersprungen und im Bericht genannt.

### Schritt für Schritt

1. **1. Excel-Datei wählen…**: Wählen Sie die Excel- oder CSV-Datei.
2. **2. Spalten zuordnen**: Bekannte Spalten wie Anrede, Name, Vorname, Strasse, PLZ, Ort, Natel, Telefon, Mail, Geburtsdatum und AHV Nummer werden automatisch erkannt. Klappen Sie den Bereich auf und ordnen Sie die übrigen Spalten zu, zum Beispiel die Spalte „B/C“ (siehe unten).
3. **3. Abgleich**: Dieser Schritt erscheint nur, wenn Personen der Liste schon in der Adresskartei stehen. Das Programm fragt dann, was mit ihnen geschehen soll (siehe unten).
4. Die Zusammenfassung nennt, wie viele Personen die Liste ergibt und wie viele Zeilen übersprungen werden. Die **Vorschau** darunter zeigt jede Person mit Ort und Labels; „Mit Angaben in den Bemerkungen“ steht bei Personen, die zusätzliche Angaben erhalten.
5. **Übernehmen**: Das Programm fragt mit den Zahlen nach („… neu anlegen und … bestehende Personen ergänzen?“). Erst jetzt wird gespeichert, und zwar alles oder nichts.

### Zwei besondere Zuordnungen

Für Spalten, die nicht zu einem festen Feld der Person passen, gibt es zwei Zuordnungen:

- **Labels aus Werten**: Die Werte der Spalte werden zu Labels. Dazu erscheint unter der Zuordnung eine Tabelle mit allen vorkommenden Werten („Spalte „B/C“ → Labels“), der Zahl der Zeilen und den Labels, die Personen mit diesem Wert bekommen sollen. Es gibt nur eine solche Spalte pro Import.
- **In Bemerkungen**: Der Inhalt der Spalte kommt als Zeile „Spaltenname: Wert“ in die Bemerkungen der Person, zum Beispiel „Mitglied Verband: SG“. Die Spalte „Mitglied Verband“ ist schon so zugeordnet. Mehrere Spalten dürfen so zugeordnet werden.

Beispiel: Die Spalte „B/C“ nennt, ob jemand Bäckerei (B), Confiserie (C) oder beides (B+C) prüfen kann. Ordnen Sie die Spalte **Labels aus Werten** zu und wählen Sie in der Tabelle für jeden Wert die Labels:

| Wert | Labels |
|---|---|
| B | Bäckerei |
| C | Confiserie |
| B+C | Bäckerei und Confiserie |

Die Labels müssen schon bestehen; neue legen Sie vorher unter **Einstellungen** › **Listen und Labels** an (siehe [Listen und Labels](15-listen-und-labels.md)). Zur Wahl stehen die Labels, die für Personen gelten. Heisst ein Wert genau wie ein Label, ist es schon gewählt. Gross- und Kleinschreibung sowie Leerzeichen spielen keine Rolle: „b + c“ ist dasselbe wie „B+C“. Ein Wert ohne Label ist erlaubt; der Bericht nennt, in wie vielen Zeilen er vorkommt.

### Abgleich: Neu oder Zusammenführen

![Der Schritt Abgleich mit vier Personen, die schon in der Adresskartei stehen](bilder/import-abgleich.png)

Kommt eine Person der Liste mit gleichem Vornamen und Nachnamen schon in der Adresskartei vor, zeigt der Schritt **3. Abgleich** für diese Zeile, wer in der Liste steht und wer schon bestehend ist (mit Ort, Betrieb und Geburtsdatum). In der Spalte „Aktion“ wählen Sie:

- **Zusammenführen**: Die bestehende Person wird ergänzt. Das ist die Vorgabe, wenn es genau einen Treffer gibt.
- **Neu anlegen**: Die Person wird zusätzlich angelegt. Das ist vorgewählt, wenn es mehrere gleichnamige Personen gibt oder dieselbe bestehende Person schon von einer anderen Zeile ergänzt wird. Bei mehreren Treffern nennt die Auswahl jeden mit Ort und Betrieb. Ob eine Person doppelt ist, klären Sie bei Bedarf später unter **Einstellungen** › **Doppelte Personen** (siehe [Doppelte Personen](12b-doppelte-personen.md)).

Mit **Alle zusammenführen** und **Alle neu anlegen** über der Liste setzen Sie alle Zeilen auf einmal. Zeilen mit mehreren Treffern und Zeilen, deren bestehende Person schon von einer anderen Zeile ergänzt wird, bleiben bei **Alle zusammenführen** auf **Neu anlegen**.

**Zusammenführen** heisst: Nichts wird gelöscht oder ersetzt.

- Leere Felder der bestehenden Person werden aus der Liste gefüllt.
- Ist ein Feld schon ausgefüllt und weicht die Liste ab, bleibt der bisherige Wert. Der Bericht nennt jede Abweichung, zum Beispiel „Telefon: in der Liste 071 111 11 11, behalten 071 222 22 22“. Die AHV-Nummer erscheint im Bericht nie im Wortlaut.
- **Strasse, PLZ und Ort** zählen als eine Adresse. Die Liste füllt sie nur, wenn bei der bestehenden Person alle drei leer sind. Steht dort schon etwas (zum Beispiel nur „3000 Bern“), bleibt die Adresse ganz unverändert, auch wenn die Liste mehr kennt. Weicht die Adresse der Liste ab, steht im Bericht eine Zeile, zum Beispiel „Adresse: in der Liste Neustrasse 2, 8000 Zürich, behalten 3000 Bern“. Gross- und Kleinschreibung zählt dabei nicht.
- **Bemerkungen** werden nicht ersetzt, sondern ergänzt: Jede Zeile aus der Liste wird angehängt, ausser dieselbe Zeile steht schon in den Bemerkungen (Gross- und Kleinschreibung zählt nicht). Ein zweiter Import mit derselben Liste ergibt darum keine doppelten Zeilen.
- Die Labels aus der Spalte „Labels aus Werten“ kommen dazu; bestehende Labels bleiben.

Gleichnamige Personen innerhalb der Liste werden beide angelegt; der Bericht nennt die spätere Zeile („Gleicher Name wie Zeile 2.“).

### Import-Label und Gruppe

Jede neu angelegte und jede zusammengeführte Person erhält das Label **Import vom TT.MM.JJJJ** (mit dem Datum des Imports) in der Label-Gruppe **Importe**. Gibt es das Label am selben Tag schon, wird es wiederverwendet. Dazu legt das Programm eine **gespeicherte Gruppe** mit demselben Namen an (Filter: Label = „Import vom TT.MM.JJJJ“), siehe [Gruppen](13-gruppen.md). So finden Sie alle Betroffenen später wieder. Gibt es schon die Gruppe dieses Imports (gleicher Name, Filter auf das Import-Label), bleibt sie bestehen und die Zusammenfassung nennt sie „ergänzt“. Hat eine gleichnamige gespeicherte Gruppe einen anderen Filter, bleibt sie unverändert; die Zusammenfassung schreibt dann, dass die Gruppe schon besteht und nicht verändert wurde, und der Bericht weist darauf hin.

Nach dem Übernehmen steht in der Zusammenfassung, wie viele Personen neu angelegt und wie viele zusammengeführt wurden. **Gruppe öffnen** zeigt die Personen des Imports in den Adressen.

### Rückgängig

Unmittelbar vor dem Übernehmen legt das Programm eine Sicherung an. Nach dem Import steht neben **Gruppe öffnen** der Knopf **Rückgängig**: Nach einer Rückfrage ist die Adresskartei wieder auf dem Stand vor dem Import.

**Rückgängig** gibt es nur bis zur nächsten Änderung in der Datei. Sobald Sie etwas speichern, ändern oder löschen, verschwindet das Angebot, damit nicht spätere Arbeit verloren geht. Klicken Sie danach (zum Beispiel, weil jemand anderes die Datei geändert hat) auf **Rückgängig**, erscheint der Hinweis „Rückgängig ist nicht mehr möglich, die Datei wurde seither geändert.“ und der Knopf verschwindet. Prüfen Sie den Import deshalb gleich danach. Wollen Sie später doch zurück, hilft die Sicherung unter **Einstellungen** › **Datensicherung** (siehe [Datensicherung](16-datensicherung.md)); alles, was Sie seither geändert haben, geht dabei verloren. Wegen der Aufbewahrung bleibt die Sicherung dort aber nur etwa bis zum übernächsten Arbeitstag einzeln erhalten.
