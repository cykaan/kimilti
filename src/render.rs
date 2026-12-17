// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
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
        let area =
            (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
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

type Tri = ([V3; 3], [f64; 4]);

/// One of a mesh's shapes: which, and how far it takes each point of each primitive.
type Shape = (usize, Vec<Vec<V3>>);

/// The scene's meshes and a fixed camera direction, ready to draw any moment of the animation.
struct Stage<'a> {
    plan: &'a Plan,
    prims: HashMap<usize, Vec<Prim>>,
    right: V3,
    up: V3,
    fwd: V3,
    light: V3,
    /// Looking through a camera node: (node, tan(vertical fov / 2), near plane).
    cam: Option<(usize, f64, f64)>,
    /// Skinned nodes: joint nodes and inverse bind matrices.
    skins: HashMap<usize, (Vec<usize>, Vec<M4>)>,
    /// Nodes whose mesh changes shape: each shape that is of use, with where it takes the points.
    shapes: HashMap<usize, Vec<Shape>>,
}

/// Where the preview looks from.
#[derive(Debug, Clone, PartialEq)]
pub enum View {
    /// Fixed iso view framing the whole motion (camera looks along this direction).
    Iso(V3),
    /// Through a camera node of the file (as it moves), by node name.
    Camera(String),
}

/// Screen-space extent shared by every frame, so motion shows instead of being re-framed away.
#[derive(Clone, Copy)]
struct Bounds {
    u: (f64, f64),
    v: (f64, f64),
    d: (f64, f64),
}

impl<'a> Stage<'a> {
    fn new(glb: &Glb, plan: &'a Plan, view: &View) -> Result<Stage<'a>, String> {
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
        let tri_count: usize = plan
            .nodes
            .iter()
            .filter_map(|n| n.mesh.and_then(|m| prims.get(&m)))
            .map(|ps| ps.iter().map(|p| p.idx.len()).sum::<usize>())
            .sum();
        if tri_count > 2_000_000 {
            return Err(format!("{tri_count} triangles is too many to preview"));
        }
        let (view_dir, cam) = match view {
            View::Iso(d) => (*d, None),
            View::Camera(name) => {
                let ci = plan
                    .nodes
                    .iter()
                    .position(|n| &n.name == name)
                    .ok_or_else(|| {
                        let cams: Vec<&str> = plan
                            .nodes
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| glb.json["nodes"][*i].get("camera").is_some())
                            .map(|(_, n)| n.name.as_str())
                            .collect();
                        format!(
                            "no camera named '{name}' (cameras: {})",
                            if cams.is_empty() {
                                "none".to_string()
                            } else {
                                cams.join(", ")
                            }
                        )
                    })?;
                let persp = glb.json["nodes"][ci]["camera"]
                    .as_u64()
                    .and_then(|c| glb.json["cameras"].get(c as usize))
                    .map(|c| c["perspective"].clone());
                let yfov = persp
                    .as_ref()
                    .and_then(|p| p["yfov"].as_f64())
                    .filter(|f| *f > 0.01 && *f < 3.1)
                    .unwrap_or(0.8);
                let near = persp
                    .as_ref()
                    .and_then(|p| p["znear"].as_f64())
                    .filter(|z| *z > 0.0)
                    .unwrap_or(0.05);
                ([0.0, 0.0, -1.0], Some((ci, (0.5 * yfov).tan(), near)))
            }
        };
        let fwd = norm(view_dir);
        let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
        let up = cross(right, fwd);
        let light = norm(add(
            add(scale(right, 0.4), scale(up, 0.8)),
            scale(fwd, -0.45),
        ));
        let mut skins = HashMap::new();
        for ni in 0..plan.nodes.len() {
            if let Some(sk) = glb.skin_of(ni)? {
                skins.insert(ni, sk);
            }
        }
        let mut shapes = HashMap::new();
        for (ni, used) in plan.shaped() {
            let mesh = plan.nodes[ni].mesh.expect("has shapes");
            let all = used.into_iter().map(|k| Ok((k, glb.morph(mesh, k)?)));
            shapes.insert(ni, all.collect::<Result<Vec<_>, String>>()?);
        }
        Ok(Stage {
            plan,
            prims,
            right,
            up,
            fwd,
            light,
            cam,
            skins,
            shapes,
        })
    }

