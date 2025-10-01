use std::{
    io::{Read, Write},
    process,
};

use crossterm::event::{self, Event, KeyCode};

use crate::vm::VM;

#[derive(Debug)]
pub enum Opcode {
    BR,   // Branch
    ADD,  // Add
    LD,   // Load
    ST,   // Store
    JSR,  // Jump Register
    AND,  // Bitwise And
    LDR,  // Load Register
    STR,  // Store Register
    RTI,  // Unused???
    NOT,  // Bitwise Not
    LDI,  // Load Indirect
    STI,  // Store Indirect
    JMP,  // Jump
    RES,  // Reserved (unused??)
    LEA,  // Load Effective Address
    TRAP, // Execute Trap
}

#[derive(Debug)]
pub enum TrapCode {
    GETC = 0x20,  // Get character from keyboard. not echoed to terminal
    OUT = 0x21,   // output a character
    PUTS = 0x22,  // output a word string
    IN = 0x23,    // get a character from keyboard, echoed to terminal
    PUTSP = 0x24, // output a byte string
    HALT = 0x25,  // halt the program
}

pub fn get_opcode(instruction: u16) -> Option<Opcode> {
    match instruction >> 12 {
        0x0 => Some(Opcode::BR),
        0x1 => Some(Opcode::ADD),
        0x2 => Some(Opcode::LD),
        0x3 => Some(Opcode::ST),
        0x4 => Some(Opcode::JSR),
        0x5 => Some(Opcode::AND),
        0x6 => Some(Opcode::LDR),
        0x7 => Some(Opcode::STR),
        0x8 => Some(Opcode::RTI),
        0x9 => Some(Opcode::NOT),
        0xA => Some(Opcode::LDI),
        0xB => Some(Opcode::STI),
        0xC => Some(Opcode::JMP),
        0xD => Some(Opcode::RES),
        0xE => Some(Opcode::LEA),
        0xF => Some(Opcode::TRAP),
        _ => None,
    }
}

pub fn get_trap_code(instruction: u16) -> Option<TrapCode> {
    match instruction & 0xFF {
        0x20 => Some(TrapCode::GETC),
        0x21 => Some(TrapCode::OUT),
        0x22 => Some(TrapCode::PUTS),
        0x23 => Some(TrapCode::IN),
        0x24 => Some(TrapCode::PUTSP),
        0x25 => Some(TrapCode::HALT),
        _ => None,
    }
}

pub fn execute_instruction(instruction: u16, vm: &mut VM) {
    let op_code = get_opcode(instruction);

    match op_code {
        Some(Opcode::ADD) => add(instruction, vm),
        Some(Opcode::AND) => and(instruction, vm),
        Some(Opcode::NOT) => not(instruction, vm),
        Some(Opcode::BR) => br(instruction, vm),
        Some(Opcode::JMP) => jmp(instruction, vm),
        Some(Opcode::JSR) => jsr(instruction, vm),
        Some(Opcode::LD) => ld(instruction, vm),
        Some(Opcode::LDI) => ldi(instruction, vm),
        Some(Opcode::LDR) => ldr(instruction, vm),
        Some(Opcode::LEA) => lea(instruction, vm),
        Some(Opcode::ST) => st(instruction, vm),
        Some(Opcode::STI) => sti(instruction, vm),
        Some(Opcode::STR) => str_(instruction, vm),
        Some(Opcode::TRAP) => trap(instruction, vm),
        _ => {}
    }
}

pub fn add(instr: u16, vm: &mut VM) {
    let dest_reg = (instr >> 9) & 0x7;
    let src_reg = (instr >> 6) & 0x7;

    let imm_flag = (instr >> 5) & 0x1;

    if imm_flag == 1 {
        let imm5 = sign_extend(instr & 0x1F, 5);

        let val = imm5.wrapping_add(vm.registers.get(src_reg));

        vm.registers.update(dest_reg, val as u16);
    } else {
        let src_reg2 = instr & 0x7;

        let val = vm
            .registers
            .get(src_reg)
            .wrapping_add(vm.registers.get(src_reg2));

        vm.registers.update(dest_reg, val);
    }

    vm.registers.update_flags(dest_reg);
}

