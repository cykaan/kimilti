// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Two figures hand in hand: `el-sık`, `çak`, `kaldır`. Both hands go to one point between the two
//! shoulders, wherever the bodies take them.

use super::*;

#[derive(Debug, Clone)]
pub(super) struct Meet {
    /// Each body, and its shoulder at rest in the scene.
    pub(super) ends: [(usize, V3); 2],
    /// How far over the middle of the shoulders the hands meet.
    pub(super) over: f64,
    /// Goes up and down this much, this many times, from here to there.
    pub(super) shake: (f64, f64, f64, f64),
    /// Reaches from, has it from, lets go from, is done.
    pub(super) on: (f64, f64),
    pub(super) off: (f64, f64),
    /// Goes for a place on this body instead, and follows it until then.
    pub(super) struck: Option<(usize, f64)>,
    /// Goes from place to place in the scene instead.
    pub(super) path: Vec<(f64, V3)>,
    /// Told for that moment, and taken along by the animal under the figure.
    pub(super) then: Option<f64>,
}

impl Meet {
    pub(super) fn new(who: (usize, usize), on: (f64, f64), off: (f64, f64)) -> Meet {
        Meet {
            ends: [(who.0, [0.0; 3]), (who.1, [0.0; 3])],
            over: 0.0,
            shake: (0.0, 1.0, on.0, off.1),
            on,
            off,
            struck: None,
            path: Vec::new(),
            then: None,
        }
    }

    pub(super) fn hold(&self, t: f64) -> f64 {
        smooth(t, self.on.0, self.on.1) * (1.0 - smooth(t, self.off.0, self.off.1))
    }
}

impl Plan {
    /// Where the hands are, or are going to be.
    pub(super) fn meeting(&self, m: &Meet, t: f64) -> V3 {
        let [a, b] = m.ends.map(|(i, p)| m_point(&self.swept(i, t), p));
        let mut at = scale(add(a, b), 0.5);
        let (size, times, from, to) = m.shake;
        let x = ((t - from) / (to - from).max(1e-9)).clamp(0.0, 1.0);
        // Dies away towards the end.
        let wave = (std::f64::consts::TAU * times * x).sin() * (1.0 - 0.5 * x);
        at[1] += m.over + size * wave;
        at
    }

    /// Whether a body faces that way, more or less.
    pub(super) fn looks(&self, body: usize, front: V3, d: V3, t: f64) -> bool {
        let front = q_rot(heading(&self.swept(body, t), front), front);
        dot(front, norm([d[0], 0.0, d[2]])) > 0.3
    }

    pub(super) fn add_meet(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        other: &Motion,
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let Kind::Act(b) = &other.kind else {
            return Err("nobody to do it with".into());
        };
        let name = ACTIONS[a.action].names[0];
        let (start, end) = (m.start, other.end.unwrap_or(m.start + 1.0));
        let part = |x: f64| start + (end - start) * x;
        let mut sides = Vec::new();
        for (node, act) in [(&m.node, a), (&other.node, &**b)] {
            let body = find_node(&self.nodes, node)?;
            if act.limbs.arms.is_empty() {
                return Err(format!(
                    "'{node}' needs arms to reach out with; name its parts with figür {node}: ..."
                ));
            }
            let who = performer(glb, &self.nodes, body, act, zup)?;
            let up = self.nodes[body].parent;
            let home = up.map_or(M_ID, |p| rest_world(&self.nodes, p));
            // Right hand to right hand, or left to left.
            let k = usize::from(!a.left).min(who.arms.len() - 1);
            let arm = &who.arms[k];
            let joint = arm.elbow.unwrap_or(arm.hand);
            let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
            let long = unit * (len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint)));
            let shoulder = m_point(&home, arm.shoulder);
            let front = norm(m_dir(&home, who.front));
            let hands = self.hands(act, body, &who, vec![(k, [0.0; 3])])?;
            sides.push((body, who, shoulder, long, front, hands));
        }
        let ends = [(sides[0].0, sides[0].2), (sides[1].0, sides[1].2)];
        if ends[0].0 == ends[1].0 {
            return Err("it takes two figures".into());
        }
        let reach = sides[0].3 + sides[1].3;
        let long = 0.5 * reach;
        let mut meet = Meet {
            ends,
            over: -0.42 * long,
            shake: (0.0, 1.0, start, end),
            on: (part(0.0), part(0.24)),
            off: (part(0.8), part(0.97)),
            struck: None,
            path: Vec::new(),
            then: None,
        };
        let apart = |p: &Plan, over: f64, t: f64| {
            let [a, b] = ends.map(|(i, s)| m_point(&p.swept(i, t), s));
            len(sub(a, b)).hypot(2.0 * over)
        };
        match name {
            "el-sik" => meet.shake = (0.1 * long, 3.0, part(0.26), part(0.78)),
            "cak" => {
                meet.over = 0.5 * long;
                (meet.on, meet.off) = ((part(0.1), part(0.45)), (part(0.5), part(0.85)));
            }
            _ => {
                // As soon as the one on the ground is up far enough.
                let n = 80;
                meet.over = -0.15 * long;
                let first = (0..=n)
                    .map(|i| part(0.8 * f64::from(i) / f64::from(n)))
                    .find(|&t| apart(self, meet.over, t) <= 0.98 * reach)
                    .unwrap_or(part(0.8));
                let first = first.max(part(0.2));
                meet.on = ((first - 0.22 * (end - start)).max(start), first);
                meet.off = (part(0.88), part(0.99));
            }
        }
        let at = meet.on.1;
        let far = apart(self, meet.over, at) - reach;
        if far > 0.1 * long {
            warnings.push(format!(
                "line {}: '{}' and '{}' stand {far:.2} too far apart to take hands",
                m.line, m.node, other.node
            ));
        }
        // As they stand when it is over: one of them may lie on the ground before.
        let [p, q] = ends.map(|(i, s)| m_point(&self.swept(i, end), s));
        let looks = |k: usize, d: V3| self.looks(ends[k].0, sides[k].4, d, end);
        if !(looks(0, sub(q, p)) && looks(1, sub(p, q))) {
            warnings.push(format!(
                "line {}: '{}' and '{}' do not face each other; turn them with a walk, or say which way they are made with yön=/dir=",
                m.line, m.node, other.node
            ));
        }
        for (body, who, _, _, _, hands) in sides {
            self.holds.push(Hold {
                meet: Some(meet.clone()),
                ..Hold::empty(body, who, hands, (start, meet.on.1))
            });
        }
        Ok(())
    }
}
