// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Turning a script into per-node timelines, evaluating them, and baking them into the `.glb`.

use crate::act::{Arm, Performer, Way, ACTIONS};
use crate::beast::{self, Build, Doing, Going};
use crate::climb::{self, Gait, Leg};
use crate::glb::{Glb, Node};
use crate::lang::PARTNER;
use crate::lang::{
    Act, Beast, BeastDoing, Bend, Ease, Joint, Kind, Limbs, LookAt, Motion, Path, Pivot, Script,
    Step, Walk,
};
use crate::math::*;
use crate::rig::{Follow, Link};
use serde_json::json;
use std::sync::Arc;

pub(crate) mod around;
pub(crate) mod between;
pub(crate) mod borrow;
mod face;
pub(crate) mod heading;
mod hitch;
mod hold;
mod loose;
mod rise;
pub(crate) mod stance;
use hold::Hold;

/// One play of a motion on the timeline.
#[derive(Debug, Clone)]
struct Seg {
    line: usize,
    start: f64,
    end: f64,
    ease: Ease,
    kind: Kind,
    pivot: V3,
    /// Arc-length table for `Kind::Path`.
    curve: Option<Arc<Curve>>,
    /// Resolved target for `Kind::Look`.
    aim: Option<Aim>,
    /// Carry on from here (`devam`): the end offset of the node's previous movement.
    base: V3,
    chain: bool,
    /// Walk travel speed at the start and end, relative to the walk's average (1, 1 = steady);
    /// set so a walk flowing into a run (or back) changes speed smoothly.
    speed: (f64, f64),
    /// Facing carried over from the previous movement (`devam`), turned about this pivot, for a
    /// movement that does not turn the node itself.
    turn: Option<(Q, V3)>,
    /// For a walk that carries on (`devam`) the way it goes, not the way the one before it left
    /// the figure facing: that facing, to turn from as it sets off.
    came: Option<Q>,
    /// Footsteps of a walk over uneven ground.
    gait: Option<Arc<Gait>>,
    /// For a leg of such a walk: the body's walk.
    body: Option<Arc<Seg>>,
    /// The figure playing a character move.
    performer: Option<Arc<Show>>,
    /// For a limb of such a move: from the frame of the body's parent to that of the limb's.
    frame: M4,
}

/// A figure doing one of its moves.
#[derive(Debug)]
enum Show {
    Person(Performer),
    Beast(beast::Beast),
}

impl Show {
    /// How far along its way it is (0..1).
    fn travel(&self, u: f64) -> f64 {
        match self {
            Show::Person(p) => p.travel(u),
            Show::Beast(b) => b.travel(u),
        }
    }

    /// The body, relative to the spot it has travelled to.
    fn body(&self, u: f64) -> M4 {
        match self {
            Show::Person(p) => p.pose(u).body,
            Show::Beast(b) => b.body(u),
        }
    }

    fn joint(&self, u: f64, j: Joint) -> Q {
        match self {
            Show::Person(p) => p.joint(&p.pose(u), j),
            Show::Beast(b) => b.joint(u, j),
        }
    }

    /// How much of the arms a move played over another one has taken over.
    fn hold(&self, u: f64) -> f64 {
        match self {
            Show::Person(p) => p.hold(u),
            Show::Beast(_) => 1.0,
        }
    }

    /// The body's lean for a move played over another one.
    fn upper(&self, u: f64) -> M4 {
        match self {
            Show::Person(p) => p.upper(u),
            Show::Beast(_) => M_ID,
        }
    }
}

impl Seg {
    /// Offset this movement leaves the node at, on top of its base.
    fn end_offset(&self) -> V3 {
        let own = match (&self.kind, &self.curve) {
            (Kind::Move(a, b), _) => lerp(*a, *b, self.ease.apply(1.0)),
            (Kind::Path(_) | Kind::Act(_) | Kind::Beast(_), Some(c)) => self.own_way(c.at(1.0).0),
            (Kind::Walk(w), Some(c)) => add(c.at(1.0).0, self.walk_shift(w, 1.0)),
            // Turned round on its feet in turn, the middle of it has moved a little.
            (Kind::Walk(w), None) if w.spin != 0.0 => add(
                walk_offset(w, 1.0),
                sub(m_point(&self.stepped_round(w, 1.0), self.pivot), self.pivot),
            ),
            (Kind::Walk(w), None) => walk_offset(w, 1.0),
            _ => [0.0; 3],
        };
        add(self.base, own)
    }

    /// The facing this movement turns the node to at `u`, if it turns it at all.
    fn own_facing(&self, u: f64) -> Option<Q> {
        let c = self.curve.as_ref()?;
        c.facing(match &self.performer {
            Some(p) => p.travel(u),
            None => self.travel(u),
        })
    }

    /// The turn of a limb in a character move, as its parent sees it.
    fn limb_turn(&self, u: f64) -> Option<Q> {
        let Kind::Limb(j) = self.kind else {
            return None;
        };
        let p = self.body.as_ref()?.performer.as_ref()?;
        let q = p.joint(u, j);
        let v = [q[0], q[1], q[2]];
        let ax = scale(norm(m_dir(&self.frame, v)), len(v));
        Some([ax[0], ax[1], ax[2], q[3]])
    }

    /// Where a character move has travelled to at `u`.
    fn act_travel(&self, u: f64) -> V3 {
        match (&self.performer, &self.curve) {
            (Some(p), Some(c)) => self.own_way(c.at(p.travel(u)).0),
            _ => [0.0; 3],
        }
    }

    /// The way of a move told by the figure itself (back, aside) is as the figure faces now.
    fn own_way(&self, v: V3) -> V3 {
        match (&self.kind, self.turn) {
            (Kind::Act(a), Some((r, _))) if a.distance.is_some() && !a.heads => q_rot(r, v),
            _ => v,
        }
    }

    /// Body offset of a walk on top of its path: the dip of its steps, or over uneven ground
    /// whatever height its footsteps leave it at.
    fn walk_shift(&self, w: &Walk, u: f64) -> V3 {
        match (&self.gait, &self.curve) {
            (Some(g), Some(c)) => [0.0, g.height(u) - c.at(self.travel(u)).0[1], 0.0],
            _ => walk_offset(w, u),
        }
    }

    /// Facing at the end, own or carried (with the pivot it turns about).
    /// Setting off another way than it faced, it turns to it over its first steps.
    fn turned_from(&self, r: Q, t: f64) -> Q {
        let Some(was) = self.came else {
            return r;
        };
        let to = self.own_facing(0.0).unwrap_or(r);
        let near = (0..4).map(|k| was[k] * to[k]).sum::<f64>().abs().min(1.0);
        let angle = 2.0 * near.acos().to_degrees();
        if angle < 1.0 {
            return r;
        }
        // Longer for a bigger turn, but never most of the walk.
        let span = (0.15 + 0.35 * angle / 180.0).min(0.4 * (self.end - self.start));
        let x = ((t - self.start) / span.max(1e-9)).clamp(0.0, 1.0);
        let x = x * x * (3.0 - 2.0 * x);
        let back = q_mul(r, [-to[0], -to[1], -to[2], to[3]]);
        q_mul(back, q_lerp(was, to, x))
    }

    /// `dön`: turned round as far as it has got at `u`, each bit of the turn about the foot it
    /// stands on then, so that foot stays where it is (about the middle when its feet are not
    /// known).
    fn stepped_round(&self, w: &Walk, u: f64) -> M4 {
        let round = |u: f64| w.spin * u * u * (3.0 - 2.0 * u);
        let turn = |c: V3, deg: f64| {
            about(
                c,
                &m_trs([0.0; 3], q_axis_angle([0.0, 1.0, 0.0], deg), [1.0; 3]),
            )
        };
        // Where the feet are as the turn it came with has them.
        let faced = |f: V3| match self.turn {
            Some((q, p)) => add(p, q_rot(q, sub(f, p))),
            None => f,
        };
        let [left, right] = match w.feet.as_slice() {
            [a, b] => [faced(*a), faced(*b)],
            _ => return turn(self.pivot, round(u)),
        };
        // The first leg comes up about each whole cycle, the other about each half: one stands
        // while the other is up.
        let n = f64::from(w.cycles.max(1));
        let mut m = M_ID;
        let (mut from, mut k) = (0.0, 0);
        loop {
            let to = ((k as f64 * 0.5 + 0.25) / n).min(1.0);
            let stands = if k % 2 == 0 { right } else { left };
            let end = to.min(u);
            m = m_mul(&m, &turn(stands, round(end) - round(from)));
            if to >= u || to >= 1.0 {
                return m;
            }
            (from, k) = (to, k + 1);
        }
    }

    /// How far a four-legged one turns round on the spot (`dön`), in degrees.
    fn beast_spin(&self) -> Option<f64> {
        match &self.kind {
            Kind::Beast(b) => match &b.doing {
                BeastDoing::Go(_, w) if self.curve.is_none() && w.spin != 0.0 => Some(w.spin),
                _ => None,
            },
            _ => None,
        }
    }

    fn end_facing(&self) -> Option<(Q, V3)> {
        if let Some(spin) = self.beast_spin() {
            let spun = q_axis_angle([0.0, 1.0, 0.0], spin);
            return Some(
                match self.own_facing(1.0).map(|r| (r, self.pivot)).or(self.turn) {
                    Some((q, p)) => (q_mul(q, spun), p),
                    None => (spun, self.pivot),
                },
            );
        }
        if let Kind::Walk(w) = &self.kind {
            if self.curve.is_none() && w.spin != 0.0 {
                let spun = q_axis_angle([0.0, 1.0, 0.0], w.spin);
                return Some(match self.turn {
                    Some((q, p)) => (q_mul(q, spun), p),
                    None => (spun, self.pivot),
                });
            }
        }
        self.own_facing(1.0).map(|r| (r, self.pivot)).or(self.turn)
    }

    /// How far along its path a walk is at `u`, with its start and end speeds.
    fn travel(&self, u: f64) -> f64 {
        if !matches!(self.kind, Kind::Walk(_)) || self.speed == (1.0, 1.0) {
            return u;
        }
        // Cubic with value 0 -> 1 and slope a -> b.
        let (mut a, mut b) = self.speed;
        // Keep the cubic from overshooting (Fritsch–Carlson: slopes within a radius of 3).
        let r = (a * a + b * b).sqrt();
        if r > 3.0 {
            (a, b) = (a * 3.0 / r, b * 3.0 / r);
        }
        ((a + b - 2.0) * u + (3.0 - 2.0 * a - b)) * u * u + a * u
    }

    /// Average travel speed (path length per second) of a walk; `None` for other movements.
    fn walk_speed(&self) -> Option<f64> {
        match (&self.kind, &self.curve) {
            (Kind::Walk(_), Some(c)) => Some(c.total() / (self.end - self.start)),
            (Kind::Walk(_), None) => Some(0.0),
            _ => None,
        }
    }

    /// The movement's own matrix at `u` (before its base and carried facing).
    fn matrix(&self, u: f64, t: f64) -> M4 {
        let face = |a: M4, r: Option<Q>| match r {
            Some(r) => m_mul(&a, &about(self.pivot, &m_trs([0.0; 3], r, [1.0; 3]))),
            None => a,
        };
        match (&self.kind, &self.curve) {
            (Kind::Move(p, q), _) => m_trs(lerp(*p, *q, u), QI, [1.0; 3]),
            (Kind::Shake(amp), _) => m_trs(
                shake(*amp, t - self.start, self.end - self.start),
                QI,
                [1.0; 3],
            ),
            (Kind::Walk(w), Some(c)) => face(
                m_trs(
                    add(c.at(self.travel(u)).0, self.walk_shift(w, u)),
                    QI,
                    [1.0; 3],
                ),
                self.own_facing(u).map(|r| self.turned_from(r, t)),
            ),
            (Kind::Walk(w), None) if w.spin != 0.0 => m_mul(
                &m_trs(walk_offset(w, u), QI, [1.0; 3]),
                &self.stepped_round(w, u),
            ),
            (Kind::Walk(w), None) => m_trs(walk_offset(w, u), QI, [1.0; 3]),
            (Kind::Path(_), Some(c)) => face(m_trs(c.at(u).0, QI, [1.0; 3]), self.own_facing(u)),
            (Kind::Act(_) | Kind::Beast(_), _) => {
                let Some(p) = &self.performer else {
                    return M_ID;
                };
                // The figure bends and leans in its own frame, so facing comes first.
                let at = m_trs(self.act_travel(u), QI, [1.0; 3]);
                let mut facing = self
                    .own_facing(u)
                    .map(|r| (self.turned_from(r, t), self.pivot))
                    .or(self.turn);
                // `dön`: a four-legged one steps round where it stands.
                if let Some(spin) = self.beast_spin() {
                    let r = q_axis_angle([0.0, 1.0, 0.0], spin * u * u * (3.0 - 2.0 * u));
                    facing = Some(match facing {
                        Some((q, c)) => (q_mul(q, r), c),
                        None => (r, self.pivot),
                    });
                }
                let faced = match facing {
                    Some((r, c)) => m_mul(&at, &about(c, &m_trs([0.0; 3], r, [1.0; 3]))),
                    None => at,
                };
                m_mul(&faced, &p.body(u))
            }
            _ => M_ID,
        }
    }
}

#[derive(Debug, Clone)]
struct Aim {
    target: AimTarget,
    /// The node's front axis (file coordinates).
    front: V3,
}

#[derive(Debug, Clone)]
enum AimTarget {
    /// A fixed point in the node's parent space.
    Point(V3),
    /// Another node: its origin as it moves, plus this offset to its geometry centre.
    Node(usize, V3),
}

/// A path sampled densely, with cumulative length, so it can be walked at constant speed.
#[derive(Debug)]
pub(crate) struct Curve {
    pub(crate) pts: Vec<V3>,
    pub(crate) cum: Vec<f64>,
    face: Option<V3>,
    /// A walk over uneven ground: whoever follows it stays upright.
    upright: bool,
    /// Its steps, if it goes over stairs.
    pub(crate) levels: Vec<climb::Level>,
}

/// Samples per span of a curve.
const STEPS: usize = 48;

impl Curve {
    fn new(path: &Path) -> Curve {
        let mut ctrl = path.points.clone();
        ctrl.dedup_by(|a, b| len(sub(*a, *b)) < 1e-12);
        if path.closed && ctrl.len() > 2 && len(sub(ctrl[0], *ctrl.last().unwrap())) < 1e-12 {
            ctrl.pop();
        }
        let n = ctrl.len();
        let spans = if path.closed && n > 2 {
            n
        } else {
            n.saturating_sub(1)
        };
        let at = |i: isize| -> V3 {
            if path.closed && n > 2 {
                ctrl[i.rem_euclid(n as isize) as usize]
            } else {
                ctrl[i.clamp(0, n as isize - 1) as usize]
            }
        };
        let mut pts = vec![ctrl[0]];
        for k in 0..spans {
            let (p0, p1, p2, p3) = (
                at(k as isize - 1),
                at(k as isize),
                at(k as isize + 1),
                at(k as isize + 2),
            );
            for j in 1..=STEPS {
                pts.push(catmull_rom(p0, p1, p2, p3, j as f64 / STEPS as f64));
            }
        }
        let mut cum = vec![0.0];
        for w in pts.windows(2) {
            let l = cum.last().unwrap() + len(sub(w[1], w[0]));
            cum.push(l);
        }
        Curve {
            pts,
            cum,
            face: path.face,
            upright: false,
            levels: Vec::new(),
        }
    }

    /// The path of a walk over uneven ground: as smooth as any on the plan, but with straight
    /// slopes between its points (a smooth height would dip below the floor before a climb).
    fn ground(path: &Path, rise: Option<f64>) -> Result<Curve, String> {
        let mut c = Curve::new(path);
        let flat = |a: V3, b: V3| len([b[0] - a[0], 0.0, b[2] - a[2]]);
        for k in (0..c.pts.len() - 1).step_by(STEPS) {
            let (y0, y1) = (c.pts[k][1], c.pts[k + STEPS][1]);
            let run: Vec<f64> = (k..k + STEPS)
                .map(|i| flat(c.pts[i], c.pts[i + 1]))
                .collect();
            let total: f64 = run.iter().sum();
            if flat(c.pts[k], c.pts[k + STEPS]) < 1e-3 * (y1 - y0).abs() {
                return Err("yürü/walk cannot go straight up or down; leave some distance along the ground between its points".into());
            }
            let mut d = 0.0;
            for (i, l) in run.iter().enumerate().take(STEPS - 1) {
                d += l;
                c.pts[k + i + 1][1] = y0 + (y1 - y0) * d / total.max(1e-12);
            }
        }
        for i in 1..c.pts.len() {
            c.cum[i] = c.cum[i - 1] + len(sub(c.pts[i], c.pts[i - 1]));
        }
        c.upright = true;
        if let Some(r) = rise {
            c.levels = climb::stairs(&c, r)?;
        }
        Ok(c)
    }

    /// Rotation that faces the way the path goes at `u`, if it turns its node at all.
    pub(crate) fn facing(&self, u: f64) -> Option<Q> {
        let (_, mut dir) = self.at(u);
        if self.upright {
            dir[1] = 0.0;
        }
        self.face.and_then(|f| face_rotation(f, dir))
    }

    pub(crate) fn total(&self) -> f64 {
        *self.cum.last().unwrap_or(&0.0)
    }

