# Learned

Rust concepts and features the maintainer has already learned in this project. Claude explains a concept only if it is not listed here; once explained, it is added below.

Format: one entry per concept, newest at the bottom.

```md
## <Concept>
- Learned in: step <n> of PLAN.md (<short context>)
- Summary: <one or two sentences in the maintainer's terms>
- Example: `<file path or tiny snippet>`
```

<!-- Entries start below this line. -->

## Cargo and crates
- Learned in: step 1 of PLAN.md (creating `crates/training`)
- Summary: Cargo is Rust's build tool and package manager. A crate is the unit the compiler builds: a library (code for other crates, entry `src/lib.rs`) or a binary (a runnable program, entry `src/main.rs`).
- Example: `cargo new --lib crates/training`

## Manifest (`Cargo.toml`) and TOML
- Learned in: step 1 of PLAN.md (reading the generated `crates/training/Cargo.toml`)
- Summary: `Cargo.toml` describes a crate: `[package]` holds name, version and edition, `[dependencies]` the external crates. TOML has `[sections]` and `key = value` entries; `3` is a number, `"3"` a string. The edition selects the language rules for a crate, not a compiler version.
- Example: `crates/training/Cargo.toml`

## Cargo workspace
- Learned in: step 1 of PLAN.md (root `Cargo.toml`)
- Summary: A root `Cargo.toml` with `[workspace]` and no `[package]` (a virtual workspace) groups several crates; cargo commands in the root run for all of them and share one `target/`. `members` lists paths relative to the root; `resolver = "3"` must be set explicitly because a virtual workspace has no edition. Cargo has no command to create the workspace, but `cargo new` adds new crates to `members`.
- Example: `Cargo.toml`

## Lockfile (`Cargo.lock`)
- Learned in: step 1 of PLAN.md (first `cargo build`)
- Summary: Cargo writes the exact version of every dependency it used into `Cargo.lock`, so every machine builds the same thing. It is generated, never edited by hand, and committed to the repo.
- Example: `Cargo.lock`

## Functions
- Learned in: step 1 of PLAN.md (`multiply` in `crates/training/src/lib.rs`)
- Summary: `fn name(param: Type) -> ReturnType { ... }`; parameter and return types are always written out, names are `snake_case`. Integer types: `u64` (unsigned, 64 bit), `i32` (signed) and so on. `pub` makes the function callable from outside.
- Example: `pub fn multiply(left: u64, right: u64) -> u64 { left * right }`

## Expressions and statements
- Learned in: step 1 of PLAN.md (semicolon experiment in `multiply`)
- Summary: An expression produces a value; a `;` turns it into a statement and discards the value. A block's value is its last expression without `;`, otherwise `()` ("unit", no value). That is how functions return without `return`.
- Example: `left * right` returns a `u64`; `left * right;` makes the body `()` → error E0308

## Test functions and `assert_eq!`
- Learned in: step 1 of PLAN.md (test for `multiply`)
- Summary: A test is a normal function without parameters, marked with the attribute `#[test]`; `cargo test` runs it. `assert_eq!(actual, expected)` fails the test and prints both values if they differ; the `!` marks a macro. Test names describe the behavior, and test values are chosen so that a wrong implementation gives a different result. A test must not share the name of the function it tests, or it shadows it.
- Example: `crates/training/src/lib.rs`, test `check_multiply`

## Variables with `let`
- Learned in: step 1 of PLAN.md (test for `multiply`)
- Summary: `let name = value;` binds a value to a variable. The type is inferred by the compiler when it is clear from the value.
- Example: `let result = multiply(3, 4);`

## Modules, visibility and `use`
- Learned in: step 1 of PLAN.md (moving `multiply` into `mod math`)
- Summary: `mod name { ... }` creates a module, a namespace inside the crate; `lib.rs` is the crate root. Items are private by default, `pub` makes them visible outside their module, and child modules see everything in their parents. Paths use `::`, with `super::` for the parent and `crate::` for the root. `use` brings a name into scope; `use super::*` brings everything from the parent, including its modules. A local definition takes precedence over a glob import.
- Example: `pub mod math { pub fn multiply(...) }`, called as `math::multiply(3, 4)` in `mod tests`

## `cargo fmt`
- Learned in: step 1 of PLAN.md (extra blank lines in `lib.rs`)
- Summary: rustfmt is Rust's official formatter. `cargo fmt` rewrites all `.rs` files in the standard style; `cargo fmt --check` only reports differences as a diff. Run `cargo fmt` and `cargo test` before calling a step done.
- Example: `cargo fmt`

## Conditional compilation with `#[cfg(test)]`
- Learned in: step 1 of PLAN.md (removing `#[cfg(test)]` as an experiment)
- Summary: `#[cfg(condition)]` compiles the next item only when the condition holds; otherwise the compiler acts as if it were not there. `#[cfg(test)]` keeps the `tests` module out of `cargo build`. `#[test]` functions are also left out of a normal build, so without `#[cfg(test)]` an empty module with an unused `use super::*` remains. `-D warnings` turns every warning into an error, which makes the checks fail.
- Example: `#[cfg(test)] mod tests { ... }` in `crates/training/src/lib.rs`

## Modules in their own files
- Learned in: step 2 of PLAN.md (`crates/training/src/exercise.rs`)
- Summary: `mod name;` (with a semicolon, no braces) makes `src/name.rs` part of the crate; the file holds the module body directly. A file without a `mod` line pointing to it is not compiled at all. `mod` adds a module to the crate, `use` only shortens names. Modules and functions are `snake_case`, types are `PascalCase`; file names must match the module name exactly, because Linux file systems are case-sensitive.
- Example: `pub mod exercise;` in `crates/training/src/lib.rs`

