// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A bow at work (`ok-at ok eda`): one hand holds it out, the other brings an arrow from the
//! quiver to the string, draws and lets go. The arrow flies and stays where it hits; the two
//! halves of the string (`tut yay, kiriş=ust alt`) follow the hand and spring back.

use super::*;
use crate::act::ARROW;

/// Parts of `ok-at`: the hand is at the arrow, at the string, has drawn, lets go.
const REACHES: f64 = 0.14;
const NOCKS: f64 = 0.36;
const DRAWN: f64 = 0.58;
const LOOSES: f64 = 0.7;

/// Half of a bow's string.
#[derive(Debug)]
pub(in crate::anim) struct Cord {
    node: usize,
    bow: usize,
    /// How it stands as the bow sees it, and its two ends as it sees itself: the one on the bow
    /// and the one at the middle of the string.
    rel: M4,
    fixed: V3,
    middle: V3,
}

/// An arrow from the quiver to where it sticks.
#[derive(Debug)]
pub(in crate::anim) struct Shot {
    arrow: usize,
    body: usize,
    bow: usize,
    /// The hand that draws: its part, and where the hand is on it.
    hand: (usize, V3),
    /// The arrow's ends as it sees itself.
    tail: V3,
    tip: V3,
    /// Carried along with the body until it is taken.
    quiver: bool,
    /// Taken, on the string, let go, there.
    times: [f64; 4],
    /// How it stands as it is let go and where it arrives.
    from: M4,
    to: M4,
    /// What it sticks in: a figure's body, or a thing.
    sticks: Option<(usize, M4)>,
}

/// A thing of its own size, turned and placed so that one point of it is there and another lies
/// that way.
fn laid(m: &M4, own: (V3, V3), at: V3, way: V3) -> M4 {
    let (_, q, s) = m_decompose(m);
    let now = norm(q_rot(q, mul(s, sub(own.1, own.0))));
    let q = q_norm(q_mul(turn_to(now, norm(way)), q));
    m_trs(sub(at, q_rot(q, mul(s, own.0))), q, s)
}

/// The two ends of a long thing as it sees itself.
fn tips(s: &Size) -> (V3, V3) {
    let k = s.order()[0];
    let mut e = [0.0; 3];
    e[k] = s.half[k];
    (sub(s.mid, e), add(s.mid, e))
}

impl Plan {
    pub(super) fn add_cords(&mut self, glb: &Glb, a: &Act, bow: usize) -> Result<(), String> {
        let Some(names) = &a.string else {
            return Ok(());
        };
        let world = rest_world(&self.nodes, bow);
        let back = m_inverse(&world).ok_or("the bow has no size")?;
        let middle = m_point(
            &world,
            size(glb, &self.nodes, bow).map_or([0.0; 3], |s| s.mid),
        );
        for name in names {
            let node = find_node(&self.nodes, name)?;
            if self.cords.iter().any(|c| c.node == node) {
                continue;
            }
            if node == bow || self.holds.iter().any(|h| h.object == node) {
                return Err(format!("'{name}' cannot be the string: it is held itself"));
            }
            if self.is_figure(node) {
                return Err(format!(
                    "'{name}' cannot be the string: it is a figure or a part of one"
                ));
            }
            let s = size(glb, &self.nodes, node).ok_or(format!("'{name}' has no shape"))?;
            let m = rest_world(&self.nodes, node);
            let (p, q) = tips(&s);
            let far = |p: V3| len(sub(m_point(&m, p), middle));
            let (fixed, middle) = if far(p) > far(q) { (p, q) } else { (q, p) };
            self.cords.push(Cord {
                node,
                bow,
                rel: m_mul(&back, &m),
                fixed,
                middle,
            });
        }
        Ok(())
    }

