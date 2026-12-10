# Personen zu einer bestehenden Datei importieren – Design

## Anlass

Wunsch des Sekretariats (nach 0.10.0): Er will eine Excel-Liste der Prüfungsexperten importieren, einmalig, etwa 80 Personen. Ein Teil davon ist schon in der Adresskartei. Aus seinen Worten:

- „Kann das Programm mich fragen, welche es zusammenführen will?“
- Die importierten Personen sollen in eine Gruppe „Import vom (Datum)“.
- Die Spalte **B/C** (Werte B, C, B+C) nennt die Fachrichtungen, die der Experte prüfen kann. Daraus sollen die Labels **Bäckerei** und **Confiserie** der bestehenden Label-Gruppe **Experten** werden.

Spalten der Liste (fiktives Beispiel aus seiner Mail):

`B/C · ANREDE · NAME · VORNAME · Bemerkungen · STRASSE · PLZ · ORT · Natel · Telefon · Mitglied Verband · Mail · Geburtsdatum · AHV Nummer`

Beispielwerte: `B · Herr · Huber · Kasper · Bäcker-Konditor · Bestrasse 25 · 1234 · St.Gallen · 079 132 23 45 · (leer) · TG · …@bluewin.ch · 18.09.1987 · 756.1234.56.78`

## Ziele

- Eine Liste mit Personen (ohne Betriebe) lässt sich in eine Datei mit Daten importieren.
- Vor dem Übernehmen entscheidet das Sekretariat pro gleichnamiger Person: neu anlegen oder mit der bestehenden zusammenführen.
- Eine Spalte mit Kürzeln wird zu Labels, ohne dass Label-Namen im Code stehen.
- Alle betroffenen Personen sind danach über eine Gruppe „Import vom TT.MM.JJJJ“ auffindbar.
- Personen haben neu **Geburtsdatum** und **AHV-Nummer**.

## Nicht-Ziele

- Kein Import von Betrieben in eine bestehende Datei (Betriebe abgleichen ist eine andere Aufgabe).
- Kein automatisches Zusammenführen ohne Rückfrage.
- Keine unscharfe Namenssuche (Tippfehler); dafür gibt es später die Seite **Doppelungen**.
- Keine Mitgliedschaften für importierte Personen (Experten sind nicht automatisch Mitglieder).

## Anti-Ziele

- Bestehende Angaben einer Person werden still überschrieben.
- Ein halber Import bleibt in der Datei (es gilt: alles oder nichts, mit Rückgängig).
- Eine AHV-Nummer erscheint in Logs, im Problembericht oder in Diagnosedaten.

## Ansätze

| Ansatz | Kurz | Abwägung |
|---|---|---|
| **A. Zweite Betriebsart der Seite Excel-Import (gewählt)** | Gleiche Seite, Wahl „Neue Datei füllen“ / „Personen hinzufügen“, dazu ein Abgleich-Schritt | Nutzt Dateiwahl, Spaltenzuordnung, Vorschau, Bericht, Sicherung und Rückgängig. Die Seite wird etwas umfangreicher. |
| B. Eigene Seite „Personen hinzufügen“ | Getrennter Ablauf | Klarer zu erklären, aber doppelte Logik für einen einmaligen Zweck. |
| C. Wir importieren die Datei für ihn | – | Ausgeschlossen: Die Daten sind privat und bleiben beim Verein. |

Reto hat A gewählt (2026-12-10), mit einer allgemeinen Zuordnung „Spaltenwerte → Labels“.

## Entscheide

### 1. Neue Felder bei Personen (Migration `0006`, gemeinsam mit `appointments.group_name` aus dem Termine-Nachtrag)

```sql
ALTER TABLE persons ADD COLUMN birth_date TEXT;   -- ISO
ALTER TABLE persons ADD COLUMN ahv_number TEXT;   -- '756.1234.5678.97'
```

