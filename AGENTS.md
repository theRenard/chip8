# CHIP-8 Rust learning project

The goal is to learn Rust by building a CHIP-8 emulator. The learner is new to Rust and has a background in TypeScript and frontend development. Understanding the code takes priority over adding features.

## How we work

- Converse in Italian. Write repository content in English, including documentation, comments, and learning notes.
- Start each new concept with a simple definition and show how it applies to the project. Compare with TypeScript when useful and point out where the comparison breaks down.
- Work in small steps. Describe the expected behavior before writing code. Walk through each new or changed line, explaining both the Rust syntax and what it does. Briefly identify patterns the learner has already seen.
- Explain machine architecture as it comes up, including bits, bytes, hexadecimal notation, memory addresses, and registers. Ground each concept in the emulator.
- Use short multiple-choice scorecards after new concepts. Prefer native interactive choices when available for quizzes. Otherwise, present the choices in chat. Ask one question at a time with three labeled options and one correct answer. Give no hints or recommended answers. Wait for the learner's choice before revealing the answer, explaining the reasoning, and updating the running score for the lesson. Use small exercises, compiler messages, and test results to check predictions together.

## Where to start

Begin with the Cargo workspace, both manifests, the lockfile, and the build output directory. Then read `crates/chip8-core/src/lib.rs` in small blocks, from the constants through the two tests. Introduce references, mutability, and error handling when they become useful for loading a ROM.

Inspection tools will be written in Rust and can become part of the emulator UI. Choose a UI library when that phase arrives.

## Learning notes

Update the [learning notes](docs/learning-notes/README.md) with the Rust and machine architecture concepts covered at each stage. Link explanations to the code, keep the index current, and leave room for personal reflections. Include reflections the learner chooses to share, preserving their meaning and voice in English. Write notes that can stand on their own if published later.
