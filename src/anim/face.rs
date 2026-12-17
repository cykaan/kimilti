// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Faces and fingers, over whatever else a figure does: eyes that blink, a mouth that talks,
//! brows and smiles, hands that close round what they hold.
//!
//! A face is made of parts (boxes for eyes, brows and a mouth), of shapes its mesh can take
//! (morph targets), or has a bone for its jaw. Fingers are the bones of a skeleton's hands.

use super::*;
use crate::face::{self, Chan, FaceDoing, Mouth, Shape, Watch, ASLEEP, PAIN};
use crate::rig::{self, Fingers};

#[derive(Default)]
pub(super) struct Faces {
    pub nodes: Vec<FaceNode>,
    pub morphs: Vec<Morphs>,
    heads: Vec<Head>,
    hands: Vec<Hand>,
}

/// A part that moves, and what it is.
pub(super) struct FaceNode {
    pub node: usize,
    part: Part,
    /// Up, to the right and ahead as the part's parent sees them.
    axes: [V3; 3],
    /// Its middle, for its parent.
    mid: V3,
    /// Its own middle and which of its own sides are up and across, and how far it reaches
    /// from its middle along those (as its parent sees it).
    own: V3,
    sides: [usize; 2],
    half: [f64; 2],
    /// Its turn at rest.
    rest: Q,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Eye(usize, usize),
    Brow(usize, usize),
    Mouth(usize),
    Jaw(usize),
    /// A jaw that is a bone: it turns.
    JawBone(usize),
    Head(usize),
    /// An eyeball that is a bone.
    EyeBone(usize),
    Finger {
        hand: usize,
        finger: usize,
        joint: usize,
    },
}

impl FaceNode {
    /// How far to its left and up a direction is, in degrees, as its parent sees it.
    fn way(&self, d: V3) -> (f64, f64) {
        let [up, side, front] = self.axes;
        let left = (-dot(d, side)).atan2(dot(d, front));
        let high = dot(d, up).clamp(-1.0, 1.0).asin();
        (left.to_degrees(), high.to_degrees())
    }

    /// The same for its face, turned this way.
    fn faces(&self, now: Q) -> (f64, f64) {
        let r = self.rest;
        let q = q_mul(now, [-r[0], -r[1], -r[2], r[3]]);
        self.way(q_rot(q, self.axes[2]))
    }

    /// Changes its place and size as well as its turn.
    pub fn moves(&self) -> bool {
        !matches!(
            self.part,
            Part::Finger { .. } | Part::JawBone(_) | Part::EyeBone(_)
        )
    }
}

/// The shapes a mesh can take, how it is made, and what they are for.
pub(super) struct Morphs {
    pub node: usize,
    head: usize,
    rest: Vec<f64>,
    used: Vec<(usize, Chan, f64)>,
}

/// From when to when it talks, and the mouth's shapes by the time since it began.
type Said = (f64, f64, Vec<(f64, Mouth)>);

/// Where head and eyes turn, over what the figure's move does with them.
#[derive(Default)]
struct Gaze {
    /// What it looks at from when to when.
    at: Vec<(f64, f64, Sight)>,
    /// Every so many seconds: the head's turn to its left and up, and the eyes' beyond that.
    every: f64,
    turns: Vec<[f64; 4]>,
}

enum Sight {
    /// A node, and the point of it that counts.
    Node(usize, V3),
    Point(V3),
    Way(f64, f64),
    Around,
}

impl Gaze {
    fn turn(&self, t: f64) -> [f64; 4] {
        let Some(last) = self.turns.len().checked_sub(1) else {
            return [0.0; 4];
        };
        let x = (t / self.every).clamp(0.0, last as f64);
        let k = (x as usize).min(last.saturating_sub(1));
        let (a, b) = (self.turns[k], self.turns[(k + 1).min(last)]);
        std::array::from_fn(|c| a[c] + (b[c] - a[c]) * (x - k as f64))
    }
}

/// How far a head and its eyes turn, in degrees: to the side, up or down.
const NECK: [f64; 2] = [68.0, 34.0];
const EYES: [f64; 2] = [26.0, 16.0];

/// A spring that comes to rest without swinging past: where it is and how fast it goes, a moment
/// later.
fn spring((x, v): (f64, f64), to: f64, quick: f64, dt: f64) -> (f64, f64) {
    let d = x - to;
    let c = v + quick * d;
    let e = (-quick * dt).exp();
    (to + (d + c * dt) * e, (v - quick * c * dt) * e)
}

/// What one face does when.
#[derive(Default)]
struct Head {
    body: usize,
    blinks: Vec<(f64, Option<usize>)>,
    talk: Vec<Said>,
    moods: Vec<(Span, usize)>,
    /// What the figure's moves do to it, under those: how much as well.
    felt: Vec<(Span, usize, f64)>,
    gaze: Gaze,
    times: Vec<f64>,
}

/// A stretch of time something eases into and out of.
#[derive(Clone, Copy)]
struct Span {
    from: f64,
    to: f64,
    ease: (f64, f64),
}

impl Span {
    /// Anything on at the ends of the clip is on all the way there.
    fn new(from: f64, to: f64, ease: f64, duration: f64) -> Span {
        let ease = ease.min(0.4 * (to - from));
        Span {
            from,
            to,
            ease: (
                if from < 1e-6 { 0.0 } else { ease },
                if to > duration - 1e-6 { 0.0 } else { ease },
            ),
        }
    }

    /// Runs on into the next one that begins as it ends, so nothing shows between them.
    fn meets(&mut self, next: &Span) {
        if (next.from - self.to).abs() < 0.1 {
            self.to = next.from + next.ease.0;
            self.ease.1 = 0.0;
        }
    }

    fn at(&self, t: f64) -> f64 {
        if t < self.from - 1e-9 || t > self.to + 1e-9 {
            return 0.0;
        }
        let s = |x: f64| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let on = if self.ease.0 > 0.0 {
            s((t - self.from) / self.ease.0)
        } else {
            1.0
        };
        let off = if self.ease.1 > 0.0 {
            s((self.to - t) / self.ease.1)
        } else {
            1.0
        };
        on.min(off)
    }

