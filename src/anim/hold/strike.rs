// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! A blow meant for someone (`vur eda`, `tekme eda`, `ittir eda`): the fist, foot or hands go to
//! where the other one's body is when it lands. What that one does about it is a move of its own
//! (see `lang::answer_blows`).

use super::*;

pub(super) const DODGES: [&str; 2] = ["siyril", "comel"];

/// A blade in one hand: which hold it is, where it is held, how long it is from there to its far
/// end (as it sees itself, and in the scene).
struct Blade {
    hold: usize,
    k: usize,
    own: V3,
    long: f64,
}

impl Plan {
    /// Tells the engine when a blow lands; one that the other dodges does not.
    pub(super) fn add_hit(&mut self, what: &str, a: &Act, other: &Motion) {
        let names = match &other.kind {
            Kind::Act(b) => ACTIONS[b.action].names,
            Kind::Beast(b) => match &b.doing {
                BeastDoing::Act(b) => beast::ACTIONS[b.action].names,
                _ => return,
            },
            _ => return,
        };
        let Some((by, on, at)) = a.names.as_ref().filter(|_| !DODGES.contains(&names[0])) else {
            return;
        };
        self.hits.push(json!({
            "time": short(*at), "by": by, "on": on, "move": what, "answer": match names[0] {
                "ol" => "fall",
                "kalkanla-savun" | "kilicla-savun" => "block",
                _ => names[1],
            },
        }));
    }

