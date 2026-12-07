// SPDX-License-Identifier: AGPL-3.0-or-later
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A small animated-GIF writer: one fixed 256-colour palette (6x6x6 colour cube plus 40 greys),
//! LZW-compressed frames, looping forever.

pub struct Gif {
    w: usize,
    h: usize,
    delay_cs: u16,
    out: Vec<u8>,
}

fn palette() -> Vec<[u8; 3]> {
    let mut p = Vec::with_capacity(256);
    for r in 0..6u8 {
        for g in 0..6u8 {
            for b in 0..6u8 {
                p.push([r * 51, g * 51, b * 51]);
            }
        }
    }
    for i in 0..40u32 {
        let v = (i * 255 / 39) as u8;
        p.push([v, v, v]);
    }
    p
}

/// Palette index for a colour: the nearer of the closest cube entry and the closest grey.
fn index(c: [u8; 3]) -> u8 {
    let q = |v: u8| ((v as u32 + 25) / 51) as u8;
    let (r, g, b) = (q(c[0]), q(c[1]), q(c[2]));
    let cube = [r * 51, g * 51, b * 51];
    let lum = (c[0] as u32 + c[1] as u32 + c[2] as u32) / 3;
    let gi = ((lum * 39 + 127) / 255) as u8;
    let gv = (gi as u32 * 255 / 39) as u8;
    let d = |a: [u8; 3]| -> i32 { (0..3).map(|k| (a[k] as i32 - c[k] as i32).pow(2)).sum() };
    if d([gv, gv, gv]) < d(cube) {
        216 + gi
    } else {
        r * 36 + g * 6 + b
    }
}

impl Gif {
    pub fn new(w: usize, h: usize, delay_cs: u16) -> Gif {
        let mut out = b"GIF89a".to_vec();
        out.extend_from_slice(&(w as u16).to_le_bytes());
        out.extend_from_slice(&(h as u16).to_le_bytes());
        out.extend_from_slice(&[0xF7, 0, 0]); // global table, 256 colours
        for c in palette() {
            out.extend_from_slice(&c);
        }
        // Loop forever.
        out.extend_from_slice(b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\x00\x00\x00");
        // Comment block: who made the file. Not drawn; only tools that read the file see it.
        out.extend_from_slice(&[0x21, 0xFE]);
        for chunk in crate::credit::made_with().as_bytes().chunks(255) {
            out.push(chunk.len() as u8);
            out.extend_from_slice(chunk);
        }
        out.push(0);
        Gif {
            w,
            h,
            delay_cs: delay_cs.max(2),
            out,
        }
    }

    /// Add one frame of `w * h` RGB pixels.
    pub fn frame(&mut self, rgb: &[u8]) {
        let o = &mut self.out;
        o.extend_from_slice(&[0x21, 0xF9, 4, 0x04]);
        o.extend_from_slice(&self.delay_cs.to_le_bytes());
        o.extend_from_slice(&[0, 0]);
        o.push(0x2C);
        o.extend_from_slice(&[0, 0, 0, 0]);
        o.extend_from_slice(&(self.w as u16).to_le_bytes());
        o.extend_from_slice(&(self.h as u16).to_le_bytes());
        o.push(0);
        let px: Vec<u8> = rgb
            .as_chunks::<3>()
            .0
            .iter()
            .map(|c| index([c[0], c[1], c[2]]))
            .collect();
        o.push(8);
        let data = lzw(&px);
        for chunk in data.chunks(255) {
            o.push(chunk.len() as u8);
            o.extend_from_slice(chunk);
        }
        o.push(0);
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.out.push(0x3B);
        self.out
    }
}

/// GIF-flavoured LZW with 8-bit symbols, variable code width up to 12 bits.
fn lzw(px: &[u8]) -> Vec<u8> {
    use std::collections::HashMap;
    const CLEAR: u16 = 256;
    const END: u16 = 257;
    let mut out = Vec::new();
    let (mut acc, mut nbits) = (0u32, 0u32);
    let mut width = 9u32;
    let mut put = |code: u16, width: u32, out: &mut Vec<u8>| {
        acc |= (code as u32) << nbits;
        nbits += width;
        while nbits >= 8 {
            out.push(acc as u8);
            acc >>= 8;
            nbits -= 8;
        }
    };
    let mut dict: HashMap<(u16, u8), u16> = HashMap::new();
    let mut next = 258u16;
    put(CLEAR, width, &mut out);
    let mut cur: Option<u16> = None;
    for &p in px {
        let Some(c) = cur else {
            cur = Some(p as u16);
            continue;
        };
        if let Some(&code) = dict.get(&(c, p)) {
            cur = Some(code);
            continue;
        }
        put(c, width, &mut out);
        if next < 4096 {
            dict.insert((c, p), next);
            next += 1;
            if next > (1 << width) && width < 12 {
                width += 1;
            }
        } else {
            put(CLEAR, width, &mut out);
            dict.clear();
            next = 258;
            width = 9;
        }
        cur = Some(p as u16);
    }
    if let Some(c) = cur {
        put(c, width, &mut out);
    }
    put(END, width, &mut out);
    if nbits > 0 {
        out.push(acc as u8);
    }
    out
}
