// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Evens out how a model was put together, for the parts a script names. Programs that write `.glb`
//! files like to put a whole scene inside one node, turned upright and a hundredth of its size, and
//! leave parts with a turn of their own that their mesh takes back. None of it can be seen, and the
//! moves should not come out any differently for it.

use crate::glb::{Glb, Node};
use crate::math::*;
use serde_json::{json, Value};
use std::collections::HashSet;

/// Whether a script says this name (or a longer name does not merely have it inside).
fn says(script: &str, name: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    !name.is_empty()
        && script.match_indices(name).any(|(at, _)| {
            !script[..at].chars().next_back().is_some_and(part)
                && !script[at + name.len()..].chars().next().is_some_and(part)
        })
}

fn own(n: &Node) -> M4 {
    m_trs(n.t, n.r, n.s)
}

/// `own` under all that is above it.
fn world(nodes: &[Node], i: usize) -> M4 {
    let mut m = own(&nodes[i]);
    let mut p = nodes[i].parent;
    while let Some(j) = p {
        m = m_mul(&own(&nodes[j]), &m);
        p = nodes[j].parent;
    }
    m
}

/// A place as a move, a turn and a size; not when it is squeezed askew and none of those say so.
fn told(m: &M4) -> Option<(V3, Q, V3)> {
    let (t, r, s) = m_decompose(m);
    let far = m.iter().fold(1e-9f64, |a, x| a.max(x.abs()));
    let same = m.iter().zip(m_trs(t, r, s));
    same.into_iter()
        .all(|(a, b)| (a - b).abs() < 1e-5 * far)
        .then_some((t, r, s))
}

/// The nodes that must stay as they are: what the model's own clips move, and its bones with all
/// that is above them.
fn fixed(glb: &Glb, nodes: &[Node]) -> HashSet<usize> {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let index = |v: &Value| v.as_u64().map(|i| i as usize).filter(|i| *i < nodes.len());
    let mut all = HashSet::new();
    for a in list(&glb.json["animations"]) {
        let moved = list(&a["channels"]);
        all.extend(moved.iter().filter_map(|c| index(&c["target"]["node"])));
    }
    for s in list(&glb.json["skins"]) {
        let bones = list(&s["joints"]);
        for bone in bones.iter().chain([&s["skeleton"]]).filter_map(index) {
            let mut up = Some(bone);
            while let Some(i) = up.filter(|i| all.insert(*i)) {
                up = nodes[i].parent;
            }
        }
    }
    all
}

/// Takes the parts a script names out of the plain nodes around them, and turns that are in the way
/// of measuring them off their nodes. `whole` are the parts whose mesh has to stay on its own node.
pub fn settle(glb: &mut Glb, script: &str, whole: &[&str]) -> Result<(), String> {
    let nodes = glb.nodes()?;
    let fixed = fixed(glb, &nodes);
    let named: Vec<bool> = nodes.iter().map(|n| says(script, &n.name)).collect();
    let skinned = |glb: &Glb, i: usize| glb.json["nodes"][i].get("skin").is_some();
    for i in (0..nodes.len()).filter(|&i| named[i]) {
        if fixed.contains(&i) || skinned(glb, i) || nodes[i].parent.is_none() {
            continue;
        }
        // Only out of what is nothing but a frame: a part on another part goes with it.
        let plain = |j: usize| !named[j] && nodes[j].mesh.is_none() && !fixed.contains(&j);
        let above = std::iter::successors(nodes[i].parent, |&j| nodes[j].parent);
        if above.into_iter().all(plain) {
            if let Some(place) = told(&world(&nodes, i)) {
                glb.lift(i, place)?;
            }
        }
    }
    let nodes = glb.nodes()?;
    for i in (0..nodes.len()).filter(|&i| named[i]) {
        let n = &nodes[i];
        let Some(mesh) = n.mesh.filter(|_| !fixed.contains(&i) && !skinned(glb, i)) else {
            continue;
        };
        let prims = &glb.json["meshes"][mesh]["primitives"];
        let shapes = prims.as_array().into_iter().flatten();
        if whole.contains(&n.name.as_str()) || shapes.into_iter().any(|p| p["targets"].is_array()) {
            continue;
        }
        // What a clip of the model's own writes on a child counts on this node as it is; and a child
        // that would come out askew cannot take the turn and size over.
        let taken = m_trs([0.0; 3], n.r, n.s);
        let children = nodes
            .iter()
            .enumerate()
            .filter(|(_, c)| c.parent == Some(i));
        if children
            .into_iter()
            .any(|(k, c)| fixed.contains(&k) || told(&m_mul(&taken, &own(c))).is_none())
        {
            continue;
        }
        // Which way round is it a box: along its node, or along what its node is in?
        let room = |m: &M4| {
            let (lo, hi) = glb.mesh_box(mesh, m)?;
            let size = sub(hi, lo);
            let thin = 1e-3 * size.iter().fold(0.0f64, |a, x| a.max(*x));
            Some(size.iter().map(|x| x + thin).product::<f64>())
        };
        let (along, across) = (m_trs([0.0; 3], QI, n.s), m_trs([0.0; 3], n.r, n.s));
        if let (Some(own), Some(other)) = (room(&along), room(&across)) {
            if other < 0.9 * own {
                glb.split_turn(i)?;
            }
        }
    }
    Ok(())
}

