// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Reading and writing binary glTF (`.glb`). The JSON is kept as it is; kımıltı only adds an
//! animation, the data it needs, and a credit line.

use crate::image::Wrap;
use crate::math::*;
use serde_json::{json, Value};

const MAGIC: u32 = 0x4654_6C67;
const JSON_CHUNK: u32 = 0x4E4F_534A;
const BIN_CHUNK: u32 = 0x004E_4942;

/// Largest `.glb` kımıltı reads (512 MiB).
pub const MAX_BYTES: usize = 512 << 20;

#[derive(Clone)]
pub struct Glb {
    pub json: Value,
    pub bin: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub parent: Option<usize>,
    pub t: V3,
    pub r: Q,
    pub s: V3,
    pub mesh: Option<usize>,
}

/// One drawable triangle list: positions in mesh space, indices, base colour (linear RGBA).
/// A skin's joint nodes and their inverse bind matrices.
pub type SkinData = (Vec<usize>, Vec<M4>);

pub struct Prim {
    pub pos: Vec<V3>,
    pub idx: Vec<[u32; 3]>,
    pub color: [f64; 4],
    /// Skinning: up to four joint slots (indices into the node's skin) and weights per vertex.
    pub skin: Option<Vec<([u16; 4], [f32; 4])>>,
}

/// What the preview needs to draw a primitive as it is meant to look.
pub struct Look {
    /// The texture on it, with a place in it for every point.
    pub picture: Option<usize>,
    pub uv: Vec<[f32; 2]>,
    pub colour: Option<Vec<[f32; 4]>>,
    pub normal: Option<Vec<V3>>,
    /// See-through where its alpha is less than this.
    pub cut: Option<f32>,
    /// See-through by its alpha.
    pub clear: bool,
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Glb {
    pub fn parse(bytes: &[u8]) -> Result<Glb, String> {
        Ok(Glb::opened(bytes)?.0)
    }

    /// The file, and whether it came packed.
    pub fn opened(bytes: &[u8]) -> Result<(Glb, bool), String> {
        if bytes.len() > MAX_BYTES {
            return Err(format!("file is larger than {} MiB", MAX_BYTES >> 20));
        }
        if bytes.len() < 20 || u32_at(bytes, 0) != MAGIC {
            return Err(match crate::fbx::is(bytes) {
                true => "this is an .fbx, not a .glb".into(),
                false => "not a .glb file (missing 'glTF' header)".into(),
            });
        }
        if u32_at(bytes, 4) != 2 {
            return Err("only glTF 2.0 .glb files are supported".into());
        }
        let mut off = 12;
        let (mut json, mut bin) = (None, Vec::new());
        while off + 8 <= bytes.len() {
            let len = u32_at(bytes, off) as usize;
            let kind = u32_at(bytes, off + 4);
            let end = (off + 8)
                .checked_add(len)
                .filter(|&e| e <= bytes.len())
                .ok_or(".glb chunk runs past the end")?;
            let chunk = &bytes[off + 8..end];
            match kind {
                JSON_CHUNK => {
                    json = Some(
                        serde_json::from_slice::<Value>(chunk)
                            .map_err(|e| format!(".glb JSON: {e}"))?,
                    )
                }
                BIN_CHUNK if bin.is_empty() => bin = chunk.to_vec(),
                _ => {}
            }
            off = end;
        }
        let json = json.ok_or(".glb has no JSON chunk")?;
        if !json.is_object() {
            return Err(".glb JSON is not an object".into());
        }
        let mut glb = Glb { json, bin };
        glb.sound()?;
        let packed = crate::unpack::open(&mut glb)?;
        Ok((glb, packed))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut j = serde_json::to_vec(&self.json).expect("JSON serialises");
        while !j.len().is_multiple_of(4) {
            j.push(b' ');
        }
        let mut b = self.bin.clone();
        while !b.len().is_multiple_of(4) {
            b.push(0);
        }
        let total = 12 + 8 + j.len() + if b.is_empty() { 0 } else { 8 + b.len() };
        let mut out = Vec::with_capacity(total);
        for v in [MAGIC, 2, total as u32, j.len() as u32, JSON_CHUNK] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&j);
        if !b.is_empty() {
            out.extend_from_slice(&(b.len() as u32).to_le_bytes());
            out.extend_from_slice(&BIN_CHUNK.to_le_bytes());
            out.extend_from_slice(&b);
        }
        out
    }

    /// Give a scaled node's scale to a new child node that carries its mesh, so the node itself is
    /// unscaled. Children attached under a non-uniformly scaled node would otherwise be sheared
    /// when they rotate (glTF has no way to stop scale from passing down).
    fn split_scale(&mut self, i: usize) -> Result<(), String> {
        let n = &self.nodes()?[i];
        if n.s.iter().all(|&k| (k - 1.0).abs() < 1e-9) {
            return Ok(());
        }
        self.split(i, (n.t, n.r, [1.0; 3]), (QI, n.s))
    }

    /// Gives a node's turn, and its size with it, to a new child that carries its mesh.
    pub(crate) fn split_turn(&mut self, i: usize) -> Result<(), String> {
        let n = &self.nodes()?[i];
        self.split(i, (n.t, QI, [1.0; 3]), (n.r, n.s))
    }

