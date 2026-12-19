// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Four-legged figures: horses, wolves and other beasts. They walk, trot and gallop with each
//! hoof planted where it lands, and have moves of their own (bite, rear, graze, howl...).
//!
//! The body hangs between two pairs of legs. Shoulders and hips each ride at the height their
//! own standing legs allow, so the back tilts by itself on slopes and stairs and rocks in a
//! gallop. Frame and units are as in `act`: the body's parent, file axes, leg lengths.

use crate::act::through;
use crate::anim::{about, Curve};
use crate::climb::{place, ride, swing, Leg, FINE};
use crate::lang::Joint;
use crate::math::*;
use std::sync::Arc;

/// How a beast gets along.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pace {
    Walk,
    Trot,
    Gallop,
}

/// Legs in the order the rest of this file uses them: left fore, right fore, left hind, right hind.
struct Gait {
    /// When in the stride each leg is right below the body.
    phase: [f64; 4],
    /// How long a foot stays down either side of that moment.
    half: f64,
    /// Length of a stride in leg lengths, and its time in seconds.
    stride: f64,
    seconds: f64,
    /// How high the feet are lifted, and how much shoulders and hips spring in the air.
    clear: f64,
    spring: f64,
    /// Nods of the head per stride and their size; how far the tail is held up.
    nods: f64,
    nod: f64,
    tail: f64,
}

impl Pace {
    fn gait(self) -> Gait {
        match self {
            // Left hind, left fore, right hind, right fore: three feet down at most times.
            Pace::Walk => Gait {
                phase: [0.25, 0.75, 0.0, 0.5],
                half: 0.31,
                stride: 1.05,
                seconds: 1.1,
                clear: 0.1,
                spring: 0.0,
                nods: 2.0,
                nod: 4.0,
                tail: 0.0,
            },
            // Diagonal pairs.
            Pace::Trot => Gait {
                phase: [0.0, 0.5, 0.5, 0.0],
                half: 0.22,
                stride: 1.9,
                seconds: 0.62,
                clear: 0.17,
                spring: 0.03,
                nods: 2.0,
                nod: 2.0,
                tail: 12.0,
            },
            // Hind feet, then fore feet, then all in the air.
            Pace::Gallop => Gait {
                phase: [0.42, 0.54, 0.0, 0.12],
                half: 0.15,
                stride: 3.0,
                seconds: 0.48,
                clear: 0.22,
                spring: 0.1,
                nods: 1.0,
                nod: 9.0,
                tail: 35.0,
            },
        }
    }

    /// Seconds a stride takes when the script does not say.
    pub fn seconds(self) -> f64 {
        self.gait().seconds
    }

    /// Strides to cover `distance` on legs of length `leg`, getting going and stopping included.
    pub fn strides(self, distance: f64, leg: f64) -> f64 {
        let n = distance / (self.gait().stride * leg).max(1e-9);
        (n - 0.1).ceil().clamp(1.0, 10_000.0) + 1.0
    }
}

// What a key pose can set (see `act`).
/// Shoulders and hips: up from their place.
const FORE: usize = 0;
const HIND: usize = 1;
/// The whole body: forward, turned left, rolled onto its side, reared up about the hips.
const FWD: usize = 2;
const TURN: usize = 3;
const ROLL: usize = 4;
const REAR: usize = 5;
/// 1: the fore feet, or all feet, go with the body instead of standing.
const PAWS: usize = 6;
const LOOSE: usize = 7;
/// Feet drawn up to the body when they go with it.
const TUCK: usize = 8;
/// Neck and head bent down; tail up and to the side.
const NECK: usize = 9;
const NOD: usize = 10;
const TAIL: usize = 11;
const WAG: usize = 12;
/// Feet off their place, forward and up: left fore, right fore, both hind.
const L_PAW: usize = 13;
const R_PAW: usize = 15;
const FEET: usize = 17;
const N: usize = 19;

