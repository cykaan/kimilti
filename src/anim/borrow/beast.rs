// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `oyna` on four legs. Animals are made of very different bones: a leg has two joints or four, the
//! body hangs from the hips or from its middle, feet may be kept apart from the legs. So what is
//! alike is found first (hips to chest, neck, tail, and each leg above and below where it folds),
//! every part turns as its like does, and the legs then reach for where the other's feet were.

use super::{along, back, ease, far_end, knee, origin, pivot, turn, way_to, Moves, Played, Source};
use crate::anim::{find_node, node_bounds};
use crate::glb::{Glb, Node};
use crate::lang::{Limbs, Play};
use crate::math::*;
use crate::rig;
use std::collections::HashMap;

/// A leg at rest, from the top down.
struct Leg {
    /// Between the body and the leg: a shoulder blade.
    lead: Vec<usize>,
    /// The bones above where it folds and below, each with its joint.
    upper: Vec<(usize, V3)>,
    lower: Vec<(usize, V3)>,
    /// The hoof or paw and what follows it.
    foot: Vec<usize>,
    /// The foot is kept apart from the leg in the skeleton.
    apart: bool,
    top: V3,
    fold: V3,
    tip: V3,
    /// Which way it folds.
    out: V3,
    /// What stands on the ground where there is no foot: the corners of a part, or of its skin.
    sole: Vec<V3>,
    /// The skin of the foot.
    pad: Vec<V3>,
}

impl Leg {
    fn high(&self) -> f64 {
        self.top[1] - self.tip[1]
    }

    /// How long its foot is for a leg like this.
    fn foot_long(&self) -> f64 {
        let far = self.pad.iter().map(|p| len(sub(*p, self.tip)));
        far.fold(0.0, f64::max) / self.high()
    }

    /// The bone above the paw is the paw as well, with two more above it.
    fn one_with_paw(&self) -> bool {
        self.foot.is_empty() && !self.lower.is_empty() && self.upper.len() > 1
    }

    fn last(&self) -> usize {
        let l = self.lower.last().or(self.upper.last());
        self.foot.first().copied().unwrap_or(l.map_or(0, |l| l.0))
    }
}

/// A four-legged body, measured at rest in the scene.
pub(super) struct Beast {
    pub world: Vec<M4>,
    pub body: usize,
    /// From the hips to the chest, the body among them.
    torso: Vec<usize>,
    neck: Vec<usize>,
    head: Option<usize>,
    jaw: Option<usize>,
    tail: Vec<usize>,
    /// Which way the tail points.
    tail_way: V3,
    /// Hind ones, left and right, then fore ones.
    legs: Vec<Leg>,
    pub front: V3,
    /// The skin of the trunk and of the head, as far as it goes every way; the muzzle.
    trunk: Vec<(usize, V3)>,
    skull: Vec<V3>,
    muzzle: Option<V3>,
    /// The ground it stands on.
    floor: f64,
    /// Where each part turns.
    pivots: HashMap<usize, V3>,
    pub bones: bool,
}

/// How a part turns: as one of the other's, or between two.
struct Drive {
    node: usize,
    from: (usize, usize, f64),
    tail: bool,
}

fn mean(a: V3, b: V3) -> V3 {
    scale(add(a, b), 0.5)
}

/// Those of some points that are furthest one way or another.
fn furthest(all: &[V3]) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::new();
    for k in (0..27).filter(|k| *k != 13) {
        let way = [k % 3, k / 3 % 3, k / 9].map(|v| f64::from(v) - 1.0);
        let most = all
            .iter()
            .max_by(|a, b| dot(**a, way).total_cmp(&dot(**b, way)));
        if let Some(p) = most.filter(|p| !out.contains(p)) {
            out.push(*p);
        }
    }
    out
}

fn flat(v: V3) -> V3 {
    [v[0], 0.0, v[2]]
}

