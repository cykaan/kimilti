// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Opens models packed with meshopt (`EXT_meshopt_compression`, `KHR_meshopt_compression`), so
//! the rest of the program sees plain numbers. The format is Arseny Kapoulkine's meshoptimizer
//! (MIT); this follows its public description and reference decoder.

use crate::glb::{Glb, MAX_BYTES};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const NAMES: [&str; 2] = ["EXT_meshopt_compression", "KHR_meshopt_compression"];
const DRACO: &str = "KHR_draco_mesh_compression";

/// Puts what is packed in `glb` back as it was, and numbers kept in fewer bits than plain glTF
/// allows (`KHR_mesh_quantization`) as plain ones: not every engine reads those. Says whether
/// there was any of it.
pub fn open(glb: &mut Glb) -> Result<bool, String> {
    draco(&glb.json)?;
    Ok(meshopt(glb)? | plain(glb)?)
}

fn num(v: &Value) -> Option<usize> {
    v.as_u64().and_then(|n| usize::try_from(n).ok())
}

/// The bytes a bufferView, or the note that it is packed, points to.
fn part<'a>(glb: &'a Glb, at: &Value) -> Result<&'a [u8], String> {
    if num(&at["buffer"]).unwrap_or(0) != 0 {
        return Err("only the .glb's own buffer is supported".into());
    }
    let from = num(&at["byteOffset"]).unwrap_or(0);
    let to = num(&at["byteLength"]).and_then(|n| from.checked_add(n));
    let got = to.and_then(|to| glb.bin.get(from..to));
    got.ok_or_else(|| "a bufferView runs past the binary chunk".into())
}

/// Writes the binary chunk anew, each view with what it now holds.
fn lay(glb: &mut Glb, mut views: Vec<Value>, held: Vec<Vec<u8>>) -> Result<(), String> {
    if held.iter().map(|h| h.len() + 3).sum::<usize>() > MAX_BYTES {
        return Err(format!("unpacked, larger than {} MiB", MAX_BYTES >> 20));
    }
    let mut bin: Vec<u8> = Vec::new();
    for (v, held) in views.iter_mut().zip(held) {
        v["buffer"] = json!(0);
        v["byteOffset"] = json!(bin.len());
        v["byteLength"] = json!(held.len());
        bin.extend(held);
        bin.resize(bin.len().next_multiple_of(4), 0);
    }
    glb.json["bufferViews"] = json!(views);
    glb.json["buffers"] = json!([{"byteLength": bin.len()}]);
    glb.bin = bin;
    Ok(())
}

/// The file no longer uses these.
fn done_with(glb: &mut Glb, names: &[&str]) {
    let Some(o) = glb.json.as_object_mut() else {
        return;
    };
    for k in ["extensionsUsed", "extensionsRequired"] {
        if let Some(all) = o.get_mut(k).and_then(Value::as_array_mut) {
            all.retain(|e| !e.as_str().is_some_and(|e| names.contains(&e)));
            if all.is_empty() {
                o.remove(k);
            }
        }
    }
}

fn meshopt(glb: &mut Glb) -> Result<bool, String> {
    let mut views = glb.json["bufferViews"].as_array().cloned();
    let views = views.get_or_insert_default();
    let packed = |v: &Value| NAMES.iter().find_map(|n| v["extensions"].get(n).cloned());
    if !views.iter().any(|v| packed(v).is_some()) {
        return Ok(false);
    }
    let (mut held, mut sum) = (Vec::with_capacity(views.len()), 0usize);
    for (i, v) in views.iter_mut().enumerate() {
        let Some(p) = packed(v) else {
            held.push(part(glb, v)?.to_vec());
            continue;
        };
        let (count, size) = (num(&p["count"]), num(&p["byteStride"]));
        let (count, size) = count.zip(size).ok_or("a packed bufferView has no count")?;
        sum = sum.saturating_add(count.saturating_mul(size));
        if sum > MAX_BYTES {
            return Err(format!("unpacked, larger than {} MiB", MAX_BYTES >> 20));
        }
        let data = part(glb, &p)?;
        let got = match p["mode"].as_str() {
            Some("ATTRIBUTES") => attributes(data, count, size),
            Some("TRIANGLES") => triangles(data, count, size),
            Some("INDICES") => indices(data, count, size),
            _ => None,
        };
        let got = got.and_then(|mut d| {
            filter(&mut d, size, p["filter"].as_str().unwrap_or("NONE"))?;
            Some(d)
        });
        held.push(got.ok_or_else(|| format!("bufferView {i} is packed wrongly"))?);
        without(v);
    }
    lay(glb, std::mem::take(views), held)?;
    done_with(glb, &NAMES);
    Ok(true)
}

