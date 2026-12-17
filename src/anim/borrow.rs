// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `oyna`: a figure plays a clip recorded for another model. Both bodies are measured at rest;
//! then every part turns as its like did from the same stance, the body goes as far as its legs
//! are long, and the feet come down where the other's did, so they do not slide.

use super::{find_node, joint, node_bounds, short, Plan};
use crate::glb::{Glb, Node};
use crate::lang::{Kind, Limbs, Play, Script};
use crate::math::*;
use crate::rig;
use serde_json::json;
use std::collections::HashMap;

mod beast;
use beast::Beast;

/// A file with clips to borrow.
struct Source {
    nodes: Vec<Node>,
    clips: Vec<Clip>,
    kin: Kin,
}

/// Whose clips they are.
enum Kin {
    Two(Body),
    Four(Beast),
}

struct Clip {
    name: String,
    long: f64,
    /// Node; what of it: 0 place, 1 turn, 2 size; keys.
    channels: Vec<(usize, usize, Keys)>,
}

struct Keys {
    times: Vec<f64>,
    values: Vec<f64>,
    wide: usize,
    step: bool,
    cubic: bool,
}

/// A leg that can be turned to have its foot somewhere, its points as they are at rest in the
/// nodes' own frames.
pub(super) struct Reach {
    pub upper: usize,
    pub top: V3,
    pub lower: Option<(usize, V3)>,
    pub foot: Option<usize>,
    /// What the foot is on, and where.
    pub holds: usize,
    pub own: V3,
    /// Which way it folds, in the scene.
    pub out: V3,
}

/// A figure's body and legs.
pub(super) struct Measured {
    pub body: usize,
    pub front: V3,
    pub high: f64,
    pub legs: Vec<Reach>,
    /// From the hips up to the head: each turns a little when it looks aside, about a point of
    /// its own.
    pub upper: Vec<(usize, V3)>,
    /// How many of them are below the arms.
    pub spine: usize,
    /// Left and right, with the hands; none on four legs.
    pub arms: Vec<Grasp>,
    /// Everything at rest in the scene.
    pub rest: Vec<M4>,
}

/// An arm, its points where they are at rest in the scene.
pub(super) struct Grasp {
    pub upper: usize,
    pub lower: Option<usize>,
    pub hand: Option<usize>,
    pub top: V3,
    pub mid: V3,
    pub tip: V3,
    /// Along the hand, out of its palm, and what it holds on to.
    pub along: V3,
    pub palm: V3,
    pub hold: V3,
    pub fingers: bool,
}

pub(super) fn measure(
    glb: &Glb,
    nodes: &[Node],
    body: &str,
    limbs: &Limbs,
) -> Result<Measured, String> {
    let own = |w: &[M4], i: usize, p: V3| m_point(&m_inverse(&w[i]).unwrap_or(M_ID), p);
    if limbs.four {
        let b = Beast::measure(glb, nodes, body, limbs)?;
        return Ok(Measured {
            body: b.body,
            front: b.front,
            high: b.high(),
            legs: b.reaches(),
            upper: b.upper(),
            spine: 0,
            arms: Vec::new(),
            rest: b.world,
        });
    }
    let b = Body::measure(glb, nodes, body, limbs)?;
    let w = &b.world;
    let legs = b.legs.iter().map(|l| {
        let holds = l.end.unwrap_or(l.last());
        Reach {
            upper: l.upper,
            top: own(w, l.upper, l.top),
            lower: l.lower.map(|i| (i, own(w, i, l.mid))),
            foot: l.end,
            holds,
            own: own(w, holds, l.tip),
            out: b.front,
        }
    });
    Ok(Measured {
        body: b.hips,
        front: b.front,
        high: b.legs[0].long(),
        legs: legs.collect(),
        spine: b.spine.len(),
        arms: b.grasps(),
        rest: b.world.clone(),
        upper: b
            .spine
            .iter()
            .chain(&b.neck)
            .chain(&b.head)
            .map(|&i| {
                let joint = b.joints.iter().find(|j| j.0 == i);
                (i, joint.map_or([0.0; 3], |j| own(w, i, j.1)))
            })
            .collect(),
    })
}

/// The clips lent to a script's figures, by file.
#[derive(Default)]
pub(crate) struct Lent(HashMap<String, Source>);

/// A node, whether its place changes as well as its turn, and where it is at each time.
pub(super) type Moves = (usize, bool, Vec<(V3, Q)>);

/// A figure playing a borrowed clip: what its nodes do, moment by moment.
#[derive(Default)]
pub(super) struct Played {
    body: usize,
    /// What hair and capes do not go through: the body, its head and legs.
    solid: Vec<usize>,
    name: String,
    plays: usize,
    times: Vec<f64>,
    nodes: Vec<Moves>,
}

impl Keys {
    fn at(&self, t: f64, turn: bool) -> Vec<f64> {
        let n = self.wide;
        // A cubic key has a slope on either side of its value.
        let value = |k: usize, part: usize| -> &[f64] {
            match self.cubic {
                true => &self.values[(3 * k + part) * n..][..n],
                false => &self.values[k * n..][..n],
            }
        };
        let last = self.times.len() - 1;
        let k = self.times.partition_point(|x| *x <= t);
        if k == 0 {
            return value(0, 1).to_vec();
        }
        if k > last || self.step {
            return value((k - 1).min(last), 1).to_vec();
        }
        let long = self.times[k] - self.times[k - 1];
        let u = (t - self.times[k - 1]) / long.max(1e-9);
        let (a, b) = (value(k - 1, 1), value(k, 1));
        if self.cubic {
            let (out, into) = (value(k - 1, 2), value(k, 0));
            let (u2, u3) = (u * u, u * u * u);
            let w = [
                2.0 * u3 - 3.0 * u2 + 1.0,
                (u3 - 2.0 * u2 + u) * long,
                3.0 * u2 - 2.0 * u3,
                (u3 - u2) * long,
            ];
            return (0..n)
                .map(|c| w[0] * a[c] + w[1] * out[c] + w[2] * b[c] + w[3] * into[c])
                .collect();
        }
        if turn && n == 4 {
            return q_lerp([a[0], a[1], a[2], a[3]], [b[0], b[1], b[2], b[3]], u).to_vec();
        }
        a.iter().zip(b).map(|(a, b)| a + (b - a) * u).collect()
    }
}

