// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Things a figure picks up, carries, puts down and throws (`tut`, `bırak`, `fırlat top`), and
//! doors, lids and levers it opens and closes (`aç kapi`, `kapat sandik`; see `swing`).
//!
//! A thing held in both hands goes with the body, and the hands stay on it whatever the body
//! does. One held in one hand goes with that hand, so a sword swings with the arm.

use super::*;
use crate::face::{self, Shape};

mod barrow;
mod bow;
mod meet;
mod paddle;
mod pour;
mod ride;
mod strike;
mod swing;
mod tend;
mod together;
pub(super) use barrow::Barrow;
pub(super) use bow::{Cord, Shot};
use meet::Meet;
pub(super) use paddle::Paddle;
pub(super) use pour::Pour;
pub(super) use ride::{named, Mounted, Spin};
use swing::Swing;
pub(super) use together::Together;

/// From a figure's hand coming for a thing to the thing being let go of.
#[derive(Debug)]
pub(super) struct Hold {
    body: usize,
    pub(super) object: usize,
    who: Performer,
    both: bool,
    /// The thing's middle, as it sees itself.
    mid: V3,
    /// Half its size in the scene, and how long one unit of the figure's is there.
    real: V3,
    unit: f64,
    hands: Vec<Hand>,
    /// Starts reaching, has it, has it where it is carried.
    start: f64,
    grab: f64,
    ready: f64,
    /// Where it stands before (in the scene).
    from: M4,
    /// How it is carried: placed at rest in the scene (both hands), or as the hand sees it.
    carry: M4,
    /// One hand: the thing as the hand sees it as it is taken.
    taken: M4,
    end: Option<End>,
    /// On the belt before it is taken: where, for the body at rest; and after it is let go of.
    hung: Option<M4>,
    back: Option<M4>,
    /// It does not come along: it turns about its hinge, hands on it.
    swing: Option<Swing>,
    /// No thing at all but another figure's hand.
    meet: Option<Meet>,
    /// Turned as the body is, not as the hand; and one to hide behind.
    upright: bool,
    shield: bool,
    /// On the shoulder, one hand on it; it goes with the body as a thing in both hands does.
    shoulder: bool,
    /// Moments the wrist turns it some way.
    wrists: Vec<Wrist>,
}

/// A long thing in one hand pointing some way for a while, whatever the arm does.
#[derive(Debug)]
struct Wrist {
    on: (f64, f64),
    off: (f64, f64),
    /// When its way was told.
    then: f64,
    /// From the grip to its far end as it sees itself; which way that is to point, for a body
    /// at rest.
    own: V3,
    way: V3,
}

#[derive(Debug)]
struct Hand {
    /// Which arm of the figure.
    k: usize,
    /// Its parts, with the frame their turns are told in and the joint they turn about.
    upper: (usize, M4, V3),
    lower: Option<(usize, M4, V3)>,
    /// Where it takes hold, on the thing itself.
    grip: V3,
}

#[derive(Debug)]
struct End {
    start: f64,
    let_go: f64,
    done: f64,
    /// Where it ends up (in the scene).
    to: M4,
    /// One hand: the thing as the hand sees it as it is let go.
    given: M4,
    flight: Option<Flight>,
}

#[derive(Debug)]
struct Flight {
    seconds: f64,
    /// Downward pull, in the scene's units.
    pull: f64,
    from: M4,
    /// Tumbles about this as it goes.
    axis: V3,
    /// Rolls along the ground instead, slowing down: how big round it is.
    roll: Option<f64>,
}

/// What a move with a thing in it does.
#[derive(Clone, Copy, PartialEq)]
enum Doing {
    Take,
    Put,
    Throw,
    Open,
    Close,
    Meet,
    Strike,
    Shoot,
    Drag,
    Dress,
    Tend,
    Kick,
}

fn doing(a: &Act) -> Option<Doing> {
    if ACTIONS[a.action].names[0] == "sapla" {
        return Some(Doing::Strike); // with or without someone to stab
    }
    a.object
        .as_ref()
        .filter(|_| !ACTIONS[a.action].walls && !ACTIONS[a.action].covers)?;
    match ACTIONS[a.action].names[0] {
        "tut" => Some(Doing::Take),
        "birak" | "ver" => Some(Doing::Put),
        "pas" => Some(Doing::Kick),
        "ac" => Some(Doing::Open),
        "kapat" => Some(Doing::Close),
        "firlat" => Some(Doing::Throw),
        "el-sik" | "cak" | "kaldir" => Some(Doing::Meet),
        "surukle" | "kurtar" => Some(Doing::Drag),
        "sar" => Some(Doing::Dress),
        "timar" | "yemle" | "yedek" if !a.beasts_only => Some(Doing::Tend),
        "ok-at" => Some(Doing::Shoot),
        _ if ACTIONS[a.action].hits.is_some() => Some(Doing::Strike),
        _ => None,
    }
}

