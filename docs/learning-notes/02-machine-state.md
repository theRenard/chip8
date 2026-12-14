# The first machine state

An emulator represents the machine's state as data. The [core source](../../crates/chip8-core/src/lib.rs) holds the memory, registers, return stack, and timers that make up our initial CHIP-8 state.

## Constants and fields

`const` gives a fixed value a name. `MEMORY_SIZE` is 4096, `REGISTER_COUNT` is 16, and `STACK_DEPTH` is 16. These sizes use `usize`, the unsigned integer type Rust uses for indexing arrays. `PROGRAM_START` is a `u16` because it is a CHIP-8 address. The `pub` keyword makes the constants, the struct, and its fields accessible from outside the library.

A bit can be zero or one. Eight bits make a byte, which can represent 256 distinct values. In Rust, a `u8` holds an unsigned integer from 0 to 255. In TypeScript, `Uint8Array` is a familiar way to work with a sequence of bytes.

The declaration `pub memory: [u8; MEMORY_SIZE]` gives the machine a public field with a fixed array of 4096 bytes. Rust includes the array length in its type. An address is a position in this simulated memory, from 0 to 4095.

A register holds a small value that machine instructions can use directly. The field `v` contains 16 general-purpose byte registers. The index register `i` can hold an address. The program counter `pc` holds the address of the next instruction. Both use a `u16`, an unsigned 16-bit integer.

The constructor sets `pc` to `PROGRAM_START`, which is `0x200`. The prefix `0x` indicates hexadecimal. In decimal, the value is 512, the position where we plan to load the first byte of a CHIP-8 program.

## Constructing a machine

`impl Chip8` groups functions associated with the type. The function `new()` can be called as `Chip8::new()` before any machine exists. It plays the role of `new Chip8()` in TypeScript. `new` is a conventional Rust function name.

Inside `impl Chip8`, `Self` is another name for `Chip8`. In `pub fn new() -> Self`, it names the return type. In `Self { ... }`, it identifies the struct whose fields we are initializing. The struct expression is the last expression in the function body, so its value is returned. Both uses can be spelled `Chip8` here.

The field declaration `[u8; MEMORY_SIZE]` describes an array of 4096 bytes. The expression `[0; MEMORY_SIZE]` creates that array with zero in every slot. The field type tells Rust to interpret the zero as a `u8`.

The program counter and the byte at its address are separate values. A newly constructed machine has `pc` set to `0x200` and a zero byte at that address. Writing `0xAB` to that byte leaves the program counter at `0x200`.

The stack starts with 16 zeroed `u16` cells for return addresses and `sp` set to zero. Here `sp` counts occupied cells and uses `usize`. After saving the first return address in `stack[0]`, the count is one. When the stack contains an address, its last occupied index is `sp - 1`.

Both timers are `u8` values and start at zero. Programs can use `delay_timer` to measure an interval. The machine will sound a tone while `sound_timer` is above zero. A sound timer set to 30 lasts about half a second at 60 ticks per second.

Rust's `Default` trait gives callers a standard way to request a default value, including in generic code. We tried `impl Default for Chip8` with a `default()` function that called `Self::new()`. The current example uses `Chip8::new()` as its sole constructor.

## Why programs start at 0x200

On the original RCA COSMAC VIP, the CHIP-8 interpreter occupied addresses `0x0000` through `0x01FF`. The user program started at `0x0200`, the first address after those 512 bytes. Our interpreter runs as Rust code outside the simulated memory array. We keep the original program address because existing CHIP-8 programs may jump to fixed addresses based on that layout. [RCA COSMAC VIP Instruction Manual, p. 36](https://bitsavers.computerhistory.org/components/rca/cosmac/COSMAC_VIP_Instruction_Manual_1978.pdf#page=37)

## Testing the initial state

`mod tests` declares a child module inside the crate's root module, `lib.rs`. The attribute `#[cfg(test)]` includes the module when compiling the library for unit tests. Within that module, `use super::Chip8;` brings the parent's `Chip8` into scope. Think of `super::` as going up one module, like going up a directory with `../` in a TypeScript import. TypeScript's class keyword `super` refers to a base class.

`#[test]` marks each function for the test runner. Each test creates a fresh machine with `let chip = Chip8::new();`. Rust infers the type of `chip` from the constructor's return type. The `assert_eq!` macro fails the test when its two arguments differ. For an array, that comparison covers every element.

The first test checks memory, the general-purpose registers, the index register, and the program counter. The second checks the stack, its occupied count, and both timers.

## Try it

Temporarily change `pc: PROGRAM_START` to `pc: 0x201`. Predict which test will fail and what values it will compare, then run `cargo test --workspace`. Restore the original line and check that both tests pass again.

## Personal reflections

<!-- What surprised you? Which idea would you like to explain again in your own words? -->
