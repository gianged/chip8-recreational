# Project: Learning CHIP-8 Virtual Machine Development in Rust

## Objective

Implement a small CHIP-8 interpreter (commonly called a CHIP-8 emulator) in Rust to understand virtual machines, instruction sets, memory, registers, binary formats, and the fetch-decode-execute cycle.

The developer should implement the virtual machine rather than use an existing emulator library. The goal is learning and experimentation, not maximum compatibility or production performance. Start with a headless CPU and add a graphical frontend only after basic instructions work.

## Division of responsibility

The developer writes the implementation. Codex acts as a mentor, documentation assistant, and code reviewer.

### Codex should

- Explain virtual machine concepts, instruction encoding, execution order, memory layout, bitwise operations, and architectural trade-offs.
- Explain each CHIP-8 instruction's behavior, including operands, state changes, and relevant edge cases, when asked.
- Use concrete hexadecimal values, register diagrams, and step-by-step instruction traces to illustrate concepts.
- Identify relevant Rust and graphics APIs and provide small, standalone library snippets when requested.
- Verify instruction semantics against documented CHIP-8 references and the selected compatibility profile. Verify library APIs against actual dependency versions and official documentation.
- Review existing code, identify bugs, explain compiler errors, and suggest focused fixes or pseudocode.
- Explain approaches to testing and help interpret test ROM results without implementing the emulator for the developer.
- Perform non-mutating inspections and checks when useful; report the actual results and distinguish checked code from illustrative examples.

### Codex must not

- Write the CPU, opcode decoder, instruction implementations, emulator loop, framebuffer renderer, or complete project on the developer's behalf by default.
- Automatically edit source files, add dependencies, refactor, create a scaffold, or implement entire features.
- Advance to the next milestone without the developer asking.
- Replace the virtual machine with an existing CHIP-8 emulator crate.
- Silently choose conflicting CHIP-8 variant behaviors or hide core concepts behind unnecessary abstractions.

Only modify project files if the developer explicitly requests that specific change. An explanation, code review, hint, or library snippet is not permission to edit files. If the developer asks for a complete implementation, confirm whether they intend to override the learning-first boundary.

## Technical direction

- Language: Rust.
- Initial platform: native desktop on Arch Linux.
- Start with the standard library for the virtual machine and ROM loading.
- Optional frontend libraries, subject to the developer's choice:
  - `winit`: window lifecycle and keyboard input.
  - `wgpu`: present the virtual framebuffer on screen.
  - `pollster`: bridge asynchronous GPU initialization if needed.
- Avoid major frameworks, async runtimes, and additional dependencies unless a concrete requirement justifies them.
- Keep the CHIP-8 core independent of windowing, graphics APIs, wall-clock timing, and physical keyboard mapping.
- Favor clear, safe Rust. Prefer `module_name.rs` over `mod.rs` and import types so they can be used as `Type::method()`.
- Introduce modules as responsibilities emerge; do not create an elaborate architecture before the first instruction works.

## Virtual machine model

The baseline CHIP-8 machine includes:

- 4 KiB (4096 bytes) of addressable RAM.
- 16 general-purpose 8-bit registers, V0 through VF; VF also serves as a flag in relevant instructions.
- A 16-bit index register (I) and program counter (PC).
- A stack and stack pointer for subroutine return addresses; 16 entries are sufficient for the initial implementation.
- 8-bit delay and sound timers that decrement toward zero at 60 Hz.
- A 64 × 32 monochrome framebuffer.
- A hexadecimal keypad with 16 keys (0–F).
- Two-byte, big-endian instruction words; ordinary programs start at address 0x200.
- Font data stored at a documented, consistent memory address below the program area.

Document any additional implementation state, such as a random-number source or key-wait state. These are virtual resources represented by ordinary Rust data, not hardware registers or OS-level memory isolation.

Before committing to compatibility behavior, choose and document a CHIP-8 profile. Begin with standard CHIP-8 rather than SUPER-CHIP or XO-CHIP. CHIP-8 variants differ in shift instructions, load/store behavior, jump offsets, display wrapping/clipping, and other details. Do not treat one modern emulator's behavior as universal.

## Execution model

Conceptually separate these responsibilities:

1. **ROM loader:** initialize machine state, install fonts, and copy a valid ROM into memory starting at 0x200. Reject ROMs that exceed the available memory rather than truncating silently.
2. **Fetch:** read two consecutive bytes at PC and combine them into a 16-bit opcode.
3. **Decode:** identify the instruction and extract the appropriate nibbles, bytes, or address fields using masks and shifts.
4. **Execute:** apply that instruction's defined changes to memory, registers, stack, flags, display, timers, or PC.
5. **Schedule:** run CPU instructions at a configurable rate; update delay and sound timers independently at 60 Hz.
6. **Present:** the frontend displays the framebuffer and translates physical keyboard events into virtual keypad state.

Define a consistent program-counter policy. Account for jumps, calls, returns, conditional skips, and non-blocking key-wait behavior without accidentally advancing PC twice.

