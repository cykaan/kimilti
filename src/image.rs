// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Reads the pictures a model wears (PNG and JPEG), for the preview only.

/// Larger pictures than this on a side are not read.
const MOST: usize = 8192;

/// A picture and smaller copies of it, each half the size of the one before; sRGB with alpha.
pub struct Image {
    sizes: Vec<Pixels>,
}

impl Image {
    /// `Err` says what kind of picture it is that cannot be read.
    pub fn read(bytes: &[u8]) -> Result<Image, &'static str> {
        let (w, h, px) = match bytes {
            [0x89, b'P', b'N', b'G', ..] => png(bytes).ok_or("a broken PNG")?,
            [0xFF, 0xD8, ..] => jpeg(bytes).ok_or("a JPEG of a rare kind")?,
            [b'R', b'I', b'F', b'F', ..] => return Err("WebP"),
            [0xAB, b'K', b'T', b'X', ..] => return Err("KTX2"),
            _ => return Err("an unknown format"),
        };
        let mut sizes = vec![(w, h, px)];
        while let Some((w, h, px)) = sizes.last().filter(|s| s.0 > 1 || s.1 > 1) {
            sizes.push(halved(*w, *h, px));
        }
        Ok(Image { sizes })
    }

    /// The colour at `u, v` (0..1 across and down), where one pixel of the screen covers `wide`
    /// of the picture. `wrap`: what it does beyond its edges, across and down.
    pub fn at(&self, u: f32, v: f32, wide: f32, wrap: [Wrap; 2]) -> [f32; 4] {
        let (w, h, _) = &self.sizes[0];
        let texels = wide * (*w).max(*h) as f32;
        let k = (texels.max(1.0).log2().round() as usize).min(self.sizes.len() - 1);
        let (w, h, px) = &self.sizes[k];
        let (x, y) = (u * *w as f32 - 0.5, v * *h as f32 - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let get = |dx: f32, dy: f32| {
            let i = wrap[0].place(x0 + dx, *w);
            let j = wrap[1].place(y0 + dy, *h);
            px[j * w + i]
        };
        let (a, b, c, d) = (get(0.0, 0.0), get(1.0, 0.0), get(0.0, 1.0), get(1.0, 1.0));
        std::array::from_fn(|n| {
            let m = |p: [u8; 4], q: [u8; 4]| p[n] as f32 * (1.0 - fx) + q[n] as f32 * fx;
            m(a, b) * (1.0 - fy) + m(c, d) * fy
        })
    }
}

/// What a picture does beyond its edges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wrap {
    Repeat,
    Clamp,
    Mirror,
}

impl Wrap {
    fn place(self, x: f32, n: usize) -> usize {
        let m = n as f32;
        let x = match self {
            Wrap::Repeat => x.rem_euclid(m),
            Wrap::Clamp => x,
            Wrap::Mirror => {
                let y = x.rem_euclid(2.0 * m);
                y.min(2.0 * m - 1.0 - y)
            }
        };
        (x.max(0.0) as usize).min(n - 1)
    }
}

fn halved(w: usize, h: usize, px: &[[u8; 4]]) -> Pixels {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = Vec::with_capacity(nw * nh);
    for y in 0..nh {
        for x in 0..nw {
            let at =
                |dx: usize, dy: usize| px[(2 * y + dy).min(h - 1) * w + (2 * x + dx).min(w - 1)];
            let all = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
            out.push(std::array::from_fn(|k| {
                ((all.iter().map(|p| p[k] as u32).sum::<u32>() + 2) / 4) as u8
            }));
        }
    }
    (nw, nh, out)
}

/// Width, height and what is in them.
type Pixels = (usize, usize, Vec<[u8; 4]>);

fn jpeg(bytes: &[u8]) -> Option<Pixels> {
    let mut d = jpeg_decoder::Decoder::new(bytes);
    d.read_info().ok()?;
    let i = d.info()?;
    let (w, h) = (i.width as usize, i.height as usize);
    if w == 0 || h == 0 || w > MOST || h > MOST {
        return None;
    }
    let data = d.decode().ok()?;
    let px: Vec<[u8; 4]> = match i.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => {
            let all = data.as_chunks::<3>().0.iter();
            all.map(|c| [c[0], c[1], c[2], 255]).collect()
        }
        jpeg_decoder::PixelFormat::L8 => data.iter().map(|&v| [v, v, v, 255]).collect(),
        _ => return None,
    };
    (px.len() == w * h).then_some((w, h, px))
}

