use byteorder::{BigEndian, ReadBytesExt};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::{
    env,
    fs::File,
    io::{self, BufReader, Read, Write},
    ops::BitAnd,
    process::exit,
};

mod instructions;
mod registers;
mod vm;

// const MEMORY_MAX: usize = 1 << 16;

// fn sign_extend(value: u16, bit_count: u8) -> u16 {
//     if (value >> (bit_count - 1)) & 1 != 0 {
//         return value | 0xFFFF << bit_count;
//     }

//     value
// }

// #[derive(Debug)]
// enum Opcode {
//     BR,   // Branch
//     ADD,  // Add
//     LD,   // Load
//     ST,   // Store
//     JSR,  // Jump Register
//     AND,  // Bitwise And
//     LDR,  // Load Register
//     STR,  // Store Register
//     RTI,  // Unused???
//     NOT,  // Bitwise Not
//     LDI,  // Load Indirect
//     STI,  // Store Indirect
//     JMP,  // Jump
//     RES,  // Reserved (unused??)
//     LEA,  // Load Effective Address
//     TRAP, // Execute Trap
//     INVALID,
// }

// impl From<u16> for Opcode {
//     fn from(instr: u16) -> Opcode {
//         let op = instr >> 12;

//         match op {
//             0x0 => Opcode::BR,
//             0x1 => Opcode::ADD,
//             0x2 => Opcode::LD,
//             0x3 => Opcode::ST,
//             0x4 => Opcode::JSR,
//             0x5 => Opcode::AND,
//             0x6 => Opcode::LDR,
//             0x7 => Opcode::STR,
//             0x8 => Opcode::RTI,
//             0x9 => Opcode::NOT,
//             0xA => Opcode::LDI,
//             0xB => Opcode::STI,
//             0xC => Opcode::JMP,
//             0xD => Opcode::RES,
//             0xE => Opcode::LEA,
//             0xF => Opcode::TRAP,
//             _ => Opcode::INVALID, // op is only 4 bits
//         }
//     }
// }

// enum TrapCode {
//     GETC,  // 0x20 - Get character from keyboard. not echoed to terminal
//     OUT,   // 0x21 - output a character
//     PUTS,  // 0x22 - output a word string
//     IN,    // 0x23 - get a character from keyboard, echoed to terminal
//     PUTSP, // 0x24 - output a byte string
//     HALT,  // 0x25 - halt the program
// }

// impl From<u16> for TrapCode {
//     fn from(instr: u16) -> TrapCode {
//         match instr & 0xFF {
//             0x20 => TrapCode::GETC,
//             0x21 => TrapCode::OUT,
//             0x22 => TrapCode::PUTS,
//             0x23 => TrapCode::IN,
//             0x24 => TrapCode::PUTSP,
//             0x25 => TrapCode::HALT,
//             _ => {
//                 println!("Recieved invalid trap code: {:0>16b}", instr);
//                 exit(-2);
//             }
//         }
//     }
// }

// #[derive(Copy, Clone)]
// enum ConditionFlag {
//     POS = 1 << 0,
//     ZERO = 1 << 1,
//     NEG = 1 << 2,
// }

// impl BitAnd<ConditionFlag> for u16 {
//     type Output = Self;

//     fn bitand(self, rhs: ConditionFlag) -> Self::Output {
//         match rhs {
//             ConditionFlag::NEG => self & 4,
//             ConditionFlag::POS => self & 1,
//             ConditionFlag::ZERO => self & 2,
//         }
//     }
// }

// pub enum MemoryMappedRegister {
//     KBSR = 0xFE00, // Keyboard status (bit[15] indicates ready - received a new char)
//     KBDR = 0xFE02, // Last character typed (bits [7:0])
//     DSR = 0xFE04,  // Display status (bit[15] indicates display is ready to receive another char)
//     DDR = 0xFE06,  // Display data - bits[7:0] char to be displayed
//     MCR = 0xFFFE, // Machine control - bit[15] is clock enable bit, when cleared instruction processing stops
// }

// struct LC3 {
//     pub memory: [u16; MEMORY_MAX],
//     pub reg: [u16; 8],
//     pub pc: u16,
//     pub condition_flag: ConditionFlag,
// }

// impl LC3 {
//     pub fn new() -> Self {
//         Self {
//             memory: [0; MEMORY_MAX],
//             reg: [0; 8],
//             pc: 0x3000,
//             condition_flag: ConditionFlag::ZERO,
//         }
//     }

//     pub fn write_mem(&mut self, address: u16, value: u16) {
//         self.memory[address as usize] = value;
//     }

//     pub fn read_mem(&mut self, address: u16) -> u16 {
//         if address == MemoryMappedRegister::KBSR as u16 {
//             self.handle_keyboard();
//         }

//         self.memory[address as usize]
//     }

//     fn handle_keyboard(&mut self) {
//         let mut buf = [0; 1];

//         std::io::stdin().read_exact(&mut buf).unwrap();

//         if buf[0] != 0 {
//             self.write_mem(MemoryMappedRegister::KBSR as u16, 1 << 15);
//             self.write_mem(MemoryMappedRegister::KBDR as u16, buf[0] as u16);
//         } else {
//             self.write_mem(MemoryMappedRegister::KBSR as u16, 0);
//         }
//     }

