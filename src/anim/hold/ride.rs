// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Figures on the back of a four-legged one (`bin at`): they go where it goes, sit a little
//! steadier than it moves, and lean into its pace. The way up and down is in `crate::ride`.

use super::*;
use crate::beast::Pace;
use crate::lang::From;
use crate::ride::{Phase, Ride};

/// A move of a figure that has to do with a back it sits on.
#[derive(Debug)]
pub(in crate::anim) struct Mounted {
    pub(in crate::anim) body: usize,
    /// The line of the script its move is on.
    pub(in crate::anim) line: usize,
    start: f64,
    end: f64,
    horse: usize,
    /// The animal's front and the middle of its back as it was made.
    front: V3,
    saddle: V3,
    /// Takes the figure as it was made to the saddle of the animal as it was made.
    seat: M4,
    /// Where it stands under the saddle as it falls, if it does.
    falls: Option<M4>,
}

impl Plan {
    /// Where the saddle has been taken to: all the way and turn, some of the rocking.
    fn saddle(&self, r: &Mounted, t: f64) -> M4 {
        let m = self.swept(r.horse, t);
        let way = heading(&m, r.front);
        let (_, q, _) = m_decompose(&m);
        let back = [-way[0], -way[1], -way[2], way[3]];
        let rocks = q_lerp(QI, q_norm(q_mul(back, q)), 0.4);
        let side = cross(r.front, [0.0, 1.0, 0.0]);
        let q = q_mul(
            way,
            q_mul(rocks, q_axis_angle(side, -self.pace_lean(r.horse, t))),
        );
        let to = m_point(&m, r.saddle);
        m_mul(
            &m_trs(to, q, [1.0; 3]),
            &m_trs(scale(r.saddle, -1.0), QI, [1.0; 3]),
        )
    }

    /// How far a rider leans ahead for the pace of what it sits on, in degrees.
    fn pace_lean(&self, horse: usize, t: f64) -> f64 {
        let Some((_, tr)) = self.tracks.iter().find(|(i, _)| *i == horse) else {
            return 0.0;
        };
        let lean = |s: &Seg| match &s.kind {
            Kind::Beast(b) => match &b.doing {
                BeastDoing::Go(Pace::Walk, _) => 2.0,
                BeastDoing::Go(Pace::Trot, _) => 7.0,
                BeastDoing::Go(Pace::Gallop, _) => 15.0,
                BeastDoing::Act(_) => 0.0,
            },
            _ => 0.0,
        };
        let mut now = None;
        for s in &tr.moves {
            if now.is_none() || s.start <= t {
                // At a pace from the beginning (a loop), or upright until it sets off.
                let first = if s.start > 0.0 { 0.0 } else { lean(s) };
                let before = now.unwrap_or(first);
                let x = smooth(t, s.start, s.start + 0.4);
                now = Some(before + (lean(s) - before) * x);
            }
            // Back up as it comes to a stand.
            if t > s.end && !tr.moves.iter().any(|o| o.start > s.start && o.start <= t) {
                now = now.map(|l| l * (1.0 - smooth(t, s.end, s.end + 0.4)));
            }
        }
        now.unwrap_or(0.0)
    }

    /// The ride a figure is on at that moment.
    pub(super) fn riding(&self, body: usize, t: f64) -> Option<&Mounted> {
        let all = self.rides.iter().filter(|r| r.body == body && r.start <= t);
        let last = all.max_by(|a, b| a.start.total_cmp(&b.start))?;
        let on = last.falls.is_none() && !self.gets_off(last);
        (on || t < last.end && last.falls.is_none()).then_some(last)
    }

    fn gets_off(&self, r: &Mounted) -> bool {
        self.cast(r.line)
            .and_then(|p| p.ride)
            .is_some_and(|x| x.phase == Phase::Down)
    }

    /// How the one that rides has been taken from `then` to `t`, lean and all left out.
    pub(super) fn carried(&self, body: usize, then: f64, t: f64) -> Option<M4> {
        let r = self.riding(body, then)?;
        let back = m_inverse(&self.saddle(r, then))?;
        Some(m_mul(&self.saddle(r, t), &back))
    }