/// The clips of a file.
fn clips(glb: &Glb, nodes: usize) -> Result<Vec<Clip>, String> {
    let mut out = Vec::new();
    for (i, a) in (glb.json["animations"].as_array().into_iter().flatten()).enumerate() {
        let mut channels = Vec::new();
        let mut long = 0.0f64;
        for c in a["channels"].as_array().into_iter().flatten() {
            let Some(node) = c["target"]["node"].as_u64().map(|n| n as usize) else {
                continue;
            };
            let what = match c["target"]["path"].as_str() {
                Some("translation") => 0,
                Some("rotation") => 1,
                Some("scale") => 2,
                _ => continue,
            };
            let s = &a["samplers"][c["sampler"].as_u64().unwrap_or(0) as usize];
            let (Some(input), Some(output)) = (s["input"].as_u64(), s["output"].as_u64()) else {
                return Err(format!("animation {i} is broken"));
            };
            let wide = if what == 1 { 4 } else { 3 };
            let keys = Keys {
                times: glb.accessor_f32(input as usize, 1)?,
                values: glb.accessor_f32(output as usize, wide)?,
                wide,
                step: s["interpolation"] == "STEP",
                cubic: s["interpolation"] == "CUBICSPLINE",
            };
            let each = if keys.cubic { 3 * wide } else { wide };
            let whole = keys.values.len() >= keys.times.len() * each;
            if node >= nodes || keys.times.is_empty() || !whole {
                return Err(format!("animation {i} is broken"));
            }
            long = long.max(keys.times[keys.times.len() - 1]);
            channels.push((node, what, keys));
        }
        out.push(Clip {
            name: a["name"].as_str().unwrap_or_default().to_string(),
            // Kept in fewer digits than these: 0.7, not 0.699999988.
            long: (long * 1e5).round() / 1e5,
            channels,
        });
    }
    Ok(out)
}

/// Names and lengths of the clips of a `.glb`.
pub(crate) fn clip_names(glb: &Glb) -> Vec<(String, f64)> {
    let n = glb.json["nodes"].as_array().map_or(0, Vec::len);
    let all = clips(glb, n).unwrap_or_default();
    all.into_iter().map(|c| (c.name, c.long)).collect()
}

/// Files that the script's `oyna` lines name.
pub(crate) fn files(script: &Script) -> Vec<String> {
    let all = script.clips.iter().flat_map(|(_, c)| &c.motions);
    let mut out: Vec<String> = Vec::new();
    for m in script.motions.iter().chain(all) {
        if let Kind::Play(p) = &m.kind {
            if !out.contains(&p.file) {
                out.push(p.file.clone());
            }
        }
    }
    out
}

/// Reads what the script's `oyna` lines borrow, and says how long each takes.
pub(crate) fn lend(script: &mut Script, files: &[(String, Vec<u8>)]) -> Result<Lent, String> {
    let mut lent = Lent::default();
    let figures: Vec<String> = script.figures.iter().map(|f| f.1.clone()).collect();
    let clips = script.clips.iter_mut().map(|(_, c)| &mut c.motions);
    for motions in clips.chain([&mut script.motions]) {
        let beside: Vec<(String, usize)> = motions
            .iter()
            .filter(|m| !matches!(m.kind, Kind::Face(_)))
            .map(|m| (m.node.clone(), m.line))
            .collect();
        for m in motions {
            let Kind::Play(p) = &mut m.kind else { continue };
            let at = |e: String| format!("line {}: {e}", m.line);
            if !figures.contains(&m.node) {
                return Err(at(format!(
                    "oyna/play needs to know the parts of '{}'; add a line like  figür adam: otomatik  and write  adam: oyna ...",
                    m.node
                )));
            }
            if beside.iter().any(|b| b.0 == m.node && b.1 != m.line) {
                return Err(at(
                    "a borrowed clip moves the whole figure; write its other moves in a klip of their own (faces, hands and sarkan can stay)".into(),
                ));
            }
            if !lent.0.contains_key(&p.file) {
                let file = files.iter().find(|f| f.0 == p.file);
                let bytes = &file
                    .ok_or_else(|| at(format!("cannot read '{}'", p.file)))?
                    .1;
                let source = Source::read(bytes).map_err(|e| at(format!("{}: {e}", p.file)))?;
                lent.0.insert(p.file.clone(), source);
            }
            let source = &lent.0[&p.file];
            let k = source.choose(p).map_err(at)?;
            let clip = &source.clips[k];
            p.which = k;
            let (from, to) = p.cut.unwrap_or((0.0, clip.long));
            if from >= clip.long {
                return Err(at(format!("that clip is only {:.2} s long", clip.long)));
            }
            p.cut = Some((from, to.min(clip.long)));
            let long = (to.min(clip.long) - from).max(1e-3) / p.speed;
            m.end = m.end.or(Some(m.start + long));
        }
    }
    Ok(lent)
}

impl Source {
    fn read(bytes: &[u8]) -> Result<Source, String> {
        if crate::fbx::is(bytes) {
            // Of the ways it may stand at rest, the one that stands straightest.
            let all = crate::fbx::read(bytes)?.into_iter().map(Source::of);
            let all: Vec<_> = all.collect();
            let best = |a: &Result<Source, String>| match a {
                Ok(Source {
                    kin: Kin::Two(b), ..
                }) => b.upright(),
                Ok(_) => f64::MIN,
                Err(_) => f64::NEG_INFINITY,
            };
            let all = all.into_iter().rev(); // between equals, as it is saved
            return all
                .max_by(|a, b| best(a).total_cmp(&best(b)))
                .unwrap_or(Err("is empty".into()));
        }
        if !bytes.starts_with(b"glTF") {
            return Err("only .glb and .fbx files can be played from".into());
        }
        Source::of(Glb::parse(bytes)?)
    }

    fn of(glb: Glb) -> Result<Source, String> {
        let nodes = glb.nodes()?;
        let clips = clips(&glb, nodes.len())?;
        if !clips.iter().any(|c| !c.channels.is_empty()) {
            return Err("has no animation in it".into());
        }
        let (body, limbs) = rig::find_lender(&glb, &nodes)?;
        let kin = match limbs.four {
            true => Kin::Four(Beast::measure(&glb, &nodes, &body, &limbs)?),
            false => Kin::Two(Body::measure(&glb, &nodes, &body, &limbs)?),
        };
        Ok(Source { nodes, clips, kin })
    }

