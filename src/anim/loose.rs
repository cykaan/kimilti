// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Parts that hang and swing by themselves (`sarkan`): a cape, hair, a tail, ears, a flag.
//!
//! Each part is a weight on the end of a rod that turns where the part is fixed. Gravity, the air
//! and the pull of its own shape act on it while whatever it hangs from moves as planned, and it
//! stays out of the figure's body. As it is made is how it rests, so a clip in which nothing
//! moves leaves it alone, and clips that begin and end standing join up.

use super::*;
use crate::rig;

/// Parts that swing, with how each is turned all through the clip.
#[derive(Default)]
pub(super) struct Loose {
    parts: Vec<Swung>,
    every: f64,
}

struct Swung {
    node: usize,
    /// Where it turns, for its parent.
    pivot: V3,
    /// Written with its place, as a part that does not turn about its own origin.
    whole: bool,
    turns: Vec<Q>,
    times: Vec<f64>,
}

impl Loose {
    fn of(&self, ni: usize) -> Option<&Swung> {
        self.parts.iter().find(|p| p.node == ni)
    }

    /// How the part is turned, and about what, as its parent sees it.
    pub fn turn(&self, ni: usize, t: f64) -> Option<(V3, Q)> {
        let p = self.of(ni)?;
        let last = p.turns.len().checked_sub(1)?;
        let x = (t / self.every).clamp(0.0, last as f64);
        let k = (x as usize).min(last.saturating_sub(1));
        let to = p.turns[(k + 1).min(last)];
        Some((p.pivot, q_lerp(p.turns[k], to, x - k as f64)))
    }

    /// The nodes that swing, the moments they have keys at, and whether they change place.
    pub fn keys(&self) -> impl Iterator<Item = (usize, Vec<f64>, bool)> + '_ {
        let all = self.parts.iter();
        all.map(|p| (p.node, p.times.clone(), p.whole))
    }
}

/// A part while it is worked out.
struct Rod {
    node: usize,
    /// The rod it hangs from, or else the node.
    up: Option<usize>,
    parent: usize,
    /// For its parent at rest: where it is fixed and where it ends.
    pivot: V3,
    tip: V3,
    bone: bool,
    /// How quickly its shape pulls it back, and how soon it comes to rest.
    stiff: f64,
    pull: f64,
    damp: f64,
    /// What keeps it up at rest, in the scene, and how its parent is turned there.
    held: V3,
    stood: Q,
    /// To its edges from its end, for one that is wide; and half its thickness.
    wide: V3,
    thick: f64,
    /// How fast the air goes by it.
    wind: V3,
}

/// A box of the figure's body to stay out of, as its node sees it.
struct Solid {
    /// From the scene to its own axes at rest, for a bone; its box is then as the scene has it.
    still: M4,
    node: usize,
    lo: V3,
    hi: V3,
}

/// The way out of a box: along which of its sides, and up or down it.
type Side = Option<(usize, f64)>;

const DT: f64 = 1.0 / 240.0;
const SUB: usize = 4;
/// How much of what a part pulls at comes to the one it hangs from.
const DRAWN: f64 = 0.9;

fn back(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}

/// How stiff a part is by its name, from a loose cloth (0) to a rod (1); `None` for a name that
/// says nothing of the kind.
fn usual(name: &str) -> Option<f64> {
    let words: Vec<String> = rig::words(name)
        .iter()
        .map(|w| crate::lang::fold(w))
        .collect();
    // Whole words, or more of them: a chair is not hair.
    let is = |w: &str, a: &str| {
        let more = w.strip_prefix(a);
        more.is_some_and(|m| ["", "s", "lar", "ler"].contains(&m))
    };
    let has = |all: &[&str]| words.iter().any(|w| all.iter().any(|a| is(w, a)));
    Some(match () {
        () if has(&["ear", "ears", "kulak", "horn", "antenna", "anten"]) => 0.7,
        () if has(&[
            "hair",
            "fronthair",
            "backhair",
            "sidehair",
            "hairback",
            "hairfront",
            "sac",
            "bangs",
            "fringe",
            "kakul",
            "kâkul",
            "braid",
            "orgu",
            "pony",
            "ponytail",
            "pigtail",
        ]) =>
        {
            0.3
        }
        () if has(&["tail", "kuyruk"]) => 0.35,
        () if has(&[
            "cape", "cloak", "pelerin", "skirt", "etek", "coat", "cloth", "scarf", "atki", "dress",
            "robe", "flag", "bayrak", "ribbon", "kurdele", "tassel", "sash", "kusak",
        ]) =>
        {
            0.08
        }
        () if has(&[
            "tie", "kravat", "rope", "halat", "chain", "zincir", "strap", "kayis", "necklace",
            "kolye",
        ]) =>
        {
            0.1
        }
        // What VRoid calls everything that swings.
        () if has(&["sec"]) => 0.65,
        () => return None,
    })
}