    fn ends(&self) -> [f64; 4] {
        [
            self.from,
            self.from + self.ease.0,
            self.to - self.ease.1,
            self.to,
        ]
    }
}

struct Hand {
    body: usize,
    /// The stand-in's forearm.
    arm: Option<usize>,
    spans: Vec<(Span, Shape)>,
    times: Vec<f64>,
    fingers: Fingers,
    /// Of each joint: the turn its bone has at rest in the scene, and its parent's.
    rest: [Vec<(Q, Q)>; 5],
}

/// A face at one moment.
struct Now {
    blink: [f64; 2],
    mouth: Mouth,
    mood: [f64; 4],
}

impl Head {
    fn now(&self, t: f64) -> Now {
        let mut blink = [0.0f64; 2];
        for (from, side) in &self.blinks {
            let x = face::shut(t - from);
            for (k, b) in blink.iter_mut().enumerate() {
                if side.is_none_or(|s| s == k) {
                    *b = b.max(x);
                }
            }
        }
        let mut mouth = [0.0; 4];
        for (from, to, keys) in &self.talk {
            if t < *from || t > *to {
                continue;
            }
            let k = keys.partition_point(|k| from + k.0 <= t);
            mouth = match (k.checked_sub(1).and_then(|k| keys.get(k)), keys.get(k)) {
                (Some(a), Some(b)) => {
                    let x = (t - from - a.0) / (b.0 - a.0);
                    let x = x * x * (3.0 - 2.0 * x);
                    std::array::from_fn(|c| a.1[c] + (b.1[c] - a.1[c]) * x)
                }
                _ => [0.0; 4],
            };
        }
        let mut mood = [0.0f64; 6];
        let felt = self.felt.iter().copied();
        for (s, m, much) in felt.chain(self.moods.iter().map(|m| (m.0, m.1, 1.0))) {
            let x = s.at(t);
            mood.iter_mut().for_each(|v| *v *= 1.0 - x);
            mood[m] += much * x;
        }
        // Pain is eyes squeezed shut, brows drawn and teeth shown.
        let (pain, asleep) = (mood[PAIN], mood[ASLEEP]);
        let [a, b, c, d, ..] = mood;
        let mood = [a, (b + 0.7 * pain).min(1.0), c, d];
        blink
            .iter_mut()
            .for_each(|b| *b = b.max(0.92 * pain).max(asleep));
        mouth[0] = f64::max(mouth[0], 0.4 * pain);
        mouth[2] = f64::max(mouth[2], 0.9 * pain);
        Now { blink, mouth, mood }
    }

    /// How the head goes along with what is said: a little down and to the sides, in degrees.
    fn nod(&self, t: f64) -> (f64, f64) {
        for (from, to, _) in &self.talk {
            if t < *from || t > *to {
                continue;
            }
            let long = to - from;
            let wave = |every: f64| {
                let n = (long / every).round().max(1.0);
                (std::f64::consts::TAU * n * (t - from) / long).sin()
            };
            // Nothing at either end, so it fits whatever comes before and after.
            let on = (4.0 * (t - from) / long)
                .min(4.0 * (to - t) / long)
                .min(1.0);
            return (
                on * (1.6 * wave(0.9) + 1.4 * wave(2.3)),
                on * 2.4 * wave(1.9),
            );
        }
        (0.0, 0.0)
    }
}

impl Hand {
    fn shape(&self, t: f64) -> Shape {
        let mut s = face::LOOSE.clone();
        for (span, to) in &self.spans {
            let x = span.at(t);
            if x > 0.0 {
                s = s.mix(to, x);
            }
        }
        s
    }

    /// How a joint is turned from rest, in the scene, with its hand still at rest.
    fn turn(&self, s: &Shape, finger: usize, joint: usize) -> Q {
        let f = &self.fingers;
        let is = f.bones[finger][joint].1;
        if finger == 4 {
            let [a, n, i] = s.thumb[joint.min(2)];
            let to = add(add(scale(f.along, a), scale(f.palm, n)), scale(f.thumb, i));
            return rig::turn_to(is, norm(to));
        }
        let n = f.bones[finger].len();
        let curl = &s.curl[finger];
        let mut bent: f64 = curl[..=joint].iter().sum();
        if joint + 1 == n {
            // Fingers with fewer joints bend as far in those they have.
            bent += 0.5 * curl[joint + 1..].iter().sum::<f64>();
        }
        let now = dot(is, f.palm).atan2(dot(is, f.along)).to_degrees();
        q_axis_angle(cross(f.along, f.palm), bent - now)
    }

    /// The local turn of a joint's bone.
    fn local(&self, t: f64, finger: usize, joint: usize) -> Q {
        let s = self.shape(t);
        let back = |q: Q| [-q[0], -q[1], -q[2], q[3]];
        let up = match joint {
            0 => QI,
            _ => self.turn(&s, finger, joint - 1),
        };
        let (own, parent) = self.rest[finger][joint];
        let now = q_mul(self.turn(&s, finger, joint), own);
        q_norm(q_mul(back(q_mul(up, parent)), now))
    }
}

impl Faces {
    pub fn of(&self, ni: usize) -> Option<&FaceNode> {
        self.nodes.iter().find(|f| f.node == ni)
    }

