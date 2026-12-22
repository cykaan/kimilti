// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A long thing plied with both hands: a paddle from a seat (`kürek kurek 3`), an axe
//! (`odun-kes balta 3`), a spade (`kaz kurek 3`), a rake (`tırmıkla tirmik 3`). It lies along
//! the two hands as the arms move; before and after, it is where it was, or in the hand that
//! has it.

use super::*;

/// A long thing in the hands of someone plying it.
#[derive(Debug)]
pub(in crate::anim) struct Paddle {
    object: usize,
    start: f64,
    span: f64,
    act: Act,
    /// The parts each hand goes with, and the hand in the scene at rest.
    hands: [(usize, V3); 2],
    /// Its long way as it sees itself, its middle, and half its length that way.
    long: V3,
    mid: V3,
    half: f64,
    /// A tool held at one end: which hand is at that end, how far up the handle it is (0 at
    /// the end, 1 at the head), and which way the head is along `long`. None: held about the
    /// middle, as a paddle.
    grip: Option<(usize, f64, f64)>,
    /// The body that holds it, and its front as it is made.
    body: usize,
    front: V3,
    /// The ground under the figure, at rest.
    floor: f64,
}

/// How a tool is held, by the move: the hand at the end of the handle, how far up it is, and
/// how far up the other hand is (0 at the end, 1 at the head).
fn grip_of(name: &str) -> Option<(usize, f64, f64)> {
    match name {
        // The left hand at the end of the haft, the right a third of the way up.
        "odun-kes" => Some((0, 0.06, 0.34)),
        // The right hand on top of the handle, the left down the shaft.
        "kaz" => Some((1, 0.03, 0.42)),
        "tirmikla" => Some((1, 0.03, 0.4)),
        _ => None,
    }
}

/// Which way the tool points as the figure sees it, by the moment of the move's table: how far
/// up from straight ahead (degrees), and how far round to its left.
fn aims(name: &str, u: f64) -> (f64, f64) {
    let keys: &[(f64, f64, f64)] = match name {
        // Resting on the block, up over the head and back, down onto the block.
        "odun-kes" => &[
            (0.0, -70.0, 0.0),
            (0.12, -38.0, 0.0),
            (0.42, 155.0, 0.0),
            (0.52, 110.0, 0.0),
            (0.6, -40.0, 0.0),
            (0.88, -38.0, 0.0),
            (1.0, -70.0, 0.0),
        ],
        // Down into the ground, lifted, the earth thrown off to the side.
        "kaz" => &[
            (0.0, -80.0, 0.0),
            (0.12, -62.0, 0.0),
            (0.35, -74.0, 0.0),
            (0.55, -40.0, 0.0),
            (0.72, -25.0, 30.0),
            (0.88, -62.0, 0.0),
            (1.0, -80.0, 0.0),
        ],
        // Lifted and reached out, put down, and drawn back over the ground (which it never
        // goes under, so straight down keeps it on it).
        _ => &[
            (0.0, -70.0, 0.0),
            (0.12, -89.0, 0.0),
            (0.3, -30.0, 0.0),
            (0.45, -89.0, 0.0),
            (0.88, -89.0, 0.0),
            (1.0, -70.0, 0.0),
        ],
    };
    let k = keys.partition_point(|k| k.0 <= u).clamp(1, keys.len() - 1);
    let (a, b) = (keys[k - 1], keys[k]);
    let x = ((u - a.0) / (b.0 - a.0).max(1e-9)).clamp(0.0, 1.0);
    let x = x * x * (3.0 - 2.0 * x);
    (a.1 + (b.1 - a.1) * x, a.2 + (b.2 - a.2) * x)
}

/// The moves that ply a long thing with both hands.
pub(in crate::anim) fn plies(name: &str) -> bool {
    name == "kurek" || grip_of(name).is_some()
}

/// Which end of it is the head: the end with more of it across (`1.0` for the end along `long`).
fn head_end(glb: &Glb, nodes: &[Node], i: usize, long: V3, mid: V3, half: f64) -> f64 {
    let Some(prims) = nodes[i].mesh.and_then(|m| glb.mesh_prims(m).ok()) else {
        return 1.0;
    };
    let mut spread = [(f64::MAX, f64::MIN, f64::MAX, f64::MIN); 2];
    for p in &prims {
        for v in &p.pos {
            let along = dot(sub(*v, mid), long) / half.max(1e-9);
            if along.abs() < 0.7 {
                continue;
            }
            let end = usize::from(along > 0.0);
            let off = sub(*v, scale(long, dot(*v, long)));
            let s = &mut spread[end];
            // Across it, both ways it can be wide.
            let (a, b) = if long[0].abs() > 0.5 {
                (off[1], off[2])
            } else {
                (off[0], if long[1].abs() > 0.5 { off[2] } else { off[1] })
            };
            *s = (s.0.min(a), s.1.max(a), s.2.min(b), s.3.max(b));
        }
    }
    let size = |s: (f64, f64, f64, f64)| (s.1 - s.0).max(0.0) * (s.3 - s.2).max(0.0);
    if size(spread[0]) > size(spread[1]) {
        -1.0
    } else {
        1.0
    }
}