## Structs and newtypes
- Learned in: step 2 of PLAN.md (`ExerciseName` in `crates/training/src/exercise.rs`)
- Summary: `struct` defines an own type, with named fields (`Point { x, y }`) or as a tuple struct with positional fields (`Meters(5)`, read with `.0`). Fields are private unless marked `pub`. A tuple struct with one field is a newtype: a distinct type around an existing one, so the compiler does not mix them up; `ExerciseName` and `String` cannot even be compared with `==`.
- Example: `pub struct ExerciseName(pub String);`

## `String`
- Learned in: step 2 of PLAN.md (field of `ExerciseName`)
- Summary: `String` is owned, growable text. A literal like `"Deadlift"` is not a `String` (it is a `&str`); `String::from("Deadlift")` creates one. A `String` can be compared with a literal directly.
- Example: `ExerciseName(String::from("Deadlift"))`

## `impl`, associated functions and `Self`
- Learned in: step 2 of PLAN.md (`ExerciseName::new`)
- Summary: Functions that belong to a type go into an `impl Type { ... }` block. Inside it, `Self` is the type itself. A function without `self` is an associated function, called as `Type::function()`; the constructor is named `new` by convention. A private field means only code in the same module (including its `tests` child module) can build the value directly.
- Example: `impl ExerciseName { pub fn new(name: String) -> Self { Self(name) } }`

## References and `&str`
- Learned in: step 2 of PLAN.md (`ExerciseName::as_str`)
- Summary: `&value` borrows: the callee may read but not keep or change it, and the reference cannot outlive the value. `&str` is borrowed text; a literal is a `&str`, and `&string` turns into `&str` automatically. In `&self.0`, the field access binds first, so the reference points to the field.
- Example: `pub fn as_str(&self) -> &str { &self.0 }`

## Methods with `&self`
- Learned in: step 2 of PLAN.md (`ExerciseName::as_str`)
- Summary: A method is a function in an `impl` block whose first parameter is `self`; it is called with a dot: `name.as_str()`. `&self` borrows the value, so the method only reads it. Tests use the public methods, not private fields, so they test behavior instead of storage.
- Example: `exercise_name.as_str()`

## Enums
- Learned in: step 2 of PLAN.md (`ExerciseNameError`)
- Summary: An `enum` is a type whose value is exactly one of a fixed set of variants, written as `Type::Variant`. Type and variants are `PascalCase`; variants of a `pub enum` are public. An enum suits errors well: each variant is one reason for the failure. Multi-line lists end with a trailing comma.
- Example: `pub enum ExerciseNameError { Empty, TooLong, }`

## Ownership and move
- Learned in: step 2 of PLAN.md (passing a `String` to `ExerciseName::new` in the test)
- Summary: Every value has exactly one owner and is freed when the owner goes out of scope. Assigning a `String` or passing it to a function moves it: the old variable cannot be used afterwards (error E0382, "borrow of moved value"). Small types like `u64` and references are `Copy` and are copied instead. Ways out: `.clone()` makes a full, costly copy; borrowing with `&` lends without moving.
- Example: `let text = "Deadlift".to_string(); ExerciseName::new(text);` makes `text` unusable afterwards

## `Result`, `Ok`, `Err` and `.unwrap()`
- Learned in: step 2 of PLAN.md (`ExerciseName::new` returns a `Result`)
- Summary: A function that can fail says so in its return type `Result<T, E>`: `T` on success, `E` on failure. `Result` is a generic enum from the standard library with the variants `Ok(T)` and `Err(E)`; enum variants can carry a value. `Ok` and `Err` come from the prelude, so no `Result::` prefix is needed. A plain value is not a `Result`, it must be wrapped: `Ok(value)`. `.unwrap()` takes the value out of `Ok` and panics on `Err`, which is fine in tests.
- Example: `pub fn new(name: String) -> Result<Self, ExerciseNameError> { Ok(Self(name)) }`

## `#[derive(Debug)]`
- Learned in: step 2 of PLAN.md (`.unwrap()` needs to print `ExerciseNameError`)
- Summary: A trait is a capability a type can have; `Debug` is the capability to be printed for debugging. `#[derive(Debug)]` above a type makes the compiler implement it automatically. `.unwrap()` requires the error type to be `Debug`, because it prints the error when it panics.
- Example: `#[derive(Debug)] pub enum ExerciseNameError { ... }`

## `if`, early `return` and `assert!`
- Learned in: step 2 of PLAN.md (rejecting an empty `ExerciseName`)
- Summary: `if condition { ... }` runs the block only when the condition, a `bool`, is true; no parentheses are needed. `return value;` ends the function immediately. Guards reject invalid cases first with an early `return`; what remains is the valid case. `.is_empty()` checks a `String`, `.is_ok()` / `.is_err()` check a `Result`, and `assert!(condition)` fails a test when the condition is false. Test names describe the expected behavior, such as `reject_empty_name`.
- Example: `if name.is_empty() { return Err(ExerciseNameError::Empty); }`

## `.trim()`, string slices and shadowing
- Learned in: step 2 of PLAN.md (trimming `ExerciseName`)
- Summary: `.trim()` removes whitespace at both ends and returns a `&str` that points into the original text (a string slice); nothing is copied. To store it, turn it into an owned `String` again, because the original is freed when its owner ends. `let name = ...` with an existing name shadows the old variable; the new one may have a different type. Order matters: trim first, then check for empty, so whitespace-only input is rejected. Rule of thumb: struct fields own (`String`), read-only parameters and return values borrow (`&str`).
- Example: `let name = String::from(name.trim());`

