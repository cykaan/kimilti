// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `duruş tüfek tufek`: a weapon kept aimed, or raised, whatever else the figure does. The clip is
//! worked out as ever; then the arms go where the weapon is, which stays level and points ahead
//! while the body sways under it.

use super::around::{look, put, yaw};
use super::between::{carry, moves, set, settle, tips, worlds, Goals};
use super::borrow::{ease, knee, measure, Grasp, Measured};
use super::{to_file, Plan, Seg};
use crate::act::ACTIONS;
use crate::face::{self, Face, Shape, Stance};
use crate::glb::{Glb, Node};
use crate::lang::{Kind, Motion};
use crate::math::*;
use crate::rig::turn_to;
use std::sync::Arc;

/// How long it takes to get in and out of one, in seconds.
const EASE: f64 = 0.28;

/// Where a hand is and how it is turned: ahead, to the right and up from between the shoulders, in
/// arm lengths; which way its fingers point and its palm faces; and where its elbow goes.
struct Hand {
    at: V3,
    along: V3,
    palm: V3,
    elbow: V3,
}

/// A stance of a right-handed figure.
struct Table {
    right: Hand,
    left: Hand,
    /// Which way the weapon points, and its upper side.
    way: V3,
    up: V3,
    /// The chest turned to the left, in degrees.
    turn: f64,
    /// How far ahead the left and the right foot are on the spot, in leg lengths.
    feet: [f64; 2],
}

const OUT: V3 = [0.0, 0.5, -0.8];
const IN: V3 = [0.0, -0.5, -0.8];

/// Square to a blade and to the fingers, to the left.
fn inward(way: V3, along: V3) -> V3 {
    let n = cross(way, along);
    scale(n, -n[1].signum())
}

fn table(kind: usize, ready: bool) -> Table {
    let tipped = |down: f64, left: f64| {
        let (s, c) = down.to_radians().sin_cos();
        let (a, b) = left.to_radians().sin_cos();
        ([c * b, -c * a, -s], [s * b, -s * a, c])
    };
    let gun = |at: V3, down: f64, left: f64, turn: f64, feet: [f64; 2]| {
        let (way, up) = tipped(down, left);
        Table {
            right: Hand {
                at,
                along: way,
                palm: [way[1], -way[0].abs(), 0.0],
                elbow: OUT,
            },
            left: Hand {
                at,
                along: add(way, [0.0, 0.3, 0.0]),
                palm: [0.0, 1.0, 0.0],
                elbow: IN,
            },
            way,
            up,
            turn,
            feet,
        }
    };
    match (kind, ready) {
        (0, false) => gun([0.8, 0.0, 0.2], 0.0, 0.0, 0.0, [0.1, -0.08]),
        (0, true) => gun([0.5, 0.04, -0.3], 42.0, 8.0, 0.0, [0.06, -0.06]),
        (1, false) => Table {
            right: Hand {
                elbow: [0.0, 0.75, -0.6],
                ..gun([0.4, 0.2, 0.08], 0.0, 0.0, 0.0, [0.0; 2]).right
            },
            ..gun([0.4, 0.2, 0.08], 0.0, 0.0, -24.0, [0.2, -0.14])
        },
        (1, true) => gun([0.3, 0.24, -0.34], 28.0, 24.0, -14.0, [0.12, -0.08]),
        (2 | 3, _) => {
            let shield = kind == 3;
            let (at, way) = match (ready, shield) {
                (false, false) => ([0.52, 0.28, -0.42], [0.6, -0.2, 0.78]),
                (false, true) => ([0.24, 0.5, -0.36], [0.6, -0.12, 0.8]),
                (true, _) => ([0.2, 0.46, -0.78], [0.85, 0.0, -0.5]),
            };
            let left = match (shield, ready) {
                (true, false) => ([0.5, -0.1, -0.24], [0.1, 0.95, 0.15], [-1.0, 0.0, 0.0]),
                (true, true) => ([0.42, -0.24, -0.48], [0.2, 0.95, -0.1], [-1.0, 0.0, 0.0]),
                (false, false) => ([0.24, -0.42, -0.5], [0.8, 0.2, -0.3], [0.1, 1.0, 0.0]),
                (false, true) => ([0.1, -0.4, -0.84], [0.35, 0.0, -0.9], [0.0, 1.0, 0.0]),
            };
            Table {
                right: Hand {
                    at,
                    along: [way[2], 0.0, -way[0]],
                    palm: inward(way, [way[2], 0.0, -way[0]]),
                    elbow: OUT,
                },
                left: Hand {
                    at: left.0,
                    along: left.1,
                    palm: left.2,
                    elbow: [-0.4, -0.4, -0.75],
                },
                way,
                up: [way[2], 0.0, -way[0]],
                turn: match (shield, ready) {
                    (true, false) => -16.0,
                    (false, false) => 12.0,
                    _ => 0.0,
                },
                feet: match (shield, ready) {
                    (true, _) => [0.2, -0.14],
                    (false, false) => [-0.12, 0.2],
                    (false, true) => [-0.05, 0.08],
                },
            }
        }
        _ => {
            let low = if ready { -0.3 } else { 0.0 };
            Table {
                right: Hand {
                    at: [0.36, 0.13, 0.1 + low],
                    along: [0.5, -0.1, 0.8],
                    palm: [-0.3, -1.0, 0.0],
                    elbow: [0.0, 0.3, -1.0],
                },
                left: Hand {
                    at: [0.52, -0.1, 0.14 + low],
                    along: [0.55, 0.1, 0.75],
                    palm: [-0.3, 1.0, 0.0],
                    elbow: [0.0, -0.3, -1.0],
                },
                way: [1.0, 0.0, 0.0],
                up: [0.0, 0.0, 1.0],
                turn: -22.0,
                feet: [0.2, -0.16],
            }
        }
    }
}

