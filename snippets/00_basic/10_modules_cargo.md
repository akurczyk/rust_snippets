# Modules, Crates, Cargo, and rustc

## The mental model

Rust organizes code in a tree:

```
crate (root)
 └── module
      └── submodule
           └── item (fn, struct, enum, trait, const, …)
```

A **crate** is the unit of compilation (one binary or one library).
A **module** is a namespace inside a crate — declared with `mod`.

---

## Declaring modules

### Inline

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }

    pub mod trig {
        pub fn sin_approx(x: f64) -> f64 { x - x.powi(3) / 6.0 }
    }
}

fn main() {
    println!("{}", math::add(2, 3));
    println!("{:.4}", math::trig::sin_approx(0.5));
}
```

### File-based (the normal way)

`mod foo;` without a body tells Rust: "load this module from a file."

```
src/
├── main.rs        ← crate root; `mod math;` lives here
├── math.rs        ← content of the `math` module
└── math/
    └── trig.rs    ← content of `math::trig`  (needs `pub mod trig;` in math.rs)
```

**main.rs**
```rust
mod math;          // loads src/math.rs
use math::add;

fn main() {
    println!("{}", add(2, 3));
    println!("{:.4}", math::trig::sin_approx(0.5));
}
```

**src/math.rs**
```rust
pub mod trig;      // loads src/math/trig.rs

pub fn add(a: i32, b: i32) -> i32 { a + b }
```

**src/math/trig.rs**
```rust
pub fn sin_approx(x: f64) -> f64 { x - x.powi(3) / 6.0 }
```

> The old convention used `mod.rs` (e.g. `src/math/mod.rs`). Both work.
> The file-per-module style (`math.rs` + `math/` directory) is now preferred.

---

## Visibility

| Keyword              | Visible to…                          |
|----------------------|--------------------------------------|
| (nothing / private)  | only the current module              |
| `pub`                | everyone                             |
| `pub(crate)`         | anywhere inside this crate           |
| `pub(super)`         | the parent module only               |
| `pub(in path)`       | the specified ancestor module        |

```rust
mod outer {
    pub(crate) fn crate_visible() {}
    pub(super) fn parent_visible() {}

    mod inner {
        pub fn public_fn() {}
        fn private_fn() {}  // only inner can call this
    }
}
```

---

## `use` — bring paths into scope

```rust
use std::collections::HashMap;          // bring one item
use std::io::{self, Read, Write};       // bring multiple from the same path
use std::collections::HashMap as Map;   // rename on import

// Glob import (avoid in production code — pollutes namespace)
use std::collections::*;
```

### Relative paths

```rust
mod utils {
    pub fn helper() {}
}

mod app {
    use super::utils;          // super = parent module
    use crate::utils::helper;  // crate = absolute from root

    fn run() {
        utils::helper();
        helper();
    }
}
```

---

## Naming conventions

| Thing              | Convention          | Example                      |
|--------------------|---------------------|------------------------------|
| module / file      | `snake_case`        | `http_client.rs`, `mod http_client` |
| function / method  | `snake_case`        | `parse_headers()`            |
| variable / field   | `snake_case`        | `byte_count`                 |
| struct / enum / trait | `PascalCase`    | `HttpClient`, `ParseError`   |
| enum variant       | `PascalCase`        | `NotFound`, `InternalError`  |
| constant / static  | `SCREAMING_SNAKE`   | `MAX_RETRIES`, `DEFAULT_PORT`|
| type alias         | `PascalCase`        | `type Result<T> = …`         |
| lifetime           | short lowercase     | `'a`, `'buf`                 |
| generic param      | single uppercase    | `T`, `K`, `V`                |

File names follow the module name exactly (`snake_case`, `.rs` extension).

---

## Project layouts

### Binary crate (application)

```
my_app/
├── Cargo.toml
└── src/
    ├── main.rs        ← entry point; fn main()
    ├── config.rs
    └── handlers/
        ├── auth.rs
        └── api.rs
```

### Library crate

```
my_lib/
├── Cargo.toml
└── src/
    ├── lib.rs         ← entry point; no fn main()
    ├── parser.rs
    └── types.rs
```

### Both in one (the common pattern)

```
my_project/
├── Cargo.toml
└── src/
    ├── main.rs        ← thin binary; calls lib code
    ├── lib.rs         ← library API
    └── ...
```

---

## External dependencies with Cargo

### Cargo.toml

```toml
[package]
name    = "my_app"
version = "0.1.0"
edition = "2021"

[dependencies]
serde       = { version = "1", features = ["derive"] }
serde_json  = "1"
reqwest     = { version = "0.12", features = ["json"] }
tokio       = { version = "1", features = ["full"] }

[dev-dependencies]        # only compiled for tests/benchmarks
pretty_assertions = "1"
```

### In code

```rust
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct User {
    name: String,
    age:  u32,
}

fn main() {
    let u = User { name: "Alice".into(), age: 30 };
    let json = serde_json::to_string(&u).unwrap();
    println!("{json}");
}
```

---

## Publishing a crate (lib) to crates.io

1. Write your library in `src/lib.rs` (and submodules).
2. Fill in `Cargo.toml`:
   ```toml
   [package]
   name        = "my_awesome_lib"
   version     = "0.1.0"
   edition     = "2021"
   description = "Does something awesome"
   license     = "MIT OR Apache-2.0"
   repository  = "https://github.com/you/my_awesome_lib"
   ```
3. Write doc comments (`///`) on every public item.
4. `cargo doc --open` — preview generated docs locally.
5. `cargo login` — authenticate with crates.io (needs API token).
6. `cargo publish --dry-run` — check for errors without uploading.
7. `cargo publish` — upload.

Consumers add your crate with:
```toml
[dependencies]
my_awesome_lib = "0.1"
```

---

## Essential Cargo commands

```bash
cargo new my_app          # new binary project
cargo new --lib my_lib    # new library project
cargo build               # compile (debug, fast)
cargo build --release     # compile (optimised, slow)
cargo run                 # build + run the binary
cargo run -- arg1 arg2    # pass arguments to the program
cargo check               # type-check without producing a binary (fastest)
cargo test                # run all tests
cargo test my_fn          # run tests whose name contains "my_fn"
cargo add serde           # add a dependency to Cargo.toml
cargo add serde --features derive
cargo remove serde        # remove a dependency
cargo update              # update dependencies to newest compatible versions
cargo doc --open          # build and open HTML docs
cargo fmt                 # auto-format all source files
cargo clippy              # lint (catches common mistakes and style issues)
cargo clean               # delete the target/ directory
```

---

## rustc — the compiler directly

For single-file programs (like these snippets), you can skip Cargo:

```bash
rustc hello.rs                     # compile → ./hello  (or hello.exe on Windows)
rustc hello.rs -o greet            # specify output name
rustc hello.rs --edition 2021      # specify edition (2015/2018/2021)
rustc hello.rs -O                  # optimised build (-O = -C opt-level=2)
rustc --explain E0308              # explain a specific error code
rustc --edition 2021 async_demo.rs # async/await requires edition 2021+
```

For anything with multiple files or external dependencies, use Cargo instead.
`rustc` is to Cargo what `javac` is to Maven — fine for one file, unwieldy for a project.

---

## Re-exporting (`pub use`)

Control what your library's public API looks like, regardless of internal module structure:

```rust
// src/lib.rs
mod parser;   // internal
mod types;    // internal

// re-export only what users need:
pub use types::Config;
pub use parser::parse;
```

Users write `use my_lib::Config` rather than `use my_lib::types::Config`.