pub fn and(instr: u16, vm: &mut VM) {
    let dest_reg = (instr >> 9) & 0x7;
    let src_reg = (instr >> 6) & 0x7;

    let imm_flag = (instr >> 5) & 0x1;

    if imm_flag == 1 {
        let value = sign_extend(instr & 0x1f, 5);

        vm.registers
            .update(dest_reg, vm.registers.get(src_reg) & value);
    } else {
        let val_reg = instr & 0x7;

        vm.registers.update(
            dest_reg,
            vm.registers.get(src_reg) & vm.registers.get(val_reg),
        );
    }

    vm.registers.update_flags(dest_reg);
}

pub fn not(instr: u16, vm: &mut VM) {
    let dest_reg = (instr >> 9) & 0x7;
    let src_reg = (instr >> 6) & 0x7;

    vm.registers
        .update(dest_reg, !vm.registers.get(src_reg) & 0xFFFF);

    vm.registers.update_flags(dest_reg);
}

pub fn br(instr: u16, vm: &mut VM) {
    let pc_offset = sign_extend(instr & 0x1F, 9);
    let condition_flags = (instr >> 9) & 0x7;

    if (condition_flags & vm.registers.cond) != 0 {
        vm.registers
            .update(8, vm.registers.pc.wrapping_add(pc_offset));
    }
}

pub fn jmp(instr: u16, vm: &mut VM) {
    let base_reg = (instr >> 6) & 0x7;

    vm.registers.update(8, vm.registers.get(base_reg));
}

pub fn jsr(instr: u16, vm: &mut VM) {
    vm.registers.update(7, vm.registers.pc);

    let is_offset_flag = (instr >> 11) & 1;

    if is_offset_flag == 0 {
        let base_reg = (instr >> 6) & 0x7;

        vm.registers.update(8, vm.registers.get(base_reg));
    } else {
        let pc_offset = sign_extend(instr & 0x7FF, 11);

        vm.registers
            .update(8, vm.registers.pc.wrapping_add(pc_offset));
    }
}

pub fn ld(instr: u16, vm: &mut VM) {
    let dest_reg = (instr >> 9) & 0x7;
    let pc_offset = sign_extend(instr & 0x1FF, 9);

    let addr = vm.registers.pc.wrapping_add(pc_offset);
    let val = vm.read_mem(addr);

    vm.registers.update(dest_reg, val);
    vm.registers.update_flags(dest_reg);
}

pub fn ldi(instr: u16, vm: &mut VM) {
    let dest_reg = (instr >> 9) & 0x7;
    let pc_offset = sign_extend(instr & 0x1FF, 9);

    let indirect_addr = vm.registers.pc.wrapping_add(pc_offset);
    let actual_addr = vm.read_mem(indirect_addr);
    let val = vm.read_mem(actual_addr);

    vm.registers.update(dest_reg, val);
    vm.registers.update_flags(dest_reg);
}

pub fn ldr(instr: u16, vm: &mut VM) {
    let dest_reg = (instr >> 9) & 0x7;
    let base_reg = (instr >> 6) & 0x7;
    let offset6 = sign_extend(instr & 0x3F, 6);

    let addr = vm.registers.get(base_reg).wrapping_add(offset6);
    let val = vm.read_mem(addr);

    vm.registers.update(dest_reg, val);
    vm.registers.update_flags(dest_reg);
}

pub fn lea(instr: u16, vm: &mut VM) {
    let dest_reg = (instr >> 9) & 0x7;
    let pc_offset = sign_extend(instr & 0x1FF, 9);

    let addr = vm.registers.pc.wrapping_add(pc_offset);

    vm.registers.update(dest_reg, addr);
    vm.registers.update_flags(dest_reg);
}

