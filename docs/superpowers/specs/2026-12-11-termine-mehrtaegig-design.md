# Mehrtägige Termine – Design (kurz)

**Wunsch (Sekretariat):** Anlässe optional über mehrere Tage, aber an den ersten Tag gebunden. Auf die Nachfrage „also sind das Termine?“: „ja, wie Sitzungen“.

**Absicht:** Ein mehrtägiger Anlass (z.B. eine zweitägige LAP) bleibt **ein** Termin mit einer Teilnehmerliste und einem Häkchen „Anwesend“. Er zeigt seine Dauer, wird aber überall nach dem ersten Tag eingeordnet.

## Ziele
- Neues freiwilliges Feld **Letzter Tag** (Datum) im Termin, gespeichert als `appointments.end_date` (ISO), Migration 0007.
- Anzeige in der Termine-Liste und auf der Personenseite: „14.–15.03.“ im selben Monat, sonst „30.03.–02.04.“, danach wie bisher „ganztags“ bzw. die Uhrzeiten. Die Uhrzeiten bedeuten „Von am ersten Tag, Bis am letzten Tag“.
- Jahr, Reihenfolge, Spaltenkopf im Teilnahme-Export („TT.MM. Name“) und Personenseite richten sich nach dem ersten Tag.
- Gesamtexport: Spalte **Letzter Tag** nach **Datum**.

## Nicht-Ziele
- Keine Anwesenheit pro Tag, keine Wiederholung über Tage, keine Kalenderansicht.

## Regeln
- **Letzter Tag** braucht ein **Datum**: sonst „Der letzte Tag braucht ein Datum.“
- **Letzter Tag** vor dem Datum: „Der letzte Tag liegt vor dem Datum.“
- Gleich wie das Datum: wird als eintägig gespeichert (leer).
- Der letzte Tag darf im Folgejahr liegen (Anlass über Silvester); das Jahr des Termins bleibt das des ersten Tages.
- Beim Übertragen ins nächste Jahr bleibt er wie das Datum leer.

## Ansätze
- **Feld „Letzter Tag“ (gewählt):** liest sich natürlich, kein Zählen.
- Feld „Anzahl Tage“: verworfen, man müsste rechnen, und das Datum des letzten Tages ist, was man im Kalender sieht.
- Mehrere verknüpfte Termine pro Tag: verworfen, widerspricht „an den ersten Tag binden“ und verdoppelt die Teilnehmerlisten.

## Entscheide des Builders
- Name „Letzter Tag“ statt „bis“, weil **Von**/**Bis** schon die Uhrzeiten bezeichnen (Formular und Gesamtexport).
- Eigene Migration 0007 statt Ergänzung von 0006, damit bereits migrierte Testdateien sauber nachziehen.