    /// Where a part is, given where it would be.
    pub fn local(&self, f: &FaceNode, t: f64, at: (V3, Q, V3)) -> (V3, Q, V3) {
        let [up, side, front] = f.axes;
        let turn = |pivot: V3, q: Q| {
            let m = m_mul(
                &about(pivot, &m_trs([0.0; 3], q, [1.0; 3])),
                &m_trs(at.0, at.1, at.2),
            );
            m_decompose(&m)
        };
        // Wider or narrower, and moved: about its own middle, along its own sides.
        let sized = |wide: f64, high: f64, by: V3, deg: f64| {
            let mut s = [1.0; 3];
            s[f.sides[0]] = high;
            s[f.sides[1]] = wide;
            let own = about(f.own, &m_trs([0.0; 3], QI, s));
            let whole = m_mul(&m_trs(at.0, at.1, at.2), &own);
            let q = q_axis_angle(front, deg);
            let m = about(f.mid, &m_trs([0.0; 3], q, [1.0; 3]));
            m_decompose(&m_mul(&m_mul(&m_trs(by, QI, [1.0; 3]), &m), &whole))
        };
        let head = |h: usize| self.heads[h].now(t);
        match f.part {
            Part::Finger {
                hand,
                finger,
                joint,
            } => (at.0, self.hands[hand].local(t, finger, joint), at.2),
            Part::Head(h) => {
                let (down, aside) = self.heads[h].nod(t);
                let [left, high, ..] = self.heads[h].gaze.turn(t);
                let mut q = QI;
                if left != 0.0 || high != 0.0 {
                    // Up and down goes by where it faces then, not by its shoulders.
                    let (faces, _) = f.faces(at.1);
                    let to = q_axis_angle(up, faces + left);
                    let tip = q_mul(q_axis_angle(side, high), q_axis_angle(up, -faces));
                    q = q_mul(to, tip);
                }
                if down != 0.0 || aside != 0.0 {
                    q = q_mul(q, q_mul(q_axis_angle(side, -down), q_axis_angle(up, aside)));
                }
                if q == QI {
                    return at;
                }
                turn(f.mid, q)
            }
            Part::EyeBone(h) => {
                let [.., left, high] = self.heads[h].gaze.turn(t);
                turn(
                    at.0,
                    q_mul(q_axis_angle(up, left), q_axis_angle(side, high)),
                )
            }
            Part::JawBone(h) => {
                let n = head(h);
                let open = (n.mouth[0] + 0.5 * n.mood[3]).min(1.0);
                turn(at.0, q_axis_angle(side, -15.0 * open))
            }
            Part::Jaw(h) => {
                let n = head(h);
                let open = (n.mouth[0] + 0.4 * n.mood[3]).min(1.0);
                sized(1.0, 1.0, scale(up, -0.5 * open * f.half[0]), 0.0)
            }
            Part::Eye(h, k) => {
                let n = head(h);
                let open =
                    1.0 - 0.35 * n.mood[0] - 0.4 * n.mood[1] - 0.2 * n.mood[2] + 0.25 * n.mood[3];
                let open = open * (1.0 - 0.9 * n.blink[k]);
                // Painted on, they slide over the face.
                let [.., left, high] = self.heads[h].gaze.turn(t);
                let by = add(
                    scale(side, -0.9 * f.half[1] * left / EYES[0]),
                    scale(up, 0.45 * f.half[0] * high / EYES[1]),
                );
                sized(1.0 + 0.1 * n.mood[3], open, by, 0.0)
            }
            Part::Brow(h, k) => {
                let n = head(h);
                let raise = 0.1 * n.mood[0] - 0.25 * n.mood[1] + 0.15 * n.mood[2] + 0.5 * n.mood[3]
                    - 0.1 * n.blink[k];
                // The ends by the nose go down in anger, up in sorrow.
                let tilt = 20.0 * n.mood[1] - 20.0 * n.mood[2];
                let tilt = if k == 0 { tilt } else { -tilt };
                sized(1.0, 1.0, scale(up, raise * f.half[1]), tilt)
            }
            Part::Mouth(h) => {
                let n = head(h);
                let [open, round, wide, press] = n.mouth;
                let open =
                    (open * (1.0 - 0.3 * n.mood[3]) + 0.6 * n.mood[3] + 0.28 * n.mood[0]).min(1.0);
                let [high, across] = f.half;
                // As tall as it is wide at most; thin as it is made when shut.
                let tall = high + open * (0.6 * across).max(0.3 * high) - 0.35 * press * high;
                let broad = 1.0 - 0.4 * round.max(0.7 * n.mood[3]) + 0.12 * wide + 0.35 * n.mood[0]
                    - 0.2 * n.mood[1]
                    - 0.2 * n.mood[2];
                let by = scale(up, -0.5 * (tall - high).max(0.0));
                sized(broad, tall / high, by, 0.0)
            }
        }
    }

    pub fn weights(&self, m: &Morphs, t: f64) -> Vec<f64> {
        let n = self.heads[m.head].now(t);
        let [open, round, wide, press] = n.mouth;
        let mut out = m.rest.clone();
        for &(k, chan, much) in &m.used {
            out[k] += much
                * match chan {
                    Chan::Blink(2) => n.blink[0].max(n.blink[1]),
                    Chan::Blink(s) => n.blink[s],
                    Chan::Jaw => open,
                    Chan::Open => open * (1.0 - round) * (1.0 - 0.6 * wide),
                    Chan::Round => (1.3 * round * open).min(1.0),
                    Chan::Purse => round * (1.0 - open),
                    Chan::Wide => wide * (0.4 + open).min(1.0),
                    Chan::Press => press,
                    Chan::Mood(k) => n.mood[k],
                };
        }
        out.iter_mut().for_each(|w| *w = w.clamp(0.0, 1.0));
        out
    }

    /// Moments a part has a key at.
    pub fn times(&self, f: &FaceNode) -> &[f64] {
        match f.part {
            Part::Finger { hand, .. } => &self.hands[hand].times,
            Part::Eye(h, _)
            | Part::Brow(h, _)
            | Part::Mouth(h)
            | Part::Jaw(h)
            | Part::JawBone(h)
            | Part::EyeBone(h)
            | Part::Head(h) => &self.heads[h].times,
        }
    }

    pub fn mouth_times(&self, m: &Morphs) -> &[f64] {
        &self.heads[m.head].times
    }
}

