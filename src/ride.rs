// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Up into the saddle (`bin at`), down again (`in at`) and off it the hard way (`öl`): where the
//! hips, feet and hands are at every moment. Places are ahead, up and out to the side it gets on
//! from, in leg lengths, from the hips as it sits. A car seat (`bin araba`) is got into backwards and ducking, a motorbike
//! is straddled like a back, low.

use crate::act::through;

/// Keys of a way through the air: when, and where.
type Keys = Vec<(f64, [f64; 3])>;

fn at(keys: &Keys, u: f64) -> [f64; 3] {
    let times: Vec<f64> = keys.iter().map(|k| k.0).collect();
    std::array::from_fn(|c| through(&times, &|i| keys[i].1[c], u.clamp(0.0, 1.0)))
}

fn part(u: f64, a: f64, b: f64) -> f64 {
    let x = ((u - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    Up,
    On,
    Down,
    /// Off it, onto its back.
    Fall,
    /// Dies in a car seat, and stays there.
    Slump,
    /// Across from another seat into this one.
    Leap,
}

/// What it sits on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seat {
    Saddle,
    /// In a car, at the wheel or not.
    Car {
        drives: bool,
    },
    Bike,
}

/// A figure and the back it sits on.
#[derive(Debug, Clone)]
pub struct Ride {
    pub phase: Phase,
    pub seat: Seat,
    /// How far the wheel is turned (degrees, to the left) as it sits there, by `u`.
    pub steer: Vec<(f64, f64)>,
    /// It gets on and off on its left (1) or right (-1).
    pub side: f64,
    /// Half the width of the back, and how far under the saddle the ground is (for one that falls,
    /// how much higher than standing it sits).
    pub half: f64,
    pub high: f64,
    /// Where the hips are, and how the figure is turned (degrees), as it stands beside it.
    pub from: [f64; 3],
    pub turned: f64,
    /// Where its feet stand from under the hips: the near one and the far one, out to the side.
    pub feet: [f64; 2],
    /// The steering wheel, if it has one to hold.
    pub wheel: Option<Wheel>,
    /// Over from the seat beside it to the wheel: by when, as a part of the ride.
    pub grab: Option<f64>,
    /// It leaps from the wheel of the other one, its hands on it.
    pub from_wheel: bool,
    /// Drives a cart: the reins in both hands, out in front over its knees.
    pub reins: bool,
    /// Stands on the back of it, hands on its handlebar, as on a sled.
    pub stands: bool,
}

/// A steering wheel as one that sits at it sees it: its middle, the way up and the way to the
/// left on it, and how wide it is round.
#[derive(Debug, Clone, Copy)]
pub struct Wheel {
    pub middle: [f64; 3],
    pub up: [f64; 3],
    pub left: [f64; 3],
    pub round: f64,
}

impl Ride {
    /// How far through getting on it is; 1 sits.
    fn up(&self, u: f64) -> f64 {
        match self.phase {
            Phase::Up => u,
            Phase::Down => 1.0 - u,
            Phase::On | Phase::Fall | Phase::Slump | Phase::Leap => 1.0,
        }
    }

    pub fn hips(&self, u: f64) -> [f64; 3] {
        let at = self.seat_hips(u);
        match self.grab {
            // Over toward the middle of the car.
            Some(g) => {
                let w = part(u, 0.0, g);
                [at[0] + 0.06 * w, at[1], at[2] - 0.3 * w]
            }
            None => at,
        }
    }

    fn seat_hips(&self, u: f64) -> [f64; 3] {
        let [x, y, z] = self.from;
        if self.phase == Phase::Leap {
            // Down to spring, up over the gap, and down into the seat.
            let keys = vec![
                (0.0, self.from),
                (0.15, [x, y - 0.06, z]),
                (0.5, [0.5 * x, y.max(0.0) + 0.55, 0.5 * z]),
                (0.82, [0.0, 0.12, 0.0]),
                (1.0, [0.0; 3]),
            ];
            return at(&keys, u);
        }
        let door = self.half + 0.12;
        let keys = match self.seat {
            Seat::Saddle => return self.saddle_hips(u),
            // A step up onto it, upright all the way.
            Seat::Car { .. } if self.stands => vec![
                (0.0, self.from),
                (0.15, self.from),
                (0.45, [0.5 * x, y.max(0.0) + 0.1, 0.5 * z]),
                (0.75, [0.04, 0.05, 0.1 * z]),
                (1.0, [0.0; 3]),
            ],
            // Over the side onto its floor, standing, then down onto the seat.
            Seat::Car { .. } if self.steps_in() => vec![
                (0.0, self.from),
                (0.12, self.from),
                (0.42, [0.5 * x, y.max(Self::FLOOR + 1.0), 0.45 * z]),
                (0.62, [0.12, Self::FLOOR + 0.98, 0.12 * z]),
                (0.86, [0.03, 0.08, 0.0]),
                (1.0, [0.0; 3]),
            ],
            // Backwards onto the edge of the seat, ducking, then round into it.
            Seat::Car { .. } => vec![
                (0.0, self.from),
                (0.12, self.from),
                (0.32, [0.5 * x, y, 0.5 * (z + door)]),
                (0.52, [0.02, 0.45 * y, door]),
                (0.66, [0.0, 0.06, 0.55 * door]),
                (0.86, [0.0, 0.0, 0.08]),
                (1.0, [0.0; 3]),
            ],
            // A leg over the back of it, low.
            Seat::Bike => vec![
                (0.0, self.from),
                (0.15, self.from),
                (0.4, [0.5 * x, y - 0.03, 0.6 * z]),
                (0.62, [0.0, 0.5 * y.max(0.0) + 0.04, 0.25 * z]),
                (0.84, [0.0, 0.04, 0.0]),
                (1.0, [0.0; 3]),
            ],
        };
        at(&keys, self.up(u))
    }

    fn saddle_hips(&self, u: f64) -> [f64; 3] {
        let beside = self.half + 0.2;
        let stands = self.step()[1] + 0.97;
        let [x, y, z] = self.from;
        let keys = vec![
            (0.0, self.from),
            (0.1, self.from),
            (0.3, [0.6 * x, y - 0.02, 0.5 * (z + beside)]),
            (0.5, [0.04, stands, beside]),
            (0.66, [0.02, stands.max(0.12), 0.45 * beside]),
            (0.82, [0.0, 0.12, 0.0]),
            (1.0, [0.0; 3]),
        ];
        at(&keys, self.up(u))
    }

    /// How the figure is turned away from the way the animal faces, in degrees.
    pub fn turn(&self, u: f64) -> f64 {
        if self.phase == Phase::Leap {
            return self.turned * (1.0 - part(u, 0.1, 0.7));
        }
        let u = self.up(u);
        match self.seat {
            Seat::Car { .. } if self.steps_in() || self.stands => {
                self.turned * (1.0 - part(u, 0.05, 0.4))
            }
            // Its back to the seat as it sits down.
            Seat::Car { .. } => {
                let away = 80.0 * self.side * part(u, 0.12, 0.42) * (1.0 - part(u, 0.6, 0.9));
                self.turned * (1.0 - part(u, 0.05, 0.3)) + away
            }
            _ => self.turned * (1.0 - part(u, 0.08, 0.5)),
        }
    }

    /// How far it leans over to the side, in degrees: to the wheel, from beside it.
    pub fn tilt(&self, u: f64) -> f64 {
        self.grab
            .map_or(0.0, |g| -26.0 * self.side * part(u, 0.0, g))
    }

    pub fn lean(&self, u: f64) -> f64 {
        if self.phase == Phase::Leap {
            return 18.0 * part(u, 0.0, 0.2) * (1.0 - part(u, 0.55, 0.9));
        }
        let u = self.up(u);
        match self.seat {
            Seat::Car { .. } if self.steps_in() => {
                14.0 * part(u, 0.6, 0.75) * (1.0 - part(u, 0.8, 0.98))
            }
            // Forward a little over the handlebar.
            Seat::Car { .. } if self.stands => 12.0 * part(u, 0.6, 0.95),
            // Its head under the roof.
            Seat::Car { .. } => 30.0 * part(u, 0.3, 0.52) * (1.0 - part(u, 0.62, 0.86)),
            Seat::Bike => {
                26.0 * part(u, 0.3, 0.5) * (1.0 - part(u, 0.6, 0.8)) + 16.0 * part(u, 0.7, 1.0)
            }
            Seat::Saddle => 24.0 * part(u, 0.28, 0.5) * (1.0 - part(u, 0.66, 0.95)),
        }
    }

    fn stirrup(&self, near: bool) -> [f64; 3] {
        let z = self.half + 0.2;
        [0.16, -0.83, if near { z } else { -z }]
    }

    /// Where the near foot gets hold first: no higher than a leg can be lifted from the ground.
    fn step(&self) -> [f64; 3] {
        let [_, y, z] = self.stirrup(true);
        [0.3, y.min(self.from[1] - 0.42), z]
    }

    /// How far its floor is under the seat, in leg lengths, where it is stepped into.
    const FLOOR: f64 = -0.55;

    /// Got into from ground no lower than its seat, as a boat from a jetty: over the side,
    /// not through a door.
    fn steps_in(&self) -> bool {
        matches!(self.seat, Seat::Car { .. })
            && !self.stands
            && matches!(self.phase, Phase::Up | Phase::Down)
            && self.high < 0.45
    }

    pub fn foot(&self, u: f64, near: bool) -> [f64; 3] {
        if self.phase == Phase::Leap {
            // Tucked under it in the air, from the floor of one to the floor or pegs of the other.
            let w = if near { 0.12 } else { -0.12 };
            let end = match self.seat {
                Seat::Bike => [
                    0.12,
                    -0.5,
                    if near {
                        self.half + 0.05
                    } else {
                        -self.half - 0.05
                    },
                ],
                _ => [0.62, -0.62, w],
            };
            let keys = match self.seat {
                // The far leg goes over the seat while it is up.
                Seat::Bike if !near => vec![
                    (0.0, [0.62, -0.62, w]),
                    (0.2, [0.45, -0.45, w]),
                    (0.5, [0.2, -0.25, -0.5 * self.from[2] - self.half - 0.1]),
                    (0.85, end),
                    (1.0, end),
                ],
                _ => vec![
                    (0.0, [0.62, -0.62, w]),
                    (0.2, [0.45, -0.45, w]),
                    (0.5, [0.25, -0.3, 1.3 * w]),
                    (0.85, [0.45, -0.5, w]),
                    (1.0, end),
                ],
            };
            let hips = self.hips(u);
            let off = at(&keys, u);
            return std::array::from_fn(|k| hips[k] + off[k]);
        }
        let (x, z) = (self.from[0], self.from[2]);
        let stands = [x, -self.high, z + self.feet[usize::from(!near)]];
        let wide = if near { 0.12 } else { -0.12 };
        let keys = match self.seat {
            Seat::Saddle => return self.saddle_foot(u, near),
            // Up onto its runners, one foot on each.
            Seat::Car { .. } if self.stands => {
                let late = if near { 0.0 } else { 0.15 };
                let on = [0.02, -1.02, 0.75 * wide];
                let over = [
                    0.5 * x,
                    stands[1].max(-1.02) + 0.25,
                    0.5 * (stands[2] + on[2]),
                ];
                vec![
                    (0.0, stands),
                    (0.25 + late, stands),
                    (0.4 + late, over),
                    (0.55 + late, on),
                    (1.0, on),
                ]
            }
            // A step over the side onto its floor, the near foot first.
            Seat::Car { .. } if self.steps_in() => {
                let late = if near { 0.0 } else { 0.14 };
                let floor = [0.15, Self::FLOOR, 0.2 * z + wide];
                let over = [
                    0.5 * (x + 0.15),
                    stands[1].max(Self::FLOOR) + 0.3,
                    0.5 * (stands[2] + floor[2]),
                ];
                vec![
                    (0.0, stands),
                    (0.22 + late, stands),
                    (0.34 + late, over),
                    (0.46 + late, floor),
                    (0.7, floor),
                    (1.0, [0.5, -0.6, wide]),
                ]
            }
            // On the ground by the door till it sits, then in, the near one first.
            Seat::Car { .. } => {
                let door = self.half + 0.2;
                let floor = [0.62, -0.62, wide];
                let late = if near { 0.0 } else { 0.06 };
                let mut out = stands;
                out[2] = stands[2].min(door + 0.3);
                vec![
                    (0.0, stands),
                    (0.3, stands),
                    (0.5, out),
                    (0.6 + late, out),
                    (0.72 + late, [0.42, -0.25, 0.7 * door]),
                    (0.86 + late, [0.6, -0.4, 0.2 * door + wide]),
                    (1.0, floor),
                ]
            }
            Seat::Bike => {
                let peg = [
                    0.12,
                    -0.5,
                    if near {
                        self.half + 0.05
                    } else {
                        -self.half - 0.05
                    },
                ];
                if near {
                    vec![(0.0, stands), (0.72, stands), (0.88, peg), (1.0, peg)]
                } else {
                    let out = self.half;
                    vec![
                        (0.0, stands),
                        (0.2, stands),
                        (0.38, [-0.3, 0.05, out + 0.3]),
                        (0.5, [-0.5, 0.42, 0.3 * out]),
                        (0.62, [-0.45, 0.15, -out - 0.15]),
                        (0.7, [-0.3, -0.25, -out - 0.15]),
                        (0.8, [0.05, -0.45, -out - 0.12]),
                        (1.0, peg),
                    ]
                }
            }
        };
        at(&keys, self.up(u))
    }

    fn saddle_foot(&self, u: f64, near: bool) -> [f64; 3] {
        let end = self.stirrup(near);
        let step = self.step();
        let (x, z) = (self.from[0], self.from[2]);
        let stands = [x, -self.high, z + self.feet[usize::from(!near)]];
        let keys = if near {
            vec![
                (0.0, stands),
                (0.08, stands),
                (
                    0.18,
                    [0.5 * x + 0.22, step[1] - 0.1, 0.5 * (stands[2] + step[2])],
                ),
                (0.28, step),
                (0.48, step),
                (0.7, end),
                (1.0, end),
            ]
        } else {
            let out = self.half;
            vec![
                (0.0, stands),
                (0.3, stands),
                (0.48, [-0.22, step[1] - 0.06, out + 0.34]),
                (0.62, [-0.72, 0.16, 0.5 * out]),
                (0.74, [-0.5, 0.08, -out - 0.1]),
                (0.88, [0.0, -0.6, -out - 0.24]),
                (1.0, end),
            ]
        };
        at(&keys, self.up(u))
    }

    /// Where the hands hold on, the near one and the far one.
    pub fn hands(&self, near: bool, u: f64) -> [f64; 3] {
        let mut held = self.held(near, u);
        if self.phase == Phase::Leap {
            // Off the knees, out for balance, onto whatever it holds there.
            let side = if near { 1.0 } else { -1.0 };
            let start = match self.from_wheel {
                true => [0.5, 0.55, side * 0.16],
                false => [0.36, 0.14, side * 0.13],
            };
            let keys = vec![
                (0.0, start),
                (0.12, start),
                (0.45, [0.25, 0.5, side * 0.45]),
                (0.85, held),
                (1.0, held),
            ];
            let hips = self.hips(u);
            let at = at(&keys, u);
            // Held there while in the air goes with the hips.
            let w = 1.0 - part(u, 0.6, 0.85);
            return std::array::from_fn(|k| at[k] + hips[k] * w);
        }
        if let Some(g) = self.grab {
            // From its knees, leaning over.
            let side = if near { 1.0 } else { -1.0 };
            let knees = [0.36, 0.14, side * 0.13];
            // Only the inner hand gets that far; the other stays on the knee.
            let w = if near { 0.0 } else { part(u, 0.0, g) };
            held = std::array::from_fn(|k| knees[k] + (held[k] - knees[k]) * w);
        }
        if self.phase != Phase::Slump {
            return held;
        }
        // Dead, they fall off the wheel or knees into its lap and down beside it.
        let side = if near { 1.0 } else { -1.0 };
        let lap = [0.3, 0.02, side * 0.2];
        let w = part(u, 0.08, 0.55);
        std::array::from_fn(|k| held[k] + (lap[k] - held[k]) * w)
    }

    fn held(&self, near: bool, u: f64) -> [f64; 3] {
        let side = if near { 1.0 } else { -1.0 };
        match self.seat {
            Seat::Saddle => [0.5, 0.1, if near { 0.12 } else { -0.06 }],
            Seat::Car { drives: true } => {
                // On the wheel, a third of the way round from its top either side, and round
                // with it as it turns.
                let tilt = 0.42f64;
                let w = self.wheel.unwrap_or(Wheel {
                    middle: [0.5, 0.62, 0.0],
                    up: [-tilt.sin(), tilt.cos(), 0.0],
                    left: [0.0, 0.0, self.side],
                    round: 0.17,
                });
                let a = side * self.side * 1.15 + self.steer_at(u).to_radians();
                let (c, s) = (w.round * a.cos(), w.round * a.sin());
                std::array::from_fn(|k| w.middle[k] + c * w.up[k] + s * w.left[k])
            }
            // On the handlebar in front of it.
            Seat::Car { .. } if self.stands => [0.3, 0.06, side * 0.24],
            Seat::Car { drives: false } if self.reins => {
                // A little give, as the animal pulls.
                let give = 0.02 * (u * 40.0).sin();
                [0.48 + give, 0.3, side * 0.11]
            }
            // On its knees.
            Seat::Car { drives: false } => [0.36, 0.14, side * 0.13],
            Seat::Bike => [0.58, 0.42, side * 0.3],
        }
    }

    /// How far the wheel is turned at `u`, in degrees.
    pub fn steer_at(&self, u: f64) -> f64 {
        let k = self.steer.partition_point(|s| s.0 <= u);
        match (k.checked_sub(1).map(|i| self.steer[i]), self.steer.get(k)) {
            (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (u - a.0) / (b.0 - a.0).max(1e-9),
            (Some(a), None) => a.1,
            (None, Some(b)) => b.1,
            _ => 0.0,
        }
    }

    /// How much they do.
    pub fn grip(&self, u: f64) -> f64 {
        if self.phase == Phase::Slump {
            return 1.0 - part(u, 0.05, 0.3);
        }
        if self.phase == Phase::Leap {
            // The hands go where it says all the way across.
            return 1.0;
        }
        let u = self.up(u);
        match self.seat {
            Seat::Saddle => part(u, 0.02, 0.2) * (1.0 - part(u, 0.82, 0.98)),
            Seat::Car { .. } => part(u, 0.78, 0.98),
            Seat::Bike => part(u, 0.6, 0.85),
        }
    }

    /// How much the legs are still astride in a fall.
    pub fn astride(&self, u: f64) -> f64 {
        1.0 - part(u, 0.02, 0.3)
    }

    /// Where a figure that falls is, from where it would stand under the saddle: back, up and
    /// out to the side.
    pub fn falls(&self, u: f64) -> [f64; 3] {
        // Lifted out of the saddle, then down ever faster.
        let drop = (u / 0.5).clamp(0.0, 1.0);
        let up = self.high.max(0.0) * (1.0 - drop * drop) + 0.25 * drop * (1.0 - drop);
        let out = part(u, 0.0, 0.5);
        [-0.35 * out, up, (self.half + 0.75) * out]
    }
}
