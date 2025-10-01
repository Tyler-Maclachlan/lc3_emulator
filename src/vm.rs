use crate::{
    instructions::{self, Opcode},
    registers::Registers,
};
use byteorder::{BigEndian, ReadBytesExt};
use std::{
    fs::File,
    io::{BufReader, Read},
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
        if address == 0xFE00 {
            self.handle_keyboard();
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

    fn handle_keyboard(&mut self) {
        let mut buf = [0; 1];

        std::io::stdin().read_exact(&mut buf).unwrap();

        if buf[0] != 0 {
            self.write_mem(MemoryMappedRegister::KBSR as u16, 0b1000_0000_0000_0000);
            self.write_mem(MemoryMappedRegister::KBDR as u16, buf[0] as u16);
        } else {
            self.write_mem(MemoryMappedRegister::KBSR as u16, 0);
        }
    }

    pub fn step(&mut self) {
        println!("PC: {:x}", self.registers.pc);
        let instr = self.read_mem(self.registers.pc);
        self.registers.pc = self.registers.pc.wrapping_add(1);
        println!("Opcode: {:?}", instructions::get_opcode(instr));

        match instructions::get_opcode(instr) {
            Some(Opcode::BR) => println!("Code Reg: {:0>16b}", self.registers.cond),
            _ => {}
        }

        println!("Instruction: {:0>16b}", instr);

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