## Bytes vs. characters, `usize` and boundary tests
- Learned in: step 2 of PLAN.md (rejecting names longer than 100 characters)
- Summary: A `String` is UTF-8, where a character takes 1 to 4 bytes. `.len()` counts bytes, `.chars().count()` counts characters; a length rule meant for humans uses characters. Lengths are `usize`, an unsigned integer sized for the platform. `.repeat(n)` already returns a `String`, so no `.to_string()` is needed. Boundary tests check both sides of a limit (exactly 100 accepted, 101 rejected), because only they catch `>` vs `>=` or a wrong limit.
- Example: `if name.chars().count() > 100 { return Err(ExerciseNameError::TooLong); }`

## Constants with `const`
- Learned in: step 2 of PLAN.md (`ExerciseName::MAX_LENGTH`)
- Summary: `const NAME: Type = value;` gives a fixed value a name instead of a magic number. Constants are `SCREAMING_SNAKE_CASE`, always need a type and never change. Placed in an `impl` block they are associated constants: `Self::MAX_LENGTH` inside, `ExerciseName::MAX_LENGTH` outside. Tests derive boundary values from the constant (`MAX_LENGTH + 1`), so they follow a changed limit.
- Example: `impl ExerciseName { pub const MAX_LENGTH: usize = 100; }`

## `&str` parameters
- Learned in: step 2 of PLAN.md (`ExerciseName::new(name: &str)`)
- Summary: A function that only reads text takes `&str`. A literal is already a `&str` and is passed directly; a `String` is lent with `&` (`&my_string`), which Rust turns into a `&str`. Function arguments are never borrowed automatically, so the call site shows whether a value is moved or lent. References are `Copy`: passing one copies the reference, never the text.
- Example: `ExerciseName::new("Deadlift")`, `ExerciseName::new(&"A".repeat(101))`

## `#[derive(PartialEq)]` and comparing `Result`s
- Learned in: step 2 of PLAN.md (error tests for `ExerciseName`)
- Summary: `PartialEq` is the trait for comparing with `==`; `#[derive(Debug, PartialEq)]` lets the compiler implement both. Two `Result`s can only be compared and printed by `assert_eq!` if both the success and the error type are `Debug` and `PartialEq`. Error tests compare the exact variant instead of `is_err()`, so a wrong error makes them fail.
- Example: `assert_eq!(ExerciseName::new(""), Err(ExerciseNameError::Empty));`

## External crates, `cargo add` and features
- Learned in: step 3 of PLAN.md (adding `uuid` to `training`)
- Summary: Crates from crates.io are listed under `[dependencies]`; `cargo add <crate> -p <member>` adds the current version to one workspace member. `"1.29.3"` means 1.29.3 or newer below 2.0; `Cargo.lock` pins the exact version. Features switch optional parts of a crate on; parts that are off are not compiled. Default features are on unless `--no-default-features` (`default-features = false`) turns them off; then only the listed features are active. `cargo tree -p <crate> -i <dep>` shows who pulls a dependency in. `Cargo.lock` also lists dependencies for features and platforms that are not built; `cargo tree` shows what is actually compiled.
- Example: `cargo add uuid -p training` (no features: `training` never generates IDs)

## Using types from an external crate
- Learned in: step 3 of PLAN.md (`ExerciseId` wraps `uuid::Uuid`)
- Summary: `use crate_name::Type;` at the top of a file brings a type from an external crate into scope, just like a module path. A newtype around it keeps the domain meaning (`ExerciseId`, not any `Uuid`). `Uuid` is `Copy`, so a getter returns it by value, and a variable stays usable after it was passed. Tests use fixed values like `Uuid::from_u128(42)`, so they are deterministic.
- Example: `use uuid::Uuid; pub struct ExerciseId(Uuid);`

## `Clone` and `Copy`
- Learned in: step 3 of PLAN.md (`ExerciseId`)
- Summary: Own types are moved by default. `Clone` gives a type an explicit `.clone()`; `Copy` makes it copied automatically on every assignment and call, and requires `Clone`. `Copy` is only allowed when all fields are `Copy`: `ExerciseId` (a `Uuid`) can be `Copy`, `ExerciseName` (a `String`) cannot. Without `Copy`, using a value after assigning it gives "use of moved value".
- Example: `#[derive(Debug, PartialEq, Clone, Copy)] pub struct ExerciseId(Uuid);`

## Implementing a trait: `Display`
- Learned in: step 3 of PLAN.md (`ExerciseId` as text)
- Summary: `impl Trait for Type { ... }` implements a trait by hand, like a class implementing an interface; the trait fixes the method names and signatures. `Display` (from `std::fmt`) cannot be derived: `fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result` writes the text with `write!(f, "{}", value)`, where `{}` uses the value's own `Display`. Every `Display` type gets `.to_string()` for free. `use` lines go at the top; `cargo fmt` sorts them.
- Example: `impl fmt::Display for ExerciseId { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", self.0) } }`

## Structs with named fields and composition
- Learned in: step 4 of PLAN.md (`Exercise`)
- Summary: Named fields are `name: Type`, read as `self.name`; a value is built with `Self { id: id, name: name }`, or `Self { id, name }` when variables match the field names and types (field init shorthand). If only a conversion is needed, write it inline in the long form: `Self { message: message.to_string() }`. Composition builds a type from parts that already validate themselves, so `Exercise::new` takes finished `ExerciseId` and `ExerciseName` values, checks nothing and needs no `Result`; error handling stays with the caller. Getters are named like the field: return `Copy` fields by value and other fields by reference, because `&self` cannot move a field out.
- Example: `pub fn name(&self) -> &ExerciseName { &self.name }`