    fn choose(&self, p: &Play) -> Result<usize, String> {
        let list = || {
            let all = self.clips.iter();
            let all = all.map(|c| format!("\"{}\" ({:.1} s)", c.name, c.long));
            all.collect::<Vec<_>>().join(", ")
        };
        if let Some(name) = &p.clip {
            let same = |c: &Clip| {
                let plain = |s: &str| crate::lang::fold(s.trim_end_matches("_loop"));
                plain(&c.name) == plain(name)
            };
            let exact = self.clips.iter().position(|c| c.name == *name);
            let k = exact.or_else(|| self.clips.iter().position(same));
            return k
                .ok_or_else(|| format!("'{}' has no clip \"{name}\"; it has {}", p.file, list()));
        }
        // A pose held for a moment is not what is meant.
        let mut real = self.clips.iter().enumerate().filter(|c| c.1.long > 0.1);
        match (real.next(), real.next()) {
            (Some((k, _)), None) => Ok(k),
            (None, _) => Ok(0),
            _ => Err(format!(
                "'{}' has several clips; say which: oyna \"{}\" \"{}\" (it has {})",
                p.file,
                p.file,
                self.clips[0].name,
                list()
            )),
        }
    }

    /// Where everything is at `t`.
    fn world(&self, clip: &Clip, t: f64) -> Vec<M4> {
        let mut now: Vec<(V3, Q, V3)> = self.nodes.iter().map(|n| (n.t, n.r, n.s)).collect();
        for (node, what, keys) in &clip.channels {
            let v = keys.at(t, *what == 1);
            match what {
                0 => now[*node].0 = [v[0], v[1], v[2]],
                1 => now[*node].1 = q_norm([v[0], v[1], v[2], v[3]]),
                _ => now[*node].2 = [v[0], v[1], v[2]],
            }
        }
        worlds(&self.nodes, &|i| m_trs(now[i].0, now[i].1, now[i].2))
    }
}

/// Places in the scene out of places in the parent, parents first.
pub(super) fn worlds(nodes: &[Node], local: &dyn Fn(usize) -> M4) -> Vec<M4> {
    let mut out: Vec<Option<M4>> = vec![None; nodes.len()];
    for i in 0..nodes.len() {
        let mut way = vec![i];
        while let Some(p) = nodes[way[way.len() - 1]].parent {
            if out[p].is_some() {
                break;
            }
            way.push(p);
        }
        for &k in way.iter().rev() {
            let up = nodes[k].parent.and_then(|p| out[p]).unwrap_or(M_ID);
            out[k].get_or_insert_with(|| m_mul(&up, &local(k)));
        }
    }
    out.into_iter().map(|m| m.unwrap_or(M_ID)).collect()
}

/// A limb: its two pieces, the hand or foot and the toes, and where it begins, folds and ends.
struct Limb {
    upper: usize,
    lower: Option<usize>,
    end: Option<usize>,
    toe: Option<usize>,
    /// A foot kept apart from the leg in the skeleton.
    apart: bool,
    top: V3,
    mid: V3,
    tip: V3,
    /// The corners of a part with no foot of its own, which stand on the ground.
    sole: Vec<V3>,
}

impl Limb {
    fn long(&self) -> f64 {
        len(sub(self.mid, self.top)) + len(sub(self.tip, self.mid))
    }

    fn last(&self) -> usize {
        self.lower.unwrap_or(self.upper)
    }
}

/// A two-legged body, measured at rest in the scene.
struct Body {
    world: Vec<M4>,
    hips: usize,
    /// Where the hips turn.
    middle: V3,
    spine: Vec<usize>,
    neck: Vec<usize>,
    head: Option<usize>,
    /// Between the spine and each arm.
    collars: [Vec<usize>; 2],
    legs: Vec<Limb>,
    arms: Vec<Limb>,
    hands: Vec<rig::Fingers>,
    front: V3,
    /// Where the neck and head turn, if they are parts.
    joints: Vec<(usize, V3)>,
    /// Made of bones; else of parts, which turn about their joints.
    bones: bool,
}

pub(super) fn origin(m: &M4) -> V3 {
    [m[12], m[13], m[14]]
}

fn turn(m: &M4) -> Q {
    m_decompose(m).1
}

fn back(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}

fn parents_first(nodes: &[Node]) -> Vec<usize> {
    let deep = |mut i: usize| {
        let mut n = 0;
        while let Some(p) = nodes[i].parent {
            (i, n) = (p, n + 1);
        }
        n
    };
    let mut order: Vec<usize> = (0..nodes.len()).collect();
    order.sort_by_key(|&i| (deep(i), i));
    order
}

/// The nodes between one and another that it hangs from, from the top; none if it does not.
fn way_to(nodes: &[Node], from: usize, top: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = from;
    while let Some(p) = nodes[i].parent.filter(|&p| p != top) {
        out.push(p);
        i = p;
    }
    out.reverse();
    if nodes[i].parent == Some(top) {
        out
    } else {
        Vec::new()
    }
}

/// Where a bone or part turns, in the scene.
fn pivot(glb: &Glb, nodes: &[Node], world: &[M4], bones: bool, i: usize) -> Result<V3, String> {
    if bones {
        return Ok(origin(&world[i]));
    }
    let (lo, hi) = node_bounds(glb, nodes, i)
        .ok_or_else(|| format!("'{}' has no shape to measure", nodes[i].name))?;
    let mid = scale(add(lo, hi), 0.5);
    let at = joint(glb, nodes, i).unwrap_or([mid[0], hi[1], mid[2]]);
    Ok(m_point(&nodes[i].parent.map_or(M_ID, |p| world[p]), at))
}

/// The end of a part that is furthest from where it turns.
fn far_end(glb: &Glb, nodes: &[Node], world: &[M4], i: usize, from: V3) -> V3 {
    let Some((lo, hi)) = node_bounds(glb, nodes, i) else {
        return from;
    };
    let frame = nodes[i].parent.map_or(M_ID, |p| world[p]);
    let mid = scale(add(lo, hi), 0.5);
    let ends = (0..6).map(|k| {
        let mut p = mid;
        p[k / 2] = if k % 2 == 0 { lo[k / 2] } else { hi[k / 2] };
        m_point(&frame, p)
    });
    ends.max_by(|a, b| len(sub(*a, from)).total_cmp(&len(sub(*b, from))))
        .unwrap_or(from)
}