/// The turn that takes one pair of directions to another, the first of them exactly.
fn square(a: (V3, V3), b: (V3, V3)) -> Q {
    let axes = |(x, y): (V3, V3)| {
        let x = norm(x);
        let z = norm(cross(x, y));
        [x, cross(z, x), z]
    };
    let (a, b) = (axes(a), axes(b));
    let mut m = M_ID;
    for c in 0..3 {
        for r in 0..3 {
            m[4 * c + r] = (0..3).map(|k| b[k][r] * a[k][c]).sum();
        }
    }
    m_decompose(&m).1
}

/// What the hands close to: the right one, then the left.
fn shapes(kind: usize) -> [&'static Shape; 2] {
    match kind {
        0 => [&face::TRIGGER, &face::GRIP],
        1 => [&face::TRIGGER, &face::ROUND],
        2 => [&face::GRIP, &face::LOOSE],
        3 => [&face::GRIP, &face::GRIP],
        _ => [&face::FIST, &face::FIST],
    }
}

/// A thing in the hands, as it is at rest in the scene.
#[derive(Debug, Clone)]
struct Thing {
    node: usize,
    rest: M4,
    /// Where the right hand has it, which way it points and which side of it is up.
    grip: V3,
    way: V3,
    up: V3,
    /// How far from there it goes on ahead.
    ahead: f64,
}

/// A stance of one of the clip's figures.
#[derive(Debug, Clone)]
pub(super) struct Carried {
    figure: (String, crate::lang::Limbs),
    body: usize,
    kind: usize,
    ready: bool,
    left: bool,
    things: Vec<Thing>,
    from: f64,
    to: f64,
    long: f64,
    /// When it shoots.
    shots: Vec<f64>,
    /// The arms do something else meanwhile.
    busy: Vec<Busy>,
}

#[derive(Debug, Clone)]
struct Busy(f64, f64, Arc<super::Show>);

impl Carried {
    /// How much of it there is at `t`.
    fn weight(&self, t: f64) -> f64 {
        let into = match self.from <= 1e-6 {
            true => 1.0,
            false => ease((t - self.from) / EASE),
        };
        let out = match self.to >= self.long - 1e-6 {
            true => 0.0,
            false => ease((t - self.to) / EASE),
        };
        into * (1.0 - out)
    }

    /// How much of the arms some other move has taken.
    fn taken(&self, t: f64) -> f64 {
        let each = self.busy.iter().filter(|b| b.0 <= t && t <= b.1);
        let each = each.map(|b| b.2.hold((t - b.0) / (b.1 - b.0).max(1e-9)));
        each.fold(0.0, f64::max)
    }

    /// How hard it kicks back (0..1).
    fn kick(&self, t: f64) -> f64 {
        let one = |s: &f64| match t - s {
            d if d <= 0.0 => 0.0,
            d if d < 0.04 => d / 0.04,
            d => 1.0 - ease((d - 0.04) / 0.22),
        };
        self.shots.iter().map(one).fold(0.0, f64::max)
    }

    fn whole(&self) -> bool {
        self.from <= 1e-6 && self.to >= self.long - 1e-6
    }
}

/// How to tell which way a figure faces.
#[derive(Clone, Copy, PartialEq)]
enum Facing {
    /// As its body does, without the sway of its steps.
    Body,
    /// Ahead at first, and from there as its body turns: what is recorded need not stand square.
    Turning,
    /// Ahead all the time.
    Ahead,
}

/// A hand's place and turn (from rest), and where the elbow goes.
#[derive(Clone, Copy)]
struct Goal {
    at: V3,
    turn: Q,
    elbow: V3,
}

/// Where hands and things go at one moment.
struct Aim {
    hands: [Goal; 2],
    things: Vec<(usize, M4)>,
}

/// Corners of a thing's meshes in the scene, as it rests.
fn points(glb: &Glb, nodes: &[Node], world: &[M4], top: usize) -> Vec<V3> {
    let below = |mut i: usize| loop {
        if i == top {
            return true;
        }
        match nodes[i].parent {
            Some(p) => i = p,
            None => return false,
        }
    };
    let mut out = Vec::new();
    for i in (0..nodes.len()).filter(|&i| below(i)) {
        let Some(prims) = nodes[i].mesh.and_then(|m| glb.mesh_prims(m).ok()) else {
            continue;
        };
        for p in prims {
            out.extend(p.pos.iter().map(|v| m_point(&world[i], *v)));
        }
    }
    out
}