## `match` on an enum, `self` vs. `Self`, `format!`
- Learned in: step 5 of PLAN.md (`Display` for `ExerciseNameError`)
- Summary: `match value { Pattern => expression, ... }` runs the first arm whose pattern fits; it is an expression, so its value can be returned. Patterns depend on the matched type: enum variants like `Self::Empty`, or `Ok(name)` / `Err(error)` for a `Result`, which also binds the inner value to a name. The compiler checks that a `match` covers every variant (error E0004, "non-exhaustive patterns"); a new variant shows every place to update. `todo!()` is a placeholder that compiles but panics when reached; a catch-all `_` arm would silence the check and should be avoided for own enums. `self` is the value a method is called on, `Self` is the type. `format!` works like `write!` but returns a `String`. Error messages are one lowercase sentence without a trailing period and say what is allowed. Tests check one thing directly (`ExerciseNameError::Empty.to_string()`), and a `match` with an empty arm lets a test pass silently.
- Example: `match self { Self::Empty => write!(f, "exercise name is not allowed to be empty"), ... }`

## The `std::error::Error` trait
- Learned in: step 5 of PLAN.md (`ExerciseNameError` becomes an error type)
- Summary: `std::error::Error` marks a type as an error, so the rest of the ecosystem (functions returning any error, `main`, adapters) can handle it. It requires `Debug` and `Display`; without `Debug` the compiler refuses the impl. All its methods have default implementations, so the impl is often an empty block. Its method `source()` can name the error that caused this one.
- Example: `impl std::error::Error for ExerciseNameError {}`

## Enum variants with data and `crate::` paths
- Learned in: step 5 of PLAN.md (`TrainingError` in `crates/training/src/error.rs`)
- Summary: A variant can carry a value: `InvalidExerciseName(ExerciseNameError)` declares the type, `TrainingError::InvalidExerciseName(ExerciseNameError::Empty)` builds a value, and the pattern `InvalidExerciseName(error)` unpacks it under a name that exists only in that arm. `write!` always needs a format string first. An outer error message names the kind of error and appends the inner message via its `Display`. `use crate::module::Type;` is the absolute path from the crate root; modules are lowercase, types PascalCase. Each test checks the behavior of its own type and reuses what other types contribute.
- Example: `Self::InvalidExerciseName(error) => write!(f, "invalid exercise name: {}", error)`

## Defining a trait, `Vec<T>` and stubs
- Learned in: step 6 of PLAN.md (`ExerciseRepository` with `list()`)
- Summary: `pub trait Name { fn method(&self) -> Type; }` defines an own trait: signatures only, ending in `;`, no `pub` on the methods. `Vec<T>` is Rust's growable list that owns its items on the heap; `Vec::new()` creates an empty one, `vec![...]` one with items. A trait has no code of its own, so tests implement it with a stub: a unit struct (`struct EmptyCatalog;`, whose name is also its only value) with fixed answers. Types are imported directly (`use crate::exercise::Exercise;`), functions through their module. A method takes `self` (`value.method()`); an associated function without `self` is called as `Type::function()`.
- Example: `pub trait ExerciseRepository { fn list(&self) -> Result<Vec<Exercise>, RepositoryError>; }`

## `Option<T>` and `()` in results
- Learned in: step 6 of PLAN.md (`save` and `find_by_name` in `ExerciseRepository`)
- Summary: `Option<T>` is a prelude enum with `Some(T)` and `None` for values that may be missing; `None` is a value, and Rust has no `null`: only an `Option` can be empty, and the type shows it. `Option` means "not found is normal", `Result` means "something went wrong"; nested as `Result<Option<T>, E>` both can happen. `Result<(), E>` returns nothing useful on success (`Ok(())`). `.is_ok()` / `.is_err()` and `.is_some()` / `.is_none()` check only the variant. Unused trait parameters are named `_`. Imports that only tests need go into the test module; `use a::{B, C};` imports several items at once.
- Example: `fn find_by_name(&self, name: &ExerciseName) -> Result<Option<Exercise>, RepositoryError>;`

## `async`, `Future`, `.await` and async traits
- Learned in: step 6 of PLAN.md (async `ExerciseRepository`)
- Summary: An `async fn` returns a `Future`, a promise of a result that only runs when an executor drives it; `.await` (only inside `async fn`) waits for it and yields the result, so it comes before `.unwrap()` or `.is_ok()`. A public trait writes async methods as `fn m(&self) -> impl Future<Output = T> + Send;`: `Output` is an associated type (`Name = Type`), `impl Trait` means "some concrete type with this trait", and `Send` lets the future move between threads. Implementations may still write `async fn m(&self) -> T`. Async tests use `#[tokio::test] async fn`; `tokio` is a dev-dependency, so `cargo tree -e normal` shows it is not part of `training`.
- Example: `fn list(&self) -> impl Future<Output = Result<Vec<Exercise>, RepositoryError>> + Send;`

## The `From` trait
- Learned in: step 8 of PLAN.md (`TrainingError` from `RepositoryError` and `ExerciseNameError`)
- Summary: `impl From<Source> for Target { fn from(value: Source) -> Self { ... } }` describes a conversion; for errors it usually wraps the inner error in the matching variant. `Source` is a type parameter, so it goes straight into the angle brackets. Every `From` gives `.into()` for free when the target type is clear. `From` is in the prelude. A pattern `_` stands for a value that is not needed.
- Example: `impl From<RepositoryError> for TrainingError { fn from(error: RepositoryError) -> Self { Self::Repository(error) } }`

