//! Interpréteur CHIP-8 de référence.
//!
//! Choix de sémantique (CHIP-8 d'origine, COSMAC VIP) :
//! - 8xy6 / 8xyE : décalent Vy puis écrivent dans Vx ;
//! - Fx55 / Fx65 : incrémentent I de x+1 ;
//! - Bnnn : saute à nnn + V0 ;
//! - Dxyn : XOR, les sprites sont coupés (pas d'enroulement) hors de l'écran ;
//! - 8xy1/2/3 : ne touchent pas VF.
//! Le générateur aléatoire est un xorshift32 à graine fixe : exécution déterministe.

#![forbid(unsafe_code)]

pub const W: usize = 64;
pub const H: usize = 32;
pub const START: usize = 0x200;

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, 0x20, 0x60, 0x20, 0x20, 0x70, 0xF0, 0x10, 0xF0, 0x80, 0xF0,
    0xF0, 0x10, 0xF0, 0x10, 0xF0, 0x90, 0x90, 0xF0, 0x10, 0x10, 0xF0, 0x80, 0xF0, 0x10, 0xF0,
    0xF0, 0x80, 0xF0, 0x90, 0xF0, 0xF0, 0x10, 0x20, 0x40, 0x40, 0xF0, 0x90, 0xF0, 0x90, 0xF0,
    0xF0, 0x90, 0xF0, 0x10, 0xF0, 0xF0, 0x90, 0xF0, 0x90, 0x90, 0xE0, 0x90, 0xE0, 0x90, 0xE0,
    0xF0, 0x80, 0x80, 0x80, 0xF0, 0xE0, 0x90, 0x90, 0x90, 0xE0, 0xF0, 0x80, 0xF0, 0x80, 0xF0,
    0xF0, 0x80, 0xF0, 0x80, 0x80,
];

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnknownOpcode(u16),
    StackOverflow,
    StackUnderflow,
    RomTooLarge,
}

#[derive(Clone)]
pub struct Chip8 {
    pub mem: [u8; 4096],
    pub v: [u8; 16],
    pub i: u16,
    pub pc: u16,
    pub sp: usize,
    pub stack: [u16; 16],
    pub dt: u8,
    pub st: u8,
    pub keys: [bool; 16],
    pub fb: [bool; W * H],
    rng: u32,
}

impl Chip8 {
    pub fn new(rom: &[u8]) -> Result<Self, Error> {
        if rom.len() > 4096 - START {
            return Err(Error::RomTooLarge);
        }
        let mut mem = [0u8; 4096];
        mem[..FONT.len()].copy_from_slice(&FONT);
        mem[START..START + rom.len()].copy_from_slice(rom);
        Ok(Self {
            mem,
            v: [0; 16],
            i: 0,
            pc: START as u16,
            sp: 0,
            stack: [0; 16],
            dt: 0,
            st: 0,
            keys: [false; 16],
            fb: [false; W * H],
            rng: 0x2545_F491,
        })
    }