impl Beast {
    pub fn measure(glb: &Glb, nodes: &[Node], body: &str, limbs: &Limbs) -> Result<Beast, String> {
        // Not the parts that are added to plan with, which come after the file's own.
        let own = glb.json["nodes"].as_array().map_or(0, Vec::len);
        let nodes = &nodes[..own.min(nodes.len())];
        let world = rig::world(nodes);
        let find = |n: &String| find_node(nodes, n);
        let body = find_node(nodes, body)?;
        if limbs.legs.len() != 2 || limbs.arms.len() != 2 {
            return Err("has no four legs".into());
        }
        let first = find(&limbs.legs[0])?;
        let bones = nodes[first].mesh.is_none() && node_bounds(glb, nodes, first).is_none();
        let at = |i: usize| pivot(glb, nodes, &world, bones, i);
        let above = |a: usize, mut i: usize| loop {
            if i == a {
                return true;
            }
            match nodes[i].parent {
                Some(p) => i = p,
                None => return false,
            }
        };
        let flesh = match bones {
            true => rig::flesh(glb, nodes, &world).unwrap_or_default(),
            // Parts are as good as their boxes.
            false => {
                let mine = (0..nodes.len()).filter(|&i| above(body, i));
                let each = mine.map(|i| (i, super::corners(glb, nodes, &world, i)));
                each.flat_map(|(i, all)| all.into_iter().map(move |p| (i, p)))
                    .collect()
            }
        };
        let lowest = |all: &mut dyn Iterator<Item = f64>| all.fold(f64::INFINITY, f64::min);
        let floor = match flesh.is_empty() {
            false => lowest(&mut flesh.iter().map(|f| f.1[1])),
            true => lowest(&mut (0..nodes.len()).map(|i| origin(&world[i])[1])),
        };

        let mut taken: Vec<usize> = Vec::new();
        let mut legs: Vec<Leg> = Vec::new();
        for (tops, folds, fore) in [
            (&limbs.legs, &limbs.knees, false),
            (&limbs.arms, &limbs.elbows, true),
        ] {
            for (k, top) in tops.iter().enumerate() {
                let first = find(top)?;
                let fold = folds.get(k).map(find).transpose()?.filter(|f| *f != first);
                // All the bones from the top to where it folds.
                let mut upper = vec![first];
                if let Some(f) = fold.filter(|_| bones) {
                    let between = way_to(nodes, f, first);
                    upper.extend(between);
                }
                let last = fold.unwrap_or(first);
                let mut lower: Vec<usize> = fold.into_iter().collect();
                let mut foot: Vec<usize> = Vec::new();
                let mut apart = false;
                let mut tip = None;
                if bones {
                    let kid = |i: usize| {
                        let all = (0..nodes.len()).filter(|&c| nodes[c].parent == Some(i));
                        all.filter(|&c| nodes[c].mesh.is_none()).min_by_key(|&c| {
                            (
                                !rig::is_foot(&nodes[c].name),
                                (origin(&world[c])[1] * 1e6) as i64,
                            )
                        })
                    };
                    let mut below = Vec::new();
                    let mut i = last;
                    while let Some(c) = kid(i) {
                        below.push(c);
                        i = c;
                    }
                    // Down to the ankle they are the leg's, unless they say otherwise.
                    let high = |i: usize| origin(&world[i])[1] - floor;
                    let whole = high(first);
                    while below.len() > 1
                        && !rig::is_foot(&nodes[below[0]].name)
                        && high(below[0]) > 0.22 * whole
                    {
                        lower.push(below.remove(0));
                    }
                    tip = below.first().map(|&e| origin(&world[e]));
                    // What moves by itself right where the leg ends is its foot.
                    let end = tip.unwrap_or(origin(&world[last]));
                    let side = rig::side(&rig::words(&nodes[last].name));
                    let near = |i: &usize| {
                        let d = sub(origin(&world[*i]), end);
                        d[0].hypot(d[2]) < 0.25 * whole && high(*i) < high(last)
                    };
                    let own = (0..nodes.len())
                        .filter(|&i| nodes[i].mesh.is_none() && !above(first, i) && !above(i, body))
                        .filter(|&i| {
                            side.is_some() && rig::side(&rig::words(&nodes[i].name)) == side
                        })
                        .filter(|i| !taken.iter().any(|t| above(*t, *i)))
                        .filter(near)
                        .max_by(|&a, &b| high(a).total_cmp(&high(b)));
                    let mut line = match own {
                        Some(o) => vec![o],
                        None => below.first().copied().into_iter().collect(),
                    };
                    if let Some(o) = own {
                        apart = true;
                        taken.push(o);
                        tip = tip.or(Some(origin(&world[o])));
                    }
                    while let Some(c) = line.last().and_then(|&i| kid(i)) {
                        if kid(c).is_none() && rig::words(&nodes[c].name).iter().any(|w| w == "end")
                        {
                            break;
                        }
                        line.push(c);
                    }
                    foot = line;
                    // A bone with nothing after it goes down to the ground.
                    tip = tip.or_else(|| {
                        let mine = flesh.iter().filter(|f| f.0 == last).map(|f| f.1);
                        let low: Vec<V3> = mine.filter(|p| p[1] < floor + 0.05 * whole).collect();
                        let n = low.len() as f64;
                        let sum = low.into_iter().fold([0.0; 3], add);
                        let under = origin(&world[last]);
                        Some(match n > 0.0 {
                            true => [sum[0] / n, floor, sum[2] / n],
                            false => [under[0], floor, under[2]],
                        })
                    });
                }
                let joints = |all: Vec<usize>| -> Result<Vec<(usize, V3)>, String> {
                    all.into_iter().map(|i| Ok((i, at(i)?))).collect()
                };
                let (upper, lower) = (joints(upper)?, joints(lower)?);
                let top = upper[0].1;
                let from = lower.first().map_or(top, |l| l.1);
                let tip = tip.unwrap_or_else(|| far_end(glb, nodes, &world, last, from));
                let skin = |of: &[usize]| {
                    let mine = flesh.iter().filter(|f| of.contains(&f.0)).map(|f| f.1);
                    furthest(&mine.collect::<Vec<_>>())
                };
                let pad = skin(&foot);
                let sole = match bones {
                    true if foot.is_empty() => skin(&[last]),
                    true => Vec::new(),
                    false => super::corners(glb, nodes, &world, last),
                };
                legs.push(Leg {
                    lead: way_to(nodes, first, body),
                    upper,
                    lower,
                    foot,
                    apart,
                    top,
                    fold: from,
                    tip,
                    out: if fore { [1.0; 3] } else { [-1.0; 3] },
                    sole,
                    pad,
                });
            }
        }
        let (hips, chest) = (
            mean(legs[0].top, legs[1].top),
            mean(legs[2].top, legs[3].top),
        );
        let front = rig::towards(flat(sub(chest, hips)));
        if len(front) < 0.5 || legs.iter().any(|l| l.high() < 1e-9) {
            return Err("has legs that cannot be measured at rest".into());
        }
        for l in &mut legs {
            // A hock points back and a fore knee ahead, where the leg does not show it.
            let usual = scale(front, l.out[0]);
            let line = norm(sub(l.tip, l.top));
            let bend = sub(l.fold, l.top);
            let bend = sub(bend, scale(line, dot(bend, line)));
            l.out = match len(bend) > 0.03 * l.high() {
                true => norm(bend),
                false => usual,
            };
        }

        // What both legs of a pair hang from belongs to the body.
        let shared = |legs: &mut [Leg]| -> Vec<usize> {
            let n = legs[0].lead.iter().zip(&legs[1].lead);
            let n = n.take_while(|(a, b)| a == b).count();
            let both = legs[0].lead[..n].to_vec();
            legs.iter_mut().for_each(|l| drop(l.lead.drain(..n)));
            both
        };
        let (hind, fore) = legs.split_at_mut(2);
        let (rump, mut spine) = (shared(hind), shared(fore));
        let head = limbs.head.as_ref().map(find).transpose()?;
        let mut neck = head.map(|h| way_to(nodes, h, body)).unwrap_or_default();
        if let (Some(n), true) = (&limbs.neck, neck.is_empty()) {
            let n = find(n)?;
            neck.extend((Some(n) != head).then_some(n));
        }
        if spine.is_empty() {
            // The fore legs hang from the body itself; up to the neck it is still the body.
            let is_neck = |i: &usize| {
                let words = rig::words(&nodes[*i].name);
                words.iter().any(|w| w == "neck" || w == "boyun")
            };
            let n = neck.iter().position(is_neck).unwrap_or(0);
            spine = neck.drain(..n).collect();
        }
        neck.retain(|i| !spine.contains(i) && !rump.contains(i));
        let mut torso: Vec<usize> = rump.iter().rev().copied().collect();
        torso.retain(|i| !spine.contains(i));
        torso.push(body);
        torso.extend(spine);

        let mut tail: Vec<usize> = Vec::new();
        if let Some(t) = limbs.tail.as_ref().map(find).transpose()? {
            tail.push(t);
            while let Some(c) = (0..nodes.len()).find(|&c| {
                bones && nodes[c].parent == tail.last().copied() && nodes[c].mesh.is_none()
            }) {
                tail.push(c);
            }
        }
        let tail_way = match (tail.first(), tail.last()) {
            (Some(&a), Some(&b)) if a != b => sub(origin(&world[b]), origin(&world[a])),
            (Some(&a), _) if !bones => {
                let from = at(a)?;
                sub(far_end(glb, nodes, &world, a, from), from)
            }
            _ => [0.0; 3],
        };
        let jaw = (0..nodes.len()).find(|&i| {
            let words = rig::words(&nodes[i].name);
            head.is_some_and(|h| h != i && above(h, i))
                && words
                    .iter()
                    .any(|w| w == "jaw" || w == "cene" || w == "çene")
                && !words.iter().any(|w| w == "end")
        });
        let mut pivots: HashMap<usize, V3> = HashMap::new();
        for l in &legs {
            pivots.extend(l.upper.iter().chain(&l.lower).copied());
        }
        for &i in neck.iter().chain(&head).chain(&tail) {
            pivots.insert(i, at(i)?);
        }
        pivots.insert(body, origin(&world[body]));
        // Skin on bones that are of no limb goes with the trunk.
        let tops = legs.iter().map(|l| l.upper[0].0);
        let tops = tops.chain(neck.first().copied()).chain(head);
        let tops: Vec<usize> = tops.chain(tail.first().copied()).collect();
        let held = |of: &dyn Fn(usize) -> bool| -> Vec<(usize, V3)> {
            let mut by: HashMap<usize, Vec<V3>> = HashMap::new();
            for f in flesh.iter().filter(|f| of(f.0)) {
                by.entry(f.0).or_default().push(f.1);
            }
            let mut by: Vec<_> = by.into_iter().collect();
            by.sort_by_key(|b| b.0);
            let each = by.iter();
            let each = each.flat_map(|(i, all)| furthest(all).into_iter().map(|p| (*i, p)));
            each.collect()
        };
        let trunk = held(&|i| above(body, i) && !tops.iter().any(|t| above(*t, i)));
        let skull = held(&|i| Some(i) == head);
        let skull: Vec<V3> = skull.into_iter().map(|p| p.1).collect();
        let ahead = |a: &&V3, b: &&V3| dot(**a, front).total_cmp(&dot(**b, front));
        let muzzle = skull.iter().max_by(ahead).copied();
        Ok(Beast {
            world,
            body,
            torso,
            neck,
            head,
            jaw,
            tail,
            tail_way,
            legs,
            front,
            trunk,
            skull,
            muzzle,
            floor,
            pivots,
            bones,
        })
    }

