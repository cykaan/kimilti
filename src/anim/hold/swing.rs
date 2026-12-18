// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Doors, lids and levers: a hand takes the handle and the thing turns about its hinge with the
//! hand on it, for as long as the arm reaches; then it goes the rest of the way by itself.
//!
//! What it is comes from its shape: thin and upright is a door (hinge at a side), a rod is a
//! lever (turns about its foot, towards the figure), anything else a lid (hinge at the far edge).

use super::*;
use crate::act::Aside;

/// Parts of `aç` and `kapat` when the hand has the handle and when the thing has turned all the
/// way.
pub(super) const OPEN: (f64, f64) = (0.34, 0.92);

#[derive(Debug, Clone)]
pub(super) struct Swing {
    hinge: Hinge,
    /// Where it is when it is shut.
    shut: M4,
    /// Degrees open, from and to.
    from: f64,
    to: f64,
    begin: f64,
    pub(super) done: f64,
    /// The hand lets go from here to there.
    let_go: (f64, f64),
}

/// All in the scene.
#[derive(Debug, Clone)]
struct Hinge {
    at: V3,
    axis: V3,
    /// How far it opens if not told.
    wide: f64,
    /// Where the hand goes when it is shut, and along which way two hands lie.
    handle: V3,
    along: Option<V3>,
    /// The hand lies on this side or the other, this far from the middle.
    face: V3,
    /// The handle is on the figure's left.
    left: bool,
    /// A drawer: slides this way, and the angles are lengths.
    slide: Option<V3>,
    /// How far a door reaches from its hinge; 0 for anything else.
    reach: f64,
}

impl Swing {
    fn open(&self, t: f64) -> f64 {
        self.from + (self.to - self.from) * smooth(t, self.begin, self.done)
    }

    pub(super) fn at(&self, t: f64) -> M4 {
        self.hinge.turned(&self.shut, self.open(t))
    }

    pub(super) fn hold(&self, t: f64) -> f64 {
        1.0 - smooth(t, self.let_go.0, self.let_go.1)
    }
}

impl Hinge {
    fn turned(&self, shut: &M4, deg: f64) -> M4 {
        if let Some(way) = self.slide {
            return m_mul(&m_trs(scale(way, deg), QI, [1.0; 3]), shut);
        }
        let turn = m_trs([0.0; 3], q_axis_angle(self.axis, deg), [1.0; 3]);
        m_mul(&about(self.at, &turn), shut)
    }