    fn rand(&mut self) -> u8 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as u8
    }

    /// Décrémente les minuteurs (à appeler à 60 Hz).
    pub fn tick_timers(&mut self) {
        self.dt = self.dt.saturating_sub(1);
        self.st = self.st.saturating_sub(1);
    }

    /// Exécute une instruction.
    pub fn step(&mut self) -> Result<(), Error> {
        let pc = self.pc as usize;
        let op = u16::from_be_bytes([self.mem[pc & 0xFFF], self.mem[(pc + 1) & 0xFFF]]);
        self.pc = self.pc.wrapping_add(2) & 0xFFF;
        let x = ((op >> 8) & 0xF) as usize;
        let y = ((op >> 4) & 0xF) as usize;
        let n = (op & 0xF) as u8;
        let kk = (op & 0xFF) as u8;
        let nnn = op & 0xFFF;
        match op >> 12 {
            0x0 => match op {
                0x00E0 => self.fb = [false; W * H],
                0x00EE => {
                    if self.sp == 0 {
                        return Err(Error::StackUnderflow);
                    }
                    self.sp -= 1;
                    self.pc = self.stack[self.sp];
                }
                _ => return Err(Error::UnknownOpcode(op)),
            },
            0x1 => self.pc = nnn,
            0x2 => {
                if self.sp >= 16 {
                    return Err(Error::StackOverflow);
                }
                self.stack[self.sp] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }
            0x3 => {
                if self.v[x] == kk {
                    self.pc += 2;
                }
            }
            0x4 => {
                if self.v[x] != kk {
                    self.pc += 2;
                }
            }
            0x5 if n == 0 => {
                if self.v[x] == self.v[y] {
                    self.pc += 2;
                }
            }
            0x6 => self.v[x] = kk,
            0x7 => self.v[x] = self.v[x].wrapping_add(kk),
            0x8 => match n {
                0x0 => self.v[x] = self.v[y],
                0x1 => self.v[x] |= self.v[y],
                0x2 => self.v[x] &= self.v[y],
                0x3 => self.v[x] ^= self.v[y],
                0x4 => {
                    let (r, c) = self.v[x].overflowing_add(self.v[y]);
                    self.v[x] = r;
                    self.v[0xF] = c as u8;
                }
                0x5 => {
                    let (r, b) = self.v[x].overflowing_sub(self.v[y]);
                    self.v[x] = r;
                    self.v[0xF] = !b as u8;
                }
                0x6 => {
                    let f = self.v[y] & 1;
                    self.v[x] = self.v[y] >> 1;
                    self.v[0xF] = f;
                }
                0x7 => {
                    let (r, b) = self.v[y].overflowing_sub(self.v[x]);
                    self.v[x] = r;
                    self.v[0xF] = !b as u8;
                }
                0xE => {
                    let f = self.v[y] >> 7;
                    self.v[x] = self.v[y] << 1;
                    self.v[0xF] = f;
                }
                _ => return Err(Error::UnknownOpcode(op)),
            },
            0x9 if n == 0 => {
                if self.v[x] != self.v[y] {
                    self.pc += 2;
                }
            }
            0xA => self.i = nnn,
            0xB => self.pc = (nnn + self.v[0] as u16) & 0xFFF,
            0xC => {
                let r = self.rand();
                self.v[x] = r & kk;
            }
            0xD => {
                let (ox, oy) = (self.v[x] as usize % W, self.v[y] as usize % H);
                self.v[0xF] = 0;
                for row in 0..n as usize {
                    let byte = self.mem[(self.i as usize + row) & 0xFFF];
                    for col in 0..8 {
                        if byte & (0x80 >> col) == 0 {
                            continue;
                        }
                        let (px, py) = (ox + col, oy + row);
                        if px >= W || py >= H {
                            continue;
                        }
                        let idx = py * W + px;
                        if self.fb[idx] {
                            self.v[0xF] = 1;
                        }
                        self.fb[idx] ^= true;
                    }
                }
            }
            0xE => match kk {
                0x9E => {
                    if self.keys[(self.v[x] & 0xF) as usize] {
                        self.pc += 2;
                    }
                }
                0xA1 => {
                    if !self.keys[(self.v[x] & 0xF) as usize] {
                        self.pc += 2;
                    }
                }
                _ => return Err(Error::UnknownOpcode(op)),
            },
            0xF => match kk {
                0x07 => self.v[x] = self.dt,
                0x0A => match self.keys.iter().position(|&k| k) {
                    Some(k) => self.v[x] = k as u8,
                    None => self.pc -= 2,
                },
                0x15 => self.dt = self.v[x],
                0x18 => self.st = self.v[x],
                0x1E => self.i = self.i.wrapping_add(self.v[x] as u16) & 0xFFF,
                0x29 => self.i = (self.v[x] & 0xF) as u16 * 5,
                0x33 => {
                    let (v, i) = (self.v[x], self.i as usize);
                    self.mem[i & 0xFFF] = v / 100;
                    self.mem[(i + 1) & 0xFFF] = v / 10 % 10;
                    self.mem[(i + 2) & 0xFFF] = v % 10;
                }
                0x55 => {
                    for r in 0..=x {
                        self.mem[(self.i as usize + r) & 0xFFF] = self.v[r];
                    }
                    self.i = self.i.wrapping_add(x as u16 + 1) & 0xFFF;
                }
                0x65 => {
                    for r in 0..=x {
                        self.v[r] = self.mem[(self.i as usize + r) & 0xFFF];
                    }
                    self.i = self.i.wrapping_add(x as u16 + 1) & 0xFFF;
                }
                _ => return Err(Error::UnknownOpcode(op)),
            },
            _ => return Err(Error::UnknownOpcode(op)),
        }
        Ok(())
    }

    /// Empreinte FNV-1a de l'état observable (registres, I, pc, minuteurs, écran).
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut feed = |b: u8| {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        };
        for b in self.v {
            feed(b);
        }
        for b in self.i.to_be_bytes() {
            feed(b);
        }
        for b in self.pc.to_be_bytes() {
            feed(b);
        }
        feed(self.dt);
        feed(self.st);
        for p in self.fb {
            feed(p as u8);
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(rom: &[u8], steps: usize) -> Chip8 {
        let mut c = Chip8::new(rom).unwrap();
        for _ in 0..steps {
            c.step().unwrap();
        }
        c
    }

    #[test]
    fn add_with_carry() {
        // V0=0xFF, V1=0x02, V0+=V1
        let c = run(&[0x60, 0xFF, 0x61, 0x02, 0x80, 0x14], 3);
        assert_eq!((c.v[0], c.v[0xF]), (0x01, 1));
    }

    #[test]
    fn sub_borne_et_decalages() {
        let c = run(&[0x60, 0x05, 0x61, 0x07, 0x80, 0x15], 3);
        assert_eq!((c.v[0], c.v[0xF]), (0xFE, 0));
        let c = run(&[0x61, 0x03, 0x80, 0x16], 2);
        assert_eq!((c.v[0], c.v[0xF]), (1, 1));
    }

    #[test]
    fn dessin_xor_et_collision() {
        // I=0 (glyphe 0), dessiner deux fois en (0,0) : second tracé efface, VF=1.
        let c = run(&[0xA0, 0x00, 0xD0, 0x05, 0xD0, 0x05], 3);
        assert_eq!(c.v[0xF], 1);
        assert!(c.fb.iter().all(|&p| !p));
    }

    #[test]
    fn bcd() {
        let c = run(&[0x60, 0xFE, 0xA3, 0x00, 0xF0, 0x33], 3);
        assert_eq!(&c.mem[0x300..0x303], &[2, 5, 4]);
    }

    #[test]
    fn store_load_incremente_i() {
        let c = run(&[0x60, 0x11, 0x61, 0x22, 0xA3, 0x00, 0xF1, 0x55], 4);
        assert_eq!((c.mem[0x300], c.mem[0x301], c.i), (0x11, 0x22, 0x302));
    }

    #[test]
    fn opcode_inconnu() {
        let mut c = Chip8::new(&[0x00, 0x00]).unwrap();
        assert_eq!(c.step(), Err(Error::UnknownOpcode(0)));
    }

    #[test]
    fn deterministe() {
        let rom = [0xC0, 0xFF, 0xC1, 0xFF];
        assert_eq!(run(&rom, 2).state_hash(), run(&rom, 2).state_hash());
    }
}
