// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! What a figure has on it: a pistol at the hip, a rifle on the back, a sword on the other side.
//! `silah-çek` gets it into the hands, `kılıfla` puts it back, `doldur` changes the magazine.

use super::{Carried, Thing};
use crate::act::through;
use crate::anim::borrow::{ease, Measured};
use crate::anim::Plan;
use crate::glb::{Glb, Node};
use crate::math::*;
use crate::rig;

/// How far into drawing the hand is at the weapon, and when it has it.
const THERE: f64 = 0.38;
const GRAB: f64 = 0.42;

/// When in changing a magazine the hand is at it, pulls it out, is at the belt, and back.
const CHANGE: [f64; 9] = [0.0, 0.16, 0.2, 0.34, 0.48, 0.56, 0.72, 0.84, 1.0];
const OUT: f64 = 0.2;
const IN: f64 = 0.84;

/// A thing's place on the body, all as at rest in the scene.
#[derive(Debug, Clone)]
pub(super) struct Worn {
    /// The part of the body it goes with.
    pub on: usize,
    pub grip: V3,
    pub way: V3,
    pub up: V3,
    /// Which way it comes off, and where the elbow is then: ahead, to its side, up.
    pub off: V3,
    pub elbow: V3,
    /// Where it points half way to the hands, and its upper side: so it always turns the same way
    /// round.
    pub by: (V3, V3),
}

/// How much a weapon is in the hands at some moment.
#[derive(Clone, Copy)]
pub(super) struct State {
    /// How much the right and the left arm are at it.
    pub arms: [f64; 2],
    /// From its place on the body (0) to where the stance has it (1).
    pub up: f64,
    /// It goes with the hand, not with the body.
    pub held: bool,
}

impl Carried {
    /// How far it is drawn (0..1).
    fn drawn(&self, t: f64) -> f64 {
        let Some(first) = self.events.first() else {
            return if self.worn_only { 0.0 } else { 1.0 };
        };
        let before = if first.2 { 0.0 } else { 1.0 };
        self.events.iter().fold(before, |was, &(a, b, out)| {
            if t <= a {
                return was;
            }
            let u = ((t - a) / (b - a).max(1e-9)).min(1.0);
            if out {
                u
            } else {
                1.0 - u
            }
        })
    }

    pub(super) fn state(&self, t: f64) -> State {
        let u = self.drawn(t);
        let right = ease(u / THERE);
        State {
            arms: [
                right,
                match self.kind {
                    3 => right,
                    _ => ease((u - 0.5) / 0.45),
                },
            ],
            up: ease((u - GRAB) / (1.0 - GRAB)),
            held: u >= GRAB,
        }
    }

    /// How far into changing the magazine it is.
    pub(super) fn change(&self, t: f64) -> Option<f64> {
        let one = self.reloads.iter().find(|r| r.0 < t && t < r.1)?;
        Some((t - one.0) / (one.1 - one.0).max(1e-9))
    }

    /// Moments worth a key of their own.
    pub(super) fn gear_times(&self) -> Vec<f64> {
        let mut out = Vec::new();
        for &(a, b, draw) in &self.events {
            let at = |u: f64| a + (b - a) * if draw { u } else { 1.0 - u };
            // Right before and after it changes hands.
            out.extend([a, at(THERE), at(GRAB) - 1e-3, at(GRAB), at(GRAB) + 1e-3, b]);
        }
        for &(a, b) in &self.reloads {
            out.extend(CHANGE.iter().map(|u| a + (b - a) * u));
        }
        out
    }

    /// When the hands are closed on it.
    pub(super) fn grips(&self) -> Vec<(f64, f64)> {
        let steps = 200;
        let at = |k: usize| self.from + (self.to - self.from) * k as f64 / steps as f64;
        let mut out: Vec<(f64, f64)> = Vec::new();
        let mut since = None;
        for k in 0..=steps {
            let open = self.dies.is_some_and(|d| at(k) >= d.drops);
            let on = !open && self.drawn(at(k)) >= THERE - 0.06;
            if on && since.is_none() {
                since = Some(at(k));
            }
            if let (Some(a), true) = (since, !on || k == steps) {
                out.push((a, at(k)));
                since = None;
            }
        }
        out.retain(|g| g.1 > g.0 + 1e-6);
        out
    }
}

