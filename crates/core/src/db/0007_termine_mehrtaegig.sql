-- Mehrtägige Termine: letzter Tag als ISO-Text (JJJJ-MM-TT), leer = eintägig.
-- Eingeordnet (Jahr, Reihenfolge, Exporte) wird weiterhin nach `date`, dem ersten Tag.

ALTER TABLE appointments ADD COLUMN end_date TEXT;