fn plain(glb: &mut Glb) -> Result<bool, String> {
    const NAME: &str = "KHR_mesh_quantization";
    let all = |k: &str| glb.json[k].as_array().cloned().unwrap_or_default();
    if !all("extensionsUsed").iter().any(|e| e == NAME) {
        return Ok(false);
    }
    let mut accessors = all("accessors");
    // What points, directions and places on pictures are kept in, and whether of length one.
    let mut which: BTreeMap<usize, (usize, bool)> = BTreeMap::new();
    for m in all("meshes") {
        for p in m["primitives"].as_array().into_iter().flatten() {
            let shapes = p["targets"].as_array().into_iter().flatten();
            let sets = std::iter::once((&p["attributes"], true)).chain(shapes.map(|t| (t, false)));
            for (set, base) in sets {
                for (name, i) in set.as_object().into_iter().flatten() {
                    let Some(i) = num(i).filter(|i| *i < accessors.len()) else {
                        continue;
                    };
                    let a = &accessors[i];
                    let kind = a["componentType"].as_u64();
                    let parts = a["normalized"].as_bool() == Some(true);
                    let comps = match a["type"].as_str() {
                        Some("VEC2") => 2,
                        Some("VEC3") => 3,
                        _ => 4,
                    };
                    let shape = matches!(name.as_str(), "POSITION" | "NORMAL" | "TANGENT");
                    let place = name.starts_with("TEXCOORD_")
                        && !(base && parts && matches!(kind, Some(5121 | 5123)));
                    if kind != Some(5126) && (shape || place) {
                        let one = base && matches!(name.as_str(), "NORMAL" | "TANGENT");
                        which.insert(i, (comps, one));
                    }
                }
            }
        }
    }
    let mut views = all("bufferViews");
    let mut held = Vec::with_capacity(views.len());
    for v in &views {
        held.push(part(glb, v)?.to_vec());
    }
    // Their views, each then holding the new numbers of one size; others get a new one.
    let mut free: Vec<bool> = vec![true; views.len()];
    let images = all("images");
    let kept = accessors.iter().enumerate();
    let kept = kept.filter(|(i, _)| !which.contains_key(i)).map(|a| a.1);
    for a in kept.chain(&images) {
        let sparse = [&a["sparse"]["indices"], &a["sparse"]["values"]];
        for v in sparse.into_iter().chain([a]) {
            if let Some(f) = num(&v["bufferView"]).and_then(|v| free.get_mut(v)) {
                *f = false;
            }
        }
    }
    let mut to: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (&i, &(comps, one)) in &which {
        let mut all = glb.accessor_f32(i, comps)?;
        if one {
            for c in all.chunks_exact_mut(comps).filter(|c| c.len() > 2) {
                let l = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
                c[..3].iter_mut().for_each(|v| *v /= l.max(1e-9));
            }
        }
        let all: Vec<f32> = all.into_iter().map(|v| v as f32).collect();
        let a = &mut accessors[i];
        let from = num(&a["bufferView"]).unwrap_or(usize::MAX);
        let v = *to.entry((from, comps)).or_insert_with(|| {
            if free.get(from) == Some(&true) {
                free[from] = false;
                held[from].clear();
                views[from]["byteStride"] = json!(4 * comps);
                return from;
            }
            views.push(json!({"byteStride": 4 * comps, "target": 34962}));
            held.push(Vec::new());
            views.len() - 1
        });
        a["bufferView"] = json!(v);
        a["byteOffset"] = json!(held[v].len());
        a["componentType"] = json!(5126);
        held[v].extend(all.iter().flat_map(|v| v.to_le_bytes()));
        let edge = |pick: fn(f32, f32) -> f32| -> Value {
            let ends = (0..comps).map(|k| all.iter().skip(k).step_by(comps).copied().reduce(pick));
            json!(ends.map(Option::unwrap_or_default).collect::<Vec<f32>>())
        };
        if a["min"].is_array() {
            a["min"] = edge(f32::min);
        }
        if a["max"].is_array() {
            a["max"] = edge(f32::max);
        }
        if let Some(o) = a.as_object_mut() {
            o.remove("normalized");
            o.remove("sparse");
            o.retain(|_, v| !v.is_null());
        }
    }
    glb.json["accessors"] = json!(accessors);
    lay(glb, views, held)?;
    done_with(glb, &[NAME]);
    Ok(true)
}

