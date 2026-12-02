# Mehrere Mails, Empfänger pro Gruppe, doppelte Personen – Design (Teil von 0.8.0)

## Anlass

Rückmeldungen des Sekretariats nach 0.7.0, die noch offen sind:

1. Pro Betrieb lässt sich nur eine Mail erfassen. Weitere Mails landen in den Bemerkungen.
2. In einem Betrieb sind verschiedene Stellen für verschiedene Dinge zuständig. Beim Zusammenstellen einer Gruppe soll das Programm fragen, welche Person oder Mail gilt (bei nur einer: diese). Die Wahl soll sich später ansehen und ändern lassen. Eine in der Gruppe neu eingegebene Mail kommt zum Betrieb.
3. Dieselbe Person ist mehrfach erfasst, wenn sie mehrere Betriebe hat. Gleichnamige Personen sollen sich nach Rückfrage zusammenführen lassen.

Das Sekretariat hat oft nicht die Information, wer genau wofür zuständig ist. Die Lösung darf also nichts verlangen, was er nicht weiss.

Diese Punkte kommen zusammen mit den bisherigen Änderungen (Immog, Kategorie ändern, Spalte „Kt.“, Suchen in Auswahllisten) in Version 0.8.0.

## Wichtig zum Verständnis

Eine **Gruppe** ist ein gespeicherter Filter, keine feste Namensliste. Kommt ein passender Betrieb dazu, ist er automatisch dabei. Die Frage „welche Mail gilt?“ stellt sich deshalb nicht nur einmal beim Speichern, sondern immer wieder, wenn neue Betriebe dazukommen.

Eine Gruppe wird über **Gruppen › Name** geöffnet; das öffnet **Adressen** mit dem Filter. Dort kopiert oder exportiert man die Mails.

## Entscheide

### 1. Mehrere Mails pro Betrieb, je mit eigener Bezeichnung

Ein Betrieb hat eine **Liste von Mailadressen**. Jede Mail hat ein freies Textfeld **Bezeichnung** (freiwillig), z.B. „Rechnung“, „Laden“, „Chef privat“. Beim Tippen schlägt das Feld bereits verwendete Bezeichnungen vor, damit gleiche Dinge gleich heissen. Es gibt keine feste Liste.

Die erste Mail ist die **Hauptmail**. Sie gilt überall, wo nichts anderes gewählt ist (Adressen, Mails kopieren, Export, Gruppen ohne Wahl). Mit **Als Hauptmail** wird eine andere Mail zur ersten.

Skizze Betrieb (Abschnitt Kontakt):

```
Mail          info@beckambach.test        Bezeichnung [ Allgemein      ]  ★ Hauptmail
              laden@beckambach.test       Bezeichnung [ Laden          ]  [Als Hauptmail] [Entfernen]
              buchhaltung@beckambach.test Bezeichnung [ Rechnung       ]  [Als Hauptmail] [Entfernen]
              [+ Weitere Mail]
```

- **Suche:** Auch weitere Mails werden gefunden (Suchfeld in Adressen).
- **Adressen-Liste:** Spalte „Mail“ zeigt die Hauptmail (bzw. die für die Gruppe gewählte, siehe 2).
- **Export Excel/CSV:** Spalte „Mail“ wie in der Liste, neu dahinter „Weitere Mails“ (durch „; “ getrennt). Der Gesamtexport enthält alle Mails mit Bezeichnung.
- **Import:** Mehrere Mails in einer Zelle werden alle übernommen, die erste als Hauptmail. Der Hinweis im Bericht bleibt („Mehrere Mailadressen“), aber nichts mehr kommt in die Bemerkungen.
- **Bereits importierte Dateien:** Unter **Einstellungen › Excel-Import** gibt es einmalig **Weitere Mails aus Bemerkungen übernehmen**. Das Programm nennt die Anzahl Betriebe, fragt nach und verschiebt Zeilen der Form „Weitere Mail: a, b“ aus den Bemerkungen in die Mailliste. Nichts geschieht automatisch.
- **Personen** behalten vorerst eine Mail (nicht verlangt).

### 2. Empfänger pro Gruppe (Weg A: Wahl pro Gruppe und Betrieb)

Für jeden Betrieb in einer Gruppe gibt es **Möglichkeiten**: seine Mails (mit Bezeichnung) und die aktuell verknüpften Personen mit Mail (mit Funktion). Ist es nur eine Möglichkeit, gilt sie ohne Frage.

**Beim Speichern einer Gruppe** (**Als Gruppe speichern**): Haben Betriebe mehrere Möglichkeiten, erscheint der Dialog **Empfänger festlegen**. Er listet nur diese Betriebe. **Später** schliesst ihn; dann gilt bis auf Weiteres die Hauptmail.

```
Empfänger festlegen – Gruppe „Lehrbetriebe GV“
3 Betriebe haben mehrere Mails oder Personen. Wer soll die Mails dieser Gruppe erhalten?

Beck am Bach           ( ) info@beckambach.test – Allgemein (Hauptmail)
                       (•) buchhaltung@beckambach.test – Rechnung
                       ( ) Hans Müller – Inhaber – hans@beckambach.test
                       ( ) Andere Mail: [                    ] Bezeichnung [        ]
Brotkorb Probe         (•) info@brotkorb.test (Hauptmail)
                       ( ) Hanna Müller-Beck – Geschäftsführung – hanna@brotkorb.test
...
                                                          [Später]  [Übernehmen]
```