impl Thing {
    /// Finds out how a weapon is held from its shape.
    fn weapon(
        (node, rest): (usize, M4),
        all: &[V3],
        (kind, grip): (usize, Option<V3>),
        front: V3,
    ) -> Option<Thing> {
        let up = [0.0, 1.0, 0.0];
        let (_, q, _) = m_decompose(&rest);
        // Its own sides, the longest first.
        let mut sides: Vec<(V3, f64, f64)> = (0..3)
            .map(|k| {
                let mut e = [0.0; 3];
                e[k] = 1.0;
                let e = norm(q_rot(q, e));
                let along = all.iter().map(|p| dot(*p, e));
                let lo = along.clone().fold(f64::MAX, f64::min);
                (e, lo, along.fold(f64::MIN, f64::max))
            })
            .collect();
        if all.is_empty() {
            return None;
        }
        sides.sort_by(|a, b| (b.2 - b.1).total_cmp(&(a.2 - a.1)));
        let (way, lo, hi) = sides[0];
        let long = hi - lo;
        // The side of it that is up, or for one that stands on end the broader one.
        let over = |s: &(V3, f64, f64)| dot(s.0, up).abs();
        let (over_, l2, h2) = match kind <= 1 && over(&sides[0]) < 0.8 {
            true => {
                if over(&sides[1]) >= over(&sides[2]) {
                    sides[1]
                } else {
                    sides[2]
                }
            }
            false => sides[1],
        };
        let sign = if dot(over_, up) < 0.0 { -1.0 } else { 1.0 };
        let (over_, l2, h2) = match sign < 0.0 {
            true => (scale(over_, -1.0), -h2, -l2),
            false => (over_, l2, h2),
        };
        let third = norm(cross(way, over_));
        let mid3 = {
            let a = all.iter().map(|p| dot(*p, third));
            let lo = a.clone().fold(f64::MAX, f64::min);
            0.5 * (lo + a.fold(f64::MIN, f64::max))
        };
        let place = |a: f64, b: f64| add(add(scale(way, a), scale(over_, b)), scale(third, mid3));
        // Where its rear is: a gun's handle hangs down there, a sword is held by its lower end.
        let high = h2 - l2;
        let hang: Vec<f64> = all
            .iter()
            .filter(|p| dot(**p, over_) < l2 + 0.12 * high)
            .map(|p| dot(*p, way))
            .collect();
        let hang = hang.iter().sum::<f64>() / hang.len().max(1) as f64;
        let off = (hang - 0.5 * (lo + hi)) / long;
        let rear_low = match grip {
            Some(g) => dot(g, way) < 0.5 * (lo + hi),
            None if kind <= 1 && off.abs() > 0.06 => off < 0.0,
            None if kind <= 1 && dot(way, front).abs() > 0.3 => dot(way, front) > 0.0,
            None if kind <= 1 => true,
            None if way[1].abs() > 0.2 => way[1] > 0.0,
            None => dot(way, front) >= 0.0,
        };
        let from_rear = |x: f64| match rear_low {
            true => lo + x * long,
            false => hi - x * long,
        };
        let handle = kind == 0 && off.abs() > 0.06;
        let grip = grip.unwrap_or_else(|| match kind {
            0 if handle => place(hang, l2 + 0.4 * high),
            0 => place(from_rear(0.2), l2 + 0.5 * high),
            1 => place(from_rear(0.32), l2 + 0.4 * high),
            _ => place(from_rear(0.08), 0.5 * (l2 + h2)),
        });
        let way_ = scale(way, if rear_low { 1.0 } else { -1.0 });
        let tip = if rear_low { hi } else { -lo };
        Some(Thing {
            node,
            rest,
            grip,
            way: way_,
            up: over_,
            ahead: tip - dot(grip, way_),
        })
    }

    /// A shield: its broad side ahead.
    fn shield((node, rest): (usize, M4), all: &[V3], front: V3) -> Option<Thing> {
        let (_, q, _) = m_decompose(&rest);
        let thin = (0..3).map(|k| {
            let mut e = [0.0; 3];
            e[k] = 1.0;
            let e = norm(q_rot(q, e));
            let along = all.iter().map(|p| dot(*p, e));
            let lo = along.clone().fold(f64::MAX, f64::min);
            (e, lo, along.fold(f64::MIN, f64::max))
        });
        let (way, lo, hi) = thin.min_by(|a, b| (a.2 - a.1).total_cmp(&(b.2 - b.1)))?;
        let mut mid = [0.0; 3];
        for k in 0..3 {
            let a = all.iter().map(|p| p[k]);
            let l = a.clone().fold(f64::MAX, f64::min);
            mid[k] = 0.5 * (l + a.fold(f64::MIN, f64::max));
        }
        if all.is_empty() {
            return None;
        }
        // As it faces, or the way it is made to.
        let faces = if dot(way, front) < -0.3 { -1.0 } else { 1.0 };
        let way = scale(way, faces);
        let half = 0.5 * (hi - lo);
        let up = [0.0, 1.0, 0.0];
        let flat = sub(up, scale(way, dot(up, way)));
        let up = match len(flat) > 0.3 {
            true => norm(flat),
            false => norm(cross(way, [way[1], way[2], way[0]])),
        };
        Some(Thing {
            node,
            rest,
            grip: sub(mid, scale(way, half)),
            way,
            up,
            ahead: 2.0 * half,
        })
    }