## Generic functions with `&impl Trait` and the `?` operator
- Learned in: step 8 of PLAN.md (`list_exercises` use case)
- Summary: A parameter `&impl Trait` accepts a reference to any type that implements the trait; the function may only use the trait's methods. This is dependency injection without a framework: tests pass a stub, the program passes the real repository. `expr?` on a `Result` unwraps `Ok(value)`, and on `Err(error)` returns `Err(error.into())` from the function at once, converting with `From`; it only works in functions that return a `Result`. After `?` the value is unwrapped, so it must be wrapped again for the return: `Ok(exercises)`. `.unwrap()` panics on `Err` and belongs only in tests or where an error would be a programming bug; errors that callers must handle go up with `?`, or are handled locally with `match`. `is_err()` only answers yes or no and is not a way to unwrap. A struct without fields is written `struct Name;` so that its name is also a value; `struct Name {}` needs `Name {}`.
- Example: `let exercises = repository.list().await?; Ok(exercises)`

## Interior mutability with `Mutex`, `let mut` and a fake repository
- Learned in: step 8 of PLAN.md (`FakeRepository` in the `use_cases` tests)
- Summary: `&self` only allows reading. `Mutex<T>` allows changing its value through `&self` while only one user at a time holds the lock: `Mutex::new(start)` creates it, `.lock().unwrap()` locks it and gives access, and the lock is released automatically at the end of the block. Variables are immutable by default; `let mut` makes them changeable. `vec.push(x)` appends, `vec.clone()` copies the whole list; storing from `&Exercise` and returning an owned `Vec<Exercise>` both need `Clone`. A fake is a simple but real implementation of a port for tests. Tests follow arrange, act, assert: prepare with the fake, call the use case, compare the full result (`Vec<Exercise>` is not comparable with `Vec<&Exercise>`). Moving a value is allowed; the error appears where the moved variable is used again.
- Example: `let mut exercises = self.exercises.lock().unwrap(); exercises.push(exercise.clone());`

## `for` loops and case-insensitive comparison
- Learned in: step 8 of PLAN.md (uniqueness rule in `add_exercise`)
- Summary: `for item in &list { ... }` visits every element by reference; without `&` the list would be moved into the loop. `return` inside the loop ends the whole function. `.to_lowercase()` returns a new lowercase `String`, so comparing both sides in lowercase ignores case. Order matters in a use case: validate and normalize the input first (cheap, and comparisons must use the trimmed value), then check rules against the repository, then save. The expected value in a test is fixed in advance and never derived from the result.
- Example: `for exercise in &exercises { if exercise.name().as_str().to_lowercase() == name.as_str().to_lowercase() { return Err(...); } }`

## Path dependencies between workspace crates
- Learned in: step 9 of PLAN.md (`storage` depends on `training`)
- Summary: A crate can depend on another crate in the same repo by path: `cargo add training --path crates/training -p storage` writes `training = { version = "0.1.0", path = "../training" }`, with the path relative to the dependent `Cargo.toml`. Dependencies point inward: `storage` knows `training`, never the other way round, because `training` only defines the port and uses `&impl ExerciseRepository` (dependency inversion). `cargo new --vcs none` avoids a nested Git repository, and `cargo new` adds the crate to the workspace `members`.
- Example: `crates/storage/Cargo.toml`

## `RwLock`, `Default` and errors in adapters
- Learned in: step 9 of PLAN.md (`InMemoryExerciseRepository` in `crates/storage`)
- Summary: `RwLock<T>` allows many readers at once (`.read()`) or one writer (`.write()`); it fits stores that are read more often than written. `#[derive(Default)]` gives a type a sensible start value via `Type::default()`; Clippy expects `Default` instead of a parameterless `new()`. Production adapters never `.unwrap()` a lock: a poisoned lock becomes a `RepositoryError` through `match`. A `match` as the last expression of a function is already the return value, so its arms need no `return`; inside a `let`, an arm needs `return` to leave the function early.
- Example: `match self.exercises.read() { Ok(exercises) => Ok(exercises.clone()), Err(error) => Err(RepositoryError::new(&error.to_string())) }`

## DTOs with `serde` and `schemars`, doc comments
- Learned in: step 10 of PLAN.md (`crates/mcp/src/dto.rs`)
- Summary: DTOs are plain types at the edge that describe the JSON going in and out, so the domain stays free of `serde` and the JSON contract stays stable. `#[derive(Deserialize)]` reads JSON into a struct (incoming), `#[derive(Serialize)]` writes it (outgoing); field names become JSON keys. `#[derive(JsonSchema)]` from `schemars` describes the input for the agent, and `///` doc comments become the descriptions in that schema; `//` comments do not. Rules belong on the input DTO. A conversion that only reads takes a reference: `impl From<&Exercise> for ExerciseResponse`, called with `ExerciseResponse::from(&exercise)`.
- Example: `/// Request to add a new exercise to the pool. #[derive(Deserialize, JsonSchema)] pub struct AddExerciseRequest { pub name: String }`