fn png(b: &[u8]) -> Option<Pixels> {
    let word = |i: usize| Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize);
    let (mut head, mut packed) = (None, Vec::new());
    let (mut colours, mut clear): (&[u8], &[u8]) = (&[], &[]);
    let mut i = 8;
    while let Some(n) = word(i) {
        let kind = b.get(i + 4..i + 8)?;
        let body = b.get(i + 8..(i + 8).checked_add(n)?)?;
        match kind {
            b"IHDR" => head = Some(<[u8; 13]>::try_from(body).ok()?),
            b"PLTE" => colours = body,
            b"tRNS" => clear = body,
            b"IDAT" => packed.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        i += 12 + n;
    }
    let head = head?;
    let (w, h) = (word(16)?, word(20)?);
    let (depth, kind, laced) = (head[8] as usize, head[9], head[12]);
    if w == 0 || h == 0 || w > MOST || h > MOST {
        return None;
    }
    let parts = match (kind, depth) {
        (0, 1 | 2 | 4 | 8 | 16) | (3, 1 | 2 | 4 | 8) => 1,
        (2, 8 | 16) => 3,
        (4, 8 | 16) => 2,
        (6, 8 | 16) => 4,
        _ => return None,
    };
    let bits = parts * depth;
    // Drawn in one go, or in seven ever finer ones: where each begins and how far it steps.
    let passes: &[[usize; 4]] = match laced {
        0 => &[[0, 0, 1, 1]],
        1 => &[
            [0, 0, 8, 8],
            [4, 0, 8, 8],
            [0, 4, 4, 8],
            [2, 0, 4, 4],
            [0, 2, 2, 4],
            [1, 0, 2, 2],
            [0, 1, 1, 2],
        ],
        _ => return None,
    };
    let size = |[x, y, dx, dy]: [usize; 4]| {
        let (pw, ph) = (
            w.saturating_sub(x).div_ceil(dx),
            h.saturating_sub(y).div_ceil(dy),
        );
        let row = (pw * bits).div_ceil(8);
        (pw, ph, row)
    };
    let whole: usize = passes
        .iter()
        .map(|&p| size(p))
        .filter(|s| s.0 > 0)
        .map(|(_, ph, row)| ph * (row + 1))
        .sum();
    let mut raw = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&packed, whole).ok()?;
    if raw.len() < whole {
        return None;
    }
    let mut out = vec![[0u8; 4]; w * h];
    let back = bits.div_ceil(8);
    let mut from = 0;
    for &p in passes {
        let (pw, ph, row) = size(p);
        if pw == 0 {
            continue;
        }
        let mut above = vec![0u8; row];
        for y in 0..ph {
            let line = &mut raw[from..from + row + 1];
            from += row + 1;
            let filter = line[0];
            let line = &mut line[1..];
            for k in 0..row {
                let a = if k >= back { line[k - back] } else { 0 };
                let c = if k >= back { above[k - back] } else { 0 };
                let up = above[k];
                let add = match filter {
                    0 => 0,
                    1 => a,
                    2 => up,
                    3 => ((a as u16 + up as u16) / 2) as u8,
                    4 => {
                        let p = a as i32 + up as i32 - c as i32;
                        let off = |v: u8| (p - v as i32).abs();
                        if off(a) <= off(up) && off(a) <= off(c) {
                            a
                        } else if off(up) <= off(c) {
                            up
                        } else {
                            c
                        }
                    }
                    _ => return None,
                };
                line[k] = line[k].wrapping_add(add);
            }
            above.copy_from_slice(line);
            // One number of a pixel, as it is written.
            let part = |x: usize, k: usize| -> usize {
                match depth {
                    8 => line[x * parts + k] as usize,
                    16 => {
                        let o = 2 * (x * parts + k);
                        (line[o] as usize) << 8 | line[o + 1] as usize
                    }
                    _ => {
                        let o = x * depth;
                        (line[o / 8] >> (8 - depth - o % 8)) as usize & ((1 << depth) - 1)
                    }
                }
            };
            let most = (1usize << depth) - 1;
            let level = |v: usize| (v * 255 / most) as u8;
            let told = |k: usize| {
                let v = clear.get(2 * k..2 * k + 2)?;
                Some((v[0] as usize) << 8 | v[1] as usize)
            };
            for x in 0..pw {
                let px = match kind {
                    3 => {
                        let i = part(x, 0);
                        let c = colours.get(3 * i..3 * i + 3)?;
                        [c[0], c[1], c[2], clear.get(i).copied().unwrap_or(255)]
                    }
                    0 | 4 => {
                        let v = part(x, 0);
                        let a = match kind {
                            4 => level(part(x, 1)),
                            _ if told(0) == Some(v) => 0,
                            _ => 255,
                        };
                        [level(v), level(v), level(v), a]
                    }
                    _ => {
                        let c = [0, 1, 2].map(|k| part(x, k));
                        let a = match kind {
                            6 => level(part(x, 3)),
                            _ if (0..3).all(|k| told(k) == Some(c[k])) => 0,
                            _ => 255,
                        };
                        [level(c[0]), level(c[1]), level(c[2]), a]
                    }
                };
                out[(p[1] + y * p[3]) * w + p[0] + x * p[2]] = px;
            }
        }
    }
    Some((w, h, out))
}

