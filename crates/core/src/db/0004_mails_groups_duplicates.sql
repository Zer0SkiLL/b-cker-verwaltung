-- Mehrere Mails pro Betrieb (Hauptmail bleibt in organisations.email), Empfänger pro Gruppe
-- und als „keine Doppelung“ markierte Personenpaare.
ALTER TABLE organisations ADD COLUMN email_label TEXT;

CREATE TABLE organisation_emails (
    id INTEGER PRIMARY KEY,
    organisation_id INTEGER NOT NULL REFERENCES organisations (id) ON DELETE CASCADE,
    address TEXT NOT NULL,
    label TEXT,
    sort INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_organisation_emails_org ON organisation_emails (organisation_id);

CREATE TABLE group_recipients (
    id INTEGER PRIMARY KEY,
    group_id INTEGER NOT NULL REFERENCES saved_groups (id) ON DELETE CASCADE,
    organisation_id INTEGER NOT NULL REFERENCES organisations (id) ON DELETE CASCADE,
    email_id INTEGER REFERENCES organisation_emails (id) ON DELETE CASCADE,
    person_id INTEGER REFERENCES persons (id) ON DELETE CASCADE,
    CHECK (email_id IS NULL OR person_id IS NULL),
    UNIQUE (group_id, organisation_id)
);

CREATE TABLE not_duplicates (
    person_a INTEGER NOT NULL REFERENCES persons (id) ON DELETE CASCADE,
    person_b INTEGER NOT NULL REFERENCES persons (id) ON DELETE CASCADE,
    CHECK (person_a < person_b),
    PRIMARY KEY (person_a, person_b)
);
