// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Figures made of one piece with a skeleton inside (as most ready-made characters are).
//!
//! The moves in `act`, `climb` and `beast` are for figures built of parts. For a skeleton, a
//! stand-in of such parts is measured from its bones: it stands in the scene's own axes, its arms
//! hanging down whatever pose the model was made in. The stand-in plays the moves, and every bone
//! then turns as its part did. `figür adam: otomatik` finds the bones by their usual names.

use crate::glb::{Glb, Node};
use crate::lang::{BeastDoing, Kind, Limbs, LookAt, Script};
use crate::math::*;
use serde_json::json;

/// How a bone follows its part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Follow {
    /// Place and turn.
    Body,
    /// Turn only: its joint keeps it in place.
    Turn,
    /// A foot: level while it stands, hanging from the shin (the part) when lifted. The other
    /// foot's shin tells which one stands.
    /// Some skeletons keep the feet apart from the legs (`apart`): then it is carried along too.
    /// `leg` counts the legs: left, right (on four legs fore ones first).
    Foot {
        other: usize,
        leg: usize,
        apart: bool,
    },
}

/// A bone driven by a stand-in part (both by node index).
#[derive(Debug, Clone)]
pub(crate) struct Link {
    pub bone: usize,
    pub part: usize,
    pub body: usize,
    pub follow: Follow,
    /// The bone at rest, in the scene, turned to the stand-in's stance.
    pub rest: M4,
    /// For a foot: the ankle at rest, and the length of the leg.
    pub ankle: V3,
    pub leg: f64,
}

/// The place of every node at rest.
fn world(nodes: &[Node]) -> Vec<M4> {
    (0..nodes.len())
        .map(|i| {
            let mut m = m_trs(nodes[i].t, nodes[i].r, nodes[i].s);
            let mut p = nodes[i].parent;
            while let Some(j) = p {
                m = m_mul(&m_trs(nodes[j].t, nodes[j].r, nodes[j].s), &m);
                p = nodes[j].parent;
            }
            m
        })
        .collect()
}

fn origin(m: &M4) -> V3 {
    [m[12], m[13], m[14]]
}

/// Shortest turn taking direction `a` to direction `b`.
fn turn_to(a: V3, b: V3) -> Q {
    let (a, b) = (norm(a), norm(b));
    let axis = cross(a, b);
    if len(axis) < 1e-9 {
        if dot(a, b) > 0.0 {
            return QI;
        }
        return q_axis_angle([1.0, 0.0, 0.0], 180.0);
    }
    q_axis_angle(norm(axis), len(axis).atan2(dot(a, b)).to_degrees())
}

/// Which nodes are bones: joints of a skin, or made by `kemik` lines.
fn joints(glb: &Glb, n: usize) -> Vec<bool> {
    let mut out: Vec<bool> = (0..n)
        .map(|i| glb.json["nodes"][i]["extras"]["kimilti_bone"].as_bool() == Some(true))
        .collect();
    for s in glb.json["skins"].as_array().into_iter().flatten() {
        for j in s["joints"].as_array().into_iter().flatten() {
            if let Some(j) = j.as_u64().filter(|&j| (j as usize) < n) {
                out[j as usize] = true;
            }
        }
    }
    out
}

// ---- Finding the bones by their names.

#[derive(Debug, Clone, Copy, PartialEq)]
enum Limb {
    Leg,
    Arm,
}

/// The words of a bone's name, lower case: `mixamorig:LeftUpLeg` -> left, up, leg.
fn words(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut last = ' ';
    let name = name.rsplit(':').next().unwrap_or(name);
    for c in name.chars() {
        let start = !last.is_alphabetic() || c.is_uppercase() && last.is_lowercase();
        if c.is_alphabetic() {
            if start || out.is_empty() {
                out.push(String::new());
            }
            out.last_mut().expect("pushed").extend(c.to_lowercase());
        }
        last = c;
    }
    out
}

/// 0 for left, 1 for right.
fn side(words: &[String]) -> Option<usize> {
    let has = |w: &[&str]| words.iter().any(|x| w.contains(&x.as_str()));
    match (
        has(&["left", "l", "sol"]),
        has(&["right", "r", "sag", "sağ"]),
    ) {
        (true, false) => Some(0),
        (false, true) => Some(1),
        _ => None,
    }
}