//     pub fn load_program(&mut self, path: &str) -> std::io::Result<()> {
//         let f = File::open(path)?;
//         let mut f = BufReader::new(f);

//         let base_addr = f.read_u16::<BigEndian>()?;

//         let mut addr = base_addr as usize;

//         loop {
//             match f.read_u16::<BigEndian>() {
//                 Ok(word) => {
//                     self.write_mem(addr as u16, word);
//                     addr += 1;
//                 }
//                 Err(e) => {
//                     if e.kind() == std::io::ErrorKind::UnexpectedEof {
//                         println!("OK")
//                     } else {
//                         println!("failed: {}", e);
//                     }
//                     break;
//                 }
//             }
//         }

//         Ok(())
//     }

//     fn update_flags(&mut self, reg: u16) {
//         if self.reg[reg as usize] == 0 {
//             self.condition_flag = ConditionFlag::ZERO;

//             // a 1 in the left most bit indicates negative
//         } else if self.reg[reg as usize] >> 15 != 0 {
//             self.condition_flag = ConditionFlag::NEG;
//         } else {
//             self.condition_flag = ConditionFlag::POS;
//         }
//     }

//     pub fn run(&mut self) -> std::io::Result<()> {
//         let mut running = true;

//         while running {
//             let instr = self.memory[self.pc as usize];
//             let op = Opcode::from(instr);

//             self.pc = self.pc.wrapping_add(1);

//             match op {
//                 Opcode::INVALID => {
//                     running = false;
//                 }
//                 Opcode::BR => {
//                     let pc_offset = sign_extend(instr & 0x1F, 9);
//                     let condition_flags = (instr >> 9) & 0x7;

//                     if (condition_flags & self.condition_flag) != 0 {
//                         self.pc += pc_offset;
//                     }
//                 }
//                 Opcode::ADD => {
//                     let dest_reg = (instr >> 9) & 0x7;
//                     let src_reg = (instr >> 6) & 0x7;

//                     let imm_flag = (instr >> 5) & 0x1;

//                     if imm_flag == 1 {
//                         let value = sign_extend(instr & 0x1F, 5);

//                         self.reg[dest_reg as usize] =
//                             (self.reg[src_reg as usize] as u32 + value as u32) as u16;
//                     } else {
//                         let val_reg = instr & 0x7;

//                         self.reg[dest_reg as usize] = (self.reg[src_reg as usize] as u32
//                             + self.reg[val_reg as usize] as u32)
//                             as u16;
//                     }

//                     self.update_flags(dest_reg);
//                 }
//                 Opcode::LD => {
//                     let dest_reg = (instr >> 9) & 0x7;

//                     let pc_offset = sign_extend(instr & 0x1FF, 9);

//                     self.reg[dest_reg as usize] =
//                         self.memory[(self.pc as u32 + pc_offset as u32) as u16 as usize];

//                     self.update_flags(dest_reg);
//                 }
//                 Opcode::ST => {
//                     let src_reg = (instr >> 9) & 0x7;
//                     let pc_offset = sign_extend(instr & 0x1FF, 9);

//                     let addr = (self.pc as u32 + pc_offset as u32) as u16;

//                     self.memory[addr as usize] = self.reg[src_reg as usize];
//                 }
//                 Opcode::JSR => {
//                     self.reg[7] = self.pc;
//                     let is_offset_flag = (instr >> 11) & 1;

//                     if is_offset_flag == 0 {
//                         let base_reg = (instr >> 6) & 0x7;

//                         self.pc = self.reg[base_reg as usize];
//                     } else {
//                         let pc_offset = sign_extend(instr & 0x7FF, 11);

//                         self.pc = (self.pc as u32 + pc_offset as u32) as u16;
//                     }
//                 }
//                 Opcode::AND => {
//                     let dest_reg = (instr >> 9) & 0x7;
//                     let src_reg = (instr >> 6) & 0x7;

//                     let imm_flag = (instr >> 5) & 0x1;

//                     if imm_flag == 1 {
//                         let value = sign_extend(instr & 0x1f, 5);

//                         self.reg[dest_reg as usize] = self.reg[src_reg as usize] & value;
//                     } else {
//                         let val_reg = instr & 0x7;

//                         self.reg[dest_reg as usize] =
//                             self.reg[src_reg as usize] & self.reg[val_reg as usize];
//                     }

//                     self.update_flags(dest_reg);
//                 }
//                 Opcode::LDR => {
//                     let dest_reg = (instr >> 9) & 0x7;
//                     let base_reg = (instr >> 6) & 0x7;
//                     let offset = sign_extend(instr & 0x3F, 6);

//                     let addr = self.reg[base_reg as usize] + offset;

//                     self.reg[dest_reg as usize] = self.memory[addr as usize];

//                     self.update_flags(dest_reg);
//                 }
//                 Opcode::STR => {
//                     let src_reg = (instr >> 9) & 0x7;
//                     let base_reg = (instr >> 6) & 0x7;