    fn tris_at(&self, t: f64) -> Vec<Tri> {
        let world = self.plan.world_at(t);
        let mut list = Vec::new();
        for (ni, n) in self.plan.nodes.iter().enumerate() {
            let Some(ps) = n.mesh.and_then(|m| self.prims.get(&m)) else {
                continue;
            };
            // A skinned mesh follows its joints: each vertex is the weighted sum of where its
            // joints carry it (the node's own transform is not used, as glTF specifies).
            let joint_m: Option<Vec<M4>> = self.skins.get(&ni).map(|(joints, ibm)| {
                joints
                    .iter()
                    .zip(ibm)
                    .map(|(&j, b)| m_mul(&world[j], b))
                    .collect()
            });
            let shapes = self.shapes.get(&ni).zip(self.plan.weights_at(ni, t));
            for (pi, p) in ps.iter().enumerate() {
                let moved = shapes.as_ref().map(|(all, weights)| {
                    let mut pos = p.pos.clone();
                    for (k, by) in all.iter() {
                        let w = weights[*k];
                        if w > 0.0 {
                            for (v, d) in pos.iter_mut().zip(&by[pi]) {
                                *v = add(*v, scale(*d, w));
                            }
                        }
                    }
                    pos
                });
                let pos = moved.as_ref().unwrap_or(&p.pos);
                let pts: Vec<V3> = match (&joint_m, &p.skin) {
                    (Some(jm), Some(sk)) => pos
                        .iter()
                        .zip(sk)
                        .map(|(&v, (j, w))| {
                            let mut o = [0.0; 3];
                            for k in 0..4 {
                                if w[k] > 0.0 {
                                    if let Some(m) = jm.get(j[k] as usize) {
                                        o = add(o, scale(m_point(m, v), w[k] as f64));
                                    }
                                }
                            }
                            o
                        })
                        .collect(),
                    _ => pos.iter().map(|&v| m_point(&world[ni], v)).collect(),
                };
                for tri in &p.idx {
                    list.push((
                        [
                            pts[tri[0] as usize],
                            pts[tri[1] as usize],
                            pts[tri[2] as usize],
                        ],
                        p.color,
                    ));
                }
            }
        }
        list
    }

    fn bounds(&self, times: &[f64]) -> Bounds {
        let times = if self.cam.is_some() { &[][..] } else { times };
        let mut b = Bounds {
            u: (f64::INFINITY, f64::NEG_INFINITY),
            v: (f64::INFINITY, f64::NEG_INFINITY),
            d: (f64::INFINITY, f64::NEG_INFINITY),
        };
        let grow = |r: &mut (f64, f64), x: f64| {
            r.0 = r.0.min(x);
            r.1 = r.1.max(x);
        };
        for &t in times {
            for (tri, _) in self.tris_at(t) {
                for v in tri {
                    grow(&mut b.u, dot(v, self.right));
                    grow(&mut b.v, dot(v, self.up));
                    grow(&mut b.d, dot(v, self.fwd));
                }
            }
        }
        b
    }