    pub(super) fn add_strike(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        other: Option<&Motion>,
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let action = &ACTIONS[a.action];
        let name = action.names[0];
        let body = find_node(&self.nodes, &m.node)?;
        let (by, on_whom, hit) = a.names.clone().unwrap_or_default();
        let end = m.end.unwrap_or(m.start + action.seconds);
        let part = |x: f64| m.start + (end - m.start) * x;
        let blade = if ["savur", "sapla"].contains(&name) {
            self.blade_of(glb, body, m.start)
        } else {
            None
        };
        let front = front_of(a.dir, zup);
        if let Some(b) = blade.as_ref().filter(|_| name == "sapla") {
            let wrist = Wrist {
                on: (part(0.04), part(0.26)),
                off: (part(0.66), part(0.98)),
                then: m.start,
                own: b.own,
                way: front,
            };
            self.holds[b.hold].wrists.push(wrist);
        }
        // It misses, or is for nobody.
        let Some(other) = other else { return Ok(()) };
        let to = find_node(&self.nodes, a.object.as_deref().unwrap_or_default())?;
        let (answer, b) = match &other.kind {
            Kind::Act(b) => (ACTIONS[b.action].names, Some(b)),
            _ => ([""; 2].as_slice(), None),
        };
        let misses = DODGES.contains(&answer[0]);
        let who = performer(glb, &self.nodes, body, a, zup)?;
        if name == "tekme" && who.legs.is_empty() {
            return Err("to kick someone it needs legs; name them with bacaklar=/legs=".into());
        }
        if name != "tekme" && who.arms.is_empty() {
            return Err(format!(
                "to {} someone it needs arms; name them with kollar=/arms=",
                action.names[1]
            ));
        }
        self.add_hit(action.names[1], a, other);
        let frame = |i: usize| {
            let up = self.nodes[i].parent;
            up.map_or(M_ID, |p| rest_world(&self.nodes, p))
        };
        let home = frame(body);
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let leg = who.leg * unit;
        // The other one's body and head as made, in the scene.
        let corners = |m: &M4, (lo, hi): (V3, V3)| -> Vec<V3> {
            let at = |c: usize| [0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] });
            (0..8).map(|c| m_point(m, at(c))).collect()
        };
        let trunk = node_bounds(glb, &self.nodes, to).ok_or("it has no shape to hit")?;
        let trunk = corners(&frame(to), trunk);
        let head = match b.and_then(|b| b.limbs.head.as_ref()) {
            Some(h) => {
                let h = find_node(&self.nodes, h)?;
                node_bounds(glb, &self.nodes, h).map(|b| corners(&frame(h), b))
            }
            None => None,
        };
        let range = |c: &[V3], d: V3| {
            let all = c.iter().map(|&p| dot(p, d));
            all.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
        };
        let up = [0.0, 1.0, 0.0];
        let ahead = norm(m_dir(&home, who.front));
        let hips = m_point(&home, who.hips);
        // From the one struck to the striker, as the one struck sees it at rest.
        let centre = scale(trunk.iter().fold([0.0; 3], |s, &p| add(s, p)), 0.125);
        // Aimed at where that one was, if it is gone by then.
        let seen = if misses { other.start } else { hit };
        let there = self.swept(to, seen);
        let here = m_point(&self.swept(body, hit), hips);
        let d = sub(here, m_point(&there, centre));
        let way = m_dir(&m_inverse(&there).unwrap_or(M_ID), [d[0], 0.0, d[2]]);
        let way = norm([way[0], 0.0, way[2]]);
        let aside = cross(way, up);
        let on = |c: &[V3], high: f64, out: f64| {
            let (lo, hi) = range(c, up);
            let (l, r) = range(c, aside);
            add(
                add(
                    scale(way, range(c, way).1),
                    scale(aside, 0.5 * (l + r) + out),
                ),
                scale(up, lo + high * (hi - lo)),
            )
        };
        let rides = self.turn_to_it(m.line, (body, ahead), scale(d, -1.0), hit);
        if !misses && !rides && !self.looks(body, ahead, scale(d, -1.0), hit) {
            warnings.push(format!(
                    "line {}: '{}' does not face '{}'; turn it with a walk, or say which way it is made with yön=/dir=",
                    m.line, by, on_whom
                ));
        }
        let short_of;
        if name == "dipcik" {
            // The stance takes the stock there (or the fists go, with nothing in them).
            let at = match &head {
                Some(h) => on(h, 0.3, 0.0),
                None => on(&trunk, 0.85, 0.0),
            };
            let at = m_point(&there, at);
            let from = m_point(&self.swept(body, hit), m_point(&home, who.arms[0].shoulder));
            short_of = len([at[0] - from[0], 0.0, at[2] - from[2]]) - 1.05 * leg;
            self.butts.push((m.line, at));
        } else if name == "tekme" {
            let k = usize::from(!a.left).min(who.legs.len() - 1);
            let l = &who.legs[k];
            // The foot as the table has it, and as far and high as the other's belly.
            let goal = m_point(&there, on(&trunk, 0.12, 0.0));
            let foot = m_point(&self.swept(body, m.start), m_point(&home, l.foot));
            let far = len([goal[0] - foot[0], 0.0, goal[2] - foot[2]]) / leg - 0.12;
            let floor = m_point(&home, [0.0, who.floor, 0.0])[1];
            let high = (goal[1] - floor) / leg;
            short_of = (far - 1.06).max(0.0) * leg;
            let line = self
                .tracks
                .iter()
                .flat_map(|(_, t)| t.moves.iter().chain(&t.over));
            let cast = line
                .filter(|s| s.line == m.line)
                .find_map(|s| s.performer.clone());
            if let Some(Show::Person(p)) = cast.as_deref() {
                let mut p = p.clone();
                p.kick = (
                    (far / 0.98).clamp(0.45, 1.08),
                    (high / 0.95).clamp(0.3, 1.2),
                );
                self.recast(m.line, &p);
            }
        } else if ["savur", "sapla"].contains(&name) {
            // Where the edge (or the point) goes, as the other one's body sees it at rest.
            let back = m_inverse(&there).unwrap_or(M_ID);
            let shield = self.shield_of(to, hit).and_then(|i| {
                let s = size(glb, &self.nodes, i)?;
                let m = self.held_at(i, hit)?;
                let (_, q, _) = m_decompose(&m);
                let d = norm([d[0], 0.0, d[2]]);
                // A cut comes down on its upper edge.
                let high = if name == "savur" { s.along(q, up) } else { 0.0 };
                let face = add(m_point(&m, s.mid), scale(d, s.along(q, d)));
                Some(add(face, scale(up, high)))
            });
            let parry = (answer[0] == "kilicla-savun")
                .then(|| self.blade_of(glb, to, hit))
                .flatten()
                .and_then(|b| {
                    let h = &self.holds[b.hold];
                    let m = self.held_at(h.object, hit)?;
                    let p = add(h.hands[0].grip, scale(b.own, 0.5));
                    Some(m_point(&m, p))
                });
            let goal = match (shield.or(parry).filter(|_| !misses), &head) {
                (Some(p), _) => m_point(&back, p),
                (None, Some(h)) if answer[0] == "savun" || misses && name == "savur" => add(
                    on(h, 0.25, 0.0),
                    scale(way, if misses { 0.0 } else { 0.28 * leg }),
                ),
                _ => on(&trunk, if name == "savur" { 0.85 } else { 0.6 }, 0.0),
            };
            let blocked = ["savun", "kalkanla-savun", "kilicla-savun"].contains(&answer[0]);
            let k = blade
                .as_ref()
                .map_or(usize::from(!a.left).min(who.arms.len() - 1), |b| b.k);
            let arm = &who.arms[k];
            let joint = arm.elbow.unwrap_or(arm.hand);
            let long = unit * (len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint)));
            let mut from = m_point(&self.swept(body, hit), m_point(&home, arm.shoulder));
            let at = m_point(&there, goal);
            // Level for a thrust; for a cut it comes down from a little above.
            let level = norm([at[0] - from[0], 0.0, at[2] - from[2]]);
            let down = at[1] - from[1];
            let lies = if rides || down < -0.5 * leg {
                // Down at someone on foot.
                norm(sub(at, from))
            } else if name == "sapla" {
                level
            } else {
                norm(add(level, scale(up, 0.45)))
            };
            let blade_long = blade.as_ref().map_or(0.0, |b| b.long);
            if name == "sapla" {
                // Steps in only as far as there is room for the blade.
                let room = dot(sub(at, from), level);
                let over = 0.6 * long + 0.94 * blade_long - room;
                if let Some(mut p) = self.cast(m.line).filter(|_| over > 0.0) {
                    p.lunge = (1.0 - over / (0.22 * leg)).max(-0.5);
                    p.kick.0 = p.lunge.max(0.1);
                    self.recast(m.line, &p);
                }
                from = m_point(&self.swept(body, hit), m_point(&home, arm.shoulder));
                if dot(sub(at, from), level) < 0.05 * long + 0.94 * blade_long {
                    warnings.push(format!(
                        "line {}: '{by}' stands too close to '{on_whom}' for a blade this long; have it step back",
                        m.line
                    ));
                }
            }
            let hand = |f: f64| sub(at, scale(lies, f * blade_long));
            let far = |f: f64| len(sub(hand(f), from));
            // With the far end of the blade, or nearer to the hand where there is no room.
            let (most, least) = if name == "sapla" {
                if shield.is_some() {
                    (1.0, 1.0)
                } else {
                    (0.94, 0.94)
                }
            } else {
                (0.85, 0.3)
            };
            let room = |f: &f64| far(*f) >= 0.55 * long && dot(sub(hand(*f), from), level) > 0.0;
            let f = (0..=20)
                .map(|i| most + (least - most) * f64::from(i) / 20.0)
                .find(room)
                .unwrap_or(least);
            short_of = far(most) - long;
            let f = if short_of > 0.0 { most } else { f };
            let grips = vec![(k, m_point(&back, hand(f)))];
            let mut path = Vec::new();
            if misses && name == "savur" {
                // Right on through the air over there.
                let across = scale(norm(m_dir(&home, who.side())), -who.arms[k].out * leg);
                path = vec![(hit, hand(f)), (part(0.68), add(hand(f), across))];
            }
            let (on, off) = if blocked {
                ((part(0.28), hit), (part(0.68), part(0.96)))
            } else if !path.is_empty() {
                ((part(0.28), hit), (part(0.66), part(0.92)))
            } else if name == "sapla" {
                ((part(0.28), hit), (part(0.58), part(0.8)))
            } else {
                ((part(0.28), hit), (part(0.53), part(0.7)))
            };
            let hands = self.hands(a, body, &who, grips)?;
            self.holds.push(Hold {
                meet: Some(Meet {
                    struck: Some((to, if misses { other.start } else { hit })),
                    path,
                    ..Meet::new((body, to), on, off)
                }),
                ..Hold::empty(body, who, hands, on)
            });
            if let Some(b) = blade.filter(|_| name == "savur") {
                // Which way that is for the body as it was made.
                let now = m_inverse(&self.swept(body, m.start)).unwrap_or(M_ID);
                let way = norm(m_dir(&now, lies));
                self.holds[b.hold].wrists.push(Wrist {
                    on,
                    off,
                    then: m.start,
                    own: b.own,
                    way,
                });
            }
        } else {
            let both = name != "vur" && who.arms.len() > 1;
            let shoulder = |k: usize| m_point(&home, who.arms[k].shoulder);
            let wide = 0.5 * len(sub(shoulder(0), shoulder(who.arms.len() - 1)));
            let grips: Vec<(usize, V3)> = if both {
                let high = if name == "ittir" { 0.68 } else { 0.86 };
                // Its left is their right.
                let at = |k: usize| on(&trunk, high, -0.6 * wide * who.arms[k].out);
                (0..2).map(|k| (k, at(k))).collect()
            } else {
                let k = usize::from(!a.left).min(who.arms.len() - 1);
                let at = match &head {
                    Some(h) => on(h, 0.25, 0.0),
                    None => on(&trunk, 0.8, 0.0),
                };
                // Against the arms held up in front of it.
                let guard = if answer[0] == "savun" { 0.3 * leg } else { 0.0 };
                vec![(k, add(at, scale(way, guard)))]
            };
            let arm = &who.arms[grips[0].0];
            let joint = arm.elbow.unwrap_or(arm.hand);
            let long = unit * (len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint)));
            let from = m_point(&self.swept(body, hit), shoulder(grips[0].0));
            short_of = len(sub(m_point(&there, grips[0].1), from)) - long;
            let (on, off, until) = match name {
                "vur" => ((part(0.25), hit), (part(0.52), part(0.78)), seen),
                "ittir" => ((part(0.2), hit), (part(0.56), part(0.8)), part(0.6)),
                // It holds on as the other one starts to get in.
                "iceri-cek" => ((part(0.12), hit), (part(0.7), part(0.92)), part(0.75)),
                _ => (
                    (part(0.06), part(0.24)),
                    (part(0.58), part(0.76)),
                    part(0.8),
                ),
            };
            let hands = self.hands(a, body, &who, grips)?;
            self.holds.push(Hold {
                meet: Some(Meet {
                    struck: Some((to, until)),
                    ..Meet::new((body, to), on, off)
                }),
                ..Hold::empty(body, who, hands, on)
            });
        }
        // Sitting, it leans over to whoever is beside it.
        let slack = if rides { 0.3 } else { 0.1 };
        if short_of > slack * leg && !misses {
            warnings.push(format!(
                "line {}: '{}' stands {short_of:.2} too far from '{}' to hit; have it come closer",
                m.line, by, on_whom
            ));
        }
        Ok(())
    }

    /// In a saddle the upper body turns to whoever it is for; says whether it can.
    pub(super) fn turn_to_it(
        &mut self,
        line: usize,
        (body, front): (usize, V3),
        d: V3,
        t: f64,
    ) -> bool {
        let Some(m) = self.seated(body, t) else {
            return false;
        };
        let now = m_dir(&m, front);
        let angle = |v: V3| (-v[2]).atan2(v[0]).to_degrees();
        let by = angle(d) - angle(now);
        let by = by - 360.0 * (by / 360.0).round();
        if let Some(mut p) = self.cast(line) {
            p.twist = by.clamp(-70.0, 90.0);
            self.recast(line, &p);
        }
        (-110.0..=130.0).contains(&by)
    }

    /// The blade a figure has in one hand at that moment.
    fn blade_of(&self, glb: &Glb, body: usize, t: f64) -> Option<Blade> {
        let has = |h: &Hold| {
            let free = h.meet.is_none() && h.swing.is_none() && !h.both && !h.upright;
            let now = h.grab <= t + 1e-9 && h.end.as_ref().is_none_or(|e| t < e.start);
            h.body == body && free && now
        };
        let hold = self.holds.iter().rposition(has)?;
        let h = &self.holds[hold];
        let s = size(glb, &self.nodes, h.object).filter(Size::long)?;
        let along = s.order()[0];
        let mut own = [0.0; 3];
        let from = h.hands[0].grip[along] - s.mid[along];
        own[along] = -from.signum() * s.half[along] - from;
        let (_, _, real) = m_decompose(&rest_world(&self.nodes, h.object));
        Some(Blade {
            hold,
            k: h.hands[0].k,
            own,
            long: len(mul(own, real)),
        })
    }
}