    /// Point and travel direction at fraction `u` (0..1) of the length.
    pub(crate) fn at(&self, u: f64) -> (V3, V3) {
        let n = self.pts.len();
        if n < 2 || self.total() <= 0.0 {
            return (self.pts[0], [0.0; 3]);
        }
        let d = u.clamp(0.0, 1.0) * self.total();
        let i = self.cum.partition_point(|&c| c < d).clamp(1, n - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let span = self.cum[i] - self.cum[i - 1];
        let t = if span > 0.0 {
            (d - self.cum[i - 1]) / span
        } else {
            0.0
        };
        (lerp(a, b, t), norm(sub(b, a)))
    }
}

/// A tremble: three unrelated wobbles (5-9 Hz) per axis, faded in and out over the play so it
/// starts and ends at rest. Deterministic.
fn shake(amp: f64, t: f64, span: f64) -> V3 {
    if span <= 0.0 || !(0.0..=span).contains(&t) {
        return [0.0; 3];
    }
    let env = (std::f64::consts::PI * t / span)
        .sin()
        .min((8.0 * t / span).min(1.0));
    let w = |f1: f64, f2: f64, ph: f64| {
        0.6 * (std::f64::consts::TAU * f1 * t + ph).sin()
            + 0.4 * (std::f64::consts::TAU * f2 * t + 2.0 * ph).sin()
    };
    [
        amp * env * w(5.3, 8.9, 0.0),
        amp * env * w(6.1, 7.7, 1.3),
        amp * env * w(4.7, 9.4, 2.6),
    ]
}

fn catmull_rom(p0: V3, p1: V3, p2: V3, p3: V3, t: f64) -> V3 {
    let (t2, t3) = (t * t, t * t * t);
    let mut o = [0.0; 3];
    for k in 0..3 {
        o[k] = 0.5
            * (2.0 * p1[k]
                + (-p0[k] + p2[k]) * t
                + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t2
                + (-p0[k] + 3.0 * p1[k] - 3.0 * p2[k] + p3[k]) * t3);
    }
    o
}

/// Rotation turning `fwd` onto `dir` while keeping `up` (file +Y) as upright as possible.
pub(crate) fn face_rotation(fwd: V3, dir: V3) -> Option<Q> {
    let up = [0.0, 1.0, 0.0];
    let basis = |f: V3| -> Option<[V3; 3]> {
        let f = norm(f);
        let mut u = sub(up, scale(f, dot(up, f)));
        if len(u) < 1e-9 {
            // Moving straight up or down: any perpendicular will do.
            u = sub([0.0, 0.0, 1.0], scale(f, f[2]));
        }
        let u = norm(u);
        (len(f) > 0.5).then(|| [f, u, cross(f, u)])
    };
    let (s, t) = (basis(fwd)?, basis(dir)?);
    // R = T * S^T, built as a matrix (columns) and turned into a quaternion.
    let mut m = M_ID;
    for c in 0..3 {
        for r in 0..3 {
            m[c * 4 + r] = (0..3).map(|k| t[k][r] * s[k][c]).sum();
        }
    }
    Some(m_decompose(&m).1)
}

#[derive(Debug, Clone, Default)]
struct Track {
    moves: Vec<Seg>,
    rots: Vec<Seg>,
    scales: Vec<Seg>,
    /// Moves of the upper body played over the others: the body's, and its limbs'.
    over: Vec<Seg>,
}

#[derive(Default)]
pub struct Plan {
    pub nodes: Vec<Node>,
    pub duration: f64,
    pub fps: f64,
    tracks: Vec<(usize, Track)>,
    /// Bones that follow a stand-in figure's parts (see `rig`).
    links: Vec<Link>,
    /// What a game wants to know about the clip, written beside it (`extras.kimilti`).
    pub(crate) info: serde_json::Value,
    /// Blows that land: when, whose, on whom.
    hits: Vec<serde_json::Value>,
    /// When something leaves a hand, for the engine.
    throws: Vec<serde_json::Value>,
    /// Where the stock of a rifle strikes, by the line that says so.
    butts: Vec<(usize, V3)>,
    /// Things figures have in their hands.
    holds: Vec<Hold>,
    /// Carts drawn by animals.
    hitches: Vec<hitch::Hitch>,
    /// Paddles plied from a seat (`kürek kurek 3`).
    paddles: Vec<hold::Paddle>,
    pours: Vec<hold::Pour>,
    barrows: Vec<hold::Barrow>,
    togethers: Vec<hold::Together>,
    shots: Vec<hold::Shot>,
    cords: Vec<hold::Cord>,
    /// Who sits on whose back.
    rides: Vec<hold::Mounted>,
    /// Steering wheels turned by those who drive.
    wheels: Vec<hold::Spin>,
    /// What faces and fingers do.
    faces: face::Faces,
    /// Figures that play another model's clip.
    played: Vec<borrow::Played>,
    /// How its figures carry their weapons.
    stances: Vec<stance::Carried>,
    /// Parts that hang and swing.
    loose: loose::Loose,
}

/// What the run did, for people and agents.
#[derive(Debug, Clone)]
pub struct Report {
    pub duration: f64,
    pub fps: f64,
    pub keys: usize,
    /// (node name, motions on it, number of plays)
    pub nodes: Vec<(String, usize, usize)>,
    pub warnings: Vec<String>,
    /// Every clip written: (name, duration in seconds, keyframes).
    pub clips: Vec<(String, f64, usize)>,
    /// The beat times were counted in, if any.
    pub tempo: Option<crate::beat::Tempo>,
}

/// Script coordinates -> file coordinates. Forma scripts are Z-up; glTF files are Y-up.
fn to_file(v: V3, zup: bool) -> V3 {
    if zup {
        [v[0], v[2], -v[1]]
    } else {
        v
    }
}
fn scale_to_file(v: V3, zup: bool) -> V3 {
    if zup {
        [v[0], v[2], v[1]]
    } else {
        v
    }
}

/// A node's world matrix at rest.
fn rest_world(nodes: &[Node], i: usize) -> M4 {
    let mut m = local_matrix(&nodes[i]);
    let mut p = nodes[i].parent;
    while let Some(j) = p {
        m = m_mul(&local_matrix(&nodes[j]), &m);
        p = nodes[j].parent;
    }
    m
}

fn local_matrix(n: &Node) -> M4 {
    m_trs(n.t, n.r, n.s)
}

/// Bounds of a node's own geometry in its parent's space: its mesh, or for a node kımıltı split
/// (see `Glb::reparent`) the mesh on its shape child. Attached parts below it do not count, so
/// a joint still turns about its own shape.
fn node_bounds(glb: &Glb, nodes: &[Node], i: usize) -> Option<(V3, V3)> {
    if let Some(b) = given(glb, i, "kimilti_box") {
        return Some(b);
    }
    own_bounds(glb, nodes, i, &M_ID)
}

/// Where an attached part meets its parent: the middle of their overlap (or of the gap) on each
/// axis, in the parent's frame.
fn joint(glb: &Glb, nodes: &[Node], ni: usize) -> Option<V3> {
    let p = nodes[ni].parent?;
    let ex = &glb.json["nodes"][p]["extras"];
    if ex["kimilti_bone"].as_bool() == Some(true) || ex["kipir_bone"].as_bool() == Some(true) {
        return None;
    }
    let child = node_bounds(glb, nodes, ni)?;
    let to_local = m_inverse(&local_matrix(&nodes[p]))?;
    let par = own_bounds(glb, nodes, p, &to_local)?;
    Some(std::array::from_fn(|k| {
        let (lo, hi) = (child.0[k].max(par.0[k]), child.1[k].min(par.1[k]));
        0.5 * (lo + hi)
    }))
}

/// Two points written on a part of a skeleton's stand-in: its joints (`kimilti_ends`) or its box.
fn given(glb: &Glb, i: usize, what: &str) -> Option<(V3, V3)> {
    let v = glb.json["nodes"][i]["extras"].get(what)?;
    let p = |k: usize| -> Option<V3> {
        let a: Vec<f64> = v[k].as_array()?.iter().filter_map(|x| x.as_f64()).collect();
        (a.len() == 3).then(|| [a[0], a[1], a[2]])
    };
    Some((p(0)?, p(1)?))
}

fn own_bounds(glb: &Glb, nodes: &[Node], i: usize, parent: &M4) -> Option<(V3, V3)> {
    let m = m_mul(parent, &local_matrix(&nodes[i]));
    let mut acc = nodes[i]
        .mesh
        .and_then(|mi| glb.mesh_bounds(mi))
        .map(|b| box_through(&m, b));
    for (c, cn) in nodes.iter().enumerate() {
        let ex = &glb.json["nodes"][c]["extras"];
        // `kipir_shape`: files written before the rename to kımıltı.
        let shape = ex["kimilti_shape"].as_bool() == Some(true)
            || ex["kipir_shape"].as_bool() == Some(true);
        // Packers put a node's mesh in a nameless node of its own, to keep its size there.
        let raw = &glb.json["nodes"][c];
        let moved = nodes[i].mesh.is_none() && cn.mesh.is_some();
        let shape = shape || moved && raw["name"].is_null() && raw["skin"].is_null();
        if cn.parent == Some(i) && shape {
            if let Some(b) = own_bounds(glb, nodes, c, &m) {
                acc = Some(match acc {
                    None => b,
                    Some(a) => (
                        [0, 1, 2].map(|k| a.0[k].min(b.0[k])),
                        [0, 1, 2].map(|k| a.1[k].max(b.1[k])),
                    ),
                });
            }
        }
    }
    acc
}

/// Axis-aligned box around box `(lo, hi)` after transform `m`.
fn box_through(m: &M4, (lo, hi): (V3, V3)) -> (V3, V3) {
    let mut a = [f64::INFINITY; 3];
    let mut b = [f64::NEG_INFINITY; 3];
    for i in 0..8 {
        let c = [
            if i & 1 == 0 { lo[0] } else { hi[0] },
            if i & 2 == 0 { lo[1] } else { hi[1] },
            if i & 4 == 0 { lo[2] } else { hi[2] },
        ];
        let p = m_point(m, c);
        for k in 0..3 {
            a[k] = a[k].min(p[k]);
            b[k] = b[k].max(p[k]);
        }
    }
    (a, b)
}

pub fn find_node(nodes: &[Node], name: &str) -> Result<usize, String> {
    let hits: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.name == name)
        .map(|(i, _)| i)
        .collect();
    match hits.as_slice() {
        [i] => Ok(*i),
        [] => {
            if let Some(i) = name
                .strip_prefix('#')
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|&i| i < nodes.len())
            {
                return Ok(i);
            }
            let mut names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).take(40).collect();
            if nodes.len() > 40 {
                names.push("...");
            }
            Err(format!(
                "no node named '{name}'{} (nodes: {})",
                crate::near::hint(name, nodes.iter().map(|n| n.name.as_str())),
                names.join(", ")
            ))
        }
        _ => Err(format!(
            "{} nodes are named '{name}'; use #index instead ({})",
            hits.len(),
            hits.iter()
                .map(|i| format!("#{i}"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

pub fn plan(glb: &Glb, script: &Script, zup: bool) -> Result<(Plan, Vec<String>), String> {
    // What goes wrong for the other figure of a move goes wrong on that move's line.
    let own = |e: String| {
        let Some(rest) = e.strip_prefix("line ") else {
            return e;
        };
        match rest
            .split_once(':')
            .map(|(n, what)| (n.parse::<usize>(), what))
        {
            Some((Ok(n), what)) if n >= PARTNER => {
                format!("line {}: (the other figure)", n - PARTNER) + what
            }
            _ => e,
        }
    };
    let (plan, warnings) = plan_all(glb, script, zup).map_err(own)?;
    Ok((plan, warnings.into_iter().map(own).collect()))
}

fn plan_all(glb: &Glb, script: &Script, zup: bool) -> Result<(Plan, Vec<String>), String> {
    let nodes = glb.nodes()?;
    let mut warnings = Vec::new();
    let faced = face_partners(glb, &nodes, script, zup)?;
    let script = faced.as_ref().unwrap_or(script);
    let armed = arm_guards(glb, &nodes, script)?;
    let script = armed.as_ref().unwrap_or(script);
    let wheeled = turn_barrows(glb, &nodes, script, zup)?;
    let script = wheeled.as_ref().unwrap_or(script);
    let led = follow_leaders(glb, &nodes, script, zup)?;
    let script = led.as_ref().unwrap_or(script);
    let paced = pace_climbs(glb, &nodes, script, zup)?;
    let script = paced.as_ref().unwrap_or(script);
    let paced = pace_beasts(glb, &nodes, script, zup)?;
    let script = paced.as_ref().unwrap_or(script);
    let paced = pace_steps(glb, &nodes, script, zup)?;
    let script = paced.as_ref().unwrap_or(script);
    // Length of the whole animation: given, or the end of the last finite motion.
    let mut finite_end = 0.0f64;
    // (Written with `matches!`: comparing `Option<Option<u32>>` with `==` miscompiled at
    // opt-level "s" on rustc 1.97.)
    for m in script
        .motions
        .iter()
        .filter(|m| !matches!(m.repeat, Some(None)))
        .filter(|m| !matches!(&m.kind, Kind::Face(_)) || m.end.is_some())
        .filter(|m| !matches!(&m.kind, Kind::Act(a) if a.held || ACTIONS[a.action].names[0] == "binili"))
    {
        let one = match &m.kind {
            Kind::Walk(w) => w.stride,
            Kind::Act(a) => ACTIONS[a.action].lasts(a.times),
            Kind::Beast(b) => match &b.doing {
                BeastDoing::Act(a) => beast::ACTIONS[a.action].seconds,
                BeastDoing::Go(pace, _) => pace.seconds(),
            },
            _ => 1.0,
        };
        let end = m
            .end
            .unwrap_or(script.duration.unwrap_or(one).max(m.start + 1e-3));
        let plays = match (m.repeat, m.pingpong) {
            (Some(Some(n)), _) => n as f64,
            (None, true) => 2.0,
            _ => 1.0,
        };
        finite_end = finite_end.max(m.start + (end - m.start) * plays);
    }
    let duration = match script.duration {
        Some(d) => d,
        None if finite_end > 0.0 => finite_end,
        None if script
            .motions
            .iter()
            .any(|m| matches!(m.kind, Kind::Face(_))) =>
        {
            4.0
        }
        None if script.motions.iter().all(|m| m.repeat.is_none()) => 1.0,
        None => {
            return Err(
                "tekrar/repeat without a count needs a length: add a line like  süre 4".into(),
            )
        }
    };
    let fps = script.fps.unwrap_or(30.0);

    let layered = layer_acts(&nodes, script, duration);
    let script = layered.as_ref().unwrap_or(script);
    let mut motions: Vec<Motion> = Vec::new();
    for m in &script.motions {
        match &m.kind {
            Kind::Walk(w) => motions.extend(expand_walk(glb, &nodes, m, w, script, duration, zup)?),
            // In hand already: nothing to do for it.
            Kind::Act(a) if a.held => {}
            // Beside whatever else the figure does (see `add_faces`).
            Kind::Face(_) | Kind::Play(_) => {}
            Kind::Act(a) => motions.extend(expand_act(glb, &nodes, m, a, script, duration, zup)?),
            Kind::Beast(b) => {
                if matches!(&b.doing, BeastDoing::Act(a) if a.lost_on_a_beast(beast::ACTIONS[a.action].names[0] == "ol"))
                {
                    warnings.push(format!(
                        "line {}: a four-legged figure only tells soldan/from-left and sağdan/from-right apart, in öl/die; what else is said of the blow makes no difference",
                        m.line
                    ));
                }
                motions.extend(expand_beast(&nodes, m, b, script, duration, zup)?)
            }
            _ => motions.push(m.clone()),
        }
    }
    let overs: Vec<usize> = motions
        .iter()
        .filter(|m| matches!(&m.kind, Kind::Act(a) if a.over))
        .map(|m| m.line)
        .collect();
    // Standing about, and its limbs: other moves are meant to come over it.
    let idles: Vec<usize> = (motions.iter())
        .filter(|m| match &m.kind {
            Kind::Act(a) => ACTIONS[a.action].names[0] == "bekle",
            Kind::Beast(b) => {
                matches!(&b.doing, BeastDoing::Act(a) if beast::ACTIONS[a.action].names[0] == "bekle")
            }
            _ => false,
        })
        .map(|m| m.line)
        .collect();
    let mut tracks: Vec<(usize, Track)> = Vec::new();
    for m in &motions {
        let at = |e: String| format!("line {}: {e}", m.line);
        let ni = find_node(&nodes, &m.node).map_err(at)?;
        let end = m.end.unwrap_or(if script.duration.is_some() {
            duration
        } else {
            m.start + 1.0
        });
        if end <= m.start {
            return Err(at(format!(
                "motion starts at {}s, after the animation ends",
                m.start
            )));
        }
        if m.start >= duration {
            warnings.push(format!(
                "line {}: starts at {}s, after the animation ends at {duration}s",
                m.line, m.start
            ));
        }
        let span = end - m.start;
        let plays = match (m.repeat, m.pingpong) {
            (Some(Some(n)), _) => n as usize,
            (Some(None), _) => {
                (((duration - m.start) / span).ceil().max(1.0) as usize).min(100_000)
            }
            (None, true) => 2,
            (None, false) => 1,
        };
        // Script coordinates are the scene's (world, at rest); a node attached to a parent moves
        // in that parent's frame, so its points and directions are taken into it.
        let inv = nodes[ni]
            .parent
            .and_then(|p| m_inverse(&rest_world(&nodes, p)))
            .unwrap_or(M_ID);
        let pt = |p: V3| m_point(&inv, to_file(p, zup));
        let vc = |v: V3| m_dir(&inv, to_file(v, zup));
        let joint = || joint(glb, &nodes, ni);
        let ends = given(glb, ni, "kimilti_ends");
        let pivot = match &m.pivot {
            Pivot::Auto | Pivot::Top if ends.is_some() => ends.expect("checked").0,
            Pivot::Bottom if ends.is_some() => ends.expect("checked").1,
            Pivot::Auto if joint().is_some() => joint().expect("checked"),
            Pivot::Point(p) => pt(*p),
            Pivot::Origin => nodes[ni].t,
            other => match node_bounds(glb, &nodes, ni) {
                Some((lo, hi)) => {
                    let mut c = scale(add(lo, hi), 0.5);
                    match other {
                        Pivot::Bottom => c[1] = lo[1],
                        Pivot::Top => c[1] = hi[1],
                        _ => {}
                    }
                    c
                }
                None => nodes[ni].t,
            },
        };
        let kind = match &m.kind {
            Kind::Move(a, b) => Kind::Move(vc(*a), vc(*b)),
            Kind::Rotate(ax, a, b) => Kind::Rotate(norm(vc(*ax)), *a, *b),
            Kind::Scale(a, b) => Kind::Scale(scale_to_file(*a, zup), scale_to_file(*b, zup)),
            Kind::Path(p) => Kind::Path(Path {
                points: p.points.iter().map(|&q| vc(q)).collect(),
                closed: p.closed,
                face: p.face.map(|f| to_file(f, zup)),
            }),
            Kind::Look(l) => Kind::Look(l.clone()),
            // Hop straight up the scene's up axis (Forma: +Z in script, glTF: +Y).
            Kind::Hop(h) => Kind::Move(
                [0.0; 3],
                vc(if zup { [0.0, 0.0, *h] } else { [0.0, *h, 0.0] }),
            ),
            Kind::Shake(a) => Kind::Shake(*a),
            Kind::Walk(w) => Kind::Walk(Box::new(Walk {
                to: [0.0; 3],
                sink: vc(w.sink),
                // A straight walk is a two-point path, so the body turns to face where it goes.
                path: w
                    .path
                    .clone()
                    .or_else(|| {
                        (len(w.to) > 1e-9).then(|| Path {
                            points: vec![[0.0; 3], w.to],
                            closed: false,
                            face: None,
                        })
                    })
                    .as_ref()
                    .map(|p| Path {
                        points: p.points.iter().map(|&q| vc(q)).collect(),
                        closed: p.closed,
                        face: Some(to_file(w.dir.unwrap_or([1.0, 0.0, 0.0]), zup)),
                    }),
                ..(**w).clone()
            })),
            Kind::Bend(b) => Kind::Bend(Bend {
                axis: norm(vc(b.axis)),
                ..b.clone()
            }),
            Kind::Step(s) => Kind::Step(Step {
                axis: norm(vc(s.axis)),
                ..s.clone()
            }),
            Kind::Act(a) => Kind::Act(Box::new(Act {
                to: a.to.map(vc),
                height: a.height.map(|h| h * len(m_dir(&inv, [0.0, 1.0, 0.0]))),
                ..(**a).clone()
            })),
            Kind::Limb(j) => Kind::Limb(*j),
            Kind::Face(f) => Kind::Face(f.clone()),
            Kind::Play(p) => Kind::Play(p.clone()),
            Kind::Beast(b) => {
                let mut b = b.clone();
                if let BeastDoing::Act(a) = &mut b.doing {
                    a.to = a.to.map(vc);
                    a.height = a.height.map(|h| h * len(m_dir(&inv, [0.0, 1.0, 0.0])));
                }
                Kind::Beast(b)
            }
        };
        let aim = match &m.kind {
            Kind::Look(l) => {
                let is_camera = glb.json["nodes"][ni].get("camera").is_some();
                let front = l.front.map(|f| to_file(f, zup)).unwrap_or(if is_camera {
                    [0.0, 0.0, -1.0]
                } else {
                    [1.0, 0.0, 0.0]
                });
                let target = match &l.at {
                    LookAt::Point(p) => AimTarget::Point(pt(*p)),
                    LookAt::Node(name) => {
                        let ti = find_node(&nodes, name).map_err(at)?;
                        if ti == ni {
                            return Err(at("a node cannot look at itself".into()));
                        }
                        if nodes[ti].parent != nodes[ni].parent {
                            warnings.push(format!(
                                "line {}: '{}' and '{name}' have different parents; aiming uses their local positions",
                                m.line, m.node
                            ));
                        }
                        let centre = node_bounds(glb, &nodes, ti)
                            .map(|(lo, hi)| scale(add(lo, hi), 0.5))
                            .unwrap_or(nodes[ti].t);
                        AimTarget::Node(ti, sub(centre, nodes[ti].t))
                    }
                };
                Some(Aim { target, front })
            }
            _ => None,
        };
        let ti = match tracks.iter().position(|(i, _)| *i == ni) {
            Some(p) => p,
            None => {
                tracks.push((ni, Track::default()));
                tracks.len() - 1
            }
        };
        let tr = &mut tracks[ti].1;
        for k in 0..plays {
            let s = m.start + span * k as f64;
            let back = m.pingpong && k % 2 == 1;
            let kind = if back {
                match &kind {
                    Kind::Move(a, b) => Kind::Move(*b, *a),
                    Kind::Rotate(ax, a, b) => Kind::Rotate(*ax, *b, *a),
                    Kind::Scale(a, b) => Kind::Scale(*b, *a),
                    Kind::Look(l) => Kind::Look(l.clone()),
                    Kind::Hop(h) => Kind::Hop(*h),
                    Kind::Shake(a) => Kind::Shake(*a),
                    Kind::Walk(w) => Kind::Walk(w.clone()),
                    Kind::Bend(b) => Kind::Bend(b.clone()),
                    Kind::Step(s) => Kind::Step(s.clone()),
                    Kind::Act(a) => Kind::Act(a.clone()),
                    Kind::Beast(b) => Kind::Beast(b.clone()),
                    Kind::Limb(j) => Kind::Limb(*j),
                    Kind::Face(f) => Kind::Face(f.clone()),
                    Kind::Play(p) => Kind::Play(p.clone()),
                    Kind::Path(p) => {
                        let mut r = p.clone();
                        r.points.reverse();
                        if r.closed {
                            // Same loop, travelled the other way from the same start.
                            r.points.rotate_right(1);
                        }
                        Kind::Path(r)
                    }
                }
            } else {
                kind.clone()
            };
            let curve = match &kind {
                Kind::Path(p) => Some(Arc::new(Curve::new(p))),
                Kind::Walk(w) => match (&w.path, &m.kind) {
                    (Some(p), Kind::Walk(asked)) if is_climb(asked, zup) => {
                        let up = len(m_dir(&inv, [0.0, 1.0, 0.0]));
                        let rise = w.rise.map(|r| r * up);
                        Some(Arc::new(Curve::ground(p, rise).map_err(at)?))
                    }
                    (p, _) => p.as_ref().map(|p| Arc::new(Curve::new(p))),
                },
                // Back, aside or up: without turning that way.
                Kind::Act(a) if a.distance.is_some() && !a.heads => a.to.map(|to| {
                    Arc::new(Curve::new(&Path {
                        points: vec![[0.0; 3], to],
                        closed: false,
                        face: None,
                    }))
                }),
                Kind::Act(a) => straight(a.to, front_of(a.dir, zup)),
                Kind::Beast(b) => match &b.doing {
                    BeastDoing::Act(a) => straight(a.to, front_of(b.dir, zup)),
                    BeastDoing::Go(_, w) if goes(w) => {
                        let mut c = climb_curve(&nodes, ni, w, zup).map_err(at)?;
                        c.face = Some(front_of(b.dir, zup));
                        Some(Arc::new(c))
                    }
                    BeastDoing::Go(..) => None,
                },
                _ => None,
            };
            let seg = Seg {
                line: m.line,
                start: s,
                end: s + span,
                ease: m.ease,
                kind,
                pivot,
                curve,
                aim: aim.clone(),
                base: [0.0; 3],
                chain: m.chain,
                speed: (1.0, 1.0),
                turn: None,
                came: None,
                gait: None,
                body: None,
                performer: None,
                frame: M_ID,
            };
            match seg.kind {
                _ if overs.contains(&m.line) => tr.over.push(seg),
                Kind::Move(..)
                | Kind::Path(..)
                | Kind::Shake(..)
                | Kind::Hop(..)
                | Kind::Walk(..)
                | Kind::Act(..)
                | Kind::Beast(..) => tr.moves.push(seg),
                Kind::Rotate(..)
                | Kind::Look(..)
                | Kind::Bend(..)
                | Kind::Step(..)
                | Kind::Limb(..) => tr.rots.push(seg),
                Kind::Scale(..) => tr.scales.push(seg),
                Kind::Face(..) | Kind::Play(..) => {}
            }
        }
    }
    for (ni, tr) in &mut tracks {
        for v in [&mut tr.moves, &mut tr.rots, &mut tr.scales, &mut tr.over] {
            v.sort_by(|a, b| a.start.total_cmp(&b.start));
        }
        // `devam`: each chained movement starts where the one before it ended.
        let mut last = [0.0; 3];
        let mut facing: Option<(Q, V3)> = None;
        // Speed of a run that goes on into the next movement.
        let mut pace = None;
        // Hangs from an edge as the next movement begins.
        let mut hangs = false;
        for seg in &mut tr.moves {
            pace = pace.filter(|_| seg.chain);
            if seg.chain {
                seg.base = last;
                if seg.own_facing(0.0).is_none() {
                    seg.turn = facing;
                } else if matches!(&seg.kind, Kind::Walk(_))
                    || matches!(&seg.kind, Kind::Beast(b) if matches!(b.doing, BeastDoing::Go(..)))
                {
                    seg.came = facing.map(|f| f.0);
                }
            }
            face_wall(glb, &nodes, *ni, seg, (pace, hangs && seg.chain), zup)
                .map_err(|e| format!("line {}: {e}", seg.line))?;
            last = seg.end_offset();
            facing = seg.end_facing();
            hangs = matches!(&seg.kind, Kind::Act(a) if a.wall.is_some_and(|w| w.hangs_on())
                || a.pole.is_some_and(|p| !p.down));
            pace = match &seg.kind {
                Kind::Walk(w) if w.run => seg.walk_speed(),
                _ => None,
            };
        }
        // Walks and runs that follow on without a gap meet at their average speed.
        for i in 1..tr.moves.len() {
            let (prev, next) = (&tr.moves[i - 1], &tr.moves[i]);
            if !next.chain || (next.start - prev.end).abs() > 1e-6 {
                continue;
            }
            let (Some(v0), Some(v1)) = (prev.walk_speed(), next.walk_speed()) else {
                continue;
            };
            // Next to a walk on the spot (or `dön`) it keeps its own pace, as it does alone.
            if v0 <= 1e-9 || v1 <= 1e-9 {
                continue;
            }
            let vm = 0.5 * (v0 + v1);
            if v0 > 1e-9 {
                tr.moves[i - 1].speed.1 = (vm / v0).clamp(0.0, 2.5);
            }
            if v1 > 1e-9 {
                tr.moves[i].speed.0 = (vm / v1).clamp(0.0, 2.5);
            }
        }
        for v in [&tr.moves, &tr.rots, &tr.scales, &tr.over] {
            for w in v.windows(2) {
                if w[1].start < w[0].end - 1e-9 && !idles.contains(&w[0].line) {
                    warnings.push(format!(
                        "overlapping motions of the same kind at {:.2}s: the later one takes over",
                        w[1].start
                    ));
                    break;
                }
            }
        }
    }
    add_gaits(glb, &nodes, &mut tracks, &mut warnings)?;
    add_performers(glb, &nodes, &mut tracks, &mut warnings, zup)?;
    rise::let_go(&mut tracks);
    warnings.dedup();
    let samples = (duration * fps).ceil() as usize + 1;
    if samples.saturating_mul(tracks.len()) > 5_000_000 {
        return Err(format!(
            "{} nodes x {samples} keyframes is too much; lower fps or süre/duration",
            tracks.len()
        ));
    }
    let mut plan = Plan {
        nodes,
        duration,
        fps,
        tracks,
        links: Vec::new(),
        info: json!({"loop": script.looped, "speed": 0.0}),
        holds: Vec::new(),
        hitches: Vec::new(),
        paddles: Vec::new(),
        pours: Vec::new(),
        barrows: Vec::new(),
        togethers: Vec::new(),
        hits: Vec::new(),
        throws: Vec::new(),
        butts: Vec::new(),
        wheels: Vec::new(),
        shots: Vec::new(),
        cords: Vec::new(),
        rides: Vec::new(),
        faces: face::Faces::default(),
        played: Vec::new(),
        stances: Vec::new(),
        loose: loose::Loose::default(),
    };
    plan.add_hitches(glb, script)?;
    plan.add_rides(glb, script, zup, &mut warnings)?;
    plan.add_holds(glb, script, zup, &mut warnings)?;
    if script.duration.is_none() {
        plan.duration = plan.duration.max(plan.landed());
    }
    plan.roll_barrows(plan.duration);
    if let Some(i) = plan.figure_info(glb, script, zup)? {
        for (k, v) in i {
            plan.info[k] = v;
        }
    }
    if !plan.hits.is_empty() {
        plan.info["hits"] = std::mem::take(&mut plan.hits).into();
    }
    if !plan.throws.is_empty() {
        plan.info["throws"] = std::mem::take(&mut plan.throws).into();
    }
    Ok((plan, warnings))
}

/// A foot to watch: its node, the sole in it, the height it rests at, the length of its leg.
type Foot = (usize, V3, f64, f64);

/// Four decimals, which no one can see the difference of.
fn short(v: f64) -> f64 {
    (v * 1e4).round() / 1e4 + 0.0
}

/// Body offset of a walk `u` (0..1) of the way through: steady travel, and a dip at each step
/// (the body is highest when the legs pass each other, lowest when they are spread).
fn walk_offset(w: &Walk, u: f64) -> V3 {
    let p = (u * 2.0 * w.cycles as f64).fract();
    let dip = if w.run {
        4.0 * p * (1.0 - p)
    } else {
        // Exactly as much as the swung legs are shorter, so the foot stays on the ground.
        let full = w.angle.to_radians();
        let now = full * (std::f64::consts::PI * p).sin();
        (1.0 - now.cos()) / (1.0 - full.cos()).max(1e-12)
    };
    add(scale(w.to, u), scale(w.sink, dip))
}

/// Longest leg of a walk: upper plus lower part, in its parent's units.
fn leg_length(glb: &Glb, nodes: &[Node], w: &Walk) -> f64 {
    let height = |name: &str| {
        let Ok(i) = find_node(nodes, name) else {
            return 0.0;
        };
        match given(glb, i, "kimilti_ends") {
            Some((a, b)) => len(sub(a, b)),
            None => node_bounds(glb, nodes, i).map_or(0.0, |(lo, hi)| hi[1] - lo[1]),
        }
    };
    w.legs
        .iter()
        .enumerate()
        .map(|(k, l)| height(l) + w.knees.get(k).map(|s| height(s)).unwrap_or(0.0))
        .fold(0.0, f64::max)
}

/// How far out a figure with a barrow swings when it turns round: the middle of the bend it
/// walks.
const BARROW_BEND: f64 = 0.6;

/// `dön` with a barrow in hand: a barrow does not turn on the spot, so the figure pushes it
/// round a tight bend instead, the same way round and as far, in the same time.
fn turn_barrows(
    glb: &Glb,
    nodes: &[Node],
    script: &Script,
    zup: bool,
) -> Result<Option<Script>, String> {
    let spins = |m: &Motion| matches!(&m.kind, Kind::Walk(w) if w.spin != 0.0);
    if !script.motions.iter().any(spins) {
        return Ok(None);
    }
    // Ground directions: across x and y with z up, across x and z with y up.
    let turn = |v: V3, deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        if zup {
            [v[0] * c - v[1] * s, v[0] * s + v[1] * c, 0.0]
        } else {
            [v[0] * c + v[2] * s, 0.0, -v[0] * s + v[2] * c]
        }
    };
    let flat = |v: V3| {
        norm(if zup {
            [v[0], v[1], 0.0]
        } else {
            [v[0], 0.0, v[2]]
        })
    };
    let mut out = script.clone();
    let mut order: Vec<usize> = (0..out.motions.len()).collect();
    order.sort_by(|&a, &b| out.motions[a].start.total_cmp(&out.motions[b].start));
    let mut held: std::collections::HashMap<String, String> = Default::default();
    // What each carries with another (`tut sedye, birlikte`), and the turns already laid out.
    let mut shared: std::collections::HashMap<String, String> = Default::default();
    let mut done: Vec<usize> = Vec::new();
    let mut facing: std::collections::HashMap<String, V3> = Default::default();
    let mut changed = false;
    for i in order {
        if done.contains(&i) {
            continue;
        }
        // Two turning round with a stretcher between them: the front one walks a bend wide
        // enough for it, the one behind goes in its steps.
        let pair = {
            let m = &out.motions[i];
            match (&m.kind, shared.get(&m.node)) {
                (Kind::Walk(w), Some(thing)) if w.spin != 0.0 => out
                    .motions
                    .iter()
                    .enumerate()
                    .find(|(j, o)| {
                        *j != i
                            && o.node != m.node
                            && shared.get(&o.node) == Some(thing)
                            && (o.start - m.start).abs() < 1e-6
                            && matches!(&o.kind, Kind::Walk(v) if v.spin == w.spin)
                    })
                    .map(|(j, _)| j),
                _ => None,
            }
        };
        if let Some(j) = pair {
            let (a, b) = (out.motions[i].node.clone(), out.motions[j].node.clone());
            let at = |n: &str| stood_at(glb, nodes, script, zup, n, out.motions[i].start);
            let (pa, pb) = (at(&a)?, at(&b)?);
            let was = facing.get(&a).copied().unwrap_or([1.0, 0.0, 0.0]);
            let (front, back) = if dot(sub(pa, pb), was) >= 0.0 {
                (i, j)
            } else {
                (j, i)
            };
            let Kind::Walk(w) = &out.motions[front].kind else {
                continue;
            };
            let spin = w.spin;
            let reach = 1.3;
            let side = if spin > 0.0 { 90.0 } else { -90.0 };
            let middle = scale(turn(was, side), reach);
            let steps = ((spin.abs() / 22.5).ceil() as usize).max(4);
            let apart = len(sub(pa, pb));
            let mut points: Vec<V3> = (0..=steps)
                .map(|k| {
                    add(
                        middle,
                        turn(scale(middle, -1.0), spin * k as f64 / steps as f64),
                    )
                })
                .collect();
            // On past the bend as far as they stand apart, so the one behind comes round it too
            // and the two end the other way about.
            let out_of = *points.last().unwrap_or(&[0.0; 3]);
            points.push(add(out_of, scale(turn(was, spin), apart)));
            let lead = out.motions[front].node.clone();
            if let Kind::Walk(w) = &mut out.motions[front].kind {
                **w = Walk {
                    path: Some(Path {
                        points,
                        closed: false,
                        face: None,
                    }),
                    to: [0.0; 3],
                    spin: 0.0,
                    ..(**w).clone()
                };
            }
            if let Kind::Walk(w) = &mut out.motions[back].kind {
                **w = Walk {
                    follow: Some(lead),
                    spin: 0.0,
                    ..(**w).clone()
                };
            }
            for n in [a, b] {
                facing.insert(n, turn(was, spin));
            }
            done.push(j);
            changed = true;
            continue;
        }
        let m = &mut out.motions[i];
        let node = m.node.clone();
        match &mut m.kind {
            Kind::Act(a) if a.barrow => {
                held.insert(node, a.object.clone().unwrap_or_default());
            }
            Kind::Act(a) if a.together => {
                shared.insert(node, a.object.clone().unwrap_or_default());
            }
            Kind::Act(a) if a.verb == "birak" && a.object.as_ref() == held.get(&node) => {
                held.remove(&node);
            }
            Kind::Act(a) if a.verb == "birak" && a.object.as_ref() == shared.get(&node) => {
                shared.remove(&node);
            }
            Kind::Walk(w) => {
                let was = *facing
                    .entry(node.clone())
                    .or_insert_with(|| flat(w.dir.unwrap_or([1.0, 0.0, 0.0])));
                if w.spin != 0.0 && held.contains_key(&node) {
                    // Round a bend about a point to the side it turns to.
                    let side = if w.spin > 0.0 { 90.0 } else { -90.0 };
                    let middle = scale(turn(was, side), BARROW_BEND);
                    let steps = ((w.spin.abs() / 22.5).ceil() as usize).max(4);
                    let points = (0..=steps)
                        .map(|k| {
                            let deg = w.spin * k as f64 / steps as f64;
                            add(middle, turn(scale(middle, -1.0), deg))
                        })
                        .collect();
                    let spin = w.spin;
                    **w = Walk {
                        path: Some(Path {
                            points,
                            closed: false,
                            face: None,
                        }),
                        to: [0.0; 3],
                        spin: 0.0,
                        ..(**w).clone()
                    };
                    facing.insert(node, turn(was, spin));
                    changed = true;
                    continue;
                }
                let now = match (&w.path, w.spin) {
                    (_, spin) if spin != 0.0 => turn(was, spin),
                    (Some(p), _) => match p.points.as_slice() {
                        [.., a, b] => flat(sub(*b, *a)),
                        _ => was,
                    },
                    (None, _) if len(w.to) > 1e-9 => flat(w.to),
                    _ => was,
                };
                facing.insert(node, now);
            }
            _ => {}
        }
    }
    Ok(changed.then_some(out))
}

/// Where a body stands across the ground at `t`, in script coordinates: where it stood at rest,
/// and how far its walks before then have taken it.
fn stood_at(
    glb: &Glb,
    nodes: &[Node],
    script: &Script,
    zup: bool,
    name: &str,
    t: f64,
) -> Result<V3, String> {
    let i = find_node(nodes, name)?;
    let up = nodes[i].parent.map_or(M_ID, |p| rest_world(nodes, p));
    let mid = node_bounds(glb, nodes, i).map_or(nodes[i].t, |(lo, hi)| scale(add(lo, hi), 0.5));
    let p = m_point(&up, mid);
    let mut at = if zup {
        [p[0], -p[2], 0.0]
    } else {
        [p[0], 0.0, p[2]]
    };
    let mut off = [0.0; 3];
    for m in script
        .motions
        .iter()
        .filter(|m| m.node == name && m.start < t - 1e-9)
    {
        if let Kind::Walk(w) = &m.kind {
            let gone = match &w.path {
                Some(p) => sub(*p.points.last().unwrap_or(&[0.0; 3]), p.points[0]),
                None => w.to,
            };
            off = if m.chain { add(off, gone) } else { gone };
        }
    }
    at = add(at, off);
    Ok(at)
}

/// `takip govde`: a walk in the steps of the leader's walk at the same time, from where this
/// figure stands behind it, as far as the leader goes.
fn follow_leaders(
    glb: &Glb,
    nodes: &[Node],
    script: &Script,
    zup: bool,
) -> Result<Option<Script>, String> {
    let follows = |m: &Motion| matches!(&m.kind, Kind::Walk(w) if w.follow.is_some());
    if !script.motions.iter().any(follows) {
        return Ok(None);
    }
    let from_file = |v: V3| if zup { [v[0], -v[2], v[1]] } else { v };
    // Where a body stands across the ground at rest, in script coordinates.
    let stands = |name: &str| -> Result<V3, String> {
        let i = find_node(nodes, name)?;
        let up = nodes[i].parent.map_or(M_ID, |p| rest_world(nodes, p));
        let mid = node_bounds(glb, nodes, i).map_or(nodes[i].t, |(lo, hi)| scale(add(lo, hi), 0.5));
        let p = from_file(m_point(&up, mid));
        Ok(if zup {
            [p[0], p[1], 0.0]
        } else {
            [p[0], 0.0, p[2]]
        })
    };
    // How far a walk takes it, and the whole of its way from its start.
    let way = |w: &Walk| -> Vec<V3> {
        match &w.path {
            Some(p) => p.points.iter().map(|q| sub(*q, p.points[0])).collect(),
            None => vec![[0.0; 3], w.to],
        }
    };
    // Where a figure has got to by `t` through its walks before then.
    let by = |node: &str, t: f64| {
        let mut off = [0.0; 3];
        for m in script
            .motions
            .iter()
            .filter(|m| m.node == node && m.start < t - 1e-9)
        {
            if let Kind::Walk(w) = &m.kind {
                if w.follow.is_none() {
                    let gone = *way(w).last().unwrap_or(&[0.0; 3]);
                    off = if m.chain { add(off, gone) } else { gone };
                }
            }
        }
        off
    };
    let mut out = script.clone();
    for m in out.motions.iter_mut() {
        let Kind::Walk(w) = &m.kind else { continue };
        let Some(who) = w.follow.clone() else {
            continue;
        };
        let at = |e: String| format!("line {}: {e}", m.line);
        if who == m.node {
            return Err(at("a figure cannot follow itself".into()));
        }
        let lead = script.motions.iter().filter(|o| o.node == who).find(|o| {
            matches!(&o.kind, Kind::Walk(l) if l.follow.is_none() && goes(l))
                && (o.start - m.start).abs() < 1e-6
        });
        let Some(lead) = lead else {
            return Err(at(format!(
                "'{who}' has no walk starting then to follow; give both the same time: {who}: yürü yol ..., 2..6 and {}: takip {who}, 2..6",
                m.node
            )));
        };
        let Kind::Walk(l) = &lead.kind else { continue };
        let ahead = sub(
            add(stands(&who).map_err(at)?, by(&who, m.start)),
            add(stands(&m.node).map_err(at)?, by(&m.node, m.start)),
        );
        let ahead = if zup {
            [ahead[0], ahead[1], 0.0]
        } else {
            [ahead[0], 0.0, ahead[2]]
        };
        let theirs = way(l);
        let mut points = vec![[0.0; 3]];
        points.extend(theirs.iter().map(|p| add(ahead, *p)));
        // In the leader's steps, as far as the leader goes and no further.
        let mut left: f64 = theirs.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
        let mut cut = vec![points[0]];
        for w in points.windows(2) {
            let d = len(sub(w[1], w[0]));
            if d >= left {
                if d > 1e-9 {
                    cut.push(add(w[0], scale(sub(w[1], w[0]), left / d)));
                }
                break;
            }
            left -= d;
            cut.push(w[1]);
        }
        let mine = (**w).clone();
        let path = Path {
            points: cut,
            closed: false,
            face: None,
        };
        m.kind = Kind::Walk(Box::new(Walk {
            path: Some(path),
            to: [0.0; 3],
            follow: None,
            run: l.run,
            stride: l.stride,
            stride_set: l.stride_set,
            angle: l.angle,
            knee_angle: l.knee_angle,
            elbow_angle: l.elbow_angle,
            arm_angle: l.arm_angle,
            ..mine
        }));
        m.end = lead.end;
    }
    Ok(Some(out))
}

/// Whether a walk goes up or down anywhere (script coordinates).
fn is_climb(w: &Walk, zup: bool) -> bool {
    if w.planted {
        return true;
    }
    let h = |p: &V3| if zup { p[2] } else { p[1] };
    match &w.path {
        Some(p) => p
            .points
            .iter()
            .any(|q| (h(q) - h(&p.points[0])).abs() > 1e-9),
        None => h(&w.to).abs() > 1e-9,
    }
}

/// The path of a walk over uneven ground, in the frame of its body's parent.
fn climb_curve(nodes: &[Node], body: usize, w: &Walk, zup: bool) -> Result<Curve, String> {
    let inv = nodes[body]
        .parent
        .and_then(|p| m_inverse(&rest_world(nodes, p)))
        .unwrap_or(M_ID);
    let points = match &w.path {
        Some(p) => p.points.clone(),
        None => vec![[0.0; 3], w.to],
    };
    let path = Path {
        points: points
            .iter()
            .map(|&q| m_dir(&inv, to_file(q, zup)))
            .collect(),
        closed: w.path.as_ref().is_some_and(|p| p.closed),
        face: None,
    };
    let up = len(m_dir(&inv, [0.0, 1.0, 0.0]));
    Curve::ground(&path, w.rise.map(|r| r * up))
}

/// A walk's legs at rest, in the frame of its body's parent; `None` when a part has no shape
/// of its own to measure (a bone).
fn rest_legs(
    glb: &Glb,
    nodes: &[Node],
    body: usize,
    (legs, knees): (&[String], &[String]),
    front: V3,
) -> Result<Option<Vec<Leg>>, String> {
    let frame = |i: usize| nodes[i].parent.map_or(M_ID, |p| rest_world(nodes, p));
    let inv = m_inverse(&frame(body)).unwrap_or(M_ID);
    let mut out = Vec::new();
    for (k, name) in legs.iter().enumerate() {
        let upper = find_node(nodes, name)?;
        let lower = knees.get(k).map(|n| find_node(nodes, n)).transpose()?;
        // Middle of a part's top (its joint) and bottom, and half its length along the front.
        let ends = |i: usize| {
            if let Some((a, b)) = given(glb, i, "kimilti_ends") {
                let half = &glb.json["nodes"][i]["extras"]["kimilti_half"];
                return Some((a, b, half.as_f64().unwrap_or(0.0)));
            }
            let (lo, hi) = node_bounds(glb, nodes, i)?;
            let m = m_mul(&inv, &frame(i));
            let mid = scale(add(lo, hi), 0.5);
            let (a, b) = box_through(&m, (lo, hi));
            let half = 0.5 * (0..3).map(|j| (b[j] - a[j]) * front[j].abs()).sum::<f64>();
            Some((
                m_point(&m, [mid[0], hi[1], mid[2]]),
                m_point(&m, [mid[0], lo[1], mid[2]]),
                half,
            ))
        };
        let Some((hip, sole, half)) = ends(upper) else {
            return Ok(None);
        };
        out.push(match lower {
            Some(l) => {
                let Some((knee, foot, half_foot)) = ends(l) else {
                    return Ok(None);
                };
                Leg {
                    hip,
                    knee: Some(knee),
                    foot,
                    half_foot,
                    back: false,
                }
            }
            None => Leg {
                hip,
                knee: None,
                foot: sole,
                half_foot: half,
                back: false,
            },
        });
    }
    Ok((!out.is_empty() && out.iter().all(|l| l.length() > 1e-9)).then_some(out))
}

/// The figure's front on the ground, in file axes.
fn walk_front(w: &Walk, zup: bool) -> V3 {
    let f = to_file(w.dir.unwrap_or([1.0, 0.0, 0.0]), zup);
    norm([f[0], 0.0, f[2]])
}

/// Gives walks over uneven ground their stride (one step per tread on stairs) and, where the
/// script leaves it open, their length. `None` when there are no such walks.
fn pace_climbs(
    glb: &Glb,
    nodes: &[Node],
    script: &Script,
    zup: bool,
) -> Result<Option<Script>, String> {
    let mut out: Option<Script> = None;
    for (i, m) in script.motions.iter().enumerate() {
        let Kind::Walk(w) = &m.kind else { continue };
        let at = |e: String| format!("line {}: {e}", m.line);
        if !is_climb(w, zup) {
            if w.rise.is_some() {
                return Err(at(
                    "basamak/stairs needs a path that climbs: yürü yol (0,0,0) (2,0,0) (5,0,1.8), basamak=0.18".into(),
                ));
            }
            continue;
        }
        let body = find_node(nodes, &m.node).map_err(at)?;
        let curve = climb_curve(nodes, body, w, zup).map_err(at)?;
        if w.stride_set {
            continue;
        }
        let Some(legs) =
            rest_legs(glb, nodes, body, (&w.legs, &w.knees), walk_front(w, zup)).map_err(at)?
        else {
            continue;
        };
        let leg = legs.iter().map(Leg::length).fold(0.0, f64::max);
        let cycles = climb::natural_cycles(&curve, leg, w.angle);
        let mut w = w.clone();
        let mut end = m.end.or(script.duration);
        if end.is_none() {
            end = Some(m.start + cycles * w.stride);
        }
        w.stride = (end.expect("set above") - m.start).max(1e-3) / cycles;
        let mo = &mut out.get_or_insert_with(|| script.clone()).motions[i];
        mo.end = end;
        mo.kind = Kind::Walk(w);
    }
    Ok(out)
}

/// Works out the footsteps of every walk over uneven ground, once the walks' speeds are known.
fn add_gaits(
    glb: &Glb,
    nodes: &[Node],
    tracks: &mut [(usize, Track)],
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let stepping: Vec<usize> = tracks
        .iter()
        .flat_map(|(_, tr)| &tr.rots)
        .filter(|s| matches!(s.kind, Kind::Step(_)))
        .map(|s| s.line)
        .collect();
    for (body, tr) in tracks.iter_mut() {
        for seg in &mut tr.moves {
            let (Kind::Walk(w), Some(curve)) = (&seg.kind, &seg.curve) else {
                continue;
            };
            if !curve.upright {
                continue;
            }
            let front = w
                .path
                .as_ref()
                .and_then(|p| p.face)
                .unwrap_or([1.0, 0.0, 0.0]);
            let front = norm([front[0], 0.0, front[2]]);
            if !stepping.contains(&seg.line) {
                if !w.legs.is_empty() {
                    warnings.push(format!(
                        "line {}: the legs have no shape of their own to measure, so the feet do not follow the ground",
                        seg.line
                    ));
                }
                continue;
            }
            let Some(legs) = rest_legs(glb, nodes, *body, (&w.legs, &w.knees), front)? else {
                continue;
            };
            if w.knees.is_empty() {
                warnings.push(format!(
                    "line {}: stiff legs cannot step up cleanly; give the lower legs with dizler=/knees=",
                    seg.line
                ));
            }
            let gait = Gait::new(
                legs,
                &climb::Stride {
                    curve,
                    pivot: seg.pivot,
                    front,
                    cycles: w.cycles,
                    run: w.run,
                    bob: if w.run || w.bob.is_some() {
                        len(w.sink)
                    } else {
                        0.0
                    },
                    travel: &|u| seg.travel(u),
                },
            );
            if gait.stretched {
                warnings.push(format!(
                    "line {}: the steps are too long for the legs; leave out adım=/stride= or make it shorter",
                    seg.line
                ));
            }
            seg.gait = Some(Arc::new(gait));
        }
    }
    // The legs follow the body's steps: they need to know where it is.
    let bodies: Vec<Seg> = tracks
        .iter()
        .flat_map(|(_, tr)| &tr.moves)
        .filter(|s| s.gait.is_some())
        .cloned()
        .collect();
    for seg in tracks.iter_mut().flat_map(|(_, tr)| &mut tr.rots) {
        if matches!(seg.kind, Kind::Step(_)) {
            seg.body = bodies
                .iter()
                .find(|b| b.line == seg.line)
                .map(|b| Arc::new(b.clone()));
        }
    }
    Ok(())
}

/// `savun` with a shield goes behind it, with a blade holds that up.
fn arm_guards(glb: &Glb, nodes: &[Node], script: &Script) -> Result<Option<Script>, String> {
    let mut out: Option<Script> = None;
    for (i, m) in script.motions.iter().enumerate() {
        if !matches!(&m.kind, Kind::Act(a) if ACTIONS[a.action].names[0] == "savun") {
            continue;
        }
        // What it has in hand by then.
        let mut has: Vec<(f64, &Act)> = Vec::new();
        let mut own: Vec<(f64, &Act)> = script
            .motions
            .iter()
            .filter(|o| o.node == m.node)
            .filter_map(|o| match &o.kind {
                Kind::Act(a) if a.object.is_some() => {
                    Some((if a.held { f64::MIN } else { o.start }, &**a))
                }
                _ => None,
            })
            .filter(|(start, _)| *start < m.start.max(1e-9))
            .collect();
        own.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t, a) in own {
            match ACTIONS[a.action].names[0] {
                "tut" => has.push((t, a)),
                "birak" | "firlat" => has.retain(|h| h.1.object != a.object),
                _ => {}
            }
        }
        let shield = has.iter().find(|h| h.1.shield).map(|h| h.1);
        let mut blade = None;
        for (_, a) in has.iter().filter(|h| !h.1.upright) {
            if hold::is_blade(glb, nodes, a)? {
                blade = Some(*a);
            }
        }
        let (name, with) = match (shield, blade) {
            (Some(s), _) => ("kalkanla-savun", !s.left),
            (_, Some(b)) => ("kilicla-savun", b.left),
            _ => continue,
        };
        let mo = &mut out.get_or_insert_with(|| script.clone()).motions[i];
        if let Kind::Act(a) = &mut mo.kind {
            a.action = crate::act::find(name).expect("in the table");
            a.left = with;
        }
    }
    Ok(out)
}

/// Figures that do something to each other face each other, unless the script has them facing some
/// way already.
fn face_partners(
    glb: &Glb,
    nodes: &[Node],
    script: &Script,
    zup: bool,
) -> Result<Option<Script>, String> {
    // Who a motion is done with, and the line to blame.
    let with = |m: &Motion| -> Option<(String, usize)> {
        let Kind::Act(a) = &m.kind else { return None };
        if m.line >= PARTNER {
            let line = m.line - PARTNER;
            let first = script.motions.iter().find(|o| o.line == line)?;
            return Some((first.node.clone(), line));
        }
        a.names.as_ref()?;
        Some((a.target()?.clone(), m.line))
    };
    let place = |name: &str| -> Result<V3, String> {
        let i = find_node(nodes, name)?;
        let up = nodes[i].parent.map_or(M_ID, |p| rest_world(nodes, p));
        let (lo, hi) = node_bounds(glb, nodes, i).unwrap_or((nodes[i].t, nodes[i].t));
        Ok(m_point(&up, scale(add(lo, hi), 0.5)))
    };
    let mut out: Option<Script> = None;
    let mut seen: Vec<&str> = Vec::new();
    for m in &script.motions {
        if seen.contains(&m.node.as_str()) {
            continue;
        }
        seen.push(&m.node);
        let mut own: Vec<&Motion> = script.motions.iter().filter(|o| o.node == m.node).collect();
        own.sort_by(|a, b| a.start.total_cmp(&b.start));
        if !own.iter().any(|o| with(o).is_some()) {
            continue;
        }
        let told = own.iter().find_map(|o| match &o.kind {
            Kind::Act(a) => a.dir,
            Kind::Walk(w) => w.dir,
            _ => None,
        });
        // The first thing it does says which way it is made, unless it only has something in hand.
        let first = own.iter().find(|o| match &o.kind {
            Kind::Act(a) => !a.held,
            Kind::Walk(_) => true,
            _ => false,
        });
        let dir = match (told, first.and_then(|o| with(o))) {
            (Some(d), _) => d,
            (None, Some((other, line))) => {
                let at = |e: String| format!("line {line}: {e}");
                let d = sub(place(&other).map_err(at)?, place(&m.node).map_err(at)?);
                // Whoever is dragged lies with its feet away from the one who does it.
                let lies = first.is_some_and(|o| match &o.kind {
                    Kind::Act(a) => ["suruklen", "kurtaril"].contains(&ACTIONS[a.action].names[0]),
                    _ => false,
                });
                let d = if lies { scale(d, -1.0) } else { d };
                // Along one of the axes, as figures are made.
                let d = if d[0].abs() > d[2].abs() {
                    [d[0].signum(), 0.0, 0.0]
                } else {
                    [0.0, 0.0, d[2].signum()]
                };
                if zup {
                    [d[0], -d[2], d[1]]
                } else {
                    d
                }
            }
            (None, None) => continue,
        };
        let sc = out.get_or_insert_with(|| script.clone());
        for o in sc.motions.iter_mut().filter(|o| o.node == m.node) {
            match &mut o.kind {
                Kind::Act(a) => a.dir = a.dir.or(Some(dir)),
                Kind::Walk(w) => w.dir = w.dir.or(Some(dir)),
                _ => {}
            }
        }
    }
    Ok(out)
}

/// The figure's front on the ground, in file axes.
fn front_of(dir: Option<V3>, zup: bool) -> V3 {
    let f = to_file(dir.unwrap_or([1.0, 0.0, 0.0]), zup);
    norm([f[0], 0.0, f[2]])
}

/// Finds the moves that fall into a walk, run or other move of the same figure: those that
/// leave the legs alone are played by the upper body over it. `None` when there are none.
fn layer_acts(nodes: &[Node], script: &Script, duration: f64) -> Option<Script> {
    let end = |m: &Motion| {
        let natural = match &m.kind {
            Kind::Walk(w) => w.stride,
            Kind::Act(a) => ACTIONS[a.action].lasts(a.times),
            _ => 0.0,
        };
        let whole = script.duration.is_some().then_some(duration);
        let one = m.end.or(whole).unwrap_or(m.start + natural);
        match m.repeat {
            Some(None) => duration,
            Some(Some(n)) => m.start + (one - m.start) * n as f64,
            None => one,
        }
    };
    let riding = |m: &Motion| crate::lang::riding(&script.motions, &m.node, m.start);
    let upper = |m: &Motion| {
        let Kind::Act(a) = &m.kind else { return false };
        let action = &ACTIONS[a.action];
        !action.rides() && action.upper_body() || action.from_a_saddle() && riding(m).is_some()
    };
    // Lying low or behind cover it stays there until its next move.
    let stays = |i: usize, o: &Motion| {
        let m = &script.motions[i];
        let Kind::Act(a) = &o.kind else { return false };
        let low = ACTIONS[a.action].ends_low();
        let after = |x: &&Motion| {
            let moves =
                matches!(x.kind, Kind::Walk(_)) || matches!(x.kind, Kind::Act(_)) && !upper(x);
            moves && x.node == o.node && x.start > o.start && x.start <= m.start + 1e-9
        };
        low && !a.beasts_only && !script.motions.iter().any(|x| after(&x))
    };
    let mut out: Option<Script> = None;
    for (i, m) in script.motions.iter().enumerate().filter(|(_, m)| upper(m)) {
        let body = find_node(nodes, &m.node).ok();
        let under = script.motions.iter().find(|o| {
            let base =
                matches!(o.kind, Kind::Walk(_)) || matches!(o.kind, Kind::Act(_)) && !upper(o);
            base && find_node(nodes, &o.node).ok() == body
                && o.start <= m.start + 1e-9
                && (end(o) > m.start + 1e-9 || stays(i, o))
        });
        let Some(under) = riding(m).or(under) else {
            continue;
        };
        let parts = match &under.kind {
            Kind::Walk(w) => w.limbs(),
            Kind::Act(a) => a.limbs.clone(),
            _ => Limbs::default(),
        };
        let mo = &mut out.get_or_insert_with(|| script.clone()).motions[i];
        mo.chain = false;
        if let Kind::Act(a) = &mut mo.kind {
            a.over = true;
            a.limbs.fill(&parts);
        }
    }
    out
}

/// Turns a character move into the body's motion plus one for each limb.
fn expand_act(
    glb: &Glb,
    nodes: &[Node],
    m: &Motion,
    a: &Act,
    script: &Script,
    duration: f64,
    zup: bool,
) -> Result<Vec<Motion>, String> {
    let at = |e: String| format!("line {}: {e}", m.line);
    let action = &ACTIONS[a.action];
    let limbs = &a.limbs;
    if limbs.legs.is_empty() && !limbs.knees.is_empty()
        || limbs.arms.is_empty() && !limbs.elbows.is_empty()
    {
        return Err(at(
            "dizler/knees need bacaklar=, and dirsekler/elbows need kollar=".into(),
        ));
    }
    let front = front_of(a.dir, zup);
    if len(front) < 0.5 {
        return Err(at(
            "the figure's front (yön=) cannot point straight up".into()
        ));
    }
    let body = find_node(nodes, &m.node).map_err(at)?;
    for (part, _) in limbs.holders("") {
        if find_node(nodes, &part).map_err(at)? == body {
            return Err(at(format!(
                "'{part}' is the body itself; name its legs, arms and head"
            )));
        }
    }
    let mut a = a.clone();
    let far = action.travel.filter(|&d| d > 0.0 && !a.in_place);
    if let (None, Some(far)) = (a.to, far) {
        // Straight ahead, as far as suits the legs (or the body, for a figure with none).
        let legs = rest_legs(glb, nodes, body, (&limbs.legs, &limbs.knees), front).map_err(at)?;
        let leg = match legs {
            Some(l) => l.iter().map(Leg::length).fold(0.0, f64::max),
            None => node_bounds(glb, nodes, body).map_or(1.0, |(lo, hi)| hi[1] - lo[1]),
        };
        let f = a.dir.unwrap_or([1.0, 0.0, 0.0]);
        a.to = Some(scale(norm(f), far * leg));
        if m.chain {
            // The way it faces by then.
            a.distance = Some(far * leg);
        }
    }
    let mut base = Motion {
        ease: Ease::Linear,
        pingpong: false,
        ..m.clone()
    };
    let end = m.end.unwrap_or(if script.duration.is_some() {
        duration
    } else {
        m.start + action.lasts(a.times)
    });
    base.end = Some(end);
    // In the water after something else it is one long move, so it comes out of that only once.
    let once = action.floats && action.steps.is_some() && m.chain;
    if action.loops && a.distance.is_none() && m.repeat.is_none() && end > m.start && !once {
        // A whole number of breaths, so the clip loops.
        let n = ((end - m.start) / action.seconds)
            .round()
            .clamp(1.0, 10_000.0);
        base.end = Some(m.start + (end - m.start) / n);
        base.repeat = Some(Some(n as u32));
    }
    let mut out = vec![Motion {
        kind: Kind::Act(Box::new(a.clone())),
        ..base.clone()
    }];
    let mut limb = |node: &String, j: Joint, pivot: Pivot| {
        out.push(Motion {
            node: node.clone(),
            kind: Kind::Limb(j),
            pivot,
            chain: false,
            ..base.clone()
        })
    };
    for (names, joint) in [
        (&limbs.legs, Joint::Thigh as fn(usize) -> Joint),
        (&limbs.knees, Joint::Shin),
        (&limbs.arms, Joint::Arm),
        (&limbs.elbows, Joint::Forearm),
    ] {
        for (k, node) in names.iter().enumerate() {
            // Over a walk the lower legs have nothing to do.
            if !(a.over && matches!(joint(k), Joint::Shin(_))) {
                limb(node, joint(k), Pivot::Top);
            }
        }
    }
    if let Some(h) = &limbs.head {
        limb(h, Joint::Head, Pivot::Bottom);
    }
    Ok(out)
}

/// The way of a move that goes somewhere, facing it; `None` on the spot.
fn straight(to: Option<V3>, front: V3) -> Option<Arc<Curve>> {
    let to = to.filter(|d| len([d[0], 0.0, d[2]]) > 1e-9)?;
    let mut c = Curve::new(&Path {
        points: vec![[0.0; 3], to],
        closed: false,
        face: Some(front),
    });
    c.upright = true;
    Some(Arc::new(c))
}

/// Whether a walk goes anywhere, rather than stepping on the spot.
fn goes(w: &Walk) -> bool {
    w.path.is_some() || len(w.to) > 1e-9
}

/// The four legs of a beast at rest: left fore, right fore, left hind, right hind.
fn beast_legs(
    glb: &Glb,
    nodes: &[Node],
    body: usize,
    limbs: &Limbs,
    front: V3,
) -> Result<Vec<Leg>, String> {
    let mut out = Vec::new();
    for (pair, hind) in [
        ((&limbs.arms[..], &limbs.elbows[..]), false),
        ((&limbs.legs[..], &limbs.knees[..]), true),
    ] {
        let legs = rest_legs(glb, nodes, body, pair, front)?
            .ok_or("the legs of a four-legged figure need a shape of their own to measure")?;
        for mut l in legs {
            // Bends the way it is modelled, else as animals do: hocks back, fore knees forward.
            let v = sub(l.foot, l.hip);
            let off = l.knee.map_or(0.0, |k| {
                let w = sub(k, l.hip);
                let t = dot(w, v) / dot(v, v);
                dot(sub(w, scale(v, t)), front)
            });
            l.back = if off.abs() > 0.01 * l.length() {
                off < 0.0
            } else {
                hind
            };
            out.push(l);
        }
    }
    Ok(out)
}

/// Gives the walks, trots and gallops of four-legged figures their number of strides and, where
/// the script leaves it open, their length. `None` when there are none.
fn pace_beasts(
    glb: &Glb,
    nodes: &[Node],
    script: &Script,
    zup: bool,
) -> Result<Option<Script>, String> {
    let mut out: Option<Script> = None;
    for (i, m) in script.motions.iter().enumerate() {
        let Kind::Beast(b) = &m.kind else { continue };
        let BeastDoing::Go(pace, w) = &b.doing else {
            continue;
        };
        let at = |e: String| format!("line {}: {e}", m.line);
        if w.rise.is_some() && !is_climb(w, zup) {
            return Err(at("basamak/stairs needs a path that climbs".into()));
        }
        let body = find_node(nodes, &m.node).map_err(at)?;
        let end = m.end.or(script.duration);
        let span = end.map(|e| e - m.start);
        let one = if w.stride_set {
            w.stride
        } else {
            pace.seconds()
        };
        let strides = if !goes(w) {
            (span.unwrap_or(one) / one).round().clamp(1.0, 10_000.0)
        } else if let (true, Some(span)) = (w.stride_set, span) {
            (span / one).round().clamp(2.0, 10_000.0)
        } else {
            let legs = beast_legs(glb, nodes, body, &b.limbs, front_of(b.dir, zup)).map_err(at)?;
            let leg = legs.iter().map(Leg::length).sum::<f64>() / legs.len() as f64;
            let way = climb_curve(nodes, body, w, zup).map_err(at)?;
            pace.strides(way.total(), leg)
        };
        let mut b = b.clone();
        if let BeastDoing::Go(_, w) = &mut b.doing {
            w.cycles = strides as u32;
        }
        let mo = &mut out.get_or_insert_with(|| script.clone()).motions[i];
        mo.end = end.or(Some(m.start + strides * one));
        mo.kind = Kind::Beast(b);
    }
    Ok(out)
}

/// Gives moves that go step by step somewhere (`gerile 2`) their way, number of strides and,
/// where the script leaves it open, their length. `None` when there are none.
fn pace_steps(
    glb: &Glb,
    nodes: &[Node],
    script: &Script,
    zup: bool,
) -> Result<Option<Script>, String> {
    let mut out: Option<Script> = None;
    for (i, m) in script.motions.iter().enumerate() {
        let Kind::Act(a) = &m.kind else { continue };
        let action = &ACTIONS[a.action];
        // Staggers as far as suits the legs, if not told.
        let staggers = action.names[0] == "sendele" && !a.in_place;
        let Some(steps) = action.steps.filter(|_| a.distance.is_some() || staggers) else {
            continue;
        };
        let at = |e: String| format!("line {}: {e}", m.line);
        let body = find_node(nodes, &m.node).map_err(at)?;
        let front = front_of(a.dir, zup);
        let limbs = (&a.limbs.legs[..], &a.limbs.knees[..]);
        let legs = rest_legs(glb, nodes, body, limbs, front).map_err(at)?;
        let leg = match legs {
            Some(l) => l.iter().map(Leg::length).fold(0.0, f64::max),
            None => node_bounds(glb, nodes, body).map_or(1.0, |(lo, hi)| hi[1] - lo[1]),
        };
        // Script units; legs are measured in the frame of the body's parent.
        let unit = nodes[body]
            .parent
            .map_or(1.0, |p| len(m_dir(&rest_world(nodes, p), [0.0, 1.0, 0.0])));
        let distance = a.distance.unwrap_or(0.7 * leg * unit);
        let strides = (distance / (steps.stride * leg * unit) - 1e-6)
            .ceil()
            .max(1.0);
        if strides.is_nan() || strides > 1000.0 {
            return Err(at(format!(
                "{} {distance} would take {strides} strides with legs {:.3} long; is the figure that small?",
                a.verb,
                leg * unit
            )));
        }
        let up = [0.0, 1.0, 0.0];
        let way = match steps.way {
            Way::Ahead => front,
            Way::Back => scale(front, -1.0),
            Way::Side => scale(cross(front, up), if a.left { -1.0 } else { 1.0 }),
            Way::Up => up,
        };
        let way = if zup { [way[0], -way[2], way[1]] } else { way };
        let mut a = a.clone();
        a.distance = Some(distance);
        if !a.heads {
            a.to = Some(scale(way, distance));
        }
        a.strides = strides;
        let mo = &mut out.get_or_insert_with(|| script.clone()).motions[i];
        mo.end = m
            .end
            .or(script.duration)
            .or(Some(m.start + strides * action.seconds));
        mo.kind = Kind::Act(a);
    }
    Ok(out)
}

/// Turns a four-legged figure's walk or move into the body's motion plus one for each part.
fn expand_beast(
    nodes: &[Node],
    m: &Motion,
    b: &Beast,
    script: &Script,
    duration: f64,
    zup: bool,
) -> Result<Vec<Motion>, String> {
    let at = |e: String| format!("line {}: {e}", m.line);
    if len(front_of(b.dir, zup)) < 0.5 {
        return Err(at(
            "the figure's front (yön=) cannot point straight up".into()
        ));
    }
    let body = find_node(nodes, &m.node).map_err(at)?;
    for (part, _) in b.limbs.holders("") {
        if find_node(nodes, &part).map_err(at)? == body {
            return Err(at(format!(
                "'{part}' is the body itself; name its legs and head"
            )));
        }
    }
    let (seconds, loops) = match &b.doing {
        BeastDoing::Go(pace, _) => (pace.seconds(), false),
        BeastDoing::Act(a) => {
            let a = &beast::ACTIONS[a.action];
            (a.seconds, a.loops)
        }
    };
    let end = m.end.unwrap_or(if script.duration.is_some() {
        duration
    } else {
        m.start + seconds
    });
    let mut base = Motion {
        ease: Ease::Linear,
        pingpong: false,
        end: Some(end),
        ..m.clone()
    };
    if loops && m.repeat.is_none() && end > m.start {
        let n = ((end - m.start) / seconds).round().clamp(1.0, 10_000.0);
        base.end = Some(m.start + (end - m.start) / n);
        base.repeat = Some(Some(n as u32));
    }
    let mut out = vec![base.clone()];
    let l = &b.limbs;
    let pairs = [
        (&l.arms, Joint::Arm as fn(usize) -> Joint),
        (&l.elbows, Joint::Forearm),
        (&l.legs, Joint::Thigh),
        (&l.knees, Joint::Shin),
    ];
    let legs = pairs.iter().flat_map(|(names, joint)| {
        let part = |(k, n): (usize, &String)| (n.clone(), joint(k), Pivot::Top);
        names.iter().enumerate().map(part).collect::<Vec<_>>()
    });
    let ends = [
        (&l.neck, Joint::Neck),
        (&l.head, Joint::Head),
        (&l.tail, Joint::Tail),
    ];
    let ends = ends
        .iter()
        .filter_map(|(n, j)| n.as_ref().map(|n| (n.clone(), *j, Pivot::Auto)));
    for (node, joint, pivot) in legs.chain(ends) {
        out.push(Motion {
            node,
            kind: Kind::Limb(joint),
            pivot,
            chain: false,
            ..base.clone()
        });
    }
    Ok(out)
}

/// A four-legged figure measured at rest and ready to do its part.
fn beast_show(
    glb: &Glb,
    nodes: &[Node],
    body: usize,
    b: &Beast,
    (curve, pivot): (Option<Arc<Curve>>, V3),
    zup: bool,
) -> Result<beast::Beast, String> {
    let front = front_of(b.dir, zup);
    let l = &b.limbs;
    let legs = beast_legs(glb, nodes, body, l, front)?;
    let middle = |a: usize| scale(add(legs[a].hip, legs[a + 1].hip), 0.5);
    let frame = |i: usize| nodes[i].parent.map_or(M_ID, |p| rest_world(nodes, p));
    let inv = m_inverse(&frame(body)).unwrap_or(M_ID);
    let mut shape = Vec::new();
    let mut corners = |i: usize, j: Option<Joint>| {
        if let Some((lo, hi)) = node_bounds(glb, nodes, i) {
            let m = m_mul(&inv, &frame(i));
            for c in 0..8 {
                let p = [0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] });
                shape.push((j, m_point(&m, p)));
            }
        }
    };
    corners(body, None);
    for n in l.neck.iter().chain(&l.head) {
        corners(find_node(nodes, n)?, None);
    }
    for (names, joint) in [
        (&l.arms, Joint::Arm as fn(usize) -> Joint),
        (&l.elbows, Joint::Forearm),
        (&l.legs, Joint::Thigh),
        (&l.knees, Joint::Shin),
    ] {
        for (k, n) in names.iter().enumerate() {
            corners(find_node(nodes, n)?, Some(joint(k)));
        }
    }
    let leg = legs.iter().map(Leg::length).sum::<f64>() / legs.len() as f64;
    let build = Build {
        front,
        fore: middle(0),
        hind: middle(2),
        leg,
        floor: floor_of(glb, body)
            .unwrap_or(legs.iter().map(|l| l.foot[1]).fold(f64::INFINITY, f64::min)),
        has_neck: l.neck.is_some(),
        legs,
        shape,
    };
    let doing = match &b.doing {
        BeastDoing::Go(pace, w) => Doing::Going(Going::new(
            &build,
            *pace,
            // Round on the spot: a step for each eighth of a turn or so.
            match w.spin {
                0.0 => w.cycles,
                spin => w.cycles.max((spin.abs() / 45.0).ceil() as u32),
            },
            curve.map(|c| (c, pivot)),
            w.spin,
        )),
        BeastDoing::Act(a) => Doing::Act {
            action: a.action,
            height: a.height.unwrap_or(0.5 * leg),
            left: a.left,
        },
    };
    Ok(beast::Beast { build, doing })
}