type Key = (f64, &'static [(usize, f64)]);

pub struct Action {
    pub names: &'static [&'static str],
    pub seconds: f64,
    pub loops: bool,
    pub travel: bool,
    air: Option<(f64, f64)>,
    keys: &'static [Key],
}

const STILL: Action = Action {
    names: &[],
    seconds: 1.0,
    loops: false,
    travel: false,
    air: None,
    keys: &[],
};

pub const ACTIONS: &[Action] = &[
    Action {
        names: &["bekle", "idle", "nefes"],
        seconds: 4.0,
        loops: true,
        keys: &[
            (
                0.25,
                &[
                    (FORE, -0.012),
                    (HIND, -0.02),
                    (NECK, 3.0),
                    (NOD, 4.0),
                    (WAG, 18.0),
                ],
            ),
            (0.5, &[(FORE, 0.0), (HIND, 0.0), (NECK, 0.0), (NOD, 0.0)]),
            (
                0.75,
                &[(FORE, -0.012), (HIND, -0.005), (NECK, 2.0), (WAG, -18.0)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Crouches, springs at something in front of it and bites.
        names: &["saldir", "bite", "vur", "attack", "isir", "punch"],
        seconds: 0.8,
        keys: &[
            (
                0.28,
                &[
                    (FORE, -0.26),
                    (HIND, -0.16),
                    (FWD, -0.22),
                    (NECK, 14.0),
                    (NOD, -10.0),
                    (TAIL, 15.0),
                ],
            ),
            (
                0.4,
                &[
                    (L_PAW, 0.2),
                    (L_PAW + 1, 0.16),
                    (R_PAW, 0.15),
                    (R_PAW + 1, 0.12),
                ],
            ),
            (
                0.5,
                &[
                    (FORE, -0.04),
                    (HIND, -0.14),
                    (FWD, 0.36),
                    (NECK, -10.0),
                    (NOD, -18.0),
                    (L_PAW, 0.42),
                    (L_PAW + 1, 0.0),
                    (R_PAW, 0.34),
                    (R_PAW + 1, 0.0),
                ],
            ),
            (0.6, &[(NECK, 12.0), (NOD, 22.0), (FORE, -0.12)]),
            (0.68, &[]),
            (
                0.84,
                &[
                    (L_PAW, 0.18),
                    (L_PAW + 1, 0.1),
                    (R_PAW, 0.15),
                    (R_PAW + 1, 0.1),
                    (FWD, 0.1),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["sahlan", "rear"],
        seconds: 1.8,
        keys: &[
            (
                0.16,
                &[(FORE, -0.14), (HIND, -0.22), (NECK, 8.0), (TAIL, 10.0)],
            ),
            (
                0.4,
                &[
                    (FORE, 0.0),
                    (HIND, -0.14),
                    (REAR, 50.0),
                    (PAWS, 1.0),
                    (TUCK, 0.3),
                    (NECK, 22.0),
                    (NOD, 12.0),
                    (TAIL, 30.0),
                ],
            ),
            (0.5, &[(TUCK, 0.5), (REAR, 54.0)]),
            (0.6, &[(TUCK, 0.3), (REAR, 50.0)]),
            (
                0.82,
                &[
                    (REAR, 0.0),
                    (PAWS, 0.0),
                    (TUCK, 0.0),
                    (FORE, -0.16),
                    (HIND, -0.06),
                    (NOD, 14.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["sarsil", "hit", "hurt"],
        seconds: 0.5,
        keys: &[
            (
                0.2,
                &[
                    (FORE, -0.08),
                    (HIND, -0.18),
                    (FWD, -0.16),
                    (TURN, 7.0),
                    (NECK, -14.0),
                    (NOD, -14.0),
                    (TAIL, -10.0),
                ],
            ),
            (0.55, &[(FWD, -0.05), (TURN, 2.0), (NECK, 8.0), (NOD, 6.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // The fore legs give way, then it goes over onto its side.
        names: &["ol", "die", "dus", "death", "fall"],
        seconds: 1.4,
        keys: &[
            (
                0.14,
                &[(FORE, -0.1), (HIND, -0.04), (NECK, -14.0), (NOD, -8.0)],
            ),
            (
                0.36,
                &[
                    (FORE, -0.5),
                    (HIND, -0.22),
                    (NECK, 18.0),
                    (NOD, 15.0),
                    (ROLL, 10.0),
                ],
            ),
            // Let go of the ground before going over.
            (0.48, &[(ROLL, 32.0), (LOOSE, 1.0), (TUCK, 0.25)]),
            (
                0.62,
                &[
                    (ROLL, 90.0),
                    (FORE, -0.36),
                    (HIND, -0.36),
                    (LOOSE, 1.0),
                    (TUCK, 0.25),
                    (NECK, 8.0),
                ],
            ),
            (0.7, &[(ROLL, 85.0)]),
            (0.8, &[(ROLL, 90.0), (TUCK, 0.1), (NOD, 5.0)]),
            (1.0, &[(TUCK, 0.06)]),
        ],
        ..STILL
    },
    Action {
        names: &["ye", "eat", "graze", "otla"],
        seconds: 3.0,
        keys: &[
            (
                0.25,
                &[
                    (FORE, -0.16),
                    (HIND, -0.02),
                    (NECK, 62.0),
                    (NOD, 12.0),
                    (WAG, 12.0),
                ],
            ),
            (0.35, &[(NOD, 22.0)]),
            (0.44, &[(NOD, 8.0), (WAG, -12.0)]),
            (0.53, &[(NOD, 22.0)]),
            (0.62, &[(NOD, 8.0), (WAG, 12.0)]),
            (0.72, &[(NOD, 18.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Sits back and lifts its head to the sky.
        names: &["ulu", "howl"],
        seconds: 2.6,
        keys: &[
            (0.1, &[(NECK, 12.0), (NOD, 10.0), (HIND, -0.1)]),
            (
                0.32,
                &[
                    (HIND, -0.42),
                    (FWD, -0.06),
                    (NECK, -34.0),
                    (NOD, -38.0),
                    (TAIL, -8.0),
                ],
            ),
            (0.5, &[(NOD, -44.0)]),
            (0.72, &[(NOD, -38.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["atla", "leap", "sicra"],
        seconds: 1.0,
        travel: true,
        air: Some((0.32, 0.7)),
        keys: &[
            (0.18, &[(FORE, -0.16), (HIND, -0.34), (NECK, 8.0)]),
            // The fore feet leave the ground first.
            (
                0.25,
                &[(FORE, -0.12), (HIND, -0.28), (PAWS, 1.0), (TUCK, 0.26)],
            ),
            (
                0.32,
                &[
                    (FORE, 0.0),
                    (HIND, -0.02),
                    (REAR, 10.0),
                    (NECK, -6.0),
                    (TAIL, 20.0),
                ],
            ),
            (
                0.48,
                &[
                    (REAR, 3.0),
                    (PAWS, 0.0),
                    (TUCK, 0.0),
                    (L_PAW, 0.34),
                    (L_PAW + 1, 0.4),
                    (R_PAW, 0.26),
                    (R_PAW + 1, 0.46),
                    (FEET, -0.3),
                    (FEET + 1, 0.26),
                    (TAIL, 35.0),
                ],
            ),
            (
                0.7,
                &[
                    (REAR, 0.0),
                    (FORE, -0.05),
                    (HIND, -0.05),
                    (L_PAW, 0.0),
                    (L_PAW + 1, 0.0),
                    (R_PAW, 0.0),
                    (R_PAW + 1, 0.0),
                    (FEET, 0.0),
                    (FEET + 1, 0.0),
                ],
            ),
            (
                0.8,
                &[(FORE, -0.3), (HIND, -0.2), (NECK, 14.0), (TAIL, 10.0)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
];

/// The move with this (folded) name.
pub fn find(name: &str) -> Option<usize> {
    ACTIONS.iter().position(|a| a.names.contains(&name))
}

impl Action {
    /// Stays as it ended (lying on its side) instead of coming back to standing.
    pub fn stays(&self) -> bool {
        self.names[0] == "ol"
    }

    fn pose(&self, u: f64) -> [f64; N] {
        let mut times = vec![0.0];
        let mut poses = vec![[0.0; N]];
        for (t, set) in self.keys {
            let mut p = *poses.last().expect("starts standing");
            if *t >= 1.0 && !self.stays() {
                p = [0.0; N];
            }
            for &(c, v) in *set {
                p[c] = v;
            }
            times.push(*t);
            poses.push(p);
        }
        std::array::from_fn(|c| through(&times, &|i| poses[i][c], u.clamp(0.0, 1.0)))
    }

    fn flight(&self, u: f64) -> (f64, f64) {
        let Some((a, b)) = self.air else {
            return (0.0, 0.0);
        };
        let p = ((u - a) / (b - a)).clamp(0.0, 1.0);
        (p, 4.0 * p * (1.0 - p))
    }
}

/// A four-legged figure measured at rest.
#[derive(Debug, Clone)]
pub(crate) struct Build {
    pub front: V3,
    /// Left fore, right fore, left hind, right hind.
    pub legs: Vec<Leg>,
    /// Middle of the shoulders and of the hips.
    pub fore: V3,
    pub hind: V3,
    pub leg: f64,
    pub floor: f64,
    pub has_neck: bool,
    /// Corners of the parts, each with the leg part it belongs to (`None`: the body).
    pub shape: Vec<(Option<Joint>, V3)>,
}

/// A planted foot, from stride `land` to `lift`. `at` is on the ground along the path, or for a
/// beast that stays in place the moment (in strides) the foot is right below the body.
#[derive(Debug, Clone)]
struct Hold {
    land: f64,
    lift: f64,
    mid: f64,
    at: V3,
}

#[derive(Debug)]
pub(crate) struct Going {
    pace: Pace,
    strides: f64,
    /// `None`: in place, as on a treadmill.
    path: Option<(Arc<Curve>, V3)>,
    /// In place but stepping on the spot, standing at the start and the end, as it turns round
    /// (`dön`) rather than walking a treadmill: how far round it turns, in degrees.
    spot: bool,
    spin: f64,
    holds: Vec<Vec<Hold>>,
    /// Heights of shoulders and hips, `FINE` to a stride (one stride only when in place).
    fore: Vec<f64>,
    hind: Vec<f64>,
    /// The steps are too long for the legs.
    pub stretched: bool,
}

#[derive(Debug)]
pub(crate) enum Doing {
    Going(Going),
    Act {
        action: usize,
        height: f64,
        left: bool,
    },
}

/// A beast doing something.
#[derive(Debug)]
pub(crate) struct Beast {
    pub build: Build,
    pub doing: Doing,
}

/// Where everything is at one moment.
struct Pose {
    body: M4,
    legs: Vec<(Q, f64)>,
    neck: f64,
    nod: f64,
    tail: (f64, f64),
}

impl Going {
    /// How far along (0..1) after `c` strides: it gets going over the first and stops over the last.
    fn distance(&self, c: f64) -> f64 {
        let n = self.strides;
        let c = c.clamp(0.0, n);
        let d = if c < 1.0 {
            0.5 * c * c
        } else if c > n - 1.0 {
            n - 1.0 - 0.5 * (n - c) * (n - c)
        } else {
            c - 0.5
        };
        d / (n - 1.0)
    }

    /// How fast it goes (0..1 of full speed) after `c` strides.
    fn speed(&self, c: f64) -> f64 {
        match self.ends() {
            true => c.min(self.strides - c).clamp(0.0, 1.0),
            false => 1.0,
        }
    }

    /// It starts and ends standing: on a way, or stepping on the spot.
    fn ends(&self) -> bool {
        self.path.is_some() || self.spot
    }

    pub fn new(
        b: &Build,
        pace: Pace,
        strides: u32,
        path: Option<(Arc<Curve>, V3)>,
        spin: f64,
    ) -> Going {
        let spot = spin != 0.0;
        let g = pace.gait();
        let n = strides as f64;
        let mut go = Going {
            pace,
            strides: n,
            spot: spot && path.is_none(),
            spin: if path.is_none() { spin } else { 0.0 },
            path,
            holds: Vec::new(),
            fore: Vec::new(),
            hind: Vec::new(),
            stretched: false,
        };
        // How long a foot stays where it stood before its first step, for a leg of this phase.
        let wait = |phase: f64| {
            let early = phase + g.half - 1.0;
            if early > 0.0 {
                early
            } else {
                phase + g.half
            }
        };
        for (leg, phase) in b.legs.iter().zip(g.phase) {
            let hold = |mid: f64, land: f64, lift: f64| Hold {
                land,
                lift,
                mid,
                at: match &go.path {
                    Some((c, pivot)) => {
                        let s = go.distance(mid);
                        if mid <= 0.0 || mid >= n {
                            // Standing at the ends, as at rest.
                            m_point(&place(c, *pivot, s, c.at(s).0[1]), leg.foot)
                        } else {
                            // A long body: the fore feet are on ground the middle has yet to
                            // reach. Each foot has the height (and the step) of its own spot.
                            let there = c.further(s, dot(sub(leg.foot, *pivot), b.front));
                            let (spot, y) = c.foothold(there, leg.half_foot);
                            let s = s + spot - there;
                            m_point(&place(c, *pivot, s, y), leg.foot)
                        }
                    }
                    None => leg.foot,
                },
            };
            let mids = (-1..=strides as i64 + 1).map(|j| phase + j as f64);
            let steps = mids.map(|m| hold(m, m - g.half, m + g.half));
            let list = if go.ends() {
                let first = wait(phase);
                let last = n - wait((1.0 - phase).fract());
                let mut l = vec![hold(0.0, 0.0, first)];
                l.extend(steps.filter(|h| h.land > first + 1e-9 && h.lift < last - 1e-9));
                l.push(hold(n, last, n));
                l
            } else {
                steps.collect()
            };
            go.holds.push(list);
        }
        let (fore, a) = go.heights(b, 0, &g);
        let (hind, c) = go.heights(b, 2, &g);
        (go.fore, go.hind, go.stretched) = (fore, hind, a || c);
        go
    }

    /// Where the foot of leg `k` is after `c` strides, as the body sees it on flat ground (its
    /// own spot on the path taken out).
    fn foot(&self, b: &Build, k: usize, c: f64) -> V3 {
        let g = self.pace.gait();
        let leg = &b.legs[k];
        let holds = &self.holds[k];
        let i = holds.partition_point(|h| h.land <= c).max(1) - 1;
        // In place the ground runs back under the body.
        // Turning round on the spot, a planted foot stays where it is on the ground: as the body
        // sees it, it goes round the other way.
        let round = |c: f64| {
            let x = (c / self.strides).clamp(0.0, 1.0);
            self.spin * x * x * (3.0 - 2.0 * x)
        };
        let middle = scale(add(b.fore, b.hind), 0.5);
        let at = |h: &Hold, c: f64| match self.ends() {
            true if self.spot => {
                let q = q_axis_angle(
                    [0.0, 1.0, 0.0],
                    round(h.mid.clamp(0.0, self.strides)) - round(c),
                );
                add(middle, q_rot(q, sub(h.at, middle)))
            }
            true => h.at,
            false => add(h.at, scale(b.front, (h.mid - c) * g.stride * b.leg)),
        };
        let a = &holds[i];
        let p = match holds.get(i + 1).filter(|_| c > a.lift) {
            Some(n) => {
                let v = (c - a.lift) / (n.land - a.lift);
                let (from, to) = (at(a, c), at(n, c));
                let mut p = swing(from, to, v, leg.length(), g.clear);
                if self.spot {
                    // A short step round still lifts the foot as high as a long one.
                    let far = len([to[0] - from[0], 0.0, to[2] - from[2]]);
                    let short = 1.0 - (far / (0.3 * leg.length())).min(1.0);
                    p[1] += leg.length() * g.clear * short * 4.0 * v * (1.0 - v);
                }
                p
            }
            None => at(a, c),
        };
        match &self.path {
            Some((path, pivot)) => {
                let s = self.distance(c);
                let root = place(path, *pivot, s, path.at(s).0[1]);
                m_point(&m_inverse(&root).unwrap_or(M_ID), p)
            }
            None => p,
        }
    }

    /// How far through its swing leg `k` is at `u`: 0 while it stands, 1 at the height of it.
    pub fn raised(&self, k: usize, u: f64) -> f64 {
        let c = u.clamp(0.0, 1.0) * self.strides;
        let c = if self.ends() { c } else { c.fract() };
        let holds = &self.holds[k];
        let i = holds.partition_point(|h| h.land <= c).max(1) - 1;
        match holds.get(i + 1).filter(|_| c > holds[i].lift) {
            Some(b) => {
                let v = (c - holds[i].lift) / (b.land - holds[i].lift);
                4.0 * v * (1.0 - v)
            }
            None => 0.0,
        }
    }

    /// Heights of a pair of legs' joints over the way, and whether the legs are too short.
    fn heights(&self, b: &Build, pair: usize, g: &Gait) -> (Vec<f64>, bool) {
        let mut stretched = false;
        let looped = !self.ends();
        let total = if looped {
            FINE
        } else {
            self.strides as usize * FINE
        };
        let mut raw: Vec<Option<f64>> = (0..=total)
            .map(|i| {
                let c = i as f64 / FINE as f64;
                let mut top: Option<f64> = None;
                for k in [pair, pair + 1] {
                    if !self.holds[k].iter().any(|h| h.land <= c && c <= h.lift) {
                        continue;
                    }
                    let leg = &b.legs[k];
                    // Never quite straight on the way, so joints do not snap.
                    let ease = if looped {
                        1.0
                    } else {
                        (c.min(self.strides - c) / 0.15).min(1.0)
                    };
                    let l = leg.length() * (1.0 - 0.025 * ease);
                    let v = sub(self.foot(b, k, c), leg.hip);
                    let dx = dot(v, b.front);
                    stretched |= dx.abs() > 0.9 * l;
                    let dx = dx.clamp(-0.9 * l, 0.9 * l);
                    let y = v[1] + (l * l - dx * dx).sqrt();
                    top = Some(top.map_or(y, |t| t.min(y)));
                }
                top
            })
            .collect();
        let in_air: Vec<bool> = raw.iter().map(Option::is_none).collect();
        if looped {
            // Three strides in a row; the middle one knows what comes before and after.
            raw.pop();
            raw = [raw.clone(), raw.clone(), raw].concat();
            raw.push(raw[0]);
        }
        let mut y = ride(&raw);
        if looped {
            y = y[total..=2 * total].to_vec();
        }
        // A spring in the moments this pair of legs is in the air.
        let mut i = 0;
        while i <= total {
            if !in_air[i] {
                i += 1;
                continue;
            }
            // The stretch may run over the end of a looped stride.
            let (mut a, mut z) = (i as i64, i as i64);
            let air = |j: i64| {
                if looped {
                    in_air[j.rem_euclid(total as i64) as usize]
                } else {
                    (0..=total as i64).contains(&j) && in_air[j as usize]
                }
            };
            while air(a - 1) && z - a < total as i64 {
                a -= 1;
            }
            while air(z + 1) && z - a < total as i64 {
                z += 1;
            }
            while i <= total && in_air[i] {
                let p = (i as i64 - a + 1) as f64 / (z - a + 2) as f64;
                let c = i as f64 / FINE as f64;
                y[i] += g.spring * b.leg * 4.0 * p * (1.0 - p) * self.speed(c);
                i += 1;
            }
        }
        (y, stretched)
    }

    fn pose(&self, b: &Build, u: f64) -> Pose {
        let g = self.pace.gait();
        let mut c = u.clamp(0.0, 1.0) * self.strides;
        if !self.ends() {
            // Every stride the same, and the last moment the same as the first.
            c = c.fract();
        }
        let at = |v: &[f64]| {
            let x = c * FINE as f64;
            let i = (x as usize).min(v.len() - 2);
            v[i] + (v[i + 1] - v[i]) * (x - i as f64)
        };
        let (fore, hind) = (at(&self.fore), at(&self.hind));
        let body = b.back(fore, hind);
        let inv = m_inverse(&body).unwrap_or(M_ID);
        let legs = (0..4)
            .map(|k| b.legs[k].reach(b.front, m_point(&inv, self.foot(b, k, c))))
            .collect();
        let e = self.speed(c);
        let turn = std::f64::consts::TAU * c;
        // The head goes down as the fore feet land, and stays level when the back tilts.
        let nod = g.nod * e * (g.nods * turn - 1.0).sin();
        let tilt = ((fore - hind) / b.length())
            .clamp(-1.0, 1.0)
            .asin()
            .to_degrees();
        Pose {
            body,
            legs,
            neck: 0.5 * nod + 0.4 * tilt,
            nod: -0.3 * nod + 0.3 * tilt,
            tail: (g.tail * e * (1.0 + 0.2 * turn.sin()), 12.0 * e * turn.sin()),
        }
    }
}

impl Build {
    /// Distance between shoulders and hips.
    fn length(&self) -> f64 {
        dot(sub(self.fore, self.hind), self.front).abs().max(1e-6)
    }

    fn side(&self) -> V3 {
        cross(self.front, [0.0, 1.0, 0.0])
    }

    /// The body with its shoulders `fore` and its hips `hind` above their places.
    fn back(&self, fore: f64, hind: f64) -> M4 {
        let tilt = ((fore - hind) / self.length()).clamp(-1.0, 1.0).asin();
        let middle = scale(add(self.fore, self.hind), 0.5);
        let r = q_axis_angle(self.side(), tilt.to_degrees());
        m_mul(
            &m_trs([0.0, 0.5 * (fore + hind), 0.0], QI, [1.0; 3]),
            &about(middle, &m_trs([0.0; 3], r, [1.0; 3])),
        )
    }

    fn act(&self, action: &Action, height: f64, left: bool, u: f64) -> Pose {
        let p = action.pose(u);
        let flip = if left { -1.0 } else { 1.0 };
        let l = self.leg;
        let up = [0.0, 1.0, 0.0];
        let turn = |at: V3, q: Q| about(at, &m_trs([0.0; 3], q, [1.0; 3]));
        let middle = scale(add(self.fore, self.hind), 0.5);
        let lift = action.flight(u).1 * height;
        let shape = [
            turn(middle, q_axis_angle(up, flip * p[TURN])),
            turn(middle, q_axis_angle(self.front, flip * p[ROLL])),
            turn(self.hind, q_axis_angle(self.side(), p[REAR])),
            self.back(p[FORE] * l, p[HIND] * l),
        ]
        .iter()
        .fold(M_ID, |a, m| m_mul(&a, m));
        let at = |y: f64| {
            let t = add(scale(self.front, p[FWD] * l), [0.0, y, 0.0]);
            m_mul(&m_trs(t, QI, [1.0; 3]), &shape)
        };
        let mut body = at(lift);
        let inv = m_inverse(&body).unwrap_or(M_ID);
        let loose = p[LOOSE].clamp(0.0, 1.0);
        let legs: Vec<(Q, f64)> = self
            .legs
            .iter()
            .enumerate()
            .map(|(k, leg)| {
                let c = match (k, left) {
                    (0, false) | (1, true) => L_PAW,
                    (0, true) | (1, false) => R_PAW,
                    _ => FEET,
                };
                let free = if k < 2 { loose.max(p[PAWS]) } else { loose };
                let step = add(scale(self.front, p[c] * l), [0.0, p[c + 1] * l + lift, 0.0]);
                let ground = m_point(&inv, add(leg.foot, step));
                // Drawn up, and folded the way the leg bends.
                let tuck = p[TUCK] * l;
                let fold = scale(self.front, if k < 2 { 0.5 * tuck } else { 0.2 * tuck });
                let with_body = add(leg.foot, add(fold, [0.0, tuck, 0.0]));
                // From one to the other by the joints: a foot drawn through the air in between
                // would snap the leg straight on its way.
                let (a, b) = (
                    leg.reach(self.front, ground),
                    leg.reach(self.front, with_body),
                );
                let free = free.clamp(0.0, 1.0);
                (q_lerp(a.0, b.0, free), a.1 + (b.1 - a.1) * free)
            })
            .collect();
        let mut pose = Pose {
            body: at(0.0),
            legs,
            neck: p[NECK],
            nod: p[NOD],
            tail: (p[TAIL], flip * p[WAG]),
        };
        if loose > 0.0 {
            // Lying down: whatever is lowest touches the ground.
            let low = self
                .shape
                .iter()
                .map(|(j, q)| m_point(&m_mul(&pose.body, &self.limb(&pose, *j)), *q)[1])
                .fold(f64::INFINITY, f64::min);
            body = at((lift * (1.0 - loose) + (self.floor - low) * loose).max(self.floor - low));
        }
        pose.body = body;
        pose
    }

    /// How a leg part moves against the body.
    fn limb(&self, pose: &Pose, j: Option<Joint>) -> M4 {
        let turn = |at: V3, q: Q| about(at, &m_trs([0.0; 3], q, [1.0; 3]));
        let Some(j) = j else { return M_ID };
        let (k, lower) = leg_of(j);
        let leg = &self.legs[k];
        let hip = turn(leg.hip, pose.legs[k].0);
        if !lower {
            return hip;
        }
        let knee = q_axis_angle(self.side(), pose.legs[k].1);
        m_mul(&hip, &turn(leg.knee.unwrap_or(leg.hip), knee))
    }
}

/// Which leg a joint belongs to, and whether it is the lower one.
fn leg_of(j: Joint) -> (usize, bool) {
    match j {
        Joint::Arm(k) => (k, false),
        Joint::Forearm(k) => (k, true),
        Joint::Thigh(k) => (2 + k, false),
        Joint::Shin(k) => (2 + k, true),
        _ => (0, false),
    }
}

impl Beast {
    fn pose(&self, u: f64) -> Pose {
        match &self.doing {
            Doing::Going(g) => g.pose(&self.build, u),
            Doing::Act {
                action,
                height,
                left,
            } => self.build.act(&ACTIONS[*action], *height, *left, u),
        }
    }

    /// How far along its way it is (0..1).
    pub fn travel(&self, u: f64) -> f64 {
        match &self.doing {
            Doing::Going(g) => g.distance(u.clamp(0.0, 1.0) * g.strides),
            Doing::Act { action, .. } => ACTIONS[*action].flight(u).0,
        }
    }

    /// The body, relative to the spot it has travelled to.
    pub fn body(&self, u: f64) -> M4 {
        self.pose(u).body
    }

    /// Rotation of a joint about itself, in the frame of the figure at rest.
    pub fn joint(&self, u: f64, j: Joint) -> Q {
        let pose = self.pose(u);
        let side = self.build.side();
        match j {
            Joint::Neck => q_axis_angle(side, -pose.neck),
            Joint::Head if self.build.has_neck => q_axis_angle(side, -pose.nod),
            Joint::Head => q_axis_angle(side, -(pose.neck + pose.nod)),
            Joint::Tail => q_mul(
                q_axis_angle([0.0, 1.0, 0.0], pose.tail.1),
                q_axis_angle(side, -pose.tail.0),
            ),
            _ => {
                let (k, lower) = leg_of(j);
                if lower {
                    q_axis_angle(side, pose.legs[k].1)
                } else {
                    pose.legs[k].0
                }
            }
        }
    }
}
