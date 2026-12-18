// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A paddle plied from a seat (`kürek kurek 3`): it lies across both hands as the arms move,
//! so its ends dip right and left; before and after, it lies where it was.

use super::*;

/// A paddle in the hands of someone paddling.
#[derive(Debug)]
pub(in crate::anim) struct Paddle {
    object: usize,
    start: f64,
    span: f64,
    act: Act,
    /// The parts each hand goes with, and the hand in the scene at rest.
    hands: [(usize, V3); 2],
    /// Its long way as it sees itself, and its middle.
    long: V3,
    mid: V3,
}

impl Plan {
    /// `kürek kurek 3`: the paddle goes with the hands for as long as the move lasts.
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
                "{} with a paddle takes two arms with elbows; name them with kollar= and dirsekler=",
                a.verb
            ));
        }
        let who = performer(glb, &self.nodes, body, a, zup)?;
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let size = size(glb, &self.nodes, object).ok_or(format!("'{name}' has no shape"))?;
        let k = (0..3)
            .max_by(|&i, &j| size.real[i].total_cmp(&size.real[j]))
            .unwrap_or(0);
        let mut long = [0.0; 3];
        long[k] = 1.0;
        let hand = |k: usize| -> Result<(usize, V3), String> {
            let part = find_node(&self.nodes, &a.limbs.elbows[k])?;
            Ok((part, m_point(&home, who.arms[k].hand)))
        };
        let action = &ACTIONS[a.action];
        self.paddles.push(Paddle {
            object,
            start: m.start,
            span: m.end.unwrap_or(m.start + action.lasts(a.times)) - m.start,
            act: a.clone(),
            hands: [hand(0)?, hand(1)?],
            long,
            mid: size.mid,
        });
        if !self.tracks.iter().any(|(i, _)| *i == object) {
            self.tracks.push((object, Track::default()));
        }
        Ok(())
    }

    /// Where a paddle is while it is plied, in the scene.
    pub(super) fn paddle_at(&self, ni: usize, t: f64) -> Option<M4> {
        let p = self
            .paddles
            .iter()
            .find(|p| p.object == ni && t > p.start && t < p.start + p.span)?;
        let action = &ACTIONS[p.act.action];
        let (from, to) = action.again?;
        // In lengths of the move's own table, as its keys are told.
        let table = (t - p.start) / p.span * action.lasts(p.act.times) / action.seconds;
        let last = from + f64::from(p.act.times) * (to - from);
        let end = action.lasts(p.act.times) / action.seconds;
        let on = smooth(table, 0.25 * from, from) * (1.0 - smooth(table, last, end));
        let n = &self.nodes[ni];
        let lies = m_mul(
            &n.parent.map_or(M_ID, |up| self.world_of(up, t)),
            &local_matrix(n),
        );
        if on <= 0.0 {
            return Some(lies);
        }
        let hand = |(part, at): (usize, V3)| {
            let back = m_inverse(&rest_world(&self.nodes, part)).unwrap_or(M_ID);
            m_point(&m_mul(&self.world_of(part, t), &back), at)
        };
        let (a, b) = (hand(p.hands[0]), hand(p.hands[1]));
        let (_, q, s) = m_decompose(&lies);
        let now = norm(q_rot(q, mul(s, p.long)));
        let across = norm(sub(b, a));
        let across = if dot(across, now) < 0.0 {
            scale(across, -1.0)
        } else {
            across
        };
        let held = around(lerp(a, b, 0.5), q_mul(turn_to(now, across), q), s, p.mid);
        Some(mix(&lies, &held, on, p.mid))
    }
}