/// A view without the note that it is packed.
fn without(v: &mut Value) {
    if let Some(e) = v["extensions"].as_object_mut() {
        NAMES.iter().for_each(|n| drop(e.remove(*n)));
        if !e.is_empty() {
            return;
        }
    }
    if let Some(o) = v.as_object_mut() {
        o.remove("extensions");
    }
}

/// Models packed with Draco are refused, unless they also hold the plain numbers.
fn draco(json: &Value) -> Result<(), String> {
    let meshes = json["meshes"].as_array().into_iter().flatten();
    for p in meshes.filter_map(|m| m["primitives"].as_array()).flatten() {
        let at = p["attributes"]["POSITION"].as_u64().unwrap_or(0) as usize;
        if p["extensions"][DRACO].is_object() && json["accessors"][at]["bufferView"].is_null() {
            return Err("the model is packed with Draco; save it without compression first: npx @gltf-transform/cli copy in.glb out.glb".into());
        }
    }
    Ok(())
}

/// Bytes taken one after another.
struct From<'a> {
    all: &'a [u8],
    at: usize,
}

impl<'a> From<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let got = self.all.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(got)
    }

    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    /// A number of seven bits a byte, the last one without its top bit.
    fn number(&mut self) -> Option<u32> {
        let mut n = 0u32;
        for k in 0..5 {
            let b = self.byte()?;
            n |= ((b & 0x7F) as u32) << (7 * k);
            if b < 0x80 {
                return Some(n);
            }
        }
        None
    }
}

/// Small numbers of either sign are kept as 0, -1, 1, -2, 2...
fn signed(v: u32) -> u32 {
    (v >> 1) ^ (v & 1).wrapping_neg()
}

/// `count` elements of `size` bytes, each kept as its difference to the one before, the first
/// bytes of all of them together, then the second ones...
fn attributes(data: &[u8], count: usize, size: usize) -> Option<Vec<u8>> {
    if size == 0 || size > 256 || !size.is_multiple_of(4) {
        return None;
    }
    let newer = match data.first()? {
        0xA0 => false,
        0xA1 => true,
        _ => return None,
    };
    let tail = if newer { size + size / 4 } else { size };
    let end = data
        .len()
        .checked_sub(tail.max(if newer { 24 } else { 32 }))?;
    let (first, ways) = data[data.len() - tail..].split_at(size);
    let mut last = first.to_vec();
    let mut from = From {
        all: &data[..end],
        at: 1,
    };
    let block = ((0x2000 / size) & !15).min(256);
    let mut out = Vec::with_capacity(count * size);
    let mut deltas = vec![0u8; block * size];
    for start in (0..count).step_by(block) {
        let n = (count - start).min(block);
        let groups = n.div_ceil(16);
        let control = if newer { from.take(size / 4)? } else { &[] };
        deltas.fill(0);
        for (k, to) in deltas.chunks_exact_mut(block).enumerate() {
            let how = control.get(k / 4).map(|c| c >> (2 * (k % 4)) & 3);
            let bits: [u32; 4] = match how {
                None => [0, 2, 4, 8],
                Some(0) => [0, 1, 2, 4],
                Some(1) => [1, 2, 4, 8],
                Some(2) => continue,
                _ => {
                    to[..n].copy_from_slice(from.take(n)?);
                    continue;
                }
            };
            let head = from.take(groups.div_ceil(4))?;
            for (g, to) in to
                .as_chunks_mut::<16>()
                .0
                .iter_mut()
                .take(groups)
                .enumerate()
            {
                let bits = bits[(head[g / 4] >> (2 * (g % 4)) & 3) as usize];
                match bits {
                    0 => {}
                    8 => to.copy_from_slice(from.take(16)?),
                    _ => {
                        // Small ones side by side; the largest there is says "look further on".
                        let small = from.take(2 * bits as usize)?;
                        let most = ((1u32 << bits) - 1) as u8;
                        for (m, to) in to.iter_mut().enumerate() {
                            let o = m as u32 * bits;
                            let down = if bits == 1 { o % 8 } else { 8 - bits - o % 8 };
                            let v = small[o as usize / 8] >> down & most;
                            *to = if v == most { from.byte()? } else { v };
                        }
                    }
                }
            }
        }
        for e in 0..n {
            for (w, last) in last.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let d: [u8; 4] = std::array::from_fn(|k| deltas[(4 * w + k) * block + e]);
                let way = ways.get(w).copied().unwrap_or(0);
                match way & 3 {
                    0 => {
                        for (l, d) in last.iter_mut().zip(d) {
                            *l = l.wrapping_add(signed(d as u32) as u8);
                        }
                    }
                    1 => {
                        for k in [0, 2] {
                            let d = signed(u16::from_le_bytes([d[k], d[k + 1]]) as u32) as u16;
                            let l = u16::from_le_bytes([last[k], last[k + 1]]).wrapping_add(d);
                            last[k..k + 2].copy_from_slice(&l.to_le_bytes());
                        }
                    }
                    2 => {
                        let d = u32::from_le_bytes(d).rotate_right(way as u32 >> 4);
                        *last = (u32::from_le_bytes(*last) ^ d).to_le_bytes();
                    }
                    _ => return None,
                }
            }
            out.extend_from_slice(&last);
        }
    }
    (from.at == end).then_some(out)
}