impl Plan {
    /// Lets the script's `sarkan` parts swing in this clip.
    pub(crate) fn add_loose(
        &mut self,
        glb: &Glb,
        script: &Script,
        all: &Script,
        zup: bool,
    ) -> Result<(), String> {
        let world = rig::world(&self.nodes);
        let bones = rig::joints(glb, self.nodes.len());
        if all.dangles.is_empty() {
            return Ok(());
        }
        let flesh = rig::flesh(glb, &self.nodes, &world).unwrap_or_default();
        let mut rods: Vec<Rod> = Vec::new();
        for d in &all.dangles {
            let at = |e: String| format!("line {}: {e}", d.line);
            let wind = d.wind.map_or([0.0; 3], |w| to_file(w, zup));
            let mut mine = Vec::new();
            if d.parts.is_empty() {
                let driven = |i: usize| self.links.iter().any(|l| l.bone == i);
                mine.extend((0..self.nodes.len()).filter(|&i| {
                    let n = &self.nodes[i];
                    bones[i] && n.mesh.is_none() && !driven(i) && usual(&n.name).is_some()
                }));
                // An end of a chain only says where the last part ends.
                let ends = |i: &usize| !self.nodes.iter().any(|n| n.parent == Some(*i));
                mine.retain(|i| !ends(i) || !named_end(&self.nodes[*i].name));
                if mine.is_empty() {
                    return Err(at("no bones named for hair, a cape, a skirt, a tail or ears here; name the parts: sarkan sac1 sac2".into()));
                }
            }
            for n in &d.parts {
                mine.push(find_node(&self.nodes, n).map_err(at)?);
            }
            for i in mine {
                if rods.iter().any(|r| r.node == i) {
                    continue;
                }
                let name = &self.nodes[i].name;
                if self.nodes[i].parent.is_none() {
                    return Err(at(format!(
                        "'{name}' hangs from nothing; say from what: sarkan {name} -> govde"
                    )));
                };
                let stiff = d.stiff.or(usual(name)).unwrap_or(0.15);
                let made = self.rod(glb, &world, &bones, &flesh, i, stiff);
                if made.is_none() && !d.parts.is_empty() {
                    return Err(at(format!(
                        "'{name}' has no shape and no length, so nothing of it can swing"
                    )));
                }
                rods.extend(made.map(|r| Rod { wind, ..r }));
            }
        }
        if rods.is_empty() {
            return Ok(());
        }
        // From the top down.
        let deep = |mut i: usize| {
            let mut n = 0;
            while let Some(p) = self.nodes[i].parent {
                (i, n) = (p, n + 1);
            }
            n
        };
        rods.sort_by_key(|r| (deep(r.node), r.node));
        for k in 0..rods.len() {
            rods[k].up = rods[..k].iter().position(|r| r.node == rods[k].parent);
        }
        // At rest each holds up the ones that hang from it as well as itself.
        let ways: Vec<V3> = rods
            .iter()
            .map(|r| norm(m_dir(&world[r.parent], sub(r.tip, r.pivot))))
            .collect();
        let mut load = vec![[0.0, -1.0, 0.0]; rods.len()];
        for j in (0..rods.len()).rev() {
            let along = scale(ways[j], dot(load[j], ways[j]));
            rods[j].held = sub(along, load[j]);
            if let Some(u) = rods[j].up {
                let n = rods.iter().filter(|r| r.up == Some(u)).count() as f64;
                load[u] = add(load[u], scale(along, DRAWN / n));
            }
        }
        let (solids, unit) = self.solids(glb, all, &rods, (&flesh, &world))?;
        self.swing_all(rods, solids, unit, script.looped);
        Ok(())
    }