    /// Where it is when its grip is at a point and it points somewhere.
    fn placed(&self, at: V3, (way, up): (V3, V3)) -> M4 {
        let q = square((self.way, self.up), (way, up));
        let turned = m_mul(
            &m_trs(at, q, [1.0; 3]),
            &m_trs(scale(self.grip, -1.0), QI, [1.0; 3]),
        );
        m_mul(&turned, &self.rest)
    }
}

impl Plan {
    /// Takes a `duruş` line in.
    pub(super) fn add_stance(
        &mut self,
        glb: &Glb,
        (m, f, s): (&Motion, &Face, &Stance),
        body: usize,
        (from, to): (f64, f64),
        zup: bool,
    ) -> Result<(), String> {
        let called = f.limbs.called.clone().unwrap_or_else(|| m.node.clone());
        if f.limbs.four || f.limbs.legs.is_empty() || f.limbs.arms.len() != 2 {
            return Err(format!(
                "duruş/stance needs a figure with two legs and two arms; add a line like  figür {called}: otomatik  or name its parts (bacaklar=, kollar=)"
            ));
        }
        let real = glb.json["nodes"].as_array().map_or(0, Vec::len);
        let nodes = &self.nodes[..real];
        let b = measure(glb, nodes, &m.node, &f.limbs).map_err(|e| format!("'{called}' {e}"))?;
        let left = f.side == Some(0);
        let mut things = Vec::new();
        for (k, name) in s.things.iter().enumerate() {
            let i = super::find_node(nodes, name)?;
            if self.holds.iter().any(|h| h.object == i) {
                return Err(format!(
                    "'{name}' is held already; duruş/stance takes it by itself, leave out tut/hold"
                ));
            }
            let mut up = Some(i);
            while let Some(j) = up {
                if j == body {
                    return Err(format!("'{name}' is a part of the figure itself"));
                }
                up = nodes[j].parent;
            }
            let all = points(glb, nodes, &b.rest, i);
            let grip = s.grip.map(|g| to_file(g, zup));
            let one = match k {
                0 => Thing::weapon((i, b.rest[i]), &all, (s.kind, grip), b.front),
                _ => Thing::shield((i, b.rest[i]), &all, b.front),
            };
            things.push(one.ok_or(format!("'{name}' has no shape to take hold of"))?);
        }
        for (k, shape) in shapes(s.kind).into_iter().enumerate() {
            let side = if (k == 0) != left { 1 } else { 0 };
            self.close_hand(body, side, (from, to), shape);
        }
        let over = self
            .stances
            .iter()
            .any(|o| o.body == body && o.from < to - 1e-6 && from < o.to - 1e-6);
        if over {
            return Err(
                "two duruş/stance lines at once; give each its time: duruş tüfek, hazır, 0..1"
                    .into(),
            );
        }
        let (shots, busy) = self.arm_moves(body);
        self.stances.push(Carried {
            figure: (m.node.clone(), f.limbs.clone()),
            body,
            kind: s.kind,
            ready: s.ready,
            left,
            things,
            from,
            to,
            long: self.duration,
            shots,
            busy,
        });
        Ok(())
    }

    /// When the figure shoots, and when its arms do something of their own.
    fn arm_moves(&self, body: usize) -> (Vec<f64>, Vec<Busy>) {
        let mine = |i: usize| {
            let l = self.links.iter().find(|l| l.body == i && l.part == i);
            l.map_or(i, |l| l.bone) == body
        };
        let (mut shots, mut busy) = (Vec::new(), Vec::new());
        let tracks = self.tracks.iter().filter(|(i, _)| mine(*i));
        for seg in tracks.flat_map(|(_, tr)| tr.moves.iter().chain(&tr.over)) {
            let Seg {
                kind, start, end, ..
            } = seg;
            let (Kind::Act(a), Some(show)) = (kind, &seg.performer) else {
                continue;
            };
            if let super::Show::Person(p) = &**show {
                let own = p.shots();
                if !own.is_empty() {
                    shots.extend(own.iter().map(|s| start + s));
                    continue;
                }
            }
            let action = &ACTIONS[a.action];
            if !action.loops && action.upper_body() && action.names[0] != "nisan-al" {
                busy.push(Busy(*start, *end, show.clone()));
            }
        }
        (shots, busy)
    }

    /// Puts the arms, the weapons and on the spot the feet where the clip's stances have them.
    pub(crate) fn strike_stances(&mut self, glb: &Glb) -> Result<(), String> {
        let all: Vec<(Carried, [f64; 2])> =
            self.stances.iter().map(|s| (s.clone(), [1.0; 2])).collect();
        self.strike(glb, &all, None)
    }