/// Helper bones that are not part of the body itself.
const HELPERS: &[&str] = &[
    "ik", "pole", "twist", "roll", "ctrl", "control", "mch", "target", "end", "shoulder",
    "clavicle", "collar", "index", "middle", "ring", "pinky", "thumb", "finger", "toe", "toes",
    "ball", "socket", "holster", "weapon",
];

fn limb(words: &[String]) -> Option<Limb> {
    let has = |w: &[&str]| {
        words
            .iter()
            .any(|x| w.iter().any(|y| x == y || x.ends_with(y) && y.len() > 2))
    };
    if words.iter().any(|w| HELPERS.contains(&w.as_str())) {
        None
    } else if has(&[
        "leg", "thigh", "calf", "shin", "knee", "foot", "ankle", "bacak", "diz", "ayak",
    ]) {
        Some(Limb::Leg)
    } else if has(&["arm", "elbow", "hand", "wrist", "kol", "dirsek", "el"]) {
        Some(Limb::Arm)
    } else {
        None
    }
}

/// The bones of the one or more skeletons of a file, each by itself.
fn skeletons(nodes: &[Node], bone: &[bool]) -> Vec<Vec<bool>> {
    // By the topmost bone each hangs from.
    let root = |mut i: usize| {
        let mut top = i;
        while let Some(p) = nodes[i].parent {
            i = p;
            if bone[i] {
                top = i;
            }
        }
        top
    };
    let mut out: Vec<(usize, Vec<bool>)> = Vec::new();
    for i in (0..nodes.len()).filter(|&i| bone[i]) {
        let top = root(i);
        match out.iter_mut().find(|g| g.0 == top) {
            Some(g) => g.1[i] = true,
            None => {
                let mut mine = vec![false; nodes.len()];
                mine[i] = true;
                out.push((top, mine));
            }
        }
    }
    out.into_iter().map(|g| g.1).collect()
}