/// A TGA picture as a PNG, which is what a `.glb` may hold.
pub fn tga(b: &[u8]) -> Option<Vec<u8>> {
    let head = b.get(..18)?;
    let word = |i: usize| head[i] as usize | (head[i + 1] as usize) << 8;
    let (w, h, bits) = (word(12), word(14), head[16]);
    let (packed, grey) = match head[2] {
        2 => (false, false),
        3 => (false, true),
        10 => (true, false),
        11 => (true, true),
        _ => return None,
    };
    let wide = match (grey, bits) {
        (true, 8) => 1,
        (false, 24) => 3,
        (false, 32) => 4,
        _ => return None,
    };
    if head[1] != 0 || w == 0 || h == 0 || w > MOST || h > MOST {
        return None;
    }
    let one = |at: usize| -> Option<[u8; 4]> {
        Some(match b.get(at..at + wide)? {
            [v] => [*v, *v, *v, 255],
            [b, g, r] => [*r, *g, *b, 255],
            [b, g, r, a] => [*r, *g, *b, *a],
            _ => return None,
        })
    };
    let mut at = 18 + head[0] as usize;
    let mut px: Vec<[u8; 4]> = Vec::new();
    while px.len() < w * h {
        // So many more, each its own or all the same.
        let (count, same) = if packed {
            let n = *b.get(at)?;
            at += 1;
            ((n & 127) as usize + 1, n & 128 != 0)
        } else {
            (w * h, false)
        };
        for k in 0..count {
            px.push(one(at)?);
            if !same || k + 1 == count {
                at += wide;
            }
        }
    }
    px.truncate(w * h);
    // From the bottom up, unless it says otherwise.
    if head[17] & 0x20 == 0 {
        let rows: Vec<[u8; 4]> = px.chunks_exact(w).rev().flatten().copied().collect();
        px = rows;
    }
    let all: Vec<u8> = px.into_iter().flatten().collect();
    Some(crate::render::png_of(w, h, 4, &all))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PNG of this head (depth, kind, laced) and these raw lines.
    fn made(w: u32, h: u32, how: [u8; 3], raw: &[u8], more: &[(&[u8], &[u8])]) -> Vec<u8> {
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut chunk = |kind: &[u8], body: &[u8]| {
            out.extend_from_slice(&(body.len() as u32).to_be_bytes());
            out.extend_from_slice(kind);
            out.extend_from_slice(body);
            out.extend_from_slice(&[0; 4]);
        };
        let mut head = [w.to_be_bytes(), h.to_be_bytes()].concat();
        head.extend([how[0], how[1], 0, 0, how[2]]);
        chunk(b"IHDR", &head);
        for (kind, body) in more {
            chunk(kind, body);
        }
        let data = miniz_oxide::deflate::compress_to_vec_zlib(raw, 6);
        // In two pieces, as many tools write it.
        chunk(b"IDAT", &data[..data.len() / 2]);
        chunk(b"IDAT", &data[data.len() / 2..]);
        chunk(b"IEND", &[]);
        out
    }

    #[test]
    fn pngs_of_every_kind() {
        // RGB with a line of each filter that looks back.
        let raw = [
            1, 10, 20, 30, 5, 5, 5, 2, 1, 1, 1, 1, 1, 1, 3, 0, 0, 0, 0, 0, 0, 4, 9, 9, 9, 0, 0, 0,
        ];
        let (w, h, px) = png(&made(2, 4, [8, 2, 0], &raw, &[])).unwrap();
        assert_eq!((w, h), (2, 4));
        assert_eq!(px[0], [10, 20, 30, 255]);
        assert_eq!(px[1], [15, 25, 35, 255]);
        assert_eq!(px[3], [16, 26, 36, 255]);
        assert_eq!(px[4], [5, 10, 15, 255]);
        assert_eq!(px[5], [10, 18, 25, 255]);
        assert_eq!(px[6], [14, 19, 24, 255]);
        // Two bits a pixel out of a list of colours, one of them clear.
        let list: &[u8] = &[0, 0, 0, 255, 0, 0, 0, 255, 0];
        let more: &[(&[u8], &[u8])] = &[(b"PLTE", list), (b"tRNS", &[255, 128])];
        let (.., px) = png(&made(3, 1, [2, 3, 0], &[0, 0b0110_0000], more)).unwrap();
        assert_eq!(px, [[255, 0, 0, 128], [0, 255, 0, 255], [0, 0, 0, 255]]);
        // Grey of sixteen bits, and laced: 2 by 2 takes three of the seven passes.
        let (.., px) = png(&made(1, 1, [16, 4, 0], &[0, 255, 255, 128, 0], &[])).unwrap();
        assert_eq!(px, [[255, 255, 255, 127]]);
        let laced = made(2, 2, [8, 0, 1], &[0, 1, 0, 2, 0, 3, 4], &[]);
        let (.., px) = png(&laced).unwrap();
        assert_eq!(px.iter().map(|p| p[0]).collect::<Vec<_>>(), [1, 2, 3, 4]);
        // Broken ones are refused, wherever they end.
        let whole = made(2, 4, [8, 2, 0], &raw, &[]);
        for n in 0..whole.len() - 16 {
            assert!(Image::read(&whole[..n]).is_err(), "{n}");
        }
        assert_eq!(Image::read(b"RIFF....WEBP").err(), Some("WebP"));
    }

    #[test]
    fn jpegs_in_colour_and_in_grey() {
        let bytes = |hex: &str| -> Vec<u8> {
            let two = hex.as_bytes().as_chunks::<2>().0.iter();
            two.map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
                .collect()
        };
        // 16 by 8, the left half of one colour and the right of another; the first progressive.
        let colour = "ffd8ffe000104a46494600010100000100010000ffdb0043000302020302020303030304030304050805050404050a070706080c0a0c0c0b0a0b0b0d0e12100d0e110e0b0b1016101113141515150c0f171816141812141514ffdb00430103040405040509050509140d0b0d1414141414141414141414141414141414141414141414141414141414141414141414141414141414141414141414141414ffc20011080008001003011100021101031101ffc4001500010100000000000000000000000000000607ffc4001501010100000000000000000000000000000607ffda000c03010002100310000001425d641ae334ffc40014100100000000000000000000000000000010ffda00080101000105023fffc40014110100000000000000000000000000000010ffda0008010301013f013fffc40014110100000000000000000000000000000010ffda0008010201013f013fffc40014100100000000000000000000000000000010ffda0008010100063f023fffc40014100100000000000000000000000000000010ffda0008010100013f213fffda000c030100020003000000108fffc40014110100000000000000000000000000000010ffda0008010301013f103fffc40014110100000000000000000000000000000010ffda0008010201013f103fffc40014100100000000000000000000000000000010ffda0008010100013f103fffd9";
        let grey = "ffd8ffe000104a46494600010100000100010000ffdb0043000302020302020303030304030304050805050404050a070706080c0a0c0c0b0a0b0b0d0e12100d0e110e0b0b1016101113141515150c0f171816141812141514ffc0000b080008001001011100ffc4001500010100000000000000000000000000000809ffc40014100100000000000000000000000000000000ffda0008010100003f000a2f03ffd9";
        let (left, right) = ([200, 140, 100, 255], [30, 60, 160, 255]);
        for (hex, left, right) in [
            (colour, left, right),
            (grey, [40, 40, 40, 255], [220, 220, 220, 255]),
        ] {
            let all = bytes(hex);
            let image = Image::read(&all).unwrap();
            let (w, h, px) = &image.sizes[0];
            assert_eq!((*w, *h, px.len()), (16, 8, 128));
            for (at, want) in [(0, left), (7 * 16 + 7, left), (8, right), (127, right)] {
                let off = (0..4).map(|k| px[at][k].abs_diff(want[k])).max();
                assert!(off < Some(5), "{:?}, not {want:?}", px[at]);
            }
            assert!(Image::read(&all[..40]).is_err());
        }
    }

    #[test]
    fn tgas_become_pngs() {
        // Two by two from the bottom up, plain and packed (one run, then two of their own).
        let head = |kind: u8| [0, 0, kind, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 24, 0];
        let plain = [&head(2)[..], &[1, 2, 3, 1, 2, 3, 4, 5, 6, 7, 8, 9]].concat();
        let packed = [&head(10)[..], &[129, 1, 2, 3, 1, 4, 5, 6, 7, 8, 9]].concat();
        for b in [plain, packed] {
            let (w, h, px) = png(&tga(&b).unwrap()).unwrap();
            assert_eq!((w, h), (2, 2));
            assert_eq!(
                px,
                [
                    [6, 5, 4, 255],
                    [9, 8, 7, 255],
                    [3, 2, 1, 255],
                    [3, 2, 1, 255]
                ]
            );
            assert!(tga(&b[..b.len() - 1]).is_none());
        }
    }

    #[test]
    fn pictures_go_on_beyond_their_edges() {
        let place = |w: Wrap| [-1.0, 0.0, 3.0, 4.0, 5.0].map(|x| w.place(x, 4));
        assert_eq!(place(Wrap::Repeat), [3, 0, 3, 0, 1]);
        assert_eq!(place(Wrap::Clamp), [0, 0, 3, 3, 3]);
        assert_eq!(place(Wrap::Mirror), [0, 0, 3, 3, 2]);
    }
}