impl Plan {
    /// `kürek kurek 3`, `odun-kes balta 3`: the thing goes with the hands for as long as the
    /// move lasts.
    pub(super) fn add_paddle(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        zup: bool,
    ) -> Result<(), String> {
        let Some(name) = a.object.as_deref() else {
            return Ok(());
        };
        let body = find_node(&self.nodes, &m.node)?;
        let object = find_node(&self.nodes, name)?;
        if a.limbs.arms.len() < 2 || a.limbs.elbows.len() < 2 {
            return Err(format!(
                "{} with something in both hands takes two arms with elbows; name them with kollar= and dirsekler=",
                a.verb
            ));
        }
        // Both hands are on one thing at a time.
        let span = m.end.unwrap_or(m.start + ACTIONS[a.action].lasts(a.times)) - m.start;
        let busy = self.paddles.iter().find(|p| {
            (p.body == body || p.object == object)
                && m.start < p.start + p.span - 1e-6
                && p.start < m.start + span - 1e-6
        });
        if let Some(p) = busy {
            return Err(format!(
                "{} begins while {} still goes on ({}..{}), and both take both hands; let one end before the other begins",
                a.verb,
                p.act.verb,
                p.start,
                p.start + p.span
            ));
        }
        let who = performer(glb, &self.nodes, body, a, zup)?;
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let size = size(glb, &self.nodes, object).ok_or(format!("'{name}' has no shape"))?;
        // Its long way as it sees itself.
        let k = (0..3)
            .max_by(|&i, &j| size.half[i].total_cmp(&size.half[j]))
            .unwrap_or(0);
        let mut long = [0.0; 3];
        long[k] = 1.0;
        let half = size.half[k];
        let hand = |k: usize| -> Result<(usize, V3), String> {
            let part = find_node(&self.nodes, &a.limbs.elbows[k])?;
            Ok((part, m_point(&home, who.arms[k].hand)))
        };
        let action = &ACTIONS[a.action];
        let head = head_end(glb, &self.nodes, object, long, size.mid, half);
        let grip = grip_of(action.names[0]).map(|(k, up, _)| (k, up, head));
        if let Some((k, _, other)) = grip_of(action.names[0]) {
            // The other hand goes to its place up the handle and stays on it.
            let at = add(size.mid, scale(long, head * half * (2.0 * other - 1.0)));
            let spot = m_point(&rest_world(&self.nodes, object), at);
            let span = m.end.unwrap_or(m.start + action.lasts(a.times)) - m.start;
            let ramp = (0.15 * span).min(0.4);
            let on = (m.start + 0.3 * ramp, m.start + 1.3 * ramp);
            let off = (m.start + span - 1.2 * ramp, m.start + span - 0.2 * ramp);
            let hands = self.hands(a, body, &who, vec![(1 - k, spot)])?;
            self.holds.push(Hold {
                meet: Some(Meet {
                    struck: Some((object, f64::INFINITY)),
                    ..Meet::new((body, object), on, off)
                }),
                ..Hold::empty(body, who.clone(), hands, on)
            });
        }
        self.paddles.push(Paddle {
            object,
            start: m.start,
            span: m.end.unwrap_or(m.start + action.lasts(a.times)) - m.start,
            act: a.clone(),
            hands: [hand(0)?, hand(1)?],
            long,
            mid: size.mid,
            half,
            grip,
            body,
            front: norm(m_dir(&home, who.front)),
            floor: m_point(&home, [0.0, who.floor, 0.0])[1],
        });
        if !self.tracks.iter().any(|(i, _)| *i == object) {
            self.tracks.push((object, Track::default()));
        }
        Ok(())
    }

    /// How far a thing is plied as a tool then: 0 not at all, 1 wholly in its user's swing.
    pub(super) fn plied(&self, ni: usize, t: f64) -> f64 {
        self.paddles
            .iter()
            .filter(|p| p.object == ni && t > p.start && t < p.start + p.span)
            .map(|p| p.on(t))
            .fold(0.0, f64::max)
    }