/// The parts of a file's skeleton, if its bones have names one can tell; of the `which`th one
/// (from 0) when there are several figures to find.
pub(crate) fn find(
    glb: &Glb,
    nodes: &[Node],
    (which, of): (usize, usize),
) -> Result<(String, Limbs), String> {
    let mut bone = joints(glb, nodes.len());
    if of > 1 {
        // Odds and ends with a few bones are not figures.
        let mut all = skeletons(nodes, &bone);
        all.retain(|g| g.iter().filter(|b| **b).count() > 5);
        if which >= all.len() {
            return Err(format!(
                "there are {of} figures to find and {} skeletons in this file",
                all.len()
            ));
        }
        bone = all.swap_remove(which);
    }
    if !bone.contains(&true) {
        return Err(
            "otomatik/auto looks for a skeleton, and this file has none; name the parts".into(),
        );
    }
    let w = world(nodes);
    let names: Vec<Vec<String>> = nodes.iter().map(|n| words(&n.name)).collect();
    let depth = |mut i: usize| {
        let mut d = 0;
        while let Some(p) = nodes[i].parent {
            (i, d) = (p, d + 1);
        }
        d
    };
    let above = |a: usize, mut b: usize| {
        while let Some(p) = nodes[b].parent {
            if p == a {
                return true;
            }
            b = p;
        }
        false
    };
    let id = |i: usize| {
        let n = &nodes[i].name;
        if nodes.iter().filter(|m| m.name == *n).count() == 1 {
            n.clone()
        } else {
            format!("#{i}")
        }
    };
    // A limb: upper bone, lower bone and where it ends (foot or hand), from the top down.
    let chain = |kind: Limb, s: usize| -> Option<(usize, usize, Option<usize>)> {
        let mut all: Vec<usize> = (0..nodes.len())
            .filter(|&i| bone[i] && side(&names[i]) == Some(s) && limb(&names[i]) == Some(kind))
            .collect();
        all.sort_by_key(|&i| depth(i));
        let has = |i: usize, w: &[&str]| names[i].iter().any(|x| w.iter().any(|y| x.ends_with(y)));
        let end = match kind {
            Limb::Leg => &["foot", "ankle", "ayak"][..],
            Limb::Arm => &["hand", "wrist", "el"],
        };
        // Feet may hang elsewhere than from the legs; a limb never starts with one.
        let top = *all.iter().find(|&&i| !has(i, end))?;
        let mut line: Vec<usize> = all
            .into_iter()
            .filter(|&i| i == top || above(top, i))
            .collect();
        line.dedup();
        let low = match kind {
            Limb::Leg => &[
                "calf", "shin", "knee", "lower", "lowerleg", "baldir", "diz", "alt",
            ][..],
            Limb::Arm => &[
                "fore", "forearm", "lower", "lowerarm", "elbow", "dirsek", "alt",
            ],
        };
        let last = line
            .iter()
            .copied()
            .find(|&i| i != top && has(i, end))
            .or(line.get(2).copied());
        let between: Vec<usize> = line
            .iter()
            .copied()
            .filter(|&i| i != top && last.is_none_or(|l| above(i, l)))
            .collect();
        let lower = between
            .iter()
            .copied()
            .find(|&i| has(i, low))
            .or(between.first().copied())?;
        Some((top, lower, last))
    };
    let legs = [chain(Limb::Leg, 0), chain(Limb::Leg, 1)];
    let [Some(ll), Some(rl)] = legs else {
        let some: Vec<&str> = (0..nodes.len())
            .filter(|&i| bone[i])
            .map(|i| nodes[i].name.as_str())
            .take(30)
            .collect();
        return Err(format!(
            "could not tell the legs from the bones' names; name them: figür <body>: bacaklar=.. .., dizler=.. .. (bones: {})",
            some.join(", ")
        ));
    };
    // The body: what both legs hang from, by its name if it has one.
    let mut body = nodes[ll.0].parent;
    while let Some(b) = body {
        if above(b, rl.0) {
            break;
        }
        body = nodes[b].parent;
    }
    let body = body
        .filter(|&b| bone[b])
        .ok_or("the legs do not hang from a common bone")?;
    let mut limbs = Limbs {
        legs: vec![id(ll.0), id(rl.0)],
        knees: vec![id(ll.1), id(rl.1)],
        ..Limbs::default()
    };
    if let (Some(a), Some(b)) = (chain(Limb::Arm, 0), chain(Limb::Arm, 1)) {
        limbs.arms = vec![id(a.0), id(b.0)];
        limbs.elbows = vec![id(a.1), id(b.1)];
        // Hands that stand on the ground at rest are fore feet.
        let y = |i: usize| origin(&w[i])[1];
        let floor = (0..nodes.len())
            .filter(|&i| bone[i] && above(body, i))
            .map(y)
            .fold(f64::INFINITY, f64::min);
        limbs.four = y(a.2.unwrap_or(a.1)) - floor < 0.4 * (y(ll.0) - floor);
    }
    let named = |what: &[&str]| {
        (0..nodes.len())
            .filter(|&i| {
                bone[i]
                    && side(&names[i]).is_none()
                    && above(body, i)
                    && !names[i].iter().any(|w| HELPERS.contains(&w.as_str()))
                    && names[i].iter().any(|x| what.contains(&x.as_str()))
            })
            .min_by_key(|&i| depth(i))
    };
    let (head, neck) = (named(&["head", "kafa"]), named(&["neck", "boyun"]));
    // A neck of several bones and no head: its last one will do.
    let last_neck = neck.map(|n| {
        (0..nodes.len())
            .filter(|&i| bone[i] && above(n, i) && names[i].contains(&"neck".to_string()))
            .max_by_key(|&i| depth(i))
            .unwrap_or(n)
    });
    limbs.head = head.or(last_neck).map(id);
    if limbs.four {
        limbs.neck = neck.filter(|&n| head.is_some_and(|h| above(n, h))).map(id);
        limbs.tail = named(&["tail", "kuyruk"]).map(id);
    }
    Ok((id(body), limbs))
}

