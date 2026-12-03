# Teams auf der Personenseite und Logo – Design

## Anlass

Rückmeldung des Sekretariats nach 0.8.0:

1. **Teams bearbeiten** auf der Personenseite öffnet die Seite Teams, aber die Person ist dort vergessen.
2. Oben links soll statt „Bäckervereinigung“ das OBC-Logo stehen.

## Ansätze

- **Auswahlfeld direkt auf der Personenseite (gewählt):** wie bei den Labels, ohne Seitenwechsel.
- Person an die Seite Teams übergeben: bleibt ein Umweg.
- Kästchen für alle Teams: kein Platz für die Rolle.

## Entscheide

- Teams erscheinen als Chips mit Rolle und „×“ zum Entfernen. Darunter: **Team hinzufügen…**, **Rolle (optional)**, **Hinzufügen**. Zur Auswahl stehen nur Teams, in denen die Person noch nicht ist. Gibt es keines, fehlt die Zeile.
- Nur lesend: kein „×“, keine Zeile zum Hinzufügen.
- **Teams bearbeiten** bleibt, für neue Teams und Rollenänderungen.
- Ungespeicherte Eingaben im Personenformular bleiben beim Hinzufügen erhalten.
- Logo: transparente PNG-Datei, auf den Inhalt zugeschnitten, Alternativtext „Ostschweizer Bäcker-Confiseure“. Das Osternest-Zeichen bleibt daneben. Programmsymbol und Installer bleiben unverändert.
- Der Datenkern bleibt unverändert (`add_team_member`, `remove_team_member`).

## Nachtrag (nach dem Test von 0.9.0, noch als Entwurf)

Ohne freies Team blieb auf der Personenseite nur **Teams bearbeiten**, und die Seite Teams kannte die Person nicht. Neu nimmt der Link die Person mit (`{ page: 'teams', personId }`): Ein neues Team nimmt sie direkt auf (**Anlegen und Person hinzufügen**), bei einem bestehenden ist sie vorausgewählt. **← Zurück** führt zur Person.
