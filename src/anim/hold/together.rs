// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Two carrying one thing: `tut sedye, birlikte` by both, one at each end. It comes up between
//! their hands, level, its long way from one to the other, and goes where the two of them go
//! till either sets it down with `bırak sedye`.

use super::*;

/// One of the two at a long thing.
#[derive(Clone)]
struct Bearer {
    body: usize,
    /// The hips at rest, and where the hands hang, as high as they are.
    hips: V3,
    front: V3,
    high: f64,
    /// It starts to come up, and is up.
    grab: f64,
    ready: f64,
    /// Its move's first moment, the move, and how the figure is made.
    start: f64,
    act: Act,
    who: Performer,
}

/// A long thing two carry.
pub(in crate::anim) struct Together {
    object: usize,
    from: M4,
    mid: V3,
    half: V3,
    long: usize,
    bearers: Vec<Bearer>,
    /// Being set down: from, and down.
    put: Option<(f64, f64)>,
    line: usize,
}

impl Plan {
    /// `tut sedye, birlikte`: one of the two takes its end.
    pub(super) fn add_together(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        (start, end): (f64, f64),
        zup: bool,
    ) -> Result<(), String> {
        let name = a.object.as_deref().unwrap_or_default();
        let body = find_node(&self.nodes, &m.node)?;
        let object = find_node(&self.nodes, name)?;
        if a.limbs.arms.len() < 2 {
            return Err("carrying with another takes both arms; name them with kollar=".into());
        }
        let who = performer(glb, &self.nodes, body, a, zup)?;
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let hand = |k: usize| m_point(&home, who.arms[k].hand);
        let bearer = Bearer {
            body,
            hips: m_point(&home, who.hips),
            front: {
                let f = m_dir(&home, who.front);
                norm([f[0], 0.0, f[2]])
            },
            high: 0.5 * (hand(0)[1] + hand(1)[1])
                + 0.03 * who.leg * len(m_dir(&home, [0.0, 1.0, 0.0])),
            grab: start + (end - start) * TAKE.0,
            ready: start + (end - start) * TAKE.1,
            start,
            act: a.clone(),
            who: who.clone(),
        };
        let open = self
            .togethers
            .iter()
            .rposition(|g| g.object == object && g.put.is_none());
        let k = match open {
            Some(k) if self.togethers[k].bearers.len() == 1 => {
                if self.togethers[k].bearers[0].body == body {
                    return Err(format!(
                        "'{name}' takes two: the other has to say `tut {name}, birlikte` too"
                    ));
                }
                self.togethers[k].bearers.push(bearer);
                k
            }
            Some(_) => return Err(format!("'{name}' already has two at it")),
            None => {
                let size =
                    size(glb, &self.nodes, object).ok_or(format!("'{name}' has no shape"))?;
                let long = (0..3)
                    .max_by(|&i, &j| size.half[i].total_cmp(&size.half[j]))
                    .unwrap_or(0);
                self.togethers.push(Together {
                    object,
                    from: self.world_of(object, start.max(0.0)),
                    mid: size.mid,
                    half: size.half,
                    long,
                    bearers: vec![bearer],
                    put: None,
                    line: m.line,
                });
                if !self.tracks.iter().any(|(i, _)| *i == object) {
                    self.tracks.push((object, Track::default()));
                }
                self.togethers.len() - 1
            }
        };
        if self.togethers[k].bearers.len() == 2 {
            for i in 0..2 {
                self.bear(k, i)?;
            }
        }
        Ok(())
    }