- Im Personenformular unter den Kontaktangaben: **Geburtsdatum** (`DateInput`) und **AHV-Nummer**.
- AHV-Nummer: Eingabe mit oder ohne Punkte; gespeichert wird `756.XXXX.XXXX.XX`. Stimmt Länge, Präfix 756 oder Prüfziffer (EAN-13) nicht, erscheint ein Hinweis („AHV-Nummer scheint nicht gültig zu sein.“). Gespeichert wird trotzdem, wie eingegeben. *Unser Vorschlag:* Das Sekretariat kann eine Nummer aus einem Papierformular übernehmen, auch wenn sie falsch abgeschrieben ist, und sie später berichtigen.
- Die AHV-Nummer fliesst nicht in `search_text` (keine Suche danach). *Unser Vorschlag.*
- Logs und Problembericht enthalten nie Personendaten; das gilt schon heute und bleibt so. Ein Test prüft, dass `ahv_number` im Diagnose-/Problembericht-Pfad nicht vorkommt.
- `PersonInput`, Repo, DTOs, `export_full.rs` (Spalten „Geburtsdatum“ TT.MM.JJJJ, „AHV-Nummer“), Beispieldaten ohne AHV-Nummer (fiktive Nummern sehen echt aus).
- Zusammenführen zweier bestehender Personen (`duplicates::merge`, Seite **Doppelungen**): Geburtsdatum und AHV-Nummer werden wie die übrigen Felder behandelt.
- Die Felder erscheinen nur im **Gesamtexport**, nicht in Adresslisten, Serienbrief- oder Termine-Exporten. *Unser Vorschlag.*
- Migration macht die Datei für 0.10.x unlesbar; bekannte Meldung, Sicherung vor der Migration besteht.

### 2. Betriebsart „Personen hinzufügen“

Oben auf der Seite **Excel-Import** eine Wahl:

```
Was möchten Sie importieren?
(•) Neue Datei füllen – Mitgliederliste mit Betrieben, nur in eine leere Datei
( ) Personen hinzufügen – zu den bestehenden Adressen, z.B. eine Expertenliste
```

- Die bestehende Meldung für ältere Programmversionen genügt; keine zusätzliche Oberfläche.
- Ist die Datei nicht leer, ist „Personen hinzufügen“ vorgewählt und „Neue Datei füllen“ gesperrt (mit dem bestehenden Hinweis).
- Im Modus „Personen hinzufügen“ entsteht pro Datenzeile eine Person. Spalten, die Betriebe betreffen (Firma, OBC-ID, Kategorie-Spalten, Betriebsfelder), stehen in der Zuordnung nicht zur Wahl; eine Spalte „Firma“ in der Datei wird ignoriert und im Bericht einmal erwähnt.
- Zeilen ohne Nachname werden übersprungen (Bericht).
- Es entsteht **keine Mitgliedschaft**.
- Technisch: eigener Plan (`PersonsPlan`) neben `ImportPlan`; Lesen der Zellen über `RowCtx` und die bestehenden Werte-Regeln. Übernehmen in einer Transaktion, vorher Sicherung, danach **Rückgängig** wie heute (`import_undo`).

### 3. Spaltenzuordnung

Neue Felder und Kopfzeilen (ohne Gross/Klein):

| Kopfzeile | Feld |
|---|---|
| anrede | Anrede (`persons.salutation`) |
| natel | Mobiltelefon |
| geburtsdatum | Geburtsdatum |
| ahv nummer, ahv-nummer, ahv-nr. | AHV-Nummer |
| (frei wählbar) | **Labels aus Werten** |
| (frei wählbar) | **In Bemerkungen** |

Bestehend und passend: name, vorname, strasse, plz, ort, telefon, mail, bemerkungen.

- **In Bemerkungen**: Der Inhalt kommt als Zeile „{Kopfzeile}: {Wert}“ in die Bemerkungen. Für „Mitglied Verband“ vorbelegt (Kantonalverband; das Sekretariat will ihn nur als Info behalten). Mehrere Spalten dürfen dieses Feld haben (Ausnahme von „erste Spalte gilt“).
- Geburtsdatum wird mit den bestehenden Datumsregeln gelesen (Excel-Datum oder „18.09.1987“).

### 4. Labels aus Werten

Wird eine Spalte **Labels aus Werten** zugeordnet, zeigt die Seite darunter eine Tabelle aller vorkommenden Werte mit Anzahl:

```
Spalte „B/C“ → Labels
  Wert   Zeilen   Labels
  B        41     [Experten: Bäckerei ×]            [+]
  C        12     [Experten: Confiserie ×]          [+]
  B+C      27     [Experten: Bäckerei ×] [Experten: Confiserie ×] [+]
  (leer)    0
```

- Zur Wahl stehen bestehende Labels, die für Personen gelten (Label-Gruppen „Personen“ oder „beide“). Neue Labels legt man wie gewohnt in den Einstellungen an.
- Werte werden ohne Gross/Klein und ohne Leerzeichen verglichen, also „b + c“ = „B+C“. *Unsere Wahl.*
- Vorschlag ohne Zutun: Ein Wert, der genau wie ein Label heisst, ist vorbelegt. Weitere Automatik (B → Bäckerei) gibt es nicht; das Sekretariat ordnet 3 Werte von Hand zu.
- Ein Wert ohne Zuordnung ergibt keinen Hinweis pro Zeile, sondern einen Sammelhinweis („Wert ‚X‘ in 2 Zeilen ohne Label“).
- Nur eine Spalte pro Import darf **Labels aus Werten** sein. *Unsere Vereinfachung.*

### 5. Abgleich mit bestehenden Personen

Nach Zuordnung und Vorschau zeigt die Seite den Schritt **3. Abgleich**. Für jede Zeile, deren Name (`duplicates::name_key`) schon bei einer bestehenden Person vorkommt:

```
3. Abgleich – 9 Personen sind schon in der Adresskartei
  Zeile  In der Liste                         Bestehend                                   Aktion
  4      Kasper Huber, St.Gallen, 18.09.1987  Kasper Huber, St.Gallen (Bäckerei Huber AG) [Zusammenführen ▾]
  11     Klara Müller, Chur                   Klara Müller, Chur  ·  Klara Müller, Bern   [Mit Klara Müller, Chur ▾]
                                                                                           Neu anlegen
```

- Vorgabe: **Zusammenführen**, wenn es genau einen Treffer gibt; bei mehreren Treffern ist **Neu anlegen** vorgewählt und die Auswahl nennt jeden Treffer mit Ort und Betrieb. *Unser Vorschlag:* Bei Unklarheit lieber eine Doppelung, die man später auf der Seite **Doppelungen** zusammenführt, als eine falsche Verschmelzung.
- Paare, die als „keine Doppelung“ markiert sind, betrifft das nicht (sie bestehen nur zwischen bestehenden Personen).
- Gleichnamige Zeilen innerhalb der Datei: beide werden angelegt; der Bericht nennt sie.
- „Alle zusammenführen“ / „Alle neu anlegen“ als zwei Knöpfe über der Liste.
- Die bestehende Person ist kein Link: Ein Seitenwechsel würde den Abgleich verlieren. Stattdessen stehen Ort, Betrieb(e) und Geburtsdatum in der Zeile. *Unsere Wahl.*

**Was Zusammenführen heisst:** Die bestehende Person wird **ergänzt**, nichts wird gelöscht oder verschoben. Das ist nicht `duplicates::merge` (das löscht eine zweite bestehende Person), sondern eine eigene kleine Funktion „Person ergänzen“.

- Abgleich über exakt gleichen `name_key` (Vorname + Nachname). Eine Zeile ohne Vorname trifft nur Personen ohne Vorname. *Unsere Wahl.*
- Eine bestehende Person kann nur von **einer** Zeile ergänzt werden. Treffen mehrere Zeilen dieselbe Person, ist bei der ersten „Zusammenführen“ vorgewählt, bei den weiteren „Neu anlegen“; die Auswahl dieser Person ist dort gesperrt, solange eine andere Zeile sie gewählt hat.

