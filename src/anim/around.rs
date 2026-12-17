// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `dönüş bekle yürü koş, sol sağ`: clips that go round. One that stands turns on the spot, a step
//! at a time, the head first; one that walks goes along a curve, leaning into it. Feet on the
//! ground stay where they are.

use super::between::{carry, moves, set, settle, tips, worlds, Gait, Goals};
use super::borrow::{ease, measure, Measured, Played};
use super::{about, short, Plan};
use crate::glb::{Glb, Node};
use crate::lang::{Around, Limbs};
use crate::math::*;
use serde_json::json;

pub(super) type Local = Vec<(V3, Q, V3)>;

pub(super) fn yaw(degrees: f64) -> Q {
    q_axis_angle([0.0, 1.0, 0.0], degrees)
}

/// Turns the spine, neck and head by so much in all, and the last of them by `tip` as well.
pub(super) fn look(nodes: &[Node], local: &mut Local, upper: &[(usize, V3)], aside: f64, tip: Q) {
    let n = upper.len() as f64;
    for (k, &(i, p)) in upper.iter().enumerate() {
        let now = worlds(nodes, local);
        // All that is below turns along, so each adds its part.
        let mut q = yaw(aside / n);
        if k + 1 == upper.len() {
            q = q_mul(tip, q);
        }
        let turned = about(m_point(&now[i], p), &m_trs([0.0; 3], q, [1.0; 3]));
        set(nodes, local, &now, i, m_mul(&turned, &now[i]));
    }
}

fn below(nodes: &[Node], i: usize, top: usize) -> bool {
    i == top || nodes[i].parent.is_some_and(|p| below(nodes, p, top))
}

/// Moves a whole figure, with the feet that are no part of its body.
pub(super) fn put(nodes: &[Node], local: &mut Local, m: &Measured, by: &M4) {
    let was = worlds(nodes, local);
    set(nodes, local, &was, m.body, m_mul(by, &was[m.body]));
    for f in m.legs.iter().filter_map(|l| l.foot) {
        if !below(nodes, f, m.body) {
            let now = worlds(nodes, local);
            set(nodes, local, &now, f, m_mul(by, &was[f]));
        }
    }
}

/// The clip of `a` going round, for the script's figures.
pub(crate) fn around(
    glb: &Glb,
    a: &Plan,
    figures: &[(usize, String, Limbs)],
    how: &Around,
) -> Result<Plan, String> {
    let real = glb.json["nodes"].as_array().map_or(0, Vec::len);
    let nodes = &a.nodes[..real];
    let mut bodies = Vec::new();
    for (_, body, limbs) in figures {
        let m = measure(glb, nodes, body, limbs).map_err(|e| format!("'{body}' {e}"))?;
        bodies.push(m);
    }
    let Some(first) = bodies.first() else {
        return Err(
            "dönüş/turn needs to know whose feet to move; add a figür line (figür adam: otomatik)"
                .into(),
        );
    };
    let start = if a.info["loop"] == true {
        0.0
    } else {
        a.duration
    };
    let pose = a.world_at(start);
    if bodies.iter().any(|m| {
        let at = tips(&pose, &m.legs);
        let low = at.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        let tops = m.legs.iter().map(|l| m_point(&pose[l.upper], l.top)[1]);
        tops.fold(f64::INFINITY, f64::min) < low + 0.3 * m.high
    }) {
        return Err(format!(
            "'{}' does not {} on its feet; only a figure that stands or walks can turn",
            how.clip,
            if a.info["loop"] == true {
                "start"
            } else {
                "end"
            }
        ));
    }
    let sign = if how.left { 1.0 } else { -1.0 };
    let gait = Gait::of(a, &first.legs, first.front, first.high);
    let (times, local, mut info) = match gait.round {
        Some(_) => curve(a, nodes, &bodies, (sign, how.angle), &gait)?,
        None => spot(a, nodes, &bodies, (sign, how)),
    };
    info["front"] = json!(first.front.map(short));
    let long = times[times.len() - 1];
    let moves = moves(nodes, &local);
    Ok(Plan {
        nodes: nodes.to_vec(),
        duration: long,
        fps: a.fps,
        info,
        played: vec![Played::made("dönüş".into(), first.body, times, moves)],
        ..Plan::default()
    })
}