/// Every frame and these moments, less the ones that can be told from those around them.
pub(super) fn thin(
    duration: f64,
    fps: f64,
    own: Vec<f64>,
    at: &dyn Fn(f64) -> Vec<f64>,
) -> Vec<f64> {
    if own.is_empty() {
        return vec![0.0, duration];
    }
    let frames = (duration * fps).round().max(1.0) as usize;
    let mut ts: Vec<f64> = (0..=frames)
        .map(|k| (k as f64 / fps).min(duration))
        .chain(own.into_iter().filter(|t| (0.0..=duration).contains(t)))
        .chain([duration])
        .collect();
    ts.sort_by(f64::total_cmp);
    ts.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let values: Vec<Vec<f64>> = ts.iter().map(|&t| at(t)).collect();
    let mut keep = vec![0];
    let mut from = 0;
    for to in 2..ts.len() {
        // (A long rest gets a key now and then, or looking back over it would take ever longer.)
        let straight = to - from < 200
            && (from + 1..to).all(|k| {
                let x = (ts[k] - ts[from]) / (ts[to] - ts[from]);
                let ends = values[from].iter().zip(&values[to]);
                ends.zip(&values[k])
                    .all(|((a, b), v)| (a + (b - a) * x - v).abs() < 0.012)
            });
        if !straight {
            from = to - 1;
            keep.push(from);
        }
    }
    keep.push(ts.len() - 1);
    keep.into_iter().map(|k| ts[k]).collect()
}

impl Plan {
    /// Nodes whose mesh changes shape, and which of its shapes to draw them with.
    pub(crate) fn shaped(&self) -> Vec<(usize, Vec<usize>)> {
        let of = |m: &Morphs| {
            let all =
                (0..m.rest.len()).filter(|&k| m.rest[k] != 0.0 || m.used.iter().any(|u| u.0 == k));
            (m.node, all.collect())
        };
        self.faces.morphs.iter().map(of).collect()
    }

    /// How much of each shape a node's mesh has at a moment.
    pub(crate) fn weights_at(&self, ni: usize, t: f64) -> Option<Vec<f64>> {
        let m = self.faces.morphs.iter().find(|m| m.node == ni)?;
        Some(self.faces.weights(m, t))
    }

    /// Puts the script's faces and hands on their figures, and gives a skeleton's hands the
    /// shape each of its moves asks for.
    pub(crate) fn add_faces(
        &mut self,
        glb: &Glb,
        script: &Script,
        zup: bool,
    ) -> Result<(), String> {
        self.add_hands();
        for m in &script.motions {
            let Kind::Face(f) = &m.kind else { continue };
            let at = |e: String| format!("line {}: {e}", m.line);
            let body = find_node(&self.nodes, &m.node).map_err(at)?;
            let end = m.end.unwrap_or(self.duration).min(self.duration);
            let span = Span::new(m.start, end, 0.22, self.duration);
            if end <= m.start {
                continue; // after the animation ends
            }
            if let FaceDoing::Stance(s) = &f.doing {
                let ends = (m.start, end);
                self.add_stance(glb, (m, f, s), body, ends, zup)
                    .map_err(at)?;
                continue;
            }
            if let FaceDoing::Hand(shape) = f.doing {
                self.finger_nodes(body, None);
                let mut none = true;
                for h in self.faces.hands.iter_mut().filter(|h| h.body == body) {
                    if f.side.is_none_or(|s| s == h.fingers.side) {
                        h.spans.iter_mut().for_each(|s| s.0.meets(&span));
                        h.spans.push((span, shape.clone()));
                        none = false;
                    }
                }
                if none {
                    return Err(at(format!(
                        "'{}' has no fingers to do that with; el/hand is for skeletons whose hands have finger bones",
                        script_name(&f.limbs, &m.node)
                    )));
                }
                continue;
            }
            // Facing the way its other moves have it, when this line does not say.
            let told = self.tracks.iter().find(|(i, _)| *i == body);
            let told = told.and_then(|(_, tr)| {
                let mut all = tr.moves.iter().chain(&tr.over);
                all.find_map(|s| match &s.kind {
                    Kind::Act(a) => a.dir,
                    Kind::Walk(w) => w.dir,
                    _ => None,
                })
            });
            let f = &face::Face {
                dir: f.dir.or(told),
                ..(**f).clone()
            };
            let h = self.head(glb, body, f, zup).map_err(at)?;
            if let FaceDoing::Watch(w) = &f.doing {
                let name = script_name(&f.limbs, &m.node);
                self.watch(glb, h, w, (m.start, end), (name, f.dir, zup))
                    .map_err(at)?;
                continue;
            }
            self.can(glb, h, f, &m.node).map_err(at)?;
            let head = &mut self.faces.heads[h];
            match &f.doing {
                FaceDoing::Blink => {
                    let all = face::blinks(m.start, end);
                    head.blinks.extend(all.into_iter().map(|t| (t, f.side)));
                }
                FaceDoing::Talk(text) => {
                    let long = end - m.start;
                    let keys = if text.is_empty() {
                        face::babble(long)
                    } else {
                        let mut keys = face::speech(text);
                        let own = keys.last().map_or(1.0, |k| k.0);
                        // Cut short by the clip's end, not hurried.
                        let asked = m.end.map_or(own, |e| e - m.start);
                        if asked < 0.35 * own {
                            return Err(at(format!(
                                "that takes {own:.1} s to say, {asked:.1} is too short; to begin later write , 1.."
                            )));
                        }
                        keys.iter_mut().for_each(|k| k.0 *= asked / own);
                        keys
                    };
                    head.talk.push((m.start, end, keys));
                }
                FaceDoing::Mood(k) => {
                    head.moods.iter_mut().for_each(|s| s.0.meets(&span));
                    head.moods.push((span, *k));
                }
                FaceDoing::Hand(_) | FaceDoing::Watch(_) | FaceDoing::Stance(_) => {}
            }
        }
        self.ready_gear();
        self.feel(glb, zup)?;
        for h in 0..self.faces.heads.len() {
            self.follow_with_eyes(h);
        }
        let (duration, fps) = (self.duration, self.fps);
        for h in &mut self.faces.heads {
            h.talk.sort_by(|a, b| a.0.total_cmp(&b.0));
            h.moods.sort_by(|a, b| a.0.from.total_cmp(&b.0.from));
            let blinks = h
                .blinks
                .iter()
                .flat_map(|b| [0.0, face::BLINK.0, face::BLINK.1, face::BLINK.2].map(|x| b.0 + x));
            let said = h.talk.iter();
            let said = said.flat_map(|(from, _, keys)| keys.iter().map(move |k| from + k.0));
            let moods = h.moods.iter().flat_map(|m| m.0.ends());
            let felt = h.felt.iter().flat_map(|m| m.0.ends());
            let seen = h.gaze.at.iter().flat_map(|g| [g.0, g.1]);
            let own = blinks.chain(said).chain(moods).chain(felt).chain(seen);
            let own: Vec<f64> = own.collect();
            let h_ = &*h;
            let times = thin(duration, fps, own, &|t| {
                let n = h_.now(t);
                let (down, aside) = h_.nod(t);
                let all = n.blink.iter().chain(&n.mouth).chain(&n.mood);
                let gaze = h_.gaze.turn(t).map(|a| a / 30.0);
                all.copied()
                    .chain([0.2 * down, 0.2 * aside])
                    .chain(gaze)
                    .collect()
            });
            h.times = times;
        }
        for h in &mut self.faces.hands {
            let own: Vec<f64> = h.spans.iter().flat_map(|s| s.0.ends()).collect();
            let h_ = &*h;
            let times = thin(duration, fps, own, &|t| {
                let s = h_.shape(t);
                let curl = s.curl.iter().flatten().map(|c| c / 60.0);
                curl.chain(s.thumb.iter().flatten().copied()).collect()
            });
            h.times = times;
        }
        Ok(())
    }

