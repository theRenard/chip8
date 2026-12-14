//! Platform-independent CHIP-8 machine state.

pub const MEMORY_SIZE: usize = 4096;
pub const REGISTER_COUNT: usize = 16;
pub const STACK_DEPTH: usize = 16;
pub const PROGRAM_START: u16 = 0x200;

/// CPU, memory, and timers for a baseline CHIP-8 machine.
pub struct Chip8 {
    /// Byte-addressable memory shared by programs and data.
    pub memory: [u8; MEMORY_SIZE],
    /// General-purpose registers V0 through VF.
    pub v: [u8; REGISTER_COUNT],
    /// Index register, commonly used to hold a memory address.
    pub i: u16,
    /// Address of the next instruction.
    pub pc: u16,
    /// Return addresses for subroutine calls.
    pub stack: [u16; STACK_DEPTH],
    /// Number of occupied stack entries.
    pub sp: usize,
    pub delay_timer: u8,
    pub sound_timer: u8,
}

impl Chip8 {
    /// Creates a machine with zeroed storage and the program counter at 0x200.
    pub fn new() -> Self {
        Self {
            memory: [0; MEMORY_SIZE],
            v: [0; REGISTER_COUNT],
            i: 0,
            pc: PROGRAM_START,
            stack: [0; STACK_DEPTH],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Chip8;

    #[test]
    fn new_machine_starts_with_clear_memory_and_registers() {
        let chip = Chip8::new();

        assert_eq!(chip.memory, [0; 4096]);
        assert_eq!(chip.v, [0; 16]);
        assert_eq!(chip.i, 0);
        assert_eq!(chip.pc, 0x200);
    }

    #[test]
    fn new_machine_starts_with_an_empty_stack_and_stopped_timers() {
        let chip = Chip8::new();

        assert_eq!(chip.stack, [0; 16]);
        assert_eq!(chip.sp, 0);
        assert_eq!(chip.delay_timer, 0);
        assert_eq!(chip.sound_timer, 0);
    }
}
