// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `duruş tüfek tufek`: a weapon kept aimed, or raised, whatever else the figure does. The clip is
//! worked out as ever; then the arms go where the weapon is, which stays level and points ahead
//! while the body sways under it.

mod clear;
mod gear;

use super::around::{look, put, yaw};
use super::between::{carry, moves, set, settle, tips, worlds, Goals};
use super::borrow::{ease, knee, measure, Grasp, Measured};
use super::{rest_world, to_file, Plan, Seg};
use crate::act::ACTIONS;
use crate::face::{self, Doing, Face, Shape, Stance};
use crate::glb::{Glb, Node};
use crate::lang::{Kind, Motion};
use crate::math::*;
use crate::rig::turn_to;
use clear::Walls;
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

/// Behind cover: close to the body, the muzzle down and across it.
fn close(kind: usize) -> Table {
    let mut t = table(kind, true);
    if kind <= 1 {
        let (way, up) = (norm([0.3, -0.75, -0.55]), norm([0.3, -0.4, 0.75]));
        let at = [[0.4, 0.0, -0.36], [0.26, 0.26, -0.26]][kind];
        (t.right.at, t.right.along, t.right.palm) = (at, way, norm(cross(way, up)));
        (t.left.at, t.left.along) = (at, add(way, [0.0, 0.3, 0.0]));
        (t.way, t.up) = (way, up);
    } else if kind <= 3 {
        // A blade by the side, pointing down and back.
        let (way, up) = (norm([-0.35, 0.12, -0.9]), norm([0.9, 0.1, -0.3]));
        (t.right.at, t.right.along) = ([0.1, 0.62, -0.75], way);
        t.right.palm = [0.0, -1.0, 0.0];
        (t.way, t.up) = (way, up);
    }
    t
}

impl Table {
    /// So far on the way to `close`. A gun swings across level first, and only then down: over
    /// what it was aimed past, not into it. Past 1 it goes right against the chest, to 2.
    fn drawn_in(&self, kind: usize, x: f64) -> Table {
        let close = close(kind);
        if x > 1.0 && kind <= 1 {
            let mut flat = self::close(kind);
            let (way, up) = (norm([0.0, -0.8, -0.6]), norm([0.3, -0.6, 0.8]));
            let up = norm(sub(up, scale(way, dot(up, way))));
            flat.right.at = [[0.2, 0.04, -0.4], [0.16, 0.16, -0.3]][kind];
            (flat.right.along, flat.right.palm) = (way, norm(cross(way, up)));
            (flat.left.at, flat.left.along) = (flat.right.at, add(way, [0.0, 0.3, 0.0]));
            (flat.way, flat.up) = (way, up);
            return close.mix(&flat, (x - 1.0).min(1.0));
        }
        let x = x.min(1.0);
        let mut t = self.mix(&close, x);
        if kind <= 1 {
            const ACROSS: V3 = [0.36, -0.93, -0.04];
            let (a, b) = ((1.7 * x).min(1.0), (1.8 * x - 0.8).max(0.0));
            let turn = q_lerp(QI, turn_to(self.way, ACROSS), a);
            let up = q_rot(turn, self.up);
            let way = q_rot(turn, self.way);
            (t.way, t.up) = (norm(lerp(way, close.way, b)), norm(lerp(up, close.up, b)));
            (t.right.along, t.right.palm) = (t.way, norm(cross(t.way, t.up)));
            t.left.along = add(t.way, [0.0, 0.3, 0.0]);
        }
        t
    }

    fn mix(&self, to: &Table, x: f64) -> Table {
        let n = |a: V3, b: V3| norm(lerp(a, b, x));
        let hand = |a: &Hand, b: &Hand| Hand {
            at: lerp(a.at, b.at, x),
            along: n(a.along, b.along),
            palm: n(a.palm, b.palm),
            elbow: n(a.elbow, b.elbow),
        };
        Table {
            right: hand(&self.right, &to.right),
            left: hand(&self.left, &to.left),
            way: n(self.way, to.way),
            up: n(self.up, to.up),
            turn: self.turn * (1.0 - x),
            feet: self.feet.map(|f| f * (1.0 - x)),
        }
    }
}

/// Where a pistol or a rifle is drawn back to for a blow with its own end, and where it lands.
fn struck_with(kind: usize) -> (Table, Table) {
    let one = |at: V3, way: V3, up: V3| {
        let (way, mut t) = (norm(way), table(kind, false));
        let up = norm(sub(up, scale(way, dot(up, way))));
        (t.right.at, t.right.along, t.right.palm) = (at, way, norm(cross(way, up)));
        t.right.elbow = [-0.2, 0.8, -0.5];
        (t.left.at, t.left.along) = (at, add(way, [0.0, 0.3, 0.0]));
        (t.way, t.up) = (way, up);
        t
    };
    match kind {
        0 => (
            one([0.3, 0.24, 0.42], [0.35, 0.0, 0.94], [-0.94, 0.0, 0.35]),
            one([0.95, 0.04, 0.2], [0.85, 0.0, 0.5], [-0.5, 0.0, 0.85]),
        ),
        _ => (
            one([0.3, 0.42, 0.0], [0.45, -0.35, 0.82], [-0.7, 0.2, 0.6]),
            one([0.78, 0.12, 0.06], [-0.55, -0.72, 0.42], [0.1, 0.4, 0.9]),
        ),
    }
}

