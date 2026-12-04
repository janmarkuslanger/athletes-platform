# Plan: Training walking skeleton via MCP

Goal: the smallest possible strength-training model that an agent can use end to end through MCP: plan a workout in advance, then list the planned workouts.

How the athlete works: workouts are planned ahead, usually with weights. For some exercises the weight is only known later, or never entered at all.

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
| D4 | Time crate (we need a calendar date for `scheduled_on`) | `jiff` (modern, strict UTC/time-zone handling) or `time` / `chrono` (older, more widespread) | `chrono` has the most examples online; `jiff` has the clearest API. | step 6 |
| D8 | Planned vs. actual values: record what was really done (planned 80 kg, done 77.5 kg)? | Not in the skeleton. First only planned values, weight can be filled in later (milestone 4). | Keeps the model small; planned/actual can be added as a separate result later without breaking the plan model. | before milestone 4 |
| D5 | Error types | Hand-written `Display` + `std::error::Error` first, maybe `thiserror` later | Hand-written teaches the traits; `thiserror` removes boilerplate. | step 7 |
| D6 | MCP SDK | `rmcp` (official Rust MCP SDK) with `tokio`, `serde`, `schemars` | Official and maintained; brings macros and async. | step 12 |
| D7 | MCP transport | stdio first (local, no auth); Streamable HTTP + bearer token later | stdio is the simplest to wire and to test from an MCP client. | step 13 |

## Domain model (first version)

- `Workout`: `id: WorkoutId`, `scheduled_on` (calendar date, no time zone), `sets: Vec<WorkoutSet>` (at least one).
- `WorkoutSet`: `exercise: ExerciseName`, `reps: Reps`, `weight: Option<Weight>`. `None` means "no weight given (yet)".
- `ExerciseName`: trimmed, non-empty, at most 100 characters. Free text for now; an exercise catalog comes later.
- `Reps`: 1..=1000.
- `Weight`: grams as `u32`. Conversion from kg happens in the adapter. A missing weight is modelled with `Option`, not with a magic value like 0.

Deliberately left out for now: exercise catalog, actual vs. planned values (D8), completing a workout, RPE, rest times, notes, deleting workouts.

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
- [ ] **6. `WorkoutSet` and `Workout`** — Concept: struct composition, `Option`, `Vec`, invariants enforced by constructors, private fields (D4).
  Rules: a workout has at least one set; a set may have no weight.
  Commit: `feat(training): add planned Workout with optional weights`
- [ ] **7. One error type for the context** — Concept: `enum` with data, `std::error::Error`, `From` and the `?` operator (D5).
  Commit: `refactor(training): unify domain errors in TrainingError`

### Milestone 2: port and use cases

- [ ] **8. `WorkoutRepository` port** — Concept: traits, `async fn` in traits, `Send` bounds.
  Methods: `save(&Workout)`, `list() -> Vec<Workout>`. (`get` and update follow in milestone 4.)
  Commit: `feat(training): add WorkoutRepository port`
- [ ] **9. Fake repository for tests** — Concept: interior mutability (`Mutex`), test helpers, running async tests without a runtime dependency in the domain crate (discuss options).
  Commit: `test(training): add in-memory fake repository`
- [ ] **10. Use cases `PlanWorkout` and `ListWorkouts`** — Concept: generics and trait bounds, dependency injection without a framework.
  Commit: `feat(training): add PlanWorkout and ListWorkouts use cases`

### Milestone 3: adapters and end to end

- [ ] **11. `crates/storage` with an in-memory adapter** — Concept: a second crate depending on the first, `Arc`, `RwLock` (D2).
  Commit: `feat(storage): add in-memory WorkoutRepository`
- [ ] **12. `crates/mcp` with two tools** — Concept: `serde` DTOs, optional fields, mapping DTO → domain at the edge (kg → grams), `tokio`, macros (D1, D6).
  Tools: `plan_workout` (weight per set optional), `list_workouts`. Domain errors become MCP tool errors with a readable message.
  Commit: `feat(mcp): expose log_workout and list_workouts`
- [ ] **13. `crates/server` binary** — Concept: binary crates, `#[tokio::main]`, composition root, stdio transport (D7).
  Commit: `feat(server): wire training, storage and mcp over stdio`
- [ ] **14. End-to-end check** — Concept: integration tests in `tests/`.
  An integration test that starts the MCP server in-process, calls `plan_workout`, then `list_workouts`. Then by hand: register the binary in Claude Code (`claude mcp add`) and plan a real workout.
  Commit: `test(mcp): add end-to-end test for planning and listing workouts`

### Milestone 4: fill in weights later

- [ ] **15. `SetId` and `get` on the port** — Concept: identifying entities inside an aggregate, `Option` as a return value ("not found").
  Commit: `feat(training): identify sets and load a single workout`
- [ ] **16. Use case `RecordWeight`** — Concept: `&mut self`, mutating an aggregate through its methods only, error for unknown workout or set.
  Commit: `feat(training): add RecordWeight use case`
- [ ] **17. MCP tool `record_weight`** — Concept: reusing the DTO mapping, updating through the port.
  Commit: `feat(mcp): expose record_weight`

### Afterwards (not part of this plan)

- SQLite adapter in `storage` (persistence across restarts).
- Streamable HTTP transport with a bearer token for remote agents.
- REST/JSON adapter in `api`.
- Exercise catalog, editing and deleting workouts.
