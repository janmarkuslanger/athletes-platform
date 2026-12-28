CREATE TABLE events (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    date TEXT NOT NULL, -- "2027-04-04"
    distance_meters INTEGER,
    goal TEXT,
    result TEXT
);