/// Fills in `otomatik` figures: their bones, and the motions written for them.
pub(crate) fn resolve(glb: &Glb, script: &mut Script) -> Result<(), String> {
    if !script.figures.iter().any(|f| f.2.auto) {
        return Ok(());
    }
    let nodes = glb.nodes()?;
    let of = script.figures.iter().filter(|f| f.2.auto).count();
    let mut which = 0;
    for k in 0..script.figures.len() {
        let (line, name, given) = script.figures[k].clone();
        if !given.auto {
            continue;
        }
        let at = |e: String| format!("line {line}: {e}");
        if nodes.iter().any(|n| n.name == name) {
            return Err(at(format!(
                "'{name}' is a part of the scene; give the figure another name: figür adam: otomatik"
            )));
        }
        let (body, limbs) = find(glb, &nodes, (which, of)).map_err(at)?;
        which += 1;
        let clips = script.clips.iter_mut().flat_map(|(_, c)| &mut c.motions);
        for m in script.motions.iter_mut().chain(clips) {
            if let Kind::Look(l) = &mut m.kind {
                if matches!(&l.at, LookAt::Node(n) if *n == name) {
                    l.at = LookAt::Node(body.clone());
                }
            }
            if m.node == name {
                m.node.clone_from(&body);
            }
            if let Kind::Act(a) = &mut m.kind {
                if a.object.as_ref() == Some(&name) {
                    a.object = Some(body.clone());
                }
                if a.at.as_ref() == Some(&name) {
                    a.at = Some(body.clone());
                }
            }
        }
        script.figures[k] = (line, body, limbs);
    }
    crate::lang::join_figures(script)
}

// ---- The stand-in.

/// One part of the stand-in: a line from joint to joint and a box around its flesh.
struct Part {
    name: String,
    bone: usize,
    parent: Option<usize>,
    top: V3,
    bottom: V3,
    /// Half the length of the foot.
    half: f64,
    /// Turn from the pose the model was made in to the stand-in's stance, about the part's joint
    /// (the upper arm's for a whole arm).
    stance: M4,
}