    /// The hands of one of the two on the thing, where they will be once it is up.
    fn bear(&mut self, k: usize, i: usize) -> Result<(), String> {
        let g = &self.togethers[k];
        let ready = g.bearers.iter().map(|b| b.ready).fold(f64::MIN, f64::max);
        let up = self.together_up(g, ready);
        let into = m_inverse(&up).unwrap_or(M_ID);
        let rest = rest_world(&self.nodes, g.object);
        let b = g.bearers[i].clone();
        let home = self.nodes[b.body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let ground = self.ground_frame(b.body, ready, (b.hips, b.front));
        let mut grips = Vec::new();
        for k in 0..2 {
            let hand = m_point(&home, b.who.arms[k].hand);
            let at = m_point(&ground, [hand[0], b.high, hand[2]]);
            let own = m_point(&into, at);
            // The nearest of it, inside its box.
            let on: V3 =
                std::array::from_fn(|i| own[i].clamp(g.mid[i] - g.half[i], g.mid[i] + g.half[i]));
            grips.push((k, m_point(&rest, on)));
        }
        let object = g.object;
        let hands = self.hands(&b.act, b.body, &b.who, grips)?;
        let hold = (b.start + 0.2 * (b.grab - b.start).max(0.0), b.grab);
        self.holds.push(Hold {
            meet: Some(Meet {
                struck: Some((object, f64::INFINITY)),
                ..Meet::new((b.body, object), hold, (f64::INFINITY, f64::INFINITY))
            }),
            ..Hold::empty(b.body, b.who.clone(), hands, hold)
        });
        Ok(())
    }

    /// `bırak sedye`: the two set it down.
    pub(super) fn put_together(
        &mut self,
        (object, body): (usize, usize),
        (start, end): (f64, f64),
    ) -> Result<(), String> {
        let k = self
            .togethers
            .iter()
            .rposition(|g| g.object == object && g.bearers.iter().any(|b| b.body == body))
            .ok_or("it is not in this one's hands")?;
        if self.togethers[k].put.is_some() {
            // The other has already said so: they set it down together.
            return Ok(());
        }
        if self.togethers[k].bearers.len() < 2 {
            // Never came up: one alone cannot lift it (and is told so).
            return Ok(());
        }
        let down = (start + (end - start) * PUT.0, start + (end - start) * PUT.1);
        self.togethers[k].put = Some((start, down.0));
        let bodies: Vec<usize> = self.togethers[k].bearers.iter().map(|b| b.body).collect();
        for h in self.holds.iter_mut().rev() {
            let on = h
                .meet
                .as_ref()
                .is_some_and(|m| m.struck.is_some_and(|s| s.0 == object));
            if on && bodies.contains(&h.body) {
                if let Some(m) = h.meet.as_mut() {
                    if m.off.0.is_infinite() {
                        m.off = down;
                        m.shake.3 = down.1;
                    }
                }
            }
        }
        Ok(())
    }

    /// What a figure carries with another at `t`, if anything.
    pub(super) fn carried_with(&self, body: usize, t: f64) -> Option<&str> {
        self.togethers
            .iter()
            .filter(|g| g.bearers.len() == 2)
            .find(|g| {
                let grab = g.bearers.iter().map(|b| b.grab).fold(f64::MIN, f64::max);
                g.bearers.iter().any(|b| b.body == body)
                    && grab < t + 1e-9
                    && g.put.is_none_or(|(from, _)| from > t)
            })
            .map(|g| self.nodes[g.object].name.as_str())
    }

    pub(super) fn is_together(&self, ni: usize) -> bool {
        self.togethers.iter().any(|g| g.object == ni)
    }

    /// Up between its bearers' hands at `t`, level, its long way from one to the other.
    fn together_up(&self, g: &Together, t: f64) -> M4 {
        let hands = |t: f64| -> Vec<V3> {
            g.bearers
                .iter()
                .map(|b| {
                    let ground = self.ground_frame(b.body, t, (b.hips, b.front));
                    // Up a stair or a slope, its hands are as much higher as the ground it walks.
                    let rise = self.ground_rise(b.body, t);
                    add(
                        m_point(&ground, [b.hips[0], b.high, b.hips[2]]),
                        [0.0, rise, 0.0],
                    )
                })
                .collect()
        };
        let points = hands(t);
        let (_, q0, s) = m_decompose(&g.from);
        let mut e = [0.0; 3];
        e[g.long] = 1.0;
        let was = q_rot(q0, e);
        let was = norm([was[0], 0.0, was[2]]);
        let q = match points.as_slice() {
            [a, b] => {
                // Which end goes first is settled as they take it up, so it turns all the way
                // round with them and never flips end for end as it goes past square.
                let first = match hands(g.bearers.iter().map(|b| b.grab).fold(f64::MIN, f64::max))
                    .as_slice()
                {
                    [p, r] if dot(sub(*r, *p), was) < 0.0 => -1.0,
                    _ => 1.0,
                };
                let d = scale(sub(*b, *a), first);
                let flat = norm([d[0], 0.0, d[2]]);
                let yaw = dot(cross(was, flat), [0.0, 1.0, 0.0])
                    .atan2(dot(was, flat))
                    .to_degrees();
                // Turned the way from one to the other, then tipped as one stands higher.
                q_mul(
                    turn_to(flat, norm(d)),
                    q_mul(q_axis_angle([0.0, 1.0, 0.0], yaw), q0),
                )
            }
            _ => q0,
        };
        let at = scale(
            points.iter().fold([0.0; 3], |s, p| add(s, *p)),
            1.0 / points.len().max(1) as f64,
        );
        let m = m_trs([0.0; 3], q, s);
        m_trs(sub(at, m_dir(&m, g.mid)), q, s)
    }

    /// How high the ground a figure walks on is at `t`, over where it stood at rest: the way it
    /// has come, not its steps' bob or a crouch.
    pub(super) fn ground_rise(&self, body: usize, t: f64) -> f64 {
        self.ground_ahead(body, t, 0.0)
    }

    /// The same, `ahead` further on along the way it walks (as far as that way goes).
    pub(super) fn ground_ahead(&self, body: usize, t: f64, ahead: f64) -> f64 {
        let Some((_, tr)) = self.tracks.iter().find(|(i, _)| *i == body) else {
            return 0.0;
        };
        let Some((seg, u)) = crate::anim::active(&tr.moves, t) else {
            return 0.0;
        };
        let on = match (&seg.kind, &seg.curve) {
            (Kind::Walk(_), Some(c)) => {
                let total = c.total().max(1e-9);
                c.at((seg.travel(u) + ahead / total).clamp(0.0, 1.0)).0[1]
            }
            _ => 0.0,
        };
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        m_dir(&home, [0.0, seg.base[1] + on, 0.0])[1]
    }

    /// Where a thing two carry is at `t`, in the scene.
    pub(super) fn together_at(&self, ni: usize, t: f64) -> Option<M4> {
        let g = self.togethers.iter().rev().find(|g| g.object == ni)?;
        if g.bearers.len() < 2 {
            return None;
        }
        let grab = g.bearers.iter().map(|b| b.grab).fold(f64::MIN, f64::max);
        let ready = g.bearers.iter().map(|b| b.ready).fold(f64::MIN, f64::max);
        if t < grab {
            return None;
        }
        match g.put {
            Some((from, to)) if t >= from => {
                let up = self.together_up(g, from);
                // Down again as high over the ground they stand on as it was.
                let under = g
                    .bearers
                    .iter()
                    .map(|b| self.ground_rise(b.body, from))
                    .sum::<f64>()
                    / g.bearers.len() as f64;
                let lift = m_point(&up, g.mid)[1] - m_point(&g.from, g.mid)[1] - under;
                let low = m_mul(&m_trs([0.0, -lift, 0.0], QI, [1.0; 3]), &up);
                Some(mix(&up, &low, smooth(t, from, to), g.mid))
            }
            _ => {
                let up = self.together_up(g, t);
                Some(mix(&g.from, &up, smooth(t, grab, ready), g.mid))
            }
        }
    }

    /// Warns of a thing taken `birlikte` that only one has.
    pub(super) fn check_together(&self, warnings: &mut Vec<String>) {
        for g in &self.togethers {
            if g.bearers.len() < 2 {
                let name = &self.nodes[g.object].name;
                warnings.push(format!(
                    "line {}: only one takes '{name}' birlikte; the other has to too: tut {name}, birlikte",
                    g.line
                ));
            }
        }
    }
}
