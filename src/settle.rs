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
            let m = world(&nodes, i);
            let (t, r, s) = m_decompose(&m);
            // Squeezed askew, it cannot be written as one turn and size.
            let same = m_trs(t, r, s);
            let far = m.iter().fold(1e-9f64, |a, x| a.max(x.abs()));
            if m.iter().zip(same).all(|(a, b)| (a - b).abs() < 1e-5 * far) {
                glb.lift(i, (t, r, s))?;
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