    /// Leaves a node with `stays` of its transform; the turn and size taken off go to a new child
    /// with its mesh, and into the children it has.
    fn split(&mut self, i: usize, stays: (V3, Q, V3), (r, s): (Q, V3)) -> Result<(), String> {
        let nodes = self.nodes()?;
        let taken = m_trs([0.0; 3], r, s);
        let list = self.json["nodes"][i]["children"].as_array().cloned();
        for c in list.unwrap_or_default() {
            let Some(c) = c.as_u64().map(|c| c as usize) else {
                continue;
            };
            let cn = &nodes[c];
            let at = m_decompose(&m_mul(&taken, &m_trs(cn.t, cn.r, cn.s)));
            self.place(c, at)?;
        }
        let name = format!("{}_sekil", nodes[i].name);
        let mut shape = json!({"name": name, "scale": s, "extras": {"kimilti_shape": true}});
        if r != QI {
            shape["rotation"] = json!(r);
        }
        let node = self.json["nodes"][i].as_object_mut().ok_or("bad node")?;
        if let Some(m) = node.remove("mesh") {
            shape["mesh"] = m;
        }
        self.place(i, stays)?;
        let arr = self.json["nodes"].as_array_mut().ok_or("no nodes")?;
        arr.push(shape);
        let k = arr.len() - 1;
        match self.json["nodes"][i]
            .get_mut("children")
            .and_then(Value::as_array_mut)
        {
            Some(ch) => ch.push(json!(k)),
            None => self.json["nodes"][i]["children"] = json!([k]),
        }
        Ok(())
    }

    /// Writes where a node is in its parent.
    pub(crate) fn place(&mut self, i: usize, (t, r, s): (V3, Q, V3)) -> Result<(), String> {
        let n = self.json["nodes"][i].as_object_mut().ok_or("bad node")?;
        n.remove("matrix");
        n.insert("translation".into(), json!(t));
        n.insert("rotation".into(), json!(r));
        n.insert("scale".into(), json!(s));
        Ok(())
    }

    /// Make node `child` a child of node `parent`, keeping where it is in the world.
    pub fn reparent(&mut self, child: usize, parent: usize) -> Result<(), String> {
        self.split_scale(parent)?;
        let nodes = self.nodes()?;
        if child == parent {
            return Err("a node cannot be attached to itself".into());
        }
        // Refuse loops: the parent must not sit below the child.
        let mut p = Some(parent);
        while let Some(i) = p {
            if i == child {
                return Err(format!(
                    "'{}' is already below '{}'; attaching would make a loop",
                    nodes[parent].name, nodes[child].name
                ));
            }
            p = nodes[i].parent;
        }
        let world = |i: usize| -> M4 {
            let mut m = m_trs(nodes[i].t, nodes[i].r, nodes[i].s);
            let mut p = nodes[i].parent;
            while let Some(j) = p {
                m = m_mul(&m_trs(nodes[j].t, nodes[j].r, nodes[j].s), &m);
                p = nodes[j].parent;
            }
            m
        };
        let inv = m_inverse(&world(parent)).ok_or("the parent node has a zero scale")?;
        let (t, r, s) = m_decompose(&m_mul(&inv, &world(child)));
        let child_v = serde_json::json!(child);
        // Unhook the child from its old parent and from the scene roots.
        if let Some(old) = nodes[child].parent {
            if let Some(ch) = self.json["nodes"][old]["children"].as_array_mut() {
                ch.retain(|c| c != &child_v);
            }
        }
        if let Some(scenes) = self.json["scenes"].as_array_mut() {
            for sc in scenes {
                if let Some(roots) = sc["nodes"].as_array_mut() {
                    roots.retain(|c| c != &child_v);
                }
            }
        }
        let pn = &mut self.json["nodes"][parent];
        match pn.get_mut("children").and_then(Value::as_array_mut) {
            Some(ch) => ch.push(child_v),
            None => pn["children"] = json!([child]),
        }
        self.place(child, (t, r, s))
    }

    /// Whether the JSON is built the way glTF says: lists of objects that point to things there
    /// are. The rest of the program counts on it, and a broken file is told apart here.
    fn sound(&self) -> Result<(), String> {
        const LISTS: [&str; 14] = [
            "accessors",
            "animations",
            "buffers",
            "bufferViews",
            "cameras",
            "images",
            "materials",
            "meshes",
            "nodes",
            "samplers",
            "scenes",
            "skins",
            "textures",
            "extensionsUsed",
        ];
        for key in LISTS {
            let Some(list) = self.json.get(key) else {
                continue;
            };
            let list = list.as_array();
            let list = list.ok_or(format!(".glb JSON: '{key}' is not a list"))?;
            let bad = |v: &Value| match key {
                "extensionsUsed" => !v.is_string(),
                _ => !v.is_object(),
            };
            if let Some(i) = list.iter().position(bad) {
                return Err(format!(".glb JSON: {key} {i} is not what glTF has there"));
            }
        }
        for (i, n) in self.arr("nodes").iter().enumerate() {
            for (key, list) in [("mesh", "meshes"), ("skin", "skins"), ("camera", "cameras")] {
                let there = |v: &Value| v.as_u64().is_some_and(|k| k < self.arr(list).len() as u64);
                if n.get(key).is_some_and(|v| !there(v)) {
                    return Err(format!("node {i} has a {key} that is not in the file"));
                }
            }
            if n.get("children").is_some_and(|c| !c.is_array()) {
                return Err(format!("node {i} has a bad child"));
            }
            // As far as a scene could ever reach, and still a number when written.
            let far = |v: &Value| v.as_f64().is_some_and(|v| v.abs() > 1e12);
            let put = ["translation", "rotation", "scale", "matrix"];
            let put = put.iter().filter_map(|k| n[*k].as_array());
            if put.flatten().any(far) {
                return Err(format!("node {i} has a malformed transform"));
            }
        }
        for (i, m) in self.arr("meshes").iter().enumerate() {
            let prims = m["primitives"].as_array();
            let good = |p: &Value| p["attributes"].is_object();
            if !prims.is_some_and(|p| p.iter().all(good)) {
                return Err(format!("mesh {i} has no proper primitives"));
            }
        }
        Ok(())
    }

