// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Walking over uneven ground: slopes and stairs. The path's heights are the ground; each foot is
//! planted on it and stays put while it carries the body, and hips and knees bend to reach it.
//!
//! Everything here is in the frame of the walking body's parent (file axes, +Y up), before
//! the walk's `devam` base. Time is counted in strides ("cycles"): leg 0 swings first, as in
//! a walk on the flat.

use crate::anim::{about, Curve};
use crate::math::*;

/// A level stretch of a staircase path: from `s0` to `s1` along it, at height `y`.
#[derive(Debug, Clone)]
pub(crate) struct Level {
    s0: f64,
    s1: f64,
    /// Length on the plan (without the climb).
    run: f64,
    y: f64,
    tread: bool,
}

/// Cuts a path's climbing stretches into steps about `rise` high (evened out so that a whole
/// number fits each flight). A climbing path runs along the front edges of the steps.
pub(crate) fn stairs(c: &Curve, rise: f64) -> Result<Vec<Level>, String> {
    let (pts, cum) = (&c.pts, &c.cum);
    let dir = |i: usize| {
        let d = pts[i + 1][1] - pts[i][1];
        if d.abs() < 1e-12 {
            0.0
        } else {
            d.signum()
        }
    };
    let flat = |a: V3, b: V3| len([b[0] - a[0], 0.0, b[2] - a[2]]);
    let mut out: Vec<Level> = Vec::new();
    let mut push = |l: Level| match out.last_mut() {
        Some(p) if (p.y - l.y).abs() < 1e-9 => {
            p.s1 = l.s1;
            p.run += l.run;
            p.tread &= l.tread;
        }
        _ => out.push(l),
    };
    let mut i = 0;
    while i + 1 < pts.len() {
        let d = dir(i);
        let mut j = i + 1;
        while j + 1 < pts.len() && dir(j) == d {
            j += 1;
        }
        let (y0, y1) = (pts[i][1], pts[j][1]);
        if d == 0.0 {
            let run = (i..j).map(|k| flat(pts[k], pts[k + 1])).sum();
            push(Level {
                s0: cum[i],
                s1: cum[j],
                run,
                y: y0,
                tread: false,
            });
        } else {
            let n = ((y1 - y0).abs() / rise).round().max(1.0);
            if n > 10_000.0 {
                return Err("basamak/stairs: too many steps; give a bigger step height".into());
            }
            let step = (y1 - y0) / n;
            let (mut k, mut run, mut s0, mut from) = (i, 0.0, cum[i], pts[i]);
            for t in 1..=n as usize {
                // Where the path reaches the end of this step.
                let h = if t == n as usize {
                    y1
                } else {
                    y0 + step * t as f64
                };
                while k + 1 < j && (pts[k + 1][1] - h) * d < 0.0 {
                    k += 1;
                    run += flat(from, pts[k]);
                    from = pts[k];
                }
                let u = ((h - pts[k][1]) / (pts[k + 1][1] - pts[k][1])).clamp(0.0, 1.0);
                let to = lerp(pts[k], pts[k + 1], u);
                let s1 = cum[k] + (cum[k + 1] - cum[k]) * u;
                // You stand on the higher end of each step, going up or down.
                push(Level {
                    s0,
                    s1,
                    run: run + flat(from, to),
                    y: if d > 0.0 { h } else { h - step },
                    tread: true,
                });
                (s0, run, from) = (s1, 0.0, to);
            }
            // Coming down, the last edge drops onto the floor below.
            if d < 0.0 {
                push(Level {
                    s0: cum[j],
                    s1: cum[j],
                    run: 0.0,
                    y: y1,
                    tread: false,
                });
            }
        }
        i = j;
    }
    Ok(out)
}

/// Depth of the shallowest step, along the path.
fn tread(c: &Curve) -> Option<f64> {
    c.levels
        .iter()
        .filter(|l| l.tread && l.s1 > l.s0)
        .map(|l| l.s1 - l.s0)
        .min_by(f64::total_cmp)
}

/// The steepest climb or drop of a path: height over distance on the plan.
fn steepest(c: &Curve) -> f64 {
    c.pts
        .windows(2)
        .map(|w| {
            let run = (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]);
            (w[1][1] - w[0][1]).abs() / run.max(1e-9)
        })
        .fold(0.0, f64::max)
        .min(2.0)
}

/// Strides that suit a walk over `c` by legs of length `leg` swinging `angle` degrees: one step
/// per tread on stairs (more at a time when the treads are tiny), else a bit shorter than the
/// swing, and shorter still where it is steep, so the figure does not have to crouch.
pub(crate) fn natural_cycles(c: &Curve, leg: f64, angle: f64) -> f64 {
    let reach = 2.0 * leg * angle.to_radians().abs().sin().max(0.1);
    let step = match tread(c) {
        Some(t) if t > reach => t / (t / reach).ceil(),
        Some(t) if t >= reach / 3.0 => t,
        Some(t) => t * (reach / t).floor(),
        None => 0.75 * reach / (1.0 + 2.0 * steepest(c)),
    };
    if step <= 1e-9 {
        return 1.0;
    }
    (c.total() / (2.0 * step) - 1e-6)
        .ceil()
        .clamp(1.0, 10_000.0)
}

