// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Up into the saddle (`bin at`), down again (`in at`) and off it the hard way (`öl`): where the
//! hips, feet and hands are at every moment. Places are ahead, up and out to the side it gets on
//! from, in leg lengths, from the hips as it sits.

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
}

/// A figure and the back it sits on.
#[derive(Debug, Clone, Copy)]
pub struct Ride {
    pub phase: Phase,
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
}

impl Ride {
    /// How far through getting on it is; 1 sits.
    fn up(&self, u: f64) -> f64 {
        match self.phase {
            Phase::Up => u,
            Phase::Down => 1.0 - u,
            Phase::On | Phase::Fall => 1.0,
        }
    }

    pub fn hips(&self, u: f64) -> [f64; 3] {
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
        self.turned * (1.0 - part(self.up(u), 0.08, 0.5))
    }

    pub fn lean(&self, u: f64) -> f64 {
        let u = self.up(u);
        24.0 * part(u, 0.28, 0.5) * (1.0 - part(u, 0.66, 0.95))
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

    pub fn foot(&self, u: f64, near: bool) -> [f64; 3] {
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
    pub fn hands(&self, near: bool) -> [f64; 3] {
        [0.5, 0.1, if near { 0.12 } else { -0.06 }]
    }

    /// How much they do.
    pub fn grip(&self, u: f64) -> f64 {
        let u = self.up(u);
        part(u, 0.02, 0.2) * (1.0 - part(u, 0.82, 0.98))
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