    /// Measures a part that hangs: where it is fixed, where it ends.
    fn rod(
        &self,
        glb: &Glb,
        world: &[M4],
        bones: &[bool],
        flesh: &[(usize, V3)],
        node: usize,
        stiff: f64,
    ) -> Option<Rod> {
        let n = &self.nodes[node];
        let parent = n.parent?;
        let bone = bones[node] && n.mesh.is_none();
        let local = local_matrix(n);
        let own = |c: usize| m_point(&local, self.nodes[c].t);
        let kids: Vec<usize> = (0..self.nodes.len())
            .filter(|&c| self.nodes[c].parent == Some(node))
            .collect();
        let boxed = node_bounds(glb, &self.nodes, node).filter(|_| !bone);
        let (mut wide, mut thick) = ([0.0; 3], 0.0);
        let (pivot, tip) = if let Some((lo, hi)) = boxed {
            let mid = scale(add(lo, hi), 0.5);
            let mut pivot = joint(glb, &self.nodes, node).unwrap_or([mid[0], hi[1], mid[2]]);
            let up = m_inverse(&world[parent]).unwrap_or(M_ID);
            let up = norm(m_dir(&up, [0.0, 1.0, 0.0]));
            // Its long way: the one it hangs down, if that is nearly as long as any.
            let most = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
            let long = |k: usize| (hi[k] - lo[k]) * (0.5 + 0.5 * up[k].abs());
            let far = sub(mid, pivot);
            let out = (0..3).find(|&k| far[k].abs() > 0.4 * most);
            let k = out.unwrap_or_else(|| {
                (0..3)
                    .max_by(|&a, &b| long(a).total_cmp(&long(b)))
                    .unwrap_or(1)
            });
            let half = 0.5 * (hi[k] - lo[k]);
            // Lying on what it hangs from, it is fixed by the end away from the next one, or by
            // its upper end.
            let mut down = far[k].signum();
            if far[k].abs() < 0.6 * half {
                let next = kids
                    .iter()
                    .find_map(|&c| node_bounds(glb, &self.nodes, c))
                    .map(|(a, b)| m_point(&local, scale(add(a, b), 0.5))[k] - mid[k]);
                down = match next {
                    Some(d) if d.abs() > 0.2 * half => d.signum(),
                    _ if up[k].abs() > 0.3 => -up[k].signum(),
                    _ => down,
                };
                pivot[k] = mid[k] - down * half;
            }
            let mut tip = mid;
            tip[k] += down * half;
            let size = sub(hi, lo);
            let mut rest: Vec<usize> = (0..3).filter(|&c| c != k).collect();
            rest.sort_by(|&a, &b| size[b].total_cmp(&size[a]));
            thick = 0.5 * size[rest[1]] * len(m_dir(&world[parent], [0.0, 1.0, 0.0]));
            if size[rest[0]] > 2.0 * size[rest[1]] {
                wide[rest[0]] = 0.4 * size[rest[0]];
            }
            (pivot, tip)
        } else {
            let there: Vec<V3> = kids.iter().map(|&c| own(c)).collect();
            let far = |p: &V3| len(sub(*p, n.t)) > 1e-9;
            let there: Vec<V3> = there.into_iter().filter(far).collect();
            let tip = if there.is_empty() {
                // To the far side of its flesh, or as long again as the one before.
                let mine: Vec<V3> = flesh.iter().filter(|f| f.0 == node).map(|f| f.1).collect();
                let into = m_inverse(&world[parent]).unwrap_or(M_ID);
                let sum = mine.iter().fold([0.0; 3], |s, p| add(s, *p));
                let to = sub(
                    m_point(&into, scale(sum, 1.0 / mine.len().max(1) as f64)),
                    n.t,
                );
                let to = if mine.is_empty() { n.t } else { scale(to, 2.0) };
                add(n.t, to)
            } else {
                let sum = there.iter().fold([0.0; 3], |s, p| add(s, *p));
                scale(sum, 1.0 / there.len() as f64)
            };
            (n.t, tip)
        };
        let way = m_dir(&world[parent], sub(tip, pivot));
        if len(way) < 1e-6 {
            return None;
        }
        let pull = 26.0 * stiff.powf(1.15);
        Some(Rod {
            node,
            up: None,
            parent,
            pivot,
            tip,
            bone,
            stiff,
            pull,
            damp: 2.6 + 0.45 * pull,
            held: [0.0; 3],
            stood: m_decompose(&world[parent]).1,
            wide: m_dir(&world[parent], wide),
            thick,
            wind: [0.0; 3],
        })
    }

