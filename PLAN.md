# Plan: Training walking skeleton via MCP

Goal: the smallest possible strength-training feature that an agent can use end to end through MCP: an exercise pool. The agent can add an exercise (for example "Deadlift") and list all exercises.

Planning workouts comes next and builds on this pool:
- A workout references exercises by `ExerciseId`, never by a copy of the name.
- The pool is the set of exercises an agent may choose from when it generates a workout. It is not a separate aggregate; it is simply all stored exercises (the `ExerciseRepository`).

```
agent ──MCP (stdio)──▶ mcp ──▶ training use cases ──▶ ExerciseRepository port
                                                          ▲
                                         storage (in-memory first, SQLite later)
          server (binary) wires everything together
```

## Working agreement

- The human writes all code. Claude gives one step at a time: the Rust concept, the task, hints, and then reviews.
- Claude commits every successful micro-step. A step is complete once it has at least one test and passes the checks from `AGENTS.md`:
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- Check off a step here in the same commit that completes it.

## Open decisions (need the human's agreement before the step that needs them)

| # | Question | Proposal | Trade-off | Needed in step |
|---|---|---|---|---|
| D2 | Storage for the skeleton | In-memory adapter first, SQLite as the next milestone | Fewer new concepts at once; data is lost on restart until SQLite lands. | step 9 |
| D3 | ID crate | `uuid` in `training` without the `v7` feature; IDs are generated outside the domain (decided) | Already decided (UUIDv7); only the crate is new and needs approval plus `cargo audit`. | step 3 |
| D5 | Error types | Hand-written `Display` + `std::error::Error`, no `thiserror` for now (decided) | Hand-written teaches the traits; `thiserror` removes boilerplate and can replace it later. | step 5 |
| D6 | MCP SDK | `rmcp` 3.x without default features (`base64`, `macros`, `server`, `transport-io`), with `tokio`, `serde`, `schemars` (decided) | Official and maintained; brings macros and async. Default features pull in `chrono` (RUSTSEC-2026-0543, unmaintained), so they stay off. A hand-written JSON-RPC server can replace it later. | step 10 |
| D7 | MCP transport | stdio first (local, no auth); Streamable HTTP + bearer token later | stdio is the simplest to wire and to test from an MCP client. | step 11 |

Decided:
- MCP is the only interface in this plan; the REST/JSON adapter is out of scope (see "Afterwards").
- Actual vs. planned values are not recorded, and weights are not filled in after a workout. A weight is either known when planning or left empty (built up during the session).

## Domain model (first version)

- `Exercise`: `id: ExerciseId`, `name: ExerciseName`.
- `ExerciseId`: wraps a UUIDv7; created from an existing UUID, never generated inside `training`.
- `ExerciseName`: trimmed, non-empty, at most 100 characters.
- Rule: exercise names are unique in the pool, compared case-insensitively ("Deadlift" and "deadlift" are the same exercise). The rule lives in the `AddExercise` use case, which compares against `list()`; the pool of one athlete is small (decided).

Deliberately left out for now: categories, muscle groups, equipment, renaming and deleting exercises.

## Steps

### Milestone 1: domain in `crates/training` (pure Rust)

- [x] **1. Workspace and first crate** — Concept: Cargo workspaces, library crates, modules, `#[cfg(test)]`.
  Root `Cargo.toml` as a workspace, `crates/training` as a library with one trivial test.
  Commit: `chore: set up cargo workspace with training crate`
- [x] **2. `ExerciseName`** — Concept: newtypes, `String` vs `&str`, ownership, `Result` and a first error enum.
  `ExerciseName::new(&str) -> Result<ExerciseName, ExerciseNameError>`; tests for empty, whitespace only, trimming, too long.
  Commit: `feat(training): add validated ExerciseName`
- [x] **3. `ExerciseId`** — Concept: external crates and features (D3), `derive` (`Debug`, `Clone`, `Copy`, `PartialEq`), `Display`.
  Commit: `feat(training): add ExerciseId based on UUIDv7`
- [x] **4. `Exercise`** — Concept: struct composition, private fields with getters, constructors that enforce invariants.
  Commit: `feat(training): add Exercise`