    /// A rider upright in its saddle, from how it was made.
    pub(super) fn seated(&self, body: usize, t: f64) -> Option<M4> {
        let r = self.riding(body, t)?;
        Some(m_mul(&self.saddle(r, t), &r.seat))
    }

    /// The body's own matrix in a move to do with a saddle, in the frame of its parent.
    pub(in crate::anim) fn ridden(&self, r: &Mounted, show: &Show, u: f64, t: f64) -> M4 {
        let home = self.nodes[r.body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let to = match r.falls {
            Some(m) => m,
            None => m_mul(&self.saddle(r, t), &r.seat),
        };
        let back = m_inverse(&home).unwrap_or(M_ID);
        m_mul(&m_mul(&back, &m_mul(&to, &home)), &show.body(u))
    }

    /// Works out who sits on what, in the order it happens.
    pub(in crate::anim) fn add_rides(
        &mut self,
        glb: &Glb,
        script: &Script,
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let mut all: Vec<&Motion> = script.motions.iter().collect();
        all.sort_by(|a, b| a.start.total_cmp(&b.start));
        for m in all {
            let Kind::Act(a) = &m.kind else { continue };
            let at = |e: String| format!("line {}: {e}", m.line);
            let name = ACTIONS[a.action].names[0];
            let body = find_node(&self.nodes, &m.node).map_err(at)?;
            let on = self.riding(body, m.start);
            let phase = match name {
                "bin" | "binili" if on.is_some() => {
                    return Err(at(format!("'{}' sits on something already", m.node)))
                }
                "bin" => Phase::Up,
                "binili" => Phase::On,
                "attan-in" => Phase::Down,
                "ol" if on.is_some() => Phase::Fall,
                _ => continue,
            };
            let horse = match &a.object {
                Some(o) => find_node(&self.nodes, o).map_err(at)?,
                None => on.map_or(body, |r| r.horse),
            };
            if phase == Phase::Down && on.is_none_or(|r| r.horse != horse) {
                return Err(at(format!(
                    "'{}' does not sit on '{}'; bin it first, or say it does from the start: bin {}, üstünde",
                    m.node,
                    self.nodes[horse].name,
                    a.object.as_deref().unwrap_or_default()
                )));
            }
            self.add_ride(glb, (m, a), (body, horse, phase), script, zup)
                .map_err(at)?;
            let r = self.rides.last().expect("just added");
            let far = len(sub(
                m_point(&self.saddle(r, m.start), r.saddle),
                m_point(&self.saddle(r, r.end), r.saddle),
            ));
            let high = r.saddle[1].abs();
            if matches!(phase, Phase::Up | Phase::Down) && far > 0.2 * high {
                warnings.push(at(format!(
                    "'{}' moves on while '{}' gets on or off; have it stand until then",
                    self.nodes[horse].name, m.node
                )));
            }
            if matches!(phase, Phase::Down | Phase::Fall) {
                self.goes_on_from_there(body, m.line);
            }
        }
        Ok(())
    }

    fn add_ride(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        (body, horse, phase): (usize, usize, Phase),
        script: &Script,
        zup: bool,
    ) -> Result<(), String> {
        let beast = script.motions.iter().find_map(|o| match &o.kind {
            Kind::Beast(b) if find_node(&self.nodes, &o.node).ok() == Some(horse) => Some(b),
            _ => None,
        });
        let Some(beast) = beast else {
            return Err(format!(
                "'{}' has to be a four-legged figure that does something in this clip, if only standing (bekle)",
                self.nodes[horse].name
            ));
        };
        let who = self.cast(m.line).ok_or("it has no body to sit with")?;
        let frame = |i: usize| {
            let up = self.nodes[i].parent;
            up.map_or(M_ID, |p| rest_world(&self.nodes, p))
        };
        let home = frame(body);
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let leg = who.leg * unit;
        let up = [0.0, 1.0, 0.0];
        let front = norm(m_dir(&frame(horse), front_of(beast.dir, zup)));
        let side = cross(front, up);
        // The back it sits on.
        let (lo, hi) = node_bounds(glb, &self.nodes, horse).ok_or("it has no back to sit on")?;
        let (lo, hi) = box_through(&frame(horse), (lo, hi));
        let mid = scale(add(lo, hi), 0.5);
        let reach = |d: V3| {
            (0..3)
                .map(|k| 0.5 * (hi[k] - lo[k]) * d[k].abs())
                .sum::<f64>()
        };
        let mut saddle = add(mid, scale(front, 0.12 * reach(front)));
        saddle[1] = hi[1];
        let mut half = reach(side) / leg;
        let back: Option<Vec<f64>> = glb.json["nodes"][horse]["extras"]["kimilti_back"]
            .as_array()
            .map(|a| a.iter().filter_map(serde_json::Value::as_f64).collect());
        if let Some([x, y, z, wide]) = back.as_deref() {
            // A one-piece animal's back as it is measured.
            saddle = m_point(&frame(horse), [*x, *y, *z]);
            half = wide / leg;
        }
        // Its own seat is under the hips.
        let own = who.shape.iter().filter(|p| p.0.is_none());
        let low = own.map(|p| p.1[1]).fold(f64::MAX, f64::min);
        let under = (who.hips[1] - low).clamp(0.0, 0.2 * who.leg) + 0.07 * who.leg;
        let hips = m_point(&home, who.hips);
        let ahead = norm(m_dir(&home, who.front));
        let angle = |v: V3| (-v[2]).atan2(v[0]).to_degrees();
        let faces = q_axis_angle(up, angle(front) - angle(ahead));
        let sits = add(saddle, scale(up, under * unit));
        let seat = m_mul(
            &m_trs(sits, faces, [1.0; 3]),
            &m_trs(scale(hips, -1.0), QI, [1.0; 3]),
        );
        let start = m.start;
        let end = m.end.unwrap_or(start + ACTIONS[a.action].seconds);
        let mut ride = Mounted {
            body,
            line: m.line,
            start,
            end,
            horse,
            front,
            saddle,
            seat,
            falls: None,
        };
        // As it stands before, from the saddle.
        let there = self.saddle(&ride, start);
        let back = m_inverse(&there).unwrap_or(M_ID);
        let stands = m_mul(&back, &self.swept(body, start));
        let floor = m_point(&home, [0.0, who.floor, 0.0])[1];
        let ground = self.ground_under(glb, horse, beast)?;
        let tall = hips[1] - floor;
        let before = self.rides.iter().rev().find(|r| r.body == body);
        let before = before.and_then(|r| self.cast(r.line)?.ride);
        let (from, turned, left) = match phase {
            Phase::Up => {
                let at = sub(m_point(&stands, hips), sits);
                let (x, z) = (dot(at, front) / leg, dot(at, side) / leg);
                let left = if z <= 0.0 { 1.0 } else { -1.0 };
                let off = z.abs() - half;
                if x.abs() > 0.9 || !(0.05..=1.1).contains(&off) {
                    let name = &self.nodes[horse].name;
                    return Err(format!(
                        "to get on '{name}' stand right beside it, by the middle of its back ({:.2} to {:.2} from its middle); it stands {:.2} ahead of that and {:.2} aside",
                        (half + 0.15) * leg, (half + 1.0) * leg, x * leg, z.abs() * leg
                    ));
                }
                let now = angle(m_dir(&stands, ahead)) - angle(front);
                let now = now - 360.0 * (now / 360.0).round();
                ([x, at[1] / leg, z.abs()], now, left)
            }
            _ => {
                let mut left = before.map_or(1.0, |b| b.side);
                if let Some(by) = script.motions.iter().find(|o| o.line + PARTNER == m.line) {
                    // Away from whoever knocks it off.
                    let i = find_node(&self.nodes, &by.node)?;
                    let d = sub(m_point(&back, self.world_place(i, start)), saddle);
                    left = if dot(d, side) > 0.0 { 1.0 } else { -1.0 };
                }
                // Away from the side it says it is struck on.
                match a.blow.0 {
                    Some(From::Left) => left = -1.0,
                    Some(From::Right) => left = 1.0,
                    _ => {}
                }
                (
                    [0.05, (ground + tall - sits[1]) / leg, half + 0.4],
                    0.0,
                    left,
                )
            }
        };
        let aside = |k: usize| {
            let foot = who.legs.get(k).map_or([0.0; 3], |l| sub(l.foot, who.hips));
            -left * dot(foot, who.side()) / who.leg
        };
        let near = usize::from(left < 0.0);
        let high = if phase == Phase::Fall {
            sits[1] - ground - tall
        } else {
            tall - from[1] * leg
        };
        let show = Ride {
            phase,
            side: left,
            half,
            high: high / leg,
            from,
            turned,
            feet: [aside(near), aside(1 - near)],
        };
        if phase == Phase::Fall {
            // Upright on the ground under the saddle.
            let m = m_mul(&there, &seat);
            let faces = heading(&m, ahead);
            let mut at = m_point(&m, hips);
            at[1] += ground + tall - sits[1];
            ride.falls = Some(m_mul(
                &m_trs(at, faces, [1.0; 3]),
                &m_trs(scale(hips, -1.0), QI, [1.0; 3]),
            ));
        }
        let mut who = who;
        who.ride = Some(Box::new(show));
        self.recast(m.line, &who);
        self.rides.push(ride);
        Ok(())
    }

    /// Where a body is in the scene.
    fn world_place(&self, i: usize, t: f64) -> V3 {
        m_point(&self.world_of(i, t), [0.0; 3])
    }

    /// The height of the ground an animal was made standing on.
    fn ground_under(&self, glb: &Glb, horse: usize, b: &Beast) -> Result<f64, String> {
        let home = self.nodes[horse]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        if let Some(y) = floor_of(glb, horse) {
            return Ok(m_point(&home, [0.0, y, 0.0])[1]);
        }
        let l = &b.limbs;
        let mut low = f64::MAX;
        for n in l
            .arms
            .iter()
            .chain(&l.elbows)
            .chain(&l.legs)
            .chain(&l.knees)
        {
            let i = find_node(&self.nodes, n)?;
            if let Some(b) = node_bounds(glb, &self.nodes, i) {
                let up = self.nodes[i].parent;
                let m = up.map_or(M_ID, |p| rest_world(&self.nodes, p));
                low = low.min(box_through(&m, b).0[1]);
            }
        }
        Ok(low)
    }

    /// What a figure does after it has come down (`devam`) begins where that left it.
    fn goes_on_from_there(&mut self, body: usize, line: usize) {
        let Some(k) = self.tracks.iter().position(|(i, _)| *i == body) else {
            return;
        };
        let Some(i) = self.tracks[k].1.moves.iter().position(|s| s.line == line) else {
            return;
        };
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let back = m_inverse(&home).unwrap_or(M_ID);
        let seg = &self.tracks[k].1.moves[i];
        let Some(who) = self.cast(line) else { return };
        // Standing there, whatever way it lies.
        let r = self
            .rides
            .iter()
            .find(|r| r.line == line)
            .expect("just added");
        let stands = match (r.falls, &who.ride) {
            (Some(m), Some(x)) => {
                let off = x.falls(1.0);
                let m = m_mul(&m_mul(&back, &m), &home);
                m_mul(&m, &m_trs(who.place(off, x.side), QI, [1.0; 3]))
            }
            _ => m_mul(
                &m_mul(
                    &back, // Just before the next move takes over.
                    &self.swept(body, seg.end - 1e-6),
                ),
                &home,
            ),
        };
        let pivot = seg.pivot;
        let ahead = who.front;
        let faces = heading(&stands, ahead);
        let mut last = sub(m_point(&stands, pivot), pivot);
        let mut facing = Some((faces, pivot));
        for s in &mut self.tracks[k].1.moves[i + 1..] {
            if !s.chain {
                break;
            }
            s.base = last;
            if s.own_facing(0.0).is_none() {
                s.turn = facing;
            }
            last = s.end_offset();
            facing = s.end_facing();
        }
    }
}