/// The last few numbers, the newest first.
struct Recent<const N: usize> {
    all: [u32; N],
    at: usize,
}

impl<const N: usize> Recent<N> {
    fn new() -> Self {
        Recent { all: [0; N], at: 0 }
    }

    fn push(&mut self, v: u32) {
        self.all[self.at % N] = v;
        self.at += 1;
    }

    fn get(&self, back: usize) -> u32 {
        self.all[(self.at + 2 * N - 1 - back) % N]
    }
}

fn put(out: &mut Vec<u8>, size: usize, v: u32) {
    out.extend_from_slice(&v.to_le_bytes()[..size]);
}

/// Triangles, most of them sharing an edge with one just before.
fn triangles(data: &[u8], count: usize, size: usize) -> Option<Vec<u8>> {
    if *data.first()? != 0xE1 || !count.is_multiple_of(3) || !matches!(size, 2 | 4) {
        return None;
    }
    let end = data.len().checked_sub(16)?;
    let common = &data[end..];
    let codes = data[..end].get(1..1 + count / 3)?;
    let mut from = From {
        all: &data[..end],
        at: 1 + count / 3,
    };
    let (mut edges, mut points) = (Recent::<32>::new(), Recent::<16>::new());
    let (mut next, mut last) = (0u32, 0u32);
    let mut out = Vec::with_capacity(count * size);
    fn fresh(next: &mut u32) -> u32 {
        let v = *next;
        *next = next.wrapping_add(1);
        v
    }
    fn told(from: &mut From, last: &mut u32) -> Option<u32> {
        *last = last.wrapping_add(signed(from.number()?));
        Some(*last)
    }
    for code in codes {
        let (hi, lo) = ((code >> 4) as usize, (code & 15) as usize);
        let (a, b, c);
        if hi < 15 {
            (a, b) = (edges.get(2 * hi), edges.get(2 * hi + 1));
            c = match lo {
                0 => fresh(&mut next),
                13 => {
                    last = last.wrapping_sub(1);
                    last
                }
                14 => {
                    last = last.wrapping_add(1);
                    last
                }
                15 => told(&mut from, &mut last)?,
                _ => points.get(lo),
            };
            if lo == 0 || lo >= 13 {
                points.push(c);
            }
            [b, c, c, a].into_iter().for_each(|v| edges.push(v));
        } else {
            let e = if lo < 14 { common[lo] } else { from.byte()? };
            if lo >= 14 && e == 0 {
                next = 0;
            }
            a = if lo == 15 {
                told(&mut from, &mut last)?
            } else {
                fresh(&mut next)
            };
            let mut other = |how: u8| -> Option<(u32, bool)> {
                Some(match how {
                    0 => (fresh(&mut next), true),
                    15 if lo >= 14 => (told(&mut from, &mut last)?, true),
                    _ => (points.get(how as usize - 1), false),
                })
            };
            let (two, three) = (other(e >> 4)?, other(e & 15)?);
            (b, c) = (two.0, three.0);
            points.push(a);
            for (v, new) in [two, three] {
                if new {
                    points.push(v);
                }
            }
            [a, b, b, c, c, a].into_iter().for_each(|v| edges.push(v));
        }
        [a, b, c].into_iter().for_each(|v| put(&mut out, size, v));
    }
    Some(out)
}