## `Arc`, generic structs and the `rmcp` tool macros
- Learned in: step 10 of PLAN.md (`McpServer` with the `list_exercises` tool)
- Summary: `Arc<T>` gives shared ownership: `Arc::new(value)` and `Arc::clone(&arc)` create more owners of the same value, freed when the last one ends; methods work through it, `&*arc` borrows the inner value. A generic struct names a type parameter with bounds, `pub struct S<R: Trait + Send + Sync + 'static>`, and its `impl<R: ...> S<R>` repeats them; the inserted type must satisfy all bounds. `Send` and `Sync` are auto traits the compiler derives when all fields have them; `'static` means no borrowed parts. Functions get the instance only if they declare `self`; `new` has none. `#[tool_router]` collects `#[tool]` methods (their `///` comment is the description for the agent), `#[tool_handler(router = self.tool_router)]` on an empty `impl ServerHandler` connects them to MCP. A tool returns `Result<Json<T>, String>`; `.map_err(|error| error.to_string())` turns a domain error into the text the agent sees, with a closure `|param| expression`.
- Example: `let exercises = training::use_cases::list_exercises(&*self.repository).await.map_err(|error| error.to_string())?;`

## Tool parameters, UUIDv7 and `.err()`
- Learned in: step 10 of PLAN.md (`add_exercise` tool in `McpServer`)
- Summary: A tool receives its input as `Parameters(request): Parameters<Dto>`; the pattern unpacks the tuple struct right in the parameter list, like `Ok(name)` in a `match`. New IDs are created at the edge with `Uuid::now_v7()` and handed to the domain. `&*self.repository` is needed because the use case takes the generic `&impl ExerciseRepository`, where Rust does not deref through the `Arc` on its own. `unwrap_err()` needs the success type to be `Debug`; `.err()` turns a `Result` into an `Option` of the error, so `.err().unwrap()` works without that.
- Example: `let exercise = training::use_cases::add_exercise(&*self.repository, id, &name).await.map_err(|error| error.to_string())?;`

## `Box<dyn Error>`, `self` by value and stdio
- Learned in: step 11 of PLAN.md (`McpServer::serve_stdio`)
- Summary: `Box<dyn Error>` holds any error type that implements `Error` (`dyn` = some type with this trait, `Box` = on the heap with a fixed size); `?` converts every such error into it. It fits code that only passes errors on or prints them; callers that must distinguish errors get an own enum. A method taking `self` without `&` consumes the value. A type can have several `impl` blocks. Over stdio, stdout belongs to the protocol: a `println!` would break it, so human output goes to stderr with `eprintln!`. Method names start with a verb that says what happens.
- Example: `pub async fn serve_stdio(self) -> Result<(), Box<dyn Error>> { let running = self.serve(stdio()).await?; running.waiting().await?; Ok(()) }`

## Binary crates, `#[tokio::main]` and the composition root
- Learned in: step 11 of PLAN.md (`crates/server`)
- Summary: `cargo new --bin` creates a binary crate: `src/main.rs` with `fn main`, built into an executable in `target/debug/`. `#[tokio::main]` starts the executor so `main` can be `async`; `tokio` is a normal dependency here (feature `rt-multi-thread`), not a dev-dependency. `main` may return `Result<(), Box<dyn Error>>`: on `Err` Rust prints the error and exits with a failure code. The binary is the composition root: the only place that picks the concrete repository and wires the adapters.
- Example: `let server = McpServer::new(Arc::new(InMemoryExerciseRepository::default())); server.serve_stdio().await`

## Integration tests, `tokio::spawn` and `move`
- Learned in: step 12 of PLAN.md (`crates/mcp/tests/end_to_end.rs`)
- Summary: Files in a crate's `tests/` folder are integration tests: each is its own crate that sees only the `pub` API (`use mcp::...`) and needs no `#[cfg(test)]`. A crate can list the same dependency again under `[dev-dependencies]` with extra features (here `rmcp` with `client`); they only apply when testing. `tokio::io::duplex` connects server and client in memory instead of stdin/stdout. `tokio::spawn(async move { ... })` runs a task alongside; `move` makes the block own the values it uses, because the task may outlive the surrounding code. `()` works as a minimal MCP client. Unordered results are sorted before comparing.
- Example: `tokio::spawn(async move { let running = server.serve(server_side).await.unwrap(); running.waiting().await.unwrap(); });`

## SQL migrations and compile-time checked queries with `sqlx`
- Learned in: SQLite plan, steps 2 to 5 (`crates/storage/src/sqlite.rs`)
- Summary: A migration is a numbered SQL file (`0001_create_exercises.sql`) that changes the schema once; `sqlx::migrate!()` embeds the files at compile time and `.run(&pool)` applies the missing ones. `CREATE TABLE` defines columns with types and constraints (`PRIMARY KEY`, `NOT NULL`, `UNIQUE`, `COLLATE NOCASE`). One `connect` per database builds a connection pool (builder pattern) and runs migrations; every repository gets a clone of the pool. `sqlx::query!` checks SQL against the dev database at compile time and returns rows with typed fields; values go in as `?` parameters, never into the SQL text, which prevents SQL injection. Text from the database is turned back into domain types with their validating constructors, and errors become `RepositoryError`. Tests use a fresh `:memory:` database; a test that expects an error keeps the `Result` instead of unwrapping it.
- Example: `sqlx::query!("INSERT INTO exercises (id, name) VALUES (?, ?)", id, name).execute(&self.pool).await`

## Environment variables
- Learned in: SQLite plan, step 6 (`crates/server/src/main.rs`)
- Summary: Settings come from outside the program through environment variables, so the same binary runs locally, in Docker or on a server. `std::env::var("NAME")` returns a `Result`; `.unwrap_or_else(|_| default)` falls back to a default value. Variable names are plain text: a typo compiles fine and silently uses the default, so it has to be checked by running the program.
- Example: `let path = std::env::var("ATHLETES_DATABASE_PATH").unwrap_or_else(|_| "athletes.db".to_string());`

