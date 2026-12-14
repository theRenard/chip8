# How Cargo organizes the project

Cargo is Rust's build tool and package manager. In this repository, it builds the emulator core and runs its tests. The layout follows Cargo conventions. The project was scaffolded by writing the manifests and library file directly.

| Path | Role |
| --- | --- |
| [Cargo.toml](../../Cargo.toml) | Workspace manifest. Lists the packages Cargo should manage together. |
| [crates/chip8-core/Cargo.toml](../../crates/chip8-core/Cargo.toml) | Package manifest. Names the core and declares its version and Rust edition. |
| [crates/chip8-core/src/lib.rs](../../crates/chip8-core/src/lib.rs) | Root source file of the library crate. Cargo recognizes this path by convention. |
| [Cargo.lock](../../Cargo.lock) | Generated record of the resolved package versions. Keep it in Git for this project. |
| `target/` | Generated build files, including the compiled library and test executable. Git ignores it. |

## Read the two manifests

The root manifest starts with `[workspace]`. A **workspace** groups related Cargo packages that can share a lockfile and build directory. Think of a TypeScript monorepo with a root workspace manifest. The `members` line lists the one package we have today. The `resolver = "3"` line selects Cargo's dependency resolution rules. It matters as dependencies are added.

The core manifest starts with `[package]`. A **package** is what Cargo manages through a manifest, somewhat like a package with its own `package.json`. Its `name` is `chip8-core`, its `version` is `0.1.0`, and `edition = "2024"` selects the Rust language edition for its source. The edition and the package version describe different things.

A **crate** is a unit the Rust compiler compiles. Because the package has a `src/lib.rs`, Cargo discovers a library crate there. The library holds the emulator logic that the tests and a future UI can use.

## Read the generated files

The lockfile is roughly analogous to a frontend lockfile. Right now it lists only our local package because the core has no external dependencies. The `version = 4` at the top identifies the lockfile format. The `version = "0.1.0"` lower down is the package version.

The `target/` directory is closer to a frontend build output and cache directory. When Cargo runs the tests, it compiles the library and a test executable, then runs that executable. A later run can reuse build artifacts. The root `.gitignore` contains `/target/`, so those generated files stay local.

## Try it

Run `cargo test --workspace --locked` from the project root. Find the line that says Cargo is running the unit tests and look for the path under `target/debug/`. The `--locked` flag requires Cargo to use the existing lockfile without updating it.

## Personal reflections

<!-- What felt familiar from TypeScript? What distinction would you explain in your own words? -->