/// Begins down low, so that whoever comes there crouched need not stand up first.
fn goes_low(seg: &Seg) -> bool {
    let Kind::Act(a) = &seg.kind else {
        return false;
    };
    let action = &ACTIONS[a.action];
    action.stays_low() || ["sinsi", "comelik", "comel"].contains(&action.names[0])
}

/// Measures the figures that play character moves and hands them to the body and its limbs.
fn add_performers(
    glb: &Glb,
    nodes: &[Node],
    tracks: &mut [(usize, Track)],
    warnings: &mut Vec<String>,
    zup: bool,
) -> Result<(), String> {
    let frame = |i: usize| nodes[i].parent.map_or(M_ID, |p| rest_world(nodes, p));
    let mut bodies: Vec<(usize, Arc<Seg>)> = Vec::new();
    for (body, tr) in tracks.iter_mut() {
        // What each of its moves is followed by, and what it has just done.
        let next: Vec<bool> = tr.moves.iter().skip(1).map(goes_low).collect();
        let many = tr.moves.len();
        let mut before: Option<Seg> = None;
        for (k, seg) in tr.moves.iter_mut().chain(&mut tr.over).enumerate() {
            if let Kind::Beast(b) = &seg.kind {
                let known = bodies.iter().find(|(_, b)| b.line == seg.line);
                let show = match known.and_then(|(_, b)| b.performer.clone()) {
                    Some(p) => p,
                    None => {
                        let way = (seg.curve.clone(), seg.pivot);
                        let show = beast_show(glb, nodes, *body, b, way, zup)
                            .map_err(|e| format!("line {}: {e}", seg.line))?;
                        let l = &b.limbs;
                        for (knees, what) in [
                            (&l.elbows, "ön-dizler=/front-knees="),
                            (&l.knees, "arka-dizler=/hind-knees="),
                        ] {
                            if knees.is_empty() {
                                warnings.push(format!(
                                    "line {}: stiff legs cannot be lifted cleanly; give the lower legs with {what}",
                                    seg.line
                                ));
                            }
                        }
                        if matches!(&show.doing, Doing::Going(g) if g.stretched) {
                            warnings.push(format!(
                                "line {}: the steps are too long for the legs; leave out adım=/stride= or make it shorter",
                                seg.line
                            ));
                        }
                        Arc::new(Show::Beast(show))
                    }
                };
                seg.performer = Some(show);
                bodies.push((*body, Arc::new(seg.clone())));
                continue;
            }
            let Kind::Act(a) = &seg.kind else { continue };
            let known = bodies.iter().find(|(_, b)| b.line == seg.line);
            let performer = match known.and_then(|(_, b)| b.performer.clone()) {
                Some(p) => p,
                None => {
                    let mut p = performer(glb, nodes, *body, a, zup)?;
                    p.span = seg.end - seg.start;
                    if k < many {
                        let crouches = matches!(ACTIONS[a.action].names[0], "sinsi");
                        p.stays_down = crouches && next.get(k) == Some(&true) && p.distance > 0.0;
                        let was = before.as_ref().filter(|b| rise::ends_low(b));
                        if let Some((b, Show::Person(o))) =
                            was.and_then(|b| Some((b, b.performer.as_deref()?)))
                        {
                            let u = (seg.start - b.start) / (b.end - b.start).max(1e-9);
                            p.begin_from(o, u.min(1.0));
                        }
                    }
                    Arc::new(Show::Person(p))
                }
            };
            if known.is_none()
                && matches!(&*performer, Show::Person(p) if p.legs.is_empty())
                && !a.limbs.legs.is_empty()
            {
                warnings.push(format!(
                    "line {}: the legs have no shape of their own to measure, so they stay still",
                    seg.line
                ));
            }
            if known.is_none() && a.limbs.knees.is_empty() && ACTIONS[a.action].needs_knees() {
                warnings.push(format!(
                    "line {}: {}/{} needs knees that bend; give the lower legs with dizler=/knees=",
                    seg.line, ACTIONS[a.action].names[0], ACTIONS[a.action].names[1]
                ));
            }
            seg.performer = Some(performer);
            bodies.push((*body, Arc::new(seg.clone())));
            if k < many {
                before = Some(seg.clone());
            }
        }
    }
    for (ni, tr) in tracks.iter_mut() {
        for seg in tr.rots.iter_mut().chain(&mut tr.over) {
            let Kind::Limb(j) = seg.kind else { continue };
            let Some((body, b)) = bodies
                .iter()
                .find(|(_, b)| b.line == seg.line && (b.start - seg.start).abs() < 1e-9)
            else {
                continue;
            };
            let legless =
                matches!(b.performer.as_deref(), Some(Show::Person(p)) if p.legs.is_empty());
            if legless && matches!(j, Joint::Thigh(_) | Joint::Shin(_)) {
                continue;
            }
            seg.frame = m_mul(&m_inverse(&frame(*ni)).unwrap_or(M_ID), &frame(*body));
            seg.body = Some(b.clone());
        }
    }
    Ok(())
}

