// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A gun does not go through walls: coming too near to one it is drawn in to the chest, a little
//! before it would touch, and goes up again where there is room. One that is dropped comes to lie
//! beside what stands there.

use super::*;

/// How long it takes to draw it in or raise it, in seconds.
const SOON: f64 = 0.3;

/// Steps from aimed to drawn in that are tried.
const STEPS: usize = 10;

type Tri = [V3; 3];

/// Where each node is, as its parent sees it.
type Local = Vec<(V3, Q, V3)>;

/// A thing of the scene that is in the way: its surface in its own frame, a few neighbours at a
/// time with the box around them.
struct Solid {
    node: usize,
    tris: Vec<Few>,
    lo: V3,
    hi: V3,
}

/// Some triangles and the box around them.
type Few = (V3, V3, Vec<Tri>);

/// How many triangles go together.
const MANY: usize = 32;

/// What stands around, for one figure.
#[derive(Default)]
pub(super) struct Walls {
    solids: Vec<Solid>,
    /// Their places at each moment worked on.
    places: Vec<(usize, M4)>,
}

fn bounds(all: impl Iterator<Item = V3>) -> (V3, V3) {
    all.fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| {
        (
            std::array::from_fn(|k| lo[k].min(p[k])),
            std::array::from_fn(|k| hi[k].max(p[k])),
        )
    })
}

/// Whether the way from `a` to `b` goes through a triangle.
fn crosses(a: V3, b: V3, t: &Tri) -> bool {
    let (way, e1, e2) = (sub(b, a), sub(t[1], t[0]), sub(t[2], t[0]));
    let p = cross(way, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-14 {
        return false;
    }
    let s = sub(a, t[0]);
    let u = dot(s, p) / det;
    let q = cross(s, e1);
    let v = dot(way, q) / det;
    let at = dot(e2, q) / det;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&at)
}

impl Walls {
    /// Everything with a surface but the figures, what they hold, and the floor under this one.
    pub fn around(glb: &Glb, nodes: &[Node], mine: &dyn Fn(usize) -> bool, floor: f64) -> Walls {
        let world: Vec<M4> =
            super::super::borrow::worlds(nodes, &|i| m_trs(nodes[i].t, nodes[i].r, nodes[i].s));
        let mut solids = Vec::new();
        for (i, n) in nodes.iter().enumerate().filter(|(i, _)| !mine(*i)) {
            if glb.json["nodes"][i].get("skin").is_some() {
                continue;
            }
            let Some(prims) = n.mesh.and_then(|m| glb.mesh_prims(m).ok()) else {
                continue;
            };
            let mut tris = Vec::new();
            for p in &prims {
                let at = |k: u32| p.pos.get(k as usize).copied();
                tris.extend(
                    p.idx
                        .iter()
                        .filter_map(|c| Some([at(c[0])?, at(c[1])?, at(c[2])?])),
                );
            }
            let top = tris.iter().flatten().map(|v| m_point(&world[i], *v)[1]);
            if tris.is_empty() || top.fold(f64::MIN, f64::max) < floor {
                continue;
            }
            let (lo, hi) = bounds(tris.iter().flatten().copied());
            let few = tris.chunks(MANY).map(|c| {
                let (lo, hi) = bounds(c.iter().flatten().copied());
                (lo, hi, c.to_vec())
            });
            let tris = few.collect();
            solids.push(Solid {
                node: i,
                tris,
                lo,
                hi,
            });
        }
        Walls {
            solids,
            places: Vec::new(),
        }
    }

    pub fn none(&self) -> bool {
        self.solids.is_empty()
    }

    /// Where everything is now.
    pub fn now(&mut self, world: &[M4]) {
        self.places = self
            .solids
            .iter()
            .map(|s| (s.node, m_inverse(&world[s.node]).unwrap_or(M_ID)))
            .collect();
    }

    /// Whether something is between two points.
    pub fn between(&self, a: V3, b: V3) -> bool {
        self.solids.iter().zip(&self.places).any(|(s, (_, back))| {
            let (a, b) = (m_point(back, a), m_point(back, b));
            let near = |lo: &V3, hi: &V3| {
                (0..3).all(|k| a[k].max(b[k]) >= lo[k] && a[k].min(b[k]) <= hi[k])
            };
            near(&s.lo, &s.hi)
                && s.tris
                    .iter()
                    .any(|(lo, hi, few)| near(lo, hi) && few.iter().any(|t| crosses(a, b, t)))
        })
    }
}