    /// The trunk, head and legs of the figures these hang on, and how tall they are next to a
    /// person (1 where there is nobody).
    fn solids(
        &self,
        glb: &Glb,
        all: &Script,
        rods: &[Rod],
        (flesh, world): (&[(usize, V3)], &[M4]),
    ) -> Result<(Vec<Solid>, f64), String> {
        let under = |body: usize| {
            let on = |mut i: usize| loop {
                if i == body {
                    return true;
                }
                match self.nodes[i].parent {
                    Some(p) => i = p,
                    None => return false,
                }
            };
            rods.iter().any(|r| on(r.node))
        };
        let mut out: Vec<Solid> = Vec::new();
        let mut tall = (f64::INFINITY, f64::NEG_INFINITY);
        for (_, name, limbs) in &all.figures {
            let Ok(body) = find_node(&self.nodes, name) else {
                continue;
            };
            if !under(body) {
                continue;
            }
            let stand = self.links.iter().find(|l| l.bone == body);
            let mut mine: Vec<usize> = Vec::new();
            if let Some(s) = stand {
                for l in self.links.iter().filter(|l| l.body == s.body) {
                    let arm = rig::is_arm(&self.nodes[l.bone].name) && !limbs.four;
                    if !arm && !mine.contains(&l.part) {
                        mine.push(l.part);
                    }
                }
            } else if self.nodes[body].mesh.is_some()
                || node_bounds(glb, &self.nodes, body).is_some()
            {
                mine.push(body);
                let parts = limbs.legs.iter().chain(&limbs.knees).chain(&limbs.head);
                for p in parts {
                    mine.push(find_node(&self.nodes, p)?);
                }
            }
            for i in mine {
                let own = self.trunk(i, flesh, world).or_else(|| {
                    let back = m_inverse(&local_matrix(&self.nodes[i]))?;
                    own_bounds(glb, &self.nodes, i, &back)
                });
                let Some((lo, hi)) = own else { continue };
                let (a, b) = box_through(&rest_world(&self.nodes, i), (lo, hi));
                tall = (tall.0.min(a[1]), tall.1.max(b[1]));
                out.push(Solid {
                    still: M_ID,
                    node: i,
                    lo,
                    hi,
                });
            }
            for (i, (lo, hi)) in self.borrowed_trunks(body, flesh) {
                tall = (tall.0.min(lo[1]), tall.1.max(hi[1]));
                let still = m_inverse(&world[i]).unwrap_or(M_ID);
                out.push(Solid {
                    still,
                    node: i,
                    lo,
                    hi,
                });
            }
        }
        let unit = (tall.1 - tall.0) / 1.75;
        Ok((
            out,
            if unit.is_finite() && unit > 1e-6 {
                unit
            } else {
                1.0
            },
        ))
    }

    /// A box round most of the flesh a stand-in's part carries: a sleeve or a fold of cloth that
    /// sticks out does not count.
    fn trunk(&self, part: usize, flesh: &[(usize, V3)], world: &[M4]) -> Option<(V3, V3)> {
        let solid = |l: &&Link| !matches!(l.follow, Follow::Foot { .. });
        let l = self.links.iter().filter(solid).find(|l| l.part == part)?;
        let stance = m_mul(&l.rest, &m_inverse(&world[l.bone])?);
        let holder = |mut i: usize| loop {
            if let Some(l) = self.links.iter().filter(solid).find(|l| l.bone == i) {
                return Some(l.part);
            }
            i = self.nodes[i].parent?;
        };
        let mut holds: Vec<Option<bool>> = vec![None; self.nodes.len()];
        let mut mine: Vec<V3> = Vec::new();
        for (b, p) in flesh {
            // What swings is not what it swings round.
            let is = *holds[*b].get_or_insert_with(|| {
                usual(&self.nodes[*b].name).is_none() && holder(*b) == Some(part)
            });
            if is {
                mine.push(m_point(&stance, *p));
            }
        }
        most_of(&mine)
    }