    /// Works it out for a figure with its feet at `feet`, facing `front`.
    fn find(
        a: &Act,
        size: &Size,
        shut: &M4,
        feet: V3,
        front: V3,
        leg: f64,
    ) -> Result<Hinge, String> {
        // Towards the figure when it pulls to open, or pushes to close.
        let opens = ACTIONS[a.action].names[0] == "ac";
        let comes = a.pull.map(|p| p == opens);
        let up = [0.0, 1.0, 0.0];
        let side = cross(front, up);
        let (_, q, _) = m_decompose(shut);
        let edge = |k: usize| {
            let mut e = [0.0; 3];
            e[k] = 1.0;
            q_rot(q, e)
        };
        // The same edge, pointing the way of `d`.
        let like = |k: usize, d: V3| {
            let e = edge(k);
            scale(e, if dot(e, d) < 0.0 { -1.0 } else { 1.0 })
        };
        let mid = m_point(shut, size.mid);
        let [x, y, z] = size.order();
        let flat = size.real[y] > 2.5 * size.real[z];
        if drawer(a) {
            let deep = (0..3)
                .max_by(|&a, &b| {
                    let on = |k: usize| dot(edge(k), front).abs();
                    on(a).total_cmp(&on(b))
                })
                .expect("three");
            let way = like(deep, scale(front, -1.0));
            let half = scale(way, size.real[deep]);
            return Ok(Hinge {
                at: mid,
                axis: up,
                wide: 1.5 * size.real[deep],
                handle: add(mid, half),
                along: None,
                face: [0.0; 3],
                left: a.left,
                slide: Some(way),
                reach: 0.0,
            });
        }
        if !flat && size.long() {
            // A rod: by its free end.
            let long = size.real[x];
            let upright = edge(x)[1].abs() > 0.5;
            let d = like(x, if upright { up } else { scale(front, -1.0) });
            let to = if upright {
                scale(front, -1.0)
            } else {
                scale(up, -1.0)
            };
            let to = scale(to, if comes == Some(false) { -1.0 } else { 1.0 });
            let axis = cross(d, to);
            if len(axis) < 1e-6 {
                return Err("the lever points at the figure's feet; it cannot be pulled".into());
            }
            return Ok(Hinge {
                at: sub(mid, scale(d, long)),
                axis: norm(axis),
                wide: 60.0,
                handle: add(mid, scale(d, 0.85 * long)),
                along: None,
                face: [0.0; 3],
                left: a.left,
                slide: None,
                reach: 0.0,
            });
        }
        if flat && edge(z)[1].abs() < 0.7 {
            // A door: the handle by the edge away from the hinge, as high as suits the figure.
            let w = if edge(x)[1].abs() < edge(y)[1].abs() {
                x
            } else {
                y
            };
            let tall = if w == x { y } else { x };
            // One that comes towards the figure has its hinge on the side the figure is not.
            let clear = comes == Some(true) && dot(sub(feet, mid), side) < 0.0;
            let left = a.hinge.unwrap_or(!a.left && !clear);
            let d = like(w, scale(side, if left { 1.0 } else { -1.0 }));
            let away = like(z, front);
            let high = size.real[tall] * edge(tall)[1].abs();
            let y = (feet[1] + 1.1 * leg).clamp(mid[1] - 0.85 * high, mid[1] + 0.85 * high);
            let mut handle = add(mid, scale(d, 0.84 * size.real[w]));
            handle[1] = y;
            return Ok(Hinge {
                at: sub(mid, scale(d, size.real[w])),
                axis: norm(if comes == Some(true) {
                    cross(away, d)
                } else {
                    cross(d, away)
                }),
                wide: 90.0,
                handle,
                along: None,
                face: scale(away, size.real[z]),
                left: !left,
                slide: None,
                reach: 2.0 * size.real[w],
            });
        }
        // A lid: the near edge comes up.
        let tall = (0..3)
            .max_by(|&a, &b| edge(a)[1].abs().total_cmp(&edge(b)[1].abs()))
            .expect("three");
        let deep = (0..3)
            .filter(|&k| k != tall)
            .max_by(|&a, &b| {
                let on = |k: usize| dot(edge(k), front).abs();
                on(a).total_cmp(&on(b))
            })
            .expect("two");
        let broad = 3 - tall - deep;
        let d = like(deep, scale(front, -1.0));
        let low = scale(up, -size.real[tall]);
        Ok(Hinge {
            at: add(sub(mid, scale(d, size.real[deep])), low),
            axis: norm(cross(d, up)),
            wide: 100.0,
            handle: add(mid, scale(d, size.real[deep])),
            along: (2.0 * size.real[broad] > 0.5 * leg)
                .then(|| scale(like(broad, side), size.real[broad])),
            face: [0.0; 3],
            left: a.left,
            slide: None,
            reach: 0.0,
        })
    }
}

/// Where a figure steps while it moves a door, as it goes over the ground in the scene, and when:
/// the parts of the move for the steps there, the door, and the steps back.
struct Dodge {
    by: V3,
    out: (f64, f64),
    turn: (f64, f64),
    back: (f64, f64),
}

