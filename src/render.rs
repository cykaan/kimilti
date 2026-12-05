//! CPU preview: the animation as a grid of frames in one PNG, so an agent can check its work.

use crate::anim::Plan;
use crate::glb::{Glb, Prim};
use crate::math::*;
use std::collections::HashMap;

struct Fb {
    w: usize,
    h: usize,
    rgb: Vec<u8>,
    z: Vec<f32>,
}

impl Fb {
    fn px(&mut self, x: i32, y: i32, c: [u8; 3]) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let i = (y as usize * self.w + x as usize) * 3;
            self.rgb[i..i + 3].copy_from_slice(&c);
        }
    }

    /// Flat triangle with depth test, clipped to the cell `(x0, y0, x1, y1)`.
    fn tri(&mut self, p: [[f64; 3]; 3], c: [u8; 3], cell: (i32, i32, i32, i32)) {
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if area.abs() < 1e-9 {
            return;
        }
        let xs = p.iter().map(|v| v[0]);
        let ys = p.iter().map(|v| v[1]);
        let x0 = (xs.clone().fold(f64::INFINITY, f64::min).floor() as i32).max(cell.0);
        let x1 = (xs.fold(f64::NEG_INFINITY, f64::max).ceil() as i32).min(cell.2 - 1);
        let y0 = (ys.clone().fold(f64::INFINITY, f64::min).floor() as i32).max(cell.1);
        let y1 = (ys.fold(f64::NEG_INFINITY, f64::max).ceil() as i32).min(cell.3 - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w0 = ((p[1][0] - px) * (p[2][1] - py) - (p[2][0] - px) * (p[1][1] - py)) / area;
                let w1 = ((p[2][0] - px) * (p[0][1] - py) - (p[0][0] - px) * (p[2][1] - py)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-6 || w1 < -1e-6 || w2 < -1e-6 {
                    continue;
                }
                let z = (w0 * p[0][2] + w1 * p[1][2] + w2 * p[2][2]) as f32;
                let i = y as usize * self.w + x as usize;
                if z < self.z[i] {
                    self.z[i] = z;
                    self.rgb[i * 3..i * 3 + 3].copy_from_slice(&c);
                }
            }
        }
    }

    fn text(&mut self, mut x: i32, y: i32, s: &str, c: [u8; 3]) {
        for ch in s.chars() {
            let g: [u8; 5] = match ch {
                '0' => [7, 5, 5, 5, 7],
                '1' => [2, 6, 2, 2, 7],
                '2' => [6, 1, 2, 4, 7],
                '3' => [6, 1, 2, 1, 6],
                '4' => [5, 5, 7, 1, 1],
                '5' => [7, 4, 6, 1, 6],
                '6' => [3, 4, 7, 5, 7],
                '7' => [7, 1, 2, 2, 2],
                '8' => [7, 5, 7, 5, 7],
                '9' => [7, 5, 7, 1, 6],
                '.' => [0, 0, 0, 0, 2],
                's' => [0, 3, 6, 1, 6],
                't' => [2, 7, 2, 2, 3],
                '=' => [0, 7, 0, 7, 0],
                _ => [0; 5],
            };
            for (r, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits >> (2 - col) & 1 == 1 {
                        for d in 0..4 {
                            self.px(x + col * 2 + d % 2, y + r as i32 * 2 + d / 2, c);
                        }
                    }
                }
            }
            x += 8;
        }
    }
}

