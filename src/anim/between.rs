// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `geçiş yürü -> koş`: a clip that leads from one to another. Both go on step by step while the
//! one gives way to the other; the speed changes evenly, and a foot that stands stays where it is
//! on ground that goes by at that speed.

use super::borrow::{ease, knee, measure, origin, Measured, Moves, Played, Reach};
use super::{about, short, Plan};
use crate::glb::Glb;
use crate::lang::Limbs;
use crate::math::*;
use crate::rig;
use serde_json::json;

/// What one of the two clips does with the feet of a figure.
pub(super) struct Gait {
    /// One round of all its steps in seconds; none for a clip that does not walk.
    pub round: Option<f64>,
    pub speed: f64,
    /// Which way it goes: where its front is, or back, or aside.
    pub way: V3,
    /// How high each foot is at its lowest.
    pub ground: Vec<f64>,
}

/// Moments in a round that are looked at to see how the feet go.
const LOOK: usize = 48;

pub(super) fn tips(world: &[M4], legs: &[Reach]) -> Vec<V3> {
    legs.iter()
        .map(|l| m_point(&world[l.holds], l.own))
        .collect()
}

impl Gait {
    pub fn of(plan: &Plan, legs: &[Reach], front: V3, high: f64) -> Gait {
        let speed = plan.info["speed"].as_f64().unwrap_or(0.0);
        let long = plan.duration;
        let at = |k: usize| tips(&plan.world_at(long * k as f64 / LOOK as f64), legs);
        let all: Vec<Vec<V3>> = (0..=LOOK).map(at).collect();
        let ground: Vec<f64> = (0..legs.len())
            .map(|i| all.iter().map(|p| p[i][1]).fold(f64::INFINITY, f64::min))
            .collect();
        let mut round = None;
        if plan.info["loop"] == true && speed.abs() > 0.05 * high {
            round = plan.info["step"].as_f64().map(|s| 2.0 * s);
            if round.is_none() && !legs.is_empty() {
                // However often the first foot comes forward past the middle of its way.
                let way: Vec<f64> = all.iter().map(|p| dot(p[0], front)).collect();
                let (lo, hi) = way
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
                let (low, high) = (lo + 0.35 * (hi - lo), lo + 0.65 * (hi - lo));
                let (mut back, mut times) = (way[0] < low, 0);
                for v in way.iter().chain(&way) {
                    if *v < low {
                        back = true;
                    } else if *v > high && back {
                        (back, times) = (false, times + 1);
                    }
                }
                round = Some(long / f64::from(times.max(1) / 2).max(1.0));
            }
        }
        Gait {
            round,
            speed,
            way: if round.is_some() {
                heads(&all, &ground, front, high)
            } else {
                front
            },
            ground,
        }
    }
}

/// Which way it goes, by the feet on the ground: they go the other way.
fn heads(all: &[Vec<V3>], ground: &[f64], front: V3, high: f64) -> V3 {
    let mut gone = [0.0; 3];
    for pair in all.windows(2) {
        for (i, low) in ground.iter().enumerate() {
            if pair[0][i][1].max(pair[1][i][1]) < low + 0.025 * high {
                gone = add(gone, sub(pair[0][i], pair[1][i]));
            }
        }
    }
    let side = cross([0.0, 1.0, 0.0], front);
    let (ahead, aside) = (dot(gone, front), dot(gone, side));
    match ahead.abs() >= aside.abs() {
        true if ahead >= 0.0 => front,
        true => scale(front, -1.0),
        false => scale(side, aside.signum()),
    }
}

/// The same moment of a clip that goes round, or the one it rests at.
fn moment(plan: &Plan, gait: &Gait, rounds: f64, end: bool) -> f64 {
    match gait.round {
        Some(r) => (rounds * r).rem_euclid(plan.duration.max(1e-9)),
        None if end && plan.info["loop"] != true => plan.duration,
        None => 0.0,
    }
}

/// Where a foot stands on the ground that goes by, or that it is on its way.
#[derive(Clone, Copy)]
struct Stay {
    from: usize,
    to: usize,
    at: V3,
}