/// The corners of the box around a part.
fn corners(glb: &Glb, nodes: &[Node], world: &[M4], i: usize) -> Vec<V3> {
    let Some((lo, hi)) = node_bounds(glb, nodes, i) else {
        return Vec::new();
    };
    let frame = nodes[i].parent.map_or(M_ID, |p| world[p]);
    let corner = |k: usize| {
        let of = |c: usize| if k >> c & 1 == 0 { lo[c] } else { hi[c] };
        m_point(&frame, [of(0), of(1), of(2)])
    };
    (0..8).map(corner).collect()
}

impl Body {
    fn measure(glb: &Glb, nodes: &[Node], body: &str, limbs: &Limbs) -> Result<Body, String> {
        if limbs.legs.is_empty() {
            return Err("has no legs that are named".into());
        }
        let world = rig::world(nodes);
        let find = |n: &String| find_node(nodes, n);
        let hips = find_node(nodes, body)?;
        let bones = nodes[find(&limbs.legs[0])?].mesh.is_none()
            && node_bounds(glb, nodes, find(&limbs.legs[0])?).is_none();
        // A part's joint, and its far end.
        let top = |i: usize| pivot(glb, nodes, &world, bones, i);
        let far = |i: usize, from: V3| far_end(glb, nodes, &world, i, from);
        let limb = |upper: &String, lower: Option<&String>, leg: bool| -> Result<Limb, String> {
            let upper = find(upper)?;
            let lower = lower.map(find).transpose()?;
            let last = lower.unwrap_or(upper);
            let from = top(upper)?;
            let mut l = Limb {
                upper,
                lower,
                end: None,
                toe: None,
                apart: false,
                top: from,
                mid: from,
                tip: from,
                sole: Vec::new(),
            };
            if bones {
                let (end, toe, apart) = rig::limb_end(nodes, upper, last, leg);
                (l.end, l.toe, l.apart) = (end, toe, apart);
            }
            let fold = lower.map(top).transpose()?;
            l.tip = match l.end {
                Some(e) => origin(&world[e]),
                None if bones => match fold {
                    Some(k) => add(k, sub(k, from)),
                    None => add(from, [0.0, -0.1, 0.0]),
                },
                None => far(last, fold.unwrap_or(from)),
            };
            if !bones && leg {
                l.sole = corners(glb, nodes, &world, last);
            }
            l.mid = fold.unwrap_or(scale(add(from, l.tip), 0.5));
            Ok(l)
        };
        let all = |uppers: &[String], lowers: &[String], leg: bool| {
            let each = uppers.iter().enumerate();
            each.map(|(k, u)| limb(u, lowers.get(k), leg))
                .collect::<Result<Vec<_>, _>>()
        };
        let legs = all(&limbs.legs, &limbs.knees, true)?;
        let arms = all(&limbs.arms, &limbs.elbows, false)?;
        // From a node up to the hips, without either.
        let way = |from: usize| way_to(nodes, from, hips);
        let head = limbs.head.as_ref().map(find).transpose()?;
        let mut spine = match head {
            Some(h) => way(h),
            None => arms.first().map(|a| way(a.upper)).unwrap_or_default(),
        };
        let necks = |i: &usize| {
            let words = rig::words(&nodes[*i].name);
            words.iter().any(|w| w == "neck" || w == "boyun")
        };
        let split = spine.iter().position(necks).unwrap_or(spine.len());
        let mut neck = spine.split_off(split);
        if let (Some(n), true) = (&limbs.neck, neck.is_empty()) {
            let n = find(n)?;
            neck.extend((Some(n) != head).then_some(n));
        }
        // The chest is the last the arms hang from; what comes after it belongs to the neck.
        if let Some(a) = arms.first() {
            let up = way(a.upper);
            let shared = spine.iter().take_while(|i| up.contains(i)).count();
            if shared > 0 {
                let mut rest = spine.split_off(shared);
                rest.append(&mut neck);
                neck = rest;
            }
        }
        let mut collars: [Vec<usize>; 2] = Default::default();
        for (c, a) in collars.iter_mut().zip(&arms) {
            *c = way(a.upper);
            c.retain(|i| !spine.contains(i));
        }
        let [l, r] = legs.as_slice() else {
            return Err("has no two legs".into());
        };
        let middle = match bones {
            true => origin(&world[hips]),
            false => scale(add(l.top, r.top), 0.5),
        };
        let front = rig::towards(cross([0.0, 1.0, 0.0], sub(r.top, l.top)));
        let hands = match bones {
            true => rig::fingers(nodes, &world, hips),
            false => Vec::new(),
        };
        let tops = neck.iter().chain(&head).filter(|_| !bones);
        let joints = tops.map(|&i| Ok((i, top(i)?)));
        let joints = joints.collect::<Result<Vec<_>, String>>()?;
        if len(front) < 0.5 || l.long() < 1e-9 {
            return Err("has legs that cannot be measured at rest".into());
        }
        Ok(Body {
            hips,
            middle,
            spine,
            neck,
            head,
            collars,
            legs,
            arms,
            hands,
            front,
            joints,
            bones,
            world,
        })
    }

    /// How much it looks like a figure standing for its skin to be put on: legs straight down,
    /// head up, and one side like the other.
    fn upright(&self) -> f64 {
        let way = |l: &Limb| [norm(sub(l.mid, l.top)), norm(sub(l.tip, l.mid))];
        let mut sum: f64 = self.legs.iter().flat_map(way).map(|d| -d[1]).sum();
        if let Some(h) = self.head {
            sum += norm(sub(origin(&self.world[h]), self.middle))[1];
        }
        let across = cross(self.front, [0.0, 1.0, 0.0]);
        let mirrored = |v: V3| sub(v, scale(across, 2.0 * dot(v, across)));
        for pair in [&self.legs, &self.arms] {
            if let [l, r] = pair.as_slice() {
                let both = way(l).into_iter().zip(way(r));
                sum += both.map(|(l, r)| dot(mirrored(l), r)).sum::<f64>();
            }
        }
        sum
    }

