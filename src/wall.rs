// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Over a wall (`aş duvar`), up onto it (`çık duvar`) and along its edge (`asıl`, `yanla duvar`): where the hips, feet and hands are at
//! each moment, for a wall as near, thick and high as it happens to be.

use crate::act::through;

/// A wall as the figure before it sees it, in leg lengths: how far ahead of its hips it begins
/// and ends, and how high over the ground it stands on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    pub near: f64,
    pub far: f64,
    pub top: f64,
    /// Ends up on it rather than behind it.
    pub onto: bool,
    /// Comes running and goes on running: how far ahead it lands.
    pub run: Option<f64>,
    /// How high its hands get, standing.
    pub reach: f64,
    /// Does not get over it but hangs from its edge.
    pub hang: Option<Hang>,
    /// Hangs from it already as the move begins.
    pub hung: bool,
    /// For a drop: where the ground is, seen from where the figure is now.
    pub ground: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hang {
    /// Jumps for the edge and stays there.
    Jump,
    /// Just hangs.
    Stay,
    /// Goes along it, hand over hand, this far to the right.
    Along(f64),
    /// Lets go and lands.
    Drop,
}

/// Part of climbing up a high wall after which it hangs still.
const EDGE: f64 = 0.4;

/// Never lets go.
pub const FOREVER: f64 = 9.0;

/// There and back over a move, starting and ending at rest.
fn wave(u: f64) -> f64 {
    0.5 * (1.0 - (std::f64::consts::TAU * u).cos())
}

/// Higher than this, it jumps for the edge, hangs from it and pulls itself up.
const HIGH: f64 = 1.5;

/// Lower than this, it goes without its hands.
const LOW: f64 = 0.5;

/// A point of a path: when, how far ahead, how high.
type Key = (f64, f64, f64);

fn along(keys: &[Key], u: f64) -> (f64, f64) {
    let times: Vec<f64> = keys.iter().map(|k| k.0).collect();
    (
        through(&times, &|i| keys[i].1, u),
        through(&times, &|i| keys[i].2, u),
    )
}

impl Wall {
    /// Says why it cannot be done, if it cannot.
    pub fn check(&self, unit: f64) -> Result<(), String> {
        let up = self.onto || self.hang.is_some();
        let (high, most) = (self.top * unit, if up { self.reach + 0.25 } else { 1.2 });
        if self.hang.is_some() && self.top < 1.6 {
            return Err(format!(
                "it is {high:.2} high, too low to hang from; use çık/climb-onto"
            ));
        }
        if self.top > most {
            return Err(format!(
                "it is {high:.2} high; this figure gets {} at most {:.2}",
                if up { "up" } else { "over" },
                most * unit
            ));
        }
        if self.top < 0.1 {
            return Err("it is too low to need climbing; just walk".into());
        }
        if !up && self.far - self.near > 1.0 {
            return Err(format!(
                "it is {:.2} thick, too much to get over in one go; use çık/climb-onto",
                (self.far - self.near) * unit
            ));
        }
        if self.run.is_some() {
            if !(0.8..=2.2).contains(&self.near) {
                return Err(format!(
                    "running over it begins about {:.2} in front of it, not {:.2}",
                    1.2 * unit,
                    self.near * unit
                ));
            }
            return Ok(());
        }
        let least = if self.hung { 0.0 } else { 0.2 };
        if !(least..=1.1).contains(&self.near) {
            return Err(format!(
                "it begins {:.2} in front of the figure; stand about {:.2} away",
                self.near * unit,
                0.5 * unit
            ));
        }
        Ok(())
    }

    /// Still hangs from it when the move is over.
    pub fn hangs_on(&self) -> bool {
        !matches!(self.hang, None | Some(Hang::Drop))
    }

    /// How far it goes along it, to its right.
    pub fn aside(&self) -> f64 {
        match self.hang {
            Some(Hang::Along(d)) => d,
            _ => 0.0,
        }
    }

    /// Where the hips are, hanging at arm's length.
    fn hanging(&self) -> (f64, f64) {
        (
            (self.near - 0.34).max(0.0),
            (self.top - 0.97 * self.reach).max(0.0),
        )
    }

    /// The climb its jump for the edge is the first part of.
    fn climb(&self) -> Wall {
        Wall {
            onto: true,
            hang: None,
            hung: false,
            ..*self
        }
    }

    /// The moment of the whole climb that is played at `u`: hanging already, it is past the jump.
    fn part(&self, u: f64) -> f64 {
        if self.hung {
            EDGE + (1.0 - EDGE) * u
        } else {
            u
        }
    }

    /// Where it ends up: ahead, and up.
    pub fn end(&self) -> (f64, f64) {
        if let Some(x) = self.run {
            return (x, 0.0);
        }
        let (x, y) = self.hanging();
        match self.hang {
            Some(Hang::Drop) => return (x - 0.14, self.ground),
            Some(_) => return (x, y),
            None => {}
        }
        if self.onto {
            let deep = self.far - self.near;
            (self.near + (0.5 * deep).min(0.4), self.top)
        } else {
            (self.far + self.near.clamp(0.4, 0.6), 0.0)
        }
    }

