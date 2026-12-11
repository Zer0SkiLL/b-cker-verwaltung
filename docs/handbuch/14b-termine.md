# Termine

Auf der Seite **Termine** führen Sie die Termine des Jahres: Sitzungen, Prüfungen und Anlässe. Zu jedem Termin halten Sie fest, wer eingeladen war, wer anwesend war, ob das Honorar überwiesen und das Protokoll versendet ist. Was noch zu tun ist, sehen Sie auf einen Blick.

![Die Seite Termine](bilder/termine.png)

## Jahr wählen

Oben rechts wählen Sie das **Jahr**. Die Liste zeigt die Termine dieses Jahres, Termine ohne Datum zuerst unter **Datum offen**. Hinter jedem Termin steht, wie viel noch offen ist („3 offen“), oder ein Häkchen, wenn alles erledigt ist. Haben Sie Termine in Gruppen eingeteilt, sieht die Liste etwas anders aus (siehe den Abschnitt „Gruppen“ weiter unten).

## Termin anlegen

Geben Sie links unter der Liste einen Namen in **Neuer Termin** ein und klicken Sie auf **Anlegen**. Der Termin ist danach ausgewählt, und rechts füllen Sie die Angaben aus. Änderungen werden gespeichert, sobald Sie ein Feld verlassen.

## Angaben zum Termin

- **Name:** zum Beispiel „Vorstandssitzung März“.
- **Art:** „Prüfung“, „Anlass“ oder eine eigene Art. Bleibt das Feld leer, ist es eine Sitzung. Die Arten pflegen Sie unter **Einstellungen** › **Listen und Labels** im Tab **Termin-Arten** (siehe [Listen und Labels](15-listen-und-labels.md)).
- **Gruppe:** Damit fassen Sie zusammengehörige Termine zusammen, zum Beispiel alle Lehrabschlussprüfungen unter „LAP“ (siehe den Abschnitt „Gruppen“ weiter unten). Leer heisst: ohne Gruppe.
- **Repetitiv:** Kreuzen Sie das an, wenn der Termin jedes Jahr wiederkehrt. Solche Termine kommen beim Übertragen ins nächste Jahr mit (siehe unten).
- **Datum:** im Format TT.MM.JJJJ. Das Datum muss im gewählten Jahr liegen, sonst erscheint „Das Datum liegt nicht im Jahr …“. Ohne Datum steht der Termin unter **Datum offen**.
- **Letzter Tag:** nur bei Terminen über mehrere Tage, etwa einer zweitägigen LAP, im Format TT.MM.JJJJ. Der Termin bleibt ein einziger Termin mit einer Teilnehmerliste; eingeordnet wird er überall beim ersten Tag (**Datum**). Die Liste zeigt dann zum Beispiel „14.–15.03.“. Der letzte Tag braucht ein Datum und darf nicht davor liegen. Bleibt das Feld leer, dauert der Termin einen Tag.
- **Von** und **Bis:** die Uhrzeit im Format HH:MM. Die Endzeit darf nicht vor der Startzeit liegen. Bei mehrtägigen Terminen gilt **Von** für den ersten und **Bis** für den letzten Tag.
- **Ganztags:** Mit diesem Häkchen entfallen die Uhrzeiten; **Von** und **Bis** werden geleert und gesperrt.
- **Ort**
- **Reservation bestätigt:** Haken Sie das ab, sobald der Raum oder Ort reserviert ist. Bis dahin zählt die Reservation als offen.
- **Bemerkungen**

## Gruppen

Mit **Gruppe** bringen Sie Ordnung in ein Jahr mit vielen Terminen: Alle Termine mit derselben Gruppe stehen in der Liste zusammen. Diese Termin-Gruppen haben nichts mit den gespeicherten Gruppen auf der Seite **Adressen** zu tun (siehe [Gruppen](13-gruppen.md)).