    fn grasps(&self) -> Vec<Grasp> {
        let one = |(k, l): (usize, &Limb)| {
            let along = norm(sub(l.tip, l.mid));
            // Hanging down, palms face the legs; that is where they face however it stands.
            let across = cross(self.front, [0.0, 1.0, 0.0]);
            let inward = scale(across, if k == 0 { 1.0 } else { -1.0 });
            let palm = q_rot(back(rig::turn_to(along, [0.0, -1.0, 0.0])), inward);
            let mut g = Grasp {
                upper: l.upper,
                lower: l.lower,
                hand: l.end,
                top: l.top,
                mid: l.mid,
                tip: l.tip,
                along,
                palm,
                hold: match l.end {
                    Some(_) => add(l.tip, scale(along, 0.1 * self.legs[0].long())),
                    None => l.tip,
                },
                fingers: false,
            };
            if let (Some(f), true) = (self.hands.iter().find(|h| h.side == k), l.end.is_some()) {
                (g.along, g.palm, g.hold, g.fingers) = (f.along, f.palm, f.hold, true);
            }
            g
        };
        self.arms.iter().enumerate().map(one).collect()
    }

    fn rest(&self, i: usize) -> Q {
        turn(&self.world[i])
    }

    /// The feet, as `ground_speed` wants them.
    fn feet(&self) -> Vec<(usize, V3, f64, f64)> {
        let one = |l: &Limb| {
            let i = l.end.unwrap_or(l.last());
            let own = m_inverse(&self.world[i]).unwrap_or(M_ID);
            (i, m_point(&own, l.tip), l.tip[1], l.long())
        };
        self.legs.iter().map(one).collect()
    }
}

/// How a part is turned: as far between two of the other's as `u`, after being brought to the
/// stance the other was made in.
struct Drive {
    node: usize,
    from: (usize, usize, f64),
    stance: Q,
}

/// Those of `mine` along the chain `theirs`, which its first one only leads up to.
fn along(mine: &[usize], theirs: &[usize], whole: usize, out: &mut Vec<Drive>) {
    for (j, &node) in mine.iter().enumerate() {
        let x = (j + 1) as f64 / whole as f64 * (theirs.len() - 1) as f64;
        let k = (x.floor() as usize).min(theirs.len() - 1);
        let next = (k + 1).min(theirs.len() - 1);
        out.push(Drive {
            node,
            from: (theirs[k], theirs[next], x - k as f64),
            stance: QI,
        });
    }
}

/// The turn that takes one pair of directions to another.
fn frame_turn(a: (V3, V3), b: (V3, V3)) -> Q {
    let first = rig::turn_to(a.0, b.0);
    let flat = |v: V3| norm(sub(v, scale(norm(b.0), dot(v, norm(b.0)))));
    let (x, y) = (flat(q_rot(first, a.1)), flat(b.1));
    let angle = dot(cross(x, y), norm(b.0)).atan2(dot(x, y)).to_degrees();
    q_mul(q_axis_angle(b.0, angle), first)
}

/// Which parts of `to` follow which of `from`. `c` turns the one's front to the other's.
fn pair_up(from: &Body, to: &Body, c: Q) -> Vec<Drive> {
    let mut out = Vec::new();
    let mut torso = vec![from.hips];
    torso.extend(&from.spine);
    let chest = torso[torso.len() - 1];
    out.push(Drive {
        node: to.hips,
        // A body in one piece leans more like a chest than like hips.
        from: match to.spine.is_empty() {
            true => (from.hips, chest, 0.7),
            false => (from.hips, from.hips, 0.0),
        },
        stance: QI,
    });
    along(&to.spine, &torso, to.spine.len(), &mut out);
    let mut above = vec![chest];
    above.extend(&from.neck);
    above.extend(from.head);
    along(&to.neck, &above, to.neck.len() + 1, &mut out);
    let top = above[above.len() - 1];
    out.extend(to.head.map(|node| Drive {
        node,
        from: (top, top, 0.0),
        stance: QI,
    }));
    for (mine, theirs) in to.collars.iter().zip(&from.collars) {
        let mut all = vec![chest];
        all.extend(theirs);
        along(mine, &all, mine.len(), &mut out);
    }
    let lined = |a: V3, b: V3| rig::turn_to(a, q_rot(c, b));
    for (mine, theirs, leg) in [(&to.legs, &from.legs, true), (&to.arms, &from.arms, false)] {
        for (side, (m, t)) in mine.iter().zip(theirs.iter()).enumerate() {
            let whole = (sub(m.tip, m.top), sub(t.tip, t.top));
            let mut add_one = |node: usize, like: usize, stance: Q| {
                out.push(Drive {
                    node,
                    from: (like, like, 0.0),
                    stance,
                })
            };
            let mut last = match m.lower.and(t.lower) {
                Some(_) => lined(sub(m.mid, m.top), sub(t.mid, t.top)),
                None => lined(whole.0, whole.1),
            };
            add_one(m.upper, t.upper, last);
            if let Some(l) = m.lower {
                if t.lower.is_some() {
                    last = lined(sub(m.tip, m.mid), sub(t.tip, t.mid));
                }
                add_one(l, t.last(), last);
            }
            let (Some(e), Some(like)) = (m.end, t.end) else {
                continue;
            };
            if leg {
                // Feet are flat on the ground at rest, however they are made.
                add_one(e, like, QI);
                if let (Some(a), Some(b)) = (m.toe, t.toe) {
                    add_one(a, b, QI);
                }
                continue;
            }
            let hand = |b: &Body| b.hands.iter().position(|h| h.side == side);
            let Some((a, b)) = hand(to).zip(hand(from)) else {
                add_one(e, like, last);
                continue;
            };
            let (a, b) = (&to.hands[a], &from.hands[b]);
            let stance = frame_turn((a.along, a.palm), (q_rot(c, b.along), q_rot(c, b.palm)));
            add_one(e, like, stance);
            for (x, y) in a.bones.iter().zip(&b.bones) {
                for (x, y) in x.iter().zip(y) {
                    let own = rig::turn_to(q_rot(stance, x.1), q_rot(c, y.1));
                    add_one(x.0, y.0, q_mul(own, stance));
                }
            }
        }
    }
    out
}

