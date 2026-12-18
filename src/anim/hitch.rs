// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A cart drawn by an animal (`koşum araba -> at`): its front stays where it was hitched behind
//! the animal, and the cart trails after it on its wheels, turning as a trailer does.

use super::*;

/// A cart's place in the scene, worked out frame by frame from the animal pulling it.
#[derive(Debug)]
pub(super) struct Hitch {
    pub cart: usize,
    step: f64,
    places: Vec<M4>,
    /// How far it has gone along its own front, by the same steps.
    gone: Vec<f64>,
    /// Its wheels: each with its middle and the way it turns about (as the cart sees them),
    /// and how big round it is.
    wheels: Vec<(usize, V3, V3, f64)>,
}

impl Hitch {
    fn gone_at(&self, t: f64) -> f64 {
        let x = (t / self.step).max(0.0);
        let k = (x.floor() as usize).min(self.gone.len() - 1);
        let next = (k + 1).min(self.gone.len() - 1);
        let f = (x - k as f64).clamp(0.0, 1.0);
        self.gone[k] + (self.gone[next] - self.gone[k]) * f
    }

    fn at(&self, t: f64) -> M4 {
        let x = (t / self.step).max(0.0);
        let k = (x.floor() as usize).min(self.places.len() - 1);
        let next = (k + 1).min(self.places.len() - 1);
        let (a, b) = (&self.places[k], &self.places[next]);
        let f = (x - k as f64).clamp(0.0, 1.0);
        let ((pa, qa, s), (pb, qb, _)) = (m_decompose(a), m_decompose(b));
        m_trs(lerp(pa, pb, f), q_lerp(qa, qb, f), s)
    }
}

/// Across the ground only.
fn flat(v: V3) -> V3 {
    [v[0], 0.0, v[2]]
}

