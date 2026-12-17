// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Off at a run from behind cover, from lying low or from a seat: the first steps are taken while
//! the body still comes up. (From one `act` to another its pose tables see to it themselves.)

use super::around::yaw;
use super::between::{moves, set, settle, tips, worlds, Goals};
use super::borrow::{ease, measure, Measured};
use super::{Plan, Seg, Show, Track};
use crate::act::ACTIONS;
use crate::glb::Glb;
use crate::lang::{Kind, Limbs};
use crate::math::*;

/// How long it takes to come up, in seconds.
const UP: f64 = 0.55;

type Local = Vec<(V3, Q, V3)>;

/// Ends down low, so that what comes next has to come up from there.
pub(super) fn ends_low(seg: &Seg) -> bool {
    let Kind::Act(a) = &seg.kind else {
        return false;
    };
    let crouches = matches!(seg.performer.as_deref(), Some(Show::Person(p)) if p.stays_down);
    let action = &ACTIONS[a.action];
    action.ends_low() || action.drags() || action.sits && action.stays() || crouches
}

/// What a walk does not move (the head) goes back to rest with it, rather than stay as it was
/// down there.
pub(super) fn let_go(tracks: &mut [(usize, Track)]) {
    let after: Vec<(usize, Seg)> = tracks
        .iter()
        .flat_map(|(_, tr)| tr.moves.windows(2))
        .filter(|w| ends_low(&w[0]) && matches!(w[1].kind, Kind::Walk(_)))
        .map(|w| (w[0].line, w[1].clone()))
        .collect();
    for (line, walk) in after {
        for (_, tr) in tracks.iter_mut() {
            let was = |s: &&Seg| s.line == line && matches!(s.kind, Kind::Limb(_));
            let Some(own) = tr.rots.iter().find(was) else {
                continue;
            };
            if tr.rots.iter().any(|s| s.line == walk.line) {
                continue;
            }
            let still = Seg {
                kind: Kind::Rotate([0.0, 1.0, 0.0], 0.0, 0.0),
                pivot: own.pivot,
                curve: None,
                gait: None,
                ..walk.clone()
            };
            tr.rots.push(still);
            tr.rots.sort_by(|a, b| a.start.total_cmp(&b.start));
        }
    }
}