/// Builds stand-ins for the script's figures that are skeletons: `glb` gets their parts (it is a
/// copy to plan with, never written out), the script's motions are handed to them, and the links
/// say how the bones follow.
pub(crate) fn stand_in(glb: &mut Glb, script: &mut Script, zup: bool) -> Result<Vec<Link>, String> {
    let mut links = Vec::new();
    for k in 0..script.figures.len() {
        let (line, body, limbs) = script.figures[k].clone();
        let nodes = glb.nodes()?;
        let mark = match k {
            0 => "(figür)".to_string(),
            _ => format!("(figür {})", k + 1),
        };
        let at = |e: String| format!("line {line}: {e}");
        let bone = joints(glb, nodes.len());
        let find = |n: &str| crate::anim::find_node(&nodes, n).map_err(at);
        let skeleton = limbs
            .legs
            .iter()
            .map(|n| find(n).map(|i| bone[i] && nodes[i].mesh.is_none()))
            .collect::<Result<Vec<_>, _>>()?;
        if skeleton.is_empty() || skeleton.contains(&false) {
            continue;
        }
        let w = world(&nodes);
        let place = |i: usize| origin(&w[i]);
        let child = |i: usize, words: &[&str]| -> Option<usize> {
            let mut kids =
                (0..nodes.len()).filter(|&c| nodes[c].parent == Some(i) && nodes[c].mesh.is_none());
            let all: Vec<usize> = kids.by_ref().collect();
            all.iter()
                .copied()
                .find(|&c| {
                    self::words(&nodes[c].name)
                        .iter()
                        .any(|x| words.contains(&x.as_str()))
                })
                .or(all.first().copied())
        };
        let flesh = flesh(glb, &nodes, &w)?;
        let floor = flesh.iter().map(|f| f.1[1]).fold(f64::INFINITY, f64::min);
        let hips = find(&body)?;
        // Another figure's feet are not this one's.
        let bone = skeletons(&nodes, &bone)
            .into_iter()
            .find(|g| g[hips])
            .unwrap_or(bone);
        let mut parts = vec![Part {
            name: format!("{body} {mark}"),
            bone: hips,
            parent: None,
            top: place(hips),
            bottom: place(hips),
            half: 0.0,
            stance: M_ID,
        }];
        let mut feet: Vec<(usize, usize, f64, bool)> = Vec::new();
        let mut stood = Limbs {
            four: limbs.four,
            ..Limbs::default()
        };
        for (uppers, lowers, arms) in [
            (&limbs.legs, &limbs.knees, false),
            (&limbs.arms, &limbs.elbows, true),
        ] {
            for (n, upper) in uppers.iter().enumerate() {
                let u = find(upper)?;
                let l = lowers.get(n).map(|l| find(l)).transpose()?;
                let hanging = arms && !limbs.four;
                let last = l.unwrap_or(u);
                // A foot kept apart from its leg in the skeleton.
                let apart = (!arms)
                    .then(|| side(&self::words(&nodes[last].name)))
                    .flatten();
                let apart = apart.and_then(|s| {
                    (0..nodes.len()).find(|&i| {
                        let words = self::words(&nodes[i].name);
                        let mut up = Some(i);
                        while up.is_some_and(|p| p != u) {
                            up = nodes[up.expect("checked")].parent;
                        }
                        bone[i]
                            && up.is_none()
                            && side(&words) == Some(s)
                            && words.iter().any(|w| w == "foot")
                            && !words.iter().any(|w| HELPERS.contains(&w.as_str()))
                    })
                });
                let end = apart.or_else(|| child(last, &["foot", "hand", "ankle", "wrist"]));
                // Where the limb ends: the ankle or wrist, or with no bone there straight down on
                // the floor (a leg) or as long again (an arm).
                let tip = match (end, l) {
                    (Some(e), _) => place(e),
                    (None, _) if !hanging => [place(last)[0], floor, place(last)[2]],
                    (None, Some(l)) => add(place(l), sub(place(l), place(u))),
                    (None, None) => add(place(u), [0.0, -0.1, 0.0]),
                };
                let mid = l.map_or(tip, place);
                let about = |p: V3, q: Q| crate::anim::about(p, &m_trs([0.0; 3], q, [1.0; 3]));
                // Arms hang down at the sides, a little away from the body.
                let (mut first, mut second) = (M_ID, M_ID);
                if hanging {
                    let out = sub(place(u), place(hips));
                    let out = norm([out[0], 0.0, out[2]]);
                    let down = |k: f64| add([0.0, -1.0, 0.0], scale(out, k));
                    first = about(place(u), turn_to(sub(mid, place(u)), down(0.12)));
                    let (e, t) = (m_point(&first, mid), m_point(&first, tip));
                    second = m_mul(&about(e, turn_to(sub(t, e), down(0.06))), &first);
                }
                let name = |i: usize| format!("{} {mark}", nodes[i].name);
                let up = parts.len();
                parts.push(Part {
                    name: name(u),
                    bone: u,
                    parent: Some(0),
                    top: place(u),
                    bottom: m_point(&first, mid),
                    half: 0.0,
                    stance: first,
                });
                if let Some(l) = l {
                    parts.push(Part {
                        name: name(l),
                        bone: l,
                        parent: Some(up),
                        top: m_point(&first, mid),
                        bottom: m_point(&second, tip),
                        half: 0.0,
                        stance: second,
                    });
                }
                let low = parts.len() - 1;
                if let Some(e) = end.filter(|_| !hanging) {
                    let toe = child(e, &["toe", "ball"]).map_or(0.0, |t| {
                        let d = sub(place(t), place(e));
                        d[0].hypot(d[2])
                    });
                    parts[low].half = 0.5 * toe;
                    feet.push((e, low, len(sub(tip, place(u))), apart.is_some()));
                }
                let names = if arms {
                    &mut stood.arms
                } else {
                    &mut stood.legs
                };
                names.push(parts[up].name.clone());
                if l.is_some() {
                    let names = if arms {
                        &mut stood.elbows
                    } else {
                        &mut stood.knees
                    };
                    names.push(parts[low].name.clone());
                }
            }
        }
        for (n, slot, holder) in [
            (&limbs.neck, &mut stood.neck, None),
            (&limbs.head, &mut stood.head, limbs.neck.as_ref()),
            (&limbs.tail, &mut stood.tail, None),
        ] {
            let Some(n) = n else { continue };
            let i = find(n)?;
            let holder = match holder {
                Some(h) => {
                    let h = find(h)?;
                    parts.iter().position(|p| p.bone == h)
                }
                None => None,
            };
            let name = format!("{} {mark}", nodes[i].name);
            *slot = Some(name.clone());
            parts.push(Part {
                name,
                bone: i,
                parent: Some(holder.unwrap_or(0)),
                top: place(i),
                bottom: place(i),
                half: 0.0,
                stance: M_ID,
            });
        }
        // Its front: from the hips' left and right, or on four legs from hips to shoulders.
        let front = {
            let v = if limbs.four && limbs.arms.len() == 2 {
                sub(place(find(&limbs.arms[0])?), place(find(&limbs.legs[0])?))
            } else {
                let (l, r) = (place(find(&limbs.legs[0])?), place(find(&limbs.legs[1])?));
                cross([0.0, 1.0, 0.0], sub(r, l))
            };
            let v = norm([v[0], 0.0, v[2]]);
            // A model a hair off its axis is meant to be on it.
            let near = [
                [1.0, 0.0, 0.0],
                [-1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.0, 0.0, -1.0],
            ];
            near.into_iter().find(|n| dot(*n, v) > 0.98).unwrap_or(v)
        };
        // Boxes round the flesh each part carries: its own bone's and that of all below it.
        let part_of = |mut i: usize| loop {
            if let Some(p) = parts.iter().position(|p| p.bone == i) {
                return Some(p);
            }
            i = nodes[i].parent?;
        };
        let mut boxes = vec![([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]); parts.len()];
        for (b, p) in &flesh {
            if let Some(k) = part_of(*b) {
                let p = m_point(&parts[k].stance, *p);
                let (lo, hi) = boxes[k];
                boxes[k] = (
                    [0, 1, 2].map(|c| lo[c].min(p[c])),
                    [0, 1, 2].map(|c| hi[c].max(p[c])),
                );
            }
        }
        // Into the planning copy.
        let first = nodes.len();
        let list = glb.json["nodes"].as_array_mut().ok_or("no nodes")?;
        for (p, b) in parts.iter().zip(&boxes) {
            let b = if b.0[0] <= b.1[0] { *b } else { (p.top, p.top) };
            list.push(json!({"name": p.name, "extras": {
                "kimilti_ends": [p.top, p.bottom], "kimilti_box": [b.0, b.1],
                "kimilti_half": p.half, "kimilti_floor": floor
            }}));
        }
        for (k, p) in parts.iter().enumerate() {
            if let Some(up) = p.parent {
                let kids = &mut list[first + up]["children"];
                match kids.as_array_mut() {
                    Some(a) => a.push(json!(first + k)),
                    None => *kids = json!([first + k]),
                }
            }
            links.push(Link {
                bone: p.bone,
                part: first + k,
                body: first,
                follow: if k == 0 { Follow::Body } else { Follow::Turn },
                rest: m_mul(&p.stance, &w[p.bone]),
                ankle: [0.0; 3],
                leg: 0.0,
            });
        }
        for (n, &(foot, shin, leg, apart)) in feet.iter().enumerate() {
            let other = feet.get(n ^ 1).map_or(shin, |f| f.1);
            links.push(Link {
                bone: foot,
                part: first + shin,
                body: first,
                follow: Follow::Foot {
                    other: first + other,
                    // Hind legs are looked at first here, and come last there.
                    leg: if limbs.four { (n + 2) % 4 } else { n },
                    apart,
                },
                rest: w[foot],
                ankle: place(foot),
                leg,
            });
        }
        // The script's motions go to the stand-in.
        let front = if zup {
            [front[0], -front[2], front[1]]
        } else {
            front
        };
        let names: Vec<String> = [Some(body.clone()), nodes.get(hips).map(|n| n.name.clone())]
            .into_iter()
            .flatten()
            .collect();
        let new = parts[0].name.clone();
        let clips = script.clips.iter_mut().flat_map(|(_, c)| &mut c.motions);
        for m in script.motions.iter_mut().chain(clips) {
            if let Kind::Look(l) = &mut m.kind {
                if matches!(&l.at, LookAt::Node(n) if names.contains(n)) {
                    l.at = LookAt::Node(new.clone());
                }
            }
            if let Kind::Act(a) = &mut m.kind {
                if a.object.as_ref().is_some_and(|o| names.contains(o)) {
                    a.object = Some(new.clone());
                }
                if a.at.as_ref().is_some_and(|o| names.contains(o)) {
                    a.at = Some(new.clone());
                }
            }
            if !names.contains(&m.node) {
                continue;
            }
            m.node.clone_from(&new);
            match &mut m.kind {
                Kind::Walk(w) => {
                    w.dir = w.dir.or(Some(front));
                    (w.legs, w.knees) = (stood.legs.clone(), stood.knees.clone());
                    (w.arms, w.elbows) = (stood.arms.clone(), stood.elbows.clone());
                    // Feet that stay where they land, on the flat too.
                    w.planted = w.path.is_some() || len(w.to) > 1e-9;
                }
                Kind::Act(a) => {
                    a.dir = a.dir.or(Some(front));
                    a.limbs = stood.clone();
                }
                Kind::Beast(b) => {
                    b.dir = b.dir.or(Some(front));
                    b.limbs = stood.clone();
                    if let BeastDoing::Act(a) = &mut b.doing {
                        a.dir = b.dir;
                    }
                }
                _ => {}
            }
        }
    }
    Ok(links)
}