    fn arr(&self, key: &str) -> &[Value] {
        self.json
            .get(key)
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Whether the file came from Forma (Z-up scripts, Y-up file). A file kımıltı wrote keeps
    /// Forma's `forma_yup` mark and the old generator as `extras.source_generator`, so its own
    /// output fed back in is still read as Forma's.
    pub fn from_forma(&self) -> bool {
        let a = &self.json["asset"];
        // Sculta (Forma's new name) and Forma both write Z-up scripts out as Y-up glTF.
        let forma = |v: &Value| {
            v.as_str()
                .is_some_and(|g| g.starts_with("sculta") || g.starts_with("forma"))
        };
        a["extras"]["sculta_yup"].as_bool().is_some()
            || a["extras"]["forma_yup"].as_bool().is_some()
            || forma(&a["generator"])
            || forma(&a["extras"]["source_generator"])
    }

    /// Sign the file: `asset.generator` becomes kımıltı's, and the generator it replaces (Forma's,
    /// say) is kept in `asset.extras.source_generator`. Other asset fields are left as they are.
    pub fn sign(&mut self) {
        if !self.json["asset"].is_object() {
            self.json["asset"] = serde_json::json!({"version": "2.0"});
        }
        let asset = &mut self.json["asset"];
        let old = asset["generator"].as_str().map(str::to_owned);
        let ours = |g: &str| g.starts_with("kimilti") || g.starts_with("kipir");
        if let Some(old) = old.filter(|g| !ours(g)) {
            if !asset["extras"].is_object() {
                asset["extras"] = serde_json::json!({});
            }
            asset["extras"]["source_generator"] = old.into();
        }
        asset["generator"] = crate::credit::generator().into();
    }

    pub fn nodes(&self) -> Result<Vec<Node>, String> {
        let raw = self.arr("nodes");
        let mut nodes: Vec<Node> = Vec::with_capacity(raw.len());
        for (i, n) in raw.iter().enumerate() {
            let f = |k: &str, d: &[f64]| -> Vec<f64> {
                n.get(k)
                    .and_then(Value::as_array)
                    .map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect())
                    .unwrap_or_else(|| d.to_vec())
            };
            let (t, r, s) = if let Some(m) = n.get("matrix").and_then(Value::as_array) {
                let mut mm = [0.0; 16];
                for (k, v) in m.iter().take(16).enumerate() {
                    mm[k] = v.as_f64().unwrap_or(0.0);
                }
                m_decompose(&mm)
            } else {
                let t = f("translation", &[0.0, 0.0, 0.0]);
                let r = f("rotation", &QI);
                let s = f("scale", &[1.0, 1.0, 1.0]);
                if t.len() != 3 || r.len() != 4 || s.len() != 3 {
                    return Err(format!("node {i} has a malformed transform"));
                }
                (
                    [t[0], t[1], t[2]],
                    [r[0], r[1], r[2], r[3]],
                    [s[0], s[1], s[2]],
                )
            };
            nodes.push(Node {
                name: n
                    .get("name")
                    .and_then(Value::as_str)
                    .map(String::from)
                    .unwrap_or_else(|| format!("#{i}")),
                parent: None,
                t,
                r,
                s,
                mesh: n.get("mesh").and_then(Value::as_u64).map(|m| m as usize),
            });
        }
        for (i, n) in raw.iter().enumerate() {
            for c in n
                .get("children")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let c = c
                    .as_u64()
                    .map(|c| c as usize)
                    .filter(|&c| c < nodes.len())
                    .ok_or(format!("node {i} has a bad child"))?;
                if nodes[c].parent.is_some() || c == i {
                    return Err(format!("node {c} has more than one parent"));
                }
                nodes[c].parent = Some(i);
            }
        }
        // Reject cycles: every chain of parents must end.
        for i in 0..nodes.len() {
            let mut p = nodes[i].parent;
            let mut steps = 0;
            while let Some(j) = p {
                steps += 1;
                if steps > nodes.len() {
                    return Err("node hierarchy has a cycle".into());
                }
                p = nodes[j].parent;
            }
        }
        Ok(nodes)
    }

    pub fn accessor_f32(&self, idx: usize, comps: usize) -> Result<Vec<f64>, String> {
        let a = self
            .arr("accessors")
            .get(idx)
            .ok_or("accessor index out of range")?;
        let count = a["count"].as_u64().ok_or("accessor without count")? as usize;
        // More than the largest file could hold is a broken count, not a large model.
        if count.checked_mul(comps).is_none_or(|n| n > MAX_BYTES / 4) {
            return Err(format!("accessor {idx} has an impossible count ({count})"));
        }
        let parts = a["normalized"].as_bool().unwrap_or(false);
        let kind = (a["componentType"].as_u64().unwrap_or(0), parts);
        let mut out = match a.get("bufferView") {
            Some(_) => self.read(a, kind, count, comps)?,
            None => vec![0.0; count * comps],
        };
        // Shapes of a face mostly say only which points move, and where to.
        let some = &a["sparse"];
        if let Some(n) = some["count"].as_u64() {
            let (which, what) = (&some["indices"], &some["values"]);
            let of = which["componentType"].as_u64().unwrap_or(0);
            let which = self.read(which, (of, false), n as usize, 1)?;
            let what = self.read(what, kind, n as usize, comps)?;
            for (i, v) in which.iter().zip(what.chunks_exact(comps)) {
                let o = *i as usize * comps;
                let to = out.get_mut(o..o + comps);
                to.ok_or("sparse accessor index out of range")?
                    .copy_from_slice(v);
            }
        }
        Ok(out)
    }

    /// Numbers out of the buffer view `a` points to.
    fn read(
        &self,
        a: &Value,
        (ctype, parts): (u64, bool),
        count: usize,
        comps: usize,
    ) -> Result<Vec<f64>, String> {
        let bvi = a["bufferView"]
            .as_u64()
            .ok_or("accessor without a bufferView")?;
        let bv = self
            .arr("bufferViews")
            .get(bvi as usize)
            .ok_or("bufferView index out of range")?;
        if bv["buffer"].as_u64().unwrap_or(0) != 0 {
            return Err("only the .glb's own buffer is supported".into());
        }
        let esize = match ctype {
            5126 => 4,
            5125 => 4,
            5122 | 5123 => 2,
            5120 | 5121 => 1,
            _ => return Err(format!("unsupported accessor component type {ctype}")),
        };
        let stride = bv["byteStride"]
            .as_u64()
            .map(|s| s as usize)
            .unwrap_or(esize * comps);
        let from = |v: &Value| v["byteOffset"].as_u64().unwrap_or(0) as usize;
        let base = from(bv).saturating_add(from(a));
        if count > 0 {
            let last = stride.checked_mul(count - 1);
            let last = last.and_then(|n| n.checked_add(esize * comps)?.checked_add(base));
            if last.is_none_or(|n| n > self.bin.len()) {
                return Err("accessor runs past the binary chunk".into());
            }
        }
        // Whole numbers may stand for parts of one.
        let (most, least) = match (parts, ctype) {
            (true, 5120) => (127.0, -1.0),
            (true, 5121) => (255.0, 0.0),
            (true, 5122) => (32767.0, -1.0),
            (true, 5123) => (65535.0, 0.0),
            _ => (1.0, f64::NEG_INFINITY),
        };
        let b = &self.bin;
        let mut out = Vec::with_capacity(count * comps);
        for i in 0..count {
            for c in 0..comps {
                let o = base + i * stride + c * esize;
                out.push(match ctype {
                    5126 => f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64,
                    5125 => u32_at(b, o) as f64,
                    5123 => u16::from_le_bytes([b[o], b[o + 1]]) as f64 / most,
                    5122 => (i16::from_le_bytes([b[o], b[o + 1]]) as f64 / most).max(least),
                    5120 => (b[o] as i8 as f64 / most).max(least),
                    _ => b[o] as f64 / most,
                });
            }
        }
        Ok(out)
    }

    /// The names of the shapes a node's mesh can take (its morph targets), and how much of each it
    /// has at rest.
    pub fn morphs(&self, node: usize, mesh: usize) -> (Vec<String>, Vec<f64>) {
        let m = &self.json["meshes"][mesh];
        let first = &m["primitives"][0];
        let n = first["targets"].as_array().map_or(0, Vec::len);
        let names = [&m["extras"], &first["extras"]]
            .into_iter()
            .find_map(|e| e["targetNames"].as_array());
        let names = (0..n).map(|k| {
            let name = names.and_then(|a| a.get(k)?.as_str());
            name.unwrap_or_default().to_string()
        });
        let rest = [&self.json["nodes"][node]["weights"], &m["weights"]]
            .into_iter()
            .find_map(Value::as_array);
        let rest = (0..n).map(|k| rest.and_then(|a| a.get(k)?.as_f64()).unwrap_or(0.0));
        (names.collect(), rest.collect())
    }

    /// How far each point of the primitives of mesh `m` goes for its target `k`.
    pub fn morph(&self, m: usize, k: usize) -> Result<Vec<Vec<V3>>, String> {
        let mut out = Vec::new();
        for p in self.arr("meshes")[m]["primitives"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if p["mode"].as_u64().unwrap_or(4) != 4 || p["attributes"]["POSITION"].is_null() {
                continue;
            }
            let raw = match p["targets"][k]["POSITION"].as_u64() {
                Some(a) => self.accessor_f32(a as usize, 3)?,
                None => Vec::new(),
            };
            out.push(raw.as_chunks::<3>().0.to_vec());
        }
        Ok(out)
    }

    /// Triangles of mesh `m` (other primitive modes are skipped).
    pub fn mesh_prims(&self, m: usize) -> Result<Vec<Prim>, String> {
        let mesh = self.arr("meshes").get(m).ok_or("mesh index out of range")?;
        let mut out = Vec::new();
        for p in mesh["primitives"].as_array().into_iter().flatten() {
            if p["mode"].as_u64().unwrap_or(4) != 4 {
                continue;
            }
            let Some(pa) = p["attributes"]["POSITION"].as_u64() else {
                continue;
            };
            let raw = self.accessor_f32(pa as usize, 3)?;
            let pos: Vec<V3> = raw
                .as_chunks::<3>()
                .0
                .iter()
                .map(|c| [c[0], c[1], c[2]])
                .collect();
            let flat: Vec<u32> = match p.get("indices").and_then(Value::as_u64) {
                Some(ia) => self
                    .accessor_f32(ia as usize, 1)?
                    .into_iter()
                    .map(|v| v as u32)
                    .collect(),
                None => (0..pos.len() as u32).collect(),
            };
            let idx: Vec<[u32; 3]> = flat
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|c| c.iter().all(|&v| (v as usize) < pos.len()))
                .map(|c| [c[0], c[1], c[2]])
                .collect();
            // Plain white, except that what has no colour at all is easier to see in grey.
            let worn = p["attributes"]["COLOR_0"].is_u64()
                || p["material"].as_u64().is_some_and(|m| {
                    let m = self.arr("materials").get(m as usize);
                    m.is_some_and(|m| m["pbrMetallicRoughness"]["baseColorTexture"].is_object())
                });
            let mut color = if worn { [1.0; 4] } else { [0.8, 0.8, 0.8, 1.0] };
            if let Some(mi) = p.get("material").and_then(Value::as_u64) {
                if let Some(f) = self
                    .arr("materials")
                    .get(mi as usize)
                    .and_then(|m| m["pbrMetallicRoughness"]["baseColorFactor"].as_array())
                {
                    for (k, v) in f.iter().take(4).enumerate() {
                        color[k] = v.as_f64().unwrap_or(color[k]);
                    }
                }
            }
            let skin = match (
                p["attributes"]["JOINTS_0"].as_u64(),
                p["attributes"]["WEIGHTS_0"].as_u64(),
            ) {
                (Some(j), Some(w)) => {
                    let j = self.accessor_f32(j as usize, 4)?;
                    let w = self.accessor_f32(w as usize, 4)?;
                    if j.len() != pos.len() * 4 || w.len() != pos.len() * 4 {
                        return Err("JOINTS_0/WEIGHTS_0 do not match POSITION".into());
                    }
                    Some(
                        j.as_chunks::<4>()
                            .0
                            .iter()
                            .zip(w.as_chunks::<4>().0.iter())
                            .map(|(j, w)| {
                                // Some files' weights do not add up to 1; players even them out.
                                let sum: f64 = w.iter().sum();
                                let even = sum > 0.0 && (sum - 1.0).abs() > 1e-3;
                                let w = if even { w.map(|w| w / sum) } else { *w };
                                (
                                    [0, 1, 2, 3].map(|k| j[k] as u16),
                                    [0, 1, 2, 3].map(|k| w[k] as f32),
                                )
                            })
                            .collect(),
                    )
                }
                _ => None,
            };
            out.push(Prim {
                pos,
                idx,
                color,
                skin,
            });
        }
        Ok(out)
    }

    /// How each primitive `mesh_prims` gives looks: its material, and what its points have for it.
    pub fn looks(&self, m: usize) -> Result<Vec<Look>, String> {
        let mut out = Vec::new();
        let prims = self.arr("meshes")[m]["primitives"].as_array();
        for p in prims.into_iter().flatten() {
            let at = &p["attributes"];
            if p["mode"].as_u64().unwrap_or(4) != 4 || at["POSITION"].as_u64().is_none() {
                continue;
            }
            let read = |name: &str, comps: usize| -> Option<Vec<f32>> {
                let all = self.accessor_f32(at[name].as_u64()? as usize, comps);
                Some(all.ok()?.into_iter().map(|v| v as f32).collect())
            };
            let none = Value::Null;
            let mat = p["material"].as_u64();
            let mat = mat.and_then(|i| self.arr("materials").get(i as usize));
            let mat = mat.unwrap_or(&none);
            let base = &mat["pbrMetallicRoughness"]["baseColorTexture"];
            let shift = &base["extensions"]["KHR_texture_transform"];
            let set = shift["texCoord"].as_u64().or(base["texCoord"].as_u64());
            let picture = base["index"].as_u64().map(|i| i as usize);
            let uv = picture.and_then(|_| read(&format!("TEXCOORD_{}", set.unwrap_or(0)), 2));
            let pair = |v: &Value, d: f64| [0, 1].map(|k| v[k].as_f64().unwrap_or(d) as f32);
            let (by, size) = (pair(&shift["offset"], 0.0), pair(&shift["scale"], 1.0));
            let (sin, cos) = (shift["rotation"].as_f64().unwrap_or(0.0) as f32).sin_cos();
            let uv = uv.map(|all| {
                let all = all.as_chunks::<2>().0.iter();
                all.map(|c| {
                    let (u, v) = (c[0] * size[0], c[1] * size[1]);
                    [cos * u + sin * v + by[0], cos * v - sin * u + by[1]]
                })
                .collect::<Vec<[f32; 2]>>()
            });
            let colour = at["COLOR_0"].as_u64().and_then(|i| {
                let comps = match self.arr("accessors").get(i as usize)?["type"].as_str()? {
                    "VEC3" => 3,
                    _ => 4,
                };
                let all = read("COLOR_0", comps)?;
                let all = all.chunks_exact(comps);
                Some(
                    all.map(|c| [c[0], c[1], c[2], c.get(3).copied().unwrap_or(1.0)])
                        .collect::<Vec<[f32; 4]>>(),
                )
            });
            let normal = read("NORMAL", 3).map(|all| {
                let all = all.as_chunks::<3>().0.iter();
                all.map(|c| c.map(f64::from)).collect::<Vec<V3>>()
            });
            let n = self
                .accessor_f32(at["POSITION"].as_u64().unwrap_or(0) as usize, 3)?
                .len()
                / 3;
            out.push(Look {
                picture: picture.filter(|_| uv.as_ref().is_some_and(|u| u.len() == n)),
                uv: uv.unwrap_or_default(),
                colour: colour.filter(|c| c.len() == n),
                normal: normal.filter(|c| c.len() == n),
                cut: match mat["alphaMode"].as_str() {
                    Some("MASK") => Some(mat["alphaCutoff"].as_f64().unwrap_or(0.5) as f32),
                    _ => None,
                },
                clear: mat["alphaMode"].as_str() == Some("BLEND"),
            });
        }
        Ok(out)
    }

    /// The file of the picture of texture `i`, and how it goes on beyond its edges.
    pub fn picture(&self, i: usize) -> Option<(&[u8], [Wrap; 2])> {
        let tex = self.arr("textures").get(i)?;
        let source = tex["source"].as_u64().or_else(|| {
            let mut more = tex["extensions"].as_object()?.values();
            more.find_map(|e| e["source"].as_u64())
        })?;
        let view = self.arr("images").get(source as usize)?["bufferView"].as_u64()?;
        let view = self.arr("bufferViews").get(view as usize)?;
        let from = view["byteOffset"].as_u64().unwrap_or(0) as usize;
        let to = from.checked_add(view["byteLength"].as_u64()? as usize)?;
        let sampler = tex["sampler"].as_u64();
        let sampler = sampler.and_then(|s| self.arr("samplers").get(s as usize));
        let wrap = ["wrapS", "wrapT"].map(|k| match sampler.and_then(|s| s[k].as_u64()) {
            Some(33071) => Wrap::Clamp,
            Some(33648) => Wrap::Mirror,
            _ => Wrap::Repeat,
        });
        Some((self.bin.get(from..to)?, wrap))
    }

    /// Bounds of mesh `m` in mesh space.
    pub fn mesh_bounds(&self, m: usize) -> Option<(V3, V3)> {
        self.mesh_box(m, &M_ID)
    }

    /// Bounds of mesh `m` as `by` places it, from its points: no wider than it is when turned.
    pub fn mesh_box(&self, m: usize, by: &M4) -> Option<(V3, V3)> {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in self.mesh_prims(m).ok()? {
            for v in p.pos {
                let v = m_point(by, v);
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k]);
                    hi[k] = hi[k].max(v[k]);
                }
            }
        }
        (lo[0] <= hi[0]).then_some((lo, hi))
    }

    /// Joints and inverse bind matrices of node `ni`'s skin, if it has one.
    pub fn skin_of(&self, ni: usize) -> Result<Option<SkinData>, String> {
        let Some(si) = self.json["nodes"][ni]["skin"].as_u64() else {
            return Ok(None);
        };
        let skin = self
            .arr("skins")
            .get(si as usize)
            .ok_or("skin index out of range")?;
        let joints: Vec<usize> = skin["joints"]
            .as_array()
            .ok_or("skin without joints")?
            .iter()
            .map(|j| j.as_u64().map(|j| j as usize).ok_or("bad joint"))
            .collect::<Result<_, _>>()?;
        let ibm = match skin.get("inverseBindMatrices").and_then(Value::as_u64) {
            Some(a) => {
                let f = self.accessor_f32(a as usize, 16)?;
                f.as_chunks::<16>()
                    .0
                    .iter()
                    .map(|c| std::array::from_fn(|k| c[k]))
                    .collect()
            }
            None => vec![M_ID; joints.len()],
        };
        if ibm.len() != joints.len() || joints.iter().any(|&j| j >= self.arr("nodes").len()) {
            return Err("skin joints and bind matrices do not match".into());
        }
        Ok(Some((joints, ibm)))
    }

    /// Append raw little-endian data as a new bufferView + accessor; returns the accessor index.
    /// Vertex data is marked as such (`target` 34962), as glTF asks.
    pub(crate) fn push_raw(
        &mut self,
        bytes: &[u8],
        count: usize,
        ctype: u32,
        kind: &str,
        bounds: Option<(Vec<f32>, Vec<f32>)>,
    ) -> usize {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let offset = self.bin.len();
        self.bin.extend_from_slice(bytes);
        let obj = self.json.as_object_mut().expect("object");
        let views = obj
            .entry("bufferViews")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("array");
        let mut bv = json!({"buffer": 0, "byteOffset": offset, "byteLength": bytes.len()});
        if kind != "MAT4" {
            bv["target"] = json!(34962);
        }
        views.push(bv);
        let view = views.len() - 1;
        let mut acc =
            json!({"bufferView": view, "componentType": ctype, "count": count, "type": kind});
        if let Some((lo, hi)) = bounds {
            acc["min"] = json!(lo);
            acc["max"] = json!(hi);
        }
        let accs = obj
            .entry("accessors")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("array");
        accs.push(acc);
        let n = accs.len() - 1;
        self.sync_buffer_len();
        n
    }

    /// Appends bytes as a bufferView of their own; returns its index.
    pub(crate) fn push_view(&mut self, bytes: &[u8]) -> usize {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        let from = self.bin.len();
        self.bin.extend_from_slice(bytes);
        let view = json!({"buffer": 0, "byteOffset": from, "byteLength": bytes.len()});
        let i = self.add_to("bufferViews", view);
        self.sync_buffer_len();
        i
    }

    /// What a mesh says of each of its points; returns the accessor index.
    pub(crate) fn push_points(&mut self, data: &[f32], kind: &str) -> usize {
        let i = self.push_floats(data, kind, kind == "VEC3");
        let last = self.json["bufferViews"].as_array_mut();
        if let Some(view) = last.and_then(|v| v.last_mut()) {
            view["target"] = json!(34962);
        }
        i
    }

    /// Triangles' corners, each two or four bytes; returns the accessor index.
    pub(crate) fn push_indices(&mut self, bytes: &[u8], count: usize, ctype: u32) -> usize {
        let view = self.push_view(bytes);
        self.json["bufferViews"][view]["target"] = json!(34963);
        self.add_to(
            "accessors",
            json!({"bufferView": view, "componentType": ctype, "count": count, "type": "SCALAR"}),
        )
    }

    /// `count` points of which only these are not zero; returns the accessor index.
    pub(crate) fn push_sparse(&mut self, some: &[(u32, [f32; 3])], count: usize) -> usize {
        let edge = |pick: fn(f32, f32) -> f32| -> [f32; 3] {
            std::array::from_fn(|k| some.iter().map(|s| s.1[k]).fold(0.0, pick))
        };
        let mut a = json!({
            "componentType": 5126, "count": count, "type": "VEC3",
            "min": edge(f32::min), "max": edge(f32::max),
        });
        // Some readers want to see at least one, even where nothing moves.
        let some = if some.is_empty() {
            &[(0, [0.0; 3])]
        } else {
            some
        };
        let which: Vec<u8> = some.iter().flat_map(|s| s.0.to_le_bytes()).collect();
        let what = some.iter().flat_map(|s| s.1).flat_map(f32::to_le_bytes);
        let what: Vec<u8> = what.collect();
        let (which, what) = (self.push_view(&which), self.push_view(&what));
        a["sparse"] = json!({
            "count": some.len(), "indices": {"bufferView": which, "componentType": 5125},
            "values": {"bufferView": what},
        });
        self.add_to("accessors", a)
    }

    /// Adds to one of the file's lists; returns the index.
    pub(crate) fn add_to(&mut self, list: &str, what: Value) -> usize {
        let all = self.json.as_object_mut().expect("object");
        let all = all.entry(list).or_insert_with(|| json!([]));
        let all = all.as_array_mut().expect("array");
        all.push(what);
        all.len() - 1
    }

    /// Add a bone: an empty node with its joint at `head` (file coordinates, scene space), under
    /// bone node `parent` if given (bones are unrotated at rest, so offsets add up). Returns its index.
    pub fn add_bone(&mut self, name: &str, head: V3, parent: Option<(usize, V3)>) -> usize {
        let t = match parent {
            Some((_, ph)) => sub(head, ph),
            None => head,
        };
        let arr = self
            .json
            .as_object_mut()
            .expect("object")
            .entry("nodes")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("array");
        arr.push(json!({"name": name, "translation": t, "extras": {"kimilti_bone": true}}));
        let i = arr.len() - 1;
        match parent {
            Some((p, _)) => match self.json["nodes"][p]
                .get_mut("children")
                .and_then(Value::as_array_mut)
            {
                Some(ch) => ch.push(json!(i)),
                None => self.json["nodes"][p]["children"] = json!([i]),
            },
            None => {
                let scene = self.json["scene"].as_u64().unwrap_or(0) as usize;
                if self.json["scenes"].as_array().is_none_or(|s| s.is_empty()) {
                    self.json["scenes"] = json!([{"nodes": []}]);
                }
                match self.json["scenes"][scene]
                    .get_mut("nodes")
                    .and_then(Value::as_array_mut)
                {
                    Some(r) => r.push(json!(i)),
                    None => self.json["scenes"][scene]["nodes"] = json!([i]),
                }
            }
        }
        i
    }

    /// Skin mesh node `ni` to `bones` (node index, head, tail in scene space, file axes). The mesh
    /// is copied with its vertices baked into scene space (the node becomes an unmoved root), and
    /// each vertex is weighted to its nearest bones by distance to their head-tail segments.
    pub fn skin_node(&mut self, ni: usize, bones: &[(usize, V3, V3)]) -> Result<(), String> {
        let nodes = self.nodes()?;
        let n = &nodes[ni];
        let mi = n
            .mesh
            .ok_or_else(|| format!("'{}' has no mesh to skin", n.name))?;
        if bones.is_empty() || bones.len() > 255 {
            return Err("deri/skin needs 1 to 255 bones".into());
        }
        // The node's world matrix at rest.
        let mut world = m_trs(n.t, n.r, n.s);
        let mut p = n.parent;
        while let Some(j) = p {
            world = m_mul(&m_trs(nodes[j].t, nodes[j].r, nodes[j].s), &world);
            p = nodes[j].parent;
        }
        let normal_m = m_inverse(&world).ok_or("the mesh node has a zero scale")?;
        let mesh = self.json["meshes"][mi].clone();
        let mut new_prims = Vec::new();
        for prim in mesh["primitives"].as_array().cloned().unwrap_or_default() {
            let mut prim = prim;
            let Some(pa) = prim["attributes"]["POSITION"].as_u64() else {
                continue;
            };
            let pos: Vec<V3> = self
                .accessor_f32(pa as usize, 3)?
                .as_chunks::<3>()
                .0
                .iter()
                .map(|c| m_point(&world, [c[0], c[1], c[2]]))
                .collect();
            let mut pbytes = Vec::with_capacity(pos.len() * 12);
            let (mut lo, mut hi) = (vec![f32::INFINITY; 3], vec![f32::NEG_INFINITY; 3]);
            for v in &pos {
                for k in 0..3 {
                    let x = v[k] as f32;
                    lo[k] = lo[k].min(x);
                    hi[k] = hi[k].max(x);
                    pbytes.extend_from_slice(&x.to_le_bytes());
                }
            }
            prim["attributes"]["POSITION"] =
                json!(self.push_raw(&pbytes, pos.len(), 5126, "VEC3", Some((lo, hi))));
            if let Some(na) = prim["attributes"]["NORMAL"].as_u64() {
                let nrm = self.accessor_f32(na as usize, 3)?;
                let mut nb = Vec::with_capacity(nrm.len() * 4);
                for c in nrm.as_chunks::<3>().0.iter() {
                    // Inverse-transpose: normals stay perpendicular under non-uniform scale.
                    let v = [
                        normal_m[0] * c[0] + normal_m[1] * c[1] + normal_m[2] * c[2],
                        normal_m[4] * c[0] + normal_m[5] * c[1] + normal_m[6] * c[2],
                        normal_m[8] * c[0] + normal_m[9] * c[1] + normal_m[10] * c[2],
                    ];
                    for x in norm(v) {
                        nb.extend_from_slice(&(x as f32).to_le_bytes());
                    }
                }
                prim["attributes"]["NORMAL"] =
                    json!(self.push_raw(&nb, nrm.len() / 3, 5126, "VEC3", None));
            }
            if let Some(o) = prim["attributes"].as_object_mut() {
                o.remove("TANGENT");
            }
            let mut jb = Vec::with_capacity(pos.len() * 8);
            let mut wb = Vec::with_capacity(pos.len() * 16);
            for v in &pos {
                let (j, w) = bone_weights(*v, bones);
                for x in j {
                    jb.extend_from_slice(&x.to_le_bytes());
                }
                for x in w {
                    wb.extend_from_slice(&x.to_le_bytes());
                }
            }
            prim["attributes"]["JOINTS_0"] =
                json!(self.push_raw(&jb, pos.len(), 5123, "VEC4", None));
            prim["attributes"]["WEIGHTS_0"] =
                json!(self.push_raw(&wb, pos.len(), 5126, "VEC4", None));
            new_prims.push(prim);
        }
        if new_prims.is_empty() {
            return Err(format!("'{}' has no triangles to skin", n.name));
        }
        // Inverse bind matrices: bones are unrotated at rest, so each is a translation by -head.
        let mut ib = Vec::with_capacity(bones.len() * 64);
        for (_, head, _) in bones {
            let m = m_trs(scale(*head, -1.0), QI, [1.0; 3]);
            for x in m {
                ib.extend_from_slice(&(x as f32).to_le_bytes());
            }
        }
        let ibm = self.push_raw(&ib, bones.len(), 5126, "MAT4", None);
        let mut new_mesh = mesh.clone();
        new_mesh["primitives"] = json!(new_prims);
        new_mesh["name"] = json!(format!("{}_deri", mesh["name"].as_str().unwrap_or(&n.name)));
        // Replace the mesh in place when only this node uses it; otherwise add a copy.
        let shared = nodes
            .iter()
            .enumerate()
            .any(|(k, o)| k != ni && o.mesh == Some(mi));
        let meshes = self.json["meshes"].as_array_mut().ok_or("no meshes")?;
        let new_mi = if shared {
            meshes.push(new_mesh);
            meshes.len() - 1
        } else {
            meshes[mi] = new_mesh;
            mi
        };
        let skins = self
            .json
            .as_object_mut()
            .expect("object")
            .entry("skins")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("array");
        skins.push(json!({"joints": bones.iter().map(|b| b.0).collect::<Vec<_>>(), "inverseBindMatrices": ibm}));
        let skin = skins.len() - 1;
        let node = self.json["nodes"][ni].as_object_mut().ok_or("bad node")?;
        node.insert("mesh".into(), json!(new_mi));
        node.insert("skin".into(), json!(skin));
        node.remove("matrix");
        node.insert("translation".into(), json!([0.0, 0.0, 0.0]));
        node.insert("rotation".into(), json!(QI));
        node.insert("scale".into(), json!([1.0, 1.0, 1.0]));
        Ok(())
    }

    /// Append float data to the binary chunk as a new bufferView + accessor; returns the accessor index.
    pub fn push_floats(&mut self, data: &[f32], kind: &str, with_bounds: bool) -> usize {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let comps = match kind {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "MAT4" => 16,
            _ => 4,
        };
        let offset = self.bin.len();
        for v in data {
            self.bin.extend_from_slice(&v.to_le_bytes());
        }
        let obj = self.json.as_object_mut().expect("object");
        let views = obj
            .entry("bufferViews")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("array");
        views.push(json!({"buffer": 0, "byteOffset": offset, "byteLength": data.len() * 4}));
        let view = views.len() - 1;
        let mut acc = json!({"bufferView": view, "componentType": 5126, "count": data.len() / comps, "type": kind});
        if with_bounds {
            let mut lo = vec![f32::INFINITY; comps];
            let mut hi = vec![f32::NEG_INFINITY; comps];
            for c in data.chunks_exact(comps) {
                for k in 0..comps {
                    lo[k] = lo[k].min(c[k]);
                    hi[k] = hi[k].max(c[k]);
                }
            }
            acc["min"] = json!(lo);
            acc["max"] = json!(hi);
        }
        let accs = obj
            .entry("accessors")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("array");
        accs.push(acc);
        let n = accs.len() - 1;
        self.sync_buffer_len();
        n
    }

    fn sync_buffer_len(&mut self) {
        let len = self.bin.len().div_ceil(4) * 4;
        let obj = self.json.as_object_mut().expect("object");
        let bufs = obj
            .entry("buffers")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("array");
        if bufs.is_empty() {
            bufs.push(json!({}));
        }
        bufs[0]["byteLength"] = json!(len);
    }
}