impl Plan {
    /// Softens each walk (or climb over a wall) that begins from down low.
    pub(crate) fn rise_to_go(&mut self, glb: &Glb, figures: &[(usize, String, Limbs)]) {
        let real = glb.json["nodes"].as_array().map_or(0, Vec::len);
        let nodes = self.nodes[..real].to_vec();
        for (_, name, limbs) in figures.iter().filter(|f| !f.2.four) {
            let Ok(m) = measure(glb, &nodes, name, limbs) else {
                continue;
            };
            if m.legs.is_empty() {
                continue;
            }
            let mine = self
                .tracks
                .iter()
                .filter(|(i, _)| self.moves_for(*i) == m.body);
            let spans: Vec<(f64, f64)> = mine
                .flat_map(|(_, tr)| tr.moves.windows(2))
                .filter(|w| ends_low(&w[0]))
                .filter(|w| match &w[1].kind {
                    Kind::Walk(_) => true,
                    Kind::Act(a) => a.wall.is_some() || a.heads,
                    _ => false,
                })
                .map(|w| (w[1].start, UP.min(0.6 * (w[1].end - w[1].start))))
                .filter(|s| s.0 > 1e-6 && s.0 < self.duration)
                .collect();
            if spans.is_empty() {
                continue;
            }
            let joints = joints(&m);
            let frames = ((self.duration * self.fps).round() as usize).max(2);
            let mut times: Vec<f64> = (0..=frames)
                .map(|k| self.duration * k as f64 / frames as f64)
                .collect();
            let segs = self.tracks.iter().flat_map(|(_, tr)| &tr.moves);
            times.extend(segs.flat_map(|s| [s.start - 1e-3, s.start, s.end]));
            times.extend(spans.iter().map(|s| s.0 + s.1));
            times.retain(|t| (0.0..=self.duration).contains(t));
            times.sort_by(f64::total_cmp);
            times.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
            let mut local: Vec<Local> = times
                .iter()
                .map(|&t| (0..real).map(|i| self.moved_at(i, t)).collect())
                .collect();
            for (from, long) in spans {
                let first = times.partition_point(|t| *t < from - 1e-5);
                let last = times.partition_point(|t| *t < from + long - 1e-5);
                if first == 0 || last >= times.len() || last < first + 2 {
                    continue;
                }
                let low = local[first - 1].clone();
                let was = worlds(&nodes, &low);
                // At its very start, where the walk itself would have it.
                let start: Local = (0..real).map(|i| self.moved_at(i, from + 1e-6)).collect();
                let begins = worlds(&nodes, &start);
                let feet = tips(&was, &m.legs);
                // Turning round, it rises a little, for its legs to pass under it.
                let faced = heading(&m, &was);
                let all = around(heading(&m, &begins) - faced, 0.0);
                let turns = all.abs() / 180.0;
                // It turns about its hips, wherever the node of its body is.
                let tops = m
                    .legs
                    .iter()
                    .map(|l| m_point(&m.rest[l.upper], l.top))
                    .fold([0.0; 3], add);
                let mid = scale(tops, 1.0 / m.legs.len() as f64);
                let own = m_point(&m_inverse(&m.rest[m.body]).unwrap_or(M_ID), mid);
                let middle = |w: &[M4]| m_point(&w[m.body], own);
                let hips = middle(&was);
                // From the last moment down there to the first on its way as if nothing was.
                let mut part: Vec<Local> = local[first - 1..=last].to_vec();
                let mut faces = Vec::new();
                let mut goals: Vec<Goals> = vec![Vec::new(); m.legs.len()];
                for (k, l) in part.iter_mut().enumerate() {
                    let u = ((times[first - 1 + k] - from) / long).clamp(0.0, 1.0);
                    let w = ease(u);
                    let now = worlds(&nodes, l);
                    let steps = tips(&now, &m.legs);
                    // It has gone on from there meanwhile.
                    let gone = sub(middle(&now), middle(&begins));
                    let gone = if u < 1e-4 {
                        [0.0; 3]
                    } else {
                        [gone[0], 0.0, gone[2]]
                    };
                    for (i, goal) in goals.iter_mut().enumerate() {
                        // Each foot leaves where it was for the way it goes now.
                        let x = ease((u / 0.8).min(1.0));
                        let off = sub(feet[i], hips);
                        let stood = add(hips, q_rot(yaw(all * x), off));
                        let mut at = lerp(stood, steps[i], x);
                        let far = len(sub(steps[i], feet[i]));
                        let up = (0.4 * far).min(0.06 * m.high) * (std::f64::consts::PI * x).sin();
                        at[1] = at[1].max(feet[i][1].min(steps[i][1])) + up;
                        // The foot goes over from lying flat to the way it is in the walk, and its
                        // toes stay above the ground however it tips.
                        let Some(f) = m.legs[i].foot.filter(|_| k > 0) else {
                            goal.push((at, QI));
                            continue;
                        };
                        let pitch = |w: &[M4]| {
                            let moved = m_mul(&w[f], &m_inverse(&m.rest[f]).unwrap_or(M_ID));
                            m_dir(&moved, m.front)[1].clamp(-1.0, 1.0).asin()
                        };
                        let tips_ = pitch(&was) * (1.0 - w) + pitch(&now) * w;
                        let floor = feet[i][1].min(steps[i][1]);
                        at[1] = at[1].max(floor + 0.2 * m.high * (-tips_).max(0.0).sin());
                        goal.push((at, QI));
                    }
                    if k == 0 {
                        faces.push(yaw(faced));
                        continue;
                    }
                    let body = m_decompose(&now[m.body]);
                    let there = m_decompose(&was[m.body]);
                    for (i, (at, old)) in l.iter_mut().zip(&low).enumerate() {
                        // About its joint, so that no limb comes off.
                        let joint = joints.iter().find(|j| j.0 == i).map_or([0.0; 3], |j| j.1);
                        let on = |p: &(V3, Q, V3)| m_point(&m_trs(p.0, p.1, p.2), joint);
                        let (a, q) = (lerp(on(old), on(at), w), q_lerp(old.1, at.1, w));
                        let off = m_point(&m_trs([0.0; 3], q, at.2), joint);
                        *at = (sub(a, off), q, at.2);
                    }
                    let over = 0.2 * m.high * turns * (std::f64::consts::PI * w).sin();
                    let place = lerp(add(hips, gone), middle(&now), w);
                    // Round the way it began to turn, and upright (or not) apart from that.
                    let to = heading(&m, &now);
                    let turn = around(to - faced, all);
                    let (a, b) = (q_mul(yaw(-faced), there.1), q_mul(yaw(-to), body.1));
                    let turned = q_mul(yaw(faced + turn * w), q_lerp(a, b, w));
                    let place = add(place, [0.0, over, 0.0]);
                    let put = m_mul(
                        &m_trs(place, turned, body.2),
                        &m_trs(scale(own, -1.0), QI, [1.0; 3]),
                    );
                    let mixed = worlds(&nodes, l);
                    set(&nodes, l, &mixed, m.body, put);
                    // The feet tip as they did and as they will, not as the shins do meanwhile.
                    let mixed = worlds(&nodes, l);
                    for (leg, goal) in m.legs.iter().zip(&mut goals) {
                        let (Some(f), Some(last)) = (leg.foot, goal.last_mut()) else {
                            continue;
                        };
                        let q = |w: &[M4]| m_decompose(&w[f]).1;
                        let (a, b) = (q_mul(yaw(-faced), q(&was)), q_mul(yaw(-to), q(&now)));
                        let is = q(&mixed);
                        let back = [-is[0], -is[1], -is[2], is[3]];
                        let goes = q_mul(yaw(faced + turn * w), q_lerp(a, b, w));
                        last.1 = q_norm(q_mul(goes, back));
                    }
                    faces.push(yaw(faced + turn * w));
                }
                let stand = vec![vec![true; part.len()]; m.legs.len()];
                settle(
                    &nodes,
                    &mut part,
                    &m,
                    (&goals, &stand),
                    &|k| faces[k],
                    (long, false),
                );
                // Other things in the scene are none of its business.
                let mine: Vec<bool> = (0..real).map(|i| self.under(m.body, i)).collect();
                for (to, l) in local[first..last].iter_mut().zip(part.into_iter().skip(1)) {
                    for (i, at) in l.into_iter().enumerate().filter(|(i, _)| mine[*i]) {
                        to[i] = at;
                    }
                }
            }
            let changed = moves(&nodes, &local);
            self.overrule(times, changed);
        }
    }
}

