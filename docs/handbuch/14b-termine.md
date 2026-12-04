# Termine

Auf der Seite **Termine** führen Sie die Termine des Jahres: Sitzungen, Prüfungen und Anlässe. Zu jedem Termin halten Sie fest, wer eingeladen war, wer anwesend war, ob das Honorar überwiesen und das Protokoll versendet ist. Was noch zu tun ist, sehen Sie auf einen Blick.

<!-- Bild termine.png folgt nach dem Bildschirmfoto-Lauf -->

## Jahr wählen

Oben rechts wählen Sie das **Jahr**. Die Liste zeigt die Termine dieses Jahres, Termine ohne Datum zuerst unter **Datum offen**. Hinter jedem Termin steht, wie viel noch offen ist („3 offen“), oder ein Häkchen, wenn alles erledigt ist.

## Termin anlegen

Geben Sie links unter der Liste einen Namen in **Neuer Termin** ein und klicken Sie auf **Anlegen**. Der Termin ist danach ausgewählt, und rechts füllen Sie die Angaben aus. Änderungen werden gespeichert, sobald Sie ein Feld verlassen.

## Angaben zum Termin

- **Name:** zum Beispiel „Vorstandssitzung März“.
- **Art:** „Prüfung“, „Anlass“ oder eine eigene Art. Bleibt das Feld leer, ist es eine Sitzung. Die Arten pflegen Sie unter **Einstellungen** › **Listen und Labels** im Tab **Termin-Arten** (siehe [Listen und Labels](15-listen-und-labels.md)).
- **Repetitiv:** Kreuzen Sie das an, wenn der Termin jedes Jahr wiederkehrt. Solche Termine kommen beim Übertragen ins nächste Jahr mit (siehe unten).
- **Datum:** im Format TT.MM.JJJJ. Das Datum muss im gewählten Jahr liegen, sonst erscheint „Das Datum liegt nicht im Jahr …“. Ohne Datum steht der Termin unter **Datum offen**.
- **Von** und **Bis:** die Uhrzeit im Format HH:MM. Die Endzeit darf nicht vor der Startzeit liegen.
- **Ganztags:** Mit diesem Häkchen entfallen die Uhrzeiten; **Von** und **Bis** werden geleert und gesperrt.
- **Ort**
- **Reservation bestätigt:** Haken Sie das ab, sobald der Raum oder Ort reserviert ist. Bis dahin zählt die Reservation als offen.
- **Bemerkungen**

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

## Eigene Kontrollkästchen

Für Dinge, die zum ganzen Termin gehören, legen Sie unter **Eigene Kontrollkästchen** eigene Punkte an, zum Beispiel „Apéro bestellt“. Geben Sie den Namen in **Neues Kontrollkästchen** ein und klicken Sie auf **Hinzufügen**. Haken Sie den Punkt ab, wenn er erledigt ist. Das **×** löscht den Punkt wieder. Jeden Namen gibt es pro Termin nur einmal.

## Was noch offen ist

Über der Liste steht eine Übersicht, zum Beispiel „Offen: Einladung 4 · Honorar 2“. Gezählt werden **Reservation**, **Einladung**, **Honorar**, **Protokoll** und **Kontrollkästchen**. Klicken Sie auf einen Punkt, zeigt die Liste nur noch die Termine, bei denen dieser Punkt offen ist. Ein zweiter Klick hebt den Filter auf. Ist alles erledigt, steht dort „Nichts offen.“

## Mails an die Teilnehmer

Im Abschnitt **Mails** wählen Sie bei **An:**, wer die Mail erhält: **Alle Teilnehmer**, **Eingeladene**, **Anwesende** oder **Protokoll offen** (alle, bei denen **Protokoll versendet** noch fehlt). Mit **Mails kopieren** legen Sie die Adressen in die Zwischenablage, **Mail schreiben** öffnet das Mailprogramm. Sind es zu viele Adressen für das Mailprogramm, kopieren Sie sie. Personen ohne Mailadresse werden unter „Ohne Mail“ aufgezählt.

## Ins nächste Jahr übertragen

Oben rechts steht **Ins Jahr … übertragen** (zum Beispiel **Ins Jahr 2027 übertragen**). Das Programm fragt nach, wie viele Termine übertragen werden, und legt sie im nächsten Jahr an.

- **Übertragen** werden nur Termine mit dem Häkchen **Repetitiv**: mit Name, Art, Ort, den Teilnehmern und den Namen der eigenen Kontrollkästchen.
- **Leer** bleiben alle Häkchen der Teilnehmer, die Kontrollkästchen (nicht abgehakt), Datum, Uhrzeit, Reservation und Bemerkungen. Das Datum tragen Sie im neuen Jahr selbst ein.
- **Einmalige Termine**, etwa ein Jubiläum, bleiben im alten Jahr.

Sie können jederzeit nochmals auf **Ins Jahr … übertragen** klicken, zum Beispiel nachdem Sie einen weiteren Termin als repetitiv markiert haben. Dann kommt nur dazu, was im neuen Jahr noch fehlt; bereits übertragene Termine bleiben unverändert.

## Termin löschen

**Termin löschen** entfernt den Termin mit allen Häkchen, nach einer Rückfrage.
