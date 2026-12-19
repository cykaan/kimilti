// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A wheelbarrow: `tut elarabasi, kollarından` takes it by the two handles at its back and lifts
//! them to the hands, the wheel staying on the ground; then it goes on in front of the figure,
//! its wheel rolling, wherever the figure walks, till `bırak elarabasi` sets it down.

use super::*;
use crate::anim::hitch::rolls;

/// A barrow in hand, and where it goes.
pub(in crate::anim) struct Barrow {
    pub object: usize,
    body: usize,
    /// Where it stood as it was taken, in the scene.
    from: M4,
    /// It starts to come up, and is up.
    grab: f64,
    ready: f64,
    /// The point of the wheel on the ground, and the way it tips about, as it was taken.
    pivot: V3,
    axis: V3,
    /// How far it tips up, in degrees, and how far it goes on its wheel to the hands.
    tip: f64,
    /// The middle of its handles, as it stood when it was taken.
    handle: V3,
    shift: V3,
    /// Where the figure's hips were on the ground, and the way it faced, at rest.
    hips: V3,
    front: V3,
    /// The way it was going as it was taken.
    ahead: V3,
    /// Up, as the figure sees it from its place on the ground.
    carry: M4,
    /// Being set down: from, and down.
    put: Option<(f64, f64)>,
    /// Its wheels, as a hitched cart's: each with its middle, axle and how big round it is.
    wheels: Vec<(usize, V3, V3, f64)>,
    /// How far it has gone ahead, at each step.
    step: f64,
    gone: Vec<f64>,
}

/// Across the ground only.
fn flat(v: V3) -> V3 {
    [v[0], 0.0, v[2]]
}

/// A turn of a place about a point.
fn tipped(m: &M4, pivot: V3, axis: V3, deg: f64) -> M4 {
    let r = m_trs([0.0; 3], q_axis_angle(axis, deg), [1.0; 3]);
    m_mul(&about(pivot, &r), m)
}

impl Plan {
    /// Is it a barrow someone has (or had) in hand?
    pub(super) fn is_barrow(&self, ni: usize) -> bool {
        self.barrows.iter().any(|b| b.object == ni)
    }