- Gruppe vergeben: Tippen Sie im Termin bei **Gruppe** einen Namen ein, zum Beispiel „LAP“ oder „Vorstand“. Das Feld schlägt Gruppen vor, die Sie schon verwendet haben. Die Gruppe wird gespeichert, sobald Sie das Feld verlassen. Leer lassen heisst: ohne Gruppe.
- Schreibweise: Gibt es „LAP“ schon, und Sie tippen „lap“, übernimmt das Programm die bestehende Schreibweise „LAP“. So entstehen nie zwei Abschnitte für dieselbe Gruppe.
- Liste: Für jede Gruppe gibt es einen eigenen Abschnitt mit dem Namen und der Anzahl Termine, zum Beispiel „▾ LAP (3)“, dazu „N offen“ oder ein Häkchen. Die Abschnitte sind alphabetisch geordnet, **Ohne Gruppe** steht zuletzt. In jedem Abschnitt stehen die Termine ohne Datum zuerst unter **Datum offen**. Ein Klick auf die Kopfzeile klappt den Abschnitt zu oder wieder auf. Beim Start des Programms sind alle Abschnitte offen; was Sie zuklappen, bleibt zugeklappt, bis Sie das Programm schliessen. Hat das Jahr keinen Termin mit Gruppe, gibt es keine Abschnitte.
- Filter: Der Filter über der Liste (siehe „Was noch offen ist“) gilt in allen Abschnitten. Abschnitte ohne passenden Termin verschwinden dann.
- **Neuer Termin:** Er bekommt keine Gruppe, auch wenn gerade ein Termin einer Gruppe ausgewählt ist. Er erscheint im Abschnitt **Ohne Gruppe**; war dieser zugeklappt, klappt er von selbst auf.
- Umbenennen: Eine Gruppe benennen Sie um, indem Sie das Feld **Gruppe** in jedem ihrer Termine ändern.
- Ins nächste Jahr: Beim Übertragen kommt die Gruppe mit (siehe unten).

## Teilnehmer hinzufügen

Im Abschnitt **Teilnehmer** tippen Sie im Feld **Person, Team oder Gruppe hinzufügen…** ein paar Buchstaben. Die Liste bietet **Personen**, **Teams** und **Gruppen** an. Wählen Sie einen Eintrag und klicken Sie auf **Hinzufügen**.

- Bei einer Person kommt diese Person dazu.
- Bei einem Team kommen alle Mitglieder des Teams dazu.
- Bei einer Gruppe kommen alle Personen der Gruppe dazu. Gruppen mit Betrieben nehmen die Person, die Sie unter **Empfänger…** für den Betrieb festgelegt haben. Betriebe ohne gewählte Person werden übersprungen.

Nach dem Hinzufügen steht eine Meldung da, zum Beispiel „5 hinzugefügt, 2 waren schon dabei, 2 Betriebe ohne Person übersprungen“. Wer schon dabei ist, wird nicht doppelt eingetragen. Mit **Entfernen** nehmen Sie eine Person wieder aus dem Termin; die Person selbst bleibt bestehen. Hat die Person schon ein Häkchen (zum Beispiel bei **Eingeladen**), fragt das Programm vorher nach, weil die Häkchen mit dem Eintrag verloren gehen.

## Die vier Häkchen

Die Tabelle hat pro Person vier Spalten, die Sie von links nach rechts abhaken:

1. **Eingeladen**
2. **Anwesend:** erst möglich, wenn die Person eingeladen ist.
3. **Honorar überwiesen:** erst möglich, wenn die Person anwesend war.
4. **Protokoll versendet:** unabhängig von den anderen, auch für Personen, die nicht anwesend waren.

Solange die Voraussetzung fehlt, steht in der Zelle ein „–“. Nehmen Sie ein Häkchen weg, verschwinden die davon abhängigen: Ohne **Eingeladen** gibt es kein **Anwesend** und kein **Honorar überwiesen**. War das Honorar schon als überwiesen markiert, fragt das Programm vorher nach („Honorar ist als überwiesen markiert. Trotzdem entfernen?“).

Wurde eine Person später gelöscht, bleibt sie in den alten Terminen mit ihrem Namen stehen, grau dargestellt.

### Alle anwählen

Über jeder der vier Spalten steht in der Kopfzeile ein Kästchen. Damit setzen oder entfernen Sie das Häkchen für alle Personen des Termins auf einmal. Das ist praktisch, wenn fast alle dabei waren: Wählen Sie erst alle an und nehmen Sie dann die Fehlenden einzeln weg.

- Das Kästchen ist gesetzt, wenn bei allen Personen, bei denen das Häkchen möglich ist, schon eines steht. Es ist halb gefüllt, wenn es nur bei einigen so ist, sonst leer.
- Anwählen gilt für dieselben Regeln wie einzeln: **Anwesend** setzt das Programm nur bei Eingeladenen, **Honorar überwiesen** nur bei Anwesenden. Alle anderen Personen bleiben unverändert. Gibt es niemanden, bei dem das Häkchen möglich wäre, ist das Kästchen gesperrt.
- Abwählen entfernt auch die davon abhängigen Häkchen. Wenn dabei bei einer oder mehreren Personen das Honorar als überwiesen markiert war, fragt das Programm einmal nach: „Bei 3 Personen ist das Honorar als überwiesen markiert. Trotzdem entfernen?“ Mit **Entfernen** bestätigen Sie, mit **Abbrechen** bleibt alles, wie es war.
- Ist die Datei nur lesend geöffnet, sind die Kästchen gesperrt.