    /// The same for a clip made from others: `a` at its beginning, `b` at its end.
    pub(crate) fn carry_on(&mut self, glb: &Glb, a: &Plan, b: Option<&Plan>) -> Result<(), String> {
        let mut all = Vec::new();
        for (from, share) in [(Some(a), [1.0, 0.0]), (b, [0.0, 1.0])] {
            let Some(from) = from else { continue };
            for s in from.stances.iter().filter(|s| s.whole()) {
                let mut s = s.clone();
                (s.to, s.long) = (self.duration, self.duration);
                if b.is_some() {
                    (s.shots, s.busy) = (Vec::new(), Vec::new());
                }
                all.push((s, if b.is_some() { share } else { [1.0; 2] }));
            }
        }
        // Only a turn on the spot ends facing another way.
        let faces = match b.is_some() || self.info["loop"] == true {
            true => Facing::Ahead,
            false => Facing::Turning,
        };
        self.strike(glb, &all, Some(faces))
    }

    fn strike(
        &mut self,
        glb: &Glb,
        all: &[(Carried, [f64; 2])],
        made: Option<Facing>,
    ) -> Result<(), String> {
        if all.is_empty() {
            return Ok(());
        }
        let real = glb.json["nodes"].as_array().map_or(0, Vec::len);
        let frames = ((self.duration * self.fps).round() as usize).max(2);
        let mut times: Vec<f64> = (0..=frames)
            .map(|k| self.duration * k as f64 / frames as f64)
            .collect();
        let sharp = all.iter().flat_map(|(s, _)| {
            let kicks = s.shots.iter().flat_map(|t| [*t, t + 0.04]);
            kicks.chain([s.from, s.from + EASE, s.to, s.to + EASE])
        });
        // A blade goes straight from key to key while the hand swings round: more of them.
        let swings = all.iter().flat_map(|(s, _)| &s.busy).flat_map(|b| {
            let n = ((b.1 - b.0) * self.fps * 4.0).ceil().clamp(1.0, 4000.0) as usize;
            (0..=n).map(move |k| b.0 + (b.1 - b.0) * k as f64 / n as f64)
        });
        let sharp = sharp.chain(swings);
        times.extend(sharp.filter(|t| (0.0..=self.duration).contains(t)));
        times.sort_by(f64::total_cmp);
        times.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        let last = times.len() - 1;
        times[last] = self.duration;
        let nodes = self.nodes[..real].to_vec();
        let mut local: Vec<Vec<(V3, Q, V3)>> = times
            .iter()
            .map(|&t| (0..real).map(|i| self.moved_at(i, t)).collect())
            .collect();
        let mut bodies: Vec<usize> = all.iter().map(|s| s.0.body).collect();
        bodies.sort_unstable();
        bodies.dedup();
        let round = self.info["loop"] == true;
        let own = made.is_none();
        for body in bodies {
            let mine: Vec<&(Carried, [f64; 2])> = all.iter().filter(|s| s.0.body == body).collect();
            let (name, limbs) = &mine[0].0.figure;
            let m = measure(glb, &nodes, name, limbs)?;
            let held = self.in_hand(body, real);
            let share = |s: &(Carried, [f64; 2]), t: f64| {
                let u = ease(t / self.duration.max(1e-9));
                s.0.weight(t) * (s.1[0] + (s.1[1] - s.1[0]) * u)
            };
            if own {
                self.stand(&nodes, &mut local, &m, (&times, round), &|t| {
                    let all = mine.iter().map(|s| (&s.0, share(s, t)));
                    all.filter(|x| x.1 > 0.0).collect()
                });
            }
            let faces = made.unwrap_or(match self.borrower(body) {
                Some(_) => Facing::Turning,
                None => Facing::Body,
            });
            let faces = headings(&nodes, &local, &m, (&times, round), faces);
            for (k, l) in local.iter_mut().enumerate() {
                let t = times[k];
                let now: Vec<(&Carried, f64)> =
                    mine.iter().map(|s| (&s.0, share(s, t).max(1e-5))).collect();
                arms(&nodes, l, &m, (t, faces[k]), &now);
                for (o, hand, held) in &held {
                    carry(&nodes, l, *o, *hand, held);
                }
            }
        }
        let mut changed = moves(&nodes, &local);
        // What has not been touched stays as it was told.
        let same = |i: usize, all: &[(V3, Q)]| {
            times.iter().zip(all).all(|(t, p)| {
                let was = self.moved_at(i, *t);
                len(sub(was.0, p.0)) < 1e-6 && q_angle(was.1, p.1) < 1e-3
            })
        };
        let linked = |i: usize| self.links.iter().any(|l| l.bone == i);
        changed.retain(|(i, _, all)| linked(*i) || !same(*i, all));
        // One that was moved and now is at rest has to be told so too.
        for i in 0..real {
            let rest = !changed.iter().any(|c| c.0 == i);
            let all = || local.iter().map(|l| (l[i].0, l[i].1)).collect::<Vec<_>>();
            if rest && (linked(i) || !same(i, &all())) {
                changed.push((i, true, all()));
            }
        }
        changed.sort_by_key(|c| c.0);
        self.overrule(times, changed);
        Ok(())
    }