    fn rest(&self, i: usize) -> Q {
        turn(&self.world[i])
    }

    /// The middles of the hips and of the shoulders.
    fn ends(&self) -> [V3; 2] {
        let l = &self.legs;
        [mean(l[0].top, l[1].top), mean(l[2].top, l[3].top)]
    }

    pub fn high(&self) -> f64 {
        self.legs.iter().map(Leg::high).sum::<f64>() / 4.0
    }

    /// The neck and head, each with where it turns.
    pub fn upper(&self) -> Vec<(usize, V3)> {
        let one = |&i: &usize| {
            let rest = m_inverse(&self.world[i]).unwrap_or(M_ID);
            let p = self.pivots.get(&i).copied();
            (i, m_point(&rest, p.unwrap_or(origin(&self.world[i]))))
        };
        self.neck.iter().chain(&self.head).map(one).collect()
    }

    /// The legs, to be turned for their feet.
    pub fn reaches(&self) -> Vec<super::Reach> {
        let own = |i: usize, p: V3| {
            let rest = m_inverse(&self.world[i]).unwrap_or(M_ID);
            m_point(&rest, p)
        };
        let one = |l: &Leg| super::Reach {
            upper: l.upper[0].0,
            top: own(l.upper[0].0, l.top),
            lower: l.lower.first().map(|b| (b.0, own(b.0, l.fold))),
            foot: l.foot.first().copied(),
            holds: l.last(),
            own: own(l.last(), l.tip),
            out: l.out,
        };
        self.legs.iter().map(one).collect()
    }