    /// Where a paddle or a tool is while it is plied, in the scene.
    pub(super) fn paddle_at(&self, ni: usize, t: f64) -> Option<M4> {
        let p = self
            .paddles
            .iter()
            .find(|p| p.object == ni && t > p.start && t < p.start + p.span)?;
        let on = p.on(t);
        let n = &self.nodes[ni];
        // Where it is otherwise: in the hand that has it, or where it lies.
        let lies = self.held_by_hand(ni, t).unwrap_or_else(|| {
            m_mul(
                &n.parent.map_or(M_ID, |up| self.world_of(up, t)),
                &local_matrix(n),
            )
        });
        if on <= 0.0 {
            return Some(lies);
        }
        let hand = |(part, at): (usize, V3)| {
            let back = m_inverse(&rest_world(&self.nodes, part)).unwrap_or(M_ID);
            m_point(&m_mul(&self.world_of(part, t), &back), at)
        };
        let (_, q, s) = m_decompose(&lies);
        let held = match p.grip {
            None => {
                let (a, b) = (hand(p.hands[0]), hand(p.hands[1]));
                let now = norm(q_rot(q, mul(s, p.long)));
                let across = norm(sub(b, a));
                let across = if dot(across, now) < 0.0 {
                    scale(across, -1.0)
                } else {
                    across
                };
                around(lerp(a, b, 0.5), q_mul(turn_to(now, across), q), s, p.mid)
            }
            Some((k, up, head)) => {
                // From the hand at its end, the way the move points it.
                let end = hand(p.hands[k]);
                let (pitch, yaw) = aims(ACTIONS[p.act.action].names[0], p.table(t));
                let turned = m_mul(
                    &self.world_of(p.body, t),
                    &m_inverse(&rest_world(&self.nodes, p.body)).unwrap_or(M_ID),
                );
                let sky = [0.0, 1.0, 0.0];
                // Which way the figure faces across the ground, however it leans.
                let ahead = m_dir(&turned, p.front);
                let ahead = norm([ahead[0], 0.0, ahead[2]]);
                let side = norm(cross(ahead, sky));
                let flat = norm(sub(
                    scale(ahead, yaw.to_radians().cos()),
                    scale(side, yaw.to_radians().sin()),
                ));
                // Its head never goes into the ground, but a spade's blade a little way.
                let name = ACTIONS[p.act.action].names[0];
                let deep = if name == "kaz" { 0.14 } else { 0.0 };
                let reach = 2.0 * p.half * (1.0 - up) * len(mul(s, p.long));
                let lowest = ((p.floor - deep - end[1]) / reach.max(1e-6)).clamp(-1.0, 1.0);
                let rise = pitch.to_radians().max(lowest.asin());
                let way = norm(add(scale(flat, rise.cos()), scale(sky, rise.sin())));
                let now = norm(q_rot(q, mul(s, scale(p.long, head))));
                let at = add(p.mid, scale(p.long, head * p.half * (2.0 * up - 1.0)));
                around(end, q_mul(turn_to(now, way), q), s, at)
            }
        };
        // Turned about where the hand has it, so its far end does not sweep through the ground.
        let pivot = match p.grip {
            Some((_, up, head)) => add(p.mid, scale(p.long, head * p.half * (2.0 * up - 1.0))),
            None => p.mid,
        };
        Some(mix(&lies, &held, on, pivot))
    }
}

impl Paddle {
    /// The moment of the move's table, each time over counting as the first.
    fn table(&self, t: f64) -> f64 {
        let action = &ACTIONS[self.act.action];
        let mut u = (t - self.start) / self.span * action.lasts(self.act.times) / action.seconds;
        if let Some((from, to)) = action.again.filter(|_| self.act.times > 1) {
            if u > from {
                let done = ((u - from) / (to - from)).floor();
                u -= (to - from) * done.min(f64::from(self.act.times - 1));
            }
        }
        u
    }

    /// From taking it into both hands to giving it back.
    fn on(&self, t: f64) -> f64 {
        let action = &ACTIONS[self.act.action];
        let Some((from, to)) = action.again else {
            return 0.0;
        };
        // In lengths of the move's own table, as its keys are told.
        let table = (t - self.start) / self.span * action.lasts(self.act.times) / action.seconds;
        let last = from + f64::from(self.act.times) * (to - from);
        let end = action.lasts(self.act.times) / action.seconds;
        smooth(table, 0.25 * from, from) * (1.0 - smooth(table, last, end))
    }
}
