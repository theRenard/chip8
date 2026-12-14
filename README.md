# CHIP-8 in Rust

A learning project that builds a CHIP-8 emulator from the machine state up, with a Rust core that runs independently of the emulator’s user interface.

## Learning notes

The [learning notes](docs/learning-notes/README.md) follow the project from Cargo basics through the first machine state. The [next lesson](docs/learning-notes/03-rom-slices.md) explores how a future ROM loader can borrow a sequence of bytes.

## Run the tests

Use a Rust toolchain that supports the 2024 edition. From the project root, run:

```sh
cargo test --workspace
```

## Phase 1 · Machine state

[`chip8-core`](crates/chip8-core/src/lib.rs) owns 4 KiB of memory, 16 general-purpose registers, an index register, a program counter, a 16-entry return stack, and two timers. Storage starts at zero and the program counter starts at `0x200`, the conventional CHIP-8 program load address. Font data will be installed when ROM loading is added.

- A Cargo **workspace** groups related crates and shares a lockfile. The core is a **library crate**, so tests and future hosts can call it directly.
- A fixed-size array like `[u8; 4096]` encodes both the element type and the size. Each `u8` holds one byte. Addresses and return addresses use `u16`, while the stack depth uses `usize`, Rust’s array index type.
- The `Chip8` struct owns the machine’s state. The public fields make it easy to inspect during this phase. `Chip8::new()` creates a machine in its initial state.

## Roadmap

1. **Machine state** — create the core and test the initial values.
2. **Load and fetch** — install the font data, load a ROM with bounds checks, and fetch a two-byte instruction in big-endian order.
3. **Decode and execute** — add a few instructions at a time with tests for register updates, control flow, and stack behavior.
4. **Machine I/O** — add the framebuffer, keypad, timer ticks, and sound state. Document compatibility choices as they arise.
5. **Built-in inspection tools** — write Rust tools to disassemble instructions and inspect registers and memory. Add single-stepping so the emulator can show how each instruction changes the machine.
6. **Emulator UI** — integrate the inspection tools alongside the emulator display and controls. Choose a Rust UI library when we reach this phase. If we decide to support a browser build, revisit whether it needs a separate `chip8-wasm` crate.