    /// The same for the bones of a figure that plays a borrowed clip, in the scene at rest.
    fn borrowed_trunks(&self, body: usize, flesh: &[(usize, V3)]) -> Vec<(usize, (V3, V3))> {
        let Some((all, solid)) = self.borrower(body) else {
            return Vec::new();
        };
        let mut mine: Vec<Vec<V3>> = vec![Vec::new(); solid.len()];
        for (b, p) in flesh {
            let mut i = *b;
            let swings = usual(&self.nodes[i].name).is_some();
            while !all.contains(&i) {
                let Some(up) = self.nodes[i].parent else {
                    break;
                };
                i = up;
            }
            if let Some(k) = solid.iter().position(|s| *s == i).filter(|_| !swings) {
                mine[k].push(*p);
            }
        }
        let boxes = solid.into_iter().zip(&mine);
        boxes.filter_map(|(i, m)| Some((i, most_of(m)?))).collect()
    }

    fn swing_all(&mut self, rods: Vec<Rod>, solids: Vec<Solid>, unit: f64, looped: bool) {
        let every = (self.duration / 30_000.0).max(DT * SUB as f64);
        let steps = (self.duration / every).ceil().max(1.0) as usize;
        let every = self.duration / steps as f64;
        let time = |k: usize| self.duration * k as f64 / steps as f64;
        // A figure that steps on the spot is one the ground goes by under, and the air with it.
        let speed = self.info["speed"].as_f64().unwrap_or(0.0);
        let front: V3 = std::array::from_fn(|k| self.info["front"][k].as_f64().unwrap_or(0.0));
        let round = looped || speed > 0.0;
        // What they hang from, and what is in their way, moment by moment.
        let frames: Vec<Vec<M4>> = (0..=steps)
            .map(|k| {
                let root = |r: &Rod| match r.up {
                    Some(_) => M_ID,
                    None => self.world_of(r.parent, time(k)),
                };
                rods.iter().map(root).collect()
            })
            .collect();
        let still = |a: &M4, b: &M4| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-7);
        let moves = frames
            .iter()
            .any(|f| !f.iter().zip(&frames[0]).all(|(a, b)| still(a, b)));
        let own = |r: &Rod| {
            let n = &self.nodes[r.node];
            (0..=steps).any(|k| self.moved_at(r.node, time(k)).1 != n.r)
        };
        if !moves
            && speed == 0.0
            && rods.iter().all(|r| len(r.wind) < 1e-9)
            && !rods.iter().any(own)
        {
            // As it is made is how it hangs.
            let rest = |r: &Rod| {
                !still(
                    &self.world_of(r.parent, 0.0),
                    &rest_world(&self.nodes, r.parent),
                )
            };
            if !rods.iter().any(|r| r.up.is_none() && rest(r)) {
                return;
            }
        }
        // What each part does anyway, in its parent.
        let natural: Vec<Vec<M4>> = rods
            .iter()
            .map(|r| {
                let rest = m_inverse(&local_matrix(&self.nodes[r.node])).unwrap_or(M_ID);
                let at = |k: usize| {
                    let (t, q, s) = self.moved_at(r.node, time(k));
                    m_mul(&m_trs(t, q, s), &rest)
                };
                let first = at(0);
                let moving = (1..=steps).map(at).collect::<Vec<_>>();
                if moving.iter().all(|m| still(m, &first)) {
                    vec![first]
                } else {
                    std::iter::once(first).chain(moving).collect()
                }
            })
            .collect();
        let blocks: Vec<Vec<M4>> = (0..=steps)
            .map(|k| {
                solids
                    .iter()
                    .map(|s| m_mul(&self.world_of(s.node, time(k)), &s.still))
                    .collect()
            })
            .collect();
        let world = rig::world(&self.nodes);
        // Which side of each box each point is on as made; none for one that is inside.
        let points = |r: &Rod| -> [V3; 5] { [0.0, 0.5, -0.5, 1.0, -1.0].map(|k| scale(r.wide, k)) };
        let sides: Vec<Vec<[Side; 5]>> = rods
            .iter()
            .map(|r| {
                let tip = m_point(&world[r.parent], r.tip);
                let of = |s: &Solid| {
                    let back = m_inverse(&world[s.node]).unwrap_or(M_ID);
                    points(r).map(|p| {
                        let p = m_point(&back, add(tip, p));
                        (0..3)
                            .flat_map(|k| [(k, 1.0, p[k] - s.hi[k]), (k, -1.0, s.lo[k] - p[k])])
                            .max_by(|a, b| a.2.total_cmp(&b.2))
                            .filter(|o| o.2 > 0.0)
                            .map(|o| (o.0, o.1))
                    })
                };
                solids.iter().map(of).collect()
            })
            .collect();
        let gravity = 9.81 * unit;
        let at = |m: &[M4], k: usize| m[k.min(m.len() - 1)];
        let between = |a: &M4, b: &M4, x: f64| {
            if x <= 0.0 || still(a, b) {
                return *a;
            }
            let ((t, q, s), (t1, q1, s1)) = (m_decompose(a), m_decompose(b));
            m_trs(lerp(t, t1, x), q_lerp(q, q1, x), lerp(s, s1, x))
        };
        let long = self.duration;
        let gust = |t: f64| {
            let wave = |every: f64, off: f64| {
                let n = (long / every).round().max(1.0);
                (std::f64::consts::TAU * (n * t / long + off)).sin()
            };
            1.0 + 0.4 * wave(1.9, 0.0) + 0.25 * wave(0.8, 0.3)
        };
        let mut tips: Vec<V3> = Vec::new();
        let mut going = vec![[0.0; 3]; rods.len()];
        let mut fixed: Vec<V3> = Vec::new();
        // Where each would end if it did not swing.
        let mut meant: Vec<V3> = Vec::new();
        // One small step to the moment `k + x`; gives how each is turned, as its parent sees it.
        let mut step = |k: usize, x: f64, dt: f64, jump: bool| -> Vec<Q> {
            let next = (k + 1).min(steps);
            let mut placed: Vec<M4> = Vec::with_capacity(rods.len());
            let mut out = Vec::with_capacity(rods.len());
            let mut drawn = vec![[0.0; 3]; rods.len()];
            let walls: Vec<M4> = (0..solids.len())
                .map(|s| between(&blocks[k][s], &blocks[next][s], x))
                .collect();
            let gusts = gust(time(k) + x * every);
            for (j, r) in rods.iter().enumerate() {
                let up = match r.up {
                    Some(u) => placed[u],
                    None => between(&frames[k][j], &frames[next][j], x),
                };
                let does = between(&at(&natural[j], k), &at(&natural[j], next), x);
                let frame = m_mul(&up, &does);
                let pivot = m_point(&frame, r.pivot);
                let way = sub(m_point(&frame, r.tip), pivot);
                let reach = len(way);
                if tips.len() <= j {
                    tips.push(add(pivot, way));
                    fixed.push(pivot);
                    meant.push(add(pivot, way));
                }
                if jump {
                    // Round to the beginning again, wherever that is.
                    tips[j] = add(tips[j], sub(pivot, fixed[j]));
                    (fixed[j], meant[j]) = (pivot, add(pivot, way));
                }
                let (_, turned, _) = m_decompose(&up);
                let prop = q_rot(q_mul(turned, back(r.stood)), r.held);
                let blown = sub(going[j], sub(scale(r.wind, gusts), scale(front, speed)));
                let mut a = scale(sub(add(pivot, way), tips[j]), r.pull * r.pull);
                a = add(a, scale(add(prop, [0.0, -1.0, 0.0]), gravity));
                a = sub(a, scale(blown, 0.9 / unit * len(blown)));
                let along = scale(sub(add(pivot, way), meant[j]), 1.0 / dt);
                let v = add(going[j], scale(add(a, scale(along, r.damp)), dt));
                let v = scale(v, 1.0 / (1.0 + r.damp * dt));
                let kept = |p: V3| add(pivot, scale(norm(sub(p, pivot)), reach));
                let loose = add(tips[j], scale(v, dt));
                let mut p = kept(loose);
                drawn[j] = sub(p, loose);
                // Cloth does not fold sharply.
                let bent = rig::turn_to(norm(way), norm(sub(p, pivot)));
                let most_bent: f64 = if r.up.is_some() {
                    72.0 - 85.0 * r.stiff
                } else {
                    118.0 - 80.0 * r.stiff
                }
                .max(12.0);
                let far = q_angle(QI, bent);
                if far > most_bent {
                    p = add(pivot, q_rot(q_lerp(QI, bent, most_bent / far), way));
                }
                let (_, level, _) =
                    m_decompose(&m_mul(&up, &m_trs([0.0; 3], back(r.stood), [1.0; 3])));
                let free = p;
                for _ in 0..2 {
                    let mut most = [0.0; 3];
                    for (s, solid) in solids.iter().enumerate() {
                        let Some(inside) = m_inverse(&walls[s]) else {
                            continue;
                        };
                        for (o, side) in points(r).iter().zip(&sides[j][s]) {
                            let Some((c, sign)) = *side else { continue };
                            let q = add(p, q_rot(level, *o));
                            let own = m_point(&inside, q);
                            let gap = r.thick * len(m_dir(&inside, [0.0, 1.0, 0.0]));
                            if (0..3).any(|k| {
                                own[k] < solid.lo[k] - gap * f64::from(u8::from(k == c))
                                    || own[k] > solid.hi[k] + gap * f64::from(u8::from(k == c))
                            }) {
                                continue;
                            }
                            let mut out = own;
                            out[c] = if sign > 0.0 {
                                solid.hi[c] + gap
                            } else {
                                solid.lo[c] - gap
                            };
                            let by = sub(m_point(&walls[s], out), q);
                            if len(by) > len(most) {
                                most = by;
                            }
                        }
                    }
                    if len(most) == 0.0 {
                        break;
                    }
                    p = kept(add(p, most));
                }
                // What it runs into takes its speed that way, and does not throw it back.
                let pushed = sub(p, free);
                going[j] = scale(sub(free, tips[j]), 1.0 / dt);
                if len(pushed) > 1e-12 {
                    let n = norm(pushed);
                    let into = dot(sub(going[j], along), n).min(0.0);
                    going[j] = sub(going[j], scale(n, into));
                }
                // Never much faster than what it hangs from.
                let fast = len(sub(going[j], along));
                if fast > 7.0 * unit {
                    let way = norm(sub(going[j], along));
                    going[j] = add(along, scale(way, 7.0 * unit));
                }
                (tips[j], fixed[j], meant[j]) = (p, pivot, add(pivot, way));
                let q = rig::turn_to(norm(way), norm(sub(p, pivot)));
                let q = q_norm(q_mul(q_mul(back(turned), q), turned));
                out.push(q);
                let local = m_mul(
                    &about(m_point(&does, r.pivot), &m_trs([0.0; 3], q, [1.0; 3])),
                    &does,
                );
                placed.push(m_mul(
                    &m_mul(&up, &local),
                    &local_matrix(&self.nodes[r.node]),
                ));
            }
            // Each draws on the one it hangs from as much as that one holds it; without this the
            // ends of a long chain whip about.
            for (j, r) in rods.iter().enumerate() {
                if let Some(u) = r.up {
                    let n = rods.iter().filter(|o| o.up == Some(u)).count() as f64;
                    going[u] = sub(going[u], scale(drawn[j], DRAWN / (n * dt)));
                }
            }
            out
        };
        let sub_dt = every / SUB as f64;
        let mut turns: Vec<Vec<Q>> = Vec::new();
        if round {
            // Round and round until it goes the same way every time.
            let rounds = (4.0 / long).ceil() as usize + 2;
            for n in 0..rounds {
                turns.clear();
                turns.push(step(0, 0.0, sub_dt, n > 0));
                for k in 0..steps {
                    let mut last = Vec::new();
                    for x in 1..=SUB {
                        last = step(k, x as f64 / SUB as f64, sub_dt, false);
                    }
                    turns.push(last);
                }
            }
            // What little is still missing at the seam, spread over the whole.
            let (first, last) = (turns[0].clone(), turns[steps].clone());
            for (k, now) in turns.iter_mut().enumerate() {
                for (j, q) in now.iter_mut().enumerate() {
                    let off = q_mul(first[j], back(last[j]));
                    *q = q_norm(q_mul(q_lerp(QI, off, k as f64 / steps as f64), *q));
                }
            }
        } else {
            // It hung still before, and is brought to rest at the end, so clips join up.
            let rest = |step: &mut dyn FnMut(usize, f64, f64, bool) -> Vec<Q>, k: usize| {
                let mut last = Vec::new();
                for _ in 0..720 {
                    last = step(k, 0.0, DT, false);
                }
                last
            };
            turns.push(rest(&mut step, 0));
            for k in 0..steps {
                let mut last = Vec::new();
                for x in 1..=SUB {
                    last = step(k, x as f64 / SUB as f64, sub_dt, false);
                }
                turns.push(last);
            }
            let end = rest(&mut step, steps);
            let ease = (0.3 * long).min(0.35);
            for (k, now) in turns.iter_mut().enumerate() {
                let x = ((time(k) - (long - ease)) / ease).clamp(0.0, 1.0);
                let x = x * x * (3.0 - 2.0 * x);
                for (q, to) in now.iter_mut().zip(&end) {
                    *q = q_lerp(*q, *to, x);
                }
            }
        }
        let parts = rods
            .iter()
            .enumerate()
            .map(|(j, r)| Swung {
                node: r.node,
                pivot: r.pivot,
                whole: !r.bone,
                turns: turns.iter().map(|t| t[j]).collect(),
                times: Vec::new(),
            })
            .collect();
        self.loose = Loose { parts, every };
        for j in 0..self.loose.parts.len() {
            let ni = self.loose.parts[j].node;
            let all = self.loose.parts[j].turns[0];
            let times = face::thin(self.duration, self.fps, vec![0.0], &|t| {
                let (_, q) = self.loose.turn(ni, t).expect("just made");
                // The same hemisphere all along.
                let near = (0..4).map(|k| q[k] * all[k]).sum::<f64>() < 0.0;
                q.map(|c| if near { -3.0 * c } else { 3.0 * c }).to_vec()
            });
            self.loose.parts[j].times = times;
        }
    }
}

