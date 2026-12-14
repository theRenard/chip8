# Borrowing ROM bytes

The [machine constructor](../../crates/chip8-core/src/lib.rs) sets the program counter to `0x200`. The memory at that address still contains zero. How will we get the first byte of a program there?

## From a ROM offset to a memory address

A CHIP-8 ROM is a sequence of bytes. Its first byte has offset zero. To find the destination of each byte, add its offset to `PROGRAM_START`.

| Offset in the ROM | Byte | Destination address |
| --- | --- | --- |
| 0 | `0x60` | `0x200` |
| 1 | `0x0A` | `0x201` |
| 2 | `0x61` | `0x202` |

These are the first three bytes of an example program. Each memory cell holds one byte, so each step advances the address by one.

## One function, two lengths

The machine's memory has a fixed array type, `[u8; MEMORY_SIZE]`. ROMs vary in length. In this standalone experiment, the same function reads the length of two different arrays.

```rust
fn read_rom(rom: &[u8]) {
    println!("{}", rom.len());
}

fn main() {
    read_rom(&[0; 3]);
    read_rom(&[0; 100]);
}
```

In `rom: &[u8]`, the name is `rom`. The slice type `[u8]` describes a contiguous sequence of bytes. The `8` tells us how many bits each element holds. The `&` gives the function a shared reference to the slice. It can read the bytes and their count while the caller retains ownership.

Each call borrows an array. Rust supplies a slice reference with the corresponding length. The first call prints `3` and the second prints `100`.

In TypeScript, `Uint8Array.subarray()` also gives you a view that shares the original bytes. A JavaScript view lets you write through it. Rust's shared `&[u8]` gives read-only access to those bytes.

Borrowing the ROM leaves the machine's memory untouched. The future loader will check that the bytes fit and then copy them into memory.

## Try it

The machine has 4096 bytes of memory. The program starts at decimal address 512. How many bytes can we copy before reaching the end of memory?

- A. 3583
- B. 3584
- C. 4096

## Personal reflections

<!-- How would you explain the difference between borrowing the ROM and copying it into memory? -->