/// Where the knee goes for the ankle to be at `to`, bent the way it was.
pub(super) fn knee(hip: V3, was: V3, to: V3, (a, b): (f64, f64), ahead: V3) -> V3 {
    let way = sub(to, hip);
    let far = len(way).max((a - b).abs() + 1e-6).min(a + b - 1e-9);
    let far = far.max(1e-12);
    let way = norm(way);
    let x = (a * a - b * b + far * far) / (2.0 * far);
    let y = (a * a - x * x).max(0.0).sqrt();
    // A straight leg does not say which way it folds; its front does.
    let out = add(sub(was, hip), scale(ahead, 0.02 * a));
    let out = norm(sub(out, scale(way, dot(out, way))));
    add(hip, add(scale(way, x), scale(out, y)))
}

pub(super) fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Plan {
    /// Has the script's figures play what they borrow.
    pub(crate) fn add_borrowed(
        &mut self,
        glb: &Glb,
        script: &Script,
        figures: &[(usize, String, Limbs)],
        lent: &Lent,
    ) -> Result<(), String> {
        for m in &script.motions {
            let Kind::Play(p) = &m.kind else { continue };
            let at = |e: String| format!("line {}: {e}", m.line);
            let Some((_, body, limbs)) = figures.iter().find(|f| f.1 == m.node) else {
                continue;
            };
            let source = &lent.0[&p.file];
            let wrong = |e: String| at(format!("'{}' {e}", m.node));
            let to = match (limbs.four, &source.kin) {
                (false, Kin::Two(_)) => {
                    Kin::Two(Body::measure(glb, &self.nodes, body, limbs).map_err(wrong)?)
                }
                (true, Kin::Four(_)) => {
                    Kin::Four(Beast::measure(glb, &self.nodes, body, limbs).map_err(wrong)?)
                }
                (true, _) => {
                    return Err(at(format!(
                        "'{}' is of a two-legged figure; one on four legs needs an animal's clip",
                        p.file
                    )))
                }
                (false, _) => {
                    return Err(at(format!(
                        "'{}' is an animal's; a two-legged figure cannot play it",
                        p.file
                    )))
                }
            };
            let end = m.end.unwrap_or(self.duration);
            let one = (end - m.start).max(1e-3);
            let plays = match m.repeat {
                Some(Some(n)) => f64::from(n),
                Some(None) => ((self.duration - m.start) / one).ceil().max(1.0),
                None => 1.0,
            };
            let frames = (self.duration * self.fps).round().max(1.0) as usize;
            let mut times: Vec<f64> = (0..=frames).map(|k| k as f64 / self.fps).collect();
            times.extend([m.start, m.start + one * plays, self.duration]);
            times.retain(|t| (0.0..=self.duration).contains(t));
            times.sort_by(f64::total_cmp);
            times.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
            if times.len() * source.nodes.len().max(self.nodes.len()) > 5_000_000 {
                return Err(at(
                    "too many keyframes; lower fps or cut it: kes=0..10".into()
                ));
            }
            let when = |t: f64| {
                let x = ((t - m.start) / one).clamp(0.0, plays);
                // The very end is the end of the last play, not the start of another.
                let k = x.floor().min(plays - 1.0);
                (k, x - k)
            };
            let name = limbs.called.clone().unwrap_or_else(|| m.node.clone());
            let moments: (&[f64], &dyn Fn(f64) -> (f64, f64)) = (&times, &when);
            let (played, way) = match (&source.kin, &to) {
                (Kin::Two(a), Kin::Two(b)) => source.play(p, (a, b), &self.nodes, moments),
                (Kin::Four(a), Kin::Four(b)) => source.play_beast(p, (a, b), &self.nodes, moments),
                _ => unreachable!("told apart above"),
            };
            let mut played = Played {
                name,
                plays: plays as usize,
                ..played
            };
            if script.looped {
                played.meet(m.start + one * plays, p.place);
            }
            let (front, high) = match &to {
                Kin::Two(b) => (b.front, b.legs[0].long()),
                Kin::Four(b) => (b.front, b.high()),
            };
            self.info["front"] = json!(front.map(short));
            if p.place {
                // Recorded on the spot already, only its feet tell.
                let speed = match way > 0.1 * high {
                    true => way / one,
                    false => {
                        let feet = match &to {
                            Kin::Two(b) => b.feet(),
                            Kin::Four(b) => b.feet(),
                        };
                        self.played.push(played);
                        let speed = self.ground_speed(&feet, front, m.start, one);
                        played = self.played.pop().expect("just pushed");
                        speed
                    }
                };
                self.info["speed"] = json!(short(speed));
            }
            if let (Kin::Two(a), Kin::Two(b)) = (&source.kin, &to) {
                if a.hands.is_empty() && !b.hands.is_empty() {
                    self.finger_nodes(b.hips, None);
                }
            }
            self.played.push(played);
        }
        Ok(())
    }

    /// Where a node is that plays something borrowed.
    pub(super) fn borrowed_at(&self, ni: usize, t: f64) -> Option<(V3, Q, V3)> {
        let (p, n) = self.played.iter().find_map(|p| {
            let n = p.nodes.binary_search_by_key(&ni, |n| n.0).ok()?;
            Some((p, &p.nodes[n]))
        })?;
        let k = p.times.partition_point(|x| *x <= t).min(p.times.len() - 1);
        let (b, a) = (n.2[k], n.2[k.saturating_sub(1)]);
        let (x, y) = (p.times[k.saturating_sub(1)], p.times[k]);
        let u = if y > x {
            ((t - x) / (y - x)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        Some((lerp(a.0, b.0, u), q_lerp(a.1, b.1, u), self.nodes[ni].s))
    }

    /// The nodes that do, with their times and whether they move as well as turn.
    pub(super) fn borrowed(&self) -> impl Iterator<Item = (usize, Vec<f64>, bool)> + '_ {
        let all = self.played.iter();
        all.flat_map(|p| p.nodes.iter().map(|n| (n.0, p.times.clone(), n.1)))
    }

    /// All the bones of a figure that plays something borrowed, and those that are solid.
    pub(super) fn borrower(&self, body: usize) -> Option<(Vec<usize>, Vec<usize>)> {
        let p = self.played.iter().find(|p| p.body == body)?;
        Some((p.nodes.iter().map(|n| n.0).collect(), p.solid.clone()))
    }

    pub(super) fn borrowers(&self) -> impl Iterator<Item = (String, usize, usize)> + '_ {
        // One line a clip for each figure (see `lend`).
        let named = self.played.iter().filter(|p| !p.name.is_empty());
        named.map(|p| (p.name.clone(), 1, p.plays))
    }
}