/// Up to four nearest bones for a vertex, weighted by inverse fourth power of the distance to each
/// bone's head-tail segment, so a vertex near a joint blends the two bones that meet there.
fn bone_weights(v: V3, bones: &[(usize, V3, V3)]) -> ([u16; 4], [f32; 4]) {
    let mut d: Vec<(f64, usize)> = bones
        .iter()
        .enumerate()
        .map(|(i, &(_, a, b))| {
            let ab = sub(b, a);
            let l2 = dot(ab, ab);
            let t = if l2 > 0.0 {
                (dot(sub(v, a), ab) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (len(sub(v, add(a, scale(ab, t)))), i)
        })
        .collect();
    d.sort_by(|x, y| x.0.total_cmp(&y.0));
    let near = d[0].0.max(1e-6);
    let mut j = [0u16; 4];
    let mut w = [0f32; 4];
    let mut sum = 0.0;
    for (k, &(dist, i)) in d.iter().take(4).enumerate() {
        // Ignore bones much farther than the nearest: they should not pull this vertex.
        let r = dist.max(1e-6) / near;
        let wt = if r > 3.0 { 0.0 } else { 1.0 / r.powi(4) };
        j[k] = i as u16;
        w[k] = wt as f32;
        sum += wt;
    }
    for k in 0..4 {
        w[k] = (w[k] as f64 / sum) as f32;
        if w[k] == 0.0 {
            j[k] = 0; // unused slots must point at joint 0
        }
    }
    (j, w)
}
