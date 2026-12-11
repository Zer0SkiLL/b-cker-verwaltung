-- Personen-Import und Termine-Gruppen: drei neue Spalten, alle zunächst leer.
--
-- `persons.birth_date`: Geburtsdatum als ISO-Text (JJJJ-MM-TT), leer = unbekannt.
-- `persons.ahv_number`: AHV-Nummer. Sensibel: nie in Logs, Problemberichten, Diagnosedaten,
--   `search_text` oder Adress- und Termine-Exporten; nur im Gesamtexport.
-- `appointments.group_name`: Gruppe des Termins als Freitext, leer = keine Gruppe.

ALTER TABLE persons ADD COLUMN birth_date TEXT;
ALTER TABLE persons ADD COLUMN ahv_number TEXT;
ALTER TABLE appointments ADD COLUMN group_name TEXT;
