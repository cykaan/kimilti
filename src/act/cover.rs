// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Behind cover (`siper sandık`, `gözetle sandık`, `siperden-ateş sandık`): how deep the figure
//! goes down to be out of sight, and how far up or out to the side to see or shoot past it, for a
//! thing as near, wide and high as it happens to be.

use super::*;

/// A thing to hide behind as the figure before it sees it, in leg lengths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cover {
    /// How far ahead of the hips it begins, and how high over the ground it ends.
    pub near: f64,
    pub top: f64,
    /// Where it ends on either side of the hips: to the left (below 0) and to the right.
    pub left: f64,
    pub right: f64,
    /// How deep it crouches to be hidden, and to look or shoot over it (0..1).
    hide: f64,
    over: f64,
    /// How far it leans out instead, to its right or (below 0) to its left.
    out: f64,
    /// Leaning over, in degrees.
    roll: f64,
    /// Moved back, so as not to touch it.
    back: f64,
}

/// Further than this it does not lean out.
const FAR: f64 = 1.15;

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Cover {
    pub fn new(near: f64, top: f64, (left, right): (f64, f64)) -> Cover {
        Cover {
            near,
            top,
            left,
            right,
            hide: 0.0,
            over: 0.0,
            out: 0.0,
            roll: 0.0,
            back: 0.0,
        }
    }
}

/// A crouch `k` (0..1) deep: down on one knee at its deepest.
fn crouch(k: f64, p: &mut [f64; N]) {
    let knee = smooth((k - 0.35) / 0.45);
    p[DROP] = 0.04 + 0.67 * k;
    p[LEAN] = 3.0 + 67.0 * k * k;
    p[FWD] = -0.1 * k;
    p[L_FOOT] = 0.22 * knee;
    p[R_FOOT] = -0.34 * knee;
}

impl Performer {
    /// A pose of the tables as it is behind this cover.
    pub(super) fn covered(&self, c: &Cover, p: &mut [f64; N]) {
        let (into, out) = (p[IN], p[PEEK]);
        let (mut a, mut b) = ([0.0; N], [0.0; N]);
        crouch(c.hide, &mut a);
        crouch(c.over, &mut b);
        // Looks ahead, whatever the body does.
        (a[NOD], b[NOD]) = (0.2 * a[LEAN], -0.85 * b[LEAN]);
        if c.out != 0.0 {
            let side = c.out.signum();
            let high = self.head_over_hips();
            b[ROLL] = side * c.roll;
            b[ASIDE] = c.out - side * high * c.roll.to_radians().sin();
            // A step that way to lean on.
            let foot = if side > 0.0 { R_OUT } else { L_OUT };
            b[foot] = b[ASIDE] + side * 0.1;
            let up = if side > 0.0 { R_FOOT } else { L_FOOT } + 1;
            p[up] += 0.28 * out * (1.0 - out) * into;
        }
        for c in [
            DROP, LEAN, FWD, NOD, ROLL, ASIDE, R_OUT, L_OUT, R_FOOT, L_FOOT,
        ] {
            p[c] += into * (a[c] + (b[c] - a[c]) * out);
        }
        p[FWD] += into * c.back;
        if ACTIONS[self.action].again.is_none() {
            // Standing up straight, its hands would be in the wall.
            let k = c.hide + (c.over - c.hide) * out;
            for arm in [R_ARM, L_ARM] {
                p[arm + SWING] -= 26.0 * into * (1.0 - k);
            }
        }
    }

    /// Out of sight behind its cover (0..1), when that is what the move is for.
    pub fn hidden(&self, u: f64) -> Option<f64> {
        let own = self.cover.as_ref().map(|_| {
            let p = self.table(u);
            p[IN] * (1.0 - p[PEEK])
        });
        match self.leaves(u) {
            Some((from, x)) if from.hidden > 0.0 => {
                let own = own.unwrap_or(0.0);
                Some(from.hidden + (own - from.hidden) * x)
            }
            _ => own,
        }
    }

    fn head_over_hips(&self) -> f64 {
        let (lo, hi) = self.head_box();
        (0.5 * (lo + hi) - self.hips[1]) / self.leg
    }

    /// From where to where the head goes up, standing.
    fn head_box(&self) -> (f64, f64) {
        let of = |head: bool| {
            let all = self.shape.iter();
            let all = all.filter(move |(j, _)| match head {
                true => matches!(j, Some(Joint::Head)),
                false => j.is_none(),
            });
            all.map(|(_, q)| q[1]).fold(
                (f64::INFINITY, f64::NEG_INFINITY),
                |(a, b): (f64, f64), y| (a.min(y), b.max(y)),
            )
        };
        let (lo, hi) = of(true);
        if lo < hi {
            return (lo, hi);
        }
        // The head is a part of the body: the top eighth of the figure.
        let hi = of(false).1.max(self.hips[1]);
        (hi - 0.125 * (hi - self.floor), hi)
    }