/// The clip between `a` and `b`, for the script's figures.
pub(crate) fn between(
    glb: &Glb,
    (a, b): (&Plan, &Plan),
    figures: &[(usize, String, Limbs)],
    seconds: Option<f64>,
) -> Result<Plan, String> {
    let real = glb.json["nodes"].as_array().map_or(0, Vec::len);
    let nodes = &a.nodes;
    let mut bodies = Vec::new();
    for (_, body, limbs) in figures {
        // A figure whose legs cannot be measured changes over without them.
        let m = measure(glb, &nodes[..real], body, limbs).ok();
        bodies.extend(m.filter(|m| !m.legs.is_empty()));
    }
    let gaits: Vec<[Gait; 2]> = bodies
        .iter()
        .map(|m| [a, b].map(|p| Gait::of(p, &m.legs, m.front, m.high)))
        .collect();
    for m in &bodies {
        // Who lies on the ground has not gone anywhere.
        let (start, end) = (a.world_at(0.0), a.world_at(a.duration));
        let far = |p: V3, q: V3| (q[0] - p[0]).hypot(q[2] - p[2]);
        let hips = far(origin(&start[m.body]), origin(&end[m.body]));
        let feet = tips(&start, &m.legs).into_iter().zip(tips(&end, &m.legs));
        let feet = feet.map(|(p, q)| far(p, q)).sum::<f64>() / m.legs.len() as f64;
        let turned = m_mul(&end[m.body], &m_inverse(&start[m.body]).unwrap_or(M_ID));
        let upright = norm(m_dir(&turned, [0.0, 1.0, 0.0]))[1] > 0.6;
        if upright && hips.min(feet) > 0.5 * m.high {
            return Err("the first clip ends somewhere else than it began; a clip to change from stays in place (write yerinde, or no distance)".into());
        }
    }

    // The first figure sets the pace: one round of its steps, from the one's time to the other's.
    let lead = gaits.first();
    let rounds = lead.map_or([None, None], |g| [g[0].round, g[1].round]);
    let walks = rounds.iter().any(Option::is_some);
    let (ra, rb) = match rounds {
        [Some(x), Some(y)] => (x, y),
        [Some(x), None] => (x, x),
        [None, Some(y)] => (y, y),
        [None, None] => (0.4, 0.4),
    };
    // How far along (0..1) at each moment.
    const FINE: usize = 400;
    let mut clock = vec![0.0f64];
    for k in 0..FINE {
        let w = ease((k as f64 + 0.5) / FINE as f64);
        clock.push(clock[k] + (ra + (rb - ra) * w) / FINE as f64);
    }
    let usual = clock[FINE];
    let long = seconds.unwrap_or((usual * 1e4).round() / 1e4);
    let along = |t: f64| -> f64 {
        let t = (t / long * usual).clamp(0.0, usual);
        let k = clock.partition_point(|x| *x <= t).clamp(1, FINE);
        let part = (t - clock[k - 1]) / (clock[k] - clock[k - 1]).max(1e-12);
        (k as f64 - 1.0 + part) / FINE as f64
    };
    // How much the steps of the second are ahead of the first's where they begin.
    let ahead = match (lead, bodies.first()) {
        (Some(g), Some(m)) if g[0].round.is_some() && g[1].round.is_some() => {
            let way = |p: &Plan, g: &Gait| -> Vec<Vec<f64>> {
                let all = (0..LOOK).map(|k| {
                    let t = moment(p, g, k as f64 / LOOK as f64, true);
                    let at = tips(&p.world_at(t), &m.legs);
                    at.iter().map(|v| dot(*v, m.front)).collect::<Vec<f64>>()
                });
                let all: Vec<Vec<f64>> = all.collect();
                (0..m.legs.len())
                    .map(|i| {
                        let mid = all.iter().map(|p| p[i]).sum::<f64>() / LOOK as f64;
                        let far = all.iter().map(|p| (p[i] - mid).abs());
                        let far = far.fold(1e-9, f64::max);
                        all.iter().map(|p| (p[i] - mid) / far).collect()
                    })
                    .collect()
            };
            let (x, y) = (way(a, &g[0]), way(b, &g[1]));
            let like = |by: usize| -> f64 {
                let legs = x.iter().zip(&y);
                legs.map(|(x, y)| {
                    let each = x.iter().enumerate();
                    each.map(|(k, v)| v * y[(k + by) % LOOK]).sum::<f64>()
                })
                .sum()
            };
            // As it is, unless another way is clearly better.
            let best = (0..LOOK).max_by(|p, q| like(*p).total_cmp(&like(*q)));
            let best = best.filter(|k| like(*k) > like(0) + 0.1 * like(0).abs() + 1e-6);
            let by = best.unwrap_or(0) as f64 / LOOK as f64;
            if by > 0.5 {
                by - 1.0
            } else {
                by
            }
        }
        _ => 0.0,
    };

    let frames = (long * a.fps.max(b.fps)).round().max(2.0) as usize;
    let times: Vec<f64> = (0..=frames)
        .map(|k| long * k as f64 / frames as f64)
        .collect();
    let still = Gait {
        round: None,
        speed: 0.0,
        way: [0.0; 3],
        ground: Vec::new(),
    };
    let (ga, gb) = lead.map_or((&still, &still), |g| (&g[0], &g[1]));
    // Both clips at each moment, and how much of the second there is.
    let pairs: Vec<(f64, f64, f64)> = times
        .iter()
        .map(|&t| {
            let u = along(t);
            let x = moment(a, ga, u, true);
            let y = moment(b, gb, u + ahead * (1.0 - u), false);
            (x, y, ease(u))
        })
        .collect();
    let last = pairs.len() - 1;
    let mut local: Vec<Vec<(V3, Q, V3)>> = Vec::with_capacity(pairs.len());
    for (k, &(x, y, w)) in pairs.iter().enumerate() {
        let one = |i: usize| {
            let (p, q) = (a.local_at(i, x), b.local_at(i, y));
            match k {
                0 => p,
                _ if k == last => q,
                _ => (lerp(p.0, q.0, w), q_lerp(p.1, q.1, w), lerp(p.2, q.2, w)),
            }
        };
        local.push((0..real).map(one).collect());
    }

    let mut gone = 0.0f64;
    let mut ways = None;
    for (m, g) in bodies.iter().zip(&gaits) {
        let (va, vb) = (g[0].speed, g[1].speed);
        // The ground goes by evenly faster or slower.
        // One that stands goes nowhere, so it goes where the other does.
        let heads = match (g[0].round, g[1].round) {
            (None, Some(_)) => [g[1].way; 2],
            (Some(_), None) => [g[0].way; 2],
            _ => [g[0].way, g[1].way],
        };
        let way = |t: f64| match heads[0] == heads[1] {
            true => scale(heads[0], va * t + (vb - va) * t * t / (2.0 * long)),
            false => {
                let late = t * t / (2.0 * long);
                add(scale(heads[0], va * (t - late)), scale(heads[1], vb * late))
            }
        };
        if ways.is_none() && heads.iter().any(|w| *w != m.front) {
            ways = Some(heads);
        }
        gone = if gone == 0.0 {
            (va + vb) / 2.0 * long
        } else {
            gone
        };
        let worlds: Vec<Vec<M4>> = local.iter().map(|l| worlds(nodes, l)).collect();
        let at: Vec<Vec<V3>> = worlds.iter().map(|w| tips(w, &m.legs)).collect();
        let mut goals: Vec<Vec<V3>> = Vec::new();
        let mut stand: Vec<Vec<bool>> = Vec::new();
        for i in 0..m.legs.len() {
            let feet = Feet {
                at: at.iter().map(|p| p[i]).collect(),
                down: pairs
                    .iter()
                    .map(|&(x, y, w)| {
                        let low = |p: &Plan, g: &Gait, t: f64| {
                            let y = tips(&p.world_at(t), &m.legs[i..=i])[0][1];
                            y < g.ground[i] + 0.025 * m.high
                        };
                        match (g[0].round, g[1].round) {
                            (Some(_), None) => low(a, &g[0], x),
                            (None, Some(_)) => low(b, &g[1], y),
                            (Some(_), Some(_)) if w < 0.5 => low(a, &g[0], x),
                            (Some(_), Some(_)) => low(b, &g[1], y),
                            // Standing both times, one foot after the other.
                            _ => {
                                let turn = (w * 2.0 - (i % 2) as f64).clamp(0.0, 1.0);
                                turn <= 0.0 || turn >= 1.0
                            }
                        }
                    })
                    .collect(),
                way: times.iter().map(|t| way(*t)).collect(),
                high: m.high,
                rests: [g[0].round.is_none(), g[1].round.is_none()],
                floor: g[0].ground[i].min(g[1].ground[i]),
            };
            goals.push(plant(&feet));
            stand.push(feet.down);
        }
        let goals = goals
            .into_iter()
            .map(|g| g.into_iter().map(|p| (p, QI)).collect())
            .collect::<Vec<_>>();
        settle(
            nodes,
            &mut local,
            m,
            (&goals, &stand),
            &|_| QI,
            (long, false),
        );
        // What is in a hand goes with it, from the way it is held to the other.
        let things = (a.in_hand(m.body, real), b.in_hand(m.body, real));
        for (o, hand, x) in things.0 {
            let Some((_, _, y)) = things.1.iter().find(|t| (t.0, t.1) == (o, hand)) else {
                continue;
            };
            for k in 1..last {
                let held = blend(&x, y, pairs[k].2);
                carry(nodes, &mut local[k], o, hand, &held);
            }
        }
    }

    let moves = moves(nodes, &local);
    let mut info = json!({"loop": false, "speed": 0.0});
    if let Some(m) = bodies.first() {
        info["front"] = json!(m.front.map(short));
    }
    if walks {
        info["speed"] = json!(short(gone / long));
        info["speeds"] = json!([short(ga.speed), short(gb.speed)]);
        if let Some(ways) = ways {
            info["ways"] = json!(ways.map(|w| w.map(short)));
        }
    }
    let body = bodies.first().map_or(0, |m| m.body);
    Ok(Plan {
        nodes: nodes[..real].to_vec(),
        duration: long,
        fps: a.fps.max(b.fps),
        info,
        played: vec![Played::made("geçiş".into(), body, times, moves)],
        ..Plan::default()
    })
}