/// Every vertex of the skinned meshes, where it is at rest, with the bone that holds it most.
fn flesh(glb: &Glb, nodes: &[Node], w: &[M4]) -> Result<Vec<(usize, V3)>, String> {
    let mut out = Vec::new();
    for (ni, n) in nodes.iter().enumerate() {
        let (Some(mesh), Some((joints, ibm))) = (n.mesh, glb.skin_of(ni)?) else {
            continue;
        };
        let m: Vec<M4> = joints
            .iter()
            .zip(&ibm)
            .map(|(&j, b)| m_mul(&w[j], b))
            .collect();
        for p in glb.mesh_prims(mesh)? {
            let Some(skin) = &p.skin else { continue };
            for (v, (j, weight)) in p.pos.iter().zip(skin) {
                let k = (0..4)
                    .max_by(|&a, &b| weight[a].total_cmp(&weight[b]))
                    .unwrap_or(0);
                let Some(&bone) = joints.get(j[k] as usize) else {
                    continue;
                };
                let mut o = [0.0; 3];
                for c in 0..4 {
                    if let Some(m) = m.get(j[c] as usize).filter(|_| weight[c] > 0.0) {
                        o = add(o, scale(m_point(m, *v), weight[c] as f64));
                    }
                }
                out.push((bone, o));
            }
        }
    }
    if out.is_empty() {
        return Err("the skeleton has no skin on it".into());
    }
    Ok(out)
}

