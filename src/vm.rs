use crate::{
    instructions::{self, Opcode},
    registers::Registers,
};
use byteorder::{BigEndian, ReadBytesExt};
use crossterm::event::{self, Event, KeyCode};
use std::{
    fs::File,
    io::{BufReader, Read},
    time::Duration,
};

const MEMORY_MAX: usize = 1 << 16 as usize;

pub struct VM {
    pub memory: [u16; MEMORY_MAX],
    pub registers: Registers,
    pub running: bool,
}

impl VM {
    pub fn new() -> Self {
        VM {
            memory: [0; MEMORY_MAX],
            registers: Registers::new(),
            running: false,
        }
    }

    pub fn read_mem(&mut self, address: u16) -> u16 {
        if address == MemoryMappedRegister::KBSR as u16 {
            self.update_keyboard();
        }

        self.memory[address as usize]
    }

    pub fn write_mem(&mut self, address: u16, value: u16) {
        self.memory[address as usize] = value;
    }

    pub fn load_program(&mut self, path: &str) -> std::io::Result<()> {
        let f = File::open(path)?;
        let mut f = BufReader::new(f);

        let base_addr = f.read_u16::<BigEndian>()?;

        let mut addr = base_addr as usize;

        loop {
            match f.read_u16::<BigEndian>() {
                Ok(word) => {
                    self.write_mem(addr as u16, word);
                    println!("Loaded word {:0>16b} at address {:x}", word, addr);
                    addr = addr.wrapping_add(1);
                }
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::UnexpectedEof {
                        println!("OK")
                    } else {
                        println!("failed: {}", e);
                    }
                    break;
                }
            }
        }

        Ok(())
    }

    fn update_keyboard(&mut self) {
        if event::poll(Duration::from_millis(0)).unwrap() {
            if let Event::Key(key_event) = event::read().unwrap() {
                if let KeyCode::Char(c) = key_event.code {
                    self.write_mem(MemoryMappedRegister::KBSR as u16, 0x8000);
                    self.write_mem(MemoryMappedRegister::KBDR as u16, c as u16);
                }
            }
        } else {
            // No key ready
            self.write_mem(MemoryMappedRegister::KBSR as u16, 0);
        }
    }

    pub fn getc_blocking(&mut self) -> u16 {
        loop {
            self.update_keyboard(); // refresh KBSR/KBDR
            if self.read_mem(MemoryMappedRegister::KBSR as u16) != 0 {
                return self.read_mem(MemoryMappedRegister::KBDR as u16) & 0xFF;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    pub fn step(&mut self) {
        // println!("PC: {:x}", self.registers.pc);
        let instr = self.read_mem(self.registers.pc);
        self.registers.pc = self.registers.pc.wrapping_add(1);
        // println!("Opcode: {:?}", instructions::get_opcode(instr));

        // match instructions::get_opcode(instr) {
        //     Some(Opcode::BR) => println!("Code Reg: {:0>16b}", self.registers.cond),
        //     Some(Opcode::TRAP) => println!("Trap code: {:x}", instr & 0xFF),
        //     _ => {}
        // }

        // println!("Instruction: {:0>16b}", instr);

        instructions::execute_instruction(instr, self);
    }

    pub fn execute_program(&mut self) {
        self.running = true;
        println!(
            "Starting execution..., {:x}, {:x}, {}",
            self.registers.pc,
            MEMORY_MAX,
            (self.registers.pc as usize) < MEMORY_MAX
        );
        while self.running {
            self.step();
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

pub enum MemoryMappedRegister {
    KBSR = 0xFE00, // Keyboard status (bit[15] indicates ready - received a new char)
    KBDR = 0xFE02, // Last character typed (bits [7:0])
                   // DSR = 0xFE04,  // Display status (bit[15] indicates display is ready to receive another char)
                   // DDR = 0xFE06,  // Display data - bits[7:0] char to be displayed
                   // MCR = 0xFFFE, // Machine control - bit[15] is clock enable bit, when cleared instruction processing stops
}