/// The nodes that are ever somewhere else than at rest.
pub(super) fn moves(nodes: &[crate::glb::Node], local: &[Vec<(V3, Q, V3)>]) -> Vec<Moves> {
    let each = (0..local[0].len()).filter_map(|i| {
        let n = &nodes[i];
        let all: Vec<(V3, Q)> = local.iter().map(|l| (l[i].0, l[i].1)).collect();
        let places = all.iter().any(|p| len(sub(p.0, n.t)) > 1e-5);
        let turns = all.iter().any(|p| q_angle(p.1, n.r) > 0.01);
        (places || turns).then_some((i, places, all))
    });
    each.collect()
}

fn blend(a: &M4, b: &M4, w: f64) -> M4 {
    let (p, q) = (m_decompose(a), m_decompose(b));
    m_trs(lerp(p.0, q.0, w), q_lerp(p.1, q.1, w), lerp(p.2, q.2, w))
}

/// Puts a thing where the hand that holds it is.
pub(super) fn carry(
    nodes: &[crate::glb::Node],
    local: &mut [(V3, Q, V3)],
    thing: usize,
    hand: usize,
    held: &M4,
) {
    let now = worlds(nodes, local);
    set(nodes, local, &now, thing, m_mul(&now[hand], held));
}

impl Plan {
    /// Things that go with a part of this figure all through: the thing, the part, and how the
    /// part has it.
    pub(super) fn in_hand(&self, body: usize, real: usize) -> Vec<(usize, usize, M4)> {
        let below = |mut i: usize| loop {
            if i == body {
                return true;
            }
            match self.nodes[i].parent {
                Some(p) => i = p,
                None => return false,
            }
        };
        let things: Vec<usize> = self.things().filter(|&o| o < real && !below(o)).collect();
        if things.is_empty() {
            return Vec::new();
        }
        let look: Vec<Vec<M4>> = (0..=6)
            .map(|k| self.world_at(self.duration * f64::from(k) / 6.0))
            .collect();
        let held = |o: usize, hand: usize| {
            let one = |w: &Vec<M4>| m_mul(&m_inverse(&w[hand]).unwrap_or(M_ID), &w[o]);
            let all: Vec<M4> = look.iter().map(one).collect();
            let off = all.iter().flat_map(|m| m.iter().zip(&all[0]));
            let off = off.map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            (off, all[0])
        };
        let one = |o: usize| {
            let all = (0..real).filter(|&i| below(i));
            let best = all.map(|i| (i, held(o, i)));
            let (hand, (off, m)) = best.min_by(|a, b| a.1 .0.total_cmp(&b.1 .0))?;
            (off < 0.01).then_some((o, hand, m))
        };
        things.into_iter().filter_map(one).collect()
    }
}