    /// `tut elarabasi, kollarından`: lifts it by the handles.
    pub(super) fn add_barrow(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        (start, end): (f64, f64),
        zup: bool,
    ) -> Result<(), String> {
        let name = a.object.as_deref().unwrap_or_default();
        let body = find_node(&self.nodes, &m.node)?;
        let object = find_node(&self.nodes, name)?;
        if self
            .barrows
            .iter()
            .any(|b| b.object == object && b.put.is_none())
        {
            return Err(format!("'{name}' is in hand already; bırak it first"));
        }
        if a.limbs.arms.len() < 2 {
            return Err("a barrow takes both arms; name them with kollar= (and dirsekler=)".into());
        }
        let who = performer(glb, &self.nodes, body, a, zup)?;
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let (grab, ready) = (
            start + (end - start) * TAKE.0,
            start + (end - start) * TAKE.1,
        );
        let from = self.world_of(object, start.max(0.0));
        // All of it as it stands then: the thing and its parts.
        let rest = rest_world(&self.nodes, object);
        let into = m_mul(&from, &m_inverse(&rest).unwrap_or(M_ID));
        let mut points = Vec::new();
        for i in 0..self.nodes.len() {
            let mut up = Some(i);
            while up.is_some_and(|u| u != object) {
                up = up.and_then(|u| self.nodes[u].parent);
            }
            let Some(mesh) = up.and(self.nodes[i].mesh) else {
                continue;
            };
            let m = m_mul(&into, &rest_world(&self.nodes, i));
            for p in glb.mesh_prims(mesh)? {
                points.extend(p.pos.iter().map(|v| m_point(&m, *v)));
            }
        }
        if points.is_empty() {
            return Err(format!("'{name}' has no shape"));
        }
        let up = [0.0, 1.0, 0.0];
        let now = self.swept(body, start.max(0.0));
        let ahead = norm(flat(m_dir(&m_mul(&now, &home), who.front)));
        let left = norm(cross(up, ahead));
        let along = |p: &V3| dot(*p, ahead);
        let (back, fore) = points.iter().fold((f64::MAX, f64::MIN), |(a, b), p| {
            (a.min(along(p)), b.max(along(p)))
        });
        let long = fore - back;
        let mid = scale(
            points.iter().fold([0.0; 3], |s, p| add(s, *p)),
            1.0 / points.len() as f64,
        );
        // The handles: the ends of it furthest back, one each side.
        let ends: Vec<&V3> = points
            .iter()
            .filter(|p| along(p) < back + 0.04 * long)
            .collect();
        let side = |l: bool| {
            let them: Vec<&&V3> = ends
                .iter()
                .filter(|p| (dot(sub(***p, mid), left) > 0.0) == l)
                .collect();
            (!them.is_empty()).then(|| {
                scale(
                    them.iter().fold([0.0; 3], |s, p| add(s, ***p)),
                    1.0 / them.len() as f64,
                )
            })
        };
        let (Some(l), Some(r)) = (side(true), side(false)) else {
            return Err(format!(
                "'{name}' needs two handles at its back, one each side, sticking out behind it"
            ));
        };
        // The wheel: the lowest of its front half, where it meets the ground.
        let front: Vec<&V3> = points
            .iter()
            .filter(|p| along(p) > back + 0.5 * long)
            .collect();
        let floor = front.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
        let under: Vec<f64> = front
            .iter()
            .filter(|p| p[1] < floor + 0.01 * long)
            .map(|p| along(p))
            .collect();
        let on = under.iter().sum::<f64>() / under.len().max(1) as f64;
        let pivot = add(scale(ahead, on), [0.0, floor, 0.0]);
        let pivot = add(pivot, scale(left, dot(mid, left)));
        // A wheel of its own turns about its axle; the barrow tips about that.
        let axle = (0..self.nodes.len())
            .filter(|&j| self.nodes[j].parent == Some(object) && rolls(&self.nodes[j].name))
            .find_map(|j| node_bounds(glb, &self.nodes, j))
            .map(|(lo, hi)| m_point(&from, scale(add(lo, hi), 0.5)));
        let pivot = axle.unwrap_or(pivot);
        let axis = norm(cross(up, ahead));
        // The handles come up to where the hands hang, a little higher.
        let unit = len(m_dir(&home, up));
        let hand = |k: usize| m_point(&m_mul(&now, &home), who.arms[k].hand);
        let high = 0.5 * (hand(0)[1] + hand(1)[1]) - 0.04 * who.leg * unit;
        let handle = scale(add(l, r), 0.5);
        let d = sub(handle, pivot);
        let reach = dot(d, scale(ahead, -1.0)).hypot(d[1]);
        let was = d[1].atan2(dot(d, scale(ahead, -1.0)));
        let to = ((high - pivot[1]) / reach.max(1e-9))
            .clamp(-1.0, 1.0)
            .asin();
        let tip = (to - was).to_degrees().clamp(0.0, 32.0);
        let hips = m_point(&home, who.hips);
        let ground = self.ground_frame(body, ready, (hips, norm(flat(m_dir(&home, who.front)))));
        // Drawn back (or pushed on) on its wheel until the handles are where the arms reach.
        let arm = &who.arms[1];
        let joint = arm.elbow.unwrap_or(arm.hand);
        let long_arm = unit * (len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint)));
        let shoulder = m_point(&m_mul(&ground, &home), arm.shoulder);
        let below = shoulder[1] - high;
        let out = (0.9 * long_arm).powi(2) - below * below;
        let out = out.max(0.0).sqrt();
        let up_tip = tipped(&from, pivot, axis, tip);
        let now_at = m_point(&up_tip, m_point(&m_inverse(&from).unwrap_or(M_ID), handle));
        let shift = scale(ahead, dot(sub(shoulder, now_at), ahead) + out);
        let carry = m_mul(
            &m_inverse(&ground).unwrap_or(M_ID),
            &m_mul(&m_trs(shift, QI, [1.0; 3]), &up_tip),
        );
        // Hands on the handles, as the thing stood at rest.
        let back_to = m_mul(&rest, &m_inverse(&from).unwrap_or(M_ID));
        let grips = vec![(0, m_point(&back_to, l)), (1, m_point(&back_to, r))];
        let hands = self.hands(a, body, &who, grips)?;
        let hold = (start + 0.2 * (grab - start), grab);
        self.holds.push(Hold {
            meet: Some(Meet {
                struck: Some((object, f64::INFINITY)),
                ..Meet::new((body, object), hold, (f64::INFINITY, f64::INFINITY))
            }),
            ..Hold::empty(body, who.clone(), hands, hold)
        });
        // Its wheels roll as it goes.
        let spin = norm(m_dir(&m_inverse(&from).unwrap_or(M_ID), axis));
        let wheels = (0..self.nodes.len())
            .filter(|&j| self.nodes[j].parent == Some(object) && rolls(&self.nodes[j].name))
            .filter_map(|j| {
                let (lo, hi) = node_bounds(glb, &self.nodes, j)?;
                let round = (0..3)
                    .filter(|&c| spin[c].abs() < 0.5)
                    .map(|c| 0.5 * (hi[c] - lo[c]))
                    .fold(1e-6, f64::max);
                Some((j, scale(add(lo, hi), 0.5), spin, round))
            })
            .collect();
        self.barrows.push(Barrow {
            object,
            body,
            from,
            grab,
            ready,
            pivot,
            axis,
            tip,
            handle,
            shift,
            hips,
            front: norm(flat(m_dir(&home, who.front))),
            ahead,
            carry,
            put: None,
            wheels,
            step: 1.0 / 30.0,
            gone: Vec::new(),
        });
        let parts: Vec<usize> = self
            .barrows
            .last()
            .map_or(Vec::new(), |b| b.wheels.iter().map(|w| w.0).collect());
        for i in [object].into_iter().chain(parts) {
            if !self.tracks.iter().any(|(k, _)| *k == i) {
                self.tracks.push((i, Track::default()));
            }
        }
        Ok(())
    }

    /// `bırak elarabasi`: sets it down where it is.
    pub(super) fn put_barrow(
        &mut self,
        object: usize,
        (start, end): (f64, f64),
    ) -> Result<(), String> {
        let b = self
            .barrows
            .iter()
            .rposition(|b| b.object == object && b.put.is_none())
            .ok_or("that barrow is not in hand")?;
        let down = (start + (end - start) * PUT.0, start + (end - start) * PUT.1);
        if down.0 < self.barrows[b].ready {
            return Err("a barrow is set down after it has been taken up".into());
        }
        self.barrows[b].put = Some((start, down.0));
        // The hands come off it as it is down.
        let body = self.barrows[b].body;
        if let Some(h) = self.holds.iter_mut().rev().find(|h| {
            h.body == body
                && h.meet
                    .as_ref()
                    .is_some_and(|m| m.struck.is_some_and(|s| s.0 == object))
        }) {
            if let Some(m) = h.meet.as_mut() {
                m.off = (down.0, down.1);
                m.shake.3 = down.1;
            }
        }
        Ok(())
    }

    /// Where the figure stands on the ground at `t`: its hips' place across it, turned as it faces.
    pub(super) fn ground_frame(&self, body: usize, t: f64, (hips, front): (V3, V3)) -> M4 {
        let s = self.swept(body, t);
        let at = flat(m_point(&s, hips));
        let faces = norm(flat(m_dir(&s, front)));
        let q = turn_to(front, faces);
        m_mul(
            &m_trs(at, q, [1.0; 3]),
            &m_trs(scale(flat(hips), -1.0), QI, [1.0; 3]),
        )
    }

    /// Works out how far each barrow has rolled, once the figures' moves are known.
    pub(in crate::anim) fn roll_barrows(&mut self, duration: f64) {
        for k in 0..self.barrows.len() {
            let b = &self.barrows[k];
            let n = (duration / b.step).ceil() as usize + 2;
            let mut gone = Vec::with_capacity(n);
            // Taken up again: its wheels go on from where they stopped.
            let before = self.barrows[..k]
                .iter()
                .rev()
                .find(|o| o.object == b.object);
            let far = before.and_then(|o| o.gone.last().copied()).unwrap_or(0.0);
            let (mut far, mut last) = (far, None::<M4>);
            for i in 0..n {
                let m = self.barrow_place(b, i as f64 * b.step).unwrap_or(b.from);
                if let Some(p) = last {
                    let own = m_dir(&m_inverse(&b.from).unwrap_or(M_ID), b.ahead);
                    let ahead = norm(flat(m_dir(&m, own)));
                    far += dot(
                        sub(m_point(&m, b.pivot_own()), m_point(&p, b.pivot_own())),
                        ahead,
                    );
                }
                last = Some(m);
                gone.push(far);
            }
            self.barrows[k].gone = gone;
        }
    }

    fn barrow_place(&self, b: &Barrow, t: f64) -> Option<M4> {
        if t < b.grab {
            return None;
        }
        if t < b.ready {
            let x = smooth(t, b.grab, b.ready);
            let by = m_trs(scale(b.shift, x), QI, [1.0; 3]);
            return Some(m_mul(&by, &tipped(&b.from, b.pivot, b.axis, b.tip * x)));
        }
        match b.put {
            Some((from, to)) if t >= from => {
                let at = self.barrow_carried(b, from);
                let pivot = m_point(&at, b.pivot_own());
                let axis = norm(m_dir(
                    &at,
                    m_dir(&m_inverse(&b.from).unwrap_or(M_ID), b.axis),
                ));
                let x = smooth(t, from, to);
                Some(tipped(&at, pivot, axis, -b.tip * x))
            }
            _ => Some(self.barrow_carried(b, t)),
        }
    }

    /// Up in the hands at `t`: as high as the ground the figure walks on, and tipped about the
    /// handles so the wheel is on the ground ahead, up a slope or down it.
    fn barrow_carried(&self, b: &Barrow, t: f64) -> M4 {
        let ground = |t: f64| self.ground_frame(b.body, t, (b.hips, b.front));
        let rise = self.ground_rise(b.body, t) - self.ground_rise(b.body, b.ready);
        let m = m_mul(
            &m_trs([0.0, rise, 0.0], QI, [1.0; 3]),
            &m_mul(&ground(t), &b.carry),
        );
        let own = m_inverse(&b.from).unwrap_or(M_ID);
        let (hands, wheel) = (
            m_point(&m, m_point(&own, b.handle)),
            m_point(&m, b.pivot_own()),
        );
        let reach = len(flat(sub(wheel, hands)));
        if reach < 1e-6 {
            return m;
        }
        let hips = flat(m_point(&self.swept(b.body, t), b.hips));
        let ahead = norm(flat(sub(wheel, hands)));
        let out = dot(sub(flat(wheel), hips), ahead);
        let slope = self.ground_ahead(b.body, t, out) - self.ground_rise(b.body, t);
        if slope.abs() < 1e-6 {
            return m;
        }
        let deg = (slope / reach).clamp(-1.0, 1.0).asin().to_degrees();
        let axis = norm(cross(ahead, [0.0, 1.0, 0.0]));
        // Whichever way about the axis lifts the front for a slope up.
        let lifts = q_rot(q_axis_angle(axis, 1.0), ahead)[1] > 0.0;
        tipped(&m, hands, axis, if lifts { deg } else { -deg })
    }

    /// A barrow's place, or one of its wheels rolled, as its parent sees it.
    pub(in crate::anim) fn barrow_at(&self, ni: usize, t: f64) -> Option<(V3, Q, V3)> {
        // The time it is in hand then, or else the one before (or the first).
        let mut theirs = self
            .barrows
            .iter()
            .filter(|b| b.wheels.iter().any(|w| w.0 == ni));
        let first = theirs.clone().next();
        if let Some(b) = theirs.rfind(|b| b.grab <= t).or(first) {
            if let Some((_, mid, axis, round)) = b.wheels.iter().find(|w| w.0 == ni) {
                let x = (t / b.step).max(0.0);
                let i = (x.floor() as usize).min(b.gone.len().saturating_sub(1));
                let next = (i + 1).min(b.gone.len().saturating_sub(1));
                let f = (x - i as f64).clamp(0.0, 1.0);
                let gone = match b.gone.get(i) {
                    Some(g) => g + (b.gone[next] - g) * f,
                    None => 0.0,
                };
                let turn = q_axis_angle(*axis, -(gone / round).to_degrees());
                let about = m_mul(
                    &m_trs(sub(*mid, q_rot(turn, *mid)), turn, [1.0; 3]),
                    &local_matrix(&self.nodes[ni]),
                );
                return Some(m_decompose(&about));
            }
        }
        let b = self
            .barrows
            .iter()
            .rev()
            .find(|b| b.object == ni && t >= b.grab)?;
        let m = self.barrow_place(b, t)?;
        let up = self.nodes[ni].parent.map_or(M_ID, |p| self.world_of(p, t));
        let back = m_inverse(&up).unwrap_or(M_ID);
        Some(m_decompose(&m_mul(&back, &m)))
    }
}