//                     let offset = sign_extend(instr & 0x3F, 6);
//                     let addr = self.reg[base_reg as usize] as u32 + offset as u32;

//                     self.memory[addr as u16 as usize] = self.reg[src_reg as usize]
//                 }
//                 Opcode::NOT => {
//                     let dest_reg = (instr >> 9) & 0x7;
//                     let src_reg = (instr >> 6) & 0x7;

//                     self.reg[dest_reg as usize] = !self.reg[src_reg as usize];

//                     self.update_flags(dest_reg);
//                 }
//                 Opcode::LDI => {
//                     let dest_reg = (instr >> 9) & 0x7;
//                     let pc_offset = sign_extend(instr & 0x1F, 9);

//                     self.reg[dest_reg as usize] =
//                         self.memory[self.memory[(self.pc + pc_offset) as usize] as usize];
//                     self.update_flags(dest_reg);
//                 }
//                 Opcode::STI => {
//                     let src_reg = (instr >> 9) & 0x7;
//                     let pc_offset = sign_extend(instr & 0x1FF, 9);

//                     let initial_addr = self.pc + pc_offset;

//                     self.memory[self.memory[initial_addr as usize] as usize] =
//                         self.reg[src_reg as usize];
//                 }
//                 Opcode::JMP => {
//                     let base_reg = (instr >> 6) & 0x7;

//                     self.pc = self.reg[base_reg as usize];
//                 }
//                 Opcode::LEA => {
//                     let dest_reg = (instr >> 9) & 0x7;
//                     let pc_offset = sign_extend(instr & 0x1FF, 9);

//                     self.reg[dest_reg as usize] = self.pc + pc_offset;

//                     self.update_flags(dest_reg);
//                 }
//                 Opcode::TRAP => {
//                     self.reg[7] = self.pc;

//                     println!("addr: {:0>16b}", self.pc);
//                     let trap_code = TrapCode::from(instr);

//                     match trap_code {
//                         TrapCode::GETC => match crossterm::event::read().unwrap() {
//                             Event::Key(key_event) => {
//                                 if let KeyCode::Char(c) = key_event.code {
//                                     self.reg[0] = c as u16;
//                                     self.update_flags(0);
//                                 }
//                             }
//                             _ => {}
//                         },
//                         TrapCode::OUT => {
//                             print!("{}", char::from((self.reg[0] & 0xFF) as u8));
//                             io::stdout().flush().unwrap();
//                         }
//                         TrapCode::PUTS => {
//                             let mut addr = self.reg[0];

//                             while self.memory[addr as usize] != 0 {
//                                 print!("{}", char::from((self.memory[addr as usize] & 0xFF) as u8));
//                                 addr = addr.wrapping_add(1);
//                             }

//                             io::stdout().flush().unwrap();
//                         }
//                         TrapCode::IN => {
//                             print!("Enter a character: ");

//                             let mut buf: [u8; 1] = [0; 1];
//                             let _ = std::io::stdin().read_exact(&mut buf)?;

//                             self.reg[0] = u16::from(buf[0]);
//                             self.update_flags(0);

//                             print!("{}", char::from(buf[0]));
//                             io::stdout().flush().unwrap();
//                         }
//                         TrapCode::PUTSP => {
//                             let mut addr = self.reg[0];

//                             while self.memory[addr as usize] != 0 {
//                                 let word = self.memory[addr as usize];
//                                 let [ch2, ch1] = word.to_be_bytes();

//                                 print!("{}", char::from(ch1));

//                                 if ch2 != 0 {
//                                     print!("{}", char::from(ch2));
//                                 }

//                                 addr = addr.wrapping_add(1);
//                             }

//                             io::stdout().flush().unwrap();
//                         }
//                         TrapCode::HALT => {
//                             println!("Halting execution");
//                             io::stdout().flush().unwrap();
//                             running = false;
//                         }
//                     }
//                 }
//                 _ => {}
//             }
//         }

//         Ok(())
//     }
// }

fn main() -> std::io::Result<()> {
    enable_raw_mode()?;
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Expected file argument");
        exit(2);
    }

    // println!("Test {:0>16b}", (0b0100_1_00000100000 & 0x7FF));

    let mut vm = vm::VM::new();
    vm.load_program(&args[1])?;

    // for addr in 0x3000..=0x3010 {
    //     let val = vm.read_mem(addr);
    //     let opcode = instructions::get_opcode(val);
    //     let trapcode = instructions::get_trap_code(val);
    //     println!("{:x}: {:0>16b}, {:?}, {:?}", addr, val, opcode, trapcode);
    // }

    // for addr in 0x32bc - 10..0x32bc + 10 {
    //     let val = vm.read_mem(addr);
    //     let opcode = instructions::get_opcode(val);
    //     let trapcode = instructions::get_trap_code(val);
    //     println!("{:x}: {:0>16b}, {:?}, {:?}", addr, val, opcode, trapcode);
    // }

    // vm.step();
    vm.execute_program();

    // let c = instructions::getc();

    // println!("Char: {}, {:0>16b}", char::from(c as u8), c);

    disable_raw_mode()?;
    Ok(())
}