    /// The body and head in a pose, over the spot they are made on: where a point goes.
    fn crouched(&self, k: f64, at: V3, head: bool) -> V3 {
        let mut p = [0.0; N];
        crouch(k, &mut p);
        p[NOD] = 0.2 * p[LEAN];
        let pose = Pose {
            body: M_ID,
            p,
            legs: Vec::new(),
            reach: Vec::new(),
            grip: 0.0,
        };
        let at = match head {
            true => m_point(&self.limb(&pose, Some(Joint::Head)), at),
            false => at,
        };
        let at = add(self.hips, q_rot(self.bend(&p), sub(at, self.hips)));
        let moved = scale(self.front, p[FWD] * self.leg);
        add(at, add(moved, [0.0, -p[DROP] * self.leg, 0.0]))
    }

    /// The highest (or with `ahead` the furthest) its body and head get, `k` deep, in leg lengths.
    fn reaches(&self, k: f64, ahead: bool) -> f64 {
        let all = self.shape.iter().filter_map(|(j, q)| match j {
            None => Some(self.crouched(k, *q, false)),
            Some(Joint::Head) => Some(self.crouched(k, *q, true)),
            _ => None,
        });
        let far = all.map(|p| match ahead {
            true => dot(sub(p, self.hips), self.front),
            false => p[1] - self.floor,
        });
        far.fold(f64::NEG_INFINITY, f64::max) / self.leg
    }

    /// Works out how to hide there, and how to look (or shoot) past it: over it when it can,
    /// otherwise round the nearer side, or the side it is told (`Some(true)`: the left).
    pub(crate) fn take_cover(
        &self,
        mut c: Cover,
        (peeks, shoots): (bool, bool),
        side: Option<bool>,
        unit: f64,
    ) -> Result<Cover, String> {
        if !(0.3..=1.3).contains(&c.near) {
            return Err(format!(
                "it begins {:.2} in front of the figure; stand about {:.2} away",
                c.near * unit,
                0.6 * unit
            ));
        }
        // The shallowest crouch for which something is so.
        let deep = |ok: &dyn Fn(f64) -> bool| {
            let all = (0..=100).map(|i| f64::from(i) / 100.0);
            all.into_iter().find(|k| ok(*k))
        };
        let Some(hide) = deep(&|k| self.reaches(k, false) < c.top - 0.02) else {
            return Err(format!(
                "it is {:.2} high, too low to hide this figure even on one knee ({:.2}); lie down behind it: yat/prone",
                c.top * unit,
                (self.reaches(1.0, false) + 0.02) * unit
            ));
        };
        // Behind something high it still keeps low a little.
        c.hide = hide.max(0.12);
        c.over = c.hide;
        c.back = (c.near - 0.05 - self.reaches(c.hide, true)).clamp(-0.36, 0.0);
        if !peeks {
            return Ok(c);
        }
        let (lo, hi) = self.head_box();
        let eyes = add(self.hips, [0.0, 0.5 * (lo + hi) - self.hips[1], 0.0]);
        let mut shoulders = self.hips;
        shoulders[1] = self
            .arms
            .iter()
            .map(|a| a.shoulder[1])
            .fold(eyes[1], f64::min);
        // Deep enough to show no more than it has to.
        let sees = |k: f64| {
            let high = |p: V3, head: bool| (self.crouched(k, p, head)[1] - self.floor) / self.leg;
            high(eyes, true) > c.top + 0.03 && (!shoots || high(shoulders, false) > c.top + 0.05)
        };
        let over = (0..=100)
            .rev()
            .map(|i| f64::from(i) / 100.0)
            .find(|k| sees(*k));
        if let (Some(k), None) = (over, side) {
            c.over = k.min(c.hide);
            return Ok(c);
        }
        // Its head past the edge, and for a shot the weapon too.
        let clear = 0.5 * (hi - lo) / self.leg;
        // The weapon is on its right.
        let (left, right) = match shoots {
            true => (clear + 0.35, clear + 0.23),
            false => (clear, clear),
        };
        let (left, right) = (left - c.left, right + c.right);
        let goes_left = side.unwrap_or(left < right);
        let far = if goes_left { left } else { right }.max(0.2);
        if far > FAR {
            let name = if goes_left { "left" } else { "right" };
            let over = match over {
                Some(_) => "; or look over it: leave out the side",
                None => "",
            };
            return Err(format!(
                "its {name} edge is {:.2} to the side, too far to lean past it; stand {:.2} nearer to it{over}",
                if goes_left { -c.left } else { c.right } * unit,
                (far - FAR + 0.05) * unit
            ));
        }
        c.out = if goes_left { -far } else { far };
        c.roll = 20.0 * (far / 0.6).min(1.0);
        Ok(c)
    }
}
