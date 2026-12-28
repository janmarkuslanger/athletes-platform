CREATE TABLE exercise_maxes (
    id INTEGER PRIMARY KEY AUTOINCREMENT, -- append-only history, insertion order
    exercise_id TEXT NOT NULL REFERENCES exercises (id),
    kind TEXT NOT NULL CHECK (kind IN ('one_rep_max', 'training_max', 'working_weight')),
    side TEXT NOT NULL CHECK (side IN ('both', 'left', 'right')),
    load_grams INTEGER,
    recorded_on TEXT NOT NULL, -- "2026-12-10"
    note TEXT,
    CHECK (kind = 'working_weight' OR load_grams IS NOT NULL)
);