    /// Hands of the figures that are doing something.
    fn add_hands(&mut self) {
        let bodies: Vec<(usize, usize)> = self
            .links
            .iter()
            .filter(|l| l.part == l.body)
            .filter(|l| {
                // An animal's paws are feet.
                let feet = self.links.iter().filter(|f| f.body == l.body);
                feet.filter(|f| matches!(f.follow, Follow::Foot { .. }))
                    .count()
                    < 3
            })
            .map(|l| (l.bone, l.body))
            .collect();
        for (bone, stand) in bodies {
            self.finger_nodes(bone, Some(stand));
            let Some((_, tr)) = self.tracks.iter().find(|(i, _)| *i == stand) else {
                continue;
            };
            let mut spans: Vec<(Span, [Shape; 2])> = Vec::new();
            let mut stays: Option<usize> = None;
            for seg in tr.moves.iter().chain(&tr.over) {
                let (pair, left, ease, rests) = match &seg.kind {
                    Kind::Walk(w) if w.run => (Some([&face::HALF, &face::HALF]), false, 0.2, false),
                    Kind::Act(a) => {
                        let action = &ACTIONS[a.action];
                        let ease = if action.loops || action.steps.is_some() {
                            0.2
                        } else {
                            // Between standing and standing, whatever the clip's ends.
                            -(0.25 * (seg.end - seg.start)).min(0.2)
                        };
                        let what = face::hands_in(action.names[0]);
                        (what, a.left, ease, action.stays())
                    }
                    _ => (None, false, 0.2, false),
                };
                if let Some(k) = stays.take() {
                    let (s, _): &mut (Span, _) = &mut spans[k];
                    s.to = seg.start + 0.2;
                    s.ease.1 = 0.2;
                }
                let Some([l, r]) = pair else { continue };
                let mut s = Span::new(seg.start, seg.end, ease.abs(), self.duration);
                if ease < 0.0 {
                    s.ease = (-ease, -ease);
                }
                if rests {
                    s.to = self.duration + 1.0;
                    stays = Some(spans.len());
                }
                let both = if left { [r, l] } else { [l, r] };
                spans.push((s, both.map(Shape::clone)));
            }
            // What is in a hand goes before what the move would have it do.
            let mut held: Vec<(usize, Span, Shape)> = Vec::new();
            for h in self.holds.iter() {
                let Some((from, to, shape)) = h.grasp() else {
                    continue;
                };
                for part in h.parts() {
                    let (a, b) = (from.max(0.0), to.min(self.duration));
                    if b <= a {
                        continue;
                    }
                    let mut s = Span::new(a, b, 0.18, self.duration);
                    if from < 0.0 {
                        s.ease.0 = 0.0;
                    }
                    held.push((part, s, shape.clone()));
                }
            }
            for h in self.faces.hands.iter_mut().filter(|h| h.body == bone) {
                let side = h.fingers.side;
                h.spans
                    .extend(spans.iter().map(|(s, both)| (*s, both[side].clone())));
                let mine = held.iter().filter(|x| Some(x.0) == h.arm);
                h.spans.extend(mine.map(|(_, s, g)| (*s, g.clone())));
            }
        }
    }

    /// Finds the finger bones of a figure, once.
    pub(super) fn finger_nodes(&mut self, body: usize, stand: Option<usize>) {
        if self.faces.hands.iter().any(|h| h.body == body) {
            return;
        }
        let w = rig::world(&self.nodes);
        let turned = |i: usize| m_decompose(&w[i]).1;
        for f in rig::fingers(&self.nodes, &w, body) {
            let rest = std::array::from_fn(|k| {
                let bones = f.bones[k].iter();
                bones
                    .map(|&(i, _)| (turned(i), self.nodes[i].parent.map_or(QI, turned)))
                    .collect()
            });
            let first = f.bones.iter().flatten().next().expect("has bones").0;
            let mut up = self.nodes[first].parent;
            let mut arm = None;
            while let (Some(i), None, Some(_)) = (up, arm, stand) {
                arm = self.links.iter().find(|l| l.bone == i).map(|l| l.part);
                up = self.nodes[i].parent;
            }
            let hand = self.faces.hands.len();
            for (finger, bones) in f.bones.iter().enumerate() {
                for (joint, &(node, _)) in bones.iter().enumerate() {
                    self.faces.nodes.push(FaceNode {
                        node,
                        part: Part::Finger {
                            hand,
                            finger,
                            joint,
                        },
                        axes: [[0.0; 3]; 3],
                        mid: [0.0; 3],
                        own: [0.0; 3],
                        sides: [0, 1],
                        half: [1.0; 2],
                        rest: QI,
                    });
                }
            }
            self.faces.hands.push(Hand {
                body,
                arm,
                spans: Vec::new(),
                times: Vec::new(),
                fingers: f,
                rest,
            });
        }
    }