impl Hinge {
    /// A door that comes towards the figure sweeps over where it stands, and one that stands
    /// open is out of its reach: it steps aside, or up to it, and back when the door is past.
    fn dodge(&self, opens: bool, wide: f64, feet: V3, leg: f64) -> Option<Dodge> {
        if self.reach <= 0.0 {
            return None;
        }
        let flat = |v: V3| [v[0], 0.0, v[2]];
        let shut = norm(flat(sub(self.handle, self.at)));
        let open = q_rot(q_axis_angle(self.axis, 90.0), shut);
        let from = flat(sub(feet, self.at));
        let (a, b) = (dot(from, shut), dot(from, open));
        let edge = q_rot(
            q_axis_angle(self.axis, wide),
            scale(shut, 0.92 * self.reach),
        );
        let clear = self.reach + 0.3 * leg;
        let (to, out, turn, back);
        if b > 0.0 {
            let r = len(from);
            if opens {
                if r >= clear - 0.03 * leg {
                    return None;
                }
                to = scale(from, clear / r.max(1e-9));
                (out, turn, back) = ((0.24, 0.48), (0.2, 0.76), (0.78, 0.98));
            } else {
                if r >= clear - 0.03 * leg && len(sub(edge, from)) < 0.9 * leg {
                    return None;
                }
                let half = (0.5 * wide).to_radians();
                to = scale(add(scale(shut, half.cos()), scale(open, half.sin())), clear);
                (out, turn, back) = ((0.02, 0.28), (0.34, 0.8), (0.76, 0.98));
            }
        } else {
            if opens || len(sub(edge, from)) < 0.9 * leg {
                return None;
            }
            // Into the doorway, and out of it backwards with the door.
            let a = a.clamp(0.35 * self.reach, 0.6 * self.reach);
            to = add(scale(shut, a), scale(open, 0.12 * leg));
            (out, turn, back) = ((0.02, 0.28), (0.34, 0.88), (0.42, 0.74));
        }
        let by = sub(to, from);
        (len(by) < 0.95 * leg).then_some(Dodge {
            by,
            out,
            turn,
            back,
        })
    }
}

/// Told so, or by its name.
pub(super) fn drawer(a: &Act) -> bool {
    let name = crate::lang::fold(a.object.as_deref().unwrap_or_default());
    a.drawer || name.contains("cekmece") || name.contains("drawer")
}

/// Where the hand of a figure at rest would go.
pub(super) fn handle(
    a: &Act,
    size: &Size,
    world: &M4,
    home: &M4,
    who: &Performer,
) -> Result<V3, String> {
    let feet = m_point(home, [who.hips[0], who.floor, who.hips[2]]);
    let unit = len(m_dir(home, [0.0, 1.0, 0.0]));
    let front = norm(m_dir(home, who.front));
    Ok(Hinge::find(a, size, world, feet, front, who.leg * unit)?.handle)
}