    /// Where half a string is.
    pub(super) fn cord_at(&self, ni: usize, t: f64) -> Option<M4> {
        let c = self.cords.iter().find(|c| c.node == ni)?;
        let m = m_mul(&self.thing_at(c.bow, t), &c.rel);
        let shot = self
            .shots
            .iter()
            .rev()
            .find(|s| s.bow == c.bow && s.times[1] <= t);
        let Some(s) = shot else { return Some(m) };
        let rest = m_point(&m, c.middle);
        let drawn = |t: f64| {
            let m = m_mul(&self.thing_at(c.bow, t), &c.rel);
            sub(self.drawing(s, t), m_point(&m, c.middle))
        };
        let by = if t <= s.times[2] {
            drawn(t)
        } else {
            // Springs back, and a little over.
            let x = (t - s.times[2]) / 0.05;
            scale(drawn(s.times[2]), (-1.2 * x).exp() * (2.2 * x).cos())
        };
        let (end, mid) = (m_point(&m, c.fixed), add(rest, by));
        // Longer as it is drawn.
        let (_, _, size) = m_decompose(&m);
        let k = (0..3)
            .max_by(|&a, &b| {
                let d = sub(c.middle, c.fixed);
                (d[a] * size[a]).abs().total_cmp(&(d[b] * size[b]).abs())
            })
            .unwrap_or(2);
        let mut long = [1.0; 3];
        long[k] = len(sub(mid, end)) / len(sub(rest, end)).max(1e-9);
        let m = m_mul(&m, &m_trs([0.0; 3], QI, long));
        Some(laid(&m, (c.fixed, c.middle), end, sub(mid, end)))
    }

    /// A body that does something in this clip, or one of its limbs.
    fn is_figure(&self, i: usize) -> bool {
        let of = |tr: &Track| {
            let mut all = tr.moves.iter().chain(&tr.rots).chain(&tr.over);
            all.any(|s| s.performer.is_some() || s.body.is_some())
        };
        self.tracks.iter().any(|(k, tr)| *k == i && of(tr))
    }

    /// Where a thing is, held or not.
    fn thing_at(&self, i: usize, t: f64) -> M4 {
        self.held_at(i, t).unwrap_or_else(|| self.world_of(i, t))
    }

    fn drawing(&self, s: &Shot, t: f64) -> V3 {
        m_point(&self.world_of(s.hand.0, t), s.hand.1)
    }

    /// Where an arrow is.
    pub(super) fn arrow_at(&self, ni: usize, t: f64) -> Option<M4> {
        let s = self.shots.iter().find(|s| s.arrow == ni)?;
        let rest = rest_world(&self.nodes, ni);
        let carried = |t: f64| {
            if s.quiver {
                m_mul(&self.swept(s.body, t), &rest)
            } else {
                rest
            }
        };
        let [takes, nocks, looses, there] = s.times;
        if t <= takes {
            return Some(carried(t));
        }
        if t <= looses {
            // Its tail in the hand, over the bow from when it is on the string.
            let at = self.drawing(s, t);
            let m = carried(t);
            let own = (s.tail, s.tip);
            let grip = self.bow_grip(s, t);
            let was = laid(&m, own, at, sub(m_point(&m, s.tip), m_point(&m, s.tail)));
            let on = laid(&m, own, at, sub(grip, at));
            let x = smooth(t, takes + 0.3 * (nocks - takes), nocks);
            return Some(mix(&was, &on, x, s.tail));
        }
        if t < there {
            return Some(mix(&s.from, &s.to, (t - looses) / (there - looses), s.tip));
        }
        Some(match &s.sticks {
            Some((i, rel)) => m_mul(&self.thing_at(*i, t), rel),
            None => s.to,
        })
    }

    /// Where the arrow lies on the bow.
    fn bow_grip(&self, s: &Shot, t: f64) -> V3 {
        let h = self
            .holds
            .iter()
            .find(|h| h.object == s.bow && h.meet.is_none());
        let grip = h.map_or([0.0; 3], |h| h.hands[0].grip);
        m_point(&self.thing_at(s.bow, t), grip)
    }

