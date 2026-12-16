// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Moves of a game character: idle, punch, slash, kick, block, hit, die, crouch, leap, roll,
//! wave, pick up. Each is a short table of key poses; curves run smoothly through them.
//!
//! A pose says what the body does and where the feet are. Hips and knees are worked out from
//! that, so feet that are on the ground stay put while the body moves over them.
//! Everything here is in the frame of the body's parent (file axes, +Y up), around the figure's
//! place at rest.

use crate::anim::about;
use crate::climb::Leg;
use crate::lang::Joint;
use crate::math::*;

// What a key pose can set. Lengths are in leg lengths, angles in degrees; whatever a key does
// not mention stays as it was in the key before. Written for a right-handed figure.
/// Body: down, forward, leaning forward, turned (right shoulder forward).
const DROP: usize = 0;
const FWD: usize = 1;
const LEAN: usize = 2;
const TURN: usize = 3;
/// 0: the feet are where the pose puts them on the ground. 1: they go with the body, which
/// rests on whatever part of it is lowest.
const LOOSE: usize = 4;
/// Knees drawn up towards the body, while loose.
const TUCK: usize = 5;
/// Arms: swung forward, lifted sideways, swung outward (once raised), elbow bent.
const R_ARM: usize = 6;
const L_ARM: usize = 10;
const SWING: usize = 0;
const SIDE: usize = 1;
const OUT: usize = 2;
const ELBOW: usize = 3;
/// Feet off their place: forward, up.
const R_FOOT: usize = 14;
const L_FOOT: usize = 16;
/// Head: nodding down, turned like the body.
const NOD: usize = 18;
const LOOK: usize = 19;
const N: usize = 20;

type Key = (f64, &'static [(usize, f64)]);

pub struct Action {
    /// Names without Turkish letters, the first one Turkish, the second English.
    pub names: &'static [&'static str],
    /// Natural length in seconds.
    pub seconds: f64,
    /// Plays over and over for as long as it is given.
    pub loops: bool,
    /// Can go somewhere; how far it goes (in leg lengths) when the script does not say.
    pub travel: Option<f64>,
    /// From when to when it is in the air.
    air: Option<(f64, f64)>,
    keys: &'static [Key],
}

const fn r(c: usize) -> usize {
    R_ARM + c
}
const fn l(c: usize) -> usize {
    L_ARM + c
}

const STILL: Action = Action {
    names: &[],
    seconds: 1.0,
    loops: false,
    travel: None,
    air: None,
    keys: &[],
};