/// Where a foot is to be, and how it is turned, moment by moment.
pub(super) type Goals = Vec<(V3, Q)>;

/// Puts the feet where they are to be and turned as they are to be, at each moment: `goals` and
/// whether it stands then, leg by leg. `faces`: which way the body is turned. `round`: the last moment is the first again; else neither
/// is touched.
pub(super) fn settle(
    nodes: &[crate::glb::Node],
    local: &mut [Vec<(V3, Q, V3)>],
    m: &Measured,
    (goals, stand): (&[Goals], &[Vec<bool>]),
    faces: &dyn Fn(usize) -> Q,
    (long, round): (f64, bool),
) {
    let last = local.len() - 1;
    let worlds: Vec<Vec<M4>> = local.iter().map(|l| worlds(nodes, l)).collect();
    let at: Vec<Vec<V3>> = worlds.iter().map(|w| tips(w, &m.legs)).collect();
    // Where a standing foot is out of reach, the body comes down to it, and softly.
    let need = |k: usize| -> f64 {
        let w = &worlds[k];
        let each = m.legs.iter().enumerate().filter(|(i, _)| stand[*i][k]);
        let each = each.map(|(i, l)| {
            let top = m_point(&w[l.upper], l.top);
            let fold = l.lower.map_or(top, |(n, p)| m_point(&w[n], p));
            let reach = 0.998 * (len(sub(fold, top)) + len(sub(at[k][i], fold)));
            let d = sub(top, goals[i][k].0);
            let far = d[0].hypot(d[2]);
            d[1] - (reach * reach - far * far).max(0.0).sqrt()
        });
        each.fold(0.0, f64::max).min(0.03 * m.high)
    };
    let need: Vec<f64> = (0..=last).map(need).collect();
    let wide = ((0.2 / long * last as f64).round() as usize).clamp(1, last.max(1));
    let (from, to) = if round { (0, last) } else { (1, last - 1) };
    for k in from..=to {
        // The most there is near by, less the further off it is; none at the ends.
        let near = 0..=2 * wide;
        let down = near.map(|j| {
            let off = j as i64 - wide as i64;
            let at = k as i64 + off;
            let n = match round {
                true => need[at.rem_euclid(last as i64) as usize],
                false if (0..=last as i64).contains(&at) => need[at as usize],
                false => 0.0,
            };
            n * ease(1.0 - off.unsigned_abs() as f64 / (wide + 1) as f64)
        });
        let ends = match round {
            true => 1.0,
            false => ease(k.min(last - k) as f64 / wide as f64),
        };
        let down = down.fold(0.0, f64::max) * ends;
        if down > 1e-5 {
            let low = m_mul(&m_trs([0.0, -down, 0.0], QI, [1.0; 3]), &worlds[k][m.body]);
            set(nodes, &mut local[k], &worlds[k], m.body, low);
        }
        for (i, leg) in m.legs.iter().enumerate() {
            let (goal, turn) = goals[i][k];
            if down > 1e-5 || len(sub(goal, at[k][i])) > 1e-5 || q_angle(turn, QI) > 0.01 {
                let out = q_rot(faces(k), leg.out);
                reach(nodes, &mut local[k], leg, goal, (turn, out));
            }
        }
    }
}