    /// Finds a figure's face, once: its parts, its jaw, the shapes its meshes can take.
    fn head(&mut self, glb: &Glb, body: usize, f: &face::Face, zup: bool) -> Result<usize, String> {
        if let Some(h) = self.faces.heads.iter().position(|h| h.body == body) {
            return Ok(h);
        }
        let h = self.faces.heads.len();
        let w = rig::world(&self.nodes);
        let front = front_of(f.dir, zup);
        let under = |i: usize| self.under(body, i);
        let mut parts = Vec::new();
        for (names, part) in [
            (&f.limbs.eyes, Part::Eye as fn(usize, usize) -> Part),
            (&f.limbs.brows, Part::Brow),
        ] {
            for (k, n) in names.iter().enumerate() {
                parts.push((find_node(&self.nodes, n)?, part(h, k)));
            }
        }
        for (name, part) in [
            (&f.limbs.mouth, Part::Mouth(h)),
            (&f.limbs.jaw, Part::Jaw(h)),
            (&f.limbs.head, Part::Head(h)),
        ] {
            if let Some(n) = name {
                parts.push((find_node(&self.nodes, n)?, part));
            }
        }
        let bones = rig::joints(glb, self.nodes.len());
        let morphs = self.morphs_of(glb, body, h)?;
        let opens = |m: &Morphs| m.used.iter().any(|u| matches!(u.1, Chan::Open | Chan::Jaw));
        if f.limbs.jaw.is_none() && !morphs.iter().any(opens) {
            let jaw =
                (0..self.nodes.len()).find(|&i| bones[i] && under(i) && is_jaw(&self.nodes[i]));
            parts.extend(jaw.map(|i| (i, Part::JawBone(h))));
        }
        for (node, part) in parts {
            let mut made = self.face_node(glb, &w, node, part, front)?;
            if let Part::Head(_) = part {
                // It nods about where it sits on the neck.
                let bone = bones[node] && self.nodes[node].mesh.is_none();
                made.mid = match node_bounds(glb, &self.nodes, node) {
                    Some((lo, hi)) if !bone => {
                        [0.5 * (lo[0] + hi[0]), lo[1], 0.5 * (lo[2] + hi[2])]
                    }
                    _ => self.nodes[node].t,
                };
            }
            self.faces.nodes.push(made);
        }
        self.faces.morphs.extend(morphs);
        self.faces.heads.push(Head {
            body,
            ..Head::default()
        });
        Ok(h)
    }

    /// Whether a node is a figure's body or hangs from it.
    pub(super) fn under(&self, body: usize, mut i: usize) -> bool {
        loop {
            if i == body {
                return true;
            }
            match self.nodes[i].parent {
                Some(p) => i = p,
                None => return false,
            }
        }
    }