/// A leg at rest.
#[derive(Debug, Clone)]
pub(crate) struct Leg {
    pub hip: V3,
    pub knee: Option<V3>,
    /// Middle of the sole.
    pub foot: V3,
    /// Half the foot's length along the figure's front.
    pub half_foot: f64,
    /// The joint in the middle points backwards when bent (an animal's hock), not forwards.
    pub back: bool,
}

impl Leg {
    pub fn length(&self) -> f64 {
        len(sub(self.foot, self.hip))
    }

    /// Hip and knee angles in degrees (positive swings forward) that put the sole at `target`,
    /// seen from the side.
    pub fn angles(&self, front: V3, target: V3) -> (f64, f64) {
        // Side view: forward, up.
        let side = |a: V3, b: V3| {
            let d = sub(b, a);
            (dot(d, front), d[1])
        };
        let angle = |(x, y): (f64, f64)| y.atan2(x);
        let size = |(x, y): (f64, f64)| x.hypot(y);
        let wrap = |a: f64| {
            let d = a.to_degrees();
            d - 360.0 * (d / 360.0).round()
        };
        let want = side(self.hip, target);
        let Some(knee) = self.knee else {
            return (wrap(angle(want) - angle(side(self.hip, self.foot))), 0.0);
        };
        let (upper, lower) = (side(self.hip, knee), side(knee, self.foot));
        let (a, b) = (size(upper), size(lower));
        if a < 1e-9 || b < 1e-9 {
            return (0.0, 0.0);
        }
        let d = size(want).clamp((a - b).abs() + 1e-6 * a, a + b);
        let open = ((a * a + d * d - b * b) / (2.0 * a * d)).clamp(-1.0, 1.0);
        let thigh = angle(want) + if self.back { -open.acos() } else { open.acos() };
        let (wx, wy) = (d * angle(want).cos(), d * angle(want).sin());
        let shin = (wy - a * thigh.sin()).atan2(wx - a * thigh.cos());
        let hip = wrap(thigh - angle(upper));
        (hip, wrap(shin - angle(lower) - hip.to_radians()))
    }
}

/// A planted foot: on the ground at `at` from cycle `land` to cycle `lift`.
#[derive(Debug, Clone)]
struct Hold {
    land: f64,
    lift: f64,
    at: V3,
}

#[derive(Debug)]
pub(crate) struct Gait {
    legs: Vec<Leg>,
    holds: Vec<Vec<Hold>>,
    cycles: f64,
    run: bool,
    /// Body height over the walk, evenly sampled.
    height: Vec<f64>,
    front: V3,
    /// The steps are too long for the legs.
    pub stretched: bool,
}

/// Samples of the body's height per stride.
pub(crate) const FINE: usize = 48;

/// The body's matrix `s` (0..1) of the way along its path, at height `y`: upright, facing on.
pub(crate) fn place(c: &Curve, pivot: V3, s: f64, y: f64) -> M4 {
    let (p, _) = c.at(s);
    let t = m_trs([p[0], y, p[2]], QI, [1.0; 3]);
    match c.facing(s) {
        Some(r) => m_mul(&t, &about(pivot, &m_trs([0.0; 3], r, [1.0; 3]))),
        None => t,
    }
}

/// A smooth height for hips that their standing legs hold up no higher than `raw` (one value per
/// sample, `FINE` to a stride; `None` while no foot is down): never above the limit, and at it
/// where the figure stands, at both ends.
pub(crate) fn ride(raw: &[Option<f64>]) -> Vec<f64> {
    let total = raw.len() - 1;
    // A run's flight: from the last footing to the next one.
    let mut limit = vec![0.0; total + 1];
    let mut last = 0;
    for i in 0..=total {
        let Some(y) = raw[i] else { continue };
        let y0 = raw[last].unwrap_or(y);
        for (k, l) in limit.iter_mut().enumerate().take(i + 1).skip(last) {
            let u = if i > last {
                (k - last) as f64 / (i - last) as f64
            } else {
                1.0
            };
            *l = y0 + (y - y0) * u;
        }
        last = i;
    }
    // Lowest limit nearby, then averaged over the same window: smooth, and never above the
    // limit. Averaged twice, so the body's speed does not jump either.
    const W: usize = FINE / 4;
    let around = |i: usize, w: usize| i.saturating_sub(w)..=(i + w).min(total);
    let mut low = limit.clone();
    for (i, &y) in limit.iter().enumerate() {
        for l in &mut low[around(i, W)] {
            *l = l.min(y);
        }
    }
    let smooth = |v: &[f64]| -> Vec<f64> {
        (0..=total)
            .map(|i| {
                let near = &v[around(i, W / 2)];
                near.iter().sum::<f64>() / near.len() as f64
            })
            .collect()
    };
    let mut body = smooth(&smooth(&low));
    // It sets off from standing and comes to stand again over the first and last half step.
    let (a, b) = (body[W], body[W + 1] - body[W]);
    let (c, d) = (body[total - W], body[total - W - 1] - body[total - W]);
    for i in 0..W {
        let u = i as f64 / W as f64;
        let ease = |from: f64, to: f64, slope: f64| {
            from + (to - from) * u * u * (3.0 - 2.0 * u) + slope * W as f64 * u * u * (u - 1.0)
        };
        body[i] = ease(limit[0], a, b);
        body[total - i] = ease(limit[total], c, d);
    }
    body
}