/// Which way a figure faces, however far it bends down.
fn heading(m: &Measured, now: &[M4]) -> f64 {
    let moved = m_mul(&now[m.body], &m_inverse(&m.rest[m.body]).unwrap_or(M_ID));
    let (front, up) = (m_dir(&moved, m.front), m_dir(&moved, [0.0, 1.0, 0.0]));
    // However far it bends down and over: lying on its belly, its head is ahead.
    let ahead = sub(scale(front, up[1]), scale(up, front[1]));
    let side = cross(m.front, ahead)[1];
    side.atan2(dot(ahead, m.front)).to_degrees()
}

/// The same angle, as near to another as full turns allow.
fn around(a: f64, near: f64) -> f64 {
    a - 360.0 * ((a - near) / 360.0).round()
}

/// The point each limb turns about, in its own frame.
fn joints(m: &Measured) -> Vec<(usize, V3)> {
    let own = |i: usize, p: V3| m_point(&m_inverse(&m.rest[i]).unwrap_or(M_ID), p);
    let mut all = m.upper.clone();
    for l in &m.legs {
        all.push((l.upper, l.top));
        all.extend(l.lower);
    }
    for a in &m.arms {
        all.push((a.upper, own(a.upper, a.top)));
        all.extend(a.lower.map(|i| (i, own(i, a.mid))));
    }
    all
}