    /// The meshes a figure wears that can make a face.
    fn morphs_of(&self, glb: &Glb, body: usize, head: usize) -> Result<Vec<Morphs>, String> {
        let mut out = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            let Some(mesh) = n.mesh else { continue };
            let (names, rest) = glb.morphs(i, mesh);
            let used = face::targets(&names);
            if used.is_empty() {
                continue;
            }
            let worn = match glb.skin_of(i)? {
                Some((joints, _)) => joints.iter().any(|&j| self.under(body, j)),
                None => false,
            };
            if worn || self.under(body, i) {
                out.push(Morphs {
                    node: i,
                    head,
                    rest,
                    used,
                });
            }
        }
        Ok(out)
    }

    /// Has a face turn to something from when to when.
    fn watch(
        &mut self,
        glb: &Glb,
        h: usize,
        w: &Watch,
        (from, to): (f64, f64),
        (name, dir, zup): (&str, Option<V3>, bool),
    ) -> Result<(), String> {
        let head = self.faces.nodes.iter().find(|n| n.part == Part::Head(h));
        let Some(head) = head.map(|n| n.node) else {
            return Err(format!(
                "'{name}' has no head to turn; name it: figür ...: kafa=kafa"
            ));
        };
        let sight = match w {
            Watch::Point(p) => Sight::Point(to_file(*p, zup)),
            Watch::Way(left, up) => Sight::Way(*left, *up),
            Watch::Around => Sight::Around,
            Watch::Thing(n) => {
                let i = find_node(&self.nodes, n)?;
                if self.under(head, i) {
                    return Err(format!("'{name}' cannot look at itself"));
                }
                let mid = hold::size(glb, &self.nodes, i).map_or([0.0; 3], |s| s.mid);
                Sight::Node(i, mid)
            }
        };
        let eyes = |n: &FaceNode| {
            n.part == Part::EyeBone(h) || matches!(n.part, Part::Eye(x, _) if x == h)
        };
        if !self.faces.nodes.iter().any(eyes) {
            let world = rig::world(&self.nodes);
            let bones = rig::joints(glb, self.nodes.len());
            let mine = (0..self.nodes.len()).filter(|&i| bones[i] && self.under(head, i));
            for i in mine.collect::<Vec<_>>() {
                if is_eye(&self.nodes[i]) {
                    let made =
                        self.face_node(glb, &world, i, Part::EyeBone(h), front_of(dir, zup))?;
                    self.faces.nodes.push(made);
                }
            }
        }
        let all = &mut self.faces.heads[h].gaze.at;
        all.push((from, to, sight));
        Ok(())
    }

    /// Works out how a head and its eyes turn to what they look at, as that and the figure move:
    /// the eyes first, the head after them, and no further than a neck goes.
    fn follow_with_eyes(&mut self, h: usize) {
        if self.faces.heads[h].gaze.at.is_empty() {
            return;
        }
        let nodes = &self.faces.nodes;
        let head = nodes.iter().find(|n| n.part == Part::Head(h));
        let head = head.expect("checked by watch");
        let eyes: Vec<&FaceNode> = nodes
            .iter()
            .filter(|n| n.part == Part::EyeBone(h) || matches!(n.part, Part::Eye(x, _) if x == h))
            .collect();
        let up = self.nodes[head.node].parent;
        let world = rig::world(&self.nodes);
        // Between the eyes, as the head sees it.
        let between = {
            let at = |e: &&FaceNode| {
                let p = self.nodes[e.node].parent.map_or(M_ID, |p| world[p]);
                m_point(&p, e.mid)
            };
            let n = eyes.len() as f64;
            let sum = eyes.iter().map(at).fold([0.0; 3], add);
            let back = m_inverse(&world[head.node]).unwrap_or(M_ID);
            let there = m_point(&back, scale(sum, 1.0 / n.max(1.0)));
            if eyes.is_empty() {
                [0.0; 3]
            } else {
                there
            }
        };
        let every = (self.duration / 20_000.0).max(1.0 / 60.0);
        let steps = (self.duration / every).ceil() as usize;
        let [above, _, _] = head.axes;
        let mut turns = Vec::with_capacity(steps + 1);
        // The whole gaze, and the head's share: to the side, up.
        let mut whole = [(0.0, 0.0); 2];
        let mut neck = [(0.0, 0.0); 2];
        for k in 0..=steps {
            let t = (k as f64 * every).min(self.duration);
            let at = self.faces.heads[h].gaze.at.iter().rev();
            let seen = at.filter(|g| g.0 <= t + 1e-9 && (t < g.1 || g.1 > self.duration - 1e-9));
            let place = self.moved_at(head.node, t);
            let now = head.faces(place.1);
            let to = seen
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(from, to, s)| {
                    let there = match s {
                        Sight::Way(left, high) => return [*left - now.0, *high - now.1],
                        Sight::Around => return around((t - from) / (to - from), to - from),
                        Sight::Point(p) => *p,
                        Sight::Node(i, mid) => m_point(&self.world_of(*i, t), *mid),
                    };
                    let frame = up.map_or(M_ID, |p| self.world_of(p, t));
                    let here = m_point(&m_mul(&frame, &m_trs(place.0, place.1, place.2)), between);
                    let back = m_inverse(&frame).unwrap_or(M_ID);
                    let d = norm(m_dir(&back, sub(there, here)));
                    let (left, high) = head.way(d);
                    if left.abs() > 115.0 || dot(d, above).abs() > 0.97 {
                        return [0.0; 2]; // behind it, or right overhead
                    }
                    let most = |k: usize, x: f64| {
                        let m = NECK[k] + if eyes.is_empty() { 0.0 } else { EYES[k] };
                        x.clamp(-m, m)
                    };
                    [most(0, left) - now.0, most(1, high) - now.1]
                });
            let to = to.unwrap_or_default();
            let mut turn = [0.0; 4];
            for c in 0..2 {
                // A glance aside is the eyes' alone.
                let rest = if eyes.is_empty() { 0.0 } else { [7.0, 5.0][c] };
                let now = [now.0, now.1][c];
                let share = to[c].signum() * (to[c].abs() - rest).max(0.0);
                let share = share.clamp((-NECK[c] - now).min(0.0), (NECK[c] - now).max(0.0));
                if k == 0 {
                    (whole[c], neck[c]) = ((to[c], 0.0), (share, 0.0));
                } else {
                    whole[c] = spring(whole[c], to[c], 32.0, every);
                    neck[c] = spring(neck[c], share, 9.0, every);
                }
                turn[c] = neck[c].0;
                turn[2 + c] = (whole[c].0 - neck[c].0).clamp(-EYES[c], EYES[c]);
            }
            turns.push(turn);
        }
        let gaze = &mut self.faces.heads[h].gaze;
        (gaze.every, gaze.turns) = (every, turns);
    }

    /// Faces go along with what their figures do: pain when struck, effort in a blow.
    fn feel(&mut self, glb: &Glb, zup: bool) -> Result<(), String> {
        let mut all = Vec::new();
        for (i, tr) in &self.tracks {
            let bone = self.links.iter().find(|l| l.body == *i && l.part == *i);
            let body = bone.map_or(*i, |l| l.bone);
            let mut segs: Vec<&Seg> = tr.moves.iter().chain(&tr.over).collect();
            segs.sort_by(|a, b| a.start.total_cmp(&b.start));
            for (k, seg) in segs.iter().enumerate() {
                let Kind::Act(a) = &seg.kind else { continue };
                let next = segs.get(k + 1).map_or(f64::INFINITY, |s| s.start);
                for &(mood, from, to, much) in face::felt_in(ACTIONS[a.action].names[0]) {
                    let part = |x: f64| seg.start + (seg.end - seg.start) * x;
                    let stays = to > 1.0;
                    let end = if stays {
                        (next + 0.3).min(self.duration + 1.0)
                    } else {
                        part(to)
                    };
                    let span = Span {
                        from: part(from),
                        to: end,
                        ease: (0.07f64.min(0.3 * (end - part(from))), 0.18),
                    };
                    // A stand-in's parts are not those of the skeleton.
                    let limbs = match bone {
                        Some(_) => Limbs::default(),
                        None => a.limbs.clone(),
                    };
                    all.push((body, limbs, a.dir, (span, mood, much)));
                }
            }
        }
        for (body, limbs, dir, felt) in all {
            let made = !limbs.eyes.is_empty() || limbs.mouth.is_some() || !limbs.brows.is_empty();
            let known = self.faces.heads.iter().any(|h| h.body == body);
            if !known && !made && self.morphs_of(glb, body, 0)?.is_empty() {
                continue;
            }
            let f = face::Face {
                doing: FaceDoing::Blink,
                side: None,
                hands: false,
                limbs,
                dir,
            };
            let h = self.head(glb, body, &f, zup)?;
            self.faces.heads[h].felt.push(felt);
        }
        Ok(())
    }

    fn face_node(
        &self,
        glb: &Glb,
        w: &[M4],
        node: usize,
        part: Part,
        front: V3,
    ) -> Result<FaceNode, String> {
        let n = &self.nodes[node];
        let into = n.parent.and_then(|p| m_inverse(&w[p])).unwrap_or(M_ID);
        let up = [0.0, 1.0, 0.0];
        let axes = [up, cross(front, up), front];
        let mut out = FaceNode {
            node,
            part,
            axes: axes.map(|a| norm(m_dir(&into, a))),
            mid: n.t,
            own: [0.0; 3],
            sides: [1, 0],
            half: [1.0; 2],
            rest: n.r,
        };
        if matches!(part, Part::JawBone(_) | Part::Head(_) | Part::EyeBone(_)) {
            return Ok(out);
        }
        let s = hold::size(glb, &self.nodes, node)
            .ok_or_else(|| format!("'{}' has no shape to move", n.name))?;
        // Its own side that comes nearest to each way.
        let nearest = |way: V3, not: Option<usize>| {
            let along = |k: &usize| {
                let mut e = [0.0; 3];
                e[*k] = 1.0;
                dot(norm(m_dir(&w[node], e)), way).abs()
            };
            let all = (0..3).filter(|k| Some(*k) != not);
            all.max_by(|a, b| along(a).total_cmp(&along(b)))
                .unwrap_or(1)
        };
        let high = nearest(up, None);
        let wide = nearest(axes[1], Some(high));
        let unit = len(m_dir(&into, up));
        out.sides = [high, wide];
        out.half = [high, wide].map(|k| (s.real[k] * unit).max(1e-9));
        out.own = s.mid;
        out.mid = m_point(&local_matrix(n), s.mid);
        Ok(out)
    }

    /// An error that helps when the face has nothing to do this with.
    fn can(&self, glb: &Glb, h: usize, f: &face::Face, node: &str) -> Result<(), String> {
        let part = |is: &dyn Fn(Part) -> bool| self.faces.nodes.iter().any(|n| is(n.part));
        let shape = |is: &dyn Fn(Chan) -> bool| {
            let mine = self.faces.morphs.iter().filter(|m| m.head == h);
            mine.flat_map(|m| &m.used).any(|u| is(u.1))
        };
        let (ok, what, parts, shapes) = match f.doing {
            FaceDoing::Blink => (
                part(&|p| matches!(p, Part::Eye(x, _) if x == h))
                    || shape(&|c| matches!(c, Chan::Blink(_))),
                "eyes to shut",
                "gözler=sol_goz sag_goz",
                "blink, eyeBlinkLeft/eyeBlinkRight",
            ),
            FaceDoing::Talk(_) => (
                part(&|p| p == Part::Mouth(h) || p == Part::Jaw(h) || p == Part::JawBone(h))
                    || shape(&|c| matches!(c, Chan::Open | Chan::Jaw)),
                "mouth to open",
                "ağız=agiz",
                "jawOpen, mouthOpen, viseme_aa, or a bone called jaw",
            ),
            FaceDoing::Mood(k) if k >= PAIN => (
                part(&|p| matches!(p, Part::Eye(x, _) if x == h))
                    || shape(&|c| matches!(c, Chan::Blink(_))),
                "eyes to shut",
                "gözler=sol_goz sag_goz",
                "blink, eyeBlinkLeft/eyeBlinkRight",
            ),
            FaceDoing::Mood(k) => (
                part(&|p| matches!(p, Part::Eye(x, _) | Part::Brow(x, _) if x == h))
                    || part(&|p| p == Part::Mouth(h))
                    || shape(&|c| c == Chan::Mood(k)),
                "face to make that with",
                "gözler=.. .., kaşlar=.. .., ağız=..",
                [
                    "happy, smile, mouthSmile",
                    "angry, browDown",
                    "sad, mouthFrown",
                    "surprised, eyeWide",
                ][k],
            ),
            FaceDoing::Hand(_) | FaceDoing::Watch(_) | FaceDoing::Stance(_) => return Ok(()),
        };
        if ok {
            return Ok(());
        }
        let mut has: Vec<String> = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            has.extend(n.mesh.map(|m| glb.morphs(i, m).0).unwrap_or_default());
        }
        has.dedup();
        let has = match has.len() {
            0 => "this file has no such shapes".to_string(),
            _ => format!("this file has: {}", has[..has.len().min(20)].join(", ")),
        };
        Err(format!(
            "'{}' has no {what}; name its parts (figür ...: {parts}), or give the model a shape (blend shape) named {shapes}; {has}",
            script_name(&f.limbs, node)
        ))
    }
}