impl Plan {
    /// Warns of turning round on the spot with a barrow or a stretcher in hand: either would
    /// sweep round with the one turning, so they are turned by walking a bend instead.
    pub(super) fn check_turns(&self, script: &Script, warnings: &mut Vec<String>) {
        for m in &script.motions {
            let Kind::Walk(w) = &m.kind else { continue };
            if w.spin == 0.0 {
                continue;
            }
            let Ok(body) = find_node(&self.nodes, &m.node) else {
                continue;
            };
            let holds = |grab: f64, put: Option<(f64, f64)>| {
                grab < m.start + 1e-9 && put.is_none_or(|(from, _)| from > m.start)
            };
            let barrow = self
                .barrows
                .iter()
                .find(|b| b.body == body && holds(b.grab, b.put));
            if let Some(b) = barrow {
                warnings.push(format!(
                    "line {}: a barrow does not turn round on the spot; walk it round a bend instead (yürü yol ...), or set it down first (bırak {})",
                    m.line % crate::lang::BELT,
                    self.nodes[b.object].name
                ));
            }
            if let Some(name) = self.carried_with(body, m.start) {
                warnings.push(format!(
                    "line {}: two carrying '{name}' do not turn round on the spot; give the front one a bend (yürü yol ...) and the one behind takip",
                    m.line % crate::lang::BELT
                ));
            }
        }
    }
}

impl Barrow {
    /// The wheel's point on the ground, as the barrow stood when it was taken.
    fn pivot_own(&self) -> V3 {
        m_point(&m_inverse(&self.from).unwrap_or(M_ID), self.pivot)
    }
}