impl Source {
    /// Plays on `to`; also says how far over the ground one play goes.
    fn play(
        &self,
        p: &Play,
        (from, to): (&Body, &Body),
        nodes: &[Node],
        (times, when): (&[f64], &dyn Fn(f64) -> (f64, f64)),
    ) -> (Played, f64) {
        let clip = &self.clips[p.which];
        let (start, stop) = p.cut.unwrap_or((0.0, clip.long));
        let turned = from.front[2].atan2(from.front[0]) - to.front[2].atan2(to.front[0]);
        let c = q_axis_angle([0.0, 1.0, 0.0], turned.to_degrees());
        let drives = pair_up(from, to, c);
        let sum = |b: &Body| b.legs.iter().map(Limb::long).sum::<f64>();
        let size = sum(to) / sum(from);
        // Places of the other's, from where its hips are at rest, as they would be here.
        let here = |v: V3| scale(q_rot(c, v), size);
        let carried = |w: &[M4], bone: usize, p: V3| {
            let rest = m_inverse(&from.world[bone]).unwrap_or(M_ID);
            m_point(&w[bone], m_point(&rest, p))
        };
        let hips = |w: &[M4]| sub(carried(w, from.hips, from.middle), from.middle);
        let flat = |v: V3| [v[0], 0.0, v[2]];
        let (first, last) = (self.world(clip, start), self.world(clip, stop));
        let way = flat(here(sub(hips(&last), hips(&first))));
        // Recorded somewhere else, it is brought to where the figure stands.
        let off = flat(here(hips(&first)));
        let off = if len(off) > 0.3 * to.legs[0].long() {
            off
        } else {
            [0.0; 3]
        };

        let mut mapped: HashMap<usize, usize> = HashMap::new();
        for (k, d) in drives.iter().enumerate() {
            mapped.insert(d.node, k);
        }
        let rests: Vec<Q> = drives
            .iter()
            .map(|d| q_mul(d.stance, to.rest(d.node)))
            .collect();
        // Where each turns: its own joint.
        let mut pivots: HashMap<usize, V3> = HashMap::from([(to.hips, to.middle)]);
        for l in to.legs.iter().chain(&to.arms) {
            pivots.insert(l.upper, l.top);
            pivots.extend(l.lower.map(|i| (i, l.mid)));
        }
        pivots.extend(to.joints.iter().copied());
        let inverse: Vec<M4> = to
            .world
            .iter()
            .map(|m| m_inverse(m).unwrap_or(M_ID))
            .collect();
        let order = parents_first(nodes);
        let apart: HashMap<usize, usize> = to
            .legs
            .iter()
            .enumerate()
            .filter(|l| l.1.apart)
            .filter_map(|(k, l)| Some((l.end?, k)))
            .collect();

        let mut out: Vec<Moves> = drives
            .iter()
            .map(|d| {
                (
                    d.node,
                    d.node == to.hips || apart.contains_key(&d.node),
                    Vec::new(),
                )
            })
            .collect();
        for &t in times {
            let (k, u) = when(t);
            let w = self.world(clip, start + (stop - start) * u);
            // How far along the whole way it is, taken off or added for the plays before.
            let moved = match p.place {
                true => scale(way, -u),
                false => scale(way, k),
            };
            let moved = sub(moved, off);
            let place = add(add(to.middle, here(hips(&w))), moved);
            let spun = |i: usize| q_mul(turn(&w[i]), back(from.rest(i)));
            let mut turns: Vec<Q> = drives
                .iter()
                .zip(&rests)
                .map(|(d, rest)| {
                    let (a, b, u) = d.from;
                    let q = if u > 0.0 {
                        q_lerp(spun(a), spun(b), u)
                    } else {
                        spun(a)
                    };
                    q_norm(q_mul(q_mul(q_mul(c, q), back(c)), *rest))
                })
                .collect();
            let total = |node: usize, turns: &[Q]| {
                let k = mapped[&node];
                q_mul(turns[k], back(to.rest(node)))
            };
            // The feet: where the other's are, this one's legs reaching for them.
            let body = total(to.hips, &turns);
            let hip = |l: &Limb| add(place, q_rot(body, sub(l.top, to.middle)));
            let goals: Vec<V3> = to
                .legs
                .iter()
                .zip(&from.legs)
                .map(|(m, t)| {
                    let at = carried(&w, t.end.unwrap_or(t.last()), t.tip);
                    let mut g = add(add(to.middle, here(sub(at, from.middle))), moved);
                    // Wider hips stand wider: so much to the side, whichever way the foot
                    // points. While it stands that does not change.
                    let side = add(to.middle, here(sub(t.tip, from.middle)));
                    let [_, y, _, w] = spun(t.end.unwrap_or(t.last()));
                    let upright = y.hypot(w);
                    let way = q_norm([0.0, y, 0.0, w]);
                    let off = q_rot(way, flat(sub(m.tip, side)));
                    g = add(g, scale(off, ease(3.0 * upright - 1.0)));
                    g[1] = m.tip[1] + size * (at[1] - t.tip[1]);
                    g
                })
                .collect();
            let stands = |l: &Limb, g: V3| 1.0 - ease((g[1] - l.tip[1]) / (0.2 * l.long()) - 0.25);
            // Where a standing foot is out of reach, the body comes down to it.
            let mut drop = 0.0f64;
            for (l, g) in to.legs.iter().zip(&goals) {
                let reach = 0.999 * l.long();
                let d = sub(hip(l), *g);
                let flat = d[0].hypot(d[2]);
                if flat < reach && d[1] > 0.0 {
                    let much = d[1] - (reach * reach - flat * flat).sqrt();
                    drop = drop.max(much.min(0.15 * reach) * stands(l, *g));
                }
            }
            // A leg reaching from its hip: where the knee is, how the thigh turns on, the shin.
            let reach = |l: &Limb, low: usize, hip: V3, g: V3| -> (V3, Q, Q) {
                let was = total(l.upper, &turns);
                let thigh = q_rot(was, sub(l.mid, l.top));
                let shin = q_rot(total(low, &turns), sub(l.tip, l.mid));
                let stance = drives[mapped[&l.upper]].stance;
                let ahead = q_rot(q_mul(was, back(stance)), to.front);
                let long = (len(thigh), len(shin));
                let k = knee(hip, add(hip, thigh), g, long, ahead);
                let (a, b) = (sub(k, hip), sub(g, k));
                (k, rig::turn_to(thigh, a), rig::turn_to(shin, b))
            };
            // A leaning sole stands on its edge, not with its middle: it is raised by so much,
            // and the body with the feet that stand.
            let mut goals = goals;
            let (mut lift, mut standing) = (0.0, 0.0);
            for (l, g) in to.legs.iter().zip(&mut goals) {
                let Some(low) = l.lower.filter(|_| !l.sole.is_empty()) else {
                    continue;
                };
                let hip = sub(hip(l), [0.0, drop, 0.0]);
                let (k, _, b) = reach(l, low, hip, *g);
                let q = q_mul(b, total(low, &turns));
                let edge = l.sole.iter().map(|p| add(k, q_rot(q, sub(*p, l.mid)))[1]);
                let up = (g[1] - edge.fold(f64::INFINITY, f64::min)).max(0.0);
                let much = stands(l, *g);
                (lift, standing) = (lift + up * much, standing + much);
                g[1] += up;
            }
            let lift = lift / standing.max(1.0) - drop;
            let place = add(place, [0.0, lift, 0.0]);
            let mut ankles: Vec<V3> = Vec::new();
            let mut bent: Vec<(usize, Q)> = Vec::new();
            for (l, g) in to.legs.iter().zip(&goals) {
                let hip = add(hip(l), [0.0, lift, 0.0]);
                let upper = mapped[&l.upper];
                let Some(low) = l.lower else {
                    let now = q_rot(total(l.upper, &turns), sub(l.tip, l.top));
                    let fix = rig::turn_to(now, sub(*g, hip));
                    bent.push((upper, fix));
                    ankles.push(add(hip, q_rot(fix, now)));
                    continue;
                };
                let (k, a, b) = reach(l, low, hip, *g);
                let shin = q_rot(total(low, &turns), sub(l.tip, l.mid));
                bent.extend([(upper, a), (mapped[&low], b)]);
                ankles.push(add(k, q_rot(b, shin)));
            }
            for (k, q) in bent {
                turns[k] = q_norm(q_mul(q, turns[k]));
            }
            // Everything in its parent.
            let mut now = to.world.clone();
            for &i in &order {
                let up = nodes[i].parent;
                let follow = up.map_or(M_ID, |p| m_mul(&now[p], &inverse[p]));
                let carried = m_mul(&follow, &to.world[i]);
                let Some(&k) = mapped.get(&i) else {
                    now[i] = carried;
                    continue;
                };
                let pivot = pivots.get(&i).copied().unwrap_or(origin(&to.world[i]));
                let at = match apart.get(&i) {
                    _ if i == to.hips => place,
                    Some(leg) => ankles[*leg],
                    None => m_point(&follow, pivot),
                };
                let (_, _, size) = m_decompose(&to.world[i]);
                let q = turns[k];
                let arm = q_rot(q_mul(q, back(to.rest(i))), sub(origin(&to.world[i]), pivot));
                now[i] = m_trs(add(at, arm), q, size);
                let up = up.map_or(M_ID, |p| now[p]);
                let local = m_mul(&m_inverse(&up).unwrap_or(M_ID), &now[i]);
                let turn = q_norm(q_mul(back(turn(&up)), q));
                let (mut p, _, _) = m_decompose(&local);
                if to.bones && !out[k].1 {
                    p = nodes[i].t;
                }
                out[k].2.push((p, turn));
            }
        }
        for n in &mut out {
            n.1 |= n.2.iter().any(|p| len(sub(p.0, nodes[n.0].t)) > 1e-5);
        }
        out.sort_by_key(|n| n.0);
        let legs = to.legs.iter().flat_map(|l| [Some(l.upper), l.lower]);
        let solid = to.spine.iter().chain(&to.neck).chain(&to.head).copied();
        let solid = std::iter::once(to.hips).chain(solid);
        let solid = solid.chain(legs.flatten()).filter(|_| to.bones).collect();
        let played = Played {
            body: to.hips,
            solid,
            name: String::new(),
            plays: 1,
            times: times.to_vec(),
            nodes: out,
        };
        (played, len(way))
    }
}

