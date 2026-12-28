CREATE TABLE session_exercises (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    exercise_id TEXT NOT NULL REFERENCES exercises (id),
    optional INTEGER NOT NULL CHECK (optional IN (0, 1)),
    note TEXT,
    result TEXT CHECK (result IN ('as_planned', 'changed', 'failed', 'skipped')),
    result_note TEXT,
    UNIQUE (session_id, position)
);

CREATE TABLE exercise_sets (
    session_exercise_id TEXT NOT NULL REFERENCES session_exercises (id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    side TEXT NOT NULL CHECK (side IN ('both', 'left', 'right')),
    planned_reps_kind TEXT NOT NULL
        CHECK (planned_reps_kind IN ('fixed', 'range', 'max', 'amrap', 'hold', 'complex')),
    planned_reps INTEGER,            -- fixed, range minimum, complex
    planned_reps_max INTEGER,        -- range maximum
    planned_hold_seconds INTEGER,    -- hold
    planned_complex TEXT,            -- complex scheme
    planned_load_kind TEXT NOT NULL
        CHECK (planned_load_kind IN ('fixed', 'percent', 'by_feel', 'bodyweight')),
    planned_load_grams INTEGER,      -- fixed, or the weight a percent resolves to
    planned_percent INTEGER,         -- percent
    planned_percent_of_exercise_id TEXT REFERENCES exercises (id),
    planned_load_cap_grams INTEGER,  -- by_feel
    actual_recorded INTEGER NOT NULL DEFAULT 0 CHECK (actual_recorded IN (0, 1)),
    actual_reps INTEGER,
    actual_load_grams INTEGER,
    actual_hold_seconds INTEGER,
    PRIMARY KEY (session_exercise_id, position)
);