/// The floor a skeleton stands on (its joints end at the ankles, above it).
fn floor_of(glb: &Glb, body: usize) -> Option<f64> {
    glb.json["nodes"][body]["extras"]["kimilti_floor"].as_f64()
}

/// Height of the seat a move sits on, in the scene's units: 0.45 if not told, or half a leg for a
/// figure far from human size.
fn seat_height(a: &Act, leg: f64) -> f64 {
    a.height.unwrap_or(if (0.6..1.5).contains(&leg) {
        0.45
    } else {
        0.5 * leg
    })
}

/// Measures the wall a move gets over (`aş duvar`, `çık duvar`) from where the figure stands when
/// it starts, and sends it there.
fn face_wall(
    glb: &Glb,
    nodes: &[Node],
    body: usize,
    seg: &mut Seg,
    (pace, hung): (Option<f64>, bool),
    zup: bool,
) -> Result<(), String> {
    let span = seg.end - seg.start;
    let Kind::Act(a) = &mut seg.kind else {
        return Ok(());
    };
    let action = &ACTIONS[a.action];
    let mut climbs = action.names[0] == "tirman" && a.object.is_some();
    if !action.walls && !action.covers && !climbs {
        return Ok(());
    }
    let name = a.object.as_deref().unwrap_or_default();
    let who = performer(glb, nodes, body, a, zup)?;
    if who.legs.is_empty() {
        return Err("it needs legs to get over something; name them with bacaklar=/legs=".into());
    }
    let i = find_node(nodes, name)?;
    // The scene as the figure sees it, standing where it was made.
    let home = nodes[body].parent.map_or(M_ID, |p| rest_world(nodes, p));
    let stands = match seg.turn {
        Some((r, c)) => about(c, &m_trs([0.0; 3], r, [1.0; 3])),
        None => M_ID,
    };
    let stands = m_mul(&home, &m_mul(&m_trs(seg.base, QI, [1.0; 3]), &stands));
    let seen = m_mul(&m_inverse(&stands).unwrap_or(M_ID), &rest_world(nodes, i));
    let shape = m_inverse(&local_matrix(&nodes[i])).and_then(|b| own_bounds(glb, nodes, i, &b));
    let (lo, hi) = shape.ok_or(format!("'{name}' has no shape to get over"))?;
    let (low, high) = box_through(&seen, (lo, hi));
    // Straight ahead from the hips, half way up it: where that goes in and comes out.
    let back = m_inverse(&seen).unwrap_or(M_ID);
    let from = m_point(&back, [who.hips[0], 0.5 * (low[1] + high[1]), who.hips[2]]);
    let way = m_dir(&back, who.front);
    let (mut near, mut far) = (f64::NEG_INFINITY, f64::INFINITY);
    for k in 0..3 {
        if way[k].abs() < 1e-12 {
            if from[k] < lo[k] || from[k] > hi[k] {
                far = f64::NEG_INFINITY;
            }
            continue;
        }
        let (p, q) = ((lo[k] - from[k]) / way[k], (hi[k] - from[k]) / way[k]);
        (near, far) = (near.max(p.min(q)), far.min(p.max(q)));
    }
    if far <= near || far < 0.0 {
        return Err(format!(
            "'{name}' is not in front of the figure where it starts"
        ));
    }
    let (near, far) = (near / who.leg, far / who.leg);
    let unit = who.leg * len(m_dir(&home, [0.0, 1.0, 0.0]));
    if action.covers {
        // How far it goes to either side, as the figure sees it.
        let aside = (0..8).map(|c| {
            let p = [0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] });
            dot(sub(m_point(&seen, p), who.hips), who.side()) / who.leg
        });
        let ends = aside.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
        let c = crate::act::Cover::new(near, (high[1] - who.floor) / who.leg, ends);
        let does = match action.names[0] {
            "gozetle" => (true, false),
            "siperden-ates" => (true, true),
            _ => (false, false),
        };
        let c = who.take_cover(c, does, a.past, unit);
        a.cover = Some(c.map_err(|e| format!("'{name}': {e}"))?);
        return Ok(());
    }
    // Down a pole rather than off a wall.
    let thin = |k: usize| high[k] - low[k] < 0.35 * who.leg;
    let down = action.names[0] == "in" && thin(0) && thin(2);
    if down {
        climbs = true;
        a.action = crate::act::find("tirman").expect("in the table");
        let fall = [0.0, -seg.base[1].max(0.0), 0.0];
        if fall[1] > -0.05 * who.leg {
            return Err(format!(
                "the figure is not up '{name}'; have it climb first: tırman {name} 2"
            ));
        }
        a.to = Some(fall);
        a.distance = Some(len(fall));
        seg.curve = Some(Arc::new(Curve::new(&Path {
            points: vec![[0.0; 3], fall],
            closed: false,
            face: None,
        })));
    }
    if climbs {
        // The middle of it, as high as the chest.
        let mid = scale(add(low, high), 0.5);
        let d = sub(mid, who.hips);
        let pole = crate::wall::Pole {
            ahead: dot(d, who.front) / who.leg,
            aside: dot(d, who.side()) / who.leg,
            held: hung,
            down,
        };
        if !(0.15..=0.75).contains(&pole.ahead) {
            return Err(format!(
                "'{name}' is {:.2} in front of the figure; stand about {:.2} away",
                pole.ahead * unit,
                0.35 * unit
            ));
        }
        let goes = a.distance.map_or(0.0, |d| d / unit);
        let needs = goes + 1.9;
        let top = (high[1] - who.floor) / who.leg;
        if top < needs && !down {
            return Err(format!(
                "'{name}' is {:.2} high; to go up {:.2} the figure needs {:.2} of it",
                top * unit,
                goes * unit,
                needs * unit
            ));
        }
        a.pole = Some(pole);
        return Ok(());
    }
    let side = a.distance.unwrap_or(0.0) / unit * if a.left { -1.0 } else { 1.0 };
    use crate::wall::Hang;
    let hang = match action.names[0] {
        "asil" => Some(Hang::Jump),
        "asili" => Some(Hang::Stay),
        "asili-yanla" => Some(Hang::Along(side)),
        "in" => Some(Hang::Drop),
        _ => None,
    };
    let hung = hung || a.hung || hang.is_some_and(|h| h != Hang::Jump);
    let onto = action.names[0] == "cik";
    // Coming at a run with room for it, it does not stop; it lands as far on as it runs.
    let run = (a.running || pace.is_some() && near >= 0.8) && !onto && hang.is_none();
    let lands = match pace {
        Some(v) => v.abs() * span / who.leg,
        None => near + far,
    };
    let hands = |arm: &crate::act::Arm| {
        let joint = arm.elbow.unwrap_or(arm.hand);
        let long = len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint));
        arm.shoulder[1] + long - who.floor
    };
    let reach = who.arms.iter().map(hands).fold(f64::MAX, f64::min);
    let wall = crate::wall::Wall {
        near,
        far,
        top: (high[1] - who.floor) / who.leg,
        onto,
        run: run.then(|| lands.clamp(far + 0.7, far + 2.4)),
        // Without arms it gets no higher than a hop.
        reach: if who.arms.is_empty() {
            1.25
        } else {
            reach / who.leg
        },
        hang,
        hung,
        ground: if seg.chain {
            -seg.base[1] / who.leg
        } else {
            0.0
        },
    };
    wall.check(unit).map_err(|e| format!("'{name}': {e}"))?;
    let (x, y) = wall.end();
    let to = scale(add(scale(who.front, x), [0.0, y, 0.0]), who.leg);
    let to = match hang {
        Some(Hang::Along(d)) => add(to, scale(who.side(), d * who.leg)),
        _ => to,
    };
    a.wall = Some(wall);
    a.to = Some(to);
    // As the figure faces, without turning.
    a.distance = Some(len(to));
    seg.curve = Some(Arc::new(Curve::new(&Path {
        points: vec![[0.0; 3], to],
        closed: false,
        face: None,
    })));
    Ok(())
}