    /// The feet, as `ground_speed` wants them.
    pub fn feet(&self) -> Vec<(usize, V3, f64, f64)> {
        let one = |l: &Leg| {
            let i = l.last();
            let own = m_inverse(&self.world[i]).unwrap_or(M_ID);
            (i, m_point(&own, l.tip), l.tip[1], l.high())
        };
        self.legs.iter().map(one).collect()
    }

    /// The nodes that turn, and how, when it does what `from` does.
    fn follow(&self, from: &Beast) -> Vec<Drive> {
        let mut out: Vec<Drive> = Vec::new();
        let spread = |mine: &[usize], theirs: &[usize], tail: bool, out: &mut Vec<Drive>| {
            let most = theirs.len().saturating_sub(1);
            for (j, &node) in mine.iter().enumerate() {
                let x = match mine.len() {
                    1 => 0.5,
                    n => j as f64 / (n - 1) as f64,
                } * most as f64;
                let k = (x.floor() as usize).min(most);
                let from = (theirs[k], theirs[(k + 1).min(most)], x - k as f64);
                out.push(Drive { node, from, tail });
            }
        };
        spread(&self.torso, &from.torso, false, &mut out);
        let chest = from.torso[from.torso.len() - 1];
        let mut above = vec![chest];
        above.extend(&from.neck);
        above.extend(from.head);
        let mut like = Vec::new();
        along(&self.neck, &above, self.neck.len() + 1, &mut like);
        let top = above[above.len() - 1];
        out.extend(like.into_iter().map(|d| Drive {
            node: d.node,
            from: d.from,
            tail: false,
        }));
        let same = |node: usize, like: usize| Drive {
            node,
            from: (like, like, 0.0),
            tail: false,
        };
        out.extend(self.head.map(|h| same(h, top)));
        if let (Some(a), Some(b)) = (self.jaw, from.jaw) {
            out.push(same(a, b));
        }
        if !from.tail.is_empty() {
            spread(&self.tail, &from.tail, true, &mut out);
        }
        for (k, (m, t)) in self.legs.iter().zip(&from.legs).enumerate() {
            let base = if k < 2 { from.torso[0] } else { chest };
            let mut lead = vec![base];
            lead.extend(&t.lead);
            let mut like = Vec::new();
            along(&m.lead, &lead, m.lead.len(), &mut like);
            out.extend(like.into_iter().map(|d| Drive {
                node: d.node,
                from: d.from,
                tail: false,
            }));
            let lower = if t.lower.is_empty() {
                &t.upper
            } else {
                &t.lower
            };
            for (mine, theirs, end, their_end) in [
                (&m.upper, &t.upper, m.fold, t.fold),
                (&m.lower, lower, m.tip, t.tip),
            ] {
                // Each like the one that is as far down.
                let far = |all: &[(usize, V3)], end: V3| -> Vec<f64> {
                    let mut at = vec![0.0];
                    for (i, b) in all.iter().enumerate() {
                        let next = all.get(i + 1).map_or(end, |n| n.1);
                        at.push(at[i] + len(sub(next, b.1)));
                    }
                    let whole = at[at.len() - 1].max(1e-9);
                    at.iter().map(|a| a / whole).collect()
                };
                let (a, b) = (far(mine, end), far(theirs, their_end));
                for (i, bone) in mine.iter().enumerate() {
                    let mid = 0.5 * (a[i] + a[i + 1]);
                    let k = b[1..].iter().position(|x| mid <= *x);
                    let k = k.unwrap_or(theirs.len() - 1).min(theirs.len() - 1);
                    out.push(same(bone.0, theirs[k].0));
                }
            }
            for (i, &f) in m.foot.iter().enumerate() {
                let like = t.foot.get(i).or(t.foot.last()).copied();
                out.push(same(f, like.unwrap_or(t.last())));
            }
        }
        // A bone that is two things at once is the first of them.
        let mut seen: Vec<usize> = Vec::new();
        out.retain(|d| {
            let new = !seen.contains(&d.node);
            seen.push(d.node);
            new
        });
        out
    }
}

