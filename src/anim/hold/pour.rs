// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Pouring out what is held by its handle: `dök kova` lifts the bucket in front, the other hand
//! takes it by the bottom and tips it over, mouth forward, then lets it hang again.

use super::*;

/// A thing tipped over in the hand that has it by the handle.
pub(in crate::anim) struct Pour {
    object: usize,
    body: usize,
    start: f64,
    span: f64,
    /// The figure's front as it stands at rest, in the scene.
    front: V3,
}

/// How far over it is tipped at most, in degrees.
const TIPPED: f64 = 115.0;

impl Pour {
    /// How far over it is at `t`, from 0 to 1.
    fn tip(&self, t: f64) -> f64 {
        let x = (t - self.start) / self.span;
        smooth(x, 0.22, 0.45) * (1.0 - smooth(x, 0.72, 0.9))
    }
}

impl Plan {
    pub(super) fn add_pour(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let Some(name) = a.object.as_deref() else {
            return Ok(());
        };
        let body = find_node(&self.nodes, &m.node)?;
        let object = find_node(&self.nodes, name)?;
        let span = m.end.unwrap_or(m.start + ACTIONS[a.action].lasts(a.times)) - m.start;
        let held = self.holds.iter().find(|h| {
            h.body == body
                && h.object == object
                && h.upright
                && h.meet.is_none()
                && h.grab <= m.start + 1e-9
                && h.end
                    .as_ref()
                    .is_none_or(|e| e.start >= m.start + span - 1e-9)
        });
        let Some(h) = held else {
            warnings.push(format!(
                "line {}: '{name}' is not in hand by its handle then; first: tut {name}, sapından",
                m.line
            ));
            return Ok(());
        };
        let k = h.hands[0].k;
        if a.limbs.arms.len() < 2 || h.who.arms.len() < 2 {
            return Ok(());
        }
        let who = performer(glb, &self.nodes, body, a, zup)?;
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let size = size(glb, &self.nodes, object).ok_or(format!("'{name}' has no shape"))?;
        // The other hand under its bottom, as it stands at rest.
        let world = rest_world(&self.nodes, object);
        let (_, q, _) = m_decompose(&world);
        let low = sub(
            m_point(&world, size.mid),
            [0.0, size.along(q, [0.0, 1.0, 0.0]), 0.0],
        );
        let on = (m.start + 0.12 * span, m.start + 0.3 * span);
        let off = (m.start + 0.82 * span, m.start + 0.97 * span);
        let hands = self.hands(a, body, &who, vec![(1 - k, low)])?;
        self.holds.push(Hold {
            meet: Some(Meet {
                struck: Some((object, f64::INFINITY)),
                ..Meet::new((body, object), on, off)
            }),
            ..Hold::empty(body, who.clone(), hands, on)
        });
        self.pours.push(Pour {
            object,
            body,
            start: m.start,
            span,
            front: norm(m_dir(&home, who.front)),
        });
        Ok(())
    }

    /// How a thing held by its handle is tipped over at `t`: the turn, in the scene.
    pub(super) fn poured(&self, ni: usize, t: f64) -> Option<Q> {
        let p = self
            .pours
            .iter()
            .find(|p| p.object == ni && t > p.start && t < p.start + p.span)?;
        let x = p.tip(t);
        if x <= 0.0 {
            return None;
        }
        let ahead = m_dir(&self.swept(p.body, t), p.front);
        let ahead = norm([ahead[0], 0.0, ahead[2]]);
        // The top over toward the front.
        let axis = norm(cross([0.0, 1.0, 0.0], ahead));
        Some(q_axis_angle(axis, TIPPED * x))
    }
}
