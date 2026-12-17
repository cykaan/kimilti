// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! CPU preview: the animation as a grid of frames in one PNG, so an agent can check its work.

use crate::anim::Plan;
use crate::glb::{Glb, Look, Prim};
use crate::image::{Image, Wrap};
use crate::math::*;
use std::collections::HashMap;
use std::sync::LazyLock;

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

    /// Triangle with depth test, clipped to the cell `(x0, y0, x1, y1)`.
    fn tri(&mut self, p: [Point; 3], paint: &Paint, cell: (i32, i32, i32, i32)) {
        let at = p.map(|v| v.at);
        let area = (at[1][0] - at[0][0]) * (at[2][1] - at[0][1])
            - (at[2][0] - at[0][0]) * (at[1][1] - at[0][1]);
        if area.abs() < 1e-9 {
            return;
        }
        let xs = at.iter().map(|v| v[0]);
        let ys = at.iter().map(|v| v[1]);
        let x0 = (xs.clone().fold(f64::INFINITY, f64::min).floor() as i32).max(cell.0);
        let x1 = (xs.fold(f64::NEG_INFINITY, f64::max).ceil() as i32).min(cell.2 - 1);
        let y0 = (ys.clone().fold(f64::INFINITY, f64::min).floor() as i32).max(cell.1);
        let y1 = (ys.fold(f64::NEG_INFINITY, f64::max).ceil() as i32).min(cell.3 - 1);
        // How much of the picture one pixel covers.
        let wide = {
            let [a, b, c] = p.map(|v| v.uv);
            let uv = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            (uv.abs() / area.abs() as f32).sqrt()
        };
        // Nearer points count for more between them, seen through a camera.
        let near = p.map(|v| v.near);
        // How much of each corner there is at a place: so much, and so much more a step across.
        let part = |b: [f64; 3], c: [f64; 3], y: f64| {
            let step = (b[1] - c[1]) / area;
            let here = ((b[0] - 0.5) * (c[1] - y) - (c[0] - 0.5) * (b[1] - y)) / area;
            (here, step)
        };
        for y in y0..=y1 {
            let py = y as f64 + 0.5;
            let (h0, s0) = part(at[1], at[2], py);
            let (h1, s1) = part(at[2], at[0], py);
            // Only as far across as all three are there.
            let (mut from, mut to) = (x0 as f64, x1 as f64);
            for (h, s) in [(h0, s0), (h1, s1), (1.0 - h0 - h1, -s0 - s1)] {
                let edge = (-1e-6 - h) / s;
                if s > 1e-12 {
                    from = from.max(edge.ceil());
                } else if s < -1e-12 {
                    to = to.min(edge.floor());
                } else if h < -1e-6 {
                    to = from - 1.0;
                }
            }
            for x in from as i32..=to as i32 {
                let (w0, w1) = (h0 + s0 * x as f64, h1 + s1 * x as f64);
                let w2 = 1.0 - w0 - w1;
                let z = (w0 * at[0][2] + w1 * at[1][2] + w2 * at[2][2]) as f32;
                let i = y as usize * self.w + x as usize;
                if z >= self.z[i] {
                    continue;
                }
                let w = [w0 * near[0], w1 * near[1], w2 * near[2]];
                let sum = w[0] + w[1] + w[2];
                let w = w.map(|w| (w / sum) as f32);
                let mix =
                    |f: &dyn Fn(&Point) -> f32| w[0] * f(&p[0]) + w[1] * f(&p[1]) + w[2] * f(&p[2]);
                let mut c: [f32; 4] = std::array::from_fn(|k| mix(&|v| v.colour[k]));
                if let Some((image, wrap)) = paint.image {
                    let t = image.at(mix(&|v| v.uv[0]), mix(&|v| v.uv[1]), wide, *wrap);
                    for (c, t) in c.iter_mut().zip(t).take(3) {
                        *c *= linear(t);
                    }
                    c[3] *= t[3] / 255.0;
                }
                if paint.cut.is_some_and(|cut| c[3] < cut) || paint.clear && c[3] < 0.02 {
                    continue;
                }
                let light = mix(&|v| v.light);
                let over = if paint.clear { c[3].min(1.0) } else { 1.0 };
                for (old, c) in self.rgb[i * 3..i * 3 + 3].iter_mut().zip(c) {
                    let new = shown(c * light);
                    *old = (new * over + *old as f32 * (1.0 - over) + 0.5) as u8;
                }
                if over > 0.5 {
                    self.z[i] = z;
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

/// Colour as light adds up, out of what a file says (0..255), near enough.
fn linear(c: f32) -> f32 {
    static TABLE: LazyLock<Vec<f32>> =
        LazyLock::new(|| (0..=256).map(|k| (k as f32 / 255.0).powf(2.2)).collect());
    let k = (c.max(0.0) as usize).min(255);
    TABLE[k] + (TABLE[k + 1] - TABLE[k]) * (c - k as f32)
}

/// And back, as a screen shows it (0..255).
fn shown(c: f32) -> f32 {
    const N: usize = 4096;
    static TABLE: LazyLock<Vec<f32>> = LazyLock::new(|| {
        (0..=N)
            .map(|k| (k as f32 / N as f32).powf(1.0 / 2.2) * 255.0)
            .collect()
    });
    TABLE[(c.clamp(0.0, 1.0) * N as f32 + 0.5) as usize]
}

/// A corner of a triangle on the screen.
#[derive(Clone, Copy)]
struct Point {
    /// Across and down in pixels, and how far back.
    at: [f64; 3],
    /// One over its distance from the camera (1 where that makes no difference).
    near: f64,
    uv: [f32; 2],
    colour: [f32; 4],
    light: f32,
}

/// A triangle, each corner with its place in the scene.
type Corners = [(V3, Point); 3];

/// What a surface is painted with.
struct Paint<'a> {
    image: Option<&'a (Image, [Wrap; 2])>,
    cut: Option<f32>,
    clear: bool,
}

/// A primitive as it is at some moment.
struct Posed<'a> {
    prim: &'a Prim,
    look: &'a Look,
    at: Vec<V3>,
    normal: Option<Vec<V3>>,
}

/// One of a mesh's shapes: which, and how far it takes each point of each primitive.
type Shape = (usize, Vec<Vec<V3>>);

/// The scene's meshes and a fixed camera direction, ready to draw any moment of the animation.
pub struct Stage<'a> {
    plan: &'a Plan,
    prims: HashMap<usize, Vec<(Prim, Look)>>,
    images: HashMap<usize, (Image, [Wrap; 2])>,
    /// Kinds of the pictures that could not be read.
    pub unread: Vec<&'static str>,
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
    pub fn new(glb: &Glb, plan: &'a Plan, view: &View) -> Result<Stage<'a>, String> {
        let mut prims: HashMap<usize, Vec<(Prim, Look)>> = HashMap::new();
        for n in &plan.nodes {
            if let Some(m) = n.mesh {
                if let std::collections::hash_map::Entry::Vacant(e) = prims.entry(m) {
                    let looks = glb.looks(m)?;
                    e.insert(glb.mesh_prims(m)?.into_iter().zip(looks).collect());
                }
            }
        }
        if prims.values().all(|p| p.iter().all(|p| p.0.idx.is_empty())) {
            return Err("nothing to draw: the file has no triangles".into());
        }
        let tri_count: usize = plan
            .nodes
            .iter()
            .filter_map(|n| n.mesh.and_then(|m| prims.get(&m)))
            .map(|ps| ps.iter().map(|p| p.0.idx.len()).sum::<usize>())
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
        let (mut images, mut unread) = (HashMap::new(), Vec::new());
        let mut wanted: Vec<usize> = prims
            .values()
            .flatten()
            .filter_map(|p| p.1.picture)
            .collect();
        wanted.sort_unstable();
        wanted.dedup();
        for i in wanted {
            let read = glb.picture(i).ok_or("not in the file");
            match read.and_then(|(b, wrap)| Ok((Image::read(b)?, wrap))) {
                Ok(p) => {
                    images.insert(i, p);
                }
                Err(kind) => unread.push(kind),
            }
        }
        Ok(Stage {
            plan,
            prims,
            images,
            unread,
            right,
            up,
            fwd,
            light,
            cam,
            skins,
            shapes,
        })
    }

    /// Every surface where it is at `t`.
    fn posed(&self, t: f64) -> Vec<Posed<'_>> {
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
            for (pi, (p, look)) in ps.iter().enumerate() {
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
                // Which way they face: turned with them, and against what stretches them.
                let turned = |m: &M4, n: V3| norm(m_dir(m, n));
                let normal = look.normal.as_ref().map(|all| match (&joint_m, &p.skin) {
                    (Some(jm), Some(sk)) => {
                        let one = |(&n, (j, w)): (&V3, &([u16; 4], [f32; 4]))| {
                            let most = (0..4).filter(|&k| w[k] > 0.0);
                            let sum = most.filter_map(|k| {
                                Some(scale(turned(jm.get(j[k] as usize)?, n), w[k] as f64))
                            });
                            sum.fold([0.0; 3], add)
                        };
                        all.iter().zip(sk).map(one).collect()
                    }
                    _ => {
                        let back = m_inverse(&world[ni]).unwrap_or(M_ID);
                        // The inverse, read along its columns.
                        let one = |n: &V3| {
                            norm([0, 1, 2].map(|c| {
                                let row = [back[4 * c], back[4 * c + 1], back[4 * c + 2]];
                                dot(row, *n)
                            }))
                        };
                        all.iter().map(one).collect()
                    }
                });
                list.push(Posed {
                    prim: p,
                    look,
                    at: pts,
                    normal,
                });
            }
        }
        list
    }

    /// Draws every surface, `see` putting a point on the screen (none for one behind a camera),
    /// what is see-through last and from the back. `eye`: from a point to whoever looks.
    fn paint(
        &self,
        fb: &mut Fb,
        t: f64,
        light: V3,
        eye: &dyn Fn(V3) -> V3,
        put: &dyn Fn(&mut Fb, Corners, &Paint),
    ) {
        let all = self.posed(t);
        let corners = |s: &Posed, tri: &[u32; 3]| -> Corners {
            let at = tri.map(|i| s.at[i as usize]);
            let face = norm(cross(sub(at[1], at[0]), sub(at[2], at[0])));
            // Seen from behind, it is lit from behind.
            let seen = if dot(face, eye(at[0])) < 0.0 {
                -1.0
            } else {
                1.0
            };
            let face = scale(face, seen);
            std::array::from_fn(|k| {
                let i = tri[k] as usize;
                let n = match &s.normal {
                    Some(all) if len(all[i]) > 0.5 => {
                        let n = all[i];
                        scale(n, if dot(n, face) < 0.0 { -1.0 } else { 1.0 })
                    }
                    _ => face,
                };
                let d = dot(n, light);
                let base = s.prim.color.map(|c| c as f32);
                let own = s.look.colour.as_ref().map_or([1.0; 4], |c| c[i]);
                let point = Point {
                    at: [0.0; 3],
                    near: 1.0,
                    uv: s.look.uv.get(i).copied().unwrap_or_default(),
                    colour: std::array::from_fn(|k| base[k] * own[k]),
                    light: (0.42 + 0.63 * d.max(0.0) + 0.25 * (-d).max(0.0)) as f32,
                };
                (at[k], point)
            })
        };
        let paint = |s: &Posed| Paint {
            image: s.look.picture.and_then(|i| self.images.get(&i)),
            cut: s.look.cut,
            clear: s.look.clear,
        };
        for s in all.iter().filter(|s| !s.look.clear) {
            let with = paint(s);
            for tri in &s.prim.idx {
                put(fb, corners(s, tri), &with);
            }
        }
        let mut clear: Vec<(f64, Corners, usize)> = Vec::new();
        for (k, s) in all.iter().enumerate().filter(|s| s.1.look.clear) {
            for tri in &s.prim.idx {
                let c = corners(s, tri);
                clear.push((c.iter().map(|p| len(eye(p.0))).sum(), c, k));
            }
        }
        clear.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, c, k) in clear {
            put(fb, c, &paint(&all[k]));
        }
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
            for s in self.posed(t) {
                for &i in s.prim.idx.iter().flatten() {
                    let v = s.at[i as usize];
                    grow(&mut b.u, dot(v, self.right));
                    grow(&mut b.v, dot(v, self.up));
                    grow(&mut b.d, dot(v, self.fwd));
                }
            }
        }
        b
    }

    /// Draw the moment `t` into the square `cell` of `fb`, with a time label. Drawn at twice the
    /// size first, so edges come out smooth.
    fn draw(&self, fb: &mut Fb, t: f64, b: Bounds, x0: i32, y0: i32, cell: usize) {
        let big = 2 * cell;
        let mut two = Fb {
            w: big,
            h: big,
            rgb: Vec::with_capacity(big * big * 3),
            z: vec![f32::INFINITY; big * big],
        };
        for y in 0..big {
            let g = (247.0 - 14.0 * (y / 2) as f64 / cell as f64) as u8;
            for _ in 0..big {
                two.rgb.extend_from_slice(&[g, g, g.saturating_add(3)]);
            }
        }
        match self.cam {
            Some(cam) => self.draw_through_camera(&mut two, t, cam, big),
            None => self.draw_from_afar(&mut two, t, b, big),
        }
        for y in 0..cell {
            for x in 0..cell {
                let c = [0, 1, 2].map(|k| {
                    let at = |dx: usize, dy: usize| {
                        two.rgb[((2 * y + dy) * big + 2 * x + dx) * 3 + k] as u32
                    };
                    ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8
                });
                fb.px(x0 + x as i32, y0 + y as i32, c);
            }
        }
        fb.text(x0 + 8, y0 + 8, &format!("t={t:.2}s"), [70, 82, 102]);
    }

    fn draw_from_afar(&self, fb: &mut Fb, t: f64, b: Bounds, size: usize) {
        let (size, pad) = (size as f64, 44.0);
        let s = ((size - 24.0) / (b.u.1 - b.u.0).max(1e-9))
            .min((size - pad - 16.0) / (b.v.1 - b.v.0).max(1e-9));
        let dspan = (b.d.1 - b.d.0).max(1e-9);
        let ox = 0.5 * size - 0.5 * (b.u.0 + b.u.1) * s;
        let oy = 0.5 * (size + pad) + 0.5 * (b.v.0 + b.v.1) * s;
        let cell = (0, 0, size as i32, size as i32);
        // Far away, whoever looks is the same way from everywhere; further back is further off.
        let eye = |v: V3| scale(self.fwd, -1e3 * dspan + (b.d.0 - dot(v, self.fwd)));
        self.paint(fb, t, self.light, &eye, &|fb, p, paint| {
            let p = p.map(|(v, p)| Point {
                at: [
                    ox + dot(v, self.right) * s,
                    oy - dot(v, self.up) * s,
                    (dot(v, self.fwd) - b.d.0) / dspan,
                ],
                ..p
            });
            fb.tri(p, paint, cell);
        });
    }

    /// Perspective view from a camera node (as `cam`) at time `t`; triangles are clipped at the
    /// near plane.
    fn draw_through_camera(
        &self,
        fb: &mut Fb,
        t: f64,
        (ci, tan_half, near): (usize, f64, f64),
        size: usize,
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
        let half = 0.5 * size as f64;
        let f = half / tan_half;
        let cell = (0, 0, size as i32, size as i32);
        let eye_of = |v: V3| sub(eye, v);
        self.paint(fb, t, light, &eye_of, &|fb, p, paint| {
            // Camera space: x right, y up, z = distance in front of the camera.
            let cs = p.map(|(v, p)| {
                let d = sub(v, eye);
                ([dot(d, right), dot(d, up), -dot(d, back)], p)
            });
            let mut poly: Vec<(V3, Point)> = Vec::with_capacity(4);
            for i in 0..3 {
                let (a, b) = (cs[i], cs[(i + 1) % 3]);
                if a.0[2] >= near {
                    poly.push(a);
                }
                if (a.0[2] >= near) != (b.0[2] >= near) {
                    let x = (near - a.0[2]) / (b.0[2] - a.0[2]);
                    let mix = |p: f32, q: f32| p + (q - p) * x as f32;
                    let between = Point {
                        uv: std::array::from_fn(|k| mix(a.1.uv[k], b.1.uv[k])),
                        colour: std::array::from_fn(|k| mix(a.1.colour[k], b.1.colour[k])),
                        light: mix(a.1.light, b.1.light),
                        ..a.1
                    };
                    poly.push((lerp(a.0, b.0, x), between));
                }
            }
            if poly.len() < 3 {
                return;
            }
            let proj: Vec<Point> = poly
                .iter()
                .map(|(v, p)| Point {
                    at: [
                        half + v[0] / v[2] * f,
                        half - v[1] / v[2] * f,
                        1.0 - near / v[2],
                    ],
                    near: 1.0 / v[2],
                    ..*p
                })
                .collect();
            for k in 1..proj.len() - 1 {
                fb.tri([proj[0], proj[k], proj[k + 1]], paint, cell);
            }
        });
    }
}