- [x] **5. One error type for the context** — Concept: `match`, `enum` with data, `std::error::Error` (D5).
  `TrainingError` with `InvalidExerciseName(ExerciseNameError)`; readable `Display` messages. `source()` is skipped for now; `From`, `?` and the duplicate-name variant move to step 8, where they are first needed.

### Milestone 2: port and use cases

- [x] **6. `ExerciseRepository` port** — Concept: traits, `async fn` in traits, `Send` bounds. Async tests run with `tokio` as a dev-dependency of `training` (`#[tokio::test]`, features `macros` and `rt`; decided).
  Methods return `Result<_, RepositoryError>` because SQLite follows soon: `save(&Exercise) -> Result<(), _>`, `list() -> Result<Vec<Exercise>, _>`. `find_by_name` was added and is removed again in step 8, because the uniqueness rule uses `list()`. `RepositoryError` is defined in `training` and carries a readable message; adapters map their own errors into it.
  Commit: `feat(training): add ExerciseRepository port`
- **7. (merged into step 8)**
- [x] **8. Use cases `AddExercise` and `ListExercises`** — Concept: generics and trait bounds, dependency injection without a framework, a rule that needs the repository (unique names), `From` and the `?` operator, a fake repository in the test module (interior mutability with `Mutex`).
  Use cases are generic async functions in `crates/training/src/use_cases.rs` that take `&impl ExerciseRepository`. `add_exercise` receives the new `ExerciseId` from its caller (decided: the adapter generates the UUIDv7). `TrainingError` gets variants for repository errors and for a duplicate exercise name.
  Micro-steps: remove `find_by_name`; `TrainingError::Repository` with `From`; `list_exercises` with generics and `?`; fake repository with `Mutex`; `add_exercise` with the uniqueness rule.
  Commit: `feat(training): add AddExercise and ListExercises use cases`

### Milestone 3: adapters and end to end

- [x] **9. `crates/storage` with an in-memory adapter** — Concept: a second crate depending on the first (path dependency), `RwLock`, `Default` (D2).
  The port only needs `list` and `save`, so a `RwLock<Vec<Exercise>>` is enough; no map, so no `Eq`/`Hash` yet. `Arc` for sharing the repository moves to step 11.
  Commit: `feat(storage): add in-memory ExerciseRepository`
- [x] **10. `crates/mcp` with two tools** — Concept: `serde` DTOs, mapping DTO → domain at the edge, `tokio`, macros (D6).
  Tools: `add_exercise`, `list_exercises`. Domain errors become MCP tool errors with a readable message. The MCP server generates new IDs as UUIDv7 (`uuid` with feature `v7` in `mcp`).
  Micro-steps: crate and dependencies; DTOs with `serde` and `schemars`; server struct with `list_exercises` tool (`Arc`, generic struct, `rmcp` macros); `add_exercise` tool with UUIDv7 and error mapping.
  Commit: `feat(mcp): expose add_exercise and list_exercises`
- [x] **11. `crates/server` binary** — Concept: binary crates, `#[tokio::main]`, composition root, `Arc` for sharing the repository, stdio transport (D7).
  Commit: `feat(server): wire training, storage and mcp over stdio`
- [ ] **12. End-to-end check** — Concept: integration tests in `tests/`.
  An integration test that starts the MCP server in-process and checks over MCP that it offers `add_exercise` and `list_exercises` (decided: tool calls and rules are covered by the unit tests, so the end-to-end test only checks the wiring). Then by hand: register the binary in Claude Code (`claude mcp add`) and add "Deadlift".
  Commit: `test(mcp): add end-to-end test for the exercise pool`

### Afterwards (not part of this plan)

- Plan workouts from the pool: `Workout` with `scheduled_on` (calendar date) and sets of `ExerciseId`, `Reps`, `Option<Weight>` (grams). Needs a time crate (`jiff`, `time` or `chrono`).
- SQLite adapter in `storage` (persistence across restarts). Add a `UNIQUE` constraint on the lowercased exercise name: the check in `add_exercise` cannot stop two concurrent adds of the same name.
- Streamable HTTP transport with a bearer token for remote agents.
- REST/JSON adapter in `api`.
- Exercise attributes (category, muscle groups, equipment), renaming and deleting exercises.
