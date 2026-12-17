// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A small animated-GIF writer: up to 255 colours picked from the pictures themselves,
//! LZW-compressed frames that only say what changed, looping forever.

/// The place in the table that means "as it was".
const SAME: u8 = 255;

/// Counts colours, to pick the ones that matter.
pub struct Colours {
    /// How many pixels of each colour, five bits a channel, and their sums.
    seen: Vec<[u64; 4]>,
}

fn cell(c: [u8; 3]) -> usize {
    (c[0] as usize >> 3) << 10 | (c[1] as usize >> 3) << 5 | c[2] as usize >> 3
}

impl Default for Colours {
    fn default() -> Self {
        Colours {
            seen: vec![[0; 4]; 1 << 15],
        }
    }
}

impl Colours {
    pub fn add(&mut self, rgb: &[u8]) {
        for c in rgb.as_chunks::<3>().0 {
            let s = &mut self.seen[cell(*c)];
            s[0] += 1;
            for k in 0..3 {
                s[k + 1] += c[k] as u64;
            }
        }
    }

    /// Up to 255 colours: the box of them that varies most is cut in two, over and over.
    pub fn pick(&self) -> Vec<[u8; 3]> {
        // Each colour with its weight; a large plain background does not take them all.
        let all: Vec<([f64; 3], f64)> = self
            .seen
            .iter()
            .filter(|s| s[0] > 0)
            .map(|s| {
                let n = s[0] as f64;
                ([1, 2, 3].map(|k| s[k] as f64 / n), n.powf(0.6))
            })
            .collect();
        // The way a box is cut, and how much there is to gain.
        let spread = |b: &[([f64; 3], f64)]| -> (usize, f64, f64) {
            let w: f64 = b.iter().map(|c| c.1).sum();
            let mut most = (0, 0.0, 0.0);
            for k in 0..3 {
                let mid = b.iter().map(|c| c.0[k] * c.1).sum::<f64>() / w;
                let var: f64 = b.iter().map(|c| (c.0[k] - mid).powi(2) * c.1).sum();
                if var > most.1 {
                    most = (k, var, mid);
                }
            }
            most
        };
        let mut boxes = vec![(spread(&all), all)];
        while boxes.len() < SAME as usize {
            let next = (0..boxes.len())
                .max_by(|&a, &b| boxes[a].0 .1.total_cmp(&boxes[b].0 .1))
                .expect("has one");
            let (k, var, mid) = boxes[next].0;
            if var < 1.0 {
                break;
            }
            let (_, b) = boxes.swap_remove(next);
            let (lo, hi): (Vec<_>, Vec<_>) = b.into_iter().partition(|c| c.0[k] <= mid);
            boxes.push((spread(&lo), lo));
            boxes.push((spread(&hi), hi));
        }
        let mean = |b: &[([f64; 3], f64)]| {
            let w: f64 = b.iter().map(|c| c.1).sum();
            [0, 1, 2].map(|k| (b.iter().map(|c| c.0[k] * c.1).sum::<f64>() / w).round() as u8)
        };
        let filled = boxes.iter().filter(|b| !b.1.is_empty());
        let mut out: Vec<[u8; 3]> = filled.map(|b| mean(&b.1)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

pub struct Gif {
    w: usize,
    h: usize,
    delay_cs: u16,
    out: Vec<u8>,
    colours: Vec<[u8; 3]>,
    /// The nearest colour of the table for each, six bits a channel, as they come up.
    near: Vec<u8>,
    last: Vec<u8>,
}

impl Gif {
    pub fn new(w: usize, h: usize, delay_cs: u16, colours: Vec<[u8; 3]>) -> Gif {
        let mut out = b"GIF89a".to_vec();
        out.extend_from_slice(&(w as u16).to_le_bytes());
        out.extend_from_slice(&(h as u16).to_le_bytes());
        out.extend_from_slice(&[0xF7, 0, 0]); // global table, 256 colours
        for k in 0..256 {
            out.extend_from_slice(colours.get(k).unwrap_or(&[0; 3]));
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
            colours,
            near: vec![SAME; 1 << 18],
            last: Vec::new(),
        }
    }

    fn index(&mut self, c: [u8; 3]) -> u8 {
        let k = (c[0] as usize >> 2) << 12 | (c[1] as usize >> 2) << 6 | c[2] as usize >> 2;
        if self.near[k] == SAME {
            let far = |a: &[u8; 3]| -> i32 {
                // Eyes are keenest for green.
                let w = [3, 4, 2];
                (0..3)
                    .map(|k| w[k] * (a[k] as i32 - (c[k] & 0xFC | 2) as i32).pow(2))
                    .sum()
            };
            let all = self.colours.iter().enumerate().take(SAME as usize);
            self.near[k] = all.min_by_key(|a| far(a.1)).map_or(0, |a| a.0 as u8);
        }
        self.near[k]
    }

    /// Add one frame of `w * h` RGB pixels.
    pub fn frame(&mut self, rgb: &[u8]) {
        let px: Vec<u8> = rgb
            .as_chunks::<3>()
            .0
            .iter()
            .map(|c| self.index(*c))
            .collect();
        // Only what is not as it was in the frame before.
        let new: Vec<u8> = if self.last.is_empty() {
            px.clone()
        } else {
            let both = px.iter().zip(&self.last);
            both.map(|(a, b)| if a == b { SAME } else { *a }).collect()
        };
        let o = &mut self.out;
        // Left in place for the next one, with one colour clear.
        o.extend_from_slice(&[0x21, 0xF9, 4, 0x05]);
        o.extend_from_slice(&self.delay_cs.to_le_bytes());
        o.extend_from_slice(&[SAME, 0]);
        o.push(0x2C);
        o.extend_from_slice(&[0, 0, 0, 0]);
        o.extend_from_slice(&(self.w as u16).to_le_bytes());
        o.extend_from_slice(&(self.h as u16).to_le_bytes());
        o.push(0);
        o.push(8);
        let data = lzw(&new);
        for chunk in data.chunks(255) {
            o.push(chunk.len() as u8);
            o.extend_from_slice(chunk);
        }
        o.push(0);
        self.last = px;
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