/// Everything's place in the scene.
pub(super) fn worlds(nodes: &[crate::glb::Node], local: &[(V3, Q, V3)]) -> Vec<M4> {
    super::borrow::worlds(&nodes[..local.len()], &|i| {
        m_trs(local[i].0, local[i].1, local[i].2)
    })
}

/// A foot from one clip to the other: where it would be, whether it stands then, and how far the
/// ground has gone by.
struct Feet {
    at: Vec<V3>,
    down: Vec<bool>,
    way: Vec<V3>,
    high: f64,
    /// Which of the two clips stands still.
    rests: [bool; 2],
    floor: f64,
}

/// Where the foot goes instead, so that it does not slide.
fn plant(f: &Feet) -> Vec<V3> {
    let n = f.at.len();
    let over = |k: usize| add(f.at[k], f.way[k]);
    // Each time it stands, and where.
    let mut stays: Vec<Stay> = Vec::new();
    let mut k = 0;
    while k < n {
        if !f.down[k] {
            k += 1;
            continue;
        }
        let from = k;
        while k + 1 < n && f.down[k + 1] {
            k += 1;
        }
        let at = match (from, k) {
            (0, _) => over(0),
            (_, to) if to == n - 1 => over(to),
            // Half a step at either end leaves little time to go somewhere else.
            (from, _) if stays.is_empty() && from < n / 4 => over(from),
            (_, to) if n - 1 - to < n / 4 => over(to),
            (from, to) => over((from + to) / 2),
        };
        stays.push(Stay { from, to: k, at });
        k += 1;
    }
    // Before the first and after the last it goes its own way.
    let ends = |k: usize| Stay {
        from: k,
        to: k,
        at: over(k),
    };
    if stays.first().is_none_or(|s| s.from > 0) {
        stays.insert(0, ends(0));
    }
    if stays.last().is_none_or(|s| s.to < n - 1) {
        stays.push(ends(n - 1));
    }
    let off = |s: &Stay, k: usize| {
        let d = sub(s.at, over(k));
        [d[0], 0.0, d[2]]
    };
    let mut out = f.at.clone();
    for s in &stays {
        for (k, o) in out.iter_mut().enumerate().take(s.to + 1).skip(s.from) {
            *o = add(f.at[k], off(s, k));
        }
        // Standing all through, what is missing is made up for little by little.
        if s.from == 0 && s.to == n - 1 {
            let miss = sub(over(n - 1), s.at);
            for (k, o) in out.iter_mut().enumerate() {
                let u = ease(k as f64 / (n - 1) as f64);
                *o = add(*o, scale([miss[0], 0.0, miss[2]], u));
            }
        }
    }
    for pair in stays.windows(2) {
        let (p, q) = (&pair[0], &pair[1]);
        let (from, to) = (p.to, q.from);
        // A step cut off by the end of a walking clip is not a whole one.
        let whole = (p.from < p.to || f.rests[0]) && (q.from < q.to || f.rests[1]);
        for (k, o) in out.iter_mut().enumerate().take(to).skip(from + 1) {
            let u = (k - from) as f64 / (to - from) as f64;
            let d = lerp(off(p, from), off(q, to), ease(u));
            let mut g = add(f.at[k], d);
            if whole {
                let far = len(sub(q.at, p.at));
                let up = (0.5 * far).min(0.07 * f.high) * (std::f64::consts::PI * u).sin();
                g[1] = g[1].max(f.floor + up);
            }
            *o = g;
        }
    }
    out
}

