// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Looking after an animal: `tımar at` brushes its flank, `yemle at` holds out a palm under its
//! muzzle, `yedek at` has it by the halter as the two walk. One hand goes to the animal and stays
//! on it, wherever it goes.

use super::*;

impl Plan {
    pub(super) fn add_tend(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        script: &Script,
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let verb = ACTIONS[a.action].names[0];
        let name = a.object.as_deref().unwrap_or_default();
        let (body, animal) = (
            find_node(&self.nodes, &m.node)?,
            find_node(&self.nodes, name)?,
        );
        if body == animal {
            return Err(format!("{} takes an animal, not the figure itself", a.verb));
        }
        let beast = script.motions.iter().find_map(|o| match &o.kind {
            Kind::Beast(b) if find_node(&self.nodes, &o.node).ok() == Some(animal) => Some(b),
            _ => None,
        });
        let Some(limbs) = beast.map(|b| &b.limbs) else {
            return Err(format!(
                "'{name}' has to be a four-legged figure that does something in this clip (if only bekle)"
            ));
        };
        let frame = |i: usize| {
            self.nodes[i]
                .parent
                .map_or(M_ID, |p| rest_world(&self.nodes, p))
        };
        let bounds = |i: usize| -> Result<(V3, V3), String> {
            let b = node_bounds(glb, &self.nodes, i)
                .ok_or(format!("'{}' has no shape", self.nodes[i].name))?;
            Ok(box_through(&frame(i), b))
        };
        let (lo, hi) = bounds(animal)?;
        let mid = scale(add(lo, hi), 0.5);
        let who = performer(glb, &self.nodes, body, a, zup)?;
        if a.limbs.arms.len() < 2 {
            return Err(format!(
                "{} takes two arms; name them with kollar=/arms=",
                a.verb
            ));
        }
        let home = frame(body);
        let start = m.start;
        let end = m.end.unwrap_or(start + ACTIONS[a.action].lasts(1));
        let now = self.swept(animal, start);
        let stands = m_point(&m_mul(&self.swept(body, start), &home), who.hips);
        // Which way the animal faces: from its body to its head.
        let head = limbs
            .head
            .as_deref()
            .map(|h| find_node(&self.nodes, h))
            .transpose()?;
        let (hlo, hhi) = match head {
            Some(h) => bounds(h)?,
            None => (lo, hi),
        };
        let hmid = scale(add(hlo, hhi), 0.5);
        let ahead = norm([hmid[0] - mid[0], 0.0, hmid[2] - mid[2]]);
        let across = cross(ahead, [0.0, 1.0, 0.0]);
        // The side of it the figure stands on, at rest.
        let back = m_inverse(&now).unwrap_or(M_ID);
        let mine = m_point(&back, stands);
        let side = if dot(sub(mine, mid), across) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let wide = 0.5
            * (0..3)
                .map(|c| (across[c] * (hi[c] - lo[c])).abs())
                .sum::<f64>();
        let long = 0.5
            * (0..3)
                .map(|c| (ahead[c] * (hi[c] - lo[c])).abs())
                .sum::<f64>();
        let headlong = 0.5
            * (0..3)
                .map(|c| (ahead[c] * (hhi[c] - hlo[c])).abs())
                .sum::<f64>();
        // The place on the animal, as it stands at rest, and what carries it.
        let (on_whom, spot) = match verb {
            // Under the jaw, where the halter is held.
            "yedek" => (head.unwrap_or(animal), [hmid[0], hlo[1] + 0.02, hmid[2]]),
            // Under the end of its muzzle.
            "yemle" => {
                let tip = add(hmid, scale(ahead, 0.8 * headlong));
                (head.unwrap_or(animal), [tip[0], hlo[1] - 0.04, tip[2]])
            }
            // On its flank, the side the figure stands on, just in front of it.
            _ => {
                let by = dot(sub(mine, mid), ahead).clamp(-0.6 * long, 0.6 * long);
                let at = add(
                    add(mid, scale(across, side * (wide + 0.03))),
                    scale(ahead, by),
                );
                (animal, [at[0], mid[1] + 0.1 * (hi[1] - lo[1]), at[2]])
            }
        };
        // The hand nearer it.
        let reach = |k: usize| {
            let s = m_point(&home, who.arms[k].shoulder);
            len(sub(m_point(&now, spot), s))
        };
        let k = usize::from(reach(1) < reach(0)).min(who.arms.len() - 1);
        let span = end - start;
        let on = (start, start + (0.25 * span).min(0.6));
        let off = (end - (0.2 * span).min(0.5), end);
        // Brushing: stroke after stroke along the flank, from the shoulder back.
        let mut path = Vec::new();
        if verb == "timar" {
            let stroke = 1.1;
            let n = ((off.0 - on.1) / stroke * 16.0).ceil().max(2.0) as usize;
            for i in 0..=n {
                let t = on.1 + (off.0 - on.1) * i as f64 / n as f64;
                let x = (std::f64::consts::TAU * (t - on.1) / stroke).cos();
                let along = scale(ahead, 0.3 * long * x);
                let bulge = scale(across, side * 0.03 * (1.0 - x * x));
                let lift = [0.0, 0.04 * (1.0 - x), 0.0];
                let p = add(add(add(spot, along), bulge), lift);
                path.push((t, m_point(&self.swept(animal, t), p)));
            }
            // Coming to the first stroke, and away from the last.
            let first = path[0];
            path.insert(0, (on.0, first.1));
            let last = *path.last().expect("strokes");
            path.push((off.1, last.1));
        }
        if head.is_none() && verb != "timar" {
            warnings.push(format!(
                "line {}: '{name}' has no kafa=/head= in its figür line; its head is taken to be all of it",
                m.line % crate::lang::BELT
            ));
        }
        // Too far away to reach it: tell how far.
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let arm = &who.arms[k];
        let joint = arm.elbow.unwrap_or(arm.hand);
        let reach_of = unit * (len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint)));
        let shoulder = m_point(&m_mul(&self.swept(body, on.1), &home), arm.shoulder);
        let goal = m_point(&self.swept(on_whom, on.1), spot);
        let far = len(sub(goal, shoulder)) - reach_of;
        if far > 0.12 * reach_of {
            warnings.push(format!(
                "line {}: '{name}' is {far:.2} out of reach; have the figure stand right beside it",
                m.line % crate::lang::BELT
            ));
        }
        let hands = self.hands(a, body, &who, vec![(k, spot)])?;
        self.holds.push(Hold {
            meet: Some(Meet {
                struck: path.is_empty().then_some((on_whom, f64::INFINITY)),
                path,
                ..Meet::new((body, on_whom), on, off)
            }),
            ..Hold::empty(body, who, hands, on)
        });
        Ok(())
    }
}