/// How much the weapon is brought in and tilted for it.
pub(super) fn tilt(u: f64) -> f64 {
    ease(u / 0.15) * ease((1.0 - u) / 0.15)
}

/// Where the hand is meanwhile: from its place on the weapon `on`, to the magazine's end `mag`,
/// out along `down`, to the belt and back.
pub(super) fn fetch(u: f64, on: V3, mag: V3, down: V3, belt: V3) -> V3 {
    let out = add(mag, down);
    let all = [on, mag, mag, out, belt, belt, out, mag, on];
    std::array::from_fn(|c| through(&CHANGE, &|i| all[i][c], u))
}

/// The magazine is in the hand, not in the weapon.
pub(super) fn out(u: f64) -> bool {
    (OUT..IN).contains(&u)
}

/// Points of a figure's surface at rest, without those of its arms.
fn surface(glb: &Glb, nodes: &[Node], m: &Measured) -> Vec<V3> {
    let below = |mut i: usize, top: usize| loop {
        if i == top {
            return true;
        }
        match nodes[i].parent {
            Some(p) => i = p,
            None => return false,
        }
    };
    let own = |i: usize| below(i, m.body) && !m.arms.iter().any(|a| below(i, a.upper));
    if let Ok(all) = rig::flesh(glb, nodes, &m.rest) {
        let mine: Vec<V3> = all.iter().filter(|p| own(p.0)).map(|p| p.1).collect();
        if !mine.is_empty() {
            return mine;
        }
    }
    let mut out = Vec::new();
    for i in (0..nodes.len()).filter(|&i| own(i)) {
        let Some(prims) = nodes[i].mesh.and_then(|k| glb.mesh_prims(k).ok()) else {
            continue;
        };
        for p in prims {
            // Boxes have corners only: points along each edge as well.
            for t in &p.idx {
                let c = t.map(|k| {
                    m_point(
                        &m.rest[i],
                        p.pos.get(k as usize).copied().unwrap_or_default(),
                    )
                });
                for k in 0..3 {
                    out.extend((0..4).map(|x| lerp(c[k], c[(k + 1) % 3], f64::from(x) / 4.0)));
                }
            }
        }
    }
    out
}