/// Render `frames` evenly spaced moments of the animation into a PNG grid of `cell`-pixel squares.
pub fn contact_sheet(stage: &Stage, frames: usize, cell: usize) -> Vec<u8> {
    let plan = stage.plan;
    let frames = frames.clamp(1, 64);
    let cell = cell.clamp(64, 1024);
    let cols = frames.min(4);
    let rows = frames.div_ceil(cols);
    let (w, h) = (cols * cell, rows * cell);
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
        z: Vec::new(),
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
    png(w, h, &fb.rgb)
}

/// The animation as a looping GIF: `fps` frames per second, `size` pixels square.
pub fn animated_gif(stage: &Stage, fps: f64, size: usize) -> Vec<u8> {
    let plan = stage.plan;
    let fps = fps.clamp(1.0, 50.0);
    let size = size.clamp(64, 1024);
    // GIF delays are whole hundredths of a second: pick the delay, then the frame count that
    // keeps the loop as long as the animation.
    let delay_cs = (100.0 / fps).round().max(2.0);
    let n = ((plan.duration * 100.0 / delay_cs).round() as usize).clamp(1, 600);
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
    let mut fb = Fb {
        w: size,
        h: size,
        rgb: vec![0; size * size * 3],
        z: Vec::new(),
    };
    // Its colours are those of a few moments all through it.
    let mut colours = crate::gif::Colours::default();
    let few = n.min(12);
    for k in 0..few {
        stage.draw(&mut fb, times[k * n / few], b, 0, 0, size);
        colours.add(&fb.rgb);
    }
    let mut gif = crate::gif::Gif::new(size, size, delay_cs as u16, colours.pick());
    for &t in &times {
        stage.draw(&mut fb, t, b, 0, 0, size);
        gif.frame(&fb.rgb);
    }
    gif.finish()
}

pub fn png(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
    png_of(w, h, 3, rgb)
}

/// The same, with `parts` numbers a pixel: 3, or 4 with how clear it is.
pub fn png_of(w: usize, h: usize, parts: usize, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * parts + 1) * h);
    for row in rgb.chunks_exact(w * parts) {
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
    ihdr.extend_from_slice(&[8, if parts == 4 { 6 } else { 2 }, 0, 0, 0]);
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