/// `sac3_end`, `Tail.tip`: a bone that only marks an end.
fn named_end(name: &str) -> bool {
    let words = rig::words(name);
    words
        .iter()
        .any(|w| ["end", "tip", "uc"].contains(&crate::lang::fold(w).as_str()))
}

/// A box round most of these points.
fn most_of(points: &[V3]) -> Option<(V3, V3)> {
    if points.len() < 8 {
        return None;
    }
    let edges = [0, 1, 2].map(|k| {
        let mut all: Vec<f64> = points.iter().map(|p| p[k]).collect();
        all.sort_by(f64::total_cmp);
        let n = (all.len() - 1) as f64;
        (all[(0.08 * n) as usize], all[(0.92 * n) as usize])
    });
    Some((edges.map(|e| e.0), edges.map(|e| e.1)))
}

#[cfg(test)]
mod tests {
    use super::{named_end, usual};

    #[test]
    fn what_swings_is_told_by_whole_words() {
        for n in [
            "Hair_01",
            "J_Sec_Hair2_05",
            "saclar",
            "Ears.L",
            "pelerin2",
            "tail0",
            "BackHair.R",
            "Kâkül_01",
        ] {
            assert!(usual(n).is_some(), "{n}");
        }
        assert!(named_end("kuyruk_uç") && named_end("Hair3_end") && !named_end("Hair3"));
        for n in [
            "Chair_root",
            "Detail",
            "thorn",
            "Landscape",
            "Robert",
            "Head",
            "Spine2",
            "Forearm.L",
        ] {
            assert!(usual(n).is_none(), "{n}");
        }
    }
}