/// Where a figure wears the things of a stance.
pub(super) fn places(
    glb: &Glb,
    nodes: &[Node],
    m: &Measured,
    (kind, left, things): (usize, bool, &[Thing]),
) -> Vec<Worn> {
    let skin = surface(glb, nodes, m);
    let right = scale(
        norm(cross(m.front, [0.0, 1.0, 0.0])),
        if left { -1.0 } else { 1.0 },
    );
    let see = |v: V3| {
        add(
            add(scale(m.front, v[0]), scale(right, v[1])),
            [0.0, v[2], 0.0],
        )
    };
    let hip = scale(
        add(
            m_point(&m.rest[m.legs[0].upper], m.legs[0].top),
            m_point(&m.rest[m.legs[1].upper], m.legs[1].top),
        ),
        0.5,
    );
    let neck = scale(add(m.arms[0].top, m.arms[1].top), 0.5);
    let high = m.high;
    // How far the body goes that way at some height, near the line there.
    let far = |from: V3, way: V3| {
        let across = cross(way, [0.0, 1.0, 0.0]);
        let near = skin.iter().filter(|p| {
            let d = sub(**p, from);
            d[1].abs() < 0.14 * high && dot(d, across).abs() < 0.2 * high
        });
        let most = near
            .map(|p| dot(sub(*p, from), way))
            .fold(f64::MIN, f64::max);
        if most > 0.02 * high {
            most.min(0.6 * high)
        } else {
            0.15 * high
        }
    };
    let chest = match m.spine {
        0 => m.body,
        n => m.upper[n - 1].0,
    };
    let gap = 0.015 * high;
    let one = |(k, t): (usize, &Thing)| match (kind, k) {
        (0, _) => {
            let from = add(hip, [0.0, 0.04 * high, 0.0]);
            let out = far(from, right) + t.thick + gap;
            Worn {
                on: m.body,
                grip: add(from, scale(right, out)),
                way: see([-0.12, 0.0, -1.0]),
                up: see([1.0, 0.0, -0.12]),
                off: [0.12, 0.1, 0.34],
                elbow: [-0.85, 0.35, -0.2],
                by: ([0.75, 0.0, -0.65], [0.65, 0.0, 0.75]),
            }
        }
        (1, 0) => {
            let from = add(neck, [0.0, -0.2 * high, 0.0]);
            let out = far(from, scale(m.front, -1.0)) + t.thick + gap;
            Worn {
                on: chest,
                grip: add(
                    add(neck, see([0.0, 0.14 * high, -0.06 * high])),
                    scale(m.front, -out),
                ),
                way: see([0.0, -0.45, -0.893]),
                up: see([0.0, -0.893, 0.45]),
                off: [0.1, 0.5, 0.55],
                elbow: [0.1, 0.75, 0.6],
                by: ([0.55, -0.45, -0.7], [0.5, -0.5, 0.7]),
            }
        }
        (_, 0) => {
            let from = add(hip, [0.0, 0.1 * high, 0.0]);
            let out = far(from, scale(right, -1.0)) + t.wide + gap;
            Worn {
                on: m.body,
                grip: add(add(from, scale(right, -out)), scale(m.front, 0.16 * high)),
                way: see([-0.85, 0.0, -0.53]),
                up: see([0.0, -1.0, 0.0]),
                off: [0.5, 0.35, 0.6],
                elbow: [0.5, 0.6, -0.5],
                by: ([0.1, -1.0, 0.1], [0.8, 0.0, -0.6]),
            }
        }
        // A shield on the back.
        _ => {
            let from = add(neck, [0.0, -0.3 * high, 0.0]);
            let out = far(from, scale(m.front, -1.0)) + gap;
            Worn {
                on: chest,
                grip: add(from, scale(m.front, -out)),
                way: scale(m.front, -1.0),
                up: [0.0, 1.0, 0.0],
                off: [0.0, -1.3, 0.1],
                elbow: [-0.2, -0.8, 0.2],
                by: ([0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
            }
        }
    };
    let worn = if kind <= 1 { 1 } else { things.len() };
    things.iter().take(worn).enumerate().map(one).collect()
}

/// Where spare magazines are: on the belt, at the side of the hand that gets them.
pub(super) fn belt(glb: &Glb, nodes: &[Node], m: &Measured, left: bool) -> V3 {
    let skin = surface(glb, nodes, m);
    let side = scale(
        norm(cross(m.front, [0.0, 1.0, 0.0])),
        if left { 1.0 } else { -1.0 },
    );
    let hip = scale(
        add(
            m_point(&m.rest[m.legs[0].upper], m.legs[0].top),
            m_point(&m.rest[m.legs[1].upper], m.legs[1].top),
        ),
        0.5,
    );
    let from = add(hip, [0.0, 0.1 * m.high, 0.0]);
    let near = skin
        .iter()
        .filter(|p| (p[1] - from[1]).abs() < 0.12 * m.high);
    let out = near
        .map(|p| dot(sub(*p, from), side))
        .fold(0.12 * m.high, f64::max);
    add(
        add(from, scale(side, out.min(0.5 * m.high) + 0.02 * m.high)),
        scale(m.front, 0.08 * m.high),
    )
}

impl Plan {
    /// Once all lines are read: fingers close on what is drawn, and magazines find their weapon.
    pub(in crate::anim) fn ready_gear(&mut self) {
        let all = self.stances.clone();
        for s in all {
            let (body, left, grips) = (s.body, s.left, s.grips());
            for (k, shape) in super::shapes(s.kind).into_iter().enumerate() {
                let side = if (k == 0) != left { 1 } else { 0 };
                for at in &grips {
                    self.close_hand(body, side, *at, shape);
                }
            }
        }
    }

    /// `doldur`, for the gun that is in hand then.
    pub(super) fn add_reload(
        &mut self,
        body: usize,
        (from, to): (f64, f64),
        mag: Option<Thing>,
    ) -> Result<(), String> {
        let mid = 0.5 * (from + to);
        let s = self.stances.iter_mut().rev().find(|s| {
            s.body == body && s.kind <= 1 && s.from <= mid && mid <= s.to && s.drawn(mid) > 0.5
        });
        let Some(s) = s else {
            return Err("doldur/reload needs a pistol or a rifle in hand at that time; write it under a line like  adam: duruş tüfek tufek".into());
        };
        if let Some(mag) = mag {
            if s.things.is_empty() {
                return Err("doldur/reload takes a magazine only for a gun that is named: duruş tüfek tufek".into());
            }
            s.things.truncate(1);
            s.things.push(mag);
        }
        s.reloads.push((from, to));
        Ok(())
    }
}
