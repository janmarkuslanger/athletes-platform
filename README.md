# athletes-platform
Self hosted platform for athletes (training / health / eating) optimized for agents.

## Development setup

The platform follows a ports-and-adapters architecture (see [docs/architecture.md](docs/architecture.md)): the domain crates define ports, and adapters such as storage backends implement them. Each adapter documents its own setup below.

Build and check the workspace from the repo root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Storage adapter: SQLite

The SQLite adapter in `crates/storage` checks its SQL queries at compile time against a local database, so a fresh clone needs one before the first build:

```sh
cargo install sqlx-cli --no-default-features --features sqlite --locked
echo "DATABASE_URL=sqlite:$(pwd)/dev.db" > .env
sqlx database create
sqlx migrate run --source crates/storage/migrations
```

After adding a migration, run `sqlx migrate run --source crates/storage/migrations` again. CI and Docker builds run the same two `sqlx` commands before `cargo build`.
