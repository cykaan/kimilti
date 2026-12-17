// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Over a wall (`aş duvar`) and up onto it (`çık duvar`): where the hips, feet and hands are at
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
}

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
        let (high, most) = (self.top * unit, if self.onto { 1.5 } else { 1.2 });
        if self.top > most {
            return Err(format!(
                "it is {high:.2} high; this figure gets {} at most {:.2}",
                if self.onto { "up" } else { "over" },
                most * unit
            ));
        }
        if self.top < 0.1 {
            return Err("it is too low to need climbing; just walk".into());
        }
        if !self.onto && self.far - self.near > 1.0 {
            return Err(format!(
                "it is {:.2} thick, too much to get over in one go; use çık/climb-onto",
                (self.far - self.near) * unit
            ));
        }
        if !(0.2..=1.1).contains(&self.near) {
            return Err(format!(
                "it begins {:.2} in front of the figure; stand about {:.2} away",
                self.near * unit,
                0.5 * unit
            ));
        }
        Ok(())
    }

    /// Where it ends up: ahead, and up.
    pub fn end(&self) -> (f64, f64) {
        if self.onto {
            let deep = self.far - self.near;
            (self.near + (0.5 * deep).min(0.4), self.top)
        } else {
            (self.far + self.near.clamp(0.4, 0.6), 0.0)
        }
    }

    /// The hips, from where they are standing.
    pub fn hips(&self, u: f64) -> (f64, f64) {
        let (n, f, h) = (self.near, self.far, self.top);
        let (x, y) = self.end();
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
        (self.top >= LOW).then_some(if self.onto {
            (0.04, 0.2, 0.66)
        } else {
            (0.04, 0.2, 0.56)
        })
    }
}