    pub(super) fn add_shot(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        other: Option<&Motion>,
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let name = a.object.as_deref().unwrap_or_default();
        let body = find_node(&self.nodes, &m.node)?;
        let (arrow, s) = thing(glb, &self.nodes, a)?;
        if self.shots.iter().any(|s| s.arrow == arrow) {
            return Err(format!("'{name}' is shot already; make one for each shot"));
        }
        let mut who = performer(glb, &self.nodes, body, a, zup)?;
        let held = |h: &&Hold| h.body == body && h.upright && h.end.is_none() && !h.both;
        let Some(hold) = self.holds.iter().rev().find(held) else {
            return Err("it needs a bow in its hand first: tut yay, yay, elde".into());
        };
        if who.arms.len() < 2 {
            return Err("to draw a bow it needs two arms".into());
        }
        let (bow, grip, holds) = (hold.object, hold.hands[0].grip, hold.hands[0].k);
        if arrow == bow || self.cords.iter().any(|c| c.node == arrow) {
            return Err(format!("'{name}' is the bow itself; name an arrow"));
        }
        if self.holds.iter().any(|h| h.object == arrow) {
            return Err(format!(
                "'{name}' is in a hand already; ok-at takes it from the quiver by itself"
            ));
        }
        if self.is_figure(arrow) {
            return Err(format!(
                "'{name}' is a figure or a part of one, not an arrow"
            ));
        }
        let draws = 1 - holds;
        if a.left != (holds == 1) {
            // The other way round for a bow in the right hand.
            let cast = self.cast(m.line);
            if let Some(mut p) = cast {
                p.left = holds == 1;
                self.recast(m.line, &p);
            }
            who.left = holds == 1;
        }
        let end = m.end.unwrap_or(m.start + ACTIONS[a.action].seconds);
        let part = |x: f64| m.start + (end - m.start) * x;
        let home = {
            let up = self.nodes[body].parent;
            up.map_or(M_ID, |p| rest_world(&self.nodes, p))
        };
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let leg = who.leg * unit;
        let up = [0.0, 1.0, 0.0];
        // From a saddle: as it is when the arrow goes.
        let looses = part(LOOSES);
        let rides = self.seated(body, looses);
        let now = m_mul(&rides.unwrap_or_else(|| self.swept(body, m.start)), &home);
        let ahead = norm(m_dir(&now, who.front));
        let side = norm(m_dir(&now, who.side()));
        let shoulder = |k: usize| m_point(&now, who.arms[k].shoulder);
        let arm = {
            let arm = &who.arms[holds];
            let joint = arm.elbow.unwrap_or(arm.hand);
            unit * (len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint)))
        };
        // Level with the chin, in the middle.
        let chest = add(
            scale(add(shoulder(0), shoulder(1)), 0.5),
            scale(up, 0.1 * leg),
        );
        let there = looses + ARROW;
        let misses = match other.map(|o| &o.kind) {
            Some(Kind::Act(b)) => strike::DODGES.contains(&ACTIONS[b.action].names[0]),
            _ => a.at.is_some() && other.is_none(),
        };
        let mut sticks = None;
        let aim = match &a.at {
            Some(to) => {
                let to = find_node(&self.nodes, to)?;
                let seen = match other {
                    Some(o) if misses => o.start,
                    _ => there,
                };
                let shield = self.shield_of(to, there).filter(|_| !misses);
                sticks = (!misses).then_some(shield.unwrap_or(to));
                let i = shield.unwrap_or(to);
                let s = size(glb, &self.nodes, i);
                let mid = s.map_or([0.0; 3], |s| s.mid);
                let high = match shield {
                    Some(_) => 0.0,
                    None => 0.1 * leg,
                };
                add(m_point(&self.thing_at(i, seen), mid), scale(up, high))
            }
            None => match a.toss {
                Some(to) => {
                    let floor = m_point(&now, [who.hips[0], who.floor, who.hips[2]]);
                    add(floor, to_file(to, zup))
                }
                None => add(chest, scale(ahead, 8.0 * leg)),
            },
        };
        let way = norm(sub(aim, chest));
        let turns = self.turn_to_it(m.line, (body, norm(m_dir(&home, who.front))), way, looses);
        if !turns && dot(norm([way[0], 0.0, way[2]]), ahead) < 0.7 {
            let at = a.at.as_deref().unwrap_or("where it shoots");
            let (by, on) = a
                .names
                .clone()
                .map_or_else(|| (m.node.clone(), at.to_string()), |(by, on, _)| (by, on));
            warnings.push(format!(
                "line {}: '{by}' does not face '{on}'; turn it with a walk, or say which way it is made with yön=/dir=",
                m.line
            ));
        }
        // Which end of the arrow is which: it stands in the quiver tip down.
        let world = rest_world(&self.nodes, arrow);
        let (p, q) = tips(&s);
        let (pw, qw) = (m_point(&world, p), m_point(&world, q));
        let hips = m_point(&home, who.hips);
        let d = sub(pw, qw);
        let first = if d[1].abs() > 0.5 * len(d) {
            d[1] > 0.0
        } else {
            len(sub(pw, hips)) < len(sub(qw, hips))
        };
        let (tail, tip) = if first { (p, q) } else { (q, p) };
        let long = len(d);
        let nock = m_point(&world, tail);
        let quiver = len(sub(nock, m_point(&home, who.arms[draws].shoulder))) < 1.1 * arm;
        if !quiver {
            warnings.push(format!(
                "line {}: '{name}' is out of reach; make it on the figure's back, tail up by the shoulder",
                m.line
            ));
        }
        // The bow out ahead, the hand from the string to the chin.
        let out = add(chest, scale(way, 0.97 * arm + 0.1 * leg));
        let brace = self.cords.iter().find(|c| c.bow == bow);
        let brace = brace.map_or(0.16 * leg, |c| {
            let m = rest_world(&self.nodes, bow);
            let mid = m_point(&m_mul(&m, &c.rel), c.middle);
            dot(sub(m_point(&m, grip), mid), norm(m_dir(&home, who.front))).abs()
        });
        let right = if holds == 1 { -1.0 } else { 1.0 };
        let deep = (0.97 * arm + 0.02 * leg).min(0.97 * long);
        let chin = add(sub(out, scale(way, deep)), scale(side, 0.03 * leg * right));
        let string = sub(out, scale(way, brace));
        let taken = if quiver {
            let at = m_point(&self.swept(body, part(REACHES)), nock);
            let with = self.carried(body, part(REACHES), looses);
            with.map_or(at, |w| m_point(&w, at))
        } else {
            add(shoulder(draws), scale(up, 0.1 * leg))
        };
        let over = add(
            add(shoulder(draws), scale(up, 0.62 * arm)),
            add(scale(ahead, 0.3 * arm), scale(side, 0.25 * arm * right)),
        );
        let last = a.limbs.elbows.get(draws).unwrap_or(&a.limbs.arms[draws]);
        let last = find_node(&self.nodes, last)?;
        let back = m_inverse(&rest_world(&self.nodes, last)).unwrap_or(M_ID);
        let own = m_point(&back, m_point(&home, who.arms[draws].hand));
        for (k, on, off, path) in [
            (
                holds,
                (part(0.06), part(0.32)),
                (part(0.8), end),
                vec![(part(0.0), out)],
            ),
            (
                draws,
                (m.start, part(REACHES)),
                (looses + 0.1, part(0.94)),
                vec![
                    (part(REACHES), taken),
                    // Up over the shoulder and round to the front.
                    (part(0.22), over),
                    (part(NOCKS), string),
                    (part(0.4), string),
                    (part(DRAWN), chin),
                    (looses, chin),
                    (looses + 0.12, sub(chin, scale(way, 0.12 * leg))),
                ],
            ),
        ] {
            let hands = self.hands(a, body, &who, vec![(k, [0.0; 3])])?;
            self.holds.push(Hold {
                meet: Some(Meet {
                    path,
                    then: rides.map(|_| looses),
                    ..Meet::new((body, body), on, off)
                }),
                ..Hold::empty(body, who.clone(), hands, on)
            });
        }
        self.shots.push(Shot {
            arrow,
            body,
            bow,
            hand: (last, own),
            tail,
            tip,
            quiver,
            times: [part(REACHES), part(NOCKS), looses, there],
            from: world,
            to: world,
            sticks: None,
        });
        let from = self.arrow_at(arrow, looses).unwrap_or(world);
        let start = m_point(&from, tip);
        let mut to = aim;
        if misses {
            // On past whoever is not there any more, and into the ground.
            let d = sub(aim, start);
            let floor = m_point(&now, [0.0, who.floor, 0.0])[1];
            to = add(aim, scale(d, 1.2));
            to[1] = floor;
        }
        let flies = if misses {
            sub(to, start)
        } else {
            sub(aim, start)
        };
        // A little way in.
        let to = add(to, scale(norm(flies), 0.12 * long));
        let lands = laid(&from, (tip, tail), to, scale(flies, -1.0));
        let shot = self.shots.len() - 1;
        if let Some(i) = sticks {
            let m = self.thing_at(i, there);
            let rel = m_mul(&m_inverse(&m).unwrap_or(M_ID), &lands);
            self.shots[shot].sticks = Some((i, rel));
        }
        if misses {
            self.shots[shot].times[3] = looses + ARROW * 2.2;
        }
        (self.shots[shot].from, self.shots[shot].to) = (from, lands);
        if let Some(other) = other {
            self.add_hit(ACTIONS[a.action].names[1], a, other);
        }
        Ok(())
    }

    /// The shield a figure holds up at that moment.
    pub(super) fn shield_of(&self, body: usize, t: f64) -> Option<usize> {
        let up = |h: &&Hold| {
            h.body == body && h.shield && h.grab <= t && h.end.as_ref().is_none_or(|e| t < e.start)
        };
        let h = self.holds.iter().rev().find(up)?;
        let (_, tr) = self.tracks.iter().find(|(i, _)| *i == body)?;
        let raised = tr.moves.iter().chain(&tr.over).any(|s| {
            let acts =
                matches!(&s.kind, Kind::Act(a) if ACTIONS[a.action].names[0] == "kalkanla-savun");
            acts && s.start <= t && t <= s.end
        });
        raised.then_some(h.object)
    }

    /// Who plays the move on a line of the script.
    pub(super) fn cast(&self, line: usize) -> Option<Performer> {
        let all = self.tracks.iter();
        let mut all = all.flat_map(|(_, t)| t.moves.iter().chain(&t.over));
        match all.find(|s| s.line == line)?.performer.as_deref()? {
            Show::Person(p) => Some(p.clone()),
            Show::Beast(_) => None,
        }
    }

    pub(super) fn bow_nodes(&self) -> Vec<usize> {
        let cords = self.cords.iter().map(|c| c.node);
        cords.chain(self.shots.iter().map(|s| s.arrow)).collect()
    }

    /// When the last arrow is where it goes, and a while to see it there.
    pub(super) fn shot_there(&self) -> f64 {
        self.shots
            .iter()
            .map(|s| s.times[3] + 0.3)
            .fold(0.0, f64::max)
    }

    pub(super) fn bow_times(&self) -> Vec<f64> {
        let mut out: Vec<f64> = self.shots.iter().flat_map(|s| s.times).collect();
        // The string swings fast.
        let springs = self
            .shots
            .iter()
            .flat_map(|s| (1..12).map(move |k| s.times[2] + 0.015 * f64::from(k)));
        out.extend(springs.filter(|_| !self.cords.is_empty()));
        out
    }
}

/// A point that flows from place to place.
pub(super) fn along(path: &[(f64, V3)], t: f64) -> V3 {
    let [(first, p), .., (last, q)] = path else {
        return path[0].1;
    };
    if t <= *first || t >= *last {
        return if t <= *first { *p } else { *q };
    }
    let times: Vec<f64> = path.iter().map(|p| p.0).collect();
    std::array::from_fn(|k| crate::act::through(&times, &|i| path[i].1[k], t))
}