/// Indices in any order, each next to one of two that came before.
fn indices(data: &[u8], count: usize, size: usize) -> Option<Vec<u8>> {
    if *data.first()? != 0xD1 || !matches!(size, 2 | 4) {
        return None;
    }
    let mut from = From { all: data, at: 1 };
    let mut last = [0u32; 2];
    // Each takes a byte at least.
    let mut out = Vec::with_capacity(count.min(data.len()) * size);
    for _ in 0..count {
        let v = from.number()?;
        let l = &mut last[(v & 1) as usize];
        *l = l.wrapping_add(signed(v >> 1));
        put(&mut out, size, *l);
    }
    Some(out)
}

/// Numbers that were written in a shape that packs better, back as glTF has them.
fn filter(d: &mut [u8], size: usize, name: &str) -> Option<()> {
    let short = |e: &[u8], k: usize| i16::from_le_bytes([e[2 * k], e[2 * k + 1]]);
    match (name, size) {
        ("NONE", _) => {}
        // Directions, folded onto a square.
        ("OCTAHEDRAL", 4 | 8) => {
            for e in d.chunks_exact_mut(size) {
                let get = |k: usize| match size {
                    4 => e[k] as i8 as f32,
                    _ => short(e, k) as f32,
                };
                let one = get(2);
                let (mut x, mut y) = (get(0) / one, get(1) / one);
                let z = 1.0 - x.abs() - y.abs();
                let t = (-z).max(0.0);
                x -= t.copysign(x);
                y -= t.copysign(y);
                let most = if size == 4 { 127.0 } else { 32767.0 };
                let h = most / (x * x + y * y + z * z).sqrt();
                for (k, v) in [x, y, z].into_iter().enumerate() {
                    let v = (v * h).round();
                    match size {
                        4 => e[k] = v as i8 as u8,
                        _ => e[2 * k..2 * k + 2].copy_from_slice(&(v as i16).to_le_bytes()),
                    }
                }
            }
        }
        // Turns, without their largest part.
        ("QUATERNION", 8) => {
            for e in d.as_chunks_mut::<8>().0 {
                let w = short(e, 3);
                let s = std::f32::consts::FRAC_1_SQRT_2 / (w | 3) as f32;
                let [x, y, z] = [0, 1, 2].map(|k| short(e, k) as f32 * s);
                let left = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
                for (k, v) in [left, x, y, z].into_iter().enumerate() {
                    let o = 2 * (((w & 3) as usize + k) % 4);
                    let v = (v * 32767.0).round() as i16;
                    e[o..o + 2].copy_from_slice(&v.to_le_bytes());
                }
            }
        }
        // A whole number and how many times to double or halve it.
        ("EXPONENTIAL", _) => {
            for e in d.as_chunks_mut::<4>().0 {
                let v = i32::from_le_bytes(*e);
                let two = f32::from_bits((((v >> 24) + 127) as u32) << 23);
                *e = (two * ((v << 8) >> 8) as f32).to_le_bytes();
            }
        }
        // Brightness and two tints.
        ("COLOR", 4 | 8) => {
            for e in d.chunks_exact_mut(size) {
                let get = |k: usize| match size {
                    4 => (e[k] as i32, e[k] as i8 as i32),
                    _ => (short(e, k) as u16 as i32, short(e, k) as i32),
                };
                let (y, co, cg, a) = (get(0).0, get(1).1, get(2).1, get(3).0);
                let top = 31 - (a.max(1) as u32).leading_zeros();
                let all = (1i32 << (top + 1)) - 1;
                let clear = a & (all >> 1);
                let most = if size == 4 { 255.0 } else { 65535.0 };
                let s = most / all as f32;
                let parts = [y + co - cg, y + cg, y - co - cg, clear << 1 | clear & 1];
                for (k, v) in parts.into_iter().enumerate() {
                    let v = (v as f32 * s).round();
                    match size {
                        4 => e[k] = v as u8,
                        _ => e[2 * k..2 * k + 2].copy_from_slice(&(v as u16).to_le_bytes()),
                    }
                }
            }
        }
        _ => return None,
    }
    Some(())
}