impl Glb {
    /// Puts a node at the top of the scene, at a place there.
    fn lift(&mut self, i: usize, (t, r, s): (V3, Q, V3)) -> Result<(), String> {
        let me = json!(i);
        for n in self.json["nodes"].as_array_mut().ok_or("no nodes")? {
            if let Some(c) = n.get_mut("children").and_then(Value::as_array_mut) {
                c.retain(|c| *c != me);
                // glTF has no empty lists.
                if c.is_empty() {
                    n.as_object_mut().ok_or("bad node")?.remove("children");
                }
            }
        }
        if let Some(scenes) = self.json["scenes"].as_array_mut() {
            for sc in scenes {
                match sc.get_mut("nodes").and_then(Value::as_array_mut) {
                    Some(top) => top.push(me.clone()),
                    None => sc["nodes"] = json!([i]),
                }
            }
        }
        self.place(i, (t, r, s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A named, turned part whose child the model's own clip may move.
    fn part(clip: bool) -> Glb {
        let points: Vec<u8> = [[0.0f32, 0.0, 0.0], [4.0, 4.0, 0.1], [0.1, 0.0, 0.1]]
            .iter()
            .flatten()
            .flat_map(|x| x.to_le_bytes())
            .collect();
        let mut json = json!({
            "asset": {"version": "2.0"},
            "buffers": [{"byteLength": 36}],
            "bufferViews": [{"buffer": 0, "byteLength": 36}],
            "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3"}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
            "nodes": [
                {"name": "lid", "mesh": 0, "children": [1],
                 "rotation": [0.0, 0.0, -0.3826834323650898, 0.9238795325112867]},
                {"name": "latch", "translation": [1.0, 0.0, 0.0]}
            ],
            "scenes": [{"nodes": [0]}]
        });
        if clip {
            json["animations"] = json!([{"channels": [
                {"sampler": 0, "target": {"node": 1, "path": "rotation"}}], "samplers": []}]);
        }
        Glb { json, bin: points }
    }

    #[test]
    fn a_turn_comes_off_unless_a_clip_of_the_model_counts_on_it() {
        for clip in [false, true] {
            let mut glb = part(clip);
            let was = world(&glb.nodes().unwrap(), 1);
            settle(&mut glb, "lid: rotate x 90", &[]).unwrap();
            let nodes = glb.nodes().unwrap();
            assert_eq!(nodes[0].mesh.is_some(), clip);
            let is = world(&nodes, 1);
            assert!(was.iter().zip(is).all(|(a, b)| (a - b).abs() < 1e-9));
            let t = nodes[1].t;
            assert_eq!((t[0] - 1.0).abs() < 1e-9, clip, "{t:?}");
        }
    }

    #[test]
    fn a_child_that_would_come_out_askew_keeps_the_turn_where_it_is() {
        let mut glb = part(false);
        glb.json["nodes"][0]["scale"] = json!([1.0, 1.0, 0.2]);
        glb.json["nodes"][1]["rotation"] =
            json!([0.25881904510252074, 0.0, 0.0, 0.9659258262890683]);
        let was = world(&glb.nodes().unwrap(), 1);
        settle(&mut glb, "lid: rotate x 90", &[]).unwrap();
        let is = world(&glb.nodes().unwrap(), 1);
        assert!(was.iter().zip(is).all(|(a, b)| (a - b).abs() < 1e-9));
    }

    #[test]
    fn a_name_inside_a_longer_one_is_not_said() {
        assert!(says("door2: open door, 0..1", "door"));
        assert!(!says("door2: rotate z 90", "door"));
        assert!(!says("kapı_kolu: aç", "kapı"));
    }
}