/// A foot `v` (0..1) of the way from footing `a` to footing `b`, lifted by about `clear` of the
/// leg's length.
pub(crate) fn swing(a: V3, b: V3, v: f64, leg: f64, clear: f64) -> V3 {
    let s = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let climb = b[1] - a[1];
    let far = len([b[0] - a[0], 0.0, b[2] - a[2]]);
    // Going up, the foot lifts before it goes forward; going down, forward before it drops.
    let lead = 0.25 * (climb / (0.1 * leg)).clamp(-1.0, 1.0);
    let x = s((v - lead.max(0.0)) / (1.0 - lead.abs()));
    let clear = leg * clear * (far / (0.3 * leg)).min(1.0);
    let top = a[1].max(b[1]) + clear;
    let y = if v < 0.5 {
        a[1] + (top - a[1]) * s(v / 0.45)
    } else {
        b[1] + (top - b[1]) * s((1.0 - v) / 0.45)
    };
    let p = lerp(a, b, x);
    [p[0], y, p[2]]
}

pub(crate) struct Stride<'a> {
    pub curve: &'a Curve,
    pub pivot: V3,
    pub front: V3,
    pub cycles: u32,
    pub run: bool,
    /// How far the body bobs: up between steps for a run, down for a walk.
    pub bob: f64,
    /// Distance covered (0..1) at `u` of the walk's time.
    pub travel: &'a dyn Fn(f64) -> f64,
}

impl Gait {
    pub fn new(legs: Vec<Leg>, st: &Stride) -> Gait {
        let n = st.cycles as f64;
        let c = st.curve;
        // A foot carries the body this long either side of the moment it is right below it.
        let half = if st.run { 0.12 } else { 0.3 };
        let hold = |leg: &Leg, mid: f64, land: f64, lift: f64| {
            let s = (st.travel)(mid / n);
            // Standing still at the ends, the feet are where the body stands.
            let (s, y) = if mid <= 0.0 || mid >= n {
                (s, c.at(s).0[1])
            } else {
                c.foothold(s, leg.half_foot)
            };
            Hold {
                land,
                lift,
                at: m_point(&place(c, st.pivot, s, y), leg.foot),
            }
        };
        let holds: Vec<Vec<Hold>> = legs
            .iter()
            .enumerate()
            .map(|(k, leg)| {
                let mut h = Vec::new();
                if k == 0 {
                    h.push(hold(leg, 0.0, 0.0, 0.0));
                    for j in 0..st.cycles {
                        let m = j as f64 + 0.5;
                        h.push(hold(leg, m, m - half, m + half));
                    }
                    h.push(hold(leg, n, n, n));
                } else {
                    for j in 0..=st.cycles {
                        let m = j as f64;
                        h.push(hold(leg, m, (m - half).max(0.0), (m + half).min(n)));
                    }
                }
                h
            })
            .collect();
        let mut g = Gait {
            legs,
            holds,
            cycles: n,
            run: st.run,
            height: Vec::new(),
            front: st.front,
            stretched: false,
        };
        g.height = g.heights(st);
        g
    }