type Made = (Vec<f64>, Vec<Local>, serde_json::Value);

/// Round and round the same steps, on ground that goes by in a curve.
fn curve(
    a: &Plan,
    nodes: &[Node],
    bodies: &[Measured],
    (sign, angle): (f64, Option<f64>),
    gait: &Gait,
) -> Result<Made, String> {
    let long = a.duration;
    let frames = ((long * a.fps).round() as usize).max(4);
    let times: Vec<f64> = (0..=frames)
        .map(|k| long * k as f64 / frames as f64)
        .collect();
    let mut local: Vec<Local> = times
        .iter()
        .map(|&t| (0..nodes.len()).map(|i| a.local_at(i, t)).collect())
        .collect();
    let high = bodies[0].high;
    // How heavy things are, for a figure of this size.
    let fall = 9.8 * high / 0.9;
    let speed = gait.speed;
    // As sharp as it can lean for, but no spinning top.
    let usual = (0.35 * fall / speed.abs()).to_degrees().min(60.0);
    let rate = sign * angle.unwrap_or(usual);
    let lean = (speed.abs() * rate.to_radians().abs() / fall).atan();
    let lean = 0.85 * lean.to_degrees().min(40.0);
    for m in bodies {
        let g = Gait::of(a, &m.legs, m.front, m.high);
        let before: Vec<Vec<V3>> = local
            .iter()
            .map(|l| tips(&worlds(nodes, l), &m.legs))
            .collect();
        // Where a point of the ground is some time later, as the body sees it.
        let side = cross([0.0, 1.0, 0.0], g.way);
        let by = |p: V3, hub: V3, dt: f64| -> V3 {
            let r = rate.to_radians();
            let v = g.speed;
            let (ahead, aside) = match r.abs() > 1e-9 {
                true => (v * (r * dt).sin() / r, v * (1.0 - (r * dt).cos()) / r),
                false => (v * dt, 0.0),
            };
            let gone = add(scale(g.way, ahead), scale(side, aside));
            add(hub, q_rot(yaw(-rate * dt), sub(sub(p, hub), gone)))
        };
        let roll = q_axis_angle(g.way, -sign * lean);
        let flat = [-roll[0], -roll[1], -roll[2], roll[3]];
        // Round the middle of where the feet are.
        let hub = before.iter().flatten().fold([0.0; 3], |s, p| add(s, *p));
        let hub = scale(hub, 1.0 / (before.len() * m.legs.len()) as f64);
        let hub = [hub[0], 0.0, hub[2]];
        let mut goals: Vec<Goals> = Vec::new();
        let mut stand: Vec<Vec<bool>> = Vec::new();
        for i in 0..m.legs.len() {
            let at: Vec<V3> = before.iter().map(|p| p[i]).collect();
            let low = g.ground[i] + 0.025 * m.high;
            let mut down: Vec<bool> = at[..frames].iter().map(|p| p[1] < low).collect();
            if !down.contains(&true) || !down.contains(&false) {
                // Never off the ground, or never on it: as it was.
                goals.push(at.iter().map(|p| (*p, QI)).collect());
                down.push(down[0]);
                stand.push(down);
                continue;
            }
            // Each time it stands, in frames that go on past the end; the first begins in here.
            let on = |k: usize| down[k % frames];
            let mut stays: Vec<(usize, usize)> = Vec::new();
            for k in 0..frames {
                if on(k) && !on(k + frames - 1) {
                    let mut to = k;
                    while on(to + 1) {
                        to += 1;
                    }
                    stays.push((k, to));
                }
            }
            let dt = long / frames as f64;
            // How far off its old way it is at some moment of a time it stands.
            let off = |stay: (usize, usize), k: usize| -> (V3, f64) {
                let mid = 0.5 * (stay.0 + stay.1) as f64;
                let there = at[(mid.round() as usize) % frames];
                let t = (k as f64 - mid) * dt;
                let straight = sub(there, scale(g.way, g.speed * t));
                let d = sub(by(there, hub, t), straight);
                ([d[0], 0.0, d[2]], -rate * t)
            };
            let mut all = vec![([0.0; 3], 0.0); frames];
            for (n, &stay) in stays.iter().enumerate() {
                for k in stay.0..=stay.1 {
                    all[k % frames] = off(stay, k);
                }
                let next = match stays.get(n + 1) {
                    Some(&s) => s,
                    None => (stays[0].0 + frames, stays[0].1 + frames),
                };
                let (p, q) = (off(stay, stay.1), off(next, next.0));
                for k in stay.1 + 1..next.0 {
                    let u = ease((k - stay.1) as f64 / (next.0 - stay.1) as f64);
                    all[k % frames] = (lerp(p.0, q.0, u), p.1 + (q.1 - p.1) * u);
                }
            }
            all.push(all[0]);
            let each = at.iter().zip(&all);
            // The body leans, the soles do not.
            let goal = |(p, (d, y)): (&V3, &(V3, f64))| (add(*p, *d), q_mul(yaw(*y), flat));
            goals.push(each.map(goal).collect());
            down.push(down[0]);
            stand.push(down);
        }
        // Into the curve, the head level and looking where it goes.
        let aside = sign * (0.45 * rate.abs()).min(30.0);
        let level = q_lerp(QI, flat, 0.7);
        for l in &mut local {
            let leant = about(
                [hub[0], g.ground[0], hub[2]],
                &m_trs([0.0; 3], roll, [1.0; 3]),
            );
            put(nodes, l, m, &leant);
            look(nodes, l, &m.upper, aside, level);
        }
        settle(
            nodes,
            &mut local,
            m,
            (&goals, &stand),
            &|_| QI,
            (long, true),
        );
        for (o, hand, held) in a.in_hand(m.body, nodes.len()) {
            local
                .iter_mut()
                .for_each(|l| carry(nodes, l, o, hand, &held));
        }
    }
    let radius = speed.abs() / rate.to_radians().abs().max(1e-9);
    let mut info = json!({
        "loop": true, "speed": short(speed), "turn_speed": short(rate), "radius": short(radius),
    });
    if !a.info["step"].is_null() {
        info["step"] = a.info["step"].clone();
    }
    if gait.way != bodies[0].front {
        info["way"] = json!(gait.way.map(short));
    }
    Ok((times, local, info))
}