impl Source {
    /// Plays an animal's clip on another; also says how far over the ground one play goes.
    pub(super) fn play_beast(
        &self,
        p: &Play,
        (from, to): (&Beast, &Beast),
        nodes: &[Node],
        (times, when): (&[f64], &dyn Fn(f64) -> (f64, f64)),
    ) -> (Played, f64) {
        let nodes = &nodes[..to.world.len()];
        let clip = &self.clips[p.which];
        let (start, stop) = p.cut.unwrap_or((0.0, clip.long));
        let turned = from.front[2].atan2(from.front[0]) - to.front[2].atan2(to.front[0]);
        let c = q_axis_angle([0.0, 1.0, 0.0], turned.to_degrees());
        let size = to.high() / from.high();
        let here = |v: V3| scale(q_rot(c, v), size);
        let drives = to.follow(from);
        let mapped: HashMap<usize, usize> = drives
            .iter()
            .enumerate()
            .map(|(k, d)| (d.node, k))
            .collect();
        let carried = |w: &[M4], bone: usize, p: V3| {
            let rest = m_inverse(&from.world[bone]).unwrap_or(M_ID);
            m_point(&w[bone], m_point(&rest, p))
        };
        // How far hips and chest have gone from where they are at rest.
        let (theirs, mine) = (from.ends(), to.ends());
        let holds = [from.torso[0], from.torso[from.torso.len() - 1]];
        let gone = |w: &[M4]| [0, 1].map(|k| sub(carried(w, holds[k], theirs[k]), theirs[k]));
        let body = |w: &[M4]| flat(here(mean(gone(w)[0], gone(w)[1])));
        let (first, last) = (self.world(clip, start), self.world(clip, stop));
        let way = sub(body(&last), body(&first));
        let off = body(&first);
        let off = if len(off) > 0.3 * to.high() {
            off
        } else {
            [0.0; 3]
        };
        let tail = rig::turn_to(q_rot(c, from.tail_way), to.tail_way);
        let tail = match len(from.tail_way) > 1e-9 && len(to.tail_way) > 1e-9 {
            true => tail,
            false => QI,
        };

        let inverse: Vec<M4> = to
            .world
            .iter()
            .map(|m| m_inverse(m).unwrap_or(M_ID))
            .collect();
        let order = super::parents_first(nodes);
        let apart: HashMap<usize, usize> = (to.legs.iter().enumerate())
            .filter(|l| l.1.apart)
            .filter_map(|(k, l)| Some((*l.foot.first()?, k)))
            .collect();
        // Everything where the turns (from rest, in the scene) put it.
        let pose = |turns: &[Q], place: V3, ankles: &[V3]| -> Vec<M4> {
            let mut now = to.world.clone();
            for &i in &order {
                let follow = nodes[i]
                    .parent
                    .map_or(M_ID, |p| m_mul(&now[p], &inverse[p]));
                let Some(&k) = mapped.get(&i) else {
                    now[i] = m_mul(&follow, &to.world[i]);
                    continue;
                };
                let pivot = to.pivots.get(&i).copied();
                let pivot = pivot.unwrap_or(origin(&to.world[i]));
                let at = match apart.get(&i) {
                    _ if i == to.body => place,
                    Some(leg) if !ankles.is_empty() => {
                        let l = &to.legs[*leg];
                        // The ankle may not be just where the foot's own joint is.
                        add(ankles[*leg], q_rot(turns[k], sub(pivot, l.tip)))
                    }
                    _ => m_point(&follow, pivot),
                };
                let (_, r, s) = m_decompose(&to.world[i]);
                let arm = q_rot(turns[k], sub(origin(&to.world[i]), pivot));
                now[i] = m_trs(add(at, arm), q_norm(q_mul(turns[k], r)), s);
            }
            now
        };
        let moved_to = |now: &[M4], i: usize, p: V3| m_point(&now[i], m_point(&inverse[i], p));

        let mut out: Vec<Moves> = drives
            .iter()
            .map(|d| {
                let moves = d.node == to.body || apart.contains_key(&d.node);
                (d.node, moves, Vec::with_capacity(times.len()))
            })
            .collect();
        let middle = to.pivots[&to.body];
        let (hub, their_hub) = (mean(mine[0], mine[1]), mean(theirs[0], theirs[1]));
        let side = cross(to.front, [0.0, 1.0, 0.0]);
        for &t in times {
            let (k, u) = when(t);
            let w = self.world(clip, start + (stop - start) * u);
            let moved = match p.place {
                true => scale(way, -u),
                false => scale(way, k),
            };
            let moved = sub(moved, off);
            let spun = |i: usize| {
                let q = q_mul(turn(&w[i]), back(from.rest(i)));
                q_norm(q_mul(q_mul(c, q), back(c)))
            };
            let rump = spun(from.torso[0]);
            let mut turns: Vec<Q> = drives
                .iter()
                .map(|d| {
                    let (a, b, u) = d.from;
                    let q = match u > 0.0 {
                        true => q_lerp(spun(a), spun(b), u),
                        false => spun(a),
                    };
                    if !d.tail {
                        return q_norm(q);
                    }
                    // A tail that hangs swings as one held out does: each in its own way.
                    let own = q_mul(back(rump), q);
                    q_norm(q_mul(rump, q_mul(q_mul(tail, own), back(tail))))
                })
                .collect();
            // The body: hips and shoulders as high and as far as the other's.
            let (one, two) = (to.torso[0], to.torso[to.torso.len() - 1]);
            let now = pose(&turns, middle, &[]);
            let gone = gone(&w);
            let wrong =
                |i: usize, k: usize| sub(add(mine[k], here(gone[k])), moved_to(&now, i, mine[k]));
            let mut place = add(add(middle, mean(wrong(one, 0), wrong(two, 1))), moved);

            let trunk = q_norm(q_lerp(rump, spun(holds[1]), 0.5));
            let lies = ease(1.6 * q_rot(trunk, side)[1].abs() - 0.5);
            let mut goals: Vec<V3> = (to.legs.iter().zip(&from.legs))
                .map(|(m, t)| {
                    let at = carried(&w, t.last(), t.tip);
                    let up = size * (at[1] - t.tip[1]) / m.high();
                    // It is longer or wider than the other, along its own body.
                    let more = sub(sub(m.tip, hub), here(sub(t.tip, their_hub)));
                    let [_, y, _, w] = trunk;
                    let level = q_norm([0.0, y, 0.0, w]);
                    let lean = q_lerp(level, trunk, lies.max(ease(1.5 * up - 0.25)));
                    let g = add(here(sub(at, their_hub)), q_rot(q_norm(lean), more));
                    add(add(hub, g), moved)
                })
                .collect();
            // Lying down, it lies on the ground and not in it.
            if lies > 0.0 {
                let now = pose(&turns, place, &[]);
                let low = to.trunk.iter().map(|(i, p)| moved_to(&now, *i, *p)[1]);
                let low = low.fold(f64::INFINITY, f64::min);
                let up = (to.floor - low).clamp(0.0, to.high()) * lies;
                place[1] += up;
                goals.iter_mut().for_each(|g| g[1] += up);
            }
            // How each foot is turned. A long paw needs to turn less than a hoof to point its toes.
            let [_, y, _, w_] = trunk;
            let level = q_norm([0.0, y, 0.0, w_]);
            let level = q_lerp(level, trunk, lies);
            let mut paws: Vec<Option<Q>> = Vec::new();
            for ((l, t), g) in to.legs.iter().zip(&from.legs).zip(&mut goals) {
                let theirs = spun(t.last());
                let (much, skin) = match l.foot.first() {
                    Some(_) => {
                        let (a, b) = (t.foot_long(), l.foot_long());
                        let much = if a > 0.0 && b > a { a / b } else { 1.0 };
                        (much, &l.pad)
                    }
                    None if l.one_with_paw() => match (&t.foot[..], from.bones) {
                        ([], true) => (1.0, &l.sole),
                        ([], false) => (0.35, &l.sole),
                        _ => (0.5, &l.sole),
                    },
                    None => {
                        paws.push(None);
                        continue;
                    }
                };
                let q = match much < 1.0 {
                    true => {
                        // High in the air it goes with the leg.
                        let up = ease(2.0 * (g[1] - l.tip[1]) / l.high() - 0.7);
                        let much = much + (1.0 - much) * up;
                        let most = (35.0 + 145.0 * up) / q_angle(level, theirs).max(1e-9);
                        q_norm(q_lerp(level, theirs, much.min(most)))
                    }
                    false => theirs,
                };
                if let Some(foot) = l.foot.first() {
                    let fix = q_mul(q, back(turns[mapped[foot]]));
                    for f in &l.foot {
                        let k = mapped[f];
                        turns[k] = q_norm(q_mul(fix, turns[k]));
                    }
                }
                // Nor does the tip of a foot go into the ground.
                let low = skin.iter().map(|p| g[1] + q_rot(q, sub(*p, l.tip))[1]);
                let rest = skin.iter().map(|p| p[1]).fold(to.floor, f64::min);
                let low = low.fold(f64::INFINITY, f64::min);
                g[1] += (rest - low).clamp(0.0, 0.5 * l.high());
                paws.push(Some(q));
            }
            let stands = |l: &Leg, g: V3| 1.0 - ease((g[1] - l.tip[1]) / (0.2 * l.high()) - 0.25);
            // What of a leg goes with the foot when it is all straight.
            let now = pose(&turns, place, &[]);
            let posed = |now: &[M4], l: &Leg| -> [V3; 3] {
                let top = moved_to(now, l.upper[0].0, l.top);
                let fold = moved_to(now, l.upper[l.upper.len() - 1].0, l.fold);
                let last = l.lower.last().or(l.upper.last()).expect("a leg has a bone");
                [top, fold, moved_to(now, last.0, l.tip)]
            };
            // A leg that does not reach opens first where it has more than one joint.
            let mut opened = Vec::new();
            for (l, g) in to.legs.iter().zip(&goals) {
                if l.upper.len() < 2 || l.lower.is_empty() {
                    continue;
                }
                let [top, fold, tip] = posed(&now, l);
                let knee_at = moved_to(&now, l.upper[0].0, l.upper[1].1);
                let (one, two) = (len(sub(knee_at, top)), len(sub(fold, knee_at)));
                let (is, low) = (len(sub(fold, top)), len(sub(tip, fold)));
                let wants = (len(sub(*g, top)) / 0.97 - low).min(0.97 * (one + two));
                if wants > is {
                    let to = add(top, scale(norm(sub(fold, top)), wants));
                    let at = knee(top, knee_at, to, (one, two), [0.0; 3]);
                    let a = rig::turn_to(sub(knee_at, top), sub(at, top));
                    let b = rig::turn_to(sub(fold, knee_at), sub(to, at));
                    opened.push((l.upper[0].0, a));
                    opened.extend(l.upper[1..].iter().map(|u| (u.0, b)));
                }
            }
            for (i, q) in opened {
                let k = mapped[&i];
                turns[k] = q_norm(q_mul(q, turns[k]));
            }
            let now = pose(&turns, place, &[]);
            let mut drop = [0.0f64; 2];
            for (k, (l, g)) in to.legs.iter().zip(&goals).enumerate() {
                let [top, fold, tip] = posed(&now, l);
                let reach = 0.999 * (len(sub(fold, top)) + len(sub(tip, fold)));
                let d = sub(top, *g);
                let far = d[0].hypot(d[2]);
                if far < reach && d[1] > 0.0 {
                    let much = d[1] - (reach * reach - far * far).sqrt();
                    let much = much.min(0.15 * reach) * stands(l, *g);
                    drop[k / 2] = drop[k / 2].max(much);
                }
            }
            // Only the end of the body that is too high comes down; neck and tail stay as held.
            let hub_at =
                |now: &[M4]| mean(moved_to(now, one, mine[0]), moved_to(now, two, mine[1]));
            let was = hub_at(&now);
            let long = len(sub(mine[1], mine[0])).max(1e-9);
            let lean = ((drop[0] - drop[1]) / long).clamp(-0.5, 0.5).asin();
            let lean = q_axis_angle(q_rot(trunk, side), lean.to_degrees());
            for &i in to.torso.iter().chain(to.legs.iter().flat_map(|l| &l.lead)) {
                if let Some(&k) = mapped.get(&i) {
                    turns[k] = q_norm(q_mul(lean, turns[k]));
                }
            }
            let now = pose(&turns, place, &[]);
            let down = [0.0, 0.5 * (drop[0] + drop[1]), 0.0];
            place = add(place, sub(sub(was, down), hub_at(&now)));
            let now = pose(&turns, place, &[]);
            let mut ankles = Vec::new();
            for ((l, g), paw) in to.legs.iter().zip(&goals).zip(&paws) {
                let [top, fold, tip] = posed(&now, l);
                let mut g = *g;
                if let (Some(q), true) = (paw, l.one_with_paw()) {
                    // The paw is put down first; the two bones above reach for where it begins.
                    let joint = l.upper[1].1;
                    let knee_at = moved_to(&now, l.upper[0].0, joint);
                    let line = norm(sub(l.fold, l.top));
                    let thigh = sub(joint, l.top);
                    let bend = norm(sub(thigh, scale(line, dot(thigh, line))));
                    let long = (len(sub(knee_at, top)), len(sub(fold, knee_at)));
                    let rest = norm(q_rot(trunk, thigh));
                    let near = 0.85 * len(sub(l.fold, l.top));
                    let axis = q_rot(trunk, side);
                    let reach = |lean: f64| {
                        let q = q_mul(q_axis_angle(axis, lean), *q);
                        let shank = q_rot(q, sub(l.tip, l.fold));
                        let hock = sub(g, shank);
                        let whole = rig::turn_to(q_rot(trunk, line), sub(hock, top));
                        let out = q_rot(q_mul(whole, trunk), bend);
                        let at = knee(top, add(top, scale(out, long.0)), hock, long, out);
                        (q, shank, hock, at)
                    };
                    // The paw leans a little where the thigh would rise, or the knee fold, too far.
                    let cost = |lean: f64| {
                        let (_, _, hock, at) = reach(lean);
                        let up = dot(norm(sub(at, top)), rest).clamp(-1.0, 1.0).acos();
                        let up = (up.to_degrees() - 20.0).max(0.0) / 12.0;
                        let fold = (near - len(sub(hock, top))).max(0.0) / (0.15 * near);
                        (lean / 20.0).powi(2) + up * up + fold * fold
                    };
                    // Toes up only: the other way it would come to lie on its back.
                    let (mut lo, mut hi) = (-5.0, 45.0);
                    for _ in 0..24 {
                        let third = (hi - lo) / 3.0;
                        match cost(lo + third) < cost(hi - third) {
                            true => hi -= third,
                            false => lo += third,
                        }
                    }
                    let (q, shank, hock, at) = reach(0.5 * (lo + hi));
                    let there = add(at, scale(norm(sub(hock, at)), long.1));
                    let mut bend = |bones: &[(usize, V3)], q: Q| {
                        for b in bones {
                            let k = mapped[&b.0];
                            turns[k] = q_norm(q_mul(q, turns[k]));
                        }
                    };
                    bend(&l.upper[..1], rig::turn_to(sub(knee_at, top), sub(at, top)));
                    bend(
                        &l.upper[1..],
                        rig::turn_to(sub(fold, knee_at), sub(there, at)),
                    );
                    let fix = q_mul(rig::turn_to(shank, sub(g, there)), q);
                    let was = turns[mapped[&l.lower[0].0]];
                    for b in &l.lower {
                        let k = mapped[&b.0];
                        turns[k] = q_norm(q_mul(q_mul(fix, back(was)), turns[k]));
                    }
                    ankles.push(add(there, q_rot(fix, sub(l.tip, l.fold))));
                    continue;
                }
                let low = l.lower.first().map_or(QI, |b| turns[mapped[&b.0]]);
                let mut bend = |bones: &[(usize, V3)], q: Q| {
                    for b in bones {
                        let k = mapped[&b.0];
                        turns[k] = q_norm(q_mul(q, turns[k]));
                    }
                };
                if l.lower.is_empty() {
                    let q = rig::turn_to(sub(tip, top), sub(g, top));
                    bend(&l.upper, q);
                    ankles.push(add(top, q_rot(q, sub(tip, top))));
                    continue;
                }
                let long = (len(sub(fold, top)), len(sub(tip, fold)));
                let solve = |g: V3| {
                    // It folds its own way, whichever way the whole leg points.
                    let line = q_rot(trunk, sub(l.tip, l.top));
                    let whole = rig::turn_to(line, sub(g, top));
                    let out = q_rot(q_mul(whole, trunk), l.out);
                    let at = knee(top, add(top, scale(out, long.0)), g, long, out);
                    let (a, b) = (sub(at, top), sub(g, at));
                    (
                        at,
                        rig::turn_to(sub(fold, top), a),
                        rig::turn_to(sub(tip, fold), b),
                    )
                };
                let (mut at, mut a, mut b) = solve(g);
                if !l.sole.is_empty() {
                    // A leaning sole stands on its edge, not with its middle.
                    let q = q_mul(b, low);
                    let edge = l.sole.iter().map(|p| add(at, q_rot(q, sub(*p, l.fold)))[1]);
                    g[1] += (g[1] - edge.fold(f64::INFINITY, f64::min)).max(0.0);
                    (at, a, b) = solve(g);
                }
                bend(&l.upper, a);
                bend(&l.lower, b);
                ankles.push(add(at, q_rot(b, sub(tip, fold))));
            }
            let now = pose(&turns, place, &ankles);
            // Where the other's head is down at the ground, so is this one's, however long its neck.
            let now = match self.stoop((from, to), &w, &now, size, lies) {
                Some(q) => {
                    for &i in &to.neck {
                        let k = mapped[&i];
                        turns[k] = q_norm(q_mul(q, turns[k]));
                    }
                    pose(&turns, place, &ankles)
                }
                None => now,
            };
            for (k, d) in drives.iter().enumerate() {
                let up = nodes[d.node].parent.map_or(M_ID, |p| now[p]);
                let local = m_mul(&m_inverse(&up).unwrap_or(M_ID), &now[d.node]);
                let turn = q_norm(q_mul(back(turn(&up)), turn(&now[d.node])));
                let (mut p, _, _) = m_decompose(&local);
                if to.bones && !out[k].1 {
                    p = nodes[d.node].t;
                }
                out[k].2.push((p, turn));
            }
        }
        for n in &mut out {
            n.1 |= n.2.iter().any(|p| len(sub(p.0, nodes[n.0].t)) > 1e-5);
        }
        out.sort_by_key(|n| n.0);
        let legs = to.legs.iter().flat_map(|l| l.upper.iter().chain(&l.lower));
        let solid = to.torso.iter().chain(&to.neck).chain(&to.head).copied();
        let solid = solid.chain(legs.map(|b| b.0)).filter(|_| to.bones);
        let played = Played {
            body: to.body,
            solid: solid.collect(),
            name: String::new(),
            plays: 1,
            times: times.to_vec(),
            nodes: out,
        };
        (played, len(way))
    }