    /// The body rides as high as its standing legs let it, smoothed without ever going higher.
    fn heights(&mut self, st: &Stride) -> Vec<f64> {
        let total = st.cycles as usize * FINE;
        let at = |i: usize| i as f64 / FINE as f64;
        let hop = |c: f64| {
            let p = (2.0 * c).fract();
            st.bob * 4.0 * p * (1.0 - p)
        };
        let mut raw: Vec<Option<f64>> = Vec::with_capacity(total + 1);
        for i in 0..=total {
            let c = at(i);
            let body = place(st.curve, st.pivot, (st.travel)(c / self.cycles), 0.0);
            let inv = m_inverse(&body).unwrap_or(M_ID);
            let mut top: Option<f64> = None;
            for (leg, holds) in self.legs.iter().zip(&self.holds) {
                let Some(h) = holds.iter().find(|h| h.land <= c && c <= h.lift) else {
                    continue;
                };
                // Never quite straight on the way, so knees do not snap.
                let ease = (c.min(self.cycles - c) / 0.1).min(1.0);
                let l = leg.length() * (1.0 - 0.015 * ease);
                let v = sub(m_point(&inv, h.at), leg.hip);
                let dx = dot(v, self.front);
                if dx.abs() > 0.95 * l {
                    self.stretched = true;
                }
                let dx = dx.clamp(-0.95 * l, 0.95 * l);
                let y = v[1] + (l * l - dx * dx).sqrt();
                top = Some(top.map_or(y, |t| t.min(y)));
            }
            raw.push(top.map(|y| if st.run { y - hop(c) } else { y }));
        }
        let body = ride(&raw);
        body.iter()
            .enumerate()
            .map(|(i, y)| y + if st.run { hop(at(i)) } else { -hop(at(i)) })
            .collect()
    }

    /// Body height at `u` (0..1) of the walk's time.
    pub fn height(&self, u: f64) -> f64 {
        let x = u.clamp(0.0, 1.0) * (self.height.len() - 1) as f64;
        let i = (x as usize).min(self.height.len() - 2);
        let (a, b) = (self.height[i], self.height[i + 1]);
        a + (b - a) * (x - i as f64)
    }

    /// How far through its swing leg `k` is at `u`: 0 while it stands, 1 at the height of it.
    pub fn raised(&self, k: usize, u: f64) -> f64 {
        let c = u.clamp(0.0, 1.0) * self.cycles;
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

    /// Where a foot is at cycle `c`: planted, or swinging over to its next footing.
    fn foot(&self, k: usize, c: f64) -> V3 {
        let holds = &self.holds[k];
        let i = holds.partition_point(|h| h.land <= c).max(1) - 1;
        let a = &holds[i];
        let Some(b) = holds.get(i + 1).filter(|_| c > a.lift) else {
            return a.at;
        };
        let v = (c - a.lift) / (b.land - a.lift);
        let clear = if self.run { 0.2 } else { 0.07 };
        swing(a.at, b.at, v, self.legs[k].length(), clear)
    }

    /// Hip and knee angles of leg `k` at `u`, in degrees (positive swings forward).
    pub fn angles(&self, k: usize, u: f64, body: &M4) -> (f64, f64) {
        let leg = &self.legs[k];
        let target = match m_inverse(body) {
            Some(inv) => m_point(&inv, self.foot(k, u.clamp(0.0, 1.0) * self.cycles)),
            None => leg.foot,
        };
        leg.angles(self.front, target)
    }
}

impl Curve {
    /// The spot `distance` further on from fraction `s` (or back, if negative), measured on the
    /// plan, not up the slope.
    pub(crate) fn further(&self, s: f64, distance: f64) -> f64 {
        let total = self.total();
        let d = s.clamp(0.0, 1.0) * total;
        let last = self.pts.len() - 1;
        let flat = |i: usize| {
            let (a, b) = (self.pts[i], self.pts[i + 1]);
            (b[0] - a[0]).hypot(b[2] - a[2])
        };
        let mut left = distance.abs();
        let mut at = d;
        let mut i = self.cum.partition_point(|&c| c < d).clamp(1, last) - 1;
        loop {
            let (a, b) = (self.cum[i], self.cum[i + 1]);
            let end = if distance < 0.0 { a } else { b };
            let run = (end - at).abs() * flat(i) / (b - a).max(1e-12);
            if run >= left {
                let part = if run > 0.0 { left / run } else { 0.0 };
                return (at + (end - at) * part) / total;
            }
            left -= run;
            at = end;
            i = match distance < 0.0 {
                true if i > 0 => i - 1,
                false if i + 1 < last => i + 1,
                _ => return at / total,
            };
        }
    }

    /// Where to put a foot at fraction `s` of the path: on its step, clear of the edges.
    pub(crate) fn foothold(&self, s: f64, half_foot: f64) -> (f64, f64) {
        let total = self.total();
        let d = s.clamp(0.0, 1.0) * total;
        let ls = &self.levels;
        if ls.is_empty() {
            return (s, self.at(s).0[1]);
        }
        let i = ls.partition_point(|l| l.s1 < d).min(ls.len() - 1);
        let l = &ls[i];
        let room = half_foot * (l.s1 - l.s0) / l.run.max(1e-9);
        let lo = if i == 0 { l.s0 } else { l.s0 + room };
        let hi = if i + 1 == ls.len() { l.s1 } else { l.s1 - room };
        let d = if lo > hi {
            0.5 * (l.s0 + l.s1)
        } else {
            d.clamp(lo, hi)
        };
        (d / total, l.y)
    }
}
