<p align="center">
  <img src="docs/assets/logo.svg" alt="athletes-platform logo: an athlete in a deep snatch position" width="160">
</p>

# athletes-platform

A self-hosted platform for a single athlete to manage training, nutrition and health in one place: plan and log workouts, track what you eat and keep an eye on your health data. Each instance belongs to one athlete, and your data stays on your own machine.

## Agent optimized

The platform is built to be used by AI agents. Every feature is available as a tool over the [Model Context Protocol (MCP)](https://modelcontextprotocol.io), with descriptions the agent reads to use it correctly. Instead of filling in forms, you tell your agent what you did or what you need, and it talks to the platform for you.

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

The server speaks MCP over standard input and output. Register the binary with your MCP client and tell it where to keep your data, for example in Claude Code:

```sh
mkdir -p ~/.local/share/athletes-platform
claude mcp add athletes \
  -e ATHLETES_DATABASE_PATH="$HOME/.local/share/athletes-platform/athletes.db" \
  -- "$(pwd)/target/debug/server"
```

Keep the database outside the repository, so that cleaning the working tree never touches your data.

Then start a new session and talk to your agent, for example:

> Add "Deadlift" to my exercises and show me all exercises.

## Configuration

The server is configured through environment variables:

| Variable | Default | Description |
|---|---|---|
| `ATHLETES_DATABASE_PATH` | `athletes.db` in the working directory | SQLite database file; it is created and migrated on first start |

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
| `crates/storage` | Storage adapters that implement the ports |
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