    /// The chest turned to the weapon, and on the spot one foot ahead of the other.
    fn stand<'a>(
        &self,
        nodes: &[Node],
        local: &mut [Vec<(V3, Q, V3)>],
        m: &Measured,
        (times, round): (&[f64], bool),
        now: &dyn Fn(f64) -> Vec<(&'a Carried, f64)>,
    ) {
        let each: Vec<_> = times.iter().map(|t| now(*t)).collect();
        let worlds_: Vec<Vec<M4>> = local.iter().map(|l| worlds(nodes, l)).collect();
        let at: Vec<Vec<V3>> = worlds_.iter().map(|w| tips(w, &m.legs)).collect();
        let hips = |w: &[M4]| m_point(&w[m.legs[0].upper], m.legs[0].top);
        let still =
            (0..m.legs.len()).all(|i| at.iter().all(|p| len(sub(p[i], at[0][i])) < 0.06 * m.high));
        let tall = worlds_
            .iter()
            .zip(&at)
            .all(|(w, p)| hips(w)[1] - p[0][1].min(p[1][1]) > 0.85 * m.high);
        let side = cross(m.front, [0.0, 1.0, 0.0]);
        let mut goals: Vec<Goals> = vec![Vec::new(); m.legs.len()];
        for (k, l) in local.iter_mut().enumerate() {
            let sum = |f: &dyn Fn(&Carried, &Table) -> f64| -> f64 {
                let all = each[k].iter();
                all.map(|(s, w)| w * f(s, &table(s.kind, s.ready))).sum()
            };
            let turn = sum(&|s, t| if s.left { -t.turn } else { t.turn });
            if m.spine > 0 {
                look(nodes, l, &m.upper[..m.spine], turn, QI);
                look(nodes, l, &m.upper[m.spine..], -turn, QI);
            }
            // How far apart its feet are to be, and what is missing.
            let apart = |v: V3| dot(sub(at[k][0], at[k][1]), v) / m.high;
            let want = sum(&|s, t| {
                let d = t.feet[0] - t.feet[1];
                if s.left {
                    -d
                } else {
                    d
                }
            });
            let have = apart(m.front);
            let more = match have.abs() >= 0.5 * want.abs() && have.abs() > 0.03 {
                true => 0.0,
                false => want - have,
            };
            let wider = (sum(&|_, _| 0.34) - apart(scale(side, -1.0))).max(0.0);
            let wider = wider.min(sum(&|_, _| 0.12));
            let turned = sum(&|_, _| (more.abs() / 0.2).min(1.0));
            for (i, goal) in goals.iter_mut().enumerate() {
                let sign = if i == 0 { 1.0 } else { -1.0 };
                // The one behind stands more aside.
                let out = turned * if want * sign < 0.0 { 32.0 } else { 8.0 };
                let go = add(
                    scale(m.front, 0.5 * sign * more),
                    scale(side, -0.5 * sign * wider),
                );
                goal.push((add(at[k][i], scale(go, m.high)), yaw(sign * out)));
            }
            if still && tall {
                let low = sum(&|_, _| 0.01 + 0.1 * more.abs().min(0.5));
                put(nodes, l, m, &m_trs([0.0, -low * m.high, 0.0], QI, [1.0; 3]));
            }
        }
        if still && tall {
            let stand = vec![vec![true; times.len()]; m.legs.len()];
            // Both ends are like the rest, so neither is left as it was.
            settle(
                nodes,
                local,
                m,
                (&goals, &stand),
                &|_| QI,
                (self.duration, true),
            );
            let _ = round;
        }
    }
}

/// Which way it faces all in all, without the sway of its steps.
fn headings(
    nodes: &[Node],
    local: &[Vec<(V3, Q, V3)>],
    m: &Measured,
    (times, round): (&[f64], bool),
    facing: Facing,
) -> Vec<f64> {
    let mut all: Vec<f64> = Vec::new();
    for l in local {
        let w = worlds(nodes, l);
        let back = m_inverse(&m.rest[m.body]).unwrap_or(M_ID);
        let f = m_dir(&m_mul(&w[m.body], &back), m.front);
        let a = (cross(m.front, f)[1]).atan2(dot(f, m.front)).to_degrees();
        let before = all.last().copied().unwrap_or(0.0);
        all.push(before + (a - before + 540.0).rem_euclid(360.0) - 180.0);
    }
    let n = all.len();
    if facing == Facing::Ahead {
        return vec![0.0; n];
    }
    if facing == Facing::Turning {
        let first = all[0];
        all.iter_mut().for_each(|a| *a -= first);
    }
    let (lo, hi) = all
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
    if round && hi - lo < 60.0 {
        let mean = all[..n - 1].iter().sum::<f64>() / (n - 1) as f64;
        return vec![if facing == Facing::Turning { 0.0 } else { mean }; n];
    }
    (0..n)
        .map(|k| {
            let t = times[k];
            let half = 0.3f64.min(t - times[0]).min(times[n - 1] - t) + 1e-9;
            let near = times
                .iter()
                .zip(&all)
                .filter(|(x, _)| (**x - t).abs() <= half);
            let (s, c) = near.fold((0.0, 0), |(s, c), (_, a)| (s + a, c + 1));
            s / f64::from(c.max(1))
        })
        .collect()
}

