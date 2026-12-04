# Plan: Training walking skeleton via MCP

Goal: the smallest possible strength-training model that an agent can use end to end through MCP: log a workout, then list the logged workouts.

```
agent ──MCP (stdio)──▶ mcp ──▶ training use cases ──▶ WorkoutRepository port
                                                          ▲
                                         storage (in-memory first, SQLite later)
          server (binary) wires everything together
```

## Working agreement

- The human writes all code. Claude gives one step at a time: the Rust concept, the task, hints, and then reviews.
- Each step ends in one small commit with at least one test, and passes the checks from `AGENTS.md`:
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- Check off a step here in the same commit that completes it.

## Open decisions (need the human's agreement before the step that needs them)

| # | Question | Proposal | Trade-off | Needed in step |
|---|---|---|---|---|
| D1 | `docs/architecture.md` says "REST first, MCP later". This plan does MCP first. | Swap the order: MCP first, REST later. Update the decisions table. | MCP is the main use case (agents); REST is not needed to prove the skeleton. | before step 12 |
| D2 | Storage for the skeleton | In-memory adapter first, SQLite as the next milestone | Fewer new concepts at once; data is lost on restart until SQLite lands. | step 11 |
| D3 | ID crate | `uuid` with the `v7` feature | Already decided (UUIDv7); only the crate is new. | step 5 |
| D4 | Time crate | `jiff` (modern, strict UTC/time-zone handling) or `time` / `chrono` (older, more widespread) | `chrono` has the most examples online; `jiff` has the clearest API. | step 6 |
| D5 | Error types | Hand-written `Display` + `std::error::Error` first, maybe `thiserror` later | Hand-written teaches the traits; `thiserror` removes boilerplate. | step 7 |
| D6 | MCP SDK | `rmcp` (official Rust MCP SDK) with `tokio`, `serde`, `schemars` | Official and maintained; brings macros and async. | step 12 |
| D7 | MCP transport | stdio first (local, no auth); Streamable HTTP + bearer token later | stdio is the simplest to wire and to test from an MCP client. | step 13 |

## Domain model (first version)

- `Workout`: `id: WorkoutId`, `performed_at` (UTC timestamp), `sets: Vec<WorkoutSet>` (at least one).
- `WorkoutSet`: `exercise: ExerciseName`, `reps: Reps`, `weight: Weight`.
- `ExerciseName`: trimmed, non-empty, at most 100 characters. Free text for now; an exercise catalog comes later.
- `Reps`: 1..=1000.
- `Weight`: grams as `u32` (0 allowed for bodyweight). Conversion from kg happens in the adapter.

Deliberately left out for now: exercise catalog, RPE, rest times, notes, editing and deleting workouts.

## Steps

### Milestone 1: domain in `crates/training` (pure Rust)

- [ ] **1. Workspace and first crate** — Concept: Cargo workspaces, library crates, modules, `#[cfg(test)]`.
  Root `Cargo.toml` as a workspace, `crates/training` as a library with one trivial test.
  Commit: `chore: set up cargo workspace with training crate`
- [ ] **2. `Reps` newtype** — Concept: structs, `impl`, associated functions, `Result`, a first error enum.
  `Reps::new(u32) -> Result<Reps, RepsError>`; tests for 0, 1, 1000, 1001.
  Commit: `feat(training): add validated Reps`
- [ ] **3. `Weight` in grams** — Concept: `derive` (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`), getters, why integers instead of floats.
  Commit: `feat(training): add Weight in grams`
- [ ] **4. `ExerciseName`** — Concept: `String` vs `&str`, ownership, `impl Into<String>` / `AsRef<str>`.
  Commit: `feat(training): add validated ExerciseName`
- [ ] **5. `WorkoutId`** — Concept: external crates and features (D3), `Display`.
  Commit: `feat(training): add WorkoutId based on UUIDv7`
- [ ] **6. `WorkoutSet` and `Workout`** — Concept: struct composition, `Vec`, invariants enforced by constructors, private fields (D4).
  Rule: a workout has at least one set.
  Commit: `feat(training): add Workout with at least one set`
- [ ] **7. One error type for the context** — Concept: `enum` with data, `std::error::Error`, `From` and the `?` operator (D5).
  Commit: `refactor(training): unify domain errors in TrainingError`

### Milestone 2: port and use cases

- [ ] **8. `WorkoutRepository` port** — Concept: traits, `async fn` in traits, `Send` bounds.
  Methods: `save(&Workout)`, `list() -> Vec<Workout>`.
  Commit: `feat(training): add WorkoutRepository port`
- [ ] **9. Fake repository for tests** — Concept: interior mutability (`Mutex`), test helpers, running async tests without a runtime dependency in the domain crate (discuss options).
  Commit: `test(training): add in-memory fake repository`
- [ ] **10. Use cases `LogWorkout` and `ListWorkouts`** — Concept: generics and trait bounds, dependency injection without a framework.
  Commit: `feat(training): add LogWorkout and ListWorkouts use cases`

### Milestone 3: adapters and end to end

- [ ] **11. `crates/storage` with an in-memory adapter** — Concept: a second crate depending on the first, `Arc`, `RwLock` (D2).
  Commit: `feat(storage): add in-memory WorkoutRepository`
- [ ] **12. `crates/mcp` with two tools** — Concept: `serde` DTOs, mapping DTO → domain at the edge (kg → grams), `tokio`, macros (D1, D6).
  Tools: `log_workout`, `list_workouts`. Domain errors become MCP tool errors with a readable message.
  Commit: `feat(mcp): expose log_workout and list_workouts`
- [ ] **13. `crates/server` binary** — Concept: binary crates, `#[tokio::main]`, composition root, stdio transport (D7).
  Commit: `feat(server): wire training, storage and mcp over stdio`
- [ ] **14. End-to-end check** — Concept: integration tests in `tests/`.
  An integration test that starts the MCP server in-process, calls `log_workout`, then `list_workouts`. Then by hand: register the binary in Claude Code (`claude mcp add`) and log a real workout.
  Commit: `test(mcp): add end-to-end test for logging and listing workouts`

### Afterwards (not part of this plan)

- SQLite adapter in `storage` (persistence across restarts).
- Streamable HTTP transport with a bearer token for remote agents.
- REST/JSON adapter in `api`.
- Exercise catalog, editing and deleting workouts.