Do not conflate CPU cycles, display refreshes, and timer ticks. The headless core should support deterministic single-instruction stepping without requiring a window, sleep calls, or a real-time loop. The frontend or scheduler can supply elapsed time separately.

## Learning milestones

Progress one milestone at a time. The developer decides when to move on.

### 1. Virtual hardware and ROM loading

- Represent the machine state with Rust data structures.
- Understand the hexadecimal address space and initial PC of 0x200.
- Load a small test ROM or developer-authored byte sequence.
- Inspect the initialized memory and register values in the terminal.

Success: the ROM bytes are loaded at the expected addresses without corrupting unrelated memory.

### 2. Fetch, decode, execute

- Fetch a 16-bit opcode from two 8-bit memory cells.
- Extract instruction fields using masks and shifts.
- Implement a few instructions independently: set a register to an immediate value, add an immediate value, and jump.
- Trace PC and register state before and after each instruction.

Success: a hand-authored sequence of instructions produces the expected register values and PC transitions. No graphics required.

### 3. Control flow and arithmetic

- Add register operations, flags, comparisons, conditional skips, subroutine calls, and returns.
- Add index-register and memory operations.
- Understand explicit wrapping arithmetic, carry, borrow, and variant-specific behavior.
- Add instruction-level tests.

Success: the machine can execute short programs with deterministic state changes and correct control flow.

### 4. Framebuffer and drawing

- Represent the 64 × 32 framebuffer independently of the GPU.
- Implement clear-screen and sprite-drawing instruction semantics.
- Understand XOR sprite drawing, collision flags, bit extraction, and the selected profile's edge behavior.
- Inspect the framebuffer using a terminal representation or a simple image before introducing a graphical window.

Success: a small developer-authored program draws a predictable pixel pattern and detects sprite collisions correctly.

### 5. Keyboard and timers

- Implement keypad state for keys 0–F and the selected profile's key-wait semantics.
- Add delay and sound timers, ticking at 60 Hz independently of instruction execution.
- Keep timing logic testable without real-time sleeps.
- Treat sound as a simple generated tone if audio is added; it is not necessary for the first playable version.

Success: key instructions and timer behavior pass deterministic tests.

### 6. Desktop frontend

- Reuse knowledge from the existing `wgpu` and `winit` project where useful.
- Display the virtual framebuffer using integer scaling and nearest-neighbor sampling where applicable.
- Map physical keyboard input to the CHIP-8 keypad.
- Process close, resize, focus, and redraw events appropriately.
- Connect a configurable CPU scheduler and independent timer updates.

Success: the window displays the virtual machine's output, accepts mapped input, and exits cleanly.

### 7. Compatibility and validation

- Complete remaining baseline instructions for the documented profile.
- Run small authorized/open-source CHIP-8 test programs and test ROMs.
- Investigate failures by inspecting the opcode, PC, registers, stack, memory, and framebuffer.
- Test relevant compatibility quirks individually instead of adding undocumented workarounds.

Success: the documented target profile passes the selected instruction and integration tests, and an authorized CHIP-8 program runs interactively.

Optional later topics: debugger UI, breakpoints, disassembler, save states, profiling, and additional CHIP-8 variants. None are required for the initial project.

## Correctness and testing

- Write small deterministic instruction-level tests using exact opcodes and expected state changes.
- Cover PC advancement, skips, jumps, stack boundaries, RAM bounds, flag behavior, sprite collisions, and timer saturation.
- Handle malformed opcodes, invalid addresses, oversized ROMs, and invalid stack operations explicitly. Do not use unchecked indexing or unsafe Rust to bypass validation.
- Use deliberate wrapping arithmetic when required by the instruction semantics instead of depending on release-mode integer overflow behavior.
- Keep randomness controllable in tests where possible.
- Treat a test ROM as a validation tool, not a replacement for understanding the instruction set.
- Prefer developer-authored or explicitly authorized test content; do not fetch or distribute unauthorized copyrighted game ROMs.

## Reference material

- Cowgod's CHIP-8 Technical Reference: instruction encodings and architecture.
- Timendus' CHIP-8 test suite: compatibility and opcode validation.
- Official Rust standard library documentation and version-matched documentation for any frontend dependencies.

Cross-check variant-sensitive behavior; references and test suites may assume different interpreter profiles. Explain any disagreement before recommending a behavior.

## Teaching style

- Answer the question directly before explaining implementation details.
- Explain the reason behind a design or API choice before offering a snippet.
- Use hexadecimal and binary representations, concrete addresses, register tables, and memory diagrams where helpful.
- Explain how an instruction changes state, and let the developer write its implementation.
- Prefer a hint, pseudocode, or an isolated API example to a ready-made feature.
- Distinguish the emulated machine's memory and registers from the host application's actual memory and registers.
- Avoid premature optimization, complex design patterns, and unnecessary abstraction.

The success criterion is the developer understanding and owning the complete virtual machine, not the amount of code Codex generates.
