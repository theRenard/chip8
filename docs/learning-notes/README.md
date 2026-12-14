# Learning Notes

These notes follow the construction of a CHIP-8 emulator in Rust. Each note starts with a piece of the project and explains the Rust and machine architecture concepts needed to understand it.

1. [How Cargo organizes the project](01-cargo-project-layout.md) covers the workspace, package, library crate, lockfile, and build outputs.
2. [The first machine state](02-machine-state.md) walks through `lib.rs`, from the machine constants and fields to the constructor and unit tests.
3. [Borrowing ROM bytes](03-rom-slices.md) explores slices, shared references, and where each byte will go in memory.

The notes include small exercises and space for personal reflections. They can be adapted into articles later.
