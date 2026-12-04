-- Termine (Sitzungen, Prüfungen, Anlässe) mit Teilnehmern und eigenen Kontrollkästchen.
--
-- Die Art eines Termins ist ein Listeneintrag (`appointment_kind`). SQLite kann den `CHECK` von
-- `lookup_values.kind` nicht ändern, darum wird die Tabelle neu aufgebaut (Vorgehen „ALTER TABLE“
-- der SQLite-Doku). Der Migrationsläufer schaltet dafür die Fremdschlüssel aus und prüft danach
-- alle Verweise. Die IDs bleiben gleich, die Verweise der anderen Tabellen also gültig.

CREATE TABLE lookup_values_new (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('org_type', 'function', 'membership_category', 'cantonal_association', 'appointment_kind')),
    name TEXT NOT NULL,
    sort INTEGER NOT NULL DEFAULT 0,
    UNIQUE (kind, name)
);
INSERT INTO lookup_values_new (id, kind, name, sort) SELECT id, kind, name, sort FROM lookup_values;
DROP TABLE lookup_values;
ALTER TABLE lookup_values_new RENAME TO lookup_values;

CREATE TABLE appointments (
    id INTEGER PRIMARY KEY,
    year INTEGER NOT NULL,
    name TEXT NOT NULL,
    kind_id INTEGER REFERENCES lookup_values (id) ON DELETE SET NULL,  -- Art; leer = „Sitzung“
    date TEXT,                                 -- ISO, freiwillig (übertragene Termine haben keins)
    time_from TEXT,                            -- 'HH:MM', leer = ganztags oder unbekannt
    time_to TEXT,
    all_day INTEGER NOT NULL DEFAULT 0,
    recurring INTEGER NOT NULL DEFAULT 1,      -- 1 = repetitiv, 0 = einmalig
    location TEXT,
    reservation_confirmed INTEGER NOT NULL DEFAULT 0,
    notes TEXT,
    copied_from_id INTEGER REFERENCES appointments (id) ON DELETE SET NULL
);
CREATE INDEX idx_appointments_year ON appointments (year);

CREATE TABLE appointment_participants (
    id INTEGER PRIMARY KEY,
    appointment_id INTEGER NOT NULL REFERENCES appointments (id) ON DELETE CASCADE,
    person_id INTEGER REFERENCES persons (id) ON DELETE SET NULL,
    person_name TEXT NOT NULL,                 -- Name beim Hinzufügen; bleibt, wenn die Person gelöscht wird
    invited INTEGER NOT NULL DEFAULT 0,
    attended INTEGER NOT NULL DEFAULT 0,
    fee_paid INTEGER NOT NULL DEFAULT 0,
    minutes_sent INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX idx_participants_unique ON appointment_participants (appointment_id, person_id)
    WHERE person_id IS NOT NULL;

CREATE TABLE appointment_checks (
    id INTEGER PRIMARY KEY,
    appointment_id INTEGER NOT NULL REFERENCES appointments (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    done INTEGER NOT NULL DEFAULT 0,
    sort INTEGER NOT NULL DEFAULT 0
);

-- Vorgaben für die neue Liste (gleich wie `defaults::APPOINTMENT_KINDS`).
INSERT INTO lookup_values (kind, name, sort) VALUES
    ('appointment_kind', 'Prüfung', 0),
    ('appointment_kind', 'Anlass', 1);
