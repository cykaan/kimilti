// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Figures on the back of a four-legged one (`bin at`): they go where it goes, sit a little
//! steadier than it moves, and lean into its pace. The way up and down is in `crate::ride`.

use super::*;
use crate::beast::Pace;
use crate::lang::From;
use crate::ride::{Phase, Ride, Seat};

/// A steering wheel turned as the car it is in turns.
#[derive(Debug)]
pub(in crate::anim) struct Spin {
    pub(in crate::anim) node: usize,
    start: f64,
    end: f64,
    /// How far it is turned by how far through, in degrees.
    steer: Vec<(f64, f64)>,
    /// About which line through which point, in its parent's frame.
    axis: V3,
    pivot: V3,
}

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
    /// Which seat of a car: the driver's 0, beside it 1, behind 2 and 3.
    chair: usize,
    /// A car or a motorbike: it does not rock, it turns all the way.
    rigid: bool,
}

impl Plan {
    /// Where the saddle has been taken to: all the way and turn, some of the rocking.
    fn saddle(&self, r: &Mounted, t: f64) -> M4 {
        let m = self.swept(r.horse, t);
        let way = heading(&m, r.front);
        let (_, q, _) = m_decompose(&m);
        let back = [-way[0], -way[1], -way[2], way[3]];
        let rocks = q_lerp(QI, q_norm(q_mul(back, q)), if r.rigid { 1.0 } else { 0.4 });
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

    /// A steering wheel's own place and turn, while someone drives; let go of, it turns back
    /// straight in a moment.
    pub(in crate::anim) fn spun(&self, ni: usize, t: f64) -> Option<(V3, Q, V3)> {
        const BACK: f64 = 0.4;
        let all = self.wheels.iter().filter(|w| w.node == ni && w.start <= t);
        let w = all.max_by(|a, b| a.start.total_cmp(&b.start))?;
        if t > w.end + BACK {
            return None;
        }
        let x = ((t - w.end) / BACK).clamp(0.0, 1.0);
        let free = 1.0 - x * x * (3.0 - 2.0 * x);
        let u = ((t - w.start) / (w.end - w.start).max(1e-9)).min(1.0);
        let k = w.steer.partition_point(|s| s.0 <= u);
        let deg = match (
            k.checked_sub(1).map(|i| w.steer[i]),
            w.steer.get(k).copied(),
        ) {
            (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (u - a.0) / (b.0 - a.0).max(1e-9),
            (Some(a), None) | (None, Some(a)) => a.1,
            _ => 0.0,
        };
        let turn = m_trs([0.0; 3], q_axis_angle(w.axis, deg * free), [1.0; 3]);
        Some(m_decompose(&m_mul(
            &about(w.pivot, &turn),
            &local_matrix(&self.nodes[ni]),
        )))
    }

    /// The ride a figure is on at that moment.
    pub(super) fn riding(&self, body: usize, t: f64) -> Option<&Mounted> {
        let all = self.rides.iter().filter(|r| r.body == body && r.start <= t);
        let last = all.max_by(|a, b| a.start.total_cmp(&b.start))?;
        let on = last.falls.is_none() && !self.gets_off(last);
        (on || t < last.end && last.falls.is_none()).then_some(last)
    }

    /// Which car seat a figure sits in then, if it sits in a car.
    pub(super) fn car_seat(&self, body: usize, t: f64) -> Option<usize> {
        let r = self.riding(body, t)?;
        let show = self.cast(r.line)?.ride?;
        matches!(show.seat, Seat::Car { .. }).then_some(r.chair)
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
        // Getting off it goes along with it, but not up and down as an animal breathes; once
        // off, it stays where it got down, whatever the thing does next.
        let saddle = if self.gets_off(r) {
            let mut s = self.saddle(r, t.min(r.end));
            if !r.rigid {
                s[13] = self.saddle(r, r.start)[13];
            }
            s
        } else {
            self.saddle(r, t)
        };
        let to = match r.falls {
            Some(m) => m,
            None => m_mul(&saddle, &r.seat),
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
                // Driving on, in what it sits in already.
                "binili"
                    if on.is_some_and(|r| {
                        a.object
                            .as_ref()
                            .is_none_or(|o| self.nodes[r.horse].name == *o)
                    }) =>
                {
                    Phase::On
                }
                // Across from what it sits in, into the other.
                "bin" if a.leap && on.is_some_and(|r| a.object.as_ref().is_some_and(|o| self.nodes[r.horse].name != *o)) => {
                    Phase::Leap
                }
                "bin" if a.leap => {
                    return Err(at(format!(
                        "'{}' leaps from one car or motorbike into another: let it sit in the first (bin ..., içinde)",
                        m.node
                    )))
                }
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
            let phase = self
                .add_ride(glb, (m, a), (body, horse, phase), script, (zup, warnings))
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
        self.drivers_shoot(script);
        Ok(())
    }

    /// At the wheel it shoots out of its window with the outer hand, the other on the wheel, and
    /// turns only as far as that lets it.
    fn drivers_shoot(&mut self, script: &Script) {
        for m in &script.motions {
            let Kind::Act(a) = &m.kind else { continue };
            let Some(out) = a.window else { continue };
            let Ok(body) = find_node(&self.nodes, &m.node) else {
                continue;
            };
            if self.car_seat(body, m.start) != Some(0) {
                continue;
            }
            let Some(mut who) = self.cast(m.line) else {
                continue;
            };
            // Out of the left window the left hand shoots, and the right one steers.
            let left = out > 0.0;
            let side = who.side();
            let inner = who.arms.iter().position(|arm| {
                let right = dot(sub(arm.shoulder, who.hips), side) > 0.0;
                right == left
            });
            who.twist = 35.0 * out.signum();
            who.left = left;
            who.keeps = inner;
            self.recast(m.line, &who);
        }
    }

    fn add_ride(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        (body, horse, phase): (usize, usize, Phase),
        script: &Script,
        (zup, warnings): (bool, &mut Vec<String>),
    ) -> Result<Phase, String> {
        let beast = script.motions.iter().find_map(|o| match &o.kind {
            Kind::Beast(b) if find_node(&self.nodes, &o.node).ok() == Some(horse) => Some(b),
            _ => None,
        });
        let who = self.cast(m.line).ok_or("it has no body to sit with")?;
        let frame = |i: usize| {
            let up = self.nodes[i].parent;
            up.map_or(M_ID, |p| rest_world(&self.nodes, p))
        };
        let home = frame(body);
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let leg = who.leg * unit;
        let up = [0.0, 1.0, 0.0];
        // Out of, or on in, the seat it is in already.
        let was = (!matches!(phase, Phase::Up | Phase::Leap))
            .then(|| self.riding(body, m.start))
            .flatten();
        let chair = a.seat.or(was.map(|r| r.chair)).unwrap_or(0);
        let (front, saddle, half, ground, kind) = match beast {
            Some(beast) => {
                let front = norm(m_dir(&frame(horse), front_of(beast.dir, zup)));
                let side = cross(front, up);
                // The back it sits on.
                let (lo, hi) =
                    node_bounds(glb, &self.nodes, horse).ok_or("it has no back to sit on")?;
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
                let ground = self.ground_under(glb, horse, beast)?;
                (front, saddle, half, ground, Seat::Saddle)
            }
            None if script
                .figures
                .iter()
                .any(|f| f.2.four && find_node(&self.nodes, &f.1).ok() == Some(horse)) =>
            {
                return Err(format!(
                    "'{}' can be sat on only when it does something in this clip (if only bekle)",
                    self.nodes[horse].name
                ));
            }
            None if self.of_a_figure(script, horse) => {
                return Err(format!(
                    "'{}' has to be a four-legged figure, or a car or motorbike",
                    self.nodes[horse].name
                ));
            }
            None => self.vehicle(glb, horse, chair, leg, warnings)?,
        };
        // Over to the wheel from beside it.
        let grabs = ACTIONS[a.action].names[1] == "direksiyonu-kap";
        let kind = match kind {
            Seat::Car { .. } if grabs && chair == 0 => {
                return Err("it is at the wheel already".into());
            }
            Seat::Car { .. } if grabs && chair != 1 => {
                return Err("direksiyonu-kap/grab-wheel is done from the seat beside the driver (koltuk=yolcu)".into());
            }
            Seat::Car { .. } if grabs => Seat::Car { drives: true },
            _ if grabs => return Err("direksiyonu-kap/grab-wheel is for one in a car".into()),
            _ => kind,
        };
        let phase = match (phase, kind) {
            (Phase::Fall, Seat::Car { .. }) if !a.out => Phase::Slump,
            (_, Seat::Car { .. }) => phase,
            _ if a.out => return Err("dışarı/fall-out is for one in a car".into()),
            _ => phase,
        };
        let side = cross(front, up);
        // Its own seat is under the hips.
        let own = who.shape.iter().filter(|p| p.0.is_none());
        let low = own.map(|p| p.1[1]).fold(f64::MAX, f64::min);
        let under = if chair == crate::lang::STANDS && kind != Seat::Saddle {
            // Upright on it: the hips as high over it as over the ground.
            who.hips[1] - who.floor
        } else {
            (who.hips[1] - low).clamp(0.0, 0.2 * who.leg) + 0.07 * who.leg
        };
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
            rigid: kind != Seat::Saddle,
            chair,
        };
        // As it stands before, from the saddle.
        let there = self.saddle(&ride, start);
        let back = m_inverse(&there).unwrap_or(M_ID);
        let stands = m_mul(&back, &self.swept(body, start));
        let floor = m_point(&home, [0.0, who.floor, 0.0])[1];
        let tall = hips[1] - floor;
        let before = self.rides.iter().rev().find(|r| r.body == body);
        let before = before.and_then(|r| self.cast(r.line)?.ride);
        let (from, turned, left) = match phase {
            Phase::Leap => {
                // As it sits in the other one just before.
                let stands = m_mul(&back, &self.swept(body, start - 1e-3));
                let at = sub(m_point(&stands, hips), sits);
                let (x, z) = (dot(at, front) / leg, dot(at, side) / leg);
                if x.abs() > 1.5 || z.abs() > 2.4 || at[1].abs() > 1.5 * leg {
                    let name = &self.nodes[horse].name;
                    return Err(format!(
                        "'{name}' is too far to leap into: it is {:.2} ahead and {:.2} aside of its seat; come alongside it",
                        x * leg,
                        z.abs() * leg
                    ));
                }
                let now = angle(m_dir(&stands, ahead)) - angle(front);
                let now = now - 360.0 * (now / 360.0).round();
                let left = if z <= 0.0 { 1.0 } else { -1.0 };
                ([x, at[1] / leg, z.abs()], now, left)
            }
            Phase::Up => {
                let at = sub(m_point(&stands, hips), sits);
                let (x, z) = (dot(at, front) / leg, dot(at, side) / leg);
                let left = if z <= 0.0 { 1.0 } else { -1.0 };
                let off = z.abs() - half;
                let wrong = match kind {
                    // A car seat is got into from its own side.
                    // A boat is got into over either side.
                    Seat::Car { .. } if self.open(horse) => false,
                    Seat::Car { .. } => {
                        // Both where the car is at rest.
                        let middle = m_point(&back, self.world_place(horse, start));
                        dot(sub(saddle, middle), side) * z < 0.0
                    }
                    _ => false,
                };
                if wrong {
                    let name = &self.nodes[horse].name;
                    return Err(format!(
                        "that seat of '{name}' is on its other side; get in from there, or say koltuk=yolcu/passenger"
                    ));
                }
                if kind != Seat::Saddle && (x.abs() > 0.9 || !(0.05..=1.1).contains(&off)) {
                    let name = &self.nodes[horse].name;
                    return Err(format!(
                        "to get in '{name}' stand right beside its seat, facing its front ({:.2} to {:.2} from the seat); it stands {:.2} ahead of that and {:.2} aside",
                        (half + 0.15) * leg, (half + 1.0) * leg, x * leg, z.abs() * leg
                    ));
                }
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
            // Out of a boat back onto where it got in from.
            Phase::Down
                if self.open(horse) && before.as_ref().is_some_and(|b| b.phase == Phase::Up) =>
            {
                let b = before.as_ref().expect("just looked");
                (b.from, 0.0, b.side)
            }
            _ => {
                let mut left = before.as_ref().map_or(1.0, |b| b.side);
                let by = script.motions.iter().find(|o| o.line + PARTNER == m.line);
                if matches!(kind, Seat::Car { .. }) && self.open(horse) {
                    // Over the side, away from the one it got in by.
                    left = -before.as_ref().map_or(-1.0, |b| b.side);
                } else if let Seat::Car { .. } = kind {
                    // By the door beside its seat: the driver's on the left.
                    left = if chair % 2 == 1 { -1.0 } else { 1.0 };
                } else if let Some(by) = by {
                    // Away from whoever knocks it off.
                    let i = find_node(&self.nodes, &by.node)?;
                    let d = sub(m_point(&back, self.world_place(i, start)), saddle);
                    left = if dot(d, side) > 0.0 { 1.0 } else { -1.0 };
                }
                // Away from the side it says it is struck on.
                match a.blow.0 {
                    _ if matches!(kind, Seat::Car { .. }) => {}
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
            seat: kind,
            steer: Vec::new(),
            side: left,
            half,
            high: high / leg,
            from,
            turned,
            feet: [aside(near), aside(1 - near)],
            wheel: None,
            grab: None,
            reins: chair == 0 && self.hitches.iter().any(|h| h.cart == horse),
            stands: chair == crate::lang::STANDS,
            from_wheel: phase == Phase::Leap
                && before.is_some_and(|b| b.seat == Seat::Car { drives: true }),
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
        let mut show = show;
        if phase == Phase::On && kind == (Seat::Car { drives: true }) {
            // Sits there till it does something else, the hands on the wheel as the car turns.
            if m.end.is_none() {
                ride.end = self.sits_till(body, m.line, start);
            }
            show.steer = self.steering(&ride);
            if grabs {
                let g = (0.6 / (ride.end - start).max(1e-6)).clamp(0.02, 0.6);
                show.grab = Some(g);
                // The wheel turns as the car does only once it is held.
                for s in &mut show.steer {
                    let x = (s.0 / g).clamp(0.0, 1.0);
                    s.1 *= x * x * (3.0 - 2.0 * x);
                }
            }
        }
        if kind == (Seat::Car { drives: true }) {
            if let Some(w) = self.wheel_of(glb, horse, a)? {
                // Where it is as the one at it sees it, sitting there.
                let world = rest_world(&self.nodes, w);
                let (lo, hi) = glb
                    .mesh_bounds(
                        self.nodes[w]
                            .mesh
                            .ok_or("the steering wheel has no shape")?,
                    )
                    .ok_or("the steering wheel has no shape")?;
                let size = sub(hi, lo);
                let thin = (0..3)
                    .min_by(|a, b| size[*a].total_cmp(&size[*b]))
                    .unwrap_or(0);
                let mut e = [0.0; 3];
                e[thin] = 1.0;
                let mut axis = norm(m_dir(&world, e));
                if dot(axis, front) > 0.0 {
                    axis = scale(axis, -1.0);
                }
                let middle = m_point(&world, scale(add(lo, hi), 0.5));
                let across = (0..3).filter(|k| *k != thin).map(|k| {
                    let mut e = [0.0; 3];
                    e[k] = size[k];
                    len(m_dir(&world, e))
                });
                let round = 0.5 * across.fold(0.0, f64::max);
                let wup = norm(sub(up, scale(axis, dot(up, axis))));
                let wleft = cross(axis, wup);
                // The figure's ahead, up and out toward the side it got in on, in legs.
                let out = scale(side, -show.side);
                let mine = |v: V3| [dot(v, front), v[1], dot(v, out)];
                let d = sub(middle, sits);
                show.wheel = Some(crate::ride::Wheel {
                    middle: scale(mine(d), 1.0 / leg),
                    up: mine(wup),
                    left: mine(wleft),
                    // The hands hold it a little in from its rim.
                    round: 0.85 * round / leg,
                });
                let parent = self.nodes[w]
                    .parent
                    .map_or(M_ID, |p| rest_world(&self.nodes, p));
                let back = m_inverse(&parent).unwrap_or(M_ID);
                self.wheels.extend((phase == Phase::On).then(|| Spin {
                    node: w,
                    start: ride.start,
                    end: ride.end,
                    steer: show.steer.clone(),
                    axis: norm(m_dir(&back, axis)),
                    pivot: m_point(&back, middle),
                }));
            }
        }
        let mut who = who;
        if phase == Phase::Slump {
            // Dies where it sits, over its knees or to a side.
            let aside = matches!(a.blow.0, Some(From::Left | From::Right));
            let name = if aside { "ol-oturan-yan" } else { "ol-oturan" };
            who.action = crate::act::find(name).expect("in the table");
            // Against the door on its own side.
            who.left = chair % 2 == 0;
        }
        who.ride = Some(Box::new(show));
        self.recast(m.line, &who);
        self.rides.push(ride);
        Ok(phase)
    }

    /// Whether a node is a figure or a part of one.
    fn of_a_figure(&self, script: &Script, mut node: usize) -> bool {
        let bodies: Vec<usize> = script
            .figures
            .iter()
            .filter_map(|f| find_node(&self.nodes, &f.1).ok())
            .collect();
        loop {
            if bodies.contains(&node) {
                return true;
            }
            match self.nodes[node].parent {
                Some(p) => node = p,
                None => return false,
            }
        }
    }

    /// Until when one that sits in a car sits there: its next move, or the end; its own move
    /// is made to last that long.
    fn sits_till(&mut self, body: usize, line: usize, start: f64) -> f64 {
        let mut till = self.duration.max(start + 0.05);
        let Some((_, tr)) = self.tracks.iter().find(|(i, _)| *i == body) else {
            return till;
        };
        let next = tr
            .moves
            .iter()
            .filter(|s| s.line != line && s.start > start + 1e-6);
        till = next.map(|s| s.start).fold(till, f64::min);
        // Every part it moves with that line, not only the body.
        for (_, tr) in &mut self.tracks {
            let all = tr
                .moves
                .iter_mut()
                .chain(&mut tr.rots)
                .chain(&mut tr.scales);
            for s in all.filter(|s| s.line == line) {
                s.end = till;
            }
        }
        till
    }

    /// How far the wheel is turned through a ride, by how fast the car turns: by `u`, in
    /// degrees to the left, evened out over a little time.
    fn steering(&self, r: &Mounted) -> Vec<(f64, f64)> {
        let way = |t: f64| {
            let f = m_dir(&self.swept(r.horse, t.clamp(0.0, self.duration)), r.front);
            (-f[2]).atan2(f[0])
        };
        let rate = |t: f64| {
            let d = way(t + 0.05) - way(t - 0.05);
            let d = d - std::f64::consts::TAU * (d / std::f64::consts::TAU).round();
            d / 0.1
        };
        let long = (r.end - r.start).max(1e-6);
        let n = ((long * 20.0).ceil() as usize).clamp(1, 20_000);
        (0..=n)
            .map(|k| {
                let u = k as f64 / n as f64;
                let t = r.start + u * long;
                let near = (-3..=3).map(|i| rate(t + 0.05 * f64::from(i))).sum::<f64>() / 7.0;
                (u, (near.to_degrees() * 1.6).clamp(-150.0, 150.0))
            })
            .collect()
    }

    /// The seat of a car or a motorbike: its front (+x as it was made), where one sits, how far
    /// its side is from there (in legs), the ground under its wheels, and which seat it is.
    fn vehicle(
        &self,
        glb: &Glb,
        car: usize,
        which: usize,
        leg: f64,
        warnings: &mut Vec<String>,
    ) -> Result<(V3, V3, f64, f64, Seat), String> {
        let name = &self.nodes[car].name;
        let under = |mut j: usize| loop {
            if j == car {
                return true;
            }
            match self.nodes[j].parent {
                Some(p) => j = p,
                None => return false,
            }
        };
        let mut tris: Vec<[V3; 3]> = Vec::new();
        for j in (0..self.nodes.len()).filter(|&j| under(j)) {
            if glb.json["nodes"][j].get("skin").is_some() || loose_in(&self.nodes[j].name) {
                continue;
            }
            let Some(prims) = self.nodes[j].mesh.and_then(|i| glb.mesh_prims(i).ok()) else {
                continue;
            };
            let world = rest_world(&self.nodes, j);
            for p in &prims {
                let at = |k: u32| p.pos.get(k as usize).map(|v| m_point(&world, *v));
                tris.extend(
                    p.idx
                        .iter()
                        .filter_map(|c| Some([at(c[0])?, at(c[1])?, at(c[2])?])),
                );
            }
        }
        if tris.is_empty() {
            return Err(format!(
                "'{name}' has to be a four-legged figure that does something in this clip (if only bekle), or a car or motorbike with a shape"
            ));
        }
        let up = [0.0, 1.0, 0.0];
        let f = m_dir(&rest_world(&self.nodes, car), [1.0, 0.0, 0.0]);
        let front = norm([f[0], 0.0, f[2]]);
        let right = cross(front, up);
        let span = |d: V3| {
            let all = tris.iter().flatten().map(|p| dot(*p, d));
            all.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
        };
        let ((f0, f1), (r0, r1), (y0, y1)) = (span(front), span(right), span(up));
        let (long, wide, high) = (f1 - f0, r1 - r0, y1 - y0);
        let stands = which == crate::lang::STANDS;
        if stands && !self.hitches.iter().any(|h| h.cart == car) {
            return Err(format!(
                "koltuk=ayakta/seat=standing is for a sled or cart an animal draws (koşum {name} -> ...)"
            ));
        }
        // Drawn by an animal it is no motorbike, however narrow: a sled.
        let bike = wide < leg && !self.hitches.iter().any(|h| h.cart == car) && !stands;
        if bike && which > 0 {
            return Err(format!("'{name}' is a motorbike: it has one seat"));
        }
        let (x, z) = match (bike, which) {
            // On the back of it, behind the handlebar.
            _ if stands => (-0.42, 0.0),
            (true, _) => (-0.06, 0.0),
            (_, 0) => (0.06, -0.22),
            (_, 1) => (0.06, 0.22),
            (_, 2) => (-0.22, -0.22),
            _ => (-0.22, 0.22),
        };
        let fx = 0.5 * (f0 + f1) + x * long;
        let rz = 0.5 * (r0 + r1) + z * wide;
        let line = add(scale(front, fx), scale(right, rz));
        // What the line straight down through the seat meets: how high, and facing up or not.
        let hits_at = |line: V3| -> Vec<(f64, bool)> {
            let mut hits: Vec<(f64, bool)> = tris
                .iter()
                .filter_map(|t| {
                    let p = |v: V3| (v[0], v[2]);
                    let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
                    let det = (b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1);
                    if det.abs() < 1e-12 {
                        return None;
                    }
                    let (x, y) = (line[0], line[2]);
                    let l1 = ((b.1 - c.1) * (x - c.0) + (c.0 - b.0) * (y - c.1)) / det;
                    let l2 = ((c.1 - a.1) * (x - c.0) + (a.0 - c.0) * (y - c.1)) / det;
                    let l3 = 1.0 - l1 - l2;
                    if l1 < 0.0 || l2 < 0.0 || l3 < 0.0 {
                        return None;
                    }
                    let h = l1 * t[0][1] + l2 * t[1][1] + l3 * t[2][1];
                    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                    Some((h, n[1] > 0.0))
                })
                .collect();
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            hits
        };
        let hits = hits_at(line);
        let top = |k: usize| hits[k].1;
        let seat_y = if stands {
            // Whatever it stands on there, across its width: its runners.
            [-0.5, -0.25, 0.0, 0.25, 0.5]
                .iter()
                .filter_map(|&k| {
                    let hits = hits_at(add(line, scale(right, k * wide)));
                    hits.iter().rev().find(|h| h.1).map(|h| h.0)
                })
                .fold(None, |a: Option<f64>, h| Some(a.map_or(h, |a| a.max(h))))
                .unwrap_or(y0)
        } else if bike {
            (0..hits.len())
                .rev()
                .find(|&k| top(k))
                .map_or(y1, |k| hits[k].0)
        } else {
            let room = |k: usize| hits.get(k + 1).map_or(f64::MAX, |n| n.0) - hits[k].0;
            let seat = (0..hits.len())
                .find(|&k| top(k) && hits[k].0 > y0 + 0.1 * high && room(k) > 0.55 * leg);
            match seat.map(|k| hits[k].0).filter(|h| *h < y0 + 0.75 * high) {
                Some(h) => h,
                None => {
                    let h = y0 + 0.4 * high;
                    warnings.push(format!(
                        "'{name}' has no seat with room over it there; it sits {:.2} up inside it. Leave its top open, or give it seats",
                        h - y0
                    ));
                    h
                }
            }
        };
        let saddle = [line[0], seat_y, line[2]];
        let half = if bike {
            (0.22 * wide).max(0.12) / leg
        } else {
            (0.5 - z.abs()) * wide / leg
        };
        let kind = if bike {
            Seat::Bike
        } else {
            // A boat is rowed, not driven: every seat in it is a passenger's.
            Seat::Car {
                drives: which == 0 && !boat(name) && !self.hitches.iter().any(|h| h.cart == car),
            }
        };
        Ok((front, saddle, half, y0, kind))
    }

    /// Has no doors: a boat, or a cart drawn by an animal. Got into over either side.
    fn open(&self, car: usize) -> bool {
        boat(&self.nodes[car].name) || self.hitches.iter().any(|h| h.cart == car)
    }

    /// The steering wheel of a car: told (`direksiyon=`), or a part of it called so.
    fn wheel_of(&self, glb: &Glb, car: usize, a: &Act) -> Result<Option<usize>, String> {
        if let Some(n) = &a.wheel {
            return find_node(&self.nodes, n).map(Some);
        }
        let named = |j: usize| {
            let n = self.nodes[j].name.to_lowercase();
            ["direksiyon", "steering", "wheel"]
                .iter()
                .any(|w| n.starts_with(w))
        };
        let _ = glb;
        Ok((0..self.nodes.len()).find(|&j| self.nodes[j].parent == Some(car) && named(j)))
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

/// A boat, by its name: sat in like a car, but with no wheel and no doors.
pub(crate) fn boat(name: &str) -> bool {
    named(
        name,
        &[
            "tekne", "boat", "kayik", "kayık", "sandal", "bot", "kano", "canoe",
        ],
    )
}

/// The name is one of these words, or one followed by a number or a mark (`tekne2`,
/// `kayik_mavi`), so that `sandalye` is no `sandal`.
pub(in crate::anim) fn named(name: &str, words: &[&str]) -> bool {
    let n = name.to_lowercase();
    words.iter().any(|w| {
        n.strip_prefix(w)
            .is_some_and(|rest| rest.chars().next().is_none_or(|c| !c.is_alphabetic()))
    })
}

/// A paddle or oar left in a boat: not part of its shape.
fn loose_in(name: &str) -> bool {
    named(name, &["kurek", "kürek", "paddle", "oar"])
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_boat_is_told_by_its_whole_name() {
        for yes in ["tekne", "Tekne2", "kayik_mavi", "sandal", "bot-1", "Boat"] {
            assert!(super::boat(yes), "{yes}");
        }
        for no in ["sandalye", "botanik", "bottle", "araba", "teknedeki"] {
            assert!(!super::boat(no), "{no}");
        }
        assert!(super::loose_in("kurek2") && !super::loose_in("oars_rack"));
    }
}