/// One foot after the other, until it faces the other way.
fn spot(a: &Plan, nodes: &[Node], bodies: &[Measured], (sign, how): (f64, &Around)) -> Made {
    let whole = how.angle.unwrap_or(90.0);
    let four = bodies.iter().any(|m| m.legs.len() > 2);
    // Each foot goes round by no more than this at a time.
    let rounds = (whole / if four { 38.0 } else { 50.0 }).ceil().max(1.0);
    let slots = 2.0 * rounds;
    // Bigger ones take their time.
    let slot = if four { 0.24 } else { 0.25 };
    let long = slot * (slots + 0.6);
    let frames = ((long * a.fps).round() as usize).max(6);
    let times: Vec<f64> = (0..=frames)
        .map(|k| long * k as f64 / frames as f64)
        .collect();
    // How far round the body is.
    let body = |u: f64| -> f64 {
        let u = u.clamp(0.0, 1.0);
        whole * if how.place { u } else { ease(u) }
    };
    let start = if a.info["loop"] == true {
        0.0
    } else {
        a.duration
    };
    let pose: Local = (0..nodes.len()).map(|i| a.local_at(i, start)).collect();
    let mut local: Vec<Local> = vec![pose.clone(); frames + 1];
    for m in bodies {
        let world = worlds(nodes, &pose);
        let at = tips(&world, &m.legs);
        let hub = at.iter().fold([0.0; 3], |s, p| add(s, *p));
        let hub = scale(hub, 1.0 / at.len() as f64);
        let hub = [hub[0], 0.0, hub[2]];
        let side = cross([0.0, 1.0, 0.0], m.front);
        // The foot on the side it turns to goes first; on four legs, with the one across.
        let first = |i: usize| -> bool {
            let left = i & 1 == 0;
            let hind = at.len() > 2 && i < 2;
            (left == (sign > 0.0)) != hind
        };
        // When a foot is on its way: from and to which turn, and how far along.
        let foot = |i: usize, t: f64| -> (f64, f64) {
            let lead = 0.3 * slot;
            let mut turned = 0.0;
            for n in 0..rounds as usize {
                let k = 2 * n + usize::from(!first(i));
                let (from, to) = (lead + slot * k as f64, lead + slot * (k + 1) as f64);
                // It comes down where the body will be half way through its stand.
                let next = match n + 1 == rounds as usize {
                    true => whole,
                    false => body((to + 0.6 * slot) / long),
                };
                if t >= to {
                    turned = next;
                } else if t > from {
                    let u = (t - from) / (to - from);
                    return (
                        turned + (next - turned) * ease(u),
                        (std::f64::consts::PI * u).sin(),
                    );
                }
            }
            (turned, 0.0)
        };
        let half = at.iter().map(|p| dot(sub(*p, hub), side).abs());
        let half = half.fold(0.0, f64::max);
        let mut goals = vec![Vec::new(); at.len()];
        let mut stand = vec![Vec::new(); at.len()];
        for (k, l) in local.iter_mut().enumerate() {
            let t = times[k];
            let u = t / long;
            // Seen from the body, if the engine turns it.
            let seen = if how.place { body(u) } else { 0.0 };
            let faces = body(u) - seen;
            let mut weight = 0.0;
            for (i, p) in at.iter().enumerate() {
                let (turned, up) = foot(i, t);
                let q = yaw(sign * (turned - seen));
                let mut g = add(hub, q_rot(q, sub(*p, hub)));
                g[1] += 0.07 * m.high * up;
                // Seen from the body, that the foot is turned by so much.
                goals[i].push((g, yaw(sign * (turned - body(u)))));
                stand[i].push(up <= 0.0);
                if at.len() == 2 {
                    weight -= dot(sub(*p, hub), side).signum() * up;
                }
            }
            // Over the foot that stands, and a little lower.
            let shift = scale(side, 0.35 * half * weight);
            let low = 0.012 * m.high * (1.0 - (std::f64::consts::PI * 2.0 * u).cos());
            let round = about(hub, &m_trs([0.0; 3], yaw(sign * faces), [1.0; 3]));
            let moved = m_trs([shift[0], -low, shift[2]], QI, [1.0; 3]);
            if k > 0 && (k < frames || faces > 0.0) {
                put(nodes, l, m, &m_mul(&round, &moved));
            }
            // The head is there first.
            let most = (0.5 * whole).min(35.0);
            let ahead = (body((u + 0.16).min(1.0)) - body(u)).min(most) * ease(6.0 * (1.0 - u));
            let ahead = ahead * ease(6.0 * u);
            if ahead > 0.0 {
                look(nodes, l, &m.upper, sign * ahead, QI);
            }
        }
        let faces = |k: usize| match how.place {
            true => QI,
            false => yaw(sign * body(times[k] / long)),
        };
        settle(
            nodes,
            &mut local,
            m,
            (&goals, &stand),
            &faces,
            (long, false),
        );
        for (o, hand, held) in a.in_hand(m.body, nodes.len()) {
            local
                .iter_mut()
                .for_each(|l| carry(nodes, l, o, hand, &held));
        }
    }
    let mut info = json!({"loop": false, "speed": 0.0});
    match how.place {
        true => info["turn_speed"] = json!(short(sign * whole / long)),
        false => info["turn"] = json!(short(sign * whole)),
    }
    (times, local, info)
}