/// How far out of sight behind its cover it is at `t` (0..1).
fn out_of_sight(low: &[Low], t: f64) -> f64 {
    let hides = |l: &Low, t: f64| match l.2.as_deref()? {
        super::Show::Person(p) => p.hidden(((t - l.0) / (l.1 - l.0).max(1e-9)).min(1.0)),
        _ => None,
    };
    let last = low.iter().rposition(|l| l.0 <= t + 1e-9);
    last.and_then(|k| {
        let l = &low[k];
        let was = || {
            // Off at a run, the weapon comes up on the way.
            let was = hides(low[..k].last()?, l.0)?;
            Some(was * (1.0 - ease((t - l.0) / 0.4)))
        };
        hides(l, t).or_else(was)
    })
    .unwrap_or(0.0)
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
    /// The middle of its front end; and how far it goes behind the hand.
    end: V3,
    behind: f64,
    /// Half of how much it measures from side to side, and up and down.
    thick: f64,
    wide: f64,
    /// The side it comes to lie on, and the corners of the box around it.
    flat: V3,
    corners: Vec<V3>,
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
    /// Blows with the other hand; and with the weapon's own end, and where they go.
    other: Vec<Busy>,
    butts: Vec<Butt>,
    /// Behind cover the weapon is held close, not aimed.
    low: Vec<Low>,
    /// How far it is drawn in for something in its way, moment by moment; or it minds nothing.
    near: Vec<(f64, f64)>,
    through: bool,
    /// How far its other hand is off to open a door, and how steeply up it aims on a stair.
    lone: Vec<(f64, f64)>,
    climbs: Vec<(f64, f64)>,
    /// It dies and lets go of what it holds.
    dies: Option<Dies>,
    /// It only hangs on the body.
    worn_only: bool,
    /// Where, for each thing; and when it is drawn (or else put back).
    worn: Vec<gear::Worn>,
    events: Vec<(f64, f64, bool)>,
    reloads: Vec<(f64, f64)>,
    /// Where the spare magazines are at rest.
    belt: V3,
}

/// When each of its moves begins and ends, and who does it, if that is behind cover.
#[derive(Debug, Clone)]
struct Low(f64, f64, Option<Arc<super::Show>>);

/// From when to when, who, and how much of the arms it takes.
#[derive(Debug, Clone)]
struct Busy(f64, f64, Arc<super::Show>, f64, usize);

/// When it is struck down, when its hands open, and how high the floor is.
#[derive(Debug, Clone, Copy)]
struct Dies {
    from: f64,
    drops: f64,
    floor: f64,
}

/// When the figure shoots, when its arms do something of their own, and when it dies.
type Moves = (Vec<f64>, Vec<Busy>, Option<Dies>);

/// A blow with the weapon's own end: from when to when, and where it goes if it is for someone.
type Butt = (f64, f64, Option<V3>);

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

    /// How it is held at `t`, drawn in so much for something in the way.
    fn table(&self, t: f64, near: f64) -> Table {
        // Struck down, it aims no more.
        let t = self.dies.map_or(t, |d| t.min(d.from));
        let table = table(self.kind, self.ready);
        let hidden = out_of_sight(&self.low, t);
        // Lowered first of all, and raised only clear of the cover.
        let hidden = ease(hidden / 0.5);
        match hidden.max(near) {
            x if x > 0.0 && self.kind < 4 => table.drawn_in(self.kind, x),
            _ => table,
        }
    }

    /// How much the hand without the weapon does something of its own.
    fn other_hand(&self, t: f64) -> f64 {
        let each = self.other.iter().filter(|b| b.0 <= t && t <= b.1);
        let each = each.map(|b| b.2.hold((t - b.0) / (b.1 - b.0).max(1e-9)));
        each.fold(0.0, f64::max)
    }

    /// The blow with the weapon's own end it is in, and how far in it.
    fn butt(&self, t: f64) -> Option<(f64, Option<V3>)> {
        let one = self.butts.iter().find(|b| b.0 < t && t < b.1)?;
        Some(((t - one.0) / (one.1 - one.0).max(1e-9), one.2))
    }

    /// How much of the arms some other move has taken.
    fn taken(&self, t: f64) -> f64 {
        let each = self.busy.iter().filter(|b| b.0 <= t && t <= b.1);
        let each = each.map(|b| b.3 * b.2.hold((t - b.0) / (b.1 - b.0).max(1e-9)));
        each.fold(self.gone(t), f64::max)
    }

    /// How far it has let go for good.
    fn gone(&self, t: f64) -> f64 {
        self.dies.map_or(0.0, |d| ease((t - d.from) / 0.2))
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
        self.from <= 1e-6
            && self.to >= self.long - 1e-6
            && self.events.is_empty()
            && self.dies.is_none()
    }
}

/// A thing let go of: where everything in those hands was then, and before that.
struct Fall {
    node: usize,
    from: M4,
    speed: V3,
    /// Its last place in the hand, and when.
    last: (M4, f64),
    gone: bool,
    /// How far it goes aside and turns round to lie where there is room.
    aside: (V3, f64),
}

