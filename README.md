# athletes-platform
Self hosted platform for athletes (training / health / eating) optimized for agents.  

## Development setup

SQL queries are checked at compile time against a local SQLite database, so a fresh clone needs one before the first build:

```sh
cargo install sqlx-cli --no-default-features --features sqlite --locked
echo "DATABASE_URL=sqlite:$(pwd)/dev.db" > .env
sqlx database create
sqlx migrate run --source crates/storage/migrations
cargo build
```

After adding a migration, run `sqlx migrate run --source crates/storage/migrations` again. CI and Docker builds run the same two `sqlx` commands before `cargo build`.