## Eigene Kontrollkästchen

Für Dinge, die zum ganzen Termin gehören, legen Sie unter **Eigene Kontrollkästchen** eigene Punkte an, zum Beispiel „Apéro bestellt“. Geben Sie den Namen in **Neues Kontrollkästchen** ein und klicken Sie auf **Hinzufügen**. Haken Sie den Punkt ab, wenn er erledigt ist. Das **×** löscht den Punkt wieder. Jeden Namen gibt es pro Termin nur einmal.

## Was noch offen ist

Über der Liste steht eine Übersicht, zum Beispiel „Offen: Einladung 4 · Honorar 2“. Gezählt werden **Reservation**, **Einladung**, **Honorar**, **Protokoll** und **Kontrollkästchen**. Klicken Sie auf einen Punkt, zeigt die Liste nur noch die Termine, bei denen dieser Punkt offen ist. Ein zweiter Klick hebt den Filter auf. Ist alles erledigt, steht dort „Nichts offen.“

## Mails an die Teilnehmer

Im Abschnitt **Mails** wählen Sie bei **An:**, wer die Mail erhält: **Alle Teilnehmer**, **Eingeladene**, **Anwesende** oder **Protokoll offen** (alle, bei denen **Protokoll versendet** noch fehlt). Mit **Mails kopieren** legen Sie die Adressen in die Zwischenablage, **Mail schreiben** öffnet das Mailprogramm. Sind es zu viele Adressen für das Mailprogramm, kopieren Sie sie. Personen ohne Mailadresse werden unter „Ohne Mail“ aufgezählt.

## Ins nächste Jahr übertragen

Oben rechts steht **Ins Jahr … übertragen** (zum Beispiel **Ins Jahr 2027 übertragen**). Das Programm fragt nach, wie viele Termine übertragen werden, und legt sie im nächsten Jahr an.

- **Übertragen** werden nur Termine mit dem Häkchen **Repetitiv**: mit Name, Art, **Gruppe**, Ort, den Teilnehmern und den Namen der eigenen Kontrollkästchen.
- **Leer** bleiben alle Häkchen der Teilnehmer, die Kontrollkästchen (nicht abgehakt), Datum, letzter Tag, Uhrzeit, Reservation und Bemerkungen. Das Datum tragen Sie im neuen Jahr selbst ein.
- **Einmalige Termine**, etwa ein Jubiläum, bleiben im alten Jahr.

Sie können jederzeit nochmals auf **Ins Jahr … übertragen** klicken, zum Beispiel nachdem Sie einen weiteren Termin als repetitiv markiert haben. Dann kommt nur dazu, was im neuen Jahr noch fehlt; bereits übertragene Termine bleiben unverändert.

## Teilnahme exportieren

Wer war an welchen Terminen dabei? Das zeigt eine Tabelle für das ganze Jahr. Wählen Sie oben das **Jahr** und klicken Sie auf **Teilnahme exportieren…**. Das Programm fragt nach dem Speicherort; vorgeschlagen ist der Dateiname „Teilnahme 2027.xlsx“ (mit dem gewählten Jahr). Gibt es im Jahr keinen Termin, ist der Knopf gesperrt.

Die Excel-Datei hat ein Blatt „Teilnahme 2027“:

- **Zeilen:** Jede Person, die im Jahr bei mindestens einem Termin vorkommt, alphabetisch nach Nachname und Vorname. Personen, die später gelöscht wurden, stehen mit ihrem gespeicherten Namen in der Spalte Nachname.
- **Spalten:** Nachname und Vorname, dann ein Termin pro Spalte in der Reihenfolge der Liste, also nach Gruppen geordnet. Die Spaltenüberschrift lautet „TT.MM. Name“, bei Terminen ohne Datum nur der Name. Gibt es Gruppen, steht über den Überschriften eine Zeile mit dem Namen der Gruppe. Ganz rechts steht die Spalte **Anwesend total** mit der Anzahl Termine, an denen die Person anwesend war.
- **Zellen:** „anwesend“, wenn bei **Anwesend** ein Häkchen steht; sonst „eingeladen“, wenn die Person eingeladen war; sonst leer, auch wenn sie bei diesem Termin gar nicht aufgeführt ist. **Honorar überwiesen** und **Protokoll versendet** erscheinen nicht.

Die AHV-Nummer ist nie in dieser Tabelle.

## Termin löschen

**Termin löschen** entfernt den Termin mit allen Häkchen, nach einer Rückfrage.