- **Andere Mail:** Die eingegebene Mail wird beim Betrieb als weitere Mail gespeichert (mit der Bezeichnung) und für diese Gruppe gewählt.
- **Nachträglich ansehen und ändern:** Auf **Gruppen** steht bei jeder Gruppe **Empfänger…** und, falls nötig, „3 offen“. Der gleiche Dialog zeigt dann alle Betriebe mit mehreren Möglichkeiten, die bisherige Wahl vorausgewählt, offene zuoberst.
- **In Adressen mit geöffneter Gruppe:** Die Spalte „Mail“, **Mails kopieren**, **Mail öffnen** und der Export verwenden die gewählten Mails. Sind Betriebe offen, steht oben ein Hinweis „3 Betriebe ohne festgelegten Empfänger – Hauptmail wird verwendet“ mit **Festlegen…**.
- **Wird der Filter in Adressen verändert,** gilt die Wahl der Gruppe weiter für die Betriebe, die sie kennt; wird der Filter als neue Gruppe gespeichert, übernimmt sie die Wahl als Vorschlag.
- **Fällt eine gewählte Möglichkeit weg** (Mail entfernt, Person nicht mehr verknüpft), gilt der Betrieb wieder als offen; es wird die Hauptmail verwendet.
- Ist eine gewählte Person zusätzlich selbst in der Gruppe, kommt ihre Mail nur einmal in die Liste.

### 3. Doppelte Personen zusammenführen

**Finden:** Als gleichnamig gelten Personen mit gleichem Vor- und Nachnamen, ohne Rücksicht auf Gross-/Kleinschreibung, Leerzeichen und Umlaut-Schreibweise („Müller“ = „Mueller“).

- In der Person steht ein Hinweis: „Es gibt 1 weitere Person mit gleichem Namen: Hans Müller (Brotkorb Probe). **Zusammenführen…**“
- Unter **Einstellungen › Doppelte Personen** (neuer Tab) stehen alle gleichnamigen Paare bzw. Gruppen, jeweils mit Betrieben und Ort, und **Zusammenführen…**. Ist es nicht dieselbe Person, merkt sich **Keine Doppelung** das Paar, damit es nicht wieder erscheint.
- Der Import-Bericht nennt die Anzahl gleichnamiger Personen und verweist auf den Tab. Der Import führt nicht selbst zusammen (zwei verschiedene „Hans Müller“ sind möglich).

**Zusammenführen:** Ein Dialog zeigt beide Personen nebeneinander. Pro Feld, in dem sie sich unterscheiden, wählt man den Wert; vorausgewählt ist der ausgefüllte. Bemerkungen werden aneinandergehängt.

```
Personen zusammenführen
                     Hans Müller (Beck am Bach)    Hans Müller (Brotkorb Probe)
Anrede               (•) Herr                       ( ) –
Mail                 (•) hans@beckambach.test       ( ) hmueller@brotkorb.test
Mobile               ( ) –                          (•) 079 000 00 00
Betriebe             Beck am Bach (Inhaber)  +  Brotkorb Probe (Geschäftsführung)
Bemerkungen          werden zusammengefügt

Vorher wird eine Sicherung erstellt.                [Abbrechen]  [Zusammenführen]
```

Nach der Rückfrage gilt in einem Schritt (Transaktion): Verknüpfungen zu Betrieben, Mitgliedschaften, Labels, Teams und Empfänger-Wahlen der Gruppen wandern zur verbleibenden Person; Doppeltes (gleicher Betrieb mit gleicher Funktion, gleiches Label, gleiches Team) wird nur einmal behalten. Die andere Person wird gelöscht. Weil es kein Rückgängig gibt, legt das Programm vorher eine Sicherung an (wie beim Wiederherstellen).

## Nicht-Ziele

- Keine festen Kategorien für Mail-Bezeichnungen.
- Keine mehrfachen Mails bei Personen.
- Kein automatisches Zusammenführen, weder beim Import noch sonst.
- Keine Zusammenführung von Betrieben.
- Keine Änderung an bestehenden Dateien ohne Klick des Benutzers (ausser der neuen, leeren Tabellen durch die Migration).

## Ansätze (Empfänger pro Gruppe)

- **A) Wahl pro Gruppe und Betrieb** – gewählt. Entspricht der Beschreibung des Sekretariats, verlangt kein Vorwissen, offene Betriebe werden sichtbar.
- **B) Zweck an der Mail, Gruppe wählt den Zweck** – verworfen: weniger Klicks, setzt aber Wissen voraus, das oft fehlt. Die freie Bezeichnung aus Punkt 1 hilft trotzdem bei der Wahl in A.

## Vorgaben für die Umsetzung (meine Entscheide, korrigierbar)

- Migration `0004`: Tabelle für weitere Mails (Betrieb, Adresse, Bezeichnung, Reihenfolge), Bezeichnung der Hauptmail beim Betrieb, Tabelle für Empfänger-Wahlen (Gruppe, Betrieb, Wahl: Mail oder Person), Tabelle für „Keine Doppelung“. Die Hauptmail bleibt im bisherigen Feld `organisations.email`, damit Filter, Export und Suche unverändert funktionieren.
- `search_text` des Betriebs enthält alle Mails.
- Alles Schreibende über `Session::write`/`write_mut`; Zusammenführen und Empfänger-Dialog je in einer Transaktion.
- Logik (Gleichnamigkeit, Möglichkeiten pro Betrieb, Auflösung der Gruppen-Mails, Zusammenführen) liegt im Datenkern und ist ohne Oberfläche getestet.
- Handbuch: Kapitel Betrieb, Person, Gruppen, Versand, Import, neuer Abschnitt „Doppelte Personen“; Bildschirmfotos für Mailliste, Empfänger-Dialog und Zusammenführen.

## Offen für den Builder

Darstellung im Detail (Abstände, Reihenfolge der Knöpfe), Namen interner Typen, Aufteilung in Dateien.