    /// How much the body leans and the head looks up, where the table of the move does not say.
    pub fn lean(&self, u: f64) -> Option<(f64, f64)> {
        let (n, f) = (self.near, self.far);
        if let Some(x) = self.run {
            return Some(along(
                &[
                    (0.0, 0.0, 0.0),
                    ((n - 0.35) / x, 40.0, -18.0),
                    (0.5 * (n + f) / x, 52.0, -24.0),
                    ((f + 0.45) / x, 16.0, -4.0),
                    (1.0, 0.0, 0.0),
                ],
                u,
            ));
        }
        match self.hang {
            Some(Hang::Jump) => return self.climb().lean(EDGE * u),
            Some(Hang::Stay) => return Some((1.5 * wave(u), -24.0 + 4.0 * wave(u))),
            Some(Hang::Along(_)) => return Some((0.0, -20.0)),
            Some(Hang::Drop) => {
                let keys = [
                    (0.0, 0.0, -24.0),
                    (0.4, 8.0, 6.0),
                    (0.56, 30.0, -8.0),
                    (1.0, 0.0, 0.0),
                ];
                return Some(along(&keys, u));
            }
            None => {}
        }
        let u = self.part(u);
        self.hangs().then(|| {
            along(
                &[
                    (0.0, 0.0, 0.0),
                    (0.1, 20.0, -24.0),
                    (0.2, -4.0, -26.0),
                    (0.36, 0.0, -24.0),
                    (EDGE, 0.0, -24.0),
                    (0.62, 26.0, -16.0),
                    (0.73, 58.0, -24.0),
                    (0.83, 46.0, -14.0),
                    (1.0, 0.0, 0.0),
                ],
                u,
            )
        })
    }

    fn hangs(&self) -> bool {
        self.onto && self.top > HIGH
    }

    /// The hips, from where they are standing.
    pub fn hips(&self, u: f64) -> (f64, f64) {
        let (n, f, h) = (self.near, self.far, self.top);
        let (x, y) = self.end();
        if self.run.is_some() {
            let over = (h - 0.48).max(0.1);
            let keys = [
                (0.0, 0.0, 0.0),
                (0.3 / x, 0.0, -0.08),
                ((n - 0.15) / x, 0.0, over),
                ((f + 0.02) / x, 0.0, over),
                (0.9, 0.0, -0.1),
                (1.0, 0.0, 0.0),
            ];
            return (x * u, along(&keys, u).1);
        }
        let (hx, hang) = self.hanging();
        match self.hang {
            Some(Hang::Jump) => return self.climb().hips(EDGE * u),
            Some(Hang::Stay) => return (hx, hang + 0.012 * wave(u)),
            Some(Hang::Along(_)) => return (hx, hang),
            Some(Hang::Drop) => {
                let keys = [
                    (0.0, hx, hang),
                    (0.1, hx, hang),
                    (0.26, hx - 0.05, y + 0.62 * (hang - y)),
                    (0.4, x, y - 0.04),
                    (0.56, x, y - 0.36),
                    (1.0, x, y),
                ];
                return along(&keys, u);
            }
            None => {}
        }
        if self.hangs() {
            let u = self.part(u);
            return along(
                &[
                    (0.0, 0.0, 0.0),
                    (0.1, 0.02, -0.28),
                    (0.2, hx, hang + 0.05),
                    (0.3, hx, hang - 0.01),
                    (0.36, hx, hang),
                    (EDGE, hx, hang),
                    (0.6, hx + 0.01, h - 0.95),
                    (0.73, n - 0.12, h - 0.42),
                    (0.83, n + 0.4 * (x - n), h - 0.34),
                    (1.0, x, y),
                ],
                u,
            );
        }
        if self.onto {
            let on = h - 0.42;
            along(
                &[
                    (0.0, 0.0, 0.0),
                    (0.15, 0.03, -0.26),
                    (0.3, 0.2 * n, (0.45 * on).max(0.02)),
                    (0.47, n - 0.15, on.max(0.05)),
                    (0.62, n + 0.3 * (x - n), (on + 0.06).max(0.1)),
                    (0.86, x, y - 0.04),
                    (1.0, x, y),
                ],
                u,
            )
        } else {
            let over = (h - 0.48).max(0.06);
            along(
                &[
                    (0.0, 0.0, 0.0),
                    (0.16, 0.02, -0.24),
                    (0.3, 0.15 * n, 0.35 * over),
                    (0.45, n - 0.15, over),
                    (0.57, f + 0.05, over - 0.02),
                    (0.74, x - 0.12, -0.1),
                    (0.84, x - 0.02, -0.3),
                    (1.0, x, 0.0),
                ],
                u,
            )
        }
    }