impl Plan {
    /// Works out where each hitched cart goes, before anyone gets into it.
    pub(super) fn add_hitches(&mut self, glb: &Glb, script: &Script) -> Result<(), String> {
        for (line, cart, animals) in &script.hitches {
            let at = |e: String| format!("line {line}: {e}");
            let cart = find_node(&self.nodes, cart).map_err(at)?;
            let bodies = animals
                .iter()
                .map(|a| find_node(&self.nodes, a).map_err(at))
                .collect::<Result<Vec<_>, _>>()?;
            if bodies.contains(&cart) {
                return Err(at("a cart cannot be hitched to itself".into()));
            }
            let rest = rest_world(&self.nodes, cart);
            let frame = self.nodes[cart]
                .parent
                .map_or(M_ID, |p| rest_world(&self.nodes, p));
            let (lo, hi) = node_bounds(glb, &self.nodes, cart)
                .map(|b| box_through(&frame, b))
                .ok_or_else(|| at(format!("'{}' has no shape", self.nodes[cart].name)))?;
            // Its axle under its middle, and the front of it: the end nearer the animal.
            let axle = flat(scale(add(lo, hi), 0.5));
            // Between them all, when two or more draw it side by side.
            let middle = |body: usize| {
                node_bounds(glb, &self.nodes, body).map_or([0.0; 3], |b| {
                    let up = self.nodes[body]
                        .parent
                        .map_or(M_ID, |p| rest_world(&self.nodes, p));
                    let (lo, hi) = box_through(&up, b);
                    scale(add(lo, hi), 0.5)
                })
            };
            let share = 1.0 / bodies.len() as f64;
            let animal = flat(scale(
                bodies.iter().fold([0.0; 3], |s, &b| add(s, middle(b))),
                share,
            ));
            let toward = norm(sub(animal, axle));
            if len(sub(animal, axle)) < 1e-6 {
                return Err(at(
                    "the cart stands where the animal does; put it behind it".into(),
                ));
            }
            let reach = (0..8)
                .map(|c| {
                    let p = [
                        if c & 1 == 0 { lo[0] } else { hi[0] },
                        0.0,
                        if c & 2 == 0 { lo[2] } else { hi[2] },
                    ];
                    dot(sub(p, axle), toward)
                })
                .fold(0.0, f64::max);
            let front = add(axle, scale(toward, reach));
            let long = reach;
            // Where its front is held, as each animal's body sees it.
            let held: Vec<M4> = bodies
                .iter()
                .map(|&b| {
                    m_mul(
                        &m_inverse(&rest_world(&self.nodes, b)).unwrap_or(M_ID),
                        &m_trs(front, QI, [1.0; 3]),
                    )
                })
                .collect();
            let body = bodies[0];
            let step = 1.0 / self.fps.max(1.0);
            let n = ((self.duration + 1.0) / step).ceil() as usize + 1;
            let mut places = Vec::with_capacity(n);
            let swept = |t: f64| {
                let at = bodies.iter().zip(&held).fold([0.0; 3], |s, (&b, h)| {
                    add(s, m_point(&m_mul(&self.world_of(b, t), h), [0.0; 3]))
                });
                (flat(scale(at, share)), self.world_of(body, t))
            };
            // At first it is turned as the animal is.
            let (h, w) = swept(0.0);
            let turn0 = m_dir(
                &m_mul(
                    &w,
                    &m_inverse(&rest_world(&self.nodes, body)).unwrap_or(M_ID),
                ),
                [1.0, 0.0, 0.0],
            );
            let yaw = |v: V3| (-v[2]).atan2(v[0]);
            let first = yaw(flat(turn0));
            let back = q_rot(
                q_axis_angle([0.0, 1.0, 0.0], first.to_degrees()),
                scale(toward, -long),
            );
            let mut wheel = add(h, back);
            let was = yaw(toward);
            let mut gone = Vec::with_capacity(n);
            let mut far = 0.0;
            for k in 0..n {
                let (h, _) = swept(k as f64 * step);
                let d = sub(h, wheel);
                if len(d) > 1e-9 {
                    let next = sub(h, scale(norm(d), long));
                    far += dot(sub(next, wheel), norm(d));
                    wheel = next;
                }
                gone.push(far);
                let now = yaw(sub(h, wheel));
                let turn = q_axis_angle([0.0, 1.0, 0.0], (now - was).to_degrees());
                let place = m_mul(&m_trs(sub(wheel, q_rot(turn, axle)), turn, [1.0; 3]), &rest);
                places.push(place);
            }
            // Its wheels roll as it goes: parts of it called so, each turning about its middle.
            let into = m_inverse(&rest).unwrap_or(M_ID);
            let axis = norm(m_dir(&into, cross(toward, [0.0, 1.0, 0.0])));
            let wheels: Vec<(usize, V3, V3, f64)> = (0..self.nodes.len())
                .filter(|&j| self.nodes[j].parent == Some(cart) && rolls(&self.nodes[j].name))
                .filter_map(|j| {
                    let (lo, hi) = node_bounds(glb, &self.nodes, j)?;
                    // Half its size across the axle, however the part lies.
                    let round = (0..3)
                        .filter(|&c| axis[c].abs() < 0.5)
                        .map(|c| 0.5 * (hi[c] - lo[c]))
                        .fold(1e-6, f64::max);
                    Some((j, scale(add(lo, hi), 0.5), axis, round))
                })
                .collect();
            for &i in [cart].iter().chain(wheels.iter().map(|w| &w.0)) {
                if !self.tracks.iter().any(|(k, _)| *k == i) {
                    self.tracks.push((i, Track::default()));
                }
            }
            self.hitches.push(Hitch {
                cart,
                step,
                places,
                gone,
                wheels,
            });
        }
        Ok(())
    }

    /// A hitched cart's place, as its parent sees it; or one of its wheels, rolled.
    pub(super) fn hitched(&self, ni: usize, t: f64) -> Option<(V3, Q, V3)> {
        for h in &self.hitches {
            if let Some((_, mid, axis, round)) = h.wheels.iter().find(|w| w.0 == ni) {
                let turn = q_axis_angle(*axis, -(h.gone_at(t) / round).to_degrees());
                let about = m_mul(
                    &m_trs(sub(*mid, q_rot(turn, *mid)), turn, [1.0; 3]),
                    &local_matrix(&self.nodes[ni]),
                );
                return Some(m_decompose(&about));
            }
        }
        let h = self.hitches.iter().find(|h| h.cart == ni)?;
        let up = self.nodes[ni].parent.map_or(M_ID, |p| self.world_of(p, t));
        let back = m_inverse(&up).unwrap_or(M_ID);
        Some(m_decompose(&m_mul(&back, &h.at(t))))
    }
}

/// A wheel, by its name: the word, or it followed by a number or a mark (`teker_sol`).
pub(super) fn rolls(name: &str) -> bool {
    hold::named(
        name,
        &[
            "teker",
            "tekerlek",
            "tekerler",
            "tekerlekler",
            "wheel",
            "wheels",
        ],
    )
}