/// Render `frames` evenly spaced moments of the animation into a PNG grid of `cell`-pixel squares.
/// `view_dir` is the direction the camera looks, in file coordinates.
pub fn contact_sheet(glb: &Glb, plan: &Plan, frames: usize, cell: usize, view_dir: V3) -> Result<Vec<u8>, String> {
    let frames = frames.clamp(1, 64);
    let cell = cell.clamp(64, 1024);
    let cols = frames.min(4);
    let rows = frames.div_ceil(cols);
    let (w, h) = (cols * cell, rows * cell);

    let mut prims: HashMap<usize, Vec<Prim>> = HashMap::new();
    for n in &plan.nodes {
        if let Some(m) = n.mesh {
            if let std::collections::hash_map::Entry::Vacant(e) = prims.entry(m) {
                e.insert(glb.mesh_prims(m)?);
            }
        }
    }
    if prims.values().all(|p| p.iter().all(|p| p.idx.is_empty())) {
        return Err("nothing to draw: the file has no triangles".into());
    }

    let fwd = norm(view_dir);
    let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
    let up = cross(right, fwd);
    let light = norm(add(add(scale(right, 0.4), scale(up, 0.8)), scale(fwd, -0.45)));
    let times: Vec<f64> = (0..frames)
        .map(|k| if frames == 1 { 0.0 } else { plan.duration * k as f64 / (frames - 1) as f64 })
        .collect();

    // Every frame's world-space triangles; frame them all with one camera so motion shows.
    let mut world_tris: Vec<Vec<([V3; 3], [f64; 4])>> = Vec::with_capacity(frames);
    let (mut umin, mut umax, mut vmin, mut vmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    let (mut dmin, mut dmax) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut total = 0usize;
    for &t in &times {
        let world = plan.world_at(t);
        let mut list = Vec::new();
        for (ni, n) in plan.nodes.iter().enumerate() {
            let Some(ps) = n.mesh.and_then(|m| prims.get(&m)) else { continue };
            for p in ps {
                let pts: Vec<V3> = p.pos.iter().map(|&v| m_point(&world[ni], v)).collect();
                for v in &pts {
                    let (u, vv, d) = (dot(*v, right), dot(*v, up), dot(*v, fwd));
                    umin = umin.min(u);
                    umax = umax.max(u);
                    vmin = vmin.min(vv);
                    vmax = vmax.max(vv);
                    dmin = dmin.min(d);
                    dmax = dmax.max(d);
                }
                for tri in &p.idx {
                    list.push(([pts[tri[0] as usize], pts[tri[1] as usize], pts[tri[2] as usize]], p.color));
                }
            }
        }
        total += list.len();
        if total > 20_000_000 {
            return Err("too many triangles to preview; use fewer frames".into());
        }
        world_tris.push(list);
    }
    let pad = 22.0;
    let s = ((cell as f64 - 12.0) / (umax - umin).max(1e-9)).min((cell as f64 - pad - 8.0) / (vmax - vmin).max(1e-9));
    let dspan = (dmax - dmin).max(1e-9);

    let mut fb = Fb { w, h, rgb: vec![0; w * h * 3], z: vec![f32::INFINITY; w * h] };
    for y in 0..h {
        let g = (247.0 - 14.0 * (y % cell) as f64 / cell as f64) as u8;
        for x in 0..w {
            fb.px(x as i32, y as i32, [g, g, g.saturating_add(3)]);
        }
    }
    for (k, tris) in world_tris.iter().enumerate() {
        let (cx0, cy0) = ((k % cols * cell) as i32, (k / cols * cell) as i32);
        let cellr = (cx0, cy0, cx0 + cell as i32, cy0 + cell as i32);
        let ox = cx0 as f64 + 0.5 * cell as f64 - 0.5 * (umin + umax) * s;
        let oy = cy0 as f64 + 0.5 * (cell as f64 + pad) + 0.5 * (vmin + vmax) * s;
        for (tri, col) in tris {
            let n = norm(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
            let lum = 0.35 + 0.65 * dot(n, light).abs();
            // glTF colours are linear; show them in sRGB.
            let c = [0, 1, 2].map(|i| ((col[i] * lum).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            let p = tri.map(|v| [ox + dot(v, right) * s, oy - dot(v, up) * s, (dot(v, fwd) - dmin) / dspan]);
            fb.tri(p, c, cellr);
        }
        fb.text(cx0 + 8, cy0 + 8, &format!("t={:.2}s", times[k]), [70, 82, 102]);
        // Thin separators between cells.
        for i in 0..cell as i32 {
            fb.px(cx0 + i, cy0, [205, 210, 218]);
            fb.px(cx0, cy0 + i, [205, 210, 218]);
        }
    }
    Ok(png(w, h, &fb.rgb))
}

fn png(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for row in rgb.chunks_exact(w * 3) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let data = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], body: &[u8]| {
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        let crc = crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &data);
    chunk(b"IEND", &[]);
    out
}

fn crc32(b: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}
