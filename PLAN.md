# Plan: SQLite adapter for the exercise pool

Goal: exercises survive a restart. `storage` gets a SQLite implementation of `ExerciseRepository`, and `server` uses it instead of the in-memory one.

```
agent ──MCP (stdio)──▶ mcp ──▶ training ──▶ ExerciseRepository port
                                                  ▲
                              storage: SqliteExerciseRepository (new)
                                       InMemoryExerciseRepository (kept for tests)
          server reads the database path from the environment and wires SQLite
```

## Decisions

| # | Topic | Decision |
|---|---|---|
| D1 | Library | `sqlx` 0.9 without default features: `sqlite`, `runtime-tokio`, `migrate`, `macros` (for `migrate!` only, no compile-time checked queries). Audited: no advisories, no `chrono`. |
| D2 | ID format | UUID stored as `TEXT` |
| D3 | Unique names | column `name TEXT NOT NULL COLLATE NOCASE UNIQUE` as a safety net; `NOCASE` only folds ASCII, the full rule stays in `add_exercise` |
| D4 | In-memory adapter | kept for tests and as a reference implementation |
| D6 | Queries | compile-time checked `query!` / `query_as!` macros; `sqlx-cli` creates a local dev database from the migrations, and `cargo sqlx prepare --workspace` writes the query cache `.sqlx/`, which is committed so builds work without a database |
| D5 | Configuration | database path from `ATHLETES_DATABASE_PATH`, default `athletes.db`; the file is created if missing and ignored by Git |

## Steps

- [x] **1. Dependencies** — `sqlx` in `storage`, `uuid` as a normal dependency of `storage` (rows are parsed back into IDs).
- [ ] **2. Migration** — Concept: SQL `CREATE TABLE`, migrations. `crates/storage/migrations/0001_create_exercises.sql`.
- [ ] **3. `storage::sqlite::connect` and `SqliteExerciseRepository::new`** — Concept: connection pool, builder pattern, running migrations. One `connect(path)` per database builds the pool and runs all migrations; every SQLite repository gets a clone of the pool via `new(pool)`, so later repositories share it. Test against `:memory:`.
- [ ] **4. Tooling for checked queries** — install `sqlx-cli` (SQLite only), a local dev database `dev.db` from the migrations, `DATABASE_URL` in a Git-ignored `.env`, `*.db` in `.gitignore`.
- [ ] **5. `save` and `list`** — Concept: `sqlx::query!` with parameters, mapping rows back to domain types (`Uuid::parse_str`, `ExerciseName::new`), mapping `sqlx` errors into `RepositoryError`, `cargo sqlx prepare`. Tests: saved exercises come back in creation order; a duplicate name (other case) is rejected by the database.
- [ ] **6. Wire SQLite in `server`** — Concept: environment variables with `std::env::var`, default values.
- [ ] **7. Check by hand** — add "Deadlift" through Claude Code, restart the session, list again: the exercise is still there.

When the last step is done, this file is deleted.