## Signed integers and validating through a library
- Learned in: training plan, step 1 (`IsoWeek` in `crates/training/src/week.rs`)
- Summary: `i16` and `i8` are signed integers of 16 and 8 bits; a domain type uses the same integer types as the library it builds on, so nothing needs converting. A constructor can delegate tricky rules to a library (`jiff` knows which years have an ISO week 53) and still return its own type and error: `map_err(|_| OwnError::Variant)` replaces only the error inside `Err`, so the closure returns the bare error, never `Err(...)`. Tests target the rule the library is used for (week 53 in 2026 vs. 2025), not only cases a simple `if` could catch.
- Example: `ISOWeekDate::new(year, week, Weekday::Monday).map_err(|_| IsoWeekError::Invalid)?;`

## Dates with `jiff` and boolean expressions
- Learned in: training plan, step 1 (`IsoWeek::contains`)
- Summary: `jiff::civil::Date` is a calendar date without time or time zone and is `Copy`; `date(2026, 12, 11)` builds one in tests (panics on invalid dates), `Date::new` returns a `Result`. `date.iso_week_date()` gives the ISO year and week, which can differ from the calendar year (2027-01-01 is in 2026-W53). `&&` joins conditions, `!` negates a `bool`. An `if` without `else` has the value `()`, so it cannot return a value by itself: use `return` inside it, or return the condition directly since it already is a `bool`. Tests for a `bool` function need a `false` case too, otherwise "always true" passes.
- Example: `self.year == iso.year() && self.week == iso.week()`

## Format width in placeholders
- Learned in: training plan, step 1 (`Display` for `IsoWeek`)
- Summary: A placeholder can carry a format spec after `:`. `{:02}` pads a number to at least two characters with leading zeros (`5` → `05`); tests cover the padded case.
- Example: `write!(f, "{}-W{:02}", self.year, self.week)`

## `NonZeroU32` and validated types inside other types
- Learned in: training plan, step 2 (`RepRange` in `crates/training/src/prescription.rs`)
- Summary: `std::num::NonZeroU32` cannot hold 0: `NonZeroU32::new(n)` returns `Some` for every other number and `None` for 0, `.get()` gives the plain `u32` back, and two of them compare with `<`, `>`, `>=` directly. Plain numbers never turn into `NonZeroU32` on their own. A rule the type cannot express (min below max) goes into a small type with private fields and a checking constructor. A public function may only return public types. Error names state the actual rule (`MinNotBelowMax`), and each value has exactly one representation (8–8 is `Fixed(8)`, not a range).
- Example: `RepRange::new(min, max)` returns `Err(RepRangeError::MinNotBelowMax)` when `min >= max`

## Struct-like enum variants
- Learned in: training plan, step 2 (`RepsTarget`)
- Summary: An enum variant can have no data (`Max`), one unnamed value (`Fixed(NonZeroU32)`) or named fields like a struct (`Hold { seconds: NonZeroU32 }`). A struct-like variant is not a type of its own: it cannot be a parameter type, has no own methods, and its fields are as visible as the enum and are read through `match`. Rules that need private fields and a checking constructor therefore live in a real struct (`RepRange`) that a variant carries. An enum holding a `String` can be `Clone` but not `Copy`.
- Example: `pub enum RepsTarget { Fixed(NonZeroU32), Range(RepRange), Max, Amrap, Hold { seconds: NonZeroU32 }, Complex { reps: NonZeroU32, scheme: String } }`

## `Option` as a field
- Learned in: training plan, step 2 (`LoadTarget`)
- Summary: `Option<T>` can be a field, not only a return value: the value may be present or missing, as in "by feel" vs. "by feel, at most 40 kg" in one variant. `NonZeroU8` is the 8-bit sibling of `NonZeroU32` (1 to 255), enough for percentages above 100 too. A type can derive `Copy` only when every field is `Copy` (`Weight`, `ExerciseId`, `NonZeroU8`, `Option<Weight>`).
- Example: `ByFeel { cap: Option<Weight> }`

## `&mut self` and newtypes against mix-ups
- Learned in: training plan, step 3 (`ExerciseSet::record`, `Reps`, `Seconds`)
- Summary: A method taking `&mut self` may change the value it is called on; the caller needs a `let mut` variable, and while the mutable borrow lives nobody else may access the value. An `Option` field starts as `None` and is replaced with `Some(...)` when data arrives. Two values of the same primitive type next to each other in a constructor (`u32` reps and `u32` seconds) can be swapped unnoticed; newtypes (`Reps`, `Seconds`) turn that into a compile error. Tests compare the whole recorded value (`Some(actual_set)`), not one field of it.
- Example: `pub fn record(&mut self, actual: ActualSet) { self.actual = Some(actual); }`

## Slices and `Option::as_deref`
- Learned in: training plan, step 4 (`SessionExercise`)
- Summary: A getter for a list returns a slice `&[T]`, a borrowed view on a sequence: `&self.items` turns `&Vec<T>` into `&[T]` automatically, like `&String` into `&str`. Callers can read, index and loop, but not add or remove. A getter for `Option<String>` returns `Option<&str>` with `.as_deref()`, which borrows the text inside the `Option` instead of copying it. Without `&`, a getter would try to move the field out of `&self`.
- Example: `pub fn sets(&self) -> &[ExerciseSet] { &self.sets }`, `pub fn note(&self) -> Option<&str> { self.note.as_deref() }`