/// A figure measured at rest, in the frame of its body's parent.
fn performer(
    glb: &Glb,
    nodes: &[Node],
    body: usize,
    a: &Act,
    zup: bool,
) -> Result<Performer, String> {
    let front = front_of(a.dir, zup);
    let side = cross(front, [0.0, 1.0, 0.0]);
    let frame = |i: usize| nodes[i].parent.map_or(M_ID, |p| rest_world(nodes, p));
    let inv = m_inverse(&frame(body)).unwrap_or(M_ID);
    // A part's box in this frame (its parents at rest), and the middle of its top.
    let part = |i: usize| node_bounds(glb, nodes, i).map(|b| (m_mul(&inv, &frame(i)), b));
    let top = |i: usize| match (given(glb, i, "kimilti_ends"), part(i)) {
        (Some((joint, _)), _) => joint,
        (_, Some((m, (lo, hi)))) => {
            m_point(&m, [0.5 * (lo[0] + hi[0]), hi[1], 0.5 * (lo[2] + hi[2])])
        }
        _ => m_point(&m_mul(&inv, &frame(i)), nodes[i].t),
    };
    let Limbs {
        legs,
        knees,
        arms,
        elbows,
        head,
        ..
    } = &a.limbs;
    let rest = rest_legs(glb, nodes, body, (legs, knees), front)?.unwrap_or_default();
    let (lo, hi) = part(body).map_or(([0.0; 3], [0.0; 3]), |(m, b)| box_through(&m, b));
    let middle = scale(add(lo, hi), 0.5);
    let hips = if rest.is_empty() {
        [middle[0], lo[1], middle[2]]
    } else {
        scale(
            rest.iter().fold([0.0; 3], |s, l| add(s, l.hip)),
            1.0 / rest.len() as f64,
        )
    };
    let mut measured = Vec::new();
    for (k, n) in arms.iter().enumerate() {
        let i = find_node(nodes, n)?;
        let shoulder = top(i);
        let across = dot(sub(shoulder, middle), side);
        let lower = elbows.get(k).map(|e| find_node(nodes, e)).transpose()?;
        let last = lower.unwrap_or(i);
        let hand = match (given(glb, last, "kimilti_ends"), part(last)) {
            (Some((_, end)), _) => end,
            (_, Some((m, (lo, hi)))) => {
                m_point(&m, [0.5 * (lo[0] + hi[0]), lo[1], 0.5 * (lo[2] + hi[2])])
            }
            _ => add(shoulder, [0.0, -1.0, 0.0]),
        };
        measured.push(Arm {
            shoulder,
            elbow: lower.map(top),
            hand,
            out: if across.abs() > 1e-9 {
                across.signum()
            } else {
                [-1.0, 1.0][k.min(1)]
            },
        });
    }
    let mut shape = Vec::new();
    let mut corners = |i: usize, j: Option<Joint>| {
        if let Some((m, (lo, hi))) = part(i) {
            for c in 0..8 {
                let p = [0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] });
                shape.push((j, m_point(&m, p)));
            }
        }
    };
    corners(body, None);
    for (names, joint) in [
        (arms, Joint::Arm as fn(usize) -> Joint),
        (elbows, Joint::Forearm),
        (legs, Joint::Thigh),
        (knees, Joint::Shin),
    ] {
        for (k, n) in names.iter().enumerate() {
            if rest.is_empty() && matches!(joint(k), Joint::Thigh(_) | Joint::Shin(_)) {
                continue;
            }
            corners(find_node(nodes, n)?, Some(joint(k)));
        }
    }
    if let Some(h) = head {
        corners(find_node(nodes, h)?, Some(Joint::Head));
    }
    let leg = if rest.is_empty() {
        (hi[1] - lo[1]).max(1e-6)
    } else {
        rest.iter().map(Leg::length).fold(0.0, f64::max)
    };
    if let (true, Some(h), Some(l)) = (ACTIONS[a.action].sits, a.height, rest.first()) {
        let most = (l.hip[1] - l.foot[1]) * len(m_dir(&frame(body), [0.0, 1.0, 0.0]));
        if h > most {
            return Err(format!(
                "yükseklik/height={h} is higher than the figure's hips ({most:.2}); it cannot sit there"
            ));
        }
    }
    let floor = floor_of(glb, body).unwrap_or(rest.iter().map(|l| l.foot[1]).fold(lo[1], f64::min));
    let mut who = Performer {
        low: 1.0,
        action: a.action,
        left: a.left,
        front,
        floor,
        legs: rest,
        arms: measured,
        hips,
        leg,
        height: a.height.unwrap_or(0.5 * leg),
        shape,
        seat: if ACTIONS[a.action].sits {
            let unit = len(m_dir(&frame(body), [0.0, 1.0, 0.0])).max(1e-12);
            seat_height(a, leg * unit) / unit
        } else {
            0.0
        },
        wall: None,
        from: None,
        stays_down: false,
        cover: None,
        pole: None,
        aside: None,
        kick: (1.0, 1.0),
        lunge: 1.0,
        much: a.much,
        twist: a.window.unwrap_or(0.0),
        keeps: None,
        raise: 0.0,
        ride: None,
        span: ACTIONS[a.action].seconds,
        strides: a.strides,
        times: a.times,
        distance: if a.distance.is_some() {
            a.to.map_or(0.0, len)
        } else {
            0.0
        },
    };
    if let Some(w) = a.wall {
        who.distance = w.aside().abs() * who.leg;
    }
    who.pole = a.pole;
    who.cover = a.cover.map(Box::new);
    who.wall = a.wall.map(|w| (w, who.leaves_wall(&w)));
    hold::bend(glb, nodes, a, &frame(body), &mut who)?;
    Ok(who)
}

