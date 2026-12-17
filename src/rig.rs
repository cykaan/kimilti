// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Figures made of one piece with a skeleton inside (as most ready-made characters are).
//!
//! The moves in `act`, `climb` and `beast` are for figures built of parts. For a skeleton, a
//! stand-in of such parts is measured from its bones: it stands in the scene's own axes, its arms
//! hanging down whatever pose the model was made in. The stand-in plays the moves, and every bone
//! then turns as its part did. `figür adam: otomatik` finds the bones by their usual names.

use crate::face::{FaceDoing, Watch};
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
pub(crate) fn world(nodes: &[Node]) -> Vec<M4> {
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
pub(crate) fn turn_to(a: V3, b: V3) -> Q {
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
pub(crate) fn joints(glb: &Glb, n: usize) -> Vec<bool> {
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
pub(crate) fn words(name: &str) -> Vec<String> {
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
pub(crate) fn side(words: &[String]) -> Option<usize> {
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
    "ball", "socket", "holster", "weapon", "aim", "adj", "sec",
];

/// On which end of an animal a bone says it is: `FrontUpperLeg`, `hind.L.lower`, `sol_arka_ust`.
fn end_of(words: &[String]) -> Option<Limb> {
    let has = |w: &[&str]| {
        words
            .iter()
            .any(|x| w.iter().any(|y| x == y || x.starts_with(y) && y.len() > 3))
    };
    match (
        has(&["front", "fore", "foreleg", "on", "ön"]),
        has(&["back", "hind", "rear", "arka"]),
    ) {
        (true, false) => Some(Limb::Arm),
        (false, true) => Some(Limb::Leg),
        _ => None,
    }
}

fn helper(words: &[String]) -> bool {
    let is = |w: &String| HELPERS.contains(&w.as_str()) || w.starts_with("ik") && w.len() > 3;
    words.iter().any(is)
}

/// Ends of a limb that stand on the ground.
const FEET: &[&str] = &[
    "foot", "ankle", "ayak", "paw", "hoof", "pati", "toynak", "hand", "wrist",
];

/// A foot, paw or hoof by its name.
pub(crate) fn is_foot(name: &str) -> bool {
    words(name).iter().any(|w| FEET.contains(&w.as_str()))
}

fn limb(words: &[String]) -> Option<Limb> {
    let has = |w: &[&str]| {
        words
            .iter()
            .any(|x| w.iter().any(|y| x == y || x.ends_with(y) && y.len() > 2))
    };
    if helper(words) {
        return None;
    }
    let leg = has(&[
        "leg", "thigh", "calf", "shin", "knee", "foot", "ankle", "bacak", "diz", "ayak", "paw",
        "hoof", "hock", "femur", "tibia", "tarsus", "cannon", "pati", "toynak",
    ]);
    let arm = has(&[
        "arm", "elbow", "hand", "wrist", "kol", "dirsek", "el", "humerus", "radius", "carpus",
    ]);
    if let Some(end) = end_of(words) {
        // An animal's fore legs are its arms here, whatever their bones are called.
        let piece = [
            "up", "upper", "low", "lower", "mid", "middle", "ust", "alt", "top", "bottom",
        ];
        if leg || arm || words.iter().any(|w| piece.contains(&w.as_str())) {
            return Some(if arm && !leg { Limb::Arm } else { end });
        }
    }
    match (leg, arm) {
        (true, _) => Some(Limb::Leg),
        (_, true) => Some(Limb::Arm),
        _ => None,
    }
}

/// An upper arm, forearm or hand by its name.
pub(crate) fn is_arm(name: &str) -> bool {
    let words = words(name);
    limb(&words) == Some(Limb::Arm) && end_of(&words).is_none()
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
    find_among(glb, nodes, joints(glb, nodes.len()), (which, of))
}

/// The same in a file to borrow a clip from, which may hold a skeleton with no skin on it.
pub(crate) fn find_lender(glb: &Glb, nodes: &[Node]) -> Result<(String, Limbs), String> {
    let mut bone = joints(glb, nodes.len());
    if !bone.contains(&true) {
        bone = nodes.iter().map(|n| n.mesh.is_none()).collect();
    }
    let all = skeletons(nodes, &bone);
    let big = |g: &&Vec<bool>| g.iter().filter(|b| **b).count() > 5;
    let many = all.iter().filter(big).count();
    find_among(glb, nodes, bone, (0, many.max(1))).or_else(|e| {
        // One made of parts, as figures are here: its parts are named as bones are.
        let shape = |n: &Node| n.name.ends_with("_sekil");
        let parts = nodes.iter().map(|n| !shape(n)).collect();
        match find_among(glb, nodes, parts, (0, 1)) {
            Ok((body, limbs)) if limbs.four => Ok((body, limbs)),
            _ => Err(e),
        }
    })
}

fn find_among(
    glb: &Glb,
    nodes: &[Node],
    mut bone: Vec<bool>,
    (which, of): (usize, usize),
) -> Result<(String, Limbs), String> {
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
            Limb::Leg => &["foot", "ankle", "ayak", "paw", "hoof", "pati", "toynak"][..],
            Limb::Arm => &[
                "hand", "wrist", "el", "foot", "paw", "hoof", "ayak", "pati", "toynak",
            ],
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
    let y = |i: usize| origin(&w[i])[1];
    // On four legs: the fore ones say so, or the back lies flat between hips and shoulders.
    let told = |s: usize| {
        (0..nodes.len()).any(|i| {
            bone[i]
                && side(&names[i]) == Some(s)
                && limb(&names[i]) == Some(Limb::Arm)
                && end_of(&names[i]) == Some(Limb::Arm)
                && !names[i].iter().any(|w| w.ends_with("arm"))
        })
    };
    let mut legs = [chain(Limb::Leg, 0), chain(Limb::Leg, 1)];
    let mut arms = [chain(Limb::Arm, 0), chain(Limb::Arm, 1)];
    let mut four = told(0) && told(1);
    if let ([Some(l), _], [Some(a), _]) = (legs, arms) {
        let d = sub(origin(&w[a.0]), origin(&w[l.0]));
        four |= d[0].hypot(d[2]) > 1.3 * d[1].abs();
        let floor = (0..nodes.len())
            .filter(|&i| bone[i])
            .map(y)
            .fold(f64::INFINITY, f64::min);
        // Hands that stand on the ground at rest are fore feet.
        four |= y(a.2.unwrap_or(a.1)) - floor < 0.4 * (y(l.0) - floor);
    }
    if four {
        let ahead = match (legs, arms) {
            ([Some(l), _], [Some(a), _]) => {
                let d = sub(origin(&w[a.0]), origin(&w[l.0]));
                norm([d[0], 0.0, d[2]])
            }
            _ => [0.0; 3],
        };
        // Its skin may still be to come (`deri`): then the lowest joint is near enough.
        let skin = flesh(glb, nodes, &w).unwrap_or_default();
        let low = skin.iter().map(|f| f.1[1]).reduce(f64::min);
        let joint = (0..nodes.len())
            .filter(|&i| bone[i])
            .map(y)
            .reduce(f64::min);
        let floor = low.or(joint).unwrap_or(0.0);
        for (kind, pair) in [(Limb::Leg, &mut legs), (Limb::Arm, &mut arms)] {
            for (s, found) in pair.iter_mut().enumerate() {
                let Some(c) = found else { continue };
                // Every joint from the top down to the last one that is still of this limb.
                let mine = |i: usize| {
                    bone[i] && side(&names[i]) == Some(s) && limb(&names[i]) == Some(kind)
                };
                let low = (0..nodes.len())
                    .filter(|&i| mine(i) && above(c.0, i))
                    .max_by_key(|&i| (depth(i), std::cmp::Reverse(i)));
                let mut way = vec![low.unwrap_or(c.1)];
                while *way.last().expect("has one") != c.0 {
                    match nodes[*way.last().expect("has one")].parent {
                        Some(p) => way.push(p),
                        None => break,
                    }
                }
                way.reverse();
                *found = Some(animal_leg(&way, &w, ahead, floor, kind));
            }
        }
    }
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
    let mut body = body
        .filter(|&b| bone[b])
        .ok_or("the legs do not hang from a common bone")?;
    let exact = |what: &[&str]| {
        (0..nodes.len())
            .filter(|&i| {
                bone[i]
                    && side(&names[i]).is_none()
                    && !helper(&names[i])
                    && names[i].iter().any(|x| what.contains(&x.as_str()))
            })
            .min_by_key(|&i| depth(i))
    };
    if four {
        // Some hang the tail or the chest beside the hips: what moves is the bone above them all.
        let fore = arms.iter().flatten().map(|a| a.0);
        let rest = [exact(&["head", "kafa"]), exact(&["tail", "kuyruk"])];
        let all: Vec<usize> = fore.chain(rest.into_iter().flatten()).collect();
        while all.iter().any(|&i| !above(body, i)) {
            match nodes[body].parent.filter(|&p| bone[p]) {
                Some(p) => body = p,
                None => break,
            }
        }
    }
    let mut limbs = Limbs {
        legs: vec![id(ll.0), id(rl.0)],
        knees: vec![id(ll.1), id(rl.1)],
        ..Limbs::default()
    };
    if let [Some(a), Some(b)] = arms {
        limbs.arms = vec![id(a.0), id(b.0)];
        limbs.elbows = vec![id(a.1), id(b.1)];
        limbs.four = four;
    }
    let named = |what: &[&str]| exact(what).filter(|&i| above(body, i));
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

/// The joints of an animal's leg that matter: where it turns in the body, where it folds (the hock
/// of a hind leg, the knee of a fore leg) and its foot, out of all its bones from the top down.
fn animal_leg(
    way: &[usize],
    w: &[M4],
    ahead: V3,
    floor: f64,
    kind: Limb,
) -> (usize, usize, Option<usize>) {
    let at = |i: usize| origin(&w[i]);
    let mut way = way;
    // A bone from the middle of the body out to the leg is not part of it.
    while way.len() > 2 {
        let d = sub(at(way[1]), at(way[0]));
        if -d[1] > 0.3 * len(d) {
            break;
        }
        way = &way[1..];
    }
    let (top, rest) = (way[0], &way[1..]);
    let high = at(top)[1] - floor;
    let Some((&last, _)) = rest.split_last() else {
        return (top, top, None);
    };
    if rest.len() == 1 {
        return (top, last, None);
    }
    let up = |i: usize| (at(i)[1] - floor) / high.max(1e-9);
    // Joints it could fold at: not down by the ground.
    let can: Vec<usize> = rest.iter().copied().filter(|&i| up(i) > 0.22).collect();
    let fold = match kind {
        // The hock is the one furthest back; the knee above it goes with the thigh.
        Limb::Leg if can.len() > 1 => can
            .iter()
            .copied()
            .min_by(|&a, &b| dot(at(a), ahead).total_cmp(&dot(at(b), ahead)))
            .expect("not empty"),
        // The knee of a fore leg is half way down it.
        Limb::Arm if can.len() > 1 => can
            .iter()
            .copied()
            .min_by(|&a, &b| (up(a) - 0.5).abs().total_cmp(&(up(b) - 0.5).abs()))
            .expect("not empty"),
        _ => *can.first().unwrap_or(&rest[0]),
    };
    let k = rest.iter().position(|&i| i == fold).unwrap_or(0);
    (top, fold, rest.get(k + 1).copied())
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
        let (body, mut limbs) = find(glb, &nodes, (which, of)).map_err(at)?;
        limbs.called = Some(name.clone());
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
            if let Kind::Face(f) = &mut m.kind {
                if let FaceDoing::Watch(Watch::Thing(n)) = &mut f.doing {
                    if *n == name {
                        n.clone_from(&body);
                    }
                }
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
        let groups = skeletons(&nodes, &bone);
        // Bones by themselves, as some rigs keep the feet.
        let loose: Vec<bool> = (0..nodes.len())
            .map(|i| {
                groups
                    .iter()
                    .any(|g| g[i] && g.iter().filter(|b| **b).count() <= 5)
            })
            .collect();
        let bone = groups.into_iter().find(|g| g[hips]).unwrap_or(bone);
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
                let below = |i: usize| {
                    let mut up = Some(i);
                    while up.is_some_and(|p| p != u) {
                        up = nodes[up.expect("checked")].parent;
                    }
                    up.is_some()
                };
                let apart = side(&self::words(&nodes[last].name)).and_then(|s| {
                    let mine = |i: usize| {
                        let words = self::words(&nodes[i].name);
                        (bone[i] || loose[i]) && side(&words) == Some(s) && !below(i)
                    };
                    let named = (0..nodes.len()).find(|&i| {
                        let words = self::words(&nodes[i].name);
                        !arms
                            && !limbs.four
                            && mine(i)
                            && words.iter().any(|w| w == "foot")
                            && !helper(&words)
                    });
                    // An animal's: whatever is moved by itself right where the leg ends.
                    let ends = child(last, FEET);
                    if !limbs.four || ends.is_some_and(|e| bone[e]) {
                        return named;
                    }
                    let e = ends.map_or(place(last), place);
                    let off = |i: usize| {
                        let d = sub(place(i), e);
                        d[0].hypot(d[2])
                    };
                    let near = 0.25 * (place(u)[1] - floor);
                    let mut all: Vec<usize> = (0..nodes.len())
                        .filter(|&i| {
                            let low = place(i)[1] < place(last)[1];
                            let taken = feet.iter().any(|f| f.0 == i);
                            mine(i) && low && !taken && off(i) < near
                        })
                        .collect();
                    // The one the others hang from.
                    all.sort_by(|&a, &b| place(b)[1].total_cmp(&place(a)[1]));
                    named.or(all.first().copied())
                });
                let end = apart.or_else(|| child(last, FEET));
                // Where the limb ends: the ankle or wrist, or with no bone there straight down on
                // the floor (a leg) or as long again (an arm).
                let tip = match (end, l) {
                    (Some(e), _) => place(e),
                    (None, _) if !hanging => [place(last)[0], floor, place(last)[2]],
                    (None, Some(l)) => add(place(l), sub(place(l), place(u))),
                    (None, None) => add(place(u), [0.0, -0.1, 0.0]),
                };
                // A hand with fingers takes hold in its palm.
                let tip = match end.filter(|_| hanging) {
                    Some(_) => palm(&nodes, &w, last).unwrap_or(tip),
                    None => tip,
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
            towards(v)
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
        let back = (limbs.four && limbs.arms.len() == 2).then(|| {
            let mine = flesh.iter().filter(|(b, _)| part_of(*b) == Some(0));
            let ends = [&limbs.legs[0], &limbs.arms[0]].map(|n| find(n).map(place));
            let mine: Vec<V3> = mine.map(|f| f.1).collect();
            back_of(&mine, [ends[0].clone().ok()?, ends[1].clone().ok()?], front)
        });
        // Into the planning copy.
        let first = nodes.len();
        let list = glb.json["nodes"].as_array_mut().ok_or("no nodes")?;
        for (p, b) in parts.iter().zip(&boxes) {
            let b = if b.0[0] <= b.1[0] { *b } else { (p.top, p.top) };
            list.push(json!({"name": p.name, "extras": {
                "kimilti_ends": [p.top, p.bottom], "kimilti_box": [b.0, b.1],
                "kimilti_half": p.half, "kimilti_floor": floor
            }}));
            if let Some(Some((at, half))) = back.filter(|_| p.parent.is_none()) {
                let n = list.last_mut().expect("just pushed");
                n["extras"]["kimilti_back"] = json!([at[0], at[1], at[2], half]);
            }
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
            if let Kind::Face(f) = &mut m.kind {
                f.dir = f.dir.or(Some(front));
                continue; // its face and fingers are its own, with no stand-in
            }
            if matches!(m.kind, Kind::Play(_)) {
                continue; // and so is what it plays from another model
            }
            let was = std::mem::replace(&mut m.node, new.clone());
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
                    // Whose hands they are: its face and stances keep that name.
                    a.limbs.called = limbs.called.clone().or(Some(was));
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

/// The hand or foot below a limb, its toes, and whether it is kept apart from the limb.
pub(crate) fn limb_end(
    nodes: &[Node],
    upper: usize,
    last: usize,
    leg: bool,
) -> (Option<usize>, Option<usize>, bool) {
    let kid = |i: usize, what: &[&str]| {
        let kids = (0..nodes.len()).filter(|&c| nodes[c].parent == Some(i));
        let kids = kids.filter(|&c| nodes[c].mesh.is_none());
        let named = |c: &usize| {
            words(&nodes[*c].name)
                .iter()
                .any(|w| what.contains(&w.as_str()))
        };
        let all: Vec<usize> = kids.collect();
        (all.iter().copied().find(named), all.first().copied())
    };
    let (named, first) = kid(last, FEET);
    // Twist bones are no hands.
    let first = first.filter(|&i| !helper(&words(&nodes[i].name)));
    let mut apart = false;
    let mut end = named;
    if leg && end.is_none() {
        let s = side(&words(&nodes[upper].name));
        let other = (0..nodes.len()).find(|&i| {
            let words = words(&nodes[i].name);
            let foot = words.iter().any(|w| w == "foot" || w == "ankle");
            foot && nodes[i].mesh.is_none() && side(&words) == s && !helper(&words)
        });
        apart = other.is_some();
        end = other;
    }
    let end = end.or(first);
    let toe = end
        .filter(|_| leg)
        .and_then(|e| kid(e, &["toe", "toes", "ball", "parmak"]).0);
    (end, toe, apart)
}

/// A direction on the ground; one a hair off an axis is meant to be on it.
pub(crate) fn towards(v: V3) -> V3 {
    let v = norm([v[0], 0.0, v[2]]);
    let near = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    near.into_iter().find(|n| dot(*n, v) > 0.98).unwrap_or(v)
}

/// Names of the fingers, the index first and the thumb last.
const FINGERS: [&[&str]; 5] = [
    &["index", "isaret", "pointer"],
    &["middle", "mid", "orta"],
    &["ring", "yuzuk"],
    &["pinky", "little", "serce"],
    &["thumb", "basparmak"],
];

/// A hand of a skeleton with fingers, at rest in the scene.
#[derive(Debug, Clone)]
pub(crate) struct Fingers {
    pub side: usize,
    /// The bones of each finger from the knuckle on, each with the way it points.
    pub bones: [Vec<(usize, V3)>; 5],
    /// Along the hand, out of its palm, and to its index finger's side.
    pub along: V3,
    pub palm: V3,
    pub thumb: V3,
    /// Where it holds a thing.
    pub hold: V3,
}

/// The hands with fingers among the bones below one.
pub(crate) fn fingers(nodes: &[Node], w: &[M4], under: usize) -> Vec<Fingers> {
    let below = |mut i: usize| {
        while let Some(p) = nodes[i].parent {
            if p == under {
                return true;
            }
            i = p;
        }
        false
    };
    let place = |i: usize| origin(&w[i]);
    let mut out = Vec::new();
    for s in 0..2 {
        let of = |i: usize| -> Option<usize> {
            let w: Vec<String> = words(&nodes[i].name)
                .iter()
                .map(|w| crate::lang::fold(w))
                .collect();
            let not = ["metacarpal", "end", "tip", "toe", "ik", "ctrl", "twist"];
            if nodes[i].mesh.is_some()
                || side(&w) != Some(s)
                || w.iter().any(|x| not.contains(&x.as_str()))
            {
                return None;
            }
            FINGERS
                .iter()
                .position(|n| w.iter().any(|x| n.contains(&x.as_str())))
        };
        let mut bones: [Vec<(usize, V3)>; 5] = Default::default();
        for i in (0..nodes.len()).filter(|&i| below(i)) {
            let Some(f) = of(i) else { continue };
            // Only from the first one down, each from the one before.
            if nodes[i].parent.is_some_and(|p| of(p) == Some(f)) || !bones[f].is_empty() {
                continue;
            }
            let mut at = i;
            let mut way = None;
            while bones[f].len() < 3 {
                let next = (0..nodes.len()).find(|&c| nodes[c].parent == Some(at));
                let to = next.map(|n| sub(place(n), place(at)));
                way = to.filter(|d| len(*d) > 1e-9).map(norm).or(way);
                bones[f].push((at, way.unwrap_or([0.0; 3])));
                match next.filter(|&n| of(n) == Some(f)) {
                    Some(n) => at = n,
                    None => break,
                }
            }
        }
        let long: Vec<usize> = (0..4).filter(|&f| !bones[f].is_empty()).collect();
        let (Some(&first), Some(&last)) = (long.first(), long.last()) else {
            continue;
        };
        if first == last {
            continue;
        }
        let knuckle = |f: usize| place(bones[f][0].0);
        let n = long.len() as f64;
        let middle = scale(
            long.iter().fold([0.0; 3], |a, &f| add(a, knuckle(f))),
            1.0 / n,
        );
        let wrist = scale(
            long.iter().fold([0.0; 3], |a, &f| {
                add(a, nodes[bones[f][0].0].parent.map_or(middle, place))
            }),
            1.0 / n,
        );
        let across = sub(knuckle(last), knuckle(first));
        let mut along = sub(middle, wrist);
        if len(along) < 0.2 * len(across) {
            // Fingers that begin at the wrist itself.
            along = long.iter().fold([0.0; 3], |a, &f| add(a, bones[f][0].1));
        }
        let hand = len(along);
        let along = norm(along);
        let palm = norm(cross(along, across));
        let palm = if s == 1 { palm } else { scale(palm, -1.0) };
        if len(palm) < 0.5 {
            continue;
        }
        let thumb = norm(cross(palm, along));
        let thumb = scale(thumb, -dot(thumb, across).signum());
        let hold = add(
            add(wrist, scale(sub(middle, wrist), 0.8)),
            scale(palm, 0.3 * hand),
        );
        out.push(Fingers {
            side: s,
            bones,
            along,
            palm,
            thumb,
            hold,
        });
    }
    out
}

/// The middle of the palm of the hand on this forearm, if it has fingers.
fn palm(nodes: &[Node], w: &[M4], forearm: usize) -> Option<V3> {
    fingers(nodes, w, forearm).first().map(|f| f.hold)
}

/// Where a rider would sit on an animal, a little behind its shoulders, and half the width of its
/// back there. `ends`: where a hind and a fore leg begin.
fn back_of(flesh: &[V3], ends: [V3; 2], front: V3) -> Option<(V3, f64)> {
    let side = cross(front, [0.0, 1.0, 0.0]);
    let n = flesh.len() as f64;
    if flesh.len() < 8 {
        return None;
    }
    let middle = flesh.iter().map(|p| dot(*p, side)).sum::<f64>() / n;
    let (from, to) = (dot(ends[0], front), dot(ends[1], front));
    let long = (to - from).max(1e-9);
    // The line of the back, in steps from the hind legs to the fore ones.
    const STEPS: usize = 8;
    let mut top = [f64::NEG_INFINITY; STEPS + 1];
    for p in flesh {
        let x = (dot(*p, front) - from) / long * STEPS as f64;
        if (-0.5..STEPS as f64 + 0.5).contains(&x) {
            let k = x.round().max(0.0) as usize;
            top[k] = top[k].max(p[1]);
        }
    }
    // Few points, where the model is made of few faces: between the ones there are.
    let at = |x: f64| -> Option<f64> {
        let known = |k: &usize| top[*k].is_finite();
        let a = (0..=x.floor() as usize).rev().find(known)?;
        let b = (x.ceil() as usize..=STEPS).find(known)?;
        let u = if b > a {
            (x - a as f64) / (b - a) as f64
        } else {
            0.0
        };
        Some(top[a] + (top[b] - top[a]) * u)
    };
    let sits = 0.6;
    let high = at(sits * STEPS as f64)?;
    let along = from + sits * long;
    let half = flesh
        .iter()
        .filter(|p| (dot(**p, front) - along).abs() < 0.2 * long)
        .map(|p| (dot(*p, side) - middle).abs())
        .fold(0.0, f64::max);
    let flat = add(scale(front, along), scale(side, middle));
    Some(([flat[0], high, flat[2]], half))
}

/// Every vertex of the skinned meshes, where it is at rest, with the bone that holds it most.
pub(crate) fn flesh(glb: &Glb, nodes: &[Node], w: &[M4]) -> Result<Vec<(usize, V3)>, String> {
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
    /// `raised` is how far off the ground a foot is (0..1), when the way it walks tells; below 0 how
    /// much of it stays flat however low the body bends.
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
        let q = match raised {
            Some(flat) if flat <= -1.0 => facing,
            Some(flat) if flat < 0.0 => {
                let own = smooth((here - there) / (0.3 * self.leg) - 0.1);
                q_lerp(facing, shin, (0.6 * own).max(lying) * (1.0 + flat))
            }
            _ => q_lerp(facing, shin, lifted.max(lying)),
        };
        // Turned about the ankle, and the ankle where the shin has it.
        let back = m_trs(scale(self.ankle, -1.0), QI, [1.0; 3]);
        let turned = m_mul(&m_trs(m_point(&p, self.ankle), q, [1.0; 3]), &back);
        m_mul(&turned, &self.rest)
    }
}