## Changing one element of a list with `get_mut`
- Learned in: training plan, step 4 (`SessionExercise::record_set`)
- Summary: Positions in a `Vec` are `usize` and start at 0. `list[i]` panics on a missing position; `list.get_mut(i)` returns `Option<&mut T>` and needs `&mut self`, `list.get(i)` the read-only `Option<&T>`. `.ok_or(error)` turns an `Option` into a `Result`, so `?` can return the error. Tests for a method that writes one field also check that neighbouring fields stay untouched, with distinct values so a mix-up shows.
- Example: `let set = self.sets.get_mut(position).ok_or(SessionExerciseError::SetNotFound)?;`

## `if let`, tuples, let chains and `match` guards
- Learned in: training plan, step 4 (`RunDetails::new`)
- Summary: `if let Pattern = value { ... }` runs the block only when the pattern fits; it is a `match` with one interesting case and "do nothing" otherwise. Right of `=` stand existing values, left of it the pattern names new variables for the inner values. A tuple `(a, b)` groups values so one pattern can check both (`(Some(min), Some(max))`). Patterns check shape, not comparisons: a let chain adds a condition with `&&` (`if let ... = ... && min > max`, edition 2024), a `match` arm adds one with a guard (`Some(x) if x > 8 =>`), and fixed number ranges use `4..=8`. `PartialOrd` enables `<` and `>` on an own type. Several similar test cases can run in a `for` loop over a `vec!`.
- Example: `if let (Some(min), Some(max)) = (distance_min, distance_max) && min > max { return Err(RunDetailsError::MinAboveMax); }`

## Submodules in a folder and `pub use`
- Learned in: training plan, step 4 (splitting `session.rs`)
- Summary: A module can have submodules in a folder with its own name: `session.rs` declares `pub mod exercise;` and Rust loads `session/exercise.rs`. `pub use exercise::SessionExercise;` re-exports a type, so callers write `session::SessionExercise` and need not know the internal split; the path goes down to the type, since re-exporting the module name itself collides with `pub mod`. A file growing past about 300 lines, or holding unrelated types, is split this way in a pure refactor commit; the test count must stay the same.
- Example: `pub mod exercise; pub use exercise::{SessionExercise, SessionExerciseError};`

## Enum variants that carry data to rule out invalid states, and `matches!`
- Learned in: training plan, step 4 (`Session`, `SessionForm`)
- Summary: Data that only belongs to one kind lives inside that variant (`SessionForm::Endurance(EnduranceDetails)`), so a run without details or a rest day with details cannot be built. `matches!(value, Pattern)` returns a `bool` for "is it this variant?"; patterns can use `|`, `_` and `{ .. }`. Storing it in a variable (`let is_rest = matches!(...)`) keeps several rules readable. Fixed facts (form, own vs. external, status) are types; names and planning rules (sport, session size, priority) are data or agent knowledge. Each rule gets a test for the case it must allow, not only for the case it rejects.
- Example: `if !is_rest && discipline.is_none() { return Err(SessionError::MissingDiscipline); }`

## Temporary values and references
- Learned in: training plan, step 6 (`Event::new`)
- Summary: A value that is not stored in a variable is a temporary and is freed at the end of the statement. A reference into it, such as `name.to_string().trim()`, would outlive it, so the compiler rejects it (E0716). Borrow from a value that lives long enough (the parameter itself: `name.trim()`) and turn the result into an owned `String` where it is kept.
- Example: `let name = String::from(name.trim());`

## `.iter()`, `.iter_mut()` and the `MutexGuard`
- Learned in: training plan, step 8 (fake `WeekRepository`)
- Summary: `lock().unwrap()` returns a `MutexGuard`, which holds the lock while it lives and gives access to the value behind it; methods of the inner list can be called on it directly, but a `for` loop needs `.iter()`. `.iter()` yields a shared reference to each element and leaves the list in place, so returning an element needs `.clone()`. `.iter_mut()` yields `&mut` references that change elements inside the list; it needs a mutable binding. A value moved inside a loop body counts as moved on every pass, so `return` right after the move tells the compiler no further pass follows.
- Example: `for training_week in weeks.iter_mut() { if training_week.week() == week { training_week.update_notes(notes); return Ok(()); } }`

## Closures and `Vec::retain`
- Learned in: training plan, step 8 (fake `SessionRepository::remove_session`)
- Summary: A closure is a nameless function written where it is needed: parameters between `|…|`, then the expression it returns. It can use variables from its surroundings without passing them. `Vec::retain(closure)` keeps only the elements for which the closure returns `true`; the closure receives each element as a reference.
- Example: `sessions.retain(|session| session.id() != id);`

## `.iter().any(…)`
- Learned in: training plan, step 8 (`add_session_exercise`)
- Summary: `any` walks the elements and returns `true` as soon as the closure returns `true` for one of them, otherwise `false`. The closure receives each element as a reference. It answers "is there at least one …?" without a loop and a flag.
- Example: `exercises.iter().any(|exercise| exercise.id() == new_exercise.exercise_id())`

## `Option::map` and `str::parse`
- Learned in: training plan, step 10 (`SqliteEventRepository`)
- Summary: `Option::map(closure)` turns `Some(x)` into `Some(closure(x))` and leaves `None` as `None`; it works on one value or none, not on a list. A function that takes exactly the inner value can be passed instead of a closure (`map(Meters::new)`). `text.parse()` converts text into another type and returns a `Result`, because the conversion can fail; the target type comes from how the result is used or from an annotation. Errors from the database are turned into `RepositoryError` with `map_err` and `?` instead of `unwrap`, so a broken row does not crash the server.
- Example: `let distance = event.distance().map(|m| m.meters());` and `let date = self.date.parse().map_err(|error| RepositoryError::new(&format!("invalid date in database: {error}")))?;`