impl Link {
    /// Moved as well as turned.
    pub fn carried(&self) -> bool {
        matches!(self.follow, Follow::Body | Follow::Foot { apart: true, .. })
    }

    /// Where the bone should be in the scene, given where the stand-in's parts are (`part`).
    /// `facing` is the way the figure goes, whatever its body does.
    /// `raised` is how far off the ground a foot is (0..1), when the way it walks tells.
    pub fn target(&self, part: &dyn Fn(usize) -> M4, facing: Q, raised: Option<f64>) -> M4 {
        let p = part(self.part);
        let Follow::Foot { other, .. } = self.follow else {
            return m_mul(&p, &self.rest);
        };
        let body = part(self.body);
        let (_, shin, _) = m_decompose(&p);
        // Lifted above the other one, or with the body lying down, it goes with the shin.
        let smooth = |x: f64| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let here = m_point(&p, self.ankle)[1];
        let there = m_point(&part(other), self.ankle)[1];
        let lifted =
            0.6 * raised.unwrap_or_else(|| smooth((here - there) / (0.3 * self.leg) - 0.1));
        let lying = smooth(2.0 * (1.0 - norm(m_dir(&body, [0.0, 1.0, 0.0]))[1]) - 0.4);
        let q = q_lerp(facing, shin, lifted.max(lying));
        // Turned about the ankle, and the ankle where the shin has it.
        let back = m_trs(scale(self.ankle, -1.0), QI, [1.0; 3]);
        let turned = m_mul(&m_trs(m_point(&p, self.ankle), q, [1.0; 3]), &back);
        m_mul(&turned, &self.rest)
    }
}
