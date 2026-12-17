// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `yön yürü koş, sol sağ geri`: the same steps another way, while the chest and the head go on
//! facing ahead. The hips turn part of the way there and the feet do the rest; backwards the clip
//! is played from its end, as a walk backwards is.

use super::around::{look, put, yaw, Local};
use super::between::{carry, moves, settle, tips, worlds, Gait, Goals};
use super::borrow::{measure, Played};
use super::{about, short, Plan};
use crate::glb::Glb;
use crate::lang::{Heading, Limbs};
use crate::math::*;
use serde_json::json;

/// How much of a stride is left, going this many degrees off its front.
fn shorter(degrees: f64) -> f64 {
    let a = degrees.abs();
    match a <= 90.0 {
        true => 1.0 - 0.3 * a / 90.0,
        false => 0.7 - 0.05 * (a - 90.0) / 90.0,
    }
}

/// The clip of `a` going that way, for the script's figures.
pub(crate) fn heading(
    glb: &Glb,
    a: &Plan,
    figures: &[(usize, String, Limbs)],
    how: &Heading,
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
            "yön/direction needs to know whose feet to move; add a figür line (figür adam: otomatik)"
                .into(),
        );
    };
    let gait = Gait::of(a, &first.legs, first.front, first.high);
    if gait.round.is_none() || gait.way != first.front {
        return Err(format!(
            "'{}' does not walk ahead in place; yön/direction takes a walk or a run that loops and has no distance",
            how.clip
        ));
    }
    let long = a.duration;
    let frames = ((long * a.fps).round() as usize).max(4);
    let times: Vec<f64> = (0..=frames)
        .map(|k| long * k as f64 / frames as f64)
        .collect();
    // More back than ahead: the steps from their end, to the other side of what is opposite.
    let back = how.angle.abs() > 90.0;
    let off = match back {
        true => how.angle - 180.0 * how.angle.signum(),
        false => how.angle,
    };
    let mut local: Vec<Local> = times
        .iter()
        .map(|&t| {
            let t = if back { long - t } else { t };
            (0..real).map(|i| a.local_at(i, t)).collect()
        })
        .collect();
    let mut all: Vec<Vec<Vec<V3>>> = Vec::new();
    let mut part = shorter(how.angle);
    for m in &bodies {
        let at: Vec<Vec<V3>> = local
            .iter()
            .map(|l| tips(&worlds(nodes, l), &m.legs))
            .collect();
        // Hips that cannot turn under the chest leave no room for one foot to pass the other.
        if m.spine == 0 {
            let side = cross([0.0, 1.0, 0.0], m.front);
            for pair in (0..m.legs.len().saturating_sub(1)).step_by(2) {
                let apart = |p: &Vec<V3>| dot(sub(p[pair], p[pair + 1]), side).abs();
                let wide = at.iter().map(apart).sum::<f64>() / at.len() as f64;
                let far = |p: &Vec<V3>| dot(sub(p[pair], p[pair + 1]), m.front).abs();
                let far = at.iter().map(far).fold(0.0, f64::max) * off.to_radians().sin().abs();
                if far > 1e-9 {
                    part = part.min((0.65 * wide / far).max(0.1));
                }
            }
        }
        all.push(at);
    }
    for (m, at) in bodies.iter().zip(&all) {
        let g = Gait::of(a, &m.legs, m.front, m.high);
        // What the hips do; each bone of the spine gives back a little of it.
        let hips = (0.75 * off).abs().min(25.0 + 25.0 * m.spine as f64);
        let hips = if m.spine == 0 {
            0.0
        } else {
            hips * off.signum()
        };
        // What is left to the feet brings them closer to each other's way, and they keep apart.
        let left = (off - hips).to_radians().cos().max(0.5);
        let line = q_rot(yaw(off), cross([0.0, 1.0, 0.0], m.front));
        let wider = if m.spine == 0 { 0.0 } else { 1.3 / left - 1.0 };
        let wider = wider * (off.abs() / 45.0).min(1.0);
        let n = (at.len() * m.legs.len()) as f64;
        let hub = at.iter().flatten().fold([0.0; 3], |s, p| add(s, *p));
        let hub = [hub[0] / n, 0.0, hub[2] / n];
        let mut goals: Vec<Goals> = Vec::new();
        let mut stand: Vec<Vec<bool>> = Vec::new();
        for i in 0..m.legs.len() {
            let mid = at.iter().map(|p| dot(p[i], m.front)).sum::<f64>() / at.len() as f64;
            let goal = |p: &Vec<V3>| {
                let gone = dot(p[i], m.front) - mid;
                let rest = sub(sub(p[i], scale(m.front, gone)), hub);
                let way = q_rot(yaw(off), scale(m.front, part * gone));
                let rest = q_rot(yaw(hips), rest);
                let rest = add(rest, scale(line, wider * dot(rest, line)));
                (add(add(hub, rest), way), QI)
            };
            goals.push(at.iter().map(goal).collect());
            let near = g.ground[i] + 0.025 * m.high;
            stand.push(at.iter().map(|p| p[i][1] < near).collect());
        }
        let turned = about(hub, &m_trs([0.0; 3], yaw(hips), [1.0; 3]));
        for l in &mut local {
            if hips != 0.0 {
                put(nodes, l, m, &turned);
                look(nodes, l, &m.upper[..m.spine], -hips, QI);
            }
        }
        settle(
            nodes,
            &mut local,
            m,
            (&goals, &stand),
            &|_| yaw(hips),
            (long, true),
        );
        for (o, hand, held) in a.in_hand(m.body, real) {
            local
                .iter_mut()
                .for_each(|l| carry(nodes, l, o, hand, &held));
        }
    }
    let mut info = json!({
        "loop": true,
        "speed": short(part * gait.speed),
        "front": first.front.map(short),
        "way": q_rot(yaw(how.angle), first.front).map(short),
    });
    if !a.info["step"].is_null() {
        info["step"] = a.info["step"].clone();
    }
    let moves = moves(nodes, &local);
    Ok(Plan {
        nodes: nodes.to_vec(),
        duration: long,
        fps: a.fps,
        info,
        played: vec![Played::made("yön".into(), first.body, times, moves)],
        ..Plan::default()
    })
}
