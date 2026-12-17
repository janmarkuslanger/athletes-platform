# athletes-platform

A self-hosted platform that helps you manage your training, nutrition and health, built to be used by AI agents.

Each instance belongs to one athlete. Agents such as Claude talk to it through the [Model Context Protocol (MCP)](https://modelcontextprotocol.io), so you can say "add deadlift to my exercises" and the agent does the rest.

> **Status: early work in progress.** Today the platform manages an exercise pool: agents can add exercises and list them. Exercises are kept in memory for now, so they are gone after a restart; persistent storage with SQLite is being built. Workouts, nutrition and health data come next.

## Features

- **Exercise pool** — add exercises and list them. Names are validated (not empty, at most 100 characters) and unique, regardless of upper or lower case.
- **Agent-first** — every feature is available as an MCP tool, with descriptions the agent reads to use it correctly.
- **Self-hosted** — a single binary, your data stays on your machine.

## Getting started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable, edition 2024)
- An MCP client, for example [Claude Code](https://docs.claude.com/en/docs/claude-code)

### Build

```sh
git clone https://github.com/janmarkuslanger/athletes-platform.git
cd athletes-platform
```

The SQLite storage checks its SQL queries at compile time, so set up a local database once before the first build (see [Storage: SQLite](#storage-sqlite) for details):

```sh
cargo install sqlx-cli --no-default-features --features sqlite --locked
echo "DATABASE_URL=sqlite:$(pwd)/dev.db" > .env
sqlx database create
sqlx migrate run --source crates/storage/migrations
cargo build
```

### Connect an agent

The server speaks MCP over standard input and output. Register the binary with your MCP client, for example in Claude Code:

```sh
claude mcp add athletes -- "$(pwd)/target/debug/server"
```

Start a new Claude Code session and ask it to add an exercise:

> Add "Deadlift" to my exercises and show me all exercises.

## Development

### Checks

A change is ready when all checks pass from the repo root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Project structure

| Crate | What it does |
|---|---|
| `crates/training` | Training domain: types, rules, use cases and the ports they need |
| `crates/storage` | Storage adapters that implement the ports (in-memory, SQLite) |
| `crates/mcp` | MCP server that exposes the use cases as tools for agents |
| `crates/server` | The binary that wires everything together |

The domain never depends on storage or MCP; adapters plug in from the outside. The reasons behind this and all other architecture decisions are in [docs/architecture.md](docs/architecture.md).

### Storage: SQLite

The SQLite adapter checks every SQL query at compile time against a local database, so mistakes in table or column names fail the build instead of a request. The setup from [Build](#build) creates that database from the migrations in `crates/storage/migrations`.

- After adding or changing a migration, run `sqlx migrate run --source crates/storage/migrations` again.
- CI and Docker builds run `sqlx database create` and `sqlx migrate run` before `cargo build`.
- `dev.db` and `.env` are local to your machine and ignored by Git.

## License

Licensed under the [Apache License 2.0](LICENSE).