/// Turns a `yürü` line into the body's walk plus a swing for each leg and arm (script coordinates).
fn expand_walk(
    glb: &Glb,
    nodes: &[Node],
    m: &Motion,
    w: &Walk,
    script: &Script,
    duration: f64,
    zup: bool,
) -> Result<Vec<Motion>, String> {
    let at = |e: String| format!("line {}: {e}", m.line);
    let end = m.end.unwrap_or(if script.duration.is_some() {
        duration
    } else {
        m.start + w.stride
    });
    let span = end - m.start;
    if span <= 0.0 {
        return Err(at(format!(
            "yürü/walk starts at {}s, after the animation ends",
            m.start
        )));
    }
    let cycles = match w.spin {
        // Round on the spot (`dön`): a step for each eighth of a turn, two to a cycle.
        0.0 => (span / w.stride).round().clamp(1.0, 100_000.0),
        spin => (spin.abs() / 90.0).ceil().max(1.0),
    };
    let stride = span / cycles;
    let up = if zup {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    // Legs swing across the figure's own front (yön=, default +X); a travelling body turns
    // that front to face where it goes.
    let dir = w.dir.unwrap_or([1.0, 0.0, 0.0]);
    let flat = sub(dir, scale(up, dot(dir, up)));
    if len(flat) < 1e-9 {
        return Err(at("yürü/walk cannot head straight up or down; give yön=(1,0,0) or a distance along the ground".into()));
    }
    // Turning about (forward × up) by a positive angle swings a foot forward.
    let side = norm(cross(norm(flat), up));
    let body = find_node(nodes, &m.node).map_err(at)?;
    if !w.knees.is_empty() && w.legs.is_empty() || !w.elbows.is_empty() && w.arms.is_empty() {
        return Err(at(
            "dizler/knees need bacaklar=, and dirsekler/elbows need kollar=".into(),
        ));
    }
    for part in w
        .legs
        .iter()
        .chain(&w.arms)
        .chain(&w.knees)
        .chain(&w.elbows)
    {
        let i = find_node(nodes, part).map_err(at)?;
        if i == body {
            return Err(at(format!(
                "'{part}' is the walking body itself; name its legs and arms"
            )));
        }
    }
    let bob = match w.bob {
        Some(b) => b,
        // A run lifts the body into the air between steps by a tenth of the leg.
        None if w.run => leg_length(glb, nodes, w) * 0.1,
        // Just enough dip that a fully swung leg still reaches the ground.
        None => leg_length(glb, nodes, w) * (1.0 - w.angle.to_radians().cos()),
    };
    let mut out = vec![Motion {
        kind: Kind::Walk(Box::new(Walk {
            // Stepping on the spot it does not dip as a stride does.
            sink: scale(
                up,
                if w.spin != 0.0 {
                    0.0
                } else if w.run {
                    bob
                } else {
                    -bob
                },
            ),
            cycles: cycles as u32,
            ..w.clone()
        })),
        end: Some(end),
        ease: Ease::Linear,
        repeat: None,
        pingpong: false,
        ..m.clone()
    }];
    let swing = |node: &str, angle: f64| Motion {
        line: m.line,
        node: node.to_string(),
        kind: Kind::Rotate(side, 0.0, angle),
        start: m.start,
        end: Some(m.start + stride),
        ease: Ease::Wave,
        pivot: Pivot::Top,
        repeat: Some(Some(cycles as u32)),
        pingpong: false,
        chain: false,
        on_hits: false,
        energy: false,
    };
    if w.spin != 0.0 {
        // The feet, to turn round on whichever one stands.
        let feet: Vec<V3> = w
            .knees
            .iter()
            .chain(&w.legs)
            .take(2)
            .filter_map(|n| {
                let i = find_node(nodes, n).ok()?;
                let (lo, hi) = node_bounds(glb, nodes, i)?;
                let up = nodes[i].parent.map_or(M_ID, |p| rest_world(nodes, p));
                let home = nodes[body].parent.map_or(M_ID, |p| rest_world(nodes, p));
                let at = m_point(&up, scale(add(lo, hi), 0.5));
                Some(m_point(&m_inverse(&home).unwrap_or(M_ID), at))
            })
            .collect();
        if let Kind::Walk(walk) = &mut out[0].kind {
            if feet.len() == 2 && !w.knees.is_empty() {
                walk.feet = feet;
            }
        }
        // Stepping round on the spot: each foot comes up in turn, thigh forward and knee bent,
        // and down again where it was; the arms hang.
        for (names, angle) in [(&w.legs, 30.0), (&w.knees, -60.0)] {
            for (k, node) in names.iter().enumerate() {
                out.push(Motion {
                    line: m.line,
                    node: node.clone(),
                    kind: Kind::Bend(Bend {
                        axis: side,
                        angle,
                        cycles: cycles as u32,
                        phase: if k == 0 { 0.0 } else { 0.5 },
                        elbow: false,
                        round: false,
                        hip: None,
                    }),
                    start: m.start,
                    end: Some(end),
                    ease: Ease::Linear,
                    pivot: Pivot::Top,
                    repeat: None,
                    pingpong: false,
                    chain: false,
                    on_hits: false,
                    energy: false,
                });
            }
        }
        return Ok(out);
    }
    let arm = w.arm_angle.unwrap_or(w.angle);
    // Over uneven ground the legs reach for their footholds instead of just swinging.
    let reach = is_climb(w, zup)
        && rest_legs(glb, nodes, body, (&w.legs, &w.knees), walk_front(w, zup))?.is_some();
    if reach {
        for (lower, names) in [(false, &w.legs), (true, &w.knees)] {
            for (leg, node) in names.iter().enumerate() {
                out.push(Motion {
                    node: node.clone(),
                    kind: Kind::Step(Step {
                        axis: side,
                        leg,
                        lower,
                    }),
                    end: Some(end),
                    pivot: Pivot::Top,
                    chain: false,
                    ..out[0].clone()
                });
            }
        }
    }
    let whole = m.start < 1e-9 && end > duration - 1e-9;
    let round = script.looped && whole && !goes(w);
    let mut hips = Vec::new();
    for (k, leg) in w.legs.iter().enumerate().filter(|_| !reach) {
        if round && !w.run && w.knees.len() == w.legs.len() && w.angle > 0.0 {
            hips.push((leg, k));
            continue;
        }
        out.push(swing(leg, if k == 0 { w.angle } else { -w.angle }));
    }
    for (k, a) in w.arms.iter().enumerate() {
        out.push(swing(a, if k == 0 { -arm } else { arm }));
    }
    // Knees fold the foot back (against a forward swing); elbows lift the forearm forward.
    let bend = |node: &str, k: usize, elbow: bool| Motion {
        line: m.line,
        node: node.to_string(),
        kind: Kind::Bend(Bend {
            axis: side,
            angle: if elbow { w.elbow_angle } else { -w.knee_angle },
            cycles: cycles as u32,
            phase: if k == 0 { 0.0 } else { 0.5 },
            elbow,
            round,
            hip: None,
        }),
        start: m.start,
        end: Some(end),
        ease: Ease::Linear,
        pivot: Pivot::Top,
        repeat: None,
        pingpong: false,
        chain: false,
        on_hits: false,
        energy: false,
    };
    for (leg, k) in hips {
        let mut hip = bend(leg, k, false);
        if let Kind::Bend(b) = &mut hip.kind {
            b.hip = Some(w.angle);
        }
        out.push(hip);
    }
    for (k, n) in w.knees.iter().enumerate().filter(|_| !reach) {
        out.push(bend(n, k, false));
    }
    for (k, n) in w.elbows.iter().enumerate() {
        out.push(bend(n, k, true));
    }
    Ok(out)
}

/// Segment in effect at `t` and how far along it is (0..1, eased).
/// How long a move cut short by the next takes to fade into it.
const TAKEOVER: f64 = 0.3;

/// The move that the one playing at `t` cut short, how far it had got, and how much of the new
/// one shows yet, while they fade.
fn cut_short(segs: &[Seg], t: f64) -> Option<(&Seg, f64, f64)> {
    let i = segs.iter().rposition(|s| s.start <= t)?;
    let (prev, next) = (segs.get(i.checked_sub(1)?)?, &segs[i]);
    if next.start >= prev.end - 1e-9 || t >= next.start + TAKEOVER {
        return None;
    }
    let u = ((t - prev.start) / (prev.end - prev.start)).clamp(0.0, 1.0);
    let x = (t - next.start) / TAKEOVER;
    Some((prev, prev.ease.apply(u), x * x * (3.0 - 2.0 * x)))
}

pub(in crate::anim) fn active(segs: &[Seg], t: f64) -> Option<(&Seg, f64)> {
    let first = segs.first()?;
    if t < first.start {
        return Some((first, 0.0));
    }
    let s = segs.iter().rev().find(|s| s.start <= t)?;
    let u = ((t - s.start) / (s.end - s.start)).clamp(0.0, 1.0);
    Some((s, s.ease.apply(u)))
}

impl Plan {
    /// What the clip's figure does, if it has one: its front, how fast its feet go over the ground
    /// when it steps on the spot, how long a step takes, and how high it sits.
    fn figure_info(
        &self,
        glb: &Glb,
        script: &Script,
        zup: bool,
    ) -> Result<Option<Vec<(&'static str, serde_json::Value)>>, String> {
        let figure = |m: &&Motion| match &m.kind {
            Kind::Act(a) => !a.over && !a.held && !ACTIONS[a.action].rides(),
            Kind::Walk(w) => !w.legs.is_empty() || w.dir.is_some(),
            Kind::Beast(_) => true,
            _ => false,
        };
        let Some(m) = script.motions.iter().find(figure) else {
            return Ok(None);
        };
        let body = find_node(&self.nodes, &m.node)?;
        let frame = self.nodes[body]
            .parent
            .map_or(M_ID, |p| rest_world(&self.nodes, p));
        let front = match &m.kind {
            Kind::Act(a) => front_of(a.dir, zup),
            Kind::Walk(w) => front_of(w.dir, zup),
            Kind::Beast(b) => front_of(b.dir, zup),
            _ => return Ok(None),
        };
        let ahead = norm(m_dir(&frame, front));
        let mut out = vec![("front", json!(ahead.map(short)))];
        // One stride as it is played, after fitting a whole number of them into the clip.
        let played = self.tracks.iter().find(|(i, _)| *i == body);
        let Some(seg) =
            played.and_then(|(_, t)| t.moves.iter().find(|s| s.start >= m.start - 1e-9))
        else {
            return Ok(Some(out));
        };
        let span = seg.end - seg.start;
        let (stride, steps, legs, still) = match &seg.kind {
            Kind::Walk(w) => (
                span / f64::from(w.cycles.max(1)),
                true,
                [(&w.legs, &w.knees), (&w.arms, &w.elbows)],
                w.path.is_none() && len(w.to) < 1e-9,
            ),
            Kind::Act(a) => (
                span / a.strides.max(1.0),
                ACTIONS[a.action].steps.is_some(),
                [
                    (&a.limbs.legs, &a.limbs.knees),
                    (&a.limbs.arms, &a.limbs.elbows),
                ],
                a.distance.is_none() || a.wall.is_some_and(|w| w.aside() == 0.0),
            ),
            Kind::Beast(b) => match &b.doing {
                BeastDoing::Go(_, w) => (
                    span / f64::from(w.cycles.max(1)),
                    true,
                    [
                        (&b.limbs.legs, &b.limbs.knees),
                        (&b.limbs.arms, &b.limbs.elbows),
                    ],
                    !goes(w),
                ),
                BeastDoing::Act(_) => return Ok(Some(out)),
            },
            _ => return Ok(Some(out)),
        };
        if let Kind::Act(a) = &seg.kind {
            let action = &ACTIONS[a.action];
            if action.sits {
                let unit = len(m_dir(&frame, [0.0, 1.0, 0.0]));
                let leg = match &seg.performer.as_deref() {
                    Some(Show::Person(p)) => p.leg * unit,
                    _ => 1.0,
                };
                out.push(("seat", json!(short(seat_height(a, leg)))));
            }
            if let (Some(s), true, Some(Show::Person(p))) =
                (action.steps, still, seg.performer.as_deref())
            {
                // These keep time with the ground as they are made.
                let unit = len(m_dir(&frame, front));
                out.push(("speed", json!(short(s.stride * p.leg * unit / stride))));
            }
        } else if still {
            let two = if matches!(seg.kind, Kind::Beast(_)) {
                2
            } else {
                1
            };
            let unit = len(m_dir(&frame, [0.0, 1.0, 0.0]));
            let mut feet: Vec<Foot> = Vec::new();
            for pair in &legs[..two] {
                let Some(rest) = rest_legs(glb, &self.nodes, body, (pair.0, pair.1), front)? else {
                    continue;
                };
                for (k, l) in rest.iter().enumerate() {
                    let name = pair.1.get(k).or(pair.0.get(k)).expect("measured by name");
                    let i = find_node(&self.nodes, name)?;
                    let back = m_inverse(&rest_world(&self.nodes, i)).unwrap_or(M_ID);
                    let sole = m_point(&frame, l.foot);
                    feet.push((i, m_point(&back, sole), sole[1], l.length() * unit));
                }
            }
            out.push((
                "speed",
                json!(short(self.ground_speed(&feet, ahead, seg.start, stride))),
            ));
        }
        if steps {
            out.push(("step", json!(short(0.5 * stride))));
        }
        Ok(Some(out))
    }

    /// How fast the feet of a figure stepping on the spot go back over the ground while they are
    /// on it, over one stride: a body moved that fast leaves each foot, step for step, where it
    /// came down. Each foot is its node, the sole in it, where that rests on the ground, and the
    /// length of its leg.
    fn ground_speed(&self, feet: &[Foot], ahead: V3, start: f64, stride: f64) -> f64 {
        const N: usize = 480;
        let at = |i: usize| -> Vec<V3> {
            let world = self.world_at(start + stride * i as f64 / N as f64);
            feet.iter().map(|f| m_point(&world[f.0], f.1)).collect()
        };
        let places: Vec<Vec<V3>> = (0..=N).map(at).collect();
        let (mut way, mut time) = (0.0, 0.0);
        for w in places.windows(2) {
            for (k, f) in feet.iter().enumerate() {
                // A foot swinging ahead may brush the ground; it does not carry the body.
                let down = w.iter().all(|p| p[k][1] < f.2 + 0.025 * f.3);
                let back = -dot(sub(w[1][k], w[0][k]), ahead);
                if down && back > 0.0 {
                    way += back;
                    time += stride / N as f64;
                }
            }
        }
        if time > 0.0 {
            way / time
        } else {
            0.0
        }
    }

    /// Local transform of node `ni` at time `t` (rest transform for unanimated nodes).
    pub fn local_at(&self, ni: usize, t: f64) -> (V3, Q, V3) {
        let at = self.moved_at(ni, t);
        let at = match self.faces.of(ni) {
            Some(f) => self.faces.local(f, t, at),
            None => at,
        };
        let Some((pivot, q)) = self.loose.turn(ni, t) else {
            return at;
        };
        let rest = m_inverse(&local_matrix(&self.nodes[ni])).unwrap_or(M_ID);
        let now = m_trs(at.0, at.1, at.2);
        let pivot = m_point(&m_mul(&now, &rest), pivot);
        m_decompose(&m_mul(&about(pivot, &m_trs([0.0; 3], q, [1.0; 3])), &now))
    }

    /// The same without what its face and fingers do.
    fn moved_at(&self, ni: usize, t: f64) -> (V3, Q, V3) {
        let n = &self.nodes[ni];
        if let Some(at) = self.borrowed_at(ni, t) {
            return at;
        }
        if let Some(l) = self.links.iter().find(|l| l.bone == ni) {
            return self.linked(l, t);
        }
        if let Some(at) = self.spun(ni, t) {
            return at;
        }
        if let Some(at) = self.hitched(ni, t) {
            return at;
        }
        if let Some(at) = self.barrow_at(ni, t) {
            return at;
        }
        if let Some(m) = self.held_at(ni, t) {
            let up = n.parent.map(|p| self.world_of(p, t));
            let back = up.and_then(|m| m_inverse(&m)).unwrap_or(M_ID);
            return m_decompose(&m_mul(&back, &m));
        }
        let own = self.tracks.iter().find(|(i, _)| *i == ni);
        let still = Track::default();
        let tr = match own {
            Some((_, tr)) => tr,
            None if self.holds.is_empty() => return (n.t, n.r, n.s),
            None => &still,
        };
        let move_of = |seg: &Seg, u: f64| -> (M4, bool) {
            let mut a = seg.matrix(u, t);
            if let Some((r, p)) = seg.turn.filter(|_| seg.performer.is_none()) {
                a = m_mul(&a, &about(p, &m_trs([0.0; 3], r, [1.0; 3])));
            }
            a = m_mul(&m_trs(seg.base, QI, [1.0; 3]), &a);
            let ride = self
                .rides
                .iter()
                .find(|r| r.body == ni && r.line == seg.line);
            if let (Some(r), Some(p)) = (ride, &seg.performer) {
                return (self.ridden(r, p, u, t), true);
            }
            (a, false)
        };
        let mut a = M_ID;
        if let Some((seg, u)) = active(&tr.moves, t) {
            let (m, rides) = move_of(seg, u);
            a = m;
            // A move cut short by the next one fades into it instead of snapping.
            if let Some((prev, u0, w)) = cut_short(&tr.moves, t).filter(|_| !rides) {
                let (m0, rode) = move_of(prev, u0);
                if !rode {
                    let ((p0, q0, s0), (p1, q1, s1)) = (m_decompose(&m0), m_decompose(&a));
                    a = m_trs(lerp(p0, p1, w), q_lerp(q0, q1, w), lerp(s0, s1, w));
                }
            }
        }
        // A move of the upper body played over the rest, while it lasts.
        let over = active(&tr.over, t).filter(|(s, _)| s.start <= t && t <= s.end);
        if let Some((p, u)) = over.and_then(|(s, u)| s.performer.as_ref().map(|p| (p, u))) {
            a = m_mul(&a, &p.upper(u));
        }
        if let Some((seg, _)) = active(&tr.rots, t).filter(|(s, _)| s.aim.is_some()) {
            // Aiming replaces the node's rotation: place it, then turn its front to the target.
            let aim = seg.aim.as_ref().expect("filtered");
            let m = m_mul(&a, &local_matrix(n));
            let (pos, _, _) = m_decompose(&m);
            let target = match aim.target {
                AimTarget::Point(p) => p,
                AimTarget::Node(ti, off) => add(self.moved_origin(ti, t), off),
            };
            let r = face_rotation(aim.front, sub(target, pos)).unwrap_or(n.r);
            return (pos, r, n.s);
        }
        let turn_of = |seg: &Seg, u: f64| -> Option<(Q, V3)> {
            let turn = match &seg.kind {
                Kind::Rotate(ax, x, y) => Some((*ax, x + (y - x) * u)),
                Kind::Bend(b) => Some((b.axis, b.at(u))),
                Kind::Step(s) => seg.body.as_ref().and_then(|b| {
                    let (hip, knee) = b.gait.as_ref()?.angles(s.leg, u, &b.matrix(u, t));
                    Some((s.axis, if s.lower { knee } else { hip }))
                }),
                _ => None,
            };
            let q = seg
                .limb_turn(u)
                .or(turn.map(|(ax, deg)| q_axis_angle(ax, deg)))?;
            Some((q, seg.pivot))
        };
        let mut turning = active(&tr.rots, t).and_then(|(seg, u)| turn_of(seg, u));
        // A move cut short by the next one fades into it instead of snapping.
        if let Some((prev, u, w)) = cut_short(&tr.rots, t) {
            if let (Some((q0, _)), Some((q1, p))) = (turn_of(prev, u), turning) {
                turning = Some((q_lerp(q0, q1, w), p));
            }
        }
        if let Some((seg, u, b)) = over.and_then(|(s, u)| s.body.as_ref().map(|b| (s, u, b))) {
            if matches!(seg.kind, Kind::Limb(Joint::Thigh(_))) {
                // The legs go on as if the body had not leaned.
                if let (Some(p), Some(back)) = (&b.performer, m_inverse(&seg.frame)) {
                    let lean = m_inverse(&p.upper(u)).unwrap_or(M_ID);
                    a = m_mul(&a, &m_mul(&seg.frame, &m_mul(&lean, &back)));
                }
            } else if let (Some(_), Some(Show::Person(p))) = (
                match seg.kind {
                    Kind::Limb(Joint::Arm(k) | Joint::Forearm(k)) => Some(k),
                    _ => None,
                }
                .filter(|k| matches!(b.performer.as_deref(), Some(Show::Person(p)) if p.keeps == Some(*k))),
                b.performer.as_deref(),
            ) {
                // Left where it was: the upper arm against the body's turn.
                if matches!(seg.kind, Kind::Limb(Joint::Arm(_))) {
                    let (under, pivot) = turning.unwrap_or((QI, seg.pivot));
                    let back = p.upper_turn(u);
                    let back = [-back[0], -back[1], -back[2], back[3]];
                    turning = Some((q_mul(back, under), pivot));
                }
            } else if let Some(q) = seg.limb_turn(u) {
                let under = turning.map_or(QI, |(q, _)| q);
                turning = Some((
                    q_lerp(under, q, b.performer.as_ref().map_or(1.0, |p| p.hold(u))),
                    seg.pivot,
                ));
            }
        }
        if let Some((w, q, pivot)) = self.held_turn(ni, t) {
            let under = turning.map_or(QI, |(q, _)| q);
            turning = Some((q_lerp(under, q, w), pivot));
        }
        if let Some((q, pivot)) = turning {
            let r = m_trs([0.0; 3], q, [1.0; 3]);
            a = m_mul(&a, &about(pivot, &r));
        }
        if let Some((seg, u)) = active(&tr.scales, t) {
            if let Kind::Scale(p, q) = seg.kind {
                let s = m_trs([0.0; 3], QI, lerp(p, q, u));
                a = m_mul(&a, &about(seg.pivot, &s));
            }
        }
        m_decompose(&m_mul(&a, &local_matrix(n)))
    }

    /// Where node `ni`'s origin is at `t` from its moves and paths alone (no turning), so aiming
    /// at a node never recurses into another node's aim.
    fn moved_origin(&self, ni: usize, t: f64) -> V3 {
        let n = &self.nodes[ni];
        let Some((_, tr)) = self.tracks.iter().find(|(i, _)| *i == ni) else {
            return n.t;
        };
        match active(&tr.moves, t) {
            Some((seg, u)) => add(
                seg.base,
                match (&seg.kind, &seg.curve) {
                    (Kind::Move(p, q), _) => add(n.t, lerp(*p, *q, u)),
                    (Kind::Shake(a), _) => add(n.t, shake(*a, t - seg.start, seg.end - seg.start)),
                    (Kind::Walk(w), Some(c)) => {
                        add(add(n.t, c.at(seg.travel(u)).0), seg.walk_shift(w, u))
                    }
                    (Kind::Walk(w), None) => add(n.t, walk_offset(w, u)),
                    (Kind::Path(_), Some(c)) => add(n.t, c.at(u).0),
                    (Kind::Act(_) | Kind::Beast(_), _) => add(n.t, seg.act_travel(u)),
                    _ => n.t,
                },
            ),
            None => n.t,
        }
    }

    /// Lets bones follow the stand-in they belong to.
    pub(crate) fn follow(&mut self, links: Vec<Link>) {
        // Only where the stand-in does something in this clip.
        let moves = |body: usize| {
            self.tracks
                .iter()
                .any(|(i, _)| *i == body || self.nodes[*i].parent == Some(body))
        };
        self.links = links.into_iter().filter(|l| moves(l.body)).collect();
    }

    /// Where node `i` is in the scene at time `t`.
    fn world_of(&self, i: usize, t: f64) -> M4 {
        let (p, r, s) = self.local_at(i, t);
        let m = m_trs(p, r, s);
        match self.nodes[i].parent {
            Some(up) => m_mul(&self.world_of(up, t), &m),
            None => m,
        }
    }

    /// A bone following its stand-in part.
    fn linked(&self, l: &Link, t: f64) -> (V3, Q, V3) {
        let n = &self.nodes[l.bone];
        let walking = self.tracks.iter().find(|(i, _)| *i == l.body);
        let facing = walking
            .and_then(|(_, tr)| active(&tr.moves, t))
            .and_then(|(s, u)| s.own_facing(u).or(s.turn.map(|f| f.0)))
            .unwrap_or(QI);
        let raised = walking
            .and_then(|(_, tr)| active(&tr.moves, t))
            .and_then(|(s, u)| {
                let Follow::Foot { leg, .. } = l.follow else {
                    return None;
                };
                match (&s.gait, s.performer.as_deref()) {
                    (Some(g), _) => Some(g.raised(leg, u)),
                    (_, Some(Show::Beast(b))) => match &b.doing {
                        Doing::Going(g) => Some(g.raised(leg, u)),
                        _ => None,
                    },
                    (_, Some(Show::Person(p))) if p.flat(u) > 0.0 => Some(-p.flat(u)),
                    (_, Some(Show::Person(p))) => p.tucked(u).map(|x| x / 0.6),
                    _ => None,
                }
            });
        let target = l.target(&|i| self.world_of(i, t), facing, raised);
        let up = n.parent.map_or(M_ID, |p| self.world_of(p, t));
        let local = m_mul(&m_inverse(&up).unwrap_or(M_ID), &target);
        let (p, _, _) = m_decompose(&local);
        // Turned without stretching, whatever the skeleton's scale.
        let (_, a, _) = m_decompose(&up);
        let (_, b, _) = m_decompose(&target);
        let r = q_norm(q_mul([-a[0], -a[1], -a[2], a[3]], b));
        (if l.carried() { p } else { n.t }, r, n.s)
    }

    /// World matrices of every node at time `t`.
    pub fn world_at(&self, t: f64) -> Vec<M4> {
        let n = self.nodes.len();
        let mut world: Vec<Option<M4>> = vec![None; n];
        fn get(p: &Plan, i: usize, t: f64, w: &mut Vec<Option<M4>>) -> M4 {
            if let Some(m) = w[i] {
                return m;
            }
            let (tt, r, s) = p.local_at(i, t);
            let local = m_trs(tt, r, s);
            let m = match p.nodes[i].parent {
                Some(par) => m_mul(&get(p, par, t, w), &local),
                None => local,
            };
            w[i] = Some(m);
            m
        }
        (0..n).map(|i| get(self, i, t, &mut world)).collect()
    }

    fn sample_times(&self, tr: &Track) -> Vec<f64> {
        let frames = (self.duration * self.fps).round().max(1.0) as usize;
        let mut ts: Vec<f64> = (0..=frames)
            .map(|k| (k as f64 / self.fps).min(self.duration))
            .collect();
        let all = tr.moves.iter().chain(&tr.rots).chain(&tr.scales);
        for s in all.chain(&tr.over) {
            for b in [s.start, s.end] {
                if b <= self.duration {
                    ts.push(b);
                }
            }
            // The middle of a loop's stride, where the body turns back up.
            let strides = match &s.kind {
                Kind::Walk(w) if !goes(w) => w.cycles,
                Kind::Bend(b) if b.round => b.cycles,
                _ => 0,
            };
            let half = (s.end - s.start) / f64::from(2 * strides.max(1));
            let half = (1..2 * strides).map(|k| s.start + half * f64::from(k));
            ts.extend(half.filter(|t| *t < self.duration));
            if s.ease == Ease::Step && s.end - 1e-3 > s.start && s.end <= self.duration {
                ts.push(s.end - 1e-3);
            }
        }
        ts.extend(self.held_times());
        ts.push(self.duration);
        ts.sort_by(f64::total_cmp);
        ts.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        ts
    }

    /// Add the animation to `glb` as `name`; returns the number of keyframes written.
    pub fn bake(&self, glb: &mut Glb, name: &str) -> usize {
        let mut channels = Vec::new();
        let mut samplers = Vec::new();
        let mut keys = 0;
        // A skeleton's stand-in is not in the file; its bones are, moving when its body does.
        let real = glb.json["nodes"].as_array().map_or(0, Vec::len);
        let own = self.tracks.iter().filter(|(i, _)| *i < real);
        let played: Vec<usize> = self.borrowed().map(|b| b.0).collect();
        let own = own.filter(|(i, _)| !played.contains(i));
        let own = own.map(|(i, tr)| (*i, self.keep_up(*i, self.sample_times(tr)), true));
        let links = self.links.iter().filter(|l| !played.contains(&l.bone));
        let bones = links.map(|l| {
            let all = self.tracks.iter();
            let body = all.clone().find(|(i, _)| *i == l.body);
            let any = body.or_else(|| all.clone().find(|(i, _)| *i == l.part));
            let ts = any.map_or_else(|| vec![0.0, self.duration], |(_, tr)| self.sample_times(tr));
            (l.bone, ts, l.carried())
        });
        let all: Vec<(usize, Vec<f64>, bool)> = own.chain(bones).chain(self.borrowed()).collect();
        let more = self.faces.nodes.iter();
        let more = more.filter(|f| !all.iter().any(|a| a.0 == f.node));
        let mut more: Vec<_> = more
            .map(|f| (f.node, self.faces.times(f).to_vec(), f.moves()))
            .collect();
        more.extend(
            self.loose
                .keys()
                .filter(|l| !all.iter().any(|a| a.0 == l.0)),
        );
        let frames = (self.duration * self.fps).round().max(1.0) as usize;
        let every: Vec<f64> = (0..=frames)
            .map(|k| (k as f64 / self.fps).min(self.duration))
            .collect();
        for w in &self.wheels {
            if !all.iter().chain(&more).any(|a| a.0 == w.node) {
                more.push((w.node, every.clone(), true));
            }
        }
        let beside = all.len();
        // Fingers of a hand move as one, and share their times.
        let mut shared: Option<(Vec<f64>, usize)> = None;
        for (k, (ni, ts, whole)) in all.into_iter().chain(more).enumerate() {
            // glTF lets only plain places and turns be animated, not a matrix.
            let node = &mut glb.json["nodes"][ni];
            if node.get("matrix").is_some() {
                let n = &self.nodes[ni];
                node.as_object_mut().expect("object").remove("matrix");
                node["translation"] = json!(n.t);
                node["rotation"] = json!(n.r);
                node["scale"] = json!(n.s);
            }
            let input: Vec<f32> = ts.iter().map(|&t| t as f32).collect();
            let in_acc = match &shared {
                Some((times, acc)) if k > beside && *times == ts => *acc,
                _ => glb.push_floats(&input, "SCALAR", true),
            };
            if k >= beside {
                shared = Some((ts.clone(), in_acc));
            }
            let mut sizes: Vec<V3> = Vec::with_capacity(ts.len());
            let mut places: Vec<V3> = Vec::with_capacity(ts.len());
            let mut turns: Vec<Q> = Vec::with_capacity(ts.len());
            let mut prev: Q = QI;
            for (k, &t) in ts.iter().enumerate() {
                let (tt, mut r, s) = self.local_at(ni, t);
                // Keep quaternions on one hemisphere so interpolation takes the short way.
                if k > 0 && r[0] * prev[0] + r[1] * prev[1] + r[2] * prev[2] + r[3] * prev[3] < 0.0
                {
                    r = [-r[0], -r[1], -r[2], -r[3]];
                }
                prev = r;
                places.push(tt);
                turns.push(r);
                sizes.push(s);
            }
            // A tenth of a degree, and less than a millimetre.
            uneven(&ts, &mut turns, 0.1, q_angle, q_lerp);
            uneven(&ts, &mut places, 0.0007, |a, b| len(sub(a, b)), lerp);
            uneven(&ts, &mut sizes, 0.004, |a, b| len(sub(a, b)), lerp);
            let sv: Vec<f32> = sizes.iter().flatten().map(|&v| v as f32).collect();
            let tv: Vec<f32> = places.iter().flatten().map(|&v| v as f32).collect();
            let rv: Vec<f32> = turns.iter().flatten().map(|&v| v as f32).collect();
            keys += ts.len();
            for (path, data, kind) in [
                ("translation", &tv, "VEC3"),
                ("rotation", &rv, "VEC4"),
                ("scale", &sv, "VEC3"),
            ] {
                // A bone only turns: its length is the model's.
                if !whole && path != "rotation" {
                    continue;
                }
                let out_acc = glb.push_floats(data, kind, false);
                samplers
                    .push(json!({"input": in_acc, "output": out_acc, "interpolation": "LINEAR"}));
                channels.push(
                    json!({"sampler": samplers.len() - 1, "target": {"node": ni, "path": path}}),
                );
            }
        }
        for m in &self.faces.morphs {
            let ts = self.faces.mouth_times(m);
            let input: Vec<f32> = ts.iter().map(|&t| t as f32).collect();
            let in_acc = glb.push_floats(&input, "SCALAR", true);
            let mut all: Vec<Vec<f64>> = ts.iter().map(|&t| self.faces.weights(m, t)).collect();
            for k in 0..all[0].len() {
                let mut one: Vec<f64> = all.iter().map(|w| w[k]).collect();
                let mid = |a: f64, b: f64, x: f64| a + (b - a) * x;
                uneven(ts, &mut one, 0.004, |a, b| (a - b).abs(), mid);
                all.iter_mut().zip(one).for_each(|(w, v)| w[k] = v);
            }
            let all: Vec<f32> = all.iter().flatten().map(|w| *w as f32).collect();
            let out_acc = glb.push_floats(&all, "SCALAR", false);
            samplers.push(json!({"input": in_acc, "output": out_acc, "interpolation": "LINEAR"}));
            channels.push(json!({"sampler": samplers.len() - 1, "target": {"node": m.node, "path": "weights"}}));
            keys += ts.len();
        }
        if channels.is_empty() {
            return 0; // nothing moves (e.g. only bağla lines): glTF forbids an empty animation
        }
        let obj = glb.json.as_object_mut().expect("object");
        let anims = obj
            .entry("animations")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("array");
        anims.push(json!({
            "name": name, "channels": channels, "samplers": samplers,
            "extras": {"kimilti": self.info},
        }));
        keys
    }

    pub fn report(&self, keys: usize, warnings: Vec<String>, script: &Script) -> Report {
        let nodes = self
            .tracks
            .iter()
            .map(|(ni, tr)| {
                let name = {
                    let name = &self.nodes[*ni].name;
                    name.split(" (figür").next().unwrap_or(name).to_string()
                };
                let moves = |m: &&crate::lang::Motion| {
                    find_node(&self.nodes, &m.node).ok() == Some(*ni)
                        || matches!(&m.kind, Kind::Beast(b) if b.limbs.holders("").iter().any(|(p, _)| find_node(&self.nodes, p).ok() == Some(*ni)))
                        || matches!(&m.kind, Kind::Act(a) if a.limbs.holders("").iter().any(|(p, _)| find_node(&self.nodes, p).ok() == Some(*ni)))
                        || matches!(&m.kind, Kind::Walk(w) if w.legs.iter().chain(&w.arms).chain(&w.knees).chain(&w.elbows).any(|p| find_node(&self.nodes, p).ok() == Some(*ni)))
                };
                let motions = script.motions.iter().filter(moves).count();
                (name, motions, tr.moves.len() + tr.rots.len() + tr.scales.len() + tr.over.len())
            })
            .chain(self.borrowers())
            .collect();
        Report {
            duration: self.duration,
            fps: self.fps,
            keys,
            nodes,
            warnings,
            clips: Vec::new(),
            tempo: None,
        }
    }
}

/// Where a part turns or goes back just as fast as it came (a knee at its highest, the body as a
/// foot lands), starts the way back by `by` less. Godot's import compares only the speeds before
/// and after a key and, when they are equal, leaves the key out: the knee would stop short.
fn uneven<T: Copy>(
    ts: &[f64],
    keys: &mut [T],
    by: f64,
    far: impl Fn(T, T) -> f64,
    between: impl Fn(T, T, f64) -> T,
) {
    // The last key stays: a clip ends where the next begins.
    for k in 1..ts.len().saturating_sub(2) {
        let (before, at, after) = (keys[k - 1], keys[k], keys[k + 1]);
        let (come, go) = (far(before, at), far(at, after));
        let speeds = come / (ts[k] - ts[k - 1]) - go / (ts[k + 1] - ts[k]);
        let back = far(before, after) < 0.5 * (come + go);
        if back && come.min(go) > 5.0 * by && speeds.abs() < 20.0 * by {
            keys[k + 1] = between(after, at, by / go);
        }
    }
}

/// `m` applied about point `p`: T(p) * m * T(-p).
pub(crate) fn about(p: V3, m: &M4) -> M4 {
    m_mul(
        &m_mul(&m_trs(p, QI, [1.0; 3]), m),
        &m_trs(scale(p, -1.0), QI, [1.0; 3]),
    )
}