fn smooth(t: f64, a: f64, b: f64) -> f64 {
    let x = ((t - a) / (b - a).max(1e-9)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Between two places of a thing, turning the short way about its own middle.
pub(super) fn mix(a: &M4, b: &M4, x: f64, mid: V3) -> M4 {
    let ((_, q, s), (_, q1, s1)) = (m_decompose(a), m_decompose(b));
    let at = lerp(m_point(a, mid), m_point(b, mid), x);
    around(at, q_lerp(q, q1, x), lerp(s, s1, x), mid)
}

/// A thing with its middle at a point.
fn around(at: V3, q: Q, s: V3, mid: V3) -> M4 {
    m_trs(sub(at, q_rot(q, mul(s, mid))), q, s)
}

/// The shortest turn from one direction to another.
fn turn_to(a: V3, b: V3) -> Q {
    let axis = cross(a, b);
    if len(axis) < 1e-9 {
        return QI;
    }
    q_axis_angle(axis, dot(a, b).clamp(-1.0, 1.0).acos().to_degrees())
}

/// A thing's own box: its middle and half sizes as it sees itself, and those in the scene.
pub(super) struct Size {
    pub mid: V3,
    half: V3,
    pub real: V3,
}

pub(super) fn size(glb: &Glb, nodes: &[Node], i: usize) -> Option<Size> {
    let back = m_inverse(&local_matrix(&nodes[i]))?;
    let (lo, hi) = own_bounds(glb, nodes, i, &back)?;
    let (_, _, s) = m_decompose(&rest_world(nodes, i));
    let half = scale(sub(hi, lo), 0.5);
    Some(Size {
        mid: scale(add(lo, hi), 0.5),
        half,
        real: std::array::from_fn(|k| half[k] * s[k].abs()),
    })
}

impl Size {
    /// How far it reaches from its middle along `d` (in the scene), turned by `q`.
    fn along(&self, q: Q, d: V3) -> f64 {
        (0..3)
            .map(|k| {
                let mut e = [0.0; 3];
                e[k] = self.real[k];
                dot(q_rot(q, e), d).abs()
            })
            .sum()
    }

    /// Longest side first.
    fn order(&self) -> [usize; 3] {
        let mut o = [0, 1, 2];
        o.sort_by(|&a, &b| self.real[b].total_cmp(&self.real[a]));
        o
    }

    /// Too big for one hand, for a figure with legs this long.
    fn wide(&self, leg: f64) -> bool {
        2.0 * self.real[self.order()[1]] > 0.3 * leg
    }

    fn long(&self) -> bool {
        let o = self.order();
        self.real[o[0]] > 2.5 * self.real[o[1]]
    }
}

fn thing(glb: &Glb, nodes: &[Node], a: &Act) -> Result<(usize, Size), String> {
    let name = a.object.as_deref().unwrap_or_default();
    let i = find_node(nodes, name)?;
    let s = size(glb, nodes, i).ok_or(format!("'{name}' has no shape to take hold of"))?;
    Ok((i, s))
}

/// Something long for one hand: a sword, a stick.
pub(super) fn is_blade(glb: &Glb, nodes: &[Node], a: &Act) -> Result<bool, String> {
    let (_, s) = thing(glb, nodes, a)?;
    Ok(s.long() && a.both != Some(true))
}

/// Bends the figure just as deep as its arms need for a thing: not at all for one on a table,
/// down to its heels for one on the ground.
pub(super) fn bend(
    glb: &Glb,
    nodes: &[Node],
    a: &Act,
    home: &M4,
    who: &mut Performer,
) -> Result<(), String> {
    if a.at.is_some() {
        // Handed over standing: it is where the hands are, not low down.
        return Ok(());
    }
    let (take, at) = match doing(a) {
        Some(Doing::Take) => (true, TAKE.0),
        Some(Doing::Put) => (false, PUT.0),
        Some(Doing::Open | Doing::Close) => (true, swing::OPEN.0),
        _ => return Ok(()),
    };
    let unit = len(m_dir(home, [0.0, 1.0, 0.0]));
    let (i, s) = thing(glb, nodes, a)?;
    let world = rest_world(nodes, i);
    let (_, q, _) = m_decompose(&world);
    let half = s.along(q, [0.0, 1.0, 0.0]);
    // Both hands take it by its sides, one from above.
    let both = a.both.unwrap_or(s.wide(who.leg * unit));
    let over = if both { 0.0 } else { half };
    let floor = m_point(home, [who.hips[0], who.floor, who.hips[2]])[1];
    let turns = matches!(doing(a), Some(Doing::Open | Doing::Close));
    let high = if turns {
        let s = swing::handle(a, &s, &world, home, who)?;
        s[1] - floor
    } else if take {
        m_point(&world, s.mid)[1] + over - floor
    } else if let Some(i) = a.onto.as_deref().and_then(|n| find_node(nodes, n).ok()) {
        // Where what it goes on stood when the scene was made.
        let top = size(glb, nodes, i).map_or(0.0, |b| {
            let m = rest_world(nodes, i);
            let (_, q, _) = m_decompose(&m);
            m_point(&m, b.mid)[1] + b.along(q, [0.0, 1.0, 0.0])
        });
        top - floor + 2.0 * half + over
    } else {
        a.height.unwrap_or(0.0) + half + over
    };
    let Some(arm) = who.arms.first() else {
        return Ok(());
    };
    let (shoulder, joint) = (arm.shoulder, arm.elbow.unwrap_or(arm.hand));
    let reach = 0.94 * (len(sub(joint, shoulder)) + len(sub(arm.hand, joint)));
    // Somewhere in front of its feet; further off where a drawer needs room to come out.
    let ahead = if turns && swing::drawer(a) { 0.7 } else { 0.5 };
    let goal = add(
        scale(who.front, dot(who.hips, who.front) + ahead * who.leg),
        [0.0, who.floor + high / unit, 0.0],
    );
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..20 {
        who.low = 0.5 * (lo + hi);
        let v = sub(m_point(&who.pose(at).body, shoulder), goal);
        // Seen from the side.
        let far = dot(v, who.front).hypot(v[1]);
        if v[1] > 0.0 && far > reach {
            lo = who.low;
        } else {
            hi = who.low;
        }
    }
    if turns {
        // Leans into it a little in any case.
        who.low = who.low.max(0.25);
    }
    Ok(())
}

impl Hold {
    /// Hands that go somewhere with nothing in them.
    fn empty(body: usize, who: Performer, hands: Vec<Hand>, on: (f64, f64)) -> Hold {
        Hold {
            body,
            object: body,
            who,
            both: true,
            mid: [0.0; 3],
            real: [0.0; 3],
            unit: 1.0,
            hands,
            start: on.0,
            grab: on.1,
            ready: on.1,
            from: M_ID,
            carry: M_ID,
            taken: M_ID,
            end: None,
            hung: None,
            back: None,
            swing: None,
            meet: None,
            upright: false,
            shield: false,
            shoulder: false,
            wrists: Vec::new(),
        }
    }

    /// The parts its hands are on the ends of.
    pub fn parts(&self) -> impl Iterator<Item = usize> + '_ {
        let last = |h: &Hand| h.lower.as_ref().unwrap_or(&h.upper).0;
        self.hands.iter().map(last)
    }

    /// From when to when fingers are round it, and how far they close.
    pub fn grasp(&self) -> Option<(f64, f64, Shape)> {
        if self.meet.is_some() {
            return None; // the move itself knows
        }
        let from = self.grab - 0.16;
        if let Some(s) = &self.swing {
            return Some((from, s.done, face::ROUND));
        }
        let to = self.end.as_ref().map_or(f64::INFINITY, |e| e.let_go + 0.12);
        if self.both {
            return Some((from, to, face::LOOSE.mix(&face::FLAT, 0.4)));
        }
        Some((from, to, face::GRIP.mix(&face::ROUND, self.thick())))
    }

    /// From a handle (0) to a thing as thick as the hand is deep (1).
    fn thick(&self) -> f64 {
        let r = self.real.into_iter().fold(f64::MAX, f64::min);
        ((r / (self.who.leg * self.unit) - 0.025) / 0.06).clamp(0.0, 1.0)
    }

    /// A door, lid or lever rather than something to carry.
    pub(super) fn swings(&self) -> bool {
        self.swing.is_some()
    }

    /// How much an arm of a figure is busy with a door, or a thing of its own, at `t` (0..1).
    pub(super) fn opens(&self, body: usize, arm: usize, t: f64) -> f64 {
        let hand = self.hands.iter().any(|h| h.k == arm);
        if self.body != body || !hand || self.start > t {
            return 0.0;
        }
        match (&self.swing, &self.meet, self.both) {
            (Some(_), ..) => self.weight(t),
            (_, None, false) => {
                let on = if t < self.grab {
                    smooth(t, self.start, self.grab)
                } else {
                    1.0
                };
                let off = self.end.as_ref().map_or(0.0, |e| match e.flight {
                    // Lets the arm swing through.
                    Some(_) => smooth(t, e.let_go + 0.1, e.let_go + 0.6),
                    None => smooth(t, e.let_go, e.done + 0.2),
                });
                on * (1.0 - off)
            }
            _ => 0.0,
        }
    }

    /// How much a hand is on the thing rather than where the figure's move has it.
    fn weight(&self, t: f64) -> f64 {
        let on = smooth(t, self.start, self.grab);
        if let Some(m) = &self.meet {
            return m.hold(t);
        }
        if let Some(s) = &self.swing {
            return if t < self.grab { on } else { s.hold(t) };
        }
        let (end, off) = match &self.end {
            Some(e) => (t >= e.start, 1.0 - smooth(t, e.let_go, e.done)),
            None => (false, 1.0),
        };
        if self.both {
            return if t < self.grab { on } else { off };
        }
        match &self.end {
            Some(e) if end && e.flight.is_none() => {
                if t < e.let_go {
                    smooth(t, e.start, e.let_go)
                } else {
                    off
                }
            }
            _ if t < self.grab => on,
            _ => 1.0 - smooth(t, self.grab, self.ready),
        }
    }
}

impl Plan {
    /// What the body has done to itself since rest, in the scene.
    fn swept(&self, body: usize, t: f64) -> M4 {
        let back = m_inverse(&rest_world(&self.nodes, body)).unwrap_or(M_ID);
        m_mul(&self.world_of(body, t), &back)
    }

    /// Where a body is in the scene: its middle, wherever in the file its node has its origin.
    fn stands(&self, glb: &Glb, body: usize, t: f64) -> V3 {
        let mid = node_bounds(glb, &self.nodes, body)
            .map_or(self.nodes[body].t, |(lo, hi)| scale(add(lo, hi), 0.5));
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        m_point(&self.swept(body, t), m_point(&home, mid))
    }

    /// Gives the move on a line of the script another performance.
    fn recast(&mut self, line: usize, who: &Performer) {
        let who = Arc::new(Show::Person(who.clone()));
        for (_, tr) in &mut self.tracks {
            for seg in tr.moves.iter_mut().chain(&mut tr.rots).chain(&mut tr.over) {
                if seg.line != line {
                    continue;
                }
                if seg.performer.is_some() {
                    seg.performer = Some(who.clone());
                }
                if let Some(b) = &seg.body {
                    let mut b = Seg::clone(b);
                    b.performer = Some(who.clone());
                    seg.body = Some(Arc::new(b));
                }
            }
        }
    }

    /// Where a held thing is in the scene, from the moment it is first taken.
    pub(super) fn held_at(&self, ni: usize, t: f64) -> Option<M4> {
        if let Some(m) = self.arrow_at(ni, t).or_else(|| self.cord_at(ni, t)) {
            return Some(m);
        }
        if let Some(m) = self.paddle_at(ni, t) {
            return Some(m);
        }
        if let Some(m) = self.together_at(ni, t) {
            return Some(m);
        }
        self.held_by_hand(ni, t)
    }

    /// Where a held thing is as the hands that took it have it, leaving aside a tool being plied.
    pub(super) fn held_by_hand(&self, ni: usize, t: f64) -> Option<M4> {
        let mut all = self
            .holds
            .iter()
            .rev()
            .filter(|h| h.object == ni && h.meet.is_none());
        let Some(h) = all.find(|h| h.grab <= t) else {
            // Not yet in hand: on the belt, if that is where it comes from.
            let mut all = self.holds.iter().filter(|h| h.object == ni);
            let h = all.find(|h| h.hung.is_some())?;
            return Some(self.before(h, t));
        };
        if let Some(s) = &h.swing {
            return Some(s.at(t));
        }
        if let Some(e) = h.end.as_ref().filter(|e| t >= e.let_go) {
            let Some(f) = &e.flight else {
                return Some(self.after(h, e, t));
            };
            let x = ((t - e.let_go) / f.seconds).clamp(0.0, 1.0);
            if let Some(r) = f.roll {
                // Fast off the foot, slower and slower till it stops.
                let x = 1.0 - (1.0 - x) * (1.0 - x);
                let m = mix(&f.from, &e.to, x, h.mid);
                let (p, q) = (m_point(&f.from, h.mid), m_point(&e.to, h.mid));
                let gone = len(sub(q, p)) * x / r.max(1e-6);
                let (_, turned, s) = m_decompose(&m);
                let q = q_mul(q_axis_angle(f.axis, gone.to_degrees()), turned);
                return Some(around(m_point(&m, h.mid), q, s, h.mid));
            }
            let mut m = mix(&f.from, &e.to, x, h.mid);
            m[13] += 0.5 * f.pull * f.seconds * f.seconds * x * (1.0 - x);
            let (_, q, s) = m_decompose(&m);
            let q = q_mul(q_axis_angle(f.axis, -360.0 * x), q);
            return Some(around(m_point(&m, h.mid), q, s, h.mid));
        }
        let put = h.end.as_ref().filter(|e| t > e.start && e.flight.is_none());
        let rise = smooth(t, h.grab, h.ready);
        let lower = put.map(|e| (e, smooth(t, e.start, e.let_go)));
        if h.both {
            let with = m_mul(&self.swept(h.body, t), &h.carry);
            let m = if rise < 1.0 {
                mix(&h.from, &with, rise, h.mid)
            } else {
                with
            };
            return Some(match lower {
                Some((e, x)) => mix(&m, &e.to, x, h.mid),
                None => m,
            });
        }
        let mut m = mix(&h.taken, &h.carry, rise, h.mid);
        if let Some((e, x)) = lower {
            m = mix(&m, &e.given, x, h.mid);
        }
        let mut m = m_mul(&self.hand(h, t), &m);
        let grip = h.hands[0].grip;
        if h.upright {
            let (_, q, s) = m_decompose(&m);
            let body = m_mul(&self.swept(h.body, t), &rest_world(&self.nodes, ni));
            let (_, stands, _) = m_decompose(&body);
            let w = rise * (1.0 - lower.map_or(0.0, |(_, x)| x));
            m = around(m_point(&m, grip), q_lerp(q, stands, w), s, grip);
            if let Some(tip) = self.poured(ni, t) {
                let (_, q, s) = m_decompose(&m);
                m = around(m_point(&m, grip), q_mul(tip, q), s, grip);
            }
        }
        for w in &h.wrists {
            let x = smooth(t, w.on.0, w.on.1) * (1.0 - smooth(t, w.off.0, w.off.1));
            if x > 0.0 {
                let (_, q, s) = m_decompose(&m);
                let now = norm(q_rot(q, mul(s, w.own)));
                let front = norm(m_dir(&self.swept(h.body, w.then), w.way));
                let to = q_norm(q_mul(turn_to(now, front), q));
                m = around(m_point(&m, grip), q_lerp(q, to, x), s, grip);
            }
        }
        Some(m)
    }

    /// Where a thing is before it is taken, and after it is let go of.
    fn before(&self, h: &Hold, t: f64) -> M4 {
        h.hung.map_or(h.from, |m| m_mul(&self.swept(h.body, t), &m))
    }

    fn after(&self, h: &Hold, e: &End, t: f64) -> M4 {
        h.back.map_or(e.to, |m| m_mul(&self.swept(h.body, t), &m))
    }

    /// The part a thing in one hand goes with.
    fn hand(&self, h: &Hold, t: f64) -> M4 {
        let hand = &h.hands[0];
        self.world_of(hand.lower.as_ref().unwrap_or(&hand.upper).0, t)
    }

    /// Where a hand goes for its thing, in the scene.
    fn goal(&self, h: &Hold, hand: &Hand, t: f64) -> V3 {
        if let Some(m) = &h.meet {
            if !m.path.is_empty() {
                let at = bow::along(&m.path, t);
                let with = m.then.and_then(|x| self.carried(h.body, x, t));
                return with.map_or(at, |w| m_point(&w, at));
            }
            return match m.struck {
                Some((who, until)) => m_point(&self.swept(who, t.min(until)), hand.grip),
                None => self.meeting(m, t),
            };
        }
        let on = |m: &M4| m_point(m, hand.grip);
        if t < h.grab {
            return on(&self.before(h, t));
        }
        if h.both {
            return on(&self.held_by_hand(h.object, t).unwrap_or(h.from));
        }
        // Coming up (or away) with the body from where it was.
        let since = |m: &M4, then: f64| {
            let back = m_inverse(&self.swept(h.body, then)).unwrap_or(M_ID);
            m_point(&m_mul(&self.swept(h.body, t), &back), on(m))
        };
        match &h.end {
            Some(e) if t >= e.let_go => since(&e.to, e.let_go),
            Some(e) if t >= e.start => on(&self.after(h, e, t)),
            _ => since(&h.from, h.grab),
        }
    }

    /// The turn an arm's part has from holding on to something: how much of it counts, the turn,
    /// and what it turns about.
    pub(super) fn held_turn(&self, ni: usize, t: f64) -> Option<(f64, Q, V3)> {
        let of = |h: &Hand| h.upper.0 == ni || h.lower.as_ref().is_some_and(|l| l.0 == ni);
        for h in self.holds.iter().rev().filter(|h| h.start <= t) {
            let Some(hand) = h.hands.iter().find(|x| of(x)) else {
                continue;
            };
            // Plied as a tool, the thing goes where the hands do, not they where it is.
            let w = h.weight(t) * (1.0 - self.plied(h.object, t));
            if w <= 0.0 {
                continue;
            }
            // In the frame the figure is measured in, as if its body had not moved.
            let frame = self.nodes[h.body]
                .parent
                .map_or(M_ID, |p| rest_world(&self.nodes, p));
            let back = m_inverse(&m_mul(&self.swept(h.body, t), &frame)).unwrap_or(M_ID);
            let at = m_point(&back, self.goal(h, hand, t));
            let (q, bend) = h.who.arm_to(&h.who.arms[hand.k], at);
            let (q, (_, into, pivot)) = match &hand.lower {
                Some(l) if l.0 == ni => (q_axis_angle(h.who.side(), bend), l),
                _ => (q, &hand.upper),
            };
            let v = [q[0], q[1], q[2]];
            let ax = scale(norm(m_dir(into, v)), len(v));
            return Some((w, [ax[0], ax[1], ax[2], q[3]], *pivot));
        }
        None
    }

    /// Reads who takes what when out of the script, and works out how it is held.
    pub(super) fn add_holds(
        &mut self,
        glb: &Glb,
        script: &Script,
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let mut all: Vec<(&Motion, &Act, Doing)> = Vec::new();
        for m in &script.motions {
            if let Kind::Act(a) = &m.kind {
                if paddle::plies(ACTIONS[a.action].names[0]) && !a.beasts_only {
                    self.add_paddle(glb, (m, a), zup)
                        .map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
                }
                all.extend(doing(a).map(|d| (m, &**a, d)));
            }
            if let Kind::Beast(b) = &m.kind {
                let line = m.line + PARTNER;
                let other = script.motions.iter().find(|o| o.line == line);
                if let (BeastDoing::Act(a), Some(other)) = (&b.doing, other) {
                    self.add_hit(beast::ACTIONS[a.action].names[1], a, other);
                }
            }
        }
        // What is in hand from the beginning comes first; what is handed over, before it is
        // taken.
        all.sort_by(|a, b| {
            a.0.start
                .total_cmp(&b.0.start)
                .then(b.1.held.cmp(&a.1.held))
                .then((a.0.line >= PARTNER).cmp(&(b.0.line >= PARTNER)))
        });
        for (m, a, what) in all {
            let body = find_node(&self.nodes, &m.node)?;
            if what == Doing::Drag || what == Doing::Dress {
                self.add_care(glb, (m, a, what == Doing::Drag), script, zup, warnings)
                    .map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
                continue;
            }
            if what == Doing::Kick {
                self.add_kick(glb, (m, a), script, zup, warnings)
                    .map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
                continue;
            }
            if what == Doing::Tend {
                self.add_tend(glb, (m, a), script, zup, warnings)
                    .map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
                continue;
            }
            if what == Doing::Meet {
                let line = m.line + PARTNER;
                let other = script.motions.iter().find(|o| o.line == line);
                let other = other.ok_or(format!("line {}: nobody to do it with", m.line))?;
                self.add_meet(glb, (m, a), other, zup, warnings)
                    .map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
                continue;
            }
            if what == Doing::Strike || what == Doing::Shoot {
                let line = m.line + PARTNER;
                let other = script.motions.iter().find(|o| o.line == line);
                let done = if what == Doing::Shoot {
                    self.add_shot(glb, (m, a), other, zup, warnings)
                } else {
                    self.add_strike(glb, (m, a), other, zup, warnings)
                };
                done.map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
                continue;
            }
            let object = a
                .object
                .as_deref()
                .and_then(|n| find_node(&self.nodes, n).ok());
            let barrow = match what {
                Doing::Take => a.barrow || a.together,
                Doing::Put => object.is_some_and(|o| self.is_barrow(o) || self.is_together(o)),
                _ => false,
            };
            if barrow {
                let seg = self.tracks.iter().find(|(i, _)| *i == body);
                let seg = seg.and_then(|(_, tr)| {
                    let mut all = tr.moves.iter().chain(&tr.over);
                    all.find(|s| s.line == m.line).map(|s| (s.start, s.end))
                });
                let span = seg.unwrap_or((m.start, m.start));
                let done = match (what, object) {
                    (Doing::Put, Some(o)) if self.is_together(o) => {
                        self.put_together((o, body), span)
                    }
                    (Doing::Put, Some(o)) => self.put_barrow(o, span),
                    _ if a.together => self.add_together(glb, (m, a), span, zup),
                    _ => self.add_barrow(glb, (m, a), span, zup),
                };
                done.map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
                continue;
            }
            let hand = crate::face::free_hand(&script.motions, m, a).unwrap_or(None);
            self.add_hold(glb, (m, a, what), (body, hand), zup, warnings)
                .map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
        }
        self.check_together(warnings);
        self.check_turns(script, warnings);
        for m in &script.motions {
            if let Kind::Act(a) = &m.kind {
                if ACTIONS[a.action].names[0] == "dok" && !a.beasts_only {
                    self.add_pour(glb, (m, a), zup, warnings)
                        .map_err(|e| format!("line {}: {e}", m.line % crate::lang::BELT))?;
                }
            }
        }
        for h in &self.holds {
            let arms = h.hands.iter();
            let arms = arms.flat_map(|h| [Some(h.upper.0), h.lower.as_ref().map(|l| l.0)]);
            for i in arms.chain([Some(h.object)]).flatten() {
                if !self.tracks.iter().any(|(k, _)| *k == i) {
                    self.tracks.push((i, Track::default()));
                }
            }
        }
        for i in self.bow_nodes() {
            if !self.tracks.iter().any(|(k, _)| *k == i) {
                self.tracks.push((i, Track::default()));
            }
        }
        Ok(())
    }

    fn add_hold(
        &mut self,
        glb: &Glb,
        (m, a, what): (&Motion, &Act, Doing),
        (body, hand): (usize, Option<usize>),
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let name = a.object.as_deref().unwrap_or_default();
        let (object, size) = thing(glb, &self.nodes, a)?;
        let mut up = Some(object);
        while let Some(i) = up {
            if i == body {
                return Err(format!("'{name}' is a part of the figure itself"));
            }
            up = self.nodes[i].parent;
        }
        if a.repeats(m) {
            return Err(format!("{} cannot repeat", a.verb));
        }
        let seg = self.tracks.iter().find(|(i, _)| *i == body);
        let seg = seg.and_then(|(_, tr)| {
            let mut all = tr.moves.iter().chain(&tr.over);
            all.find(|s| s.line == m.line).map(|s| (s.start, s.end))
        });
        let (start, end) = seg.unwrap_or((m.start, m.start));
        let part = |x: f64| start + (end - start) * x;
        let open = self.holds.iter().rposition(|h| {
            h.object == object && h.end.is_none() && h.swing.is_none() && h.meet.is_none()
        });
        if matches!(what, Doing::Open | Doing::Close) {
            if open.is_some() {
                return Err(format!("'{name}' is in someone's hands; bırak it first"));
            }
            self.swing(
                glb,
                a,
                (body, object, &size),
                (start, end, hand),
                zup,
                (m.line, warnings),
            )?;
            self.check_reach(name, warnings, m.line);
            return Ok(());
        }
        if what == Doing::Take || open.is_none() {
            if let Some(k) = open {
                let who = &self.nodes[self.holds[k].body].name;
                return Err(format!(
                    "'{name}' is already held by '{who}'; bırak it first"
                ));
            }
            let held = a.held || what != Doing::Take;
            // Out of another's hand: it has it as that one lets go.
            let given = match (&a.at, what) {
                (Some(from), Doing::Take) => {
                    let giver = find_node(&self.nodes, from)?;
                    let h = self
                        .holds
                        .iter()
                        .rev()
                        .find(|h| h.object == object && h.body == giver && h.end.is_some());
                    let e = h.and_then(|h| h.end.as_ref());
                    let e = e.ok_or(format!("'{from}' has no '{name}' to hand over"))?;
                    // Thrown: it has it as it comes to its hands.
                    Some(e.let_go + e.flight.as_ref().map_or(0.0, |f| f.seconds))
                }
                _ => None,
            };
            let when = if held {
                // Before the beginning, so it is all in place.
                [f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY]
            } else if let Some(t) = given {
                [start.min(t - 0.5), t, part(TAKE.1).max(t + 0.35)]
            } else {
                [start, part(TAKE.0), part(TAKE.1)]
            };
            self.take(glb, a, body, (object, &size), when, zup)?;
            self.add_cords(glb, a, object)?;
            if !held {
                let t = part(TAKE.0);
                let at = m_point(&self.world_of(object, t), size.mid);
                self.turn_in_seat(m.line, body, at, t);
                self.check_reach(name, warnings, m.line);
            }
        }
        if what == Doing::Take {
            return Ok(());
        }
        let k = open.unwrap_or(self.holds.len() - 1);
        if self.holds[k].body != body {
            let who = &self.nodes[self.holds[k].body].name;
            return Err(format!("'{name}' is held by '{who}', not '{}'", m.node));
        }
        if self.holds[k].both && what == Doing::Throw {
            return Err(format!(
                "'{name}' is held in both hands; take it in one to throw it: tut {name}, tek-el"
            ));
        }
        if what == Doing::Throw {
            self.throws
                .push(json!({ "time": short(part(THROWN)), "thing": name }));
            // Crouching behind something it comes up to throw.
            let t = part(THROWN);
            if let (Some((p, u)), Some(mut own)) = (self.low(body, t, m.line), self.cast(m.line)) {
                own.raise = p.leans(u) + 5.0;
                self.recast(m.line, &own);
            }
        }
        let caught = match (&a.at, what) {
            (Some(to), Doing::Throw) => {
                Some(self.catch_at(glb, k, to, part(THROWN), warnings, m.line)?)
            }
            _ => None,
        };
        let onto = match a.onto.as_deref().filter(|_| what == Doing::Put) {
            Some(on) => {
                let below = find_node(&self.nodes, on)?;
                if below == object {
                    return Err(format!("'{name}' cannot go on top of itself"));
                }
                let top = self.top_of(glb, below, part(PUT.0));
                Some(top.ok_or(format!("'{on}' has no shape to put '{name}' on"))?)
            }
            None => caught,
        };
        let mut end = self.let_go(a, what, k, &size, (start, &part), (zup, onto));
        if let (Some(to), Doing::Put) = (&a.at, what) {
            end.to = self.hand_over(glb, k, to, &end, warnings, m.line)?;
        }
        if a.belt && what == Doing::Put {
            let h = &self.holds[k];
            let home = self.nodes[body]
                .parent
                .map_or(M_ID, |p| rest_world(&self.nodes, p));
            let left = h.hands.first().is_some_and(|h| h.k == 0);
            let m = self.belt_place(&h.who, &home, (object, &size), left);
            end.to = m_mul(&self.swept(body, end.let_go), &m);
            self.holds[k].back = Some(m);
        }
        self.holds[k].end = Some(end);
        // Now that the hand knows where it goes: the thing as it sees it there.
        let h = &self.holds[k];
        let e = h.end.as_ref().expect("just set");
        let back = m_inverse(&self.hand(h, e.let_go)).unwrap_or(M_ID);
        let given = m_mul(&back, &e.to);
        self.holds[k].end.as_mut().expect("just set").given = given;
        if what == Doing::Put {
            let to = m_point(&self.holds[k].end.as_ref().expect("just set").to, size.mid);
            self.turn_in_seat(m.line, body, to, part(PUT.0));
            self.check_reach(name, warnings, m.line);
        }
        Ok(())
    }

    /// Where a thing is held out to another figure: half way between the two, as high as it is
    /// carried and turned as it is.
    fn hand_over(
        &self,
        glb: &Glb,
        k: usize,
        to: &str,
        end: &End,
        warnings: &mut Vec<String>,
        line: usize,
    ) -> Result<M4, String> {
        let h = &self.holds[k];
        let other = find_node(&self.nodes, to)?;
        if other == h.body {
            return Err("it cannot hand a thing to itself".into());
        }
        let t = end.let_go;
        let stands = |i: usize| self.stands(glb, i, t);
        let (a, b) = (stands(h.body), stands(other));
        let carried = self.held_by_hand(h.object, end.start).unwrap_or(end.to);
        let (_, q, s) = m_decompose(&carried);
        let half = lerp(a, b, 0.5);
        let home = self.nodes[h.body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let leg = h.who.leg * unit;
        // Held up as high as the arm reaches out that far, by the grip of the hand that has it.
        let hand = &h.hands[0];
        let arm = &h.who.arms[hand.k];
        let joint = arm.elbow.unwrap_or(arm.hand);
        let reach = 0.9 * unit * (len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint)));
        let shoulder = m_point(&self.swept(h.body, t), m_point(&home, arm.shoulder));
        let grip = if h.both { h.mid } else { hand.grip };
        let lift = m_point(&carried, grip)[1] - m_point(&carried, h.mid)[1];
        let out = len([half[0] - shoulder[0], 0.0, half[2] - shoulder[2]]).min(reach);
        let high = shoulder[1] - (reach * reach - out * out).sqrt() - lift;
        let apart = len([b[0] - a[0], 0.0, b[2] - a[2]]);
        if apart > 1.6 * leg {
            warnings.push(format!(
                "line {}: '{to}' is {apart:.2} away, too far to hand it over; have the two stand about an arm's length apart, facing each other",
                line % crate::lang::BELT
            ));
        }
        Ok(around([half[0], high, half[2]], q, s, h.mid))
    }

    /// Where a thing thrown to another figure comes to its hands: in front of its chest, on the
    /// side of the one throwing.
    fn catch_at(
        &self,
        glb: &Glb,
        k: usize,
        to: &str,
        t: f64,
        warnings: &mut Vec<String>,
        line: usize,
    ) -> Result<V3, String> {
        let h = &self.holds[k];
        let other = find_node(&self.nodes, to)?;
        if other == h.body {
            return Err("it cannot throw a thing to itself".into());
        }
        let stands = |i: usize| self.stands(glb, i, t);
        let (a, b) = (stands(h.body), stands(other));
        let home = self.nodes[h.body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let leg = h.who.leg * len(m_dir(&home, [0.0, 1.0, 0.0]));
        // Toward the one throwing; standing on the same spot, the way that one faces.
        let way = match norm([a[0] - b[0], 0.0, a[2] - b[2]]) {
            w if len(w) > 0.5 => w,
            _ => m_dir(&self.swept(h.body, t), m_dir(&home, h.who.front)),
        };
        // A throw by hand, not a long one: about ten metres for a figure of a man's size.
        let apart = len([a[0] - b[0], 0.0, a[2] - b[2]]);
        if apart > 12.0 * leg {
            warnings.push(format!(
                "line {}: '{to}' is {apart:.2} away, too far to throw it to; have the two stand nearer",
                line % crate::lang::BELT
            ));
        }
        // As high as its own shoulder would be there, a little below.
        let shoulder = m_point(&home, h.who.arms[h.hands[0].k].shoulder);
        let high = shoulder[1] - 0.3 * leg;
        Ok([b[0] + 0.4 * leg * way[0], high, b[2] + 0.4 * leg * way[2]])
    }

    /// A ball kicked along the ground to another figure: it rolls to stop at that one's foot just
    /// as the foot comes onto it (`tekme top govde2`).
    fn add_kick(
        &mut self,
        glb: &Glb,
        (m, a): (&Motion, &Act),
        script: &Script,
        zup: bool,
        warnings: &mut Vec<String>,
    ) -> Result<(), String> {
        let name = a.object.as_deref().unwrap_or_default();
        let (object, size) = thing(glb, &self.nodes, a)?;
        let body = find_node(&self.nodes, &m.node)?;
        let to = a.at.as_deref().ok_or("no one to kick it to")?;
        let other = find_node(&self.nodes, to)?;
        if other == body {
            return Err("it cannot kick a thing to itself".into());
        }
        // When each move of the two takes place, as their tracks have it.
        let span = |line: usize| {
            let mut all = self
                .tracks
                .iter()
                .flat_map(|(_, tr)| tr.moves.iter().chain(&tr.over));
            all.find(|s| s.line == line).map(|s| (s.start, s.end))
        };
        let (start, end) = span(m.line).unwrap_or((m.start, m.start + 0.8));
        let (from_t, to_t) = span(m.line + PARTNER).unwrap_or((end, end + 1.2));
        let hit = start + KICKED * (end - start);
        let stop = from_t + STOPPED * (to_t - from_t);
        if self.holds.iter().any(|h| {
            h.object == object && h.grab <= hit && h.end.as_ref().is_none_or(|e| e.let_go > hit)
        }) {
            return Err(format!("'{name}' is in someone's hands; bırak it first"));
        }
        let from = self
            .held_at(object, hit)
            .unwrap_or_else(|| self.world_of(object, hit));
        let who = performer(glb, &self.nodes, body, a, zup)?;
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let leg = who.leg * unit;
        // Its right foot (the one that kicks and the one that stops it) at `t`, and which way the
        // body faces then, in the scene.
        let foot = |i: usize, who: &Performer, t: f64| {
            let home = self.nodes[i]
                .parent
                .map_or(M_ID, |p| rest_world(&self.nodes, p));
            let leg = who
                .legs
                .get(1)
                .or(who.legs.first())
                .map_or(who.hips, |l| l.foot);
            let now = self.swept(i, t);
            let front = m_dir(&now, m_dir(&home, who.front));
            (
                m_point(&now, m_point(&home, leg)),
                norm([front[0], 0.0, front[2]]),
            )
        };
        let ball = m_point(&from, size.mid);
        let (feet, _) = foot(body, &who, hit);
        if len([ball[0] - feet[0], 0.0, ball[2] - feet[2]]) > 0.8 * leg {
            warnings.push(format!(
                "line {}: '{name}' is out of reach of its foot; have the figure stand right behind it",
                m.line % crate::lang::BELT
            ));
        }
        // Just in front of the other one's right foot, where the foot comes down onto it.
        let stops = script
            .motions
            .iter()
            .find(|o| o.line == m.line + PARTNER)
            .and_then(|o| match &o.kind {
                Kind::Act(b) => Some(b),
                _ => None,
            })
            .ok_or("no one to stop it")?;
        let them = performer(glb, &self.nodes, other, stops, zup)?;
        let (sole, faces) = foot(other, &them, stop);
        let ahead = 0.3
            * them.leg
            * len(m_dir(
                &self.nodes[other]
                    .parent
                    .map_or(M_ID, |p| rest_world(&self.nodes, p)),
                [0.0, 1.0, 0.0],
            ));
        let at = add(sole, scale(faces, ahead));
        let (_, q, s) = m_decompose(&from);
        let to_m = around([at[0], ball[1], at[2]], q, s, size.mid);
        let rolled = sub(m_point(&to_m, size.mid), ball);
        let apart = len(rolled);
        if apart > 10.0 * leg {
            warnings.push(format!(
                "line {}: '{to}' is {apart:.2} away, too far to kick it to; have the two stand nearer",
                m.line % crate::lang::BELT
            ));
        }
        let (_, turned, _) = m_decompose(&from);
        let r = size.along(turned, [0.0, 1.0, 0.0]);
        let seconds = (stop - hit).max(0.2);
        let axis = norm(cross([0.0, 1.0, 0.0], norm([rolled[0], 1e-9, rolled[2]])));
        self.holds.push(Hold {
            body,
            object,
            who,
            both: true,
            mid: size.mid,
            real: size.real,
            unit,
            hands: Vec::new(),
            start: hit,
            grab: hit,
            ready: hit,
            from,
            carry: from,
            taken: from,
            end: Some(End {
                start: hit,
                let_go: hit,
                done: hit,
                to: to_m,
                given: M_ID,
                flight: Some(Flight {
                    seconds,
                    pull: 0.0,
                    from,
                    axis,
                    roll: Some(r),
                }),
            }),
            hung: None,
            back: None,
            swing: None,
            meet: None,
            upright: false,
            shield: false,
            shoulder: false,
            wrists: Vec::new(),
        });
        Ok(())
    }

    /// The middle of the top of a thing at `t`, in the scene.
    fn top_of(&self, glb: &Glb, i: usize, t: f64) -> Option<V3> {
        let size = size(glb, &self.nodes, i)?;
        let m = self.world_of(i, t);
        let corners = (0..8).map(|c| {
            let d: V3 = std::array::from_fn(|k| {
                if c >> k & 1 == 1 {
                    size.half[k]
                } else {
                    -size.half[k]
                }
            });
            m_point(&m, add(size.mid, d))
        });
        let top = corners.map(|p| p[1]).fold(f64::MIN, f64::max);
        let mid = m_point(&m, size.mid);
        Some([mid[0], top, mid[2]])
    }

    /// One in a saddle or a seat turns its upper body to what it takes or leaves there.
    fn turn_in_seat(&mut self, line: usize, body: usize, to: V3, t: f64) {
        let Some(who) = self.cast(line).filter(|_| self.riding(body, t).is_some()) else {
            return;
        };
        let home = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let ahead = norm(m_dir(&home, who.front));
        let hips = m_point(&self.swept(body, t), m_point(&home, who.hips));
        self.turn_to_it(line, (body, ahead), sub(to, hips), t);
    }

    /// Warns when a hand does not get to where it takes (or leaves) its thing.
    fn check_reach(&self, name: &str, warnings: &mut Vec<String>, line: usize) {
        let h = self.holds.last().expect("just added");
        let t = h.end.as_ref().map_or(h.grab, |e| e.let_go - 1e-6);
        let frame = self.nodes[h.body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let mut most = 0.0f64;
        for hand in &h.hands {
            let last = hand.lower.as_ref().unwrap_or(&hand.upper).0;
            let back = m_inverse(&rest_world(&self.nodes, last)).unwrap_or(M_ID);
            let own = m_point(&back, m_point(&frame, h.who.arms[hand.k].hand));
            let at = m_point(&self.world_of(last, t), own);
            most = most.max(len(sub(at, self.goal(h, hand, t))));
        }
        if most > 0.12 * h.who.leg * len(m_dir(&frame, [0.0, 1.0, 0.0])) {
            let hips = m_point(
                &m_mul(&self.swept(h.body, h.start.max(0.0)), &frame),
                h.who.hips,
            );
            let to = sub(self.goal(h, &h.hands[0], t), hips);
            let away = len([to[0], 0.0, to[2]]);
            warnings.push(format!(
                "line {line}: '{name}' is {away:.2} away, out of reach by {most:.2}; have the figure stand right in front of it"
            ));
        }
    }

    fn take(
        &mut self,
        glb: &Glb,
        a: &Act,
        body: usize,
        (object, size): (usize, &Size),
        [start, grab, ready]: [f64; 3],
        zup: bool,
    ) -> Result<(), String> {
        if a.limbs.arms.is_empty() {
            return Err("to hold something it needs arms; name them with kollar=/arms=".into());
        }
        let who = performer(glb, &self.nodes, body, a, zup)?;
        let frame = |i: usize| {
            let up = self.nodes[i].parent;
            up.map_or(M_ID, |p| rest_world(&self.nodes, p))
        };
        let home = frame(body);
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let leg = who.leg * unit;
        let both = a.both.unwrap_or(size.wide(leg)) && who.arms.len() > 1;
        let (front, side) = (
            norm(m_dir(&home, who.front)),
            norm(m_dir(&home, who.side())),
        );
        let up = [0.0, 1.0, 0.0];
        // As the thing stands when it is taken, and how it is turned as the figure sees it.
        let taken = grab.max(0.0);
        let hung = match a.belt {
            true => Some(self.belt_place(&who, &home, (object, size), a.left)),
            false => None,
        };
        let from = match (hung, self.held_at(object, taken)) {
            (Some(m), _) => m_mul(&self.swept(body, taken), &m),
            (_, Some(m)) => m,
            (_, None) => self.world_of(object, taken),
        };
        let (_, turned, s) = m_decompose(&from);
        let faces = if grab.is_finite() {
            heading(&self.swept(body, taken), front)
        } else {
            QI
        };
        let turned = q_mul([-faces[0], -faces[1], -faces[2], faces[3]], turned);
        let shoulder = |k: usize| m_point(&home, who.arms[k].shoulder);
        let arm = |k: usize| {
            let joint = who.arms[k].elbow.unwrap_or(who.arms[k].hand);
            let upper = len(sub(joint, who.arms[k].shoulder));
            unit * (upper + len(sub(who.arms[k].hand, joint)))
        };
        let mut grips = Vec::new();
        let carry;
        if a.shoulder {
            // Lying along the shoulder, front to back, one hand on its front end.
            let k = usize::from(!a.left).min(who.arms.len() - 1);
            let [along, ..] = size.order();
            let mut e = [0.0; 3];
            e[along] = 1.0;
            let to = q_mul(turn_to(norm(q_rot(turned, e)), front), turned);
            let tall = size.along(to, up);
            let deep = size.along(to, front);
            let top = add(shoulder(k), scale(up, tall + 0.03 * leg));
            let mid = add(top, scale(front, -0.2 * deep));
            let m = m_trs([0.0; 3], to, s);
            carry = m_trs(sub(mid, m_dir(&m, size.mid)), to, s);
            let back = [-to[0], -to[1], -to[2], to[3]];
            let d = add(
                scale(q_rot(back, front), 0.3 * deep),
                scale(q_rot(back, up), 0.4 * tall),
            );
            grips.push((k, std::array::from_fn(|i| size.mid[i] + d[i] / s[i])));
        } else if both {
            // By its sides, level with the elbows, right in front of the belly.
            let own = who.shape.iter().filter(|p| p.0.is_none());
            let belly = own
                .map(|p| dot(m_point(&home, p.1), front))
                .fold(f64::MIN, f64::max);
            let ahead = belly + 0.05 * leg + size.along(turned, front);
            let hips = m_point(&home, who.hips);
            let high = shoulder(0)[1] - 0.5 * arm(0);
            let mid = add(
                add(scale(front, ahead), scale(side, dot(hips, side))),
                scale(up, high),
            );
            let m = m_trs([0.0; 3], turned, s);
            let at = sub(mid, m_dir(&m, size.mid));
            carry = m_trs(at, turned, s);
            let back = [-turned[0], -turned[1], -turned[2], turned[3]];
            let across = q_rot(back, side);
            let out = (0..3)
                .filter(|&k| across[k].abs() > 1e-9)
                .map(|k| size.real[k] / across[k].abs())
                .fold(f64::MAX, f64::min)
                + 0.04 * leg;
            // Out of another's hands: by the half of its sides nearer to itself, clear of theirs.
            let near = match a.at {
                Some(_) => scale(q_rot(back, front), -0.5 * size.along(turned, front)),
                None => [0.0; 3],
            };
            for (k, arm) in who.arms.iter().enumerate() {
                let d = add(scale(across, out * arm.out), near);
                let own: V3 = std::array::from_fn(|i| size.mid[i] + d[i] / s[i]);
                grips.push((k, own));
            }
        } else {
            let k = usize::from(!a.left).min(who.arms.len() - 1);
            let hand = m_point(&home, who.arms[k].hand);
            let [along, ..] = size.order();
            let mut out = [0.0; 3];
            let mut grip = size.mid;
            let mut to = turned;
            if let Some(p) = a.grip {
                // Told where: a point of the scene as it was made.
                let back = m_inverse(&rest_world(&self.nodes, object)).unwrap_or(M_ID);
                grip = m_point(&back, to_file(p, zup));
            }
            if a.upright {
                // Behind a shield, around a bow.
                if a.shield && a.grip.is_none() {
                    let back = [-turned[0], -turned[1], -turned[2], turned[3]];
                    // Clear of the fingers, where there are any.
                    let fingers = if floor_of(glb, body).is_some() {
                        0.2 * leg
                    } else {
                        0.0
                    };
                    let d = scale(q_rot(back, front), -size.along(turned, front) - fingers);
                    grip = std::array::from_fn(|i| size.mid[i] + d[i] / s[i]);
                } else if a.hangs && a.grip.is_none() {
                    // By its handle on top, hanging from the hand as a bucket does.
                    let back = [-turned[0], -turned[1], -turned[2], turned[3]];
                    let d = scale(q_rot(back, up), size.along(turned, up));
                    grip = std::array::from_fn(|i| size.mid[i] + d[i] / s[i]);
                }
            } else if size.long() {
                // By the end nearer to the hand, pointing ahead and down.
                let mut e = [0.0; 3];
                e[along] = 1.0;
                let place = m_point(&self.swept(body, taken), hand);
                let end = |x: f64| m_point(&from, add(size.mid, scale(e, x * size.half[along])));
                let near = if a.grip.is_some() {
                    (grip[along] - size.mid[along]).signum()
                } else if grab.is_finite() {
                    if len(sub(end(1.0), place)) < len(sub(end(-1.0), place)) {
                        1.0
                    } else {
                        -1.0
                    }
                } else if end(1.0)[1] < end(-1.0)[1] {
                    1.0
                } else {
                    -1.0
                };
                if a.grip.is_none() {
                    grip[along] += near * 0.8 * size.half[along];
                }
                out[along] = -near;
                let long = 1.8 * size.real[along];
                let floor = m_point(&home, [0.0, who.floor, 0.0])[1];
                let down = ((hand[1] - floor - 0.05 * leg) / long).clamp(-1.0, 0.5);
                let way = add(scale(front, (1.0 - down * down).sqrt()), scale(up, -down));
                to = q_mul(turn_to(norm(q_rot(turned, out)), way), turned);
            } else if a.grip.is_none() {
                // From above.
                let back = [-turned[0], -turned[1], -turned[2], turned[3]];
                let d = scale(q_rot(back, up), size.along(turned, up));
                grip = std::array::from_fn(|i| size.mid[i] + d[i] / s[i]);
            }
            let m = m_trs([0.0; 3], to, s);
            let at = sub(hand, m_dir(&m, grip));
            let last = a.limbs.elbows.get(k).unwrap_or(&a.limbs.arms[k]);
            let last = find_node(&self.nodes, last)?;
            let back = m_inverse(&rest_world(&self.nodes, last)).unwrap_or(M_ID);
            carry = m_mul(&back, &m_trs(at, to, s));
            grips.push((k, grip));
        }
        let hands = self.hands(a, body, &who, grips)?;
        self.holds.push(Hold {
            body,
            object,
            who,
            both: both || a.shoulder,
            mid: size.mid,
            real: size.real,
            unit,
            hands,
            start,
            grab,
            ready,
            from,
            carry,
            taken: carry,
            end: None,
            hung,
            back: None,
            swing: None,
            meet: None,
            upright: a.upright && !both,
            shield: a.shield,
            shoulder: a.shoulder,
            wrists: Vec::new(),
        });
        if !both && !a.shoulder && grab.is_finite() {
            let h = self.holds.last().expect("just added");
            let back = m_inverse(&self.hand(h, grab)).unwrap_or(M_ID);
            let taken = m_mul(&back, &from);
            self.holds.last_mut().expect("just added").taken = taken;
        }
        Ok(())
    }

    /// The parts of the arms that take hold, each at its place on the thing.
    fn hands(
        &self,
        a: &Act,
        body: usize,
        who: &Performer,
        grips: Vec<(usize, V3)>,
    ) -> Result<Vec<Hand>, String> {
        let frame = |i: usize| {
            let up = self.nodes[i].parent;
            up.map_or(M_ID, |p| rest_world(&self.nodes, p))
        };
        let home = frame(body);
        let part = |name: &str, joint: V3| -> Result<(usize, M4, V3), String> {
            let i = find_node(&self.nodes, name)?;
            let into = m_mul(&m_inverse(&frame(i)).unwrap_or(M_ID), &home);
            Ok((i, into, m_point(&into, joint)))
        };
        let mut hands = Vec::new();
        for (k, grip) in grips {
            let arm = &who.arms[k];
            hands.push(Hand {
                k,
                upper: part(&a.limbs.arms[k], arm.shoulder)?,
                lower: match (a.limbs.elbows.get(k), arm.elbow) {
                    (Some(n), Some(j)) => Some(part(n, j)?),
                    _ => None,
                },
                grip,
            });
        }
        Ok(hands)
    }

    /// How high the ground is under a figure that walks or runs at that moment: as low as its feet
    /// get around then.
    fn ground(&self, h: &Hold, a: &Act, t: f64) -> Option<f64> {
        let mut own = self.tracks.iter().filter(|(i, _)| *i == h.body);
        own.find(|(_, tr)| {
            let now = active(&tr.moves, t).filter(|(s, _)| s.start <= t && t <= s.end);
            matches!(now, Some((s, _)) if matches!(s.kind, Kind::Walk(_)))
        })?;
        let home = self.nodes[h.body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let mut low = f64::INFINITY;
        for (k, leg) in h.who.legs.iter().enumerate() {
            let name = a.limbs.knees.get(k).or(a.limbs.legs.get(k))?;
            let i = find_node(&self.nodes, name).ok()?;
            let foot = [leg.foot[0], h.who.floor, leg.foot[2]];
            for n in -12..=12 {
                let at = (t + 0.03 * f64::from(n)).max(0.0);
                low = low.min(m_point(&self.swept(i, at), m_point(&home, foot))[1]);
            }
        }
        low.is_finite().then_some(low)
    }

    /// The move that has a figure crouch or lean over at that moment, and how far in it it is;
    /// not counting the move on a line.
    fn low(&self, body: usize, t: f64, line: usize) -> Option<(Performer, f64)> {
        let mut base = self.tracks.iter().filter(|(i, _)| *i == body);
        let (s, u) =
            base.find_map(|(_, tr)| active(&tr.moves, t).filter(|(s, _)| s.line != line))?;
        match s.performer.as_deref() {
            Some(Show::Person(p)) if p.leans(u) > 15.0 => Some((p.clone(), u)),
            _ => None,
        }
    }

    /// The stances have moved the arms: things are taken and let go of where the hands are now.
    pub(super) fn regrip(&mut self) {
        for k in 0..self.holds.len() {
            let h = &self.holds[k];
            if h.both || h.swing.is_some() || h.meet.is_some() || !h.grab.is_finite() {
                continue;
            }
            let seen = |t: f64| m_inverse(&self.hand(h, t)).unwrap_or(M_ID);
            let taken = m_mul(&seen(h.grab), &self.before(h, h.grab));
            let end = h.end.as_ref().map(|e| {
                let given = m_mul(&seen(e.let_go), &self.after(h, e, e.let_go));
                (given, m_mul(&self.hand(h, e.let_go), &h.carry))
            });
            let h = &mut self.holds[k];
            h.taken = taken;
            if let (Some(e), Some((given, from))) = (&mut h.end, end) {
                e.given = given;
                if let Some(f) = &mut e.flight {
                    f.from = from;
                }
            }
        }
    }

    /// Where a thing hangs on the belt of a body at rest, in the scene: at the hip on that side, a
    /// long one pointing down.
    fn belt_place(
        &self,
        who: &Performer,
        home: &M4,
        (object, size): (usize, &Size),
        left: bool,
    ) -> M4 {
        let side = scale(who.side(), if left { -1.0 } else { 1.0 });
        let hips = add(who.hips, [0.0, 0.1 * who.leg, 0.0]);
        let own = who.shape.iter().filter(|p| p.0.is_none());
        let wide = own
            .map(|p| dot(sub(p.1, who.hips), side))
            .fold(0.0, f64::max);
        let out = norm(m_dir(home, side));
        let front = norm(m_dir(home, who.front));
        let (_, stood, s) = m_decompose(&rest_world(&self.nodes, object));
        let mut turned = stood;
        if size.long() {
            let mut e = [0.0; 3];
            e[size.order()[0]] = 1.0;
            let way = q_rot(stood, e);
            // The end it is held by stays up.
            let flip = if way[1] > 0.0 { 1.0 } else { -1.0 };
            let up = norm(add([0.0, 1.0, 0.0], scale(front, 0.25)));
            turned = q_mul(turn_to(scale(way, flip), up), stood);
        }
        let thick = size.along(turned, out);
        let down = size.along(turned, [0.0, 1.0, 0.0]);
        let at = add(hips, scale(side, wide));
        let mut at = add(m_point(home, at), scale(out, thick));
        if size.long() {
            at[1] -= 0.6 * down;
        }
        around(at, turned, s, size.mid)
    }

    /// Where a held thing goes: down in front of the figure, or through the air.
    fn let_go(
        &self,
        a: &Act,
        what: Doing,
        k: usize,
        size: &Size,
        (start, part): (f64, &dyn Fn(f64) -> f64),
        (zup, onto): (bool, Option<V3>),
    ) -> End {
        let h = &self.holds[k];
        let home = self.nodes[h.body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let unit = len(m_dir(&home, [0.0, 1.0, 0.0]));
        let leg = h.who.leg * unit;
        let up = [0.0, 1.0, 0.0];
        let (front, side) = (
            norm(m_dir(&home, h.who.front)),
            norm(m_dir(&home, h.who.side())),
        );
        let mut now = self.swept(h.body, start);
        if let (Doing::Throw, Some((p, u))) = (what, self.low(h.body, start, usize::MAX)) {
            // From the ground, not from where its crouch has taken its feet to be.
            let pose = m_mul(
                &m_mul(&home, &p.pose(u).body),
                &m_inverse(&home).unwrap_or(M_ID),
            );
            now = m_mul(&now, &m_inverse(&pose).unwrap_or(M_ID));
        }
        let faces = heading(&now, front);
        let feet = m_point(
            &now,
            m_point(&home, [h.who.hips[0], h.who.floor, h.who.hips[2]]),
        );
        let feet = match what {
            Doing::Throw => [
                feet[0],
                self.ground(h, a, start).unwrap_or(feet[1]),
                feet[2],
            ],
            _ => feet,
        };
        // Standing as it stood when it was made, turned with the figure.
        let (_, stood, s) = m_decompose(&rest_world(&self.nodes, h.object));
        let turned = q_mul(faces, stood);
        let half = size.along(turned, up);
        let own = h.who.shape.iter().filter(|p| p.0.is_none());
        let belly = own
            .map(|p| dot(sub(p.1, h.who.hips), h.who.front) * unit)
            .fold(0.0, f64::max);
        let (grip, ahead, aside) = if h.both && !h.shoulder {
            let deep = size.along(stood, front);
            (size.mid, belly + 0.15 * leg + deep, 0.0)
        } else {
            let hand = &h.hands[0];
            let out = dot(sub(h.who.arms[hand.k].shoulder, h.who.hips), h.who.side());
            (hand.grip, belly + 0.35 * leg, 0.8 * out * unit)
        };
        // Placed by its grip on the plan, and by its underside.
        let place = |at: V3| {
            let m = m_trs([0.0; 3], turned, s);
            let (by, mid) = (m_dir(&m, grip), m_dir(&m, size.mid));
            m_trs(
                [at[0] - by[0], at[1] + half - mid[1], at[2] - by[2]],
                turned,
                s,
            )
        };
        if let (Doing::Put, Some(chair)) = (what, self.car_seat(h.body, start)) {
            // On the seat beside it, toward the middle of the car.
            let hips = m_point(&now, m_point(&home, h.who.hips));
            let inward = if chair % 2 == 0 { 0.8 } else { -0.8 };
            let at = add(
                q_rot(
                    faces,
                    add(scale(side, inward * leg), scale(front, 0.05 * leg)),
                ),
                [0.0, -0.12 * leg + a.height.unwrap_or(0.0), 0.0],
            );
            return End {
                start,
                let_go: part(PUT.0),
                done: part(PUT.1),
                to: place(add(hips, at)),
                given: M_ID,
                flight: None,
            };
        }
        if let (Doing::Put, Some(top)) = (what, onto) {
            // Middle over the middle of what is under it, underside on its top.
            let t = part(PUT.0);
            {
                let m = m_trs([0.0; 3], turned, s);
                let mid = m_dir(&m, size.mid);
                return End {
                    start,
                    let_go: t,
                    done: part(PUT.1),
                    to: m_trs(
                        [top[0] - mid[0], top[1] + half - mid[1], top[2] - mid[2]],
                        turned,
                        s,
                    ),
                    given: M_ID,
                    flight: None,
                };
            }
        }
        if what == Doing::Put {
            let at = add(
                q_rot(faces, add(scale(front, ahead), scale(side, aside))),
                scale(up, a.height.unwrap_or(0.0)),
            );
            return End {
                start,
                let_go: part(PUT.0),
                done: part(PUT.1),
                to: place(add(feet, at)),
                given: M_ID,
                flight: None,
            };
        }
        let let_go = part(THROWN);
        let from = m_mul(&self.hand(h, let_go), &h.carry);
        let way = match a.toss {
            Some(to) => to_file(to, zup),
            None => q_rot(faces, scale(front, 4.0 * leg)),
        };
        // To another's hands, as it is let go; or ahead onto the ground.
        let to = match onto {
            Some(p) => {
                let (_, q, s) = m_decompose(&from);
                around(p, q, s, h.mid)
            }
            None => place(add(feet, way)),
        };
        // Half way between flat and steep, as an arm throws.
        let pull = 9.81 * leg / 0.9;
        let (p, q) = (m_point(&from, size.mid), m_point(&to, size.mid));
        let flat = len([q[0] - p[0], 0.0, q[2] - p[2]]);
        let seconds = (2.0 * (0.6 * flat + (p[1] - q[1])).max(0.1 * leg) / pull).sqrt();
        End {
            start,
            let_go,
            done: let_go,
            to,
            given: M_ID,
            flight: Some(Flight {
                seconds,
                pull,
                from,
                axis: norm(cross(norm([way[0], 1e-9, way[2]]), up)),
                roll: None,
            }),
        }
    }

    /// When the last thrown thing lands.
    pub(super) fn landed(&self) -> f64 {
        let ends = self.holds.iter().filter_map(|h| h.end.as_ref());
        ends.filter_map(|e| Some(e.let_go + e.flight.as_ref()?.seconds))
            .fold(self.shot_there(), f64::max)
    }

    /// Between two keys a thing goes straight, while the hand it is in swings round in an arc: more
    /// keys where it turns fast, so it does not slip out of the fingers on the way.
    pub(super) fn keep_up(&self, ni: usize, ts: Vec<f64>) -> Vec<f64> {
        let mut own = self.holds.iter();
        let carried = own.any(|h| h.object == ni && !h.both && h.meet.is_none());
        // A ball rolling fast turns a good way from one frame to the next.
        let rolls = self.holds.iter().any(|h| {
            h.object == ni
                && h.end
                    .as_ref()
                    .and_then(|e| e.flight.as_ref())
                    .is_some_and(|f| f.roll.is_some())
        });
        if !carried && !rolls && !self.bow_nodes().contains(&ni) {
            return ts;
        }
        let turn = |t: f64| self.local_at(ni, t).1;
        let mut out = vec![ts[0]];
        for w in ts.windows(2) {
            let far = q_angle(turn(w[0]), turn(w[1]));
            let n = (far / 9.0)
                .ceil()
                .clamp(1.0, if rolls { 12.0 } else { 5.0 });
            out.extend((1..n as u32).map(|k| w[0] + (w[1] - w[0]) * f64::from(k) / n));
            out.push(w[1]);
        }
        out
    }

    /// Moments worth a key of their own.
    pub(super) fn held_times(&self) -> Vec<f64> {
        let mut out = self.bow_times();
        for h in &self.holds {
            out.push(h.grab);
            out.extend(h.swing.as_ref().map(|s| s.done));
            if let Some(e) = &h.end {
                out.push(e.let_go);
                out.extend(e.flight.as_ref().map(|f| e.let_go + f.seconds));
            }
        }
        out.retain(|t| (0.0..=self.duration).contains(t));
        out
    }
}

/// Parts of `tut` when it has the thing and when it carries it, of `bırak` when it lets go and
/// when its arms are its own again, and of `fırlat` when the thing leaves the hand.
const TAKE: (f64, f64) = (0.44, 0.95);
const PUT: (f64, f64) = (0.54, 0.9);
const THROWN: f64 = 0.5;
/// Of `pas`, when the foot meets the ball; of `durdur`, when the foot is on it.
const KICKED: f64 = 0.45;
const STOPPED: f64 = 0.5;

/// Which way a body faces now, as a turn about the upright.
fn heading(m: &M4, front: V3) -> Q {
    let f = m_dir(m, front);
    let angle = |v: V3| (-v[2]).atan2(v[0]).to_degrees();
    q_axis_angle([0.0, 1.0, 0.0], angle(f) - angle(front))
}

impl Plan {
    /// The things figures have in their hands.
    pub(super) fn things(&self) -> impl Iterator<Item = usize> + '_ {
        self.holds.iter().map(|h| h.object)
    }
}