impl Carried {
    /// Once its hands open, what is in them drops and comes to lie flat.
    fn let_fall(
        &self,
        nodes: &[Node],
        local: &mut [(V3, Q, V3)],
        (t, hips): (f64, V3),
        (falls, walls): (&mut Vec<Fall>, &mut Walls),
    ) {
        let Some(d) = self.dies.filter(|d| self.state(d.drops).held) else {
            return;
        };
        let now = worlds(nodes, local);
        let gun = self.kind <= 1;
        let mut moved = M_ID;
        for (k, thing) in self.things.iter().enumerate() {
            let is = now[thing.node];
            if gun && k == 1 {
                // The magazine stays in the gun.
                if t >= d.drops {
                    let now = worlds(nodes, local);
                    set(nodes, local, &now, thing.node, m_mul(&moved, &thing.rest));
                }
                continue;
            }
            let i = match falls.iter().position(|f| f.node == thing.node) {
                Some(i) => i,
                None => {
                    falls.push(Fall {
                        node: thing.node,
                        from: is,
                        speed: [0.0; 3],
                        last: (is, t),
                        gone: false,
                        aside: ([0.0; 3], 0.0),
                    });
                    falls.len() - 1
                }
            };
            let f = &mut falls[i];
            let since = |m: &M4| m_mul(m, &m_inverse(&thing.rest).unwrap_or(M_ID));
            let n = thing.corners.len().max(1) as f64;
            let mid = scale(
                thing.corners.iter().fold([0.0; 3], |s, p| add(s, *p)),
                1.0 / n,
            );
            if t < d.drops {
                let gone = sub(m_point(&since(&is), mid), m_point(&since(&f.last.0), mid));
                let long = t - f.last.1;
                if long > 1e-6 {
                    f.speed = scale(gone, 1.0 / long);
                }
                f.last = (is, t);
                continue;
            }
            let lands = !f.gone;
            if lands {
                (f.gone, f.from) = (true, is);
                let v = f.speed;
                let fast = len(v).max(1e-9);
                f.speed = scale(v, (1.5f64).min(0.6 * fast) / fast);
            }
            let from = since(&f.from);
            let at = m_point(&from, mid);
            let side = norm(m_dir(&from, thing.flat));
            let sign = if side[1] < 0.0 { -1.0 } else { 1.0 };
            let lies = turn_to(side, [0.0, sign, 0.0]);
            // As high as it is with its lowest corner on the floor.
            let low = thing
                .corners
                .iter()
                .map(|c| q_rot(lies, m_dir(&from, sub(*c, mid)))[1]);
            let rest = d.floor - low.fold(f64::MAX, f64::min);
            let drop = (at[1] - rest).max(0.0);
            let v = f.speed[1];
            let whole = (v + (v * v + 2.0 * 9.81 * drop).sqrt()) / 9.81;
            let x = (t - d.drops).clamp(0.0, whole);
            let y = if x >= whole {
                rest
            } else {
                at[1] + v * x - 0.5 * 9.81 * x * x
            };
            if lands {
                // Where it would come to lie, and how.
                let end = [at[0] + f.speed[0] * whole, rest, at[2] + f.speed[2] * whole];
                let all = thing.corners.iter();
                // A finger above the floor, not to count that.
                let all = all.map(|c| {
                    let c = q_rot(lies, m_dir(&from, sub(*c, mid)));
                    [c[0], c[1].max(0.0) + 0.01, c[2]]
                });
                let all: Vec<V3> = all.collect();
                walls.now(&now);
                let over = [hips[0], rest, hips[2]];
                f.aside = clear::room(walls, &all, end, over);
            }
            let part = x / whole.max(1e-9);
            let (off, round) = f.aside;
            let to = [at[0] + f.speed[0] * x, y, at[2] + f.speed[2] * x];
            let to = add(to, scale(off, ease((2.0 * part).min(1.0))));
            let q = q_mul(yaw(round * part), q_lerp(QI, lies, part));
            let fall = m_mul(
                &m_trs(to, q, [1.0; 3]),
                &m_trs(scale(at, -1.0), QI, [1.0; 3]),
            );
            let there = m_mul(&fall, &f.from);
            moved = since(&there);
            set(nodes, local, &now, thing.node, there);
        }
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
    /// How much the arms go there.
    reach: [f64; 2],
    things: Vec<Put>,
}

/// Where a thing goes.
struct Put {
    node: usize,
    place: M4,
    by: By,
    /// How much of what a short arm lacks to it is made up for: all of it as it is taken.
    slack: f64,
}

/// What it goes with.
#[derive(Clone, Copy)]
enum By {
    Hand(usize),
    Body,
    /// The weapon it is a part of, from where that one is meant to be.
    Gun(usize, M4),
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

/// The corners of the box around some points, square to three directions.
fn corners(all: &[V3], axes: [V3; 3]) -> Vec<V3> {
    let ends = axes.map(|a| {
        let along = all.iter().map(|p| dot(*p, a));
        let lo = along.clone().fold(f64::MAX, f64::min);
        (lo, along.fold(f64::MIN, f64::max))
    });
    let corner = |k: usize| {
        let of = |c: usize| {
            if k >> c & 1 == 0 {
                ends[c].0
            } else {
                ends[c].1
            }
        };
        (0..3).fold([0.0; 3], |s, c| add(s, scale(axes[c], of(c))))
    };
    (0..8).map(corner).collect()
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
        let (mid3, thick) = {
            let a = all.iter().map(|p| dot(*p, third));
            let lo = a.clone().fold(f64::MAX, f64::min);
            let hi = a.fold(f64::MIN, f64::max);
            (0.5 * (lo + hi), 0.5 * (hi - lo))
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
        let front_end = all.iter().filter(|p| dot(**p, way_) > tip - 0.04 * long);
        let (n, end) = front_end.fold((0.0, [0.0; 3]), |(n, s), p| (n + 1.0, add(s, *p)));
        let end = scale(end, 1.0 / f64::max(n, 1.0));
        Some(Thing {
            node,
            rest,
            grip,
            way: way_,
            up: over_,
            ahead: tip - dot(grip, way_),
            end,
            behind: long - (tip - dot(grip, way_)),
            thick,
            wide: 0.5 * high,
            flat: third,
            corners: corners(all, [way, over_, third]),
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
        let side = norm(cross(way, up));
        Some(Thing {
            node,
            rest,
            grip: sub(mid, scale(way, half)),
            way,
            up,
            ahead: 2.0 * half,
            end: mid,
            behind: 0.0,
            flat: way,
            corners: corners(all, [way, up, side]),
            thick: half,
            wide: all
                .iter()
                .map(|p| dot(sub(*p, mid), side).abs())
                .fold(0.0, f64::max),
        })
    }

    /// A magazine: its lowest point is where the hand has it.
    fn magazine((node, rest): (usize, M4), all: &[V3], gun: Option<&Thing>) -> Option<Thing> {
        let up = gun.map_or([0.0, 1.0, 0.0], |g| g.up);
        let n = all.len().max(1) as f64;
        let mid = scale(all.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / n);
        let low = all.iter().map(|p| dot(*p, up)).min_by(f64::total_cmp)?;
        Some(Thing {
            node,
            rest,
            grip: add(mid, scale(up, low - dot(mid, up))),
            way: gun.map_or([1.0, 0.0, 0.0], |g| g.way),
            up,
            ahead: 0.0,
            end: mid,
            behind: 0.0,
            thick: 0.0,
            wide: 0.0,
            flat: up,
            corners: Vec::new(),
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
                0 if s.doing == Doing::Reload => Thing::magazine((i, b.rest[i]), &all, None),
                1 if s.kind <= 1 => Thing::magazine((i, b.rest[i]), &all, things.first()),
                0 => Thing::weapon((i, b.rest[i]), &all, (s.kind, grip), b.front),
                _ => Thing::shield((i, b.rest[i]), &all, b.front),
            };
            things.push(one.ok_or(format!("'{name}' has no shape to take hold of"))?);
        }
        if s.doing == Doing::Reload {
            return self.add_reload(body, (from, to), things.pop());
        }
        let moves = matches!(s.doing, Doing::Draw | Doing::Stow);
        if moves && m.start >= self.duration {
            return Ok(());
        }
        let nodes_of = |t: &[Thing]| t.iter().map(|t| t.node).collect::<Vec<_>>();
        let mine = nodes_of(&things);
        if moves {
            // Drawn and put back in one clip: the same weapon.
            let event = (from, m.end.unwrap_or(to), s.doing == Doing::Draw);
            let same = self
                .stances
                .iter_mut()
                .find(|o| o.body == body && !o.events.is_empty() && nodes_of(&o.things) == mine);
            if let Some(o) = same {
                let after = o.events.iter().all(|e| e.1 <= event.0 + 1e-6);
                let turns = o.events.last().is_some_and(|e| e.2 != event.2);
                if !after || !turns || o.kind != s.kind {
                    return Err(
                        "silah-çek/draw and kılıfla/holster take turns, one after the other".into(),
                    );
                }
                o.events.push(event);
                o.ready |= s.ready;
                return Ok(());
            }
        }
        if s.kind == 4 && s.doing != Doing::Keep {
            return Err("fists are always at hand; write duruş yumruk".into());
        }
        let keeps = s.doing == Doing::Keep;
        let over = keeps
            && self.stances.iter().any(|o| {
                let keeps = o.events.is_empty() && !o.worn_only;
                keeps && o.body == body && o.from < to - 1e-6 && from < o.to - 1e-6
            });
        if over {
            return Err(
                "two duruş/stance lines at once; give each its time: duruş tüfek, hazır, 0..1"
                    .into(),
            );
        }
        let (shots, busy, dies) = self.arm_moves(body);
        let (busy, other, butts) = self.one_handed(busy, s.kind, f.side == Some(0));
        let low = self.low_moves(body);
        // Struck down behind cover it has the weapon close: it lets go of it there and then.
        let dies = dies.map(|d| match out_of_sight(&low, d.from) > 0.3 {
            true => Dies {
                drops: d.drops.min(d.from + 0.02),
                ..d
            },
            false => d,
        });
        let nodes = &self.nodes[..real];
        let worn = match keeps {
            true => Vec::new(),
            false => gear::places(glb, nodes, &b, (s.kind, left, &things)),
        };
        let belt = match s.kind <= 1 {
            true => gear::belt(glb, nodes, &b, left),
            false => [0.0; 3],
        };
        self.stances.push(Carried {
            figure: (m.node.clone(), f.limbs.clone()),
            body,
            kind: s.kind,
            ready: s.ready,
            left,
            things,
            from: if keeps { from } else { 0.0 },
            to: if keeps { to } else { self.duration },
            long: self.duration,
            shots,
            busy,
            other,
            butts,
            low,
            near: Vec::new(),
            through: s.through,
            lone: Vec::new(),
            climbs: Vec::new(),
            dies,
            worn_only: s.doing == Doing::Wear,
            worn,
            events: if moves {
                vec![(from, m.end.unwrap_or(to), s.doing == Doing::Draw)]
            } else {
                Vec::new()
            },
            reloads: Vec::new(),
            belt,
        });
        Ok(())
    }

    /// How steeply the stair or ramp goes up (in degrees) that a figure is on, evened out.
    fn slope(&self, body: usize, t: f64) -> f64 {
        let mine = self
            .tracks
            .iter()
            .filter(|(i, _)| self.moves_for(*i) == body);
        let moves: Vec<&Seg> = mine.flat_map(|(_, tr)| &tr.moves).collect();
        let one = |t: f64| {
            let now = moves.iter().rev().find(|s| s.start <= t && t < s.end)?;
            let (Kind::Walk(_), Some(c)) = (&now.kind, &now.curve) else {
                return None;
            };
            let d = c.at(now.travel((t - now.start) / (now.end - now.start))).1;
            Some(d[1].atan2(d[0].hypot(d[2])).to_degrees())
        };
        let near = (-5..=5).map(|k| one(t + 0.1 * f64::from(k)).unwrap_or(0.0));
        let mean = near.sum::<f64>() / 11.0;
        if mean.abs() < 1e-6 {
            return 0.0;
        }
        0.8 * mean.clamp(-40.0, 40.0)
    }

    /// Whether a node is a part of some figure that moves, or something one has in its hands.
    fn lives(&self, i: usize, all: &[(Carried, [f64; 2])]) -> bool {
        let acts = |tr: &super::Track| {
            let who = |s: &Seg| matches!(s.kind, Kind::Act(_) | Kind::Walk(_) | Kind::Beast(_));
            tr.moves.iter().any(who)
        };
        let moving = self.tracks.iter().filter(|(_, tr)| acts(tr));
        let mut bodies = moving.map(|(b, _)| self.moves_for(*b));
        let mut held = self.holds.iter().filter(|h| !h.swings()).map(|h| h.object);
        let mut own = all.iter().flat_map(|(s, _)| {
            let things = s.things.iter().map(|t| t.node);
            things.chain([s.body])
        });
        bodies.any(|b| self.under(b, i))
            || held.any(|b| self.under(b, i))
            || own.any(|b| self.under(b, i))
    }

    /// The body that a part the moves are told to stands for.
    pub(super) fn moves_for(&self, i: usize) -> usize {
        let l = self.links.iter().find(|l| l.body == i && l.part == i);
        l.map_or(i, |l| l.bone)
    }

    /// When each of its moves begins, and whether that is behind cover.
    fn low_moves(&self, body: usize) -> Vec<Low> {
        let tracks = self
            .tracks
            .iter()
            .filter(|(i, _)| self.moves_for(*i) == body);
        let segs = tracks.flat_map(|(_, tr)| &tr.moves);
        let mut all: Vec<Low> = segs
            .map(|s| {
                let acts = matches!(&s.kind, Kind::Act(_));
                let who = s.performer.clone().filter(|_| acts);
                Low(s.start, s.end, who)
            })
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let covers =
            |l: &Low| matches!(l.2.as_deref(), Some(super::Show::Person(p)) if p.cover.is_some());
        match all.iter().any(covers) {
            true => all,
            false => Vec::new(),
        }
    }

    /// Tells what is done with the hand that has no weapon in it, and with the weapon's own end,
    /// from what takes both arms.
    fn one_handed(
        &self,
        busy: Vec<Busy>,
        kind: usize,
        left: bool,
    ) -> (Vec<Busy>, Vec<Busy>, Vec<Butt>) {
        const ONE: [&str; 6] = ["vur", "savur", "sapla", "firlat", "tut", "birak"];
        let name = |b: &Busy| match &*b.2 {
            super::Show::Person(p) => (ACTIONS[p.action].names[0], p.left),
            _ => ("", false),
        };
        let (butts, busy): (Vec<Busy>, Vec<Busy>) = busy
            .into_iter()
            .partition(|b| kind <= 1 && name(b).0 == "dipcik");
        let (other, busy) = busy
            .into_iter()
            .partition(|b| kind <= 2 && ONE.contains(&name(b).0) && name(b).1 != left);
        let to = |line: usize| self.butts.iter().find(|b| b.0 == line).map(|b| b.1);
        let butts = butts.iter().map(|b| (b.0, b.1, to(b.4))).collect();
        (busy, other, butts)
    }

    /// When the figure shoots, and when its arms do something of their own.
    fn arm_moves(&self, body: usize) -> Moves {
        let mine = |i: usize| self.moves_for(i) == body;
        let (mut shots, mut busy, mut dies) = (Vec::new(), Vec::new(), None::<Dies>);
        let tracks = self.tracks.iter().filter(|(i, _)| mine(*i));
        let segs = tracks.flat_map(|(i, tr)| tr.moves.iter().chain(&tr.over).map(|s| (*i, s)));
        for (node, seg) in segs {
            let Seg {
                kind,
                start,
                end,
                line,
                ..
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
            if let ("ol", super::Show::Person(p)) = (action.names[0], &**show) {
                if dies.is_none_or(|d| *start < d.from) {
                    let up = self.nodes[node].parent;
                    let frame = up.map_or(M_ID, |p| rest_world(&self.nodes, p));
                    let under = [p.hips[0], p.floor, p.hips[2]];
                    dies = Some(Dies {
                        from: *start,
                        drops: start + (0.22 * (end - start)).min(0.4),
                        floor: m_point(&frame, under)[1],
                    });
                }
                continue;
            }
            if !action.loops && action.upper_body() && action.names[0] != "nisan-al" {
                // A blow jolts the aim, but the weapon stays in hand.
                let much = if action.names[0] == "sarsil" {
                    0.6
                } else {
                    1.0
                };
                busy.push(Busy(*start, *end, show.clone(), much, *line));
            }
        }
        (shots, busy, dies)
    }

    /// Puts the arms, the weapons and on the spot the feet where the clip's stances have them.
    pub(crate) fn strike_stances(&mut self, glb: &Glb) -> Result<(), String> {
        let all: Vec<(Carried, [f64; 2])> =
            self.stances.iter().map(|s| (s.clone(), [1.0; 2])).collect();
        self.strike(glb, &all, None)?;
        self.regrip();
        Ok(())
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
                    (s.other, s.butts) = (Vec::new(), Vec::new());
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
            let ends = [s.from, s.from + EASE, s.to, s.to + EASE];
            let dies = s.dies.iter().flat_map(|d| [d.from, d.drops]);
            kicks
                .chain(ends)
                .chain(s.gear_times())
                .chain(dies)
                .collect::<Vec<_>>()
        });
        // A blade goes straight from key to key while the hand swings round: more of them.
        let fast = all.iter().flat_map(|(s, _)| {
            let busy = s.busy.iter().map(|b| (b.0, b.1));
            let gear = s.events.iter().map(|e| (e.0, e.1));
            busy.chain(gear).chain(s.reloads.iter().copied())
        });
        let swings = fast.flat_map(|b| {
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
            let part = |s: &(Carried, [f64; 2]), t: f64| {
                let u = ease(t / self.duration.max(1e-9));
                s.0.weight(t) * (s.1[0] + (s.1[1] - s.1[0]) * u)
            };
            let share = |s: &(Carried, [f64; 2]), t: f64| {
                // What is drawn gives way to a duruş line.
                let told = mine
                    .iter()
                    .filter(|o| made.is_none() && o.0.worn.is_empty());
                let told = told.map(|o| part(o, t)).fold(0.0, f64::max);
                part(s, t)
                    * if s.0.events.is_empty() {
                        1.0
                    } else {
                        1.0 - told
                    }
            };
            // Hands at a door, before the stance has the body turn.
            let by = self
                .links
                .iter()
                .find(|l| l.bone == body && l.body == l.part);
            let by = by.map_or(body, |l| l.body);
            let doors: Vec<[Option<(f64, Goal)>; 2]> = local
                .iter()
                .zip(&times)
                .map(|(l, &t)| {
                    let mut world = None;
                    [0, 1].map(|k| {
                        let all = self.holds.iter().filter(|_| own);
                        let w = all.map(|h| h.opens(by, k, t)).fold(0.0, f64::max);
                        let own = mine.iter().filter(|s| own && k == usize::from(s.0.left));
                        let w = own.map(|s| s.0.other_hand(t)).fold(w, f64::max);
                        if w <= 0.0 {
                            return None;
                        }
                        let world = world.get_or_insert_with(|| worlds(&nodes, l));
                        Some((w, goal_of(&m, &m.arms[k], world)))
                    })
                })
                .collect();
            if own {
                self.stand(&nodes, &mut local, &m, (&times, round), &|t| {
                    let all = mine
                        .iter()
                        .map(|s| (&s.0, share(s, t) * s.0.state(t).up * (1.0 - s.0.gone(t))));
                    all.filter(|x| x.1 > 0.0).collect()
                });
            }
            let faces = made.unwrap_or(match self.borrower(body) {
                Some(_) => Facing::Turning,
                None => Facing::Body,
            });
            let mut falls: Vec<Fall> = Vec::new();
            // Out of cover it turns on its heel, and the weapon with it.
            let hides = mine.iter().any(|s| !s.0.low.is_empty());
            let wide = if hides { 0.08 } else { 0.3 };
            let faces = headings(&nodes, &local, &m, (&times, round), (faces, wide, hides));
            // Stepping on the spot, it is the game that takes it somewhere, and who knows where to.
            let stays = self.info["speed"].as_f64().unwrap_or(0.0).abs() < 1e-9;
            let doors_too = own && self.holds.iter().any(|h| h.swings());
            let guns = mine
                .iter()
                .any(|s| (s.0.kind <= 1 || doors_too) && !s.0.through);
            let floor = m
                .legs
                .iter()
                .map(|l| m_point(&m.rest[l.holds], l.own)[1])
                .fold(f64::MAX, f64::min);
            let mut walls = match stays && guns {
                true => Walls::around(glb, &nodes, &|i| self.lives(i, all), floor + 0.15 * m.high),
                false => Walls::default(),
            };
            let mut mine: Vec<(Carried, [f64; 2])> = mine.iter().map(|s| (*s).clone()).collect();
            for (s, _) in &mut mine {
                let other = usize::from(s.left);
                let busy = s.clone();
                let off = |t: f64| {
                    let all = self.holds.iter();
                    let door = all.map(|h| h.opens(by, other, t)).fold(0.0, f64::max);
                    door.max(busy.other_hand(t))
                };
                if s.kind <= 3 && own {
                    let much = [0.6, 1.0, 1.0, 1.0][s.kind];
                    let off = |t: f64| (t, much * ease(1.4 * off(t)));
                    s.lone = times.iter().map(|&t| off(t)).collect();
                }
                if s.kind <= 1 && own {
                    s.climbs = times.iter().map(|&t| (t, self.slope(body, t))).collect();
                }
                s.keep_clear(&mut walls, &m, (&nodes, &local), (&times, round), &faces);
            }
            for (k, l) in local.iter_mut().enumerate() {
                let t = times[k];
                let now: Vec<(&Carried, f64)> =
                    mine.iter().map(|s| (&s.0, share(s, t).max(1e-5))).collect();
                let up = now.iter().map(|(s, w)| w * clear::at(&s.climbs, t));
                let up = up.fold(0.0, |a: f64, b| if b.abs() > a.abs() { b } else { a });
                if up != 0.0 {
                    let right = q_rot(yaw(faces[k]), cross(m.front, [0.0, 1.0, 0.0]));
                    let tip = q_axis_angle(right, 0.7 * up);
                    look(&nodes, l, &m.upper[m.spine..], 0.0, tip);
                }
                arms(&nodes, l, &m, (t, faces[k]), &now, &doors[k]);
                let hips = m_point(&worlds(&nodes, l)[m.legs[0].upper], m.legs[0].top);
                for (s, _) in &now {
                    s.let_fall(&nodes, l, (t, hips), (&mut falls, &mut walls));
                }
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
            let whole: f64 = each[k].iter().map(|s| s.1).sum();
            // As if all the way in it; how far it is comes on top.
            let sum = |f: &dyn Fn(&Carried, &Table) -> f64| -> f64 {
                let all = each[k].iter();
                let all: f64 = all.map(|(s, w)| w * f(s, &s.table(times[k], 0.0))).sum();
                all / whole.max(1e-9)
            };
            let whole = whole.min(1.0);
            let turn = whole * sum(&|s, t| if s.left { -t.turn } else { t.turn });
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
                // Into it step by step, the one in front first.
                let late = if want * sign < 0.0 { 0.5 } else { 0.0 };
                let u = ((whole - late) / 0.5).clamp(0.0, 1.0);
                let lift = 0.07 * len(go).min(0.5) / 0.1 * (std::f64::consts::PI * u).sin();
                let lift = if u < 1.0 { lift.min(0.07) } else { 0.0 };
                let go = add(scale(go, ease(u)), [0.0, lift, 0.0]);
                goal.push((add(at[k][i], scale(go, m.high)), yaw(sign * out * ease(u))));
            }
            if still && tall {
                let low = whole * sum(&|_, _| 0.01 + 0.1 * more.abs().min(0.5));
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
    (facing, wide, leans): (Facing, f64, bool),
) -> Vec<f64> {
    let mut all: Vec<f64> = Vec::new();
    for l in local {
        let w = worlds(nodes, l);
        let back = m_inverse(&m.rest[m.body]).unwrap_or(M_ID);
        let moved = m_mul(&w[m.body], &back);
        let (f, up) = (m_dir(&moved, m.front), m_dir(&moved, [0.0, 1.0, 0.0]));
        let f = match leans {
            // However far it bends down and over to a side.
            true => sub(scale(f, up[1]), scale(up, f[1])),
            false => f,
        };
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
            let half = wide.min(t - times[0]).min(times[n - 1] - t) + 1e-9;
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
fn aim(
    s: &Carried,
    m: &Measured,
    (mid, faces): (V3, Q),
    (long, t): (f64, f64),
    world: &[M4],
    near: f64,
) -> Aim {
    let mut table = s.table(t, near);
    let butt = s.butt(t);
    let strikes = butt.map_or(0.0, |b| {
        ease((b.0 - 0.25) / 0.2) * ease((0.95 - b.0) / 0.37)
    });
    if let Some((u, _)) = butt {
        // Back over the shoulder, and round (or down) with the end one holds it by.
        let (back, there) = struck_with(s.kind);
        let wind = ease(u / 0.25) * ease((1.0 - u) / 0.25);
        table = table.mix(&back, wind).mix(&there, strikes);
    }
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
    let state = s.state(t);
    // What goes with the body, from where it is at rest.
    let since = |on: usize| m_mul(&world[on], &m_inverse(&m.rest[on]).unwrap_or(M_ID));
    // Kicked back and up.
    let kick = s.kick(t);
    let jump = [10.0, 5.0, 0.0, 0.0, 0.0][s.kind] * kick;
    // Up or down the stairs it aims along them.
    let pitch = clear::at(&s.climbs, t) * (1.0 - near).max(0.0);
    let mut turn = q_axis_angle(right, jump + pitch);
    let mut shift = scale(front, -0.07 * long * kick);
    let change = s.change(t);
    if let Some(u) = change {
        // Brought in, muzzle up and the magazine to the other hand.
        let w = gear::tilt(u);
        let side = q_lerp(QI, turn_to([0.0, 1.0, 0.0], right), 0.3 * w);
        turn = q_mul(side, q_mul(q_axis_angle(right, 16.0 * w), turn));
        let by = if s.kind == 0 {
            [-0.28, 0.02, -0.14]
        } else {
            [-0.06, 0.06, -0.16]
        };
        shift = add(shift, scale(see(by), long * w));
    }
    let dir = |v: V3| q_rot(turn, see(v));
    let rest_at = match pitch == 0.0 {
        true => see(table.right.at),
        false => q_rot(q_axis_angle(right, pitch), see(table.right.at)),
    };
    let mut held = add(add(mid, scale(rest_at, long)), shift);
    if let (Some((_, Some(to))), Some(gun)) = (butt, s.things.first()) {
        // As far as the arms go to whom it is for.
        let end = match s.kind {
            0 => held,
            _ => sub(held, scale(norm(dir(table.way)), gun.behind)),
        };
        let by = sub(to, end);
        let far = len(by).max(1e-9);
        held = add(held, scale(by, strikes * far.min(0.45 * long) / far));
    }
    let (way, up) = (norm(dir(table.way)), norm(dir(table.up)));
    // On its way from the body it goes out first, then round to where it is held.
    let drawn = |k: usize, at: V3, (way, up): (V3, V3)| -> (V3, V3, V3, Q) {
        let x = state.up;
        let Some(w) = s.worn.get(k).filter(|_| x < 1.0) else {
            return (at, way, up, QI);
        };
        let now = since(w.on);
        let (from, way0, up0) = (
            m_point(&now, w.grip),
            norm(m_dir(&now, w.way)),
            norm(m_dir(&now, w.up)),
        );
        let via = add(from, scale(see(w.off), long));
        let p = lerp(lerp(from, via, x), lerp(via, at, x), x);
        let x = ease((x - 0.12) / 0.88);
        let by = square((way, up), (see(w.by.0), see(w.by.1)));
        let back = square((way, up), (way0, up0));
        let q = q_lerp(q_lerp(back, by, x), q_lerp(by, QI, x), x);
        (p, q_rot(q, way), q_rot(q, up), q)
    };
    let (grip, way, up, q) = drawn(0, held, (way, up));
    let turned = |v: V3| q_rot(q, dir(v));
    let mut things = Vec::new();
    let mut support = add(add(mid, scale(see(table.left.at), long)), shift);
    let mut left = (dir(table.left.along), dir(table.left.palm));
    if s.kind == 0 {
        // The other hand round the first.
        support = add(grip, scale(see([0.03, -0.05, -0.05]), long));
    }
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
    let (r, l) = (usize::from(!s.left), usize::from(s.left));
    let by = |side: usize| if state.held { By::Hand(side) } else { By::Body };
    let slack = 1.0 - ease(state.up / 0.5);
    let mut elbows = [table.right.elbow, table.left.elbow];
    for (k, elbow) in elbows.iter_mut().enumerate() {
        if let Some(w) = s.worn.get(k).filter(|_| k == 0 || s.kind == 3) {
            *elbow = lerp(w.elbow, *elbow, state.up);
        }
    }
    for (k, thing) in s.things.iter().enumerate() {
        let worn = || {
            let w = s.worn.get(k)?;
            Some(m_mul(&since(w.on), &thing.placed(w.grip, (w.way, w.up))))
        };
        things.push(match k {
            0 => Put {
                node: thing.node,
                place: if state.held {
                    thing.placed(grip, (way, up))
                } else {
                    worn().unwrap_or(thing.rest)
                },
                by: by(r),
                slack,
            },
            _ if s.kind <= 1 => {
                let gun = &s.things[0];
                let at = match state.held {
                    true => gun.placed(grip, (way, up)),
                    false => things.first().map_or(M_ID, |p: &Put| p.place),
                };
                let on = m_mul(
                    &m_mul(&at, &m_inverse(&gun.rest).unwrap_or(M_ID)),
                    &thing.rest,
                );
                Put {
                    node: thing.node,
                    place: on,
                    by: By::Gun(gun.node, at),
                    slack: 0.0,
                }
            }
            _ => {
                let out = norm(add(scale(front, 1.0), scale(right, -0.15)));
                // Clear of the knuckles.
                let clear = if m.arms[l].hand.is_some() { 0.12 } else { 0.06 };
                let up = [0.0, 1.0, 0.0];
                let at = add(support, scale(front, clear * long));
                let (at, out, up, q) = drawn(1, at, (out, up));
                support = sub(at, scale(q_rot(q, front), clear * long));
                // On the back it is taken by its rim.
                let rim = scale(q_rot(q, right), (1.0 - state.up) * thing.wide);
                support = add(support, rim);
                left = (q_rot(q, left.0), q_rot(q, left.1));
                Put {
                    node: thing.node,
                    place: if state.held {
                        thing.placed(at, (out, up))
                    } else {
                        worn().unwrap_or(thing.rest)
                    },
                    by: by(l),
                    slack,
                }
            }
        });
    }
    if let Some(u) = change {
        // The end of the magazine, or of the handle, or where one would be.
        let gun = s.things.first().map(|g| {
            let now = m_mul(
                &g.placed(grip, (way, up)),
                &m_inverse(&g.rest).unwrap_or(M_ID),
            );
            (now, g)
        });
        let end = match (&gun, s.things.get(1)) {
            (Some((now, _)), Some(mag)) => m_point(now, mag.grip),
            (Some((_, g)), None) if s.kind == 0 => add(grip, scale(up, -0.8 * g.wide)),
            (Some((_, g)), None) => add(
                add(grip, scale(way, 0.24 * g.ahead)),
                scale(up, -0.9 * g.wide),
            ),
            _ => add(grip, scale(up, -0.12 * long)),
        };
        let belt = m_point(&since(m.body), s.belt);
        let at = gear::fetch(u, support, end, scale(up, -0.2 * long), belt);
        if let (true, Some(p)) = (gear::out(u), things.get_mut(1)) {
            p.place = m_mul(&m_trs(sub(at, end), QI, [1.0; 3]), &p.place);
            p.by = By::Hand(l);
        }
        support = at;
        let w = gear::tilt(u);
        let cup = (add(scale(right, 0.8), scale(way, 0.5)), up);
        left = (
            lerp(norm(left.0), norm(cup.0), w),
            lerp(norm(left.1), cup.1, w),
        );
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
    let a = hand(
        &m.arms[r],
        grip,
        (turned(table.right.along), turned(table.right.palm)),
        elbows[0],
    );
    let b = hand(&m.arms[l], support, left, elbows[1]);
    let w = state.arms;
    Aim {
        hands: if s.left { [a, b] } else { [b, a] },
        reach: if s.left { w } else { [w[1], w[0]] },
        things,
    }
}

/// Between the shoulders, and how far an arm reaches.
fn shoulders(m: &Measured, world: &[M4]) -> (V3, f64) {
    let rest = |i: usize, p: V3| m_point(&m_inverse(&m.rest[i]).unwrap_or(M_ID), p);
    // A shoulder goes with what it hangs from, not with the arm.
    let top = |g: &Grasp| m_point(&world[g.upper], rest(g.upper, g.top));
    let mid = scale(add(top(&m.arms[0]), top(&m.arms[1])), 0.5);
    let reach = |g: &Grasp| len(sub(g.mid, g.top)) + len(sub(g.tip, g.mid));
    (mid, reach(&m.arms[0]).min(reach(&m.arms[1])))
}

/// Where a hand is, as a goal for it to stay there.
fn goal_of(m: &Measured, g: &Grasp, world: &[M4]) -> Goal {
    let rest = |i: usize, p: V3| m_point(&m_inverse(&m.rest[i]).unwrap_or(M_ID), p);
    let on = |i: usize, p: V3| m_point(&world[i], rest(i, p));
    let last = g.hand.or(g.lower).unwrap_or(g.upper);
    let back = m_inverse(&m.rest[last]).unwrap_or(M_ID);
    let (top, mid) = (on(g.upper, g.top), on(g.lower.unwrap_or(g.upper), g.mid));
    let at = on(last, g.tip);
    // The elbow stays on its side of the line from shoulder to hand.
    let half = scale(add(top, at), 0.5);
    let out = add(sub(mid, half), [0.0, -0.02 * len(sub(at, top)), 0.0]);
    Goal {
        at,
        turn: m_decompose(&m_mul(&world[last], &back)).1,
        elbow: norm(out),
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
    opens: &[Option<(f64, Goal)>; 2],
) {
    if all.is_empty() {
        return;
    }
    let world = worlds(nodes, local);
    let (mid, long) = shoulders(m, &world);
    let aims: Vec<(Aim, f64, &Carried)> = all
        .iter()
        .map(|(s, w)| {
            (
                aim(s, m, (mid, yaw(faces)), (long, t), &world, s.drawn_in(t)),
                *w,
                *s,
            )
        })
        .collect();
    let sum: f64 = aims.iter().map(|a| a.1).sum();
    let taken = aims.iter().map(|a| a.2.taken(t) * a.1 / sum).sum::<f64>();
    let mut whole = [0.0; 2];
    for (k, g) in m.arms.iter().enumerate() {
        let mut goal: Option<Goal> = None;
        let mut so_far = 0.0;
        for (a, w, _) in &aims {
            let w = w * a.reach[k];
            if w <= 1e-9 {
                continue;
            }
            so_far += w;
            let (h, x) = (a.hands[k], w / so_far);
            goal = Some(goal.map_or(h, |g| Goal {
                at: lerp(g.at, h.at, x),
                turn: q_lerp(g.turn, h.turn, x),
                elbow: norm(lerp(g.elbow, h.elbow, x)),
            }));
        }
        // A hand at a door is where the door wants it.
        let goal = match (goal, &opens[k]) {
            (Some(g), Some((w, o))) => Some(Goal {
                at: lerp(g.at, o.at, *w),
                turn: q_lerp(g.turn, o.turn, *w),
                elbow: norm(lerp(g.elbow, o.elbow, *w)),
            }),
            (g, _) => g,
        };
        if let Some(goal) = goal {
            whole[k] = so_far.min(1.0) * (1.0 - taken);
            arm(nodes, local, m, g, &goal, whole[k]);
        }
    }
    // The weapon is where the hand that has it is.
    let now = worlds(nodes, local);
    let mut done: Vec<(usize, M4)> = Vec::new();
    for node in aims.iter().flat_map(|a| a.0.things.iter().map(|p| p.node)) {
        if done.iter().any(|d| d.0 == node) {
            continue;
        }
        let mut place: Option<(M4, f64)> = None;
        for (a, w, _) in &aims {
            let Some(p) = a.things.iter().find(|p| p.node == node) else {
                continue;
            };
            // Two places are mixed about where the hand has the thing, not about the origin of its
            // node, which may be anywhere: so it stays in the hand on the way.
            let side = match p.by {
                By::Hand(side) => side,
                _ => 1,
            };
            let grip = m_point(&m_inverse(&p.place).unwrap_or(M_ID), a.hands[side].at);
            let one = match p.by {
                By::Body => p.place,
                By::Gun(gun, meant) => {
                    let is = done.iter().find(|d| d.0 == gun).map_or(meant, |d| d.1);
                    m_mul(&m_mul(&is, &m_inverse(&meant).unwrap_or(M_ID)), &p.place)
                }
                By::Hand(side) => {
                    // As the hand has it when all is as told.
                    let (g, h) = (&m.arms[side], &a.hands[side]);
                    let hand = m_mul(
                        &m_trs(h.at, h.turn, [1.0; 3]),
                        &m_trs(scale(g.tip, -1.0), QI, [1.0; 3]),
                    );
                    let own = m_mul(&m_inverse(&hand).unwrap_or(M_ID), &p.place);
                    let last = g.hand.or(g.lower).unwrap_or(g.upper);
                    let back = m_inverse(&m.rest[last]).unwrap_or(M_ID);
                    let there = m_mul(&m_mul(&now[last], &back), &own);
                    let tip = m_point(&now[last], m_point(&back, g.tip));
                    let lacks = scale(sub(h.at, tip), p.slack * whole[side]);
                    let there = m_mul(&m_trs(lacks, QI, [1.0; 3]), &there);
                    match g.hand {
                        Some(_) => there,
                        None => super::hold::mix(&there, &p.place, whole[side], grip),
                    }
                }
            };
            place = Some(match place {
                None => (one, *w),
                Some((m0, v)) => (super::hold::mix(&m0, &one, w / (v + w), grip), v + w),
            });
        }
        if let Some((place, _)) = place {
            let now = worlds(nodes, local);
            set(nodes, local, &now, node, place);
            done.push((node, place));
        }
    }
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
            let twist = (twist + 540.0).rem_euclid(360.0) - 180.0;
            // Less again past a quarter, or it would not know which way round at a half.
            twist.signum() * twist.abs().min(180.0 - twist.abs())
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