/// Where a stance has the hands and what is in them.
fn aim(s: &Carried, m: &Measured, (mid, faces): (V3, Q), long: f64, kick: f64) -> Aim {
    let t = table(s.kind, s.ready);
    let front = q_rot(faces, m.front);
    let right = scale(
        norm(cross(front, [0.0, 1.0, 0.0])),
        if s.left { -1.0 } else { 1.0 },
    );
    let see = |v: V3| {
        add(
            add(scale(front, v[0]), scale(right, v[1])),
            [0.0, v[2], 0.0],
        )
    };
    // Kicked back and up.
    let jump = [10.0, 5.0, 0.0, 0.0, 0.0][s.kind] * kick;
    let up_ = q_axis_angle(right, jump);
    let dir = |v: V3| q_rot(up_, see(v));
    let back = scale(front, -0.07 * long * kick);
    let grip = add(add(mid, scale(see(t.right.at), long)), back);
    let mut things = Vec::new();
    let mut support = add(add(mid, scale(see(t.left.at), long)), back);
    let mut left = (dir(t.left.along), dir(t.left.palm));
    if s.kind == 0 {
        // The other hand round the first.
        support = add(grip, scale(see([0.03, -0.05, -0.05]), long));
    }
    let way = norm(dir(t.way));
    let up = norm(dir(t.up));
    if s.kind == 1 {
        // Under the barrel, as far out as the arm goes and the rifle is long.
        let arm = &m.arms[usize::from(s.left)];
        let other = add(mid, scale(right, -0.5 * wide(m)));
        let most = (len(sub(arm.mid, arm.top)) + len(sub(arm.tip, arm.mid))) * 0.95;
        let gun = s.things.first().map_or(0.75 * long, |g| 0.72 * g.ahead);
        let mut far = gun.min(0.62 * long);
        let at = |far: f64| add(grip, scale(way, far));
        while far > 0.15 * long && len(sub(at(far), other)) > most {
            far -= 0.02 * long;
        }
        support = add(at(far), scale(up, -0.02 * long));
        left = (add(scale(right, 0.8), scale(way, 0.5)), up);
    }
    for (k, thing) in s.things.iter().enumerate() {
        things.push(match k {
            0 => (thing.node, thing.placed(grip, (way, up))),
            _ => {
                let out = add(scale(front, 1.0), scale(right, -0.15));
                // Clear of the knuckles.
                let hand = m.arms[usize::from(s.left)].hand.is_some();
                let clear = if hand { 0.12 } else { 0.06 };
                let at = add(support, scale(front, clear * long));
                (thing.node, thing.placed(at, (norm(out), [0.0, 1.0, 0.0])))
            }
        });
    }
    let hand = |g: &Grasp, at: V3, (along, palm): (V3, V3), elbow: V3| {
        let turn = match g.hand {
            Some(_) => square((g.along, g.palm), (norm(along), norm(palm))),
            None => QI,
        };
        Goal {
            at: sub(at, q_rot(turn, sub(g.hold, g.tip))),
            turn,
            elbow: norm(see(elbow)),
        }
    };
    let (r, l) = (usize::from(!s.left), usize::from(s.left));
    let a = hand(
        &m.arms[r],
        grip,
        (dir(t.right.along), dir(t.right.palm)),
        t.right.elbow,
    );
    let b = hand(&m.arms[l], support, left, t.left.elbow);
    Aim {
        hands: if s.left { [a, b] } else { [b, a] },
        things,
    }
}

/// From shoulder to shoulder.
fn wide(m: &Measured) -> f64 {
    len(sub(m.arms[0].top, m.arms[1].top))
}