impl Carried {
    /// Whether it touches nothing at this moment, drawn in as far as `near` (0..1).
    fn fits(
        &self,
        walls: &Walls,
        m: &Measured,
        (mid, faces): (V3, Q),
        (long, t): (f64, f64),
        (world, near): (&[M4], f64),
    ) -> bool {
        let Some(gun) = self.things.first() else {
            return true;
        };
        let aim = aim(self, m, (mid, faces), (long, t), world, near);
        let Some(put) = aim.things.first() else {
            return true;
        };
        let now = m_mul(&put.place, &m_inverse(&gun.rest).unwrap_or(M_ID));
        let grip = m_point(&now, gun.grip);
        let way = norm(m_dir(&now, gun.way));
        let up = scale(norm(m_dir(&now, gun.up)), 0.7 * gun.wide);
        // A little further than it goes, and from the body on: not from behind a thin wall.
        let tip = add(grip, scale(way, gun.ahead + 0.04 * long));
        // The barrel lies above the hand.
        let end = m_point(&now, gun.end);
        let end = add(end, scale(q_rot(faces, m.front), 0.05 * long));
        let rear = sub(end, scale(way, 0.8 * gun.ahead));
        !walls.between(mid, grip)
            && !walls.between(rear, add(end, scale(way, 0.04 * long)))
            && !walls.between(grip, tip)
            && !walls.between(sub(grip, up), sub(tip, up))
    }

    /// Works out for the whole clip how far it is drawn in, and has it begin soon enough.
    pub(super) fn keep_clear(
        &mut self,
        walls: &mut Walls,
        m: &Measured,
        (nodes, local): (&[Node], &[Local]),
        (times, round): (&[f64], bool),
        faces: &[f64],
    ) {
        self.near = Vec::new();
        let at_door = self.lone.iter().any(|l| l.1 > 0.0);
        // A blade may touch what it likes, but not the door it is taken through.
        if self.kind > 3
            || self.kind > 1 && !at_door
            || self.through
            || self.worn_only
            || walls.none()
        {
            return;
        }
        let step = |k: usize| k as f64 / STEPS as f64;
        let whole = self.long;
        let far = |a: f64, b: f64| {
            let d = (a - b).abs();
            if round {
                d.min(whole - d)
            } else {
                d
            }
        };
        let mut need = vec![0.0f64; times.len()];
        // Once for where it aims, then for the ways between that and drawn in.
        let mut first: Vec<f64> = Vec::new();
        for pass in 0..4 {
            let mut more = false;
            for (k, &t) in times.iter().enumerate() {
                let held = self.weight(t) > 0.0 && self.state(t).held;
                let apart = pass > 0 && first.iter().all(|s| far(*s, t) > 0.6 * SOON);
                if !held || apart || self.dies.is_some_and(|d| t > d.from) {
                    continue;
                }
                let world = worlds(nodes, &local[k]);
                walls.now(&world);
                let (mid, long) = shoulders(m, &world);
                let at = (mid, yaw(faces[k]));
                let fits = |x: f64| self.fits(walls, m, at, (long, t), (&world, x));
                let now = self.drawn_in(t);
                if fits(now) {
                    continue;
                }
                // At a door it comes closer still.
                let most = if at_door { 2 * STEPS } else { STEPS };
                let least = (1..=most).rev().take_while(|k| fits(step(*k))).last();
                let least = step(least.unwrap_or(most));
                if least > need[k] {
                    (need[k], more) = (least, true);
                }
            }
            if !more {
                break;
            }
            let all: Vec<(f64, f64)> = times.iter().copied().zip(need.iter().copied()).collect();
            let all: Vec<(f64, f64)> = all.into_iter().filter(|n| n.1 > 0.0).collect();
            if pass == 0 {
                first = all.iter().map(|n| n.0).collect();
            }
            let drawn = |t: f64| {
                let each = all.iter().map(|(s, n)| n * ease(1.0 - far(*s, t) / SOON));
                each.fold(0.0, f64::max)
            };
            self.near = times.iter().map(|&t| (t, drawn(t))).collect();
        }
    }

    /// How far it is drawn in at `t`, for something in its way.
    pub(super) fn drawn_in(&self, t: f64) -> f64 {
        at(&self.near, t).max(at(&self.lone, t))
    }
}

/// Between the values told for some moments; 0 when there are none.
pub(super) fn at(all: &[(f64, f64)], t: f64) -> f64 {
    let k = all.partition_point(|n| n.0 <= t);
    match (k.checked_sub(1).map(|i| all[i]), all.get(k)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0).max(1e-9),
        (Some(a), None) => a.1,
        (None, Some(b)) => b.1,
        _ => 0.0,
    }
}

/// The spot beside `to` where something that long has room to lie, nearest to it: how far to move
/// it and how far to turn it round.
pub(super) fn room(walls: &Walls, corners: &[V3], to: V3, back: V3) -> (V3, f64) {
    let free = |off: V3, turn: f64| {
        let q = yaw(turn);
        let at = |c: &V3| add(add(to, off), q_rot(q, *c));
        let n = corners.len();
        // From the middle to each corner, and all the edges there are between them.
        (0..n).all(|i| {
            let a = at(&corners[i]);
            !walls.between(add(to, off), a)
                && !walls.between(back, add(to, off))
                && (i + 1..n).all(|j| !walls.between(a, at(&corners[j])))
        })
    };
    let home = sub(back, to);
    let home = [home[0], 0.0, home[2]];
    for k in 0..=8 {
        for turn in [0.0, 30.0, -30.0, 60.0, -60.0, 90.0] {
            let off = scale(home, f64::from(k) / 8.0);
            if free(off, turn) {
                return (off, turn);
            }
        }
    }
    ([0.0; 3], 0.0)
}