impl Plan {
    pub(super) fn swing(
        &mut self,
        glb: &Glb,
        a: &Act,
        (body, object, size): (usize, usize, &Size),
        (start, end, hand): (f64, f64, Option<usize>),
        zup: bool,
        (line, warnings): (usize, &mut Vec<String>),
    ) -> Result<(), String> {
        if a.limbs.arms.is_empty() {
            return Err("to open something it needs arms; name them with kollar=/arms=".into());
        }
        let opens = ACTIONS[a.action].names[0] == "ac";
        let mut who = performer(glb, &self.nodes, body, a, zup)?;
        who.span = end - start;
        let up = self.nodes[body].parent;
        let home = up.map_or(M_ID, |p| rest_world(&self.nodes, p));
        let leg = who.leg * len(m_dir(&home, [0.0, 1.0, 0.0]));
        let part = |x: f64| start + (end - start) * x;
        let now = self.swept(body, start);
        let feet = m_point(&now, m_point(&home, [who.hips[0], who.floor, who.hips[2]]));
        let rest = norm(m_dir(&home, who.front));
        let front = q_rot(heading(&now, rest), rest);
        // As the last one to turn it left it; the first to close it finds it open.
        let before = self.holds.iter().rev().find(|h| h.object == object);
        let before = before.and_then(|h| h.swing.as_ref());
        let first = before.is_none();
        let (hinge, shut, from) = match before {
            Some(s) if s.to != 0.0 => (s.hinge.clone(), s.shut, s.to),
            _ => {
                let shut = self.world_of(object, start);
                let h = Hinge::find(a, size, &shut, feet, front, leg)?;
                let from = if opens {
                    0.0
                } else {
                    a.angle.unwrap_or(h.wide)
                };
                (h, shut, from)
            }
        };
        let to = if opens {
            a.angle.unwrap_or(hinge.wide)
        } else {
            0.0
        };
        if hinge.slide.is_some() && to.max(from) > 1.35 * hinge.wide {
            return Err(format!(
                "a drawer opens by metres, and this one is only {:.2} deep",
                4.0 / 3.0 * hinge.wide
            ));
        }
        if (to - from).abs() < 1e-6 {
            let how = if opens { "open" } else { "shut" };
            return Err(format!("it is already {how}"));
        }
        let dodge = hinge.dodge(opens, to.max(from), feet, leg);
        let (grab, done) = dodge.as_ref().map_or(OPEN, |d| d.turn);
        let (grab, done) = (part(grab), part(done));
        if let Some(d) = &dodge {
            // As the figure sees it.
            let back = m_inverse(&m_mul(&now, &home)).unwrap_or(M_ID);
            who.aside = Some(Aside {
                by: m_dir(&back, d.by),
                out: d.out,
                back: d.back,
            });
            self.recast(line, &who);
        }
        let pose = hinge.turned(&shut, from);
        // Which of its faces the figure is at, as it stands now.
        let back = m_inverse(&shut).unwrap_or(M_ID);
        let seen = |p: V3| m_point(&pose, m_point(&back, p));
        let face = sub(seen(add(hinge.handle, hinge.face)), seen(hinge.handle));
        let near = if dot(sub(feet, seen(hinge.handle)), face) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let handle = match a.grip {
            Some(p) => to_file(p, zup),
            None => add(hinge.handle, scale(hinge.face, near)),
        };
        let mut grips = Vec::new();
        let two = a
            .both
            .unwrap_or(hinge.along.is_some() && a.grip.is_none() && hand.is_none());
        match hinge.along.filter(|_| two && who.arms.len() > 1) {
            Some(along) => {
                for (k, arm) in who.arms.iter().enumerate() {
                    let wide = dot(sub(arm.shoulder, who.hips), who.side()).abs();
                    let wide = (wide * leg / who.leg / len(along)).min(0.8);
                    let at = add(handle, scale(along, wide * arm.out));
                    grips.push((k, m_point(&back, at)));
                }
            }
            None => {
                // The hand on the handle's side, seen from where the figure stands.
                let side = cross(front, [0.0, 1.0, 0.0]);
                let aside = dot(sub(seen(handle), feet), side);
                let left = a.left
                    || if opens && a.pull != Some(true) {
                        hinge.left
                    } else {
                        aside < -0.05 * leg
                    };
                // Or the one that has no weapon in it.
                let k = hand.filter(|_| !a.left).unwrap_or(usize::from(!left));
                let k = k.min(who.arms.len() - 1);
                grips.push((k, m_point(&back, handle)));
            }
        }
        let hands = self.hands(a, body, &who, grips)?;
        // As deep as it takes to get there from where it stands then.
        let frame = m_mul(&self.swept(body, start), &home);
        let at = OPEN.0.max((grab - start) / (end - start));
        let back = m_inverse(&frame).unwrap_or(M_ID);
        let goals: Vec<(V3, V3, f64)> = hands
            .iter()
            .map(|h| {
                let arm = &who.arms[h.k];
                let joint = arm.elbow.unwrap_or(arm.hand);
                let long = len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint));
                (m_point(&back, m_point(&pose, h.grip)), arm.shoulder, long)
            })
            .collect();
        let low = who.low;
        // Nobody crouches for a door.
        let most = if hinge.reach > 0.0 { low.max(0.4) } else { 1.0 };
        for i in 0..=20 {
            who.low = low + (most - low) * f64::from(i) / 20.0;
            let body = who.pose(at).body;
            let there = |g: &(V3, V3, f64)| len(sub(m_point(&body, g.1), g.0)) <= 0.99 * g.2;
            if goals.iter().all(there) {
                break;
            }
        }
        if who.low != low {
            self.recast(line, &who);
        }
        if !opens && first {
            // It stands the way it is from the beginning of the clip.
            self.holds.push(Hold {
                body,
                object,
                who: who.clone(),
                both: true,
                mid: size.mid,
                real: size.real,
                unit: 1.0,
                hands: Vec::new(),
                start: f64::NEG_INFINITY,
                grab: f64::NEG_INFINITY,
                ready: f64::NEG_INFINITY,
                from: pose,
                carry: pose,
                taken: pose,
                end: None,
                hung: None,
                back: None,
                meet: None,
                swing: Some(Swing {
                    hinge: hinge.clone(),
                    shut,
                    from,
                    to: from,
                    begin: start,
                    done: start,
                    let_go: (start, start),
                }),
                upright: false,
                shield: false,
                shoulder: false,
                wrists: Vec::new(),
            });
        }
        let mut swing = Swing {
            hinge,
            shut,
            from,
            to,
            begin: grab,
            done,
            let_go: (done, end),
        };
        // Lets go when it turns out of reach.
        let n = 60;
        let reaches = |t: f64| {
            let m = m_mul(&self.swept(body, t), &home);
            hands.iter().all(|h| {
                let arm = &who.arms[h.k];
                let joint = arm.elbow.unwrap_or(arm.hand);
                let long = len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint));
                let far = sub(m_point(&swing.at(t), h.grip), m_point(&m, arm.shoulder));
                len(far) <= 1.06 * long * leg / who.leg
            })
        };
        // (At first it may be at its fingertips, coming closer.)
        let last = (0..=n)
            .map(|i| grab + (done - grab) * f64::from(i) / f64::from(n))
            .skip_while(|&t| t < part(0.6) && !reaches(t))
            .take_while(|&t| reaches(t))
            .last()
            .unwrap_or(grab);
        swing.let_go = (last, (last + 0.25 * (end - start)).min(end));
        // It must not come through the figure.
        let belly = who.shape.iter().filter(|p| p.0.is_none());
        let thick = belly
            .map(|p| dot(sub(p.1, who.hips), who.front))
            .fold(0.0, f64::max)
            * leg
            / who.leg;
        let hits = (0..=n).any(|i| {
            let t = start + (end - start) * f64::from(i) / f64::from(n);
            let m = swing.at(t);
            let hips = m_point(&m_mul(&self.swept(body, t), &home), who.hips);
            let Some(back) = m_inverse(&m) else {
                return false;
            };
            let p = m_point(&back, hips);
            let near = std::array::from_fn(|k| {
                p[k].clamp(size.mid[k] - size.half[k], size.mid[k] + size.half[k])
            });
            len(sub(m_point(&m, near), hips)) < 0.9 * thick
        });
        if hits {
            warnings.push(format!(
                "line {line}: '{}' goes through the figure as it moves; have it stand further back, or beside a door that comes towards it",
                a.object.as_deref().unwrap_or_default()
            ));
        }
        self.holds.push(Hold {
            body,
            object,
            who,
            both: true,
            mid: size.mid,
            real: size.real,
            unit: 1.0,
            hands,
            start,
            grab,
            ready: grab,
            from: pose,
            carry: pose,
            taken: pose,
            end: None,
            hung: None,
            back: None,
            meet: None,
            swing: Some(swing),
            upright: false,
            shield: false,
            shoulder: false,
            wrists: Vec::new(),
        });
        Ok(())
    }
}