/// Looks to one side, then the other, and ahead again, so it fits before and after anything; over
/// a longer time again and again.
fn around(u: f64, seconds: f64) -> [f64; 2] {
    let n = (seconds / 4.4).round().max(1.0);
    match (u.clamp(0.0, 1.0) * n).fract() {
        x if x < 0.06 => [0.0, 0.0],
        x if x < 0.34 => [46.0, 3.0],
        x if x < 0.42 => [12.0, -4.0],
        x if x < 0.74 => [-50.0, 5.0],
        _ => [0.0, 0.0],
    }
}

fn is_eye(n: &Node) -> bool {
    let words = rig::words(&n.name);
    let has = |all: &[&str]| words.iter().any(|w| all.contains(&w.as_str()));
    has(&["eye", "eyes", "eyeball", "goz", "göz"])
        && !has(&[
            "lid", "brow", "target", "end", "ik", "ctrl", "look", "lash", "kapak",
        ])
        && rig::side(&words).is_some()
        && n.mesh.is_none()
}

/// What the script calls a figure.
fn script_name<'a>(limbs: &'a Limbs, node: &'a str) -> &'a str {
    limbs.called.as_deref().unwrap_or(node)
}

fn is_jaw(n: &Node) -> bool {
    let words = rig::words(&n.name);
    let has = |w: &str| ["jaw", "cene", "çene", "mandible"].contains(&w);
    // `jaw.L` and the like are helpers of a face rig, not the jaw itself.
    words.iter().any(|w| has(w)) && rig::side(&words).is_none() && n.mesh.is_none()
}

impl Plan {
    /// Closes the fingers of a hand in some way for a while, if it has any.
    pub(super) fn close_hand(
        &mut self,
        body: usize,
        side: usize,
        (from, to): (f64, f64),
        how: &Shape,
    ) {
        self.finger_nodes(body, None);
        let span = Span::new(from, to, 0.22, self.duration);
        let hands = self.faces.hands.iter_mut();
        for h in hands.filter(|h| h.body == body && h.fingers.side == side) {
            h.spans.iter_mut().for_each(|s| s.0.meets(&span));
            h.spans.push((span, how.clone()));
        }
    }
}
