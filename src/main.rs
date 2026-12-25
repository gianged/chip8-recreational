mod chip8;

use crate::chip8::Chip8;

fn main() {
    let mut machine = Chip8 {
        memory: [0; 4096],
        v: [0; 16],
        pc: 0x200,
    };

    let rom: [u8; 2] = [0x60, 0x2A];
    let start = usize::from(machine.pc);
    let end = start + rom.len();

    machine.memory[start..end].copy_from_slice(&rom);
    println!("PC = 0x{:03X}", machine.pc);
    println!("RAM = {:02X?}", &machine.memory[start - 1..end + 1]);
    match machine.fetch_opcode() {
        Ok(opcode) => {
            println!("Opcode = 0x{opcode:04X}");
            let op = opcode >> 12;
            if op == 0x6 {
                let reg = usize::from((opcode >> 8) & 0xF);
                let value = (opcode & 0xFF) as u8;
                machine.v[reg] = value;
                machine.pc += 2;
                println!(
                    "V{reg:X} = 0x{:02X}, PC = 0x{:03X}",
                    machine.v[reg], machine.pc
                );
            }
        }
        Err(err) => eprintln!("Fetch failed at PC 0x{:03X}: {err}", machine.pc),
    }
}