pub fn st(instr: u16, vm: &mut VM) {
    let src_reg = (instr >> 9) & 0x7;
    let pc_offset = sign_extend(instr & 0x1FF, 9);

    let addr = vm.registers.pc.wrapping_add(pc_offset);
    let val = vm.registers.get(src_reg);

    vm.write_mem(addr, val);
}

pub fn sti(instr: u16, vm: &mut VM) {
    let src_reg = (instr >> 9) & 0x7;
    let pc_offset = sign_extend(instr & 0x1FF, 9);

    let indirect_addr = vm.registers.pc.wrapping_add(pc_offset);
    let actual_addr = vm.read_mem(indirect_addr);
    let val = vm.registers.get(src_reg);

    vm.write_mem(actual_addr, val);
}

pub fn str_(instr: u16, vm: &mut VM) {
    let src_reg = (instr >> 9) & 0x7;
    let base_reg = (instr >> 6) & 0x7;
    let offset6 = sign_extend(instr & 0x3F, 6);

    let addr = vm.registers.get(base_reg).wrapping_add(offset6);
    let val = vm.registers.get(src_reg);

    vm.write_mem(addr, val);
}

pub fn trap(instr: u16, vm: &mut VM) {
    let trap_code = instr & 0xFF;
    let pc = vm.registers.pc;

    vm.registers.update(7, pc);

    match trap_code {
        0x20 => {
            let c = vm.getc_blocking();
            vm.registers.r0 = vm.registers.r0 & 0xFF;
            vm.registers.r0 = (c & 0xFF) as u16;

            println!("input: {}", c);

            // match crossterm::event::read().unwrap() {
            //     Event::Key(key_event) => {
            //         if let KeyCode::Char(c) = key_event.code {
            //             print!("input: {}", c);
            //             vm.registers.r0 = c as u16;
            //             vm.registers.update_flags(0);
            //         }
            //     }
            //     _ => {}
            // }
        }
        0x21 => {
            // Write out character
            let c = (vm.registers.r0 & 0xFF) as u8;
            print!("{}", c as char);
        }
        0x22 => {
            // Puts
            let mut addr = vm.registers.r0;

            while vm.read_mem(addr) != 0 {
                print!("{}", char::from((vm.read_mem(addr) & 0xFF) as u8));
                addr = addr.wrapping_add(1);
            }

            std::io::stdout().flush().unwrap();
        }
        0x23 => {
            // In, Print a prompt on the screen and read a single character from the keyboard. The character is echoed onto the console monitor, and its ASCII code is copied into R0.The high eight bits of R0 are cleared.
            print!("Enter a character: ");
            std::io::stdout().flush().unwrap();

            let c = vm.getc_blocking();

            vm.registers.r0 = vm.registers.r0 & 0xFF;
            vm.registers.r0 = u16::from(c & 0xFF);
            vm.registers.update_flags(0);

            print!("{}", char::from(c as u8));
            std::io::stdout().flush().unwrap();
        }
        0x24 => {
            // Putsp
            let mut addr = vm.registers.r0;

            while vm.read_mem(addr) != 0 {
                let word = vm.read_mem(addr);
                let low = (word & 0xFF) as u8;
                let high = (word >> 8) as u8;

                print!("{}", char::from(low));

                if high != 0 {
                    print!("{}", char::from(high));
                }

                addr = addr.wrapping_add(1);
            }

            std::io::stdout().flush().unwrap();
        }
        0x25 => {
            println!("HALT detected");
            std::io::stdout().flush().expect("failed to flush");
            vm.running = false;
        }
        _ => {
            println!(
                "Unknown TRAP code: {:0>16b}, PC: {:x}, Instruction: {:x}",
                trap_code, pc, vm.memory[pc as usize],
            );
            process::exit(1);
        }
    }
}

fn sign_extend(value: u16, bit_count: u8) -> u16 {
    if (value >> (bit_count - 1)) & 1 == 1 {
        return value | 0xFFFF << bit_count;
    }

    value
}