    /// How much further the neck bends for the head to be as low as the other's.
    fn stoop(
        &self,
        (from, to): (&Beast, &Beast),
        w: &[M4],
        now: &[M4],
        size: f64,
        lies: f64,
    ) -> Option<Q> {
        let (Some(theirs), Some(mine), Some(&base)) = (from.head, to.head, to.neck.first()) else {
            return None;
        };
        let joint = |i: usize| {
            let rest = m_inverse(&to.world[i]).unwrap_or(M_ID);
            let p = to.pivots.get(&i).copied();
            m_point(&now[i], m_point(&rest, p.unwrap_or(origin(&to.world[i]))))
        };
        let (a, b) = (joint(base), joint(mine));
        // Measured at the muzzle where there is one to see.
        let at = |b: &Beast, now: &[M4], head: usize| {
            let rest = m_inverse(&b.world[head]).unwrap_or(M_ID);
            let p = match (from.muzzle, to.muzzle) {
                (Some(_), Some(_)) => b.muzzle.map(|m| m_point(&now[head], m_point(&rest, m))),
                _ => None,
            };
            // A part's own place may be anywhere; where it turns is on the neck.
            let joint = b.pivots.get(&head).copied();
            let joint = joint.unwrap_or(origin(&b.world[head]));
            p.unwrap_or(m_point(&now[head], m_point(&rest, joint)))
        };
        let high = at(from, w, theirs)[1] - from.floor;
        let chest = from.ends()[1][1] - from.floor;
        let much = ease(2.0 - 3.0 * high / chest) * (1.0 - lies);
        let here = at(to, now, mine);
        let mut up = (to.floor + size * high - here[1]) * much;
        // And the head is never under the ground.
        let rest = m_inverse(&to.world[mine]).unwrap_or(M_ID);
        let skull = to.skull.iter();
        let skull = skull.map(|p| m_point(&now[mine], m_point(&rest, *p))[1]);
        let low = skull.fold(f64::INFINITY, f64::min);
        up = up.max(to.floor - low);
        if up == 0.0 || !up.is_finite() {
            return None;
        }
        let arm = sub(b, a);
        let low = (arm[1] + up).clamp(-0.95 * len(arm), 0.95 * len(arm));
        let ahead = norm(flat(arm));
        let far = (dot(arm, arm) - low * low).max(0.0).sqrt();
        let there = [ahead[0] * far, low, ahead[2] * far];
        Some(rig::turn_to(arm, there))
    }
}