- Leere Felder der bestehenden Person werden aus der Liste gefüllt.
- Verglichen wird nach Vereinheitlichung (Datum als Datum, AHV-Nummer ohne Punkte, Text ohne Gross/Klein und Rand-Leerzeichen).
- Abweichende Werte bleiben **wie bestehend**; der Bericht nennt jede Abweichung („Zeile 4, Telefon: in der Liste 041 234 56 78, behalten 041 999 99 99“).
- **Bemerkungen** werden nicht ersetzt. Jede Zeile aus der Liste (auch „Mitglied Verband: TG“) wird angehängt, ausser sie steht schon in den Bemerkungen. So entstehen bei einem zweiten Import keine Doppelungen.

**Zwischen Vorschau und Übernehmen:** Die Seite schickt beim Übernehmen Modus, Zuordnung, Wert→Label-Tabelle und die Entscheide (Zeilennummer → bestehende Person-ID oder „neu“) mit. Das Programm plant und gleicht neu ab; haben sich die Treffer inzwischen geändert (z.B. Person gelöscht oder umbenannt), bricht es ab: „Die Adresskartei hat sich seit der Vorschau geändert. Bitte erneut prüfen.“
- Labels aus Werten und das Import-Label kommen dazu; bestehende Labels bleiben.

### 6. Import-Label und Gruppe

- Label-Gruppe **Importe** (gilt für Personen), darin das Label **Import vom TT.MM.JJJJ**. Gibt es das Label am selben Tag schon (zweiter Import), wird es wiederverwendet.
- Jede neu angelegte und jede zusammengeführte Person bekommt das Label.
- Dazu eine gespeicherte Gruppe **Import vom TT.MM.JJJJ** mit dem Filter „Label = Import vom TT.MM.JJJJ“, falls es sie noch nicht gibt.
- Danach steht in der Zusammenfassung: „82 Personen: 73 neu angelegt, 9 zusammengeführt. Gruppe ‚Import vom 10.12.2026‘ angelegt.“ mit einem Knopf **Gruppe öffnen**.
- Gibt es die Label-Gruppe **Importe** schon, aber nur für Betriebe, wird sie auf „beide“ erweitert (das nimmt nichts weg); der Bericht nennt es.
- Gibt es schon eine gespeicherte Gruppe mit diesem Namen, bleibt sie unverändert; der Bericht nennt es.
- Label und Gruppe kann das Sekretariat später wie jede andere löschen.

### 6b. Rückgängig

- Wie heute: Sicherung unmittelbar vor dem Übernehmen, **Rückgängig** spielt sie zurück.
- Neu, weil die Datei schon Daten hat: Das Angebot verschwindet bei der nächsten Änderung in der Datei (jede schreibende Aktion vergisst die Import-Sicherung). So kann Rückgängig keine spätere Arbeit verwerfen. Die Rückfrage lautet: „Import rückgängig machen? Die Adresskartei wird auf den Stand vor dem Import zurückgesetzt.“

### 7. Handbuch und Bilder

- Kapitel 17 (Excel-Import) bekommt einen Abschnitt „Personen hinzufügen“ (Sie-Form): Betriebsart, Labels aus Werten, Abgleich, Import-Gruppe.
- Kapitel zur Person: neue Felder Geburtsdatum und AHV-Nummer.
- Bildschirmfoto: neues Motiv „Abgleich“ in `e2e/specs/90-bildschirmfotos.e2e.mjs`; dafür erzeugt `musterliste.rs` eine fiktive Expertenliste (`testdaten/expertenliste.xlsx`) mit einigen Namen, die in den Beispieldaten vorkommen.

### 8. Version

Neue Funktion und Migration → Minor (0.11.0), zusammen mit den Termine-Wünschen derselben Mail, falls diese bis dahin fertig sind.

## Rückfragen ans Sekretariat (beantwortet 2026-12-10)

- **Mitglied Verband** (Werte wie „TG“, „kein Mitglied“) ist der Kantonalverband. „Ich brauche ihn eigentlich nicht, möchte die Info aber behalten“ → Bemerkungen („Mitglied Verband: TG“), wie in Abschnitt 3 vorgesehen.

## Dem Bauer überlassen

- Aufteilung in Dateien und Komponenten, Namen der Commands.
- Ob der Abgleich Teil der Vorschau-Antwort ist oder ein eigener Command.
- Darstellung der Label-Auswahl (vorhandene `MultiSelect` nutzen).