fn arms(
    nodes: &[Node],
    local: &mut [(V3, Q, V3)],
    m: &Measured,
    (t, faces): (f64, f64),
    all: &[(&Carried, f64)],
) {
    let sum: f64 = all.iter().map(|s| s.1).sum();
    if sum <= 1e-6 {
        return;
    }
    let world = worlds(nodes, local);
    let rest = |i: usize, p: V3| m_point(&m_inverse(&m.rest[i]).unwrap_or(M_ID), p);
    // A shoulder goes with what it hangs from, not with the arm.
    let top = |g: &Grasp| m_point(&world[g.upper], rest(g.upper, g.top));
    let mid = scale(add(top(&m.arms[0]), top(&m.arms[1])), 0.5);
    let reach = |g: &Grasp| len(sub(g.mid, g.top)) + len(sub(g.tip, g.mid));
    let long = reach(&m.arms[0]).min(reach(&m.arms[1]));
    let whole = sum.min(1.0);
    let aims: Vec<(Aim, f64, &Carried)> = all
        .iter()
        .filter(|s| s.1 > 1e-6)
        .map(|(s, w)| (aim(s, m, (mid, yaw(faces)), long, s.kick(t)), w / sum, *s))
        .collect();
    let taken = aims.iter().map(|a| a.2.taken(t) * a.1).sum::<f64>();
    for (k, g) in m.arms.iter().enumerate() {
        let mut goal = aims[0].0.hands[k];
        let mut so_far = aims[0].1;
        for (a, w, _) in &aims[1..] {
            so_far += w;
            let (h, x) = (a.hands[k], w / so_far);
            goal = Goal {
                at: lerp(goal.at, h.at, x),
                turn: q_lerp(goal.turn, h.turn, x),
                elbow: norm(lerp(goal.elbow, h.elbow, x)),
            };
        }
        arm(nodes, local, m, g, &goal, whole * (1.0 - taken));
    }
    // The weapon is where the hand that has it is.
    let now = worlds(nodes, local);
    let mut done: Vec<usize> = Vec::new();
    for (a, _, s) in &aims {
        for (k, (node, _)) in a.things.iter().enumerate() {
            if done.contains(node) {
                continue;
            }
            done.push(*node);
            let side = usize::from((k == 0) != s.left);
            let g = &m.arms[side];
            let own = |a: &Aim, m0: &M4| -> M4 {
                // As the hand has it when all is as told.
                let h = &a.hands[side];
                let hand = m_mul(
                    &m_trs(h.at, h.turn, [1.0; 3]),
                    &m_trs(scale(g.tip, -1.0), QI, [1.0; 3]),
                );
                m_mul(&m_inverse(&hand).unwrap_or(M_ID), m0)
            };
            let mut held: Option<(M4, M4, f64)> = None;
            for (b, w, _) in &aims {
                let Some((_, m0)) = b.things.iter().find(|x| x.0 == *node) else {
                    continue;
                };
                let one = (own(b, m0), *m0);
                held = Some(match held {
                    None => (one.0, one.1, *w),
                    Some((x, y, v)) => {
                        let u = w / (v + w);
                        (mix(&x, &one.0, u), mix(&y, &one.1, u), v + w)
                    }
                });
            }
            let (own, told, _) = held.expect("at least its own");
            let last = g.hand.or(g.lower).unwrap_or(g.upper);
            let back = m_inverse(&m.rest[last]).unwrap_or(M_ID);
            let hand = m_mul(&now[last], &back);
            let place = match g.hand {
                Some(_) => m_mul(&hand, &own),
                None => mix(&m_mul(&hand, &own), &told, whole * (1.0 - taken)),
            };
            let now = worlds(nodes, local);
            set(nodes, local, &now, *node, place);
        }
    }
}

fn mix(a: &M4, b: &M4, x: f64) -> M4 {
    let (p, q) = (m_decompose(a), m_decompose(b));
    m_trs(lerp(p.0, q.0, x), q_lerp(p.1, q.1, x), lerp(p.2, q.2, x))
}

/// Has an arm reach for its goal, as much as `w`.
fn arm(nodes: &[Node], local: &mut [(V3, Q, V3)], m: &Measured, g: &Grasp, goal: &Goal, w: f64) {
    if w <= 1e-6 {
        return;
    }
    let was = worlds(nodes, local);
    let own = |i: usize, p: V3| m_point(&m_inverse(&m.rest[i]).unwrap_or(M_ID), p);
    let top = m_point(&was[g.upper], own(g.upper, g.top));
    let (a, b) = (len(sub(g.mid, g.top)), len(sub(g.tip, g.mid)));
    let mid = knee(
        top,
        add(top, scale(goal.elbow, a)),
        goal.at,
        (a, b),
        goal.elbow,
    );
    let tip = add(mid, scale(norm(sub(goal.at, mid)), b));
    let one = turn_to(sub(g.mid, g.top), sub(mid, top));
    let fore = sub(g.tip, g.mid);
    let two = q_mul(turn_to(q_rot(one, fore), sub(tip, mid)), one);
    // The forearm goes half way along with a twist of the hand.
    let line = norm(sub(tip, mid));
    let over = match g.hand {
        Some(_) => {
            let d = q_mul(goal.turn, [-two[0], -two[1], -two[2], two[3]]);
            let twist = 2.0 * dot([d[0], d[1], d[2]], line).atan2(d[3]).to_degrees();
            (twist + 540.0).rem_euclid(360.0) - 180.0
        }
        None => 0.0,
    };
    let two = q_mul(q_axis_angle(line, 0.5 * over), two);
    let placed = |i: usize, from: V3, to: V3, q: Q| {
        let m0 = m_mul(
            &m_trs(to, q, [1.0; 3]),
            &m_trs(scale(from, -1.0), QI, [1.0; 3]),
        );
        m_mul(&m0, &m.rest[i])
    };
    let mut parts = vec![(g.upper, placed(g.upper, g.top, top, one))];
    parts.extend(g.lower.map(|i| (i, placed(i, g.mid, mid, two))));
    parts.extend(g.hand.map(|i| (i, placed(i, g.tip, tip, goal.turn))));
    let before: Vec<Q> = parts.iter().map(|p| local[p.0].1).collect();
    let places: Vec<V3> = parts.iter().map(|p| local[p.0].0).collect();
    for (i, to) in &parts {
        let now = worlds(nodes, local);
        set(nodes, local, &now, *i, *to);
    }
    if w < 1.0 {
        // On the way there each joint turns as much.
        for ((p, q), at) in parts.iter().zip(before).zip(places) {
            let l = &mut local[p.0];
            (l.0, l.1) = (lerp(at, l.0, w), q_lerp(q, l.1, w));
        }
    }
}
