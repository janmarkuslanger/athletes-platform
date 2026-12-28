# Plan: Training weeks, sessions, sets and maxes

Goal: the platform stores everything the training-manager repo tracks as data — weekly plans with sessions, exercises and sets (planned and actually done), runs, the maxes register with its history, and events — and an agent can read and write all of it through MCP tools. Planning knowledge (rules, templates, swap pools, profile, weekday defaults) stays in the agent's Markdown and is not stored.

Moving the existing data from training-manager comes later and is not part of this plan.

## Decisions

| # | Topic | Decision |
|---|---|---|
| D1 | Dates | `jiff` in `training` for calendar dates and ISO weeks (audited: one dependency, no advisories). "Today" comes from the edge, like IDs. |
| D2 | Sets | One row per set, holding the plan and, optionally, what was actually done. Sets can differ (ramps, by feel). |
| D3 | Results | Recorded at the level the athlete knows: session status, exercise result (`as_planned` · `changed` · `failed` · `skipped` · unknown; `changed` = done differently on purpose, `failed` = attempted but the target was not reached) with a note, and optional actual values per set. Unknown stays unknown, nothing is guessed. |
| D4 | Roles | Not stored; a role the agent wants to keep goes into the exercise note. No categories on the exercise pool. |
| D5 | Change history | None. A changed session is updated in place; the reason goes into its note. The maxes register keeps its full history. |
| D6 | MCP tools | Fine-grained: one tool per operation (create week, add session, add exercise with its sets, update set, …). Half-built weeks are allowed. |
| D7 | Adapters | New ports get a SQLite implementation only; tests that need a repository use SQLite `:memory:`. |
| D9 | Sports | A session has a fixed form (`sets` · `endurance` · `free` · `rest`) and refers to a discipline. Disciplines are data the agent can add ("Olympic weightlifting", "Running", "Table tennis"), like exercises, so any athlete's sports fit without code changes. Endurance type (easy, intervals, …) is free text. |
| D10 | Week port | Fine-grained: one port method per change (add session, update set, …), each touching only its rows. Rules that span stored data (a session lies in its week) are checked in the use case before calling the port; `TrainingWeek` is what reading a week returns. |
| D11 | Addressing | Sessions and session exercises get UUIDv7 IDs (`SessionId`, `SessionExerciseId`), created at the edge; sets are addressed by their position within an exercise. |
| D8 | Units | Weights in grams, distances in meters, durations in seconds, calendar dates without time. |

## Data model

```
exercises (exists)
disciplines         id · name (NOCASE UNIQUE)
exercise_maxes      id (autoincrement, keeps insertion order) · exercise_id · kind (one_rep_max | training_max | working_weight)
                    · side (both | left | right) · load_grams? · recorded_on · note?          — append-only history
training_weeks      iso_week (primary key, "2026-W50") · notes?
sessions            id · iso_week · date · position · form (sets | endurance | free | rest) · discipline_id? (none for rest)
                    · source (own | external: programmed elsewhere, e.g. club or coach, only logged here) · title?
                    · status (planned | done | skipped | cancelled) · note?
endurance_details   session_id · kind? (free text: easy, intervals, long, …) · distance_min_meters? · distance_max_meters?
                    · duration_seconds? · zone? · indoor
session_exercises   id · session_id · position · exercise_id · optional · note?
                    · result? (as_planned | changed | failed | skipped) · result_note?
exercise_sets       (session_exercise_id, position) · side (both | left | right)
                    · planned_reps_kind (fixed | range | max | amrap | hold | complex) · planned_reps? · planned_reps_max?
                    · planned_hold_seconds? · planned_complex? · planned_load_kind (fixed | percent | by_feel | bodyweight)
                    · planned_load_grams? · planned_percent? · planned_percent_of_exercise_id? · planned_load_cap_grams?
                    · actual_recorded (separates "not recorded" from "recorded, values unknown")
                    · actual_reps? · actual_load_grams? · actual_hold_seconds?
events              id · name · date · distance_meters? · goal? · result?
```

## Steps

### Milestone 1: domain types in `training`
- [x] **1. `jiff` and dates** — `jiff` as a dependency; ISO week as a domain type.
- [x] **2. Set prescription** — enums with data for reps (fixed, max, AMRAP, hold, complex) and load (fixed, percent of a max, by feel with optional cap, bodyweight); side.
- [x] **3. Sets and results** — `ExerciseSet` with planned and optional actual values (`Reps`, `Seconds`, `Weight` as newtypes); `ExerciseResult`.
- [x] **4. Session exercises and sessions** — `SessionExercise`; `EnduranceDetails` (from `RunDetails`); `Discipline` with id and validated name; `Session` with form (endurance details inside the `Endurance` form), discipline, source, status and exercises. No session size and no priority: full/short and which part of a double day comes first are planning rules the agent keeps in the title or note.
- [x] **5. Training week** — `TrainingWeek` with its sessions; rule: a session's date lies inside its week.
- [x] **6. Maxes and events** — `MaxEntry` (kind, side, load, date, note); `Event`.

### Milestone 2: ports and use cases
- [x] **6b. IDs** — `SessionId` and `SessionExerciseId` as newtypes around `Uuid`; `Session` and `SessionExercise` carry their ID (D11).
- [x] **7. Ports** — five traits, all async with `Result<_, RepositoryError>`: `DisciplineRepository` (list, save); `WeekRepository` (find_week, save_week, update_week_notes); `SessionRepository` (find/add/update/remove session, find/add/update/remove exercise); `MaxRepository` (record, list: current entries of all exercises, history of one); `EventRepository` (list, find, save, update; `Event` gets an `EventId`). Use cases load a session or exercise, change it through its domain methods and write it back.
- [x] **8. Use cases** — one per tool, with the rules that need stored data (e.g. the week exists, set numbers are unique).

### Milestone 3: SQLite
- [x] **9. Migrations** — tables above as new numbered migrations.
- [ ] **10. SQLite repositories** — one per port, sharing the pool.

### Milestone 4: MCP
- [ ] **11. DTOs and tools** — disciplines, weeks, sessions, session exercises with sets, set updates, results, maxes, events; exercise tools accept their sets in one call. Responses carry the IDs, so an agent finds them by reading (week → sessions → exercises).
- [ ] **12. Wiring and check by hand** — server wires the new repositories; plan one real week through Claude Code, log a session's results, record a max.

When the last step is done, this file is deleted.