impl Plan {
    /// Something worked out on top of all else, instead of what its nodes did so far.
    pub(super) fn overrule(&mut self, times: Vec<f64>, nodes: Vec<Moves>) {
        for p in &mut self.played {
            p.nodes.retain(|n| nodes.iter().all(|m| m.0 != n.0));
        }
        let mut p = Played::made(String::new(), usize::MAX, times, nodes);
        p.plays = 0;
        self.played.insert(0, p);
    }
}

impl Played {
    /// Something played that was worked out elsewhere: `nodes` in their order.
    pub(super) fn made(name: String, body: usize, times: Vec<f64>, nodes: Vec<Moves>) -> Played {
        Played {
            body,
            solid: Vec::new(),
            name,
            plays: 1,
            times,
            nodes,
        }
    }

    /// A clip that goes round ends as it began: its last moments lead back, if they do not.
    fn meet(&mut self, end: f64, place: bool) {
        let first = self.times.partition_point(|t| *t < end - 1e-6);
        let Some(&end) = self.times.get(first) else {
            return;
        };
        let far = self.nodes.iter().map(|n| q_angle(n.2[0].1, n.2[first].1));
        let long = 0.3f64.min(0.25 * end);
        if far.fold(0.0, f64::max) < 1.0 && !place {
            return;
        }
        for (_, _, all) in &mut self.nodes {
            let (start, last) = (all[0], all[first]);
            // What is missing is made up little by little.
            let turn = q_mul(start.1, back(last.1));
            let mut gap = sub(start.0, last.0);
            if !place {
                gap = [0.0; 3];
            }
            for (t, at) in self.times.iter().zip(all.iter_mut()) {
                let u = ease((t - (end - long)) / long);
                if u > 0.0 {
                    at.0 = add(at.0, scale(gap, u));
                    at.1 = q_norm(q_mul(q_lerp(QI, turn, u), at.1));
                }
            }
        }
    }
}