    /// Draw the moment `t` into the square `cell` of `fb`, with a time label.
    fn draw(&self, fb: &mut Fb, t: f64, b: Bounds, x0: i32, y0: i32, cell: usize) {
        let pad = 22.0;
        let s = ((cell as f64 - 12.0) / (b.u.1 - b.u.0).max(1e-9))
            .min((cell as f64 - pad - 8.0) / (b.v.1 - b.v.0).max(1e-9));
        let dspan = (b.d.1 - b.d.0).max(1e-9);
        let rect = (x0, y0, x0 + cell as i32, y0 + cell as i32);
        for y in 0..cell {
            let g = (247.0 - 14.0 * y as f64 / cell as f64) as u8;
            for x in 0..cell {
                fb.px(x0 + x as i32, y0 + y as i32, [g, g, g.saturating_add(3)]);
                fb.z[(y0 as usize + y) * fb.w + x0 as usize + x] = f32::INFINITY;
            }
        }
        if let Some((ci, tan_half, near)) = self.cam {
            self.draw_through_camera(fb, t, ci, tan_half, near, rect, cell);
            fb.text(x0 + 8, y0 + 8, &format!("t={t:.2}s"), [70, 82, 102]);
            return;
        }
        let ox = x0 as f64 + 0.5 * cell as f64 - 0.5 * (b.u.0 + b.u.1) * s;
        let oy = y0 as f64 + 0.5 * (cell as f64 + pad) + 0.5 * (b.v.0 + b.v.1) * s;
        for (tri, col) in self.tris_at(t) {
            let n = norm(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
            let lum = 0.35 + 0.65 * dot(n, self.light).abs();
            // glTF colours are linear; show them in sRGB.
            let c =
                [0, 1, 2].map(|i| ((col[i] * lum).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            let p = tri.map(|v| {
                [
                    ox + dot(v, self.right) * s,
                    oy - dot(v, self.up) * s,
                    (dot(v, self.fwd) - b.d.0) / dspan,
                ]
            });
            fb.tri(p, c, rect);
        }
        fb.text(x0 + 8, y0 + 8, &format!("t={t:.2}s"), [70, 82, 102]);
    }

    /// Perspective view from camera node `ci` at time `t`; triangles are clipped at the near plane.
    #[allow(clippy::too_many_arguments)]
    fn draw_through_camera(
        &self,
        fb: &mut Fb,
        t: f64,
        ci: usize,
        tan_half: f64,
        near: f64,
        rect: (i32, i32, i32, i32),
        cell: usize,
    ) {
        let world = self.plan.world_at(t);
        let m = &world[ci];
        let eye = m_point(m, [0.0; 3]);
        let right = norm(m_dir(m, [1.0, 0.0, 0.0]));
        let up = norm(m_dir(m, [0.0, 1.0, 0.0]));
        let back = norm(m_dir(m, [0.0, 0.0, 1.0]));
        let light = norm(add(
            add(scale(right, 0.4), scale(up, 0.8)),
            scale(back, 0.45),
        ));
        let f = 0.5 * cell as f64 / tan_half;
        let (cx, cy) = (
            rect.0 as f64 + 0.5 * cell as f64,
            rect.1 as f64 + 0.5 * cell as f64,
        );
        for (tri, col) in self.tris_at(t) {
            let n = norm(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
            let lum = 0.35 + 0.65 * dot(n, light).abs();
            let c =
                [0, 1, 2].map(|i| ((col[i] * lum).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            // Camera space: x right, y up, z = distance in front of the camera.
            let cs: Vec<V3> = tri
                .iter()
                .map(|&v| {
                    let d = sub(v, eye);
                    [dot(d, right), dot(d, up), -dot(d, back)]
                })
                .collect();
            let mut poly: Vec<V3> = Vec::with_capacity(4);
            for i in 0..3 {
                let (a, b) = (cs[i], cs[(i + 1) % 3]);
                if a[2] >= near {
                    poly.push(a);
                }
                if (a[2] >= near) != (b[2] >= near) {
                    poly.push(lerp(a, b, (near - a[2]) / (b[2] - a[2])));
                }
            }
            if poly.len() < 3 {
                continue;
            }
            let proj: Vec<[f64; 3]> = poly
                .iter()
                .map(|p| {
                    [
                        cx + p[0] / p[2] * f,
                        cy - p[1] / p[2] * f,
                        1.0 - near / p[2],
                    ]
                })
                .collect();
            for k in 1..proj.len() - 1 {
                fb.tri([proj[0], proj[k], proj[k + 1]], c, rect);
            }
        }
    }
}

/// Render `frames` evenly spaced moments of the animation into a PNG grid of `cell`-pixel squares.
pub fn contact_sheet(
    glb: &Glb,
    plan: &Plan,
    frames: usize,
    cell: usize,
    view: &View,
) -> Result<Vec<u8>, String> {
    let frames = frames.clamp(1, 64);
    let cell = cell.clamp(64, 1024);
    let cols = frames.min(4);
    let rows = frames.div_ceil(cols);
    let (w, h) = (cols * cell, rows * cell);
    let stage = Stage::new(glb, plan, view)?;
    let times: Vec<f64> = (0..frames)
        .map(|k| {
            if frames == 1 {
                0.0
            } else {
                plan.duration * k as f64 / (frames - 1) as f64
            }
        })
        .collect();
    let b = stage.bounds(&times);
    let mut fb = Fb {
        w,
        h,
        rgb: vec![240; w * h * 3],
        z: vec![f32::INFINITY; w * h],
    };
    for (k, &t) in times.iter().enumerate() {
        let (x0, y0) = ((k % cols * cell) as i32, (k / cols * cell) as i32);
        stage.draw(&mut fb, t, b, x0, y0, cell);
        // Thin separators between cells.
        for i in 0..cell as i32 {
            fb.px(x0 + i, y0, [205, 210, 218]);
            fb.px(x0, y0 + i, [205, 210, 218]);
        }
    }
    Ok(png(w, h, &fb.rgb))
}

/// The animation as a looping GIF: `fps` frames per second, `size` pixels square.
pub fn animated_gif(
    glb: &Glb,
    plan: &Plan,
    fps: f64,
    size: usize,
    view: &View,
) -> Result<Vec<u8>, String> {
    let fps = fps.clamp(1.0, 50.0);
    let size = size.clamp(64, 1024);
    // GIF delays are whole hundredths of a second: pick the delay, then the frame count that
    // keeps the loop as long as the animation.
    let delay_cs = (100.0 / fps).round().max(2.0);
    let n = ((plan.duration * 100.0 / delay_cs).round() as usize).clamp(1, 600);
    let stage = Stage::new(glb, plan, view)?;
    let times: Vec<f64> = (0..n)
        .map(|k| plan.duration * k as f64 / n as f64)
        .collect();
    // Frame on a sample of moments (every frame up to 120, else evenly spread).
    let sample: Vec<f64> = if n <= 120 {
        times.clone()
    } else {
        (0..120).map(|k| times[k * n / 120]).collect()
    };
    let b = stage.bounds(&sample);
    let mut gif = crate::gif::Gif::new(size, size, delay_cs as u16);
    let mut fb = Fb {
        w: size,
        h: size,
        rgb: vec![0; size * size * 3],
        z: vec![f32::INFINITY; size * size],
    };
    for &t in &times {
        stage.draw(&mut fb, t, b, 0, 0, size);
        gif.frame(&fb.rgb);
    }
    Ok(gif.finish())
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
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}