/// Puts a node where `m` is in the scene.
pub(super) fn set(
    nodes: &[crate::glb::Node],
    local: &mut [(V3, Q, V3)],
    now: &[M4],
    i: usize,
    m: M4,
) {
    let up = nodes[i].parent.map_or(M_ID, |p| now[p]);
    let (t, r, _) = m_decompose(&m_mul(&m_inverse(&up).unwrap_or(M_ID), &m));
    (local[i].0, local[i].1) = (t, r);
}

/// Turns a leg so that its foot is at `goal`, and the foot as it was but for `turn`. `out`: to
/// where its knee may bend.
fn reach(
    nodes: &[crate::glb::Node],
    local: &mut [(V3, Q, V3)],
    leg: &Reach,
    goal: V3,
    (turn, out): (Q, V3),
) {
    let now = worlds(nodes, local);
    let on = |i: usize, rest: V3| m_point(&now[i], rest);
    let top = on(leg.upper, leg.top);
    let tip = on(leg.holds, leg.own);
    let turned = |p: V3, q: Q, m: &M4| m_mul(&about(p, &m_trs([0.0; 3], q, [1.0; 3])), m);
    let foot = leg.foot.map(|f| (f, now[f]));
    let Some((low, fold)) = leg.lower else {
        let q = rig::turn_to(sub(tip, top), sub(goal, top));
        set(
            nodes,
            local,
            &now,
            leg.upper,
            turned(top, q, &now[leg.upper]),
        );
        return;
    };
    let fold = on(low, fold);
    let long = (len(sub(fold, top)), len(sub(tip, fold)));
    // It folds the way it did, whichever way the whole leg now points.
    let line = norm(sub(tip, top));
    let bend = add(sub(fold, top), scale(out, 0.05 * long.0));
    let bend = norm(sub(bend, scale(line, dot(bend, line))));
    let bend = q_rot(rig::turn_to(line, sub(goal, top)), bend);
    // The knee goes half way along with the foot.
    let bend = q_rot(q_lerp(QI, turn, 0.5), bend);
    let at = knee(top, add(top, scale(bend, long.0)), goal, long, out);
    let a = rig::turn_to(sub(fold, top), sub(at, top));
    let end = add(at, scale(norm(sub(goal, at)), long.1));
    let b = rig::turn_to(sub(tip, fold), sub(end, at));
    let upper = turned(top, a, &now[leg.upper]);
    set(nodes, local, &now, leg.upper, upper);
    // The shin turns by `b`, about the knee that has moved.
    let shin = turned(fold, b, &now[low]);
    let moved = m_mul(&m_trs(sub(at, fold), QI, [1.0; 3]), &shin);
    let next = worlds(nodes, local);
    set(nodes, local, &next, low, moved);
    if let Some((f, was)) = foot {
        let next = worlds(nodes, local);
        let kept = m_mul(&m_trs(sub(end, tip), QI, [1.0; 3]), &was);
        set(nodes, local, &next, f, turned(end, turn, &kept));
    }
}