    /// A foot, from where it stands; the first one leads.
    pub fn foot(&self, u: f64, first: bool) -> (f64, f64) {
        let (n, f, h) = (self.near, self.far, self.top);
        let (x, _) = self.end();
        if self.run.is_some() {
            // One foot flies ahead at once; the other pushes off and follows.
            return if first {
                along(
                    &[
                        (0.0, 0.0, 0.0),
                        ((n - 0.45) / x, n - 0.25, h + 0.1),
                        ((n + 0.1) / x, f + 0.25, h + 0.08),
                        (0.86, x, 0.0),
                        (1.0, x, 0.0),
                    ],
                    u,
                )
            } else {
                along(
                    &[
                        (0.0, 0.0, 0.0),
                        (0.35 / x, 0.0, 0.0),
                        (n / x, n - 0.25, h + 0.1),
                        ((f + 0.25) / x, f + 0.25, h + 0.08),
                        (1.0, x, 0.0),
                    ],
                    u,
                )
            };
        }
        let (_, hang) = self.hanging();
        let toes = (n - 0.2).max(0.0);
        let low = hang + if first { 0.16 } else { 0.04 };
        match self.hang {
            Some(Hang::Jump) => return self.climb().foot(EDGE * u, first),
            Some(Hang::Stay) => {
                let swing = if first { 0.01 } else { -0.015 };
                return (toes + swing * wave(u), low + 0.012 * wave(u));
            }
            Some(Hang::Along(_)) => return (toes, low),
            Some(Hang::Drop) => {
                let y = self.ground;
                let keys = [
                    (0.0, toes, low),
                    (0.1, toes, low),
                    (0.25, x + 0.1, y + 0.5 * (low - y)),
                    (0.38, x, y),
                    (1.0, x, y),
                ];
                return along(&keys, u);
            }
            None => {}
        }
        if self.hangs() {
            let u = self.part(u);
            return if first {
                along(
                    &[
                        (0.12, 0.0, 0.0),
                        (0.22, toes, low),
                        (EDGE, toes, low),
                        (0.58, toes, h - 1.3),
                        (0.7, n - 0.28, h + 0.08),
                        (0.78, x, h),
                        (1.0, x, h),
                    ],
                    u,
                )
            } else {
                along(
                    &[
                        (0.12, 0.0, 0.0),
                        (0.22, toes, low),
                        (EDGE, toes, low),
                        (0.6, toes, h - 1.75),
                        (0.75, n - 0.32, h - 0.45),
                        (0.84, n - 0.28, h + 0.1),
                        (0.92, x, h),
                        (1.0, x, h),
                    ],
                    u,
                )
            };
        }
        if self.onto {
            return if first {
                along(
                    &[
                        (0.24, 0.0, 0.0),
                        (0.43, n - 0.3, h + 0.08),
                        (0.53, x, h),
                        (1.0, x, h),
                    ],
                    u,
                )
            } else {
                along(
                    &[
                        (0.3, 0.0, 0.0),
                        (0.5, n - 0.34, (h - 0.4).max(0.1)),
                        (0.66, n - 0.28, h + 0.1),
                        (0.78, x, h),
                        (1.0, x, h),
                    ],
                    u,
                )
            };
        }
        let u = if first { u + 0.015 } else { u - 0.015 };
        along(
            &[
                (0.27, 0.0, 0.0),
                (0.45, n - 0.27, h + 0.09),
                (0.57, f + 0.22, h + 0.06),
                (0.73, x, 0.0),
                (1.0, x, 0.0),
            ],
            u,
        )
    }

    /// Where the hands go on top of it.
    pub fn hands(&self) -> (f64, f64) {
        (
            self.near + (0.5 * (self.far - self.near)).min(0.12),
            self.top,
        )
    }

    /// When they are on it at the latest, and when they may be no longer.
    pub fn hold(&self) -> Option<(f64, f64, f64)> {
        if let Some(x) = self.run {
            let on = ((self.near - 0.45) / x).max(0.1);
            return (self.top >= LOW).then_some((0.3 * on, on, (self.far + 0.2) / x));
        }
        match self.hang {
            Some(Hang::Jump) => return Some((0.03 / EDGE, 0.18 / EDGE, FOREVER)),
            Some(Hang::Drop) => return Some((-1.0, 0.0, 0.05)),
            Some(_) => return Some((-1.0, 0.0, FOREVER)),
            None => {}
        }
        if self.hangs() {
            return Some(if self.hung {
                (-1.0, 0.0, (0.84 - EDGE) / (1.0 - EDGE))
            } else {
                (0.06, 0.18, 0.84)
            });
        }
        (self.top >= LOW).then_some(if self.onto {
            (0.04, 0.2, 0.66)
        } else {
            (0.04, 0.2, 0.56)
        })
    }
}

/// A pole or a rope to climb, as the figure sees it: how far ahead of its hips and aside (to its
/// right), in leg lengths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pole {
    pub ahead: f64,
    pub aside: f64,
    /// Holds on to it as the move begins.
    pub held: bool,
    /// Slides down it to the ground.
    pub down: bool,
}
