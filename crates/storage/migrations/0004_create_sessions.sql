CREATE TABLE sessions (
    id TEXT PRIMARY KEY NOT NULL,
    iso_week TEXT NOT NULL REFERENCES training_weeks (iso_week) ON DELETE CASCADE,
    date TEXT NOT NULL, -- "2026-12-10"
    position INTEGER NOT NULL,
    form TEXT NOT NULL CHECK (form IN ('sets', 'endurance', 'free', 'rest')),
    discipline_id TEXT REFERENCES disciplines (id),
    source TEXT NOT NULL CHECK (source IN ('own', 'external')),
    title TEXT,
    status TEXT NOT NULL CHECK (status IN ('planned', 'done', 'skipped', 'cancelled')),
    note TEXT,
    UNIQUE (iso_week, position),
    CHECK ((form = 'rest') = (discipline_id IS NULL))
);

CREATE TABLE endurance_details (
    session_id TEXT PRIMARY KEY NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    kind TEXT,
    distance_min_meters INTEGER,
    distance_max_meters INTEGER,
    duration_seconds INTEGER,
    zone TEXT,
    indoor INTEGER NOT NULL CHECK (indoor IN (0, 1))
);