pub const ACTIONS: &[Action] = &[
    Action {
        names: &["bekle", "idle", "nefes"],
        seconds: 3.0,
        loops: true,
        keys: &[
            (
                0.5,
                &[
                    (DROP, 0.025),
                    (LEAN, 2.0),
                    (NOD, 3.0),
                    (r(SWING), 4.0),
                    (r(SIDE), 6.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 4.0),
                    (l(SIDE), 6.0),
                    (l(ELBOW), 10.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["vur", "punch", "yumruk", "attack", "saldir"],
        seconds: 0.6,
        keys: &[
            (
                0.25,
                &[
                    (DROP, 0.07),
                    (TURN, -28.0),
                    (LOOK, 25.0),
                    (r(SWING), -30.0),
                    (r(ELBOW), 115.0),
                    (l(SWING), 50.0),
                    (l(ELBOW), 95.0),
                ],
            ),
            (
                0.45,
                &[
                    (FWD, 0.12),
                    (LEAN, 8.0),
                    (TURN, 32.0),
                    (LOOK, -28.0),
                    (r(SWING), 90.0),
                    (r(OUT), -25.0),
                    (r(ELBOW), 3.0),
                    (l(SWING), 25.0),
                    (l(ELBOW), 115.0),
                ],
            ),
            (0.55, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["savur", "slash", "kilic", "swing"],
        seconds: 0.8,
        keys: &[
            (
                0.32,
                &[
                    (DROP, 0.05),
                    (FWD, -0.05),
                    (LEAN, -8.0),
                    (TURN, -32.0),
                    (LOOK, 28.0),
                    (r(SWING), 150.0),
                    (r(OUT), 25.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 35.0),
                    (l(SIDE), 15.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (
                0.52,
                &[
                    (DROP, 0.16),
                    (FWD, 0.12),
                    (LEAN, 18.0),
                    (TURN, 30.0),
                    (LOOK, -22.0),
                    (r(SWING), 55.0),
                    (r(OUT), -40.0),
                    (r(ELBOW), 8.0),
                    (l(SWING), -25.0),
                ],
            ),
            (0.66, &[(r(SWING), 30.0), (r(OUT), -60.0), (TURN, 36.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["tekme", "kick", "tekmele"],
        seconds: 0.8,
        keys: &[
            (
                0.28,
                &[
                    (DROP, 0.05),
                    (LEAN, 4.0),
                    (R_FOOT, 0.12),
                    (R_FOOT + 1, 0.42),
                    (r(SWING), 20.0),
                    (r(SIDE), 15.0),
                    (r(ELBOW), 60.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 15.0),
                    (l(ELBOW), 70.0),
                ],
            ),
            (
                0.45,
                &[
                    (LEAN, -18.0),
                    (NOD, 12.0),
                    (R_FOOT, 0.98),
                    (R_FOOT + 1, 0.95),
                    (r(SWING), -30.0),
                    (l(SWING), 45.0),
                ],
            ),
            (0.55, &[]),
            (
                0.75,
                &[(LEAN, 0.0), (NOD, 0.0), (R_FOOT, 0.12), (R_FOOT + 1, 0.3)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["savun", "block", "blok", "guard"],
        seconds: 1.0,
        keys: &[
            (
                0.18,
                &[
                    (DROP, 0.12),
                    (LEAN, 8.0),
                    (NOD, 8.0),
                    (r(SWING), 70.0),
                    (r(OUT), -18.0),
                    (r(ELBOW), 85.0),
                    (l(SWING), 70.0),
                    (l(OUT), -18.0),
                    (l(ELBOW), 85.0),
                ],
            ),
            (0.75, &[]),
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
                    (DROP, 0.08),
                    (FWD, -0.14),
                    (LEAN, -20.0),
                    (TURN, 14.0),
                    (NOD, -22.0),
                    (r(SWING), 35.0),
                    (r(SIDE), 22.0),
                    (r(ELBOW), 35.0),
                    (l(SWING), 25.0),
                    (l(SIDE), 28.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.55, &[(LEAN, 6.0), (NOD, 8.0), (TURN, 4.0), (FWD, -0.04)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["ol", "die", "dus", "death", "fall"],
        seconds: 1.4,
        keys: &[
            (
                0.16,
                &[
                    (DROP, 0.1),
                    (LEAN, -12.0),
                    (NOD, -15.0),
                    (r(SWING), 30.0),
                    (r(SIDE), 20.0),
                    (r(ELBOW), 35.0),
                    (l(SWING), 40.0),
                    (l(SIDE), 25.0),
                    (l(ELBOW), 25.0),
                ],
            ),
            (
                0.4,
                &[
                    (DROP, 0.5),
                    (FWD, -0.2),
                    (LEAN, -38.0),
                    (NOD, 15.0),
                    (LOOSE, 0.0),
                ],
            ),
            (
                0.62,
                &[
                    (LEAN, -88.0),
                    (FWD, -0.45),
                    (LOOSE, 1.0),
                    (TUCK, 0.12),
                    (r(SWING), 10.0),
                    (r(SIDE), 60.0),
                    (l(SWING), 15.0),
                    (l(SIDE), 50.0),
                ],
            ),
            (0.7, &[(LEAN, -84.0), (NOD, 5.0)]),
            (
                0.82,
                &[
                    (LEAN, -90.0),
                    (NOD, 0.0),
                    (TUCK, 0.0),
                    (r(SWING), 0.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 0.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (1.0, &[(TURN, 14.0)]),
        ],
        ..STILL
    },
    Action {
        names: &["comel", "crouch", "duck", "egil"],
        seconds: 1.5,
        keys: &[
            (
                0.22,
                &[
                    (DROP, 0.45),
                    (FWD, -0.08),
                    (LEAN, 24.0),
                    (NOD, -14.0),
                    (r(SWING), 35.0),
                    (r(ELBOW), 55.0),
                    (l(SWING), 35.0),
                    (l(ELBOW), 55.0),
                ],
            ),
            (0.75, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["atla", "leap", "sicra"],
        seconds: 1.0,
        travel: Some(0.0),
        air: Some((0.34, 0.7)),
        keys: &[
            (
                0.2,
                &[
                    (DROP, 0.32),
                    (LEAN, 24.0),
                    (NOD, -12.0),
                    (r(SWING), -45.0),
                    (r(ELBOW), 15.0),
                    (l(SWING), -45.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (
                0.34,
                &[
                    (DROP, 0.0),
                    (LEAN, 6.0),
                    (NOD, 0.0),
                    (r(SWING), 120.0),
                    (l(SWING), 120.0),
                ],
            ),
            (
                0.52,
                &[
                    (R_FOOT, 0.18),
                    (R_FOOT + 1, 0.34),
                    (L_FOOT, 0.05),
                    (L_FOOT + 1, 0.28),
                    (LEAN, 10.0),
                    (r(SWING), 80.0),
                    (r(SIDE), 25.0),
                    (l(SWING), 80.0),
                    (l(SIDE), 25.0),
                ],
            ),
            (
                0.7,
                &[
                    (R_FOOT, 0.0),
                    (R_FOOT + 1, 0.0),
                    (L_FOOT, 0.0),
                    (L_FOOT + 1, 0.0),
                    (DROP, 0.06),
                ],
            ),
            (
                0.8,
                &[
                    (DROP, 0.34),
                    (LEAN, 26.0),
                    (NOD, -12.0),
                    (r(SWING), 25.0),
                    (l(SWING), 25.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["yuvarlan", "roll", "dodge"],
        seconds: 0.9,
        travel: Some(2.2),
        keys: &[
            (
                0.16,
                &[
                    (DROP, 0.5),
                    (FWD, 0.1),
                    (LEAN, 50.0),
                    (NOD, 35.0),
                    (r(SWING), 80.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 80.0),
                    (l(ELBOW), 70.0),
                ],
            ),
            (
                0.32,
                &[(LEAN, 115.0), (LOOSE, 1.0), (TUCK, 0.55), (NOD, 45.0)],
            ),
            (0.66, &[(LEAN, 290.0), (TUCK, 0.55)]),
            (
                0.82,
                &[
                    (LEAN, 378.0),
                    (DROP, 0.45),
                    (FWD, -0.05),
                    (LOOSE, 0.0),
                    (NOD, 0.0),
                    (r(SWING), 40.0),
                    (l(SWING), 40.0),
                ],
            ),
            (1.0, &[(LEAN, 360.0)]),
        ],
        ..STILL
    },
    Action {
        names: &["selamla", "wave", "greet", "el-salla"],
        seconds: 1.8,
        keys: &[
            (
                0.2,
                &[
                    (r(SWING), 85.0),
                    (r(OUT), 45.0),
                    (r(ELBOW), 100.0),
                    (LOOK, 8.0),
                    (DROP, 0.015),
                ],
            ),
            (0.32, &[(r(SIDE), 24.0)]),
            (0.44, &[(r(SIDE), -20.0)]),
            (0.56, &[(r(SIDE), 24.0)]),
            (0.68, &[(r(SIDE), -20.0)]),
            (0.8, &[(r(SIDE), 0.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["al", "pickup", "pick-up", "grab"],
        seconds: 1.5,
        keys: &[
            (
                0.35,
                &[
                    (DROP, 0.5),
                    (FWD, -0.1),
                    (LEAN, 55.0),
                    (NOD, -10.0),
                    (r(SWING), 70.0),
                    (r(ELBOW), 5.0),
                    (l(SWING), 25.0),
                    (l(ELBOW), 60.0),
                ],
            ),
            (0.48, &[]),
            (
                0.74,
                &[
                    (DROP, 0.03),
                    (FWD, 0.0),
                    (LEAN, 4.0),
                    (NOD, 14.0),
                    (r(SWING), 45.0),
                    (r(ELBOW), 85.0),
                    (l(SWING), 0.0),
                    (l(ELBOW), 5.0),
                ],
            ),
            (0.84, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
];

/// The action with this (folded) name.
pub fn find(name: &str) -> Option<usize> {
    ACTIONS.iter().position(|a| a.names.contains(&name))
}

impl Action {
    /// Stays as it ended (lying on the ground) instead of coming back to standing.
    pub fn stays(&self) -> bool {
        self.names[0] == "ol"
    }

    /// Leaves the legs alone, so it can be done while walking or jumping.
    pub fn upper_body(&self) -> bool {
        let legs = [LOOSE, R_FOOT, R_FOOT + 1, L_FOOT, L_FOOT + 1];
        let used = |&(c, v): &(usize, f64)| v != 0.0 && (legs.contains(&c) || c == DROP && v > 0.3);
        !self.loops && self.travel.is_none() && !self.keys.iter().flat_map(|k| k.1).any(used)
    }

    /// Goes down on its feet, which only a figure with knees can do.
    pub fn needs_knees(&self) -> bool {
        let set = |c: usize, v: f64| {
            let mut all = self.keys.iter().flat_map(|k| k.1);
            all.any(|&(k, x)| k == c && x >= v)
        };
        set(DROP, 0.3) && !set(LOOSE, 1.0)
    }

    /// The pose `u` (0..1) of the way through, mirrored for a left-handed figure.
    fn pose(&self, u: f64, left: bool) -> [f64; N] {
        // Key poses in full: standing, the table, and standing again (unless it stays down).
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
        let mut out: [f64; N] =
            std::array::from_fn(|c| through(&times, &|i| poses[i][c], u.clamp(0.0, 1.0)));
        if left {
            for c in 0..4 {
                out.swap(R_ARM + c, L_ARM + c);
            }
            for c in 0..2 {
                out.swap(R_FOOT + c, L_FOOT + c);
            }
            out[TURN] = -out[TURN];
            out[LOOK] = -out[LOOK];
        }
        out
    }

    /// How far it has come (0..1) at `u`, and how high it is in its jump (0..1).
    fn flight(&self, u: f64) -> (f64, f64) {
        match self.air {
            Some((a, b)) => {
                let p = ((u - a) / (b - a)).clamp(0.0, 1.0);
                (p, 4.0 * p * (1.0 - p))
            }
            None => {
                let p = ((u - 0.08) / 0.8).clamp(0.0, 1.0);
                (p * p * (3.0 - 2.0 * p), 0.0)
            }
        }
    }
}

/// A smooth curve through the values `v(i)` at `times[i]` that never overshoots them (monotone
/// cubic): it rests at every turning point and flows through the keys in between.
pub(crate) fn through(times: &[f64], v: &dyn Fn(usize) -> f64, t: f64) -> f64 {
    let n = times.len();
    let i = times.partition_point(|&x| x <= t).clamp(1, n - 1) - 1;
    let d = |i: usize| (v(i + 1) - v(i)) / (times[i + 1] - times[i]);
    let slope = |i: usize| {
        if i == 0 || i + 1 == n {
            return 0.0;
        }
        let (a, b) = (d(i - 1), d(i));
        if a * b <= 0.0 {
            0.0
        } else {
            2.0 * a * b / (a + b)
        }
    };
    let h = times[i + 1] - times[i];
    let u = ((t - times[i]) / h).clamp(0.0, 1.0);
    let (u2, u3) = (u * u, u * u * u);
    v(i) * (2.0 * u3 - 3.0 * u2 + 1.0)
        + slope(i) * h * (u3 - 2.0 * u2 + u)
        + v(i + 1) * (3.0 * u2 - 2.0 * u3)
        + slope(i + 1) * h * (u3 - u2)
}

/// An arm at rest: its joints, and which way is outward (+1 to the figure's right).
#[derive(Debug, Clone)]
pub(crate) struct Arm {
    pub shoulder: V3,
    pub elbow: Option<V3>,
    pub out: f64,
}

/// A figure ready to play one action.
#[derive(Debug)]
pub(crate) struct Performer {
    pub action: usize,
    pub left: bool,
    pub front: V3,
    pub legs: Vec<Leg>,
    pub arms: Vec<Arm>,
    /// Middle of the hips: the body leans and turns about it.
    pub hips: V3,
    pub floor: f64,
    /// Length of a leg, the unit of the pose tables.
    pub leg: f64,
    /// Height of a jump.
    pub height: f64,
    /// Corners of the parts, each with the joint it moves with (`None`: the body itself).
    pub shape: Vec<(Option<Joint>, V3)>,
}

/// Where everything is at one moment.
pub(crate) struct Pose {
    /// The body, relative to the spot on the ground the figure has travelled to.
    pub body: M4,
    p: [f64; N],
    legs: Vec<(Q, f64)>,
}

impl Performer {
    fn side(&self) -> V3 {
        cross(self.front, [0.0, 1.0, 0.0])
    }

    /// How far along its way the figure is (0..1).
    pub fn travel(&self, u: f64) -> f64 {
        ACTIONS[self.action].flight(u).0
    }

    /// The body's lean and turn alone, for a move done over a walk: the hips stay where the
    /// walk has them.
    pub fn upper(&self, u: f64) -> M4 {
        let p = ACTIONS[self.action].pose(u, self.left);
        about(self.hips, &m_trs([0.0; 3], self.bend(&p), [1.0; 3]))
    }

    /// Turn of the body in a pose.
    fn bend(&self, p: &[f64; N]) -> Q {
        q_mul(
            q_axis_angle([0.0, 1.0, 0.0], p[TURN]),
            q_axis_angle(self.side(), -p[LEAN]),
        )
    }

    /// How much of the arms such a move has taken over (0..1): it eases in and out of whatever
    /// they were doing.
    pub fn hold(u: f64) -> f64 {
        let x = (u.min(1.0 - u) / 0.18).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }

    pub fn pose(&self, u: f64) -> Pose {
        let action = &ACTIONS[self.action];
        let p = action.pose(u, self.left);
        let turn = self.bend(&p);
        let lift = action.flight(u).1 * self.height;
        // Without knees a figure cannot go down.
        let bends = self.legs.iter().any(|l| l.knee.is_some());
        let drop = if bends { p[DROP] * self.leg } else { 0.0 };
        let lean = about(self.hips, &m_trs([0.0; 3], turn, [1.0; 3]));
        let at = |y: f64| {
            let t = add(scale(self.front, p[FWD] * self.leg), [0.0, y, 0.0]);
            m_mul(&m_trs(t, QI, [1.0; 3]), &lean)
        };
        let mut pose = Pose {
            body: at(0.0),
            p,
            legs: Vec::new(),
        };
        // Lowest point of the body, arms and head, or of the legs, with the hips at rest height.
        let lowest = |pose: &Pose, legs: bool| {
            self.shape
                .iter()
                .filter(|(j, _)| legs == matches!(j, Some(Joint::Thigh(_) | Joint::Shin(_))))
                .map(|(j, q)| m_point(&m_mul(&pose.body, &self.limb(pose, *j)), *q)[1])
                .fold(f64::INFINITY, f64::min)
        };
        // Long arms touch the floor before the body is all the way down: never go through it.
        let upper = self.floor - lowest(&pose, false);
        let y = (lift - drop).max(upper);
        let body = at(y);
        let inv = m_inverse(&body).unwrap_or(M_ID);
        pose.legs = self
            .legs
            .iter()
            .enumerate()
            .map(|(k, leg)| {
                let c = if k == 0 { L_FOOT } else { R_FOOT };
                let step = add(
                    scale(self.front, p[c] * self.leg),
                    [0.0, p[c + 1] * self.leg + lift, 0.0],
                );
                let ground = m_point(&inv, add(leg.foot, step));
                let tuck = p[TUCK] * self.leg;
                let with_body = add(
                    leg.foot,
                    add(scale(self.front, 0.3 * tuck), [0.0, tuck, 0.0]),
                );
                leg.reach(
                    self.front,
                    lerp(ground, with_body, p[LOOSE].clamp(0.0, 1.0)),
                )
            })
            .collect();
        let loose = p[LOOSE].clamp(0.0, 1.0);
        pose.body = body;
        if loose > 0.0 {
            // Lying or rolling: whatever is lowest touches the ground.
            pose.body = at(0.0);
            let rest = upper.max(self.floor - lowest(&pose, true));
            pose.body = at((y * (1.0 - loose) + rest * loose).max(upper));
        }
        pose
    }

    /// Rotation of a joint about itself, in the frame of the figure at rest.
    pub fn joint(&self, pose: &Pose, j: Joint) -> Q {
        let (p, side, up) = (&pose.p, self.side(), [0.0, 1.0, 0.0]);
        let arm = |k: usize| if k == 0 { L_ARM } else { R_ARM };
        match j {
            Joint::Neck | Joint::Tail => QI,
            Joint::Head => q_mul(q_axis_angle(up, p[LOOK]), q_axis_angle(side, -p[NOD])),
            Joint::Arm(k) => {
                let (c, out) = (arm(k), self.arms[k].out);
                q_mul(
                    q_axis_angle(up, -out * p[c + OUT]),
                    q_mul(
                        q_axis_angle(self.front, -out * p[c + SIDE]),
                        q_axis_angle(side, p[c + SWING]),
                    ),
                )
            }
            Joint::Forearm(k) => q_axis_angle(side, p[arm(k) + ELBOW]),
            Joint::Thigh(k) => pose.legs[k].0,
            Joint::Shin(k) => q_axis_angle(side, pose.legs[k].1),
        }
    }

    /// How a part moves against the body (not counting the body's own movement).
    fn limb(&self, pose: &Pose, j: Option<Joint>) -> M4 {
        let turn = |at: V3, j: Joint| about(at, &m_trs([0.0; 3], self.joint(pose, j), [1.0; 3]));
        match j {
            Some(Joint::Arm(k)) => turn(self.arms[k].shoulder, Joint::Arm(k)),
            Some(Joint::Forearm(k)) => m_mul(
                &turn(self.arms[k].shoulder, Joint::Arm(k)),
                &turn(
                    self.arms[k].elbow.unwrap_or(self.arms[k].shoulder),
                    Joint::Forearm(k),
                ),
            ),
            Some(Joint::Thigh(k)) => turn(self.legs[k].hip, Joint::Thigh(k)),
            Some(Joint::Shin(k)) => m_mul(
                &turn(self.legs[k].hip, Joint::Thigh(k)),
                &turn(
                    self.legs[k].knee.unwrap_or(self.legs[k].hip),
                    Joint::Shin(k),
                ),
            ),
            Some(Joint::Head | Joint::Neck | Joint::Tail) | None => M_ID,
        }
    }
}

impl Leg {
    /// Hip rotation and knee angle that put the sole at `target` (in the body's frame at rest).
    pub(crate) fn reach(&self, front: V3, target: V3) -> (Q, f64) {
        let side = cross(front, [0.0, 1.0, 0.0]);
        let v = sub(target, self.hip);
        // Tilt the leg sideways to the target's plane, then solve it seen from the side.
        let across = dot(v, side) - dot(sub(self.foot, self.hip), side);
        let (tilt, down) = if v[1] < 0.0 {
            (-across.atan2(-v[1]).to_degrees(), across.hypot(v[1]))
        } else {
            (0.0, -v[1])
        };
        let flat = add(
            self.hip,
            add(scale(front, dot(v, front)), [0.0, -down, 0.0]),
        );
        let (hip, knee) = self.angles(front, flat);
        (
            q_mul(q_axis_angle(front, tilt), q_axis_angle(side, hip)),
            knee,
        )
    }
}
