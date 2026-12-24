//! The bytes of `wear.bin`, which `src/human/wardrobe.rs` of the engine reads: the
//! two must agree, byte for byte, on everything here and in `pack.rs`.

/// A growing file.
#[derive(Default)]
pub struct Out(pub Vec<u8>);

impl Out {
    pub fn u8(&mut self, x: u8) {
        self.0.push(x);
    }
    pub fn u16(&mut self, x: u16) {
        self.0.extend(x.to_le_bytes());
    }
    pub fn u32(&mut self, x: usize) {
        self.0.extend((x as u32).to_le_bytes());
    }
    pub fn f32(&mut self, x: f32) {
        self.0.extend(x.to_le_bytes());
    }
    pub fn name(&mut self, x: &str) {
        self.u8(x.len() as u8);
        self.0.extend(x.as_bytes());
    }
}

/// Bits squeezed by what came before them: a binary range coder whose odds
/// learn as it goes.
pub struct Squeeze {
    low: u64,
    range: u32,
    cache: u8,
    pending: u64,
    out: Vec<u8>,
}

/// How likely a zero is, of 4096.
#[derive(Clone, Copy)]
pub struct Odds(u16);

impl Default for Odds {
    fn default() -> Self {
        Self(2048)
    }
}

impl Squeeze {
    pub fn new() -> Self {
        Self {
            low: 0,
            range: u32::MAX,
            cache: 0,
            pending: 1,
            out: Vec::new(),
        }
    }

    pub fn bit(&mut self, odds: &mut Odds, bit: bool) {
        let bound = (self.range >> 12) * u32::from(odds.0);
        if bit {
            self.low += u64::from(bound);
            self.range -= bound;
            odds.0 -= odds.0 >> 5;
        } else {
            self.range = bound;
            odds.0 += (4096 - odds.0) >> 5;
        }
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.shift();
        }
    }

    fn shift(&mut self) {
        if self.low < 0xFF00_0000 || self.low > u64::from(u32::MAX) {
            let carry = (self.low >> 32) as u8;
            let mut byte = self.cache;
            while self.pending > 0 {
                self.out.push(byte.wrapping_add(carry));
                byte = 0xFF;
                self.pending -= 1;
            }
            self.cache = (self.low >> 24) as u8;
        }
        self.pending += 1;
        self.low = (self.low << 8) & 0xFFFF_FFFF;
    }

    pub fn end(mut self) -> Vec<u8> {
        for _ in 0..5 {
            self.shift();
        }
        self.out
    }
}

/// A value from 0 to `2^BITS - 1`, most telling bit first, each bit with the
/// odds the bits before it leave.
pub fn tree(squeeze: &mut Squeeze, odds: &mut [Odds], bits: u32, value: u32) {
    let mut node = 1usize;
    for shift in (0..bits).rev() {
        let bit = value >> shift & 1 == 1;
        squeeze.bit(&mut odds[node], bit);
        node = node * 2 + usize::from(bit);
    }
}

/// The odds of a number of any size: how many bits it has, one odds a bit,
/// and what the bits are.
pub struct Number {
    size: [Odds; 18],
    bits: [[Odds; 18]; 18],
}

impl Default for Number {
    fn default() -> Self {
        Self {
            size: [Odds::default(); 18],
            bits: [[Odds::default(); 18]; 18],
        }
    }
}

impl Number {
    /// Small ones of either sign are cheap.
    pub fn put(&mut self, squeeze: &mut Squeeze, value: i32) {
        let value = if value > 0 { value * 2 } else { -value * 2 + 1 } as u32;
        let size = value.ilog2() as usize;
        for k in 0..size {
            squeeze.bit(&mut self.size[k], true);
        }
        squeeze.bit(&mut self.size[size], false);
        for k in (0..size).rev() {
            squeeze.bit(&mut self.bits[size][k], value >> k & 1 == 1);
        }
    }
}
