//! Reading and writing binary glTF (`.glb`). The JSON is kept as it is; kipir only adds an
//! animation, the data it needs, and a credit line.

use crate::math::*;
use serde_json::{json, Value};

const MAGIC: u32 = 0x4654_6C67;
const JSON_CHUNK: u32 = 0x4E4F_534A;
const BIN_CHUNK: u32 = 0x004E_4942;

/// Largest `.glb` kipir reads (512 MiB).
pub const MAX_BYTES: usize = 512 << 20;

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
pub struct Prim {
    pub pos: Vec<V3>,
    pub idx: Vec<[u32; 3]>,
    pub color: [f64; 4],
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Glb {
    pub fn parse(bytes: &[u8]) -> Result<Glb, String> {
        if bytes.len() > MAX_BYTES {
            return Err(format!("file is larger than {} MiB", MAX_BYTES >> 20));
        }
        if bytes.len() < 20 || u32_at(bytes, 0) != MAGIC {
            return Err("not a .glb file (missing 'glTF' header)".into());
        }
        if u32_at(bytes, 4) != 2 {
            return Err("only glTF 2.0 .glb files are supported".into());
        }
        let mut off = 12;
        let (mut json, mut bin) = (None, Vec::new());
        while off + 8 <= bytes.len() {
            let len = u32_at(bytes, off) as usize;
            let kind = u32_at(bytes, off + 4);
            let end = (off + 8).checked_add(len).filter(|&e| e <= bytes.len()).ok_or(".glb chunk runs past the end")?;
            let chunk = &bytes[off + 8..end];
            match kind {
                JSON_CHUNK => json = Some(serde_json::from_slice::<Value>(chunk).map_err(|e| format!(".glb JSON: {e}"))?),
                BIN_CHUNK if bin.is_empty() => bin = chunk.to_vec(),
                _ => {}
            }
            off = end;
        }
        let json = json.ok_or(".glb has no JSON chunk")?;
        if !json.is_object() {
            return Err(".glb JSON is not an object".into());
        }
        Ok(Glb { json, bin })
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
        let nodes = self.nodes()?;
        let n = &nodes[i];
        if n.s.iter().all(|&k| (k - 1.0).abs() < 1e-9) {
            return Ok(());
        }
        let sm = m_trs([0.0; 3], QI, n.s);
        // Existing children were placed under the scaled node: put that scale into them.
        for c in self.json["nodes"][i]["children"].as_array().cloned().unwrap_or_default() {
            let Some(c) = c.as_u64().map(|c| c as usize) else { continue };
            let cn = &nodes[c];
            let (t, r, s) = m_decompose(&m_mul(&sm, &m_trs(cn.t, cn.r, cn.s)));
            let o = self.json["nodes"][c].as_object_mut().ok_or("bad node")?;
            o.remove("matrix");
            o.insert("translation".into(), json!(t));
            o.insert("rotation".into(), json!(r));
            o.insert("scale".into(), json!(s));
        }
        let mut shape = json!({"name": format!("{}_sekil", n.name), "scale": n.s, "extras": {"kipir_shape": true}});
        let node = self.json["nodes"][i].as_object_mut().ok_or("bad node")?;
        if let Some(m) = node.remove("mesh") {
            shape["mesh"] = m;
        }
        node.remove("matrix");
        node.insert("translation".into(), json!(n.t));
        node.insert("rotation".into(), json!(n.r));
        node.insert("scale".into(), json!([1.0, 1.0, 1.0]));
        let arr = self.json["nodes"].as_array_mut().ok_or("no nodes")?;
        arr.push(shape);
        let k = arr.len() - 1;
        match self.json["nodes"][i].get_mut("children").and_then(Value::as_array_mut) {
            Some(ch) => ch.push(json!(k)),
            None => self.json["nodes"][i]["children"] = json!([k]),
        }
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
                return Err(format!("'{}' is already below '{}'; attaching would make a loop", nodes[parent].name, nodes[child].name));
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
        let cn = self.json["nodes"][child].as_object_mut().ok_or("bad node")?;
        cn.remove("matrix");
        cn.insert("translation".into(), json!(t));
        cn.insert("rotation".into(), json!(r));
        cn.insert("scale".into(), json!(s));
        Ok(())
    }

    fn arr(&self, key: &str) -> &[Value] {
        self.json.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Whether the file came from Forma (Z-up scripts, Y-up file).
    pub fn from_forma(&self) -> bool {
        let a = &self.json["asset"];
        a["extras"]["forma_yup"].as_bool().is_some()
            || a["generator"].as_str().is_some_and(|g| g.starts_with("forma"))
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
                ([t[0], t[1], t[2]], [r[0], r[1], r[2], r[3]], [s[0], s[1], s[2]])
            };
            nodes.push(Node {
                name: n.get("name").and_then(Value::as_str).map(String::from).unwrap_or_else(|| format!("#{i}")),
                parent: None,
                t,
                r,
                s,
                mesh: n.get("mesh").and_then(Value::as_u64).map(|m| m as usize),
            });
        }
        for (i, n) in raw.iter().enumerate() {
            for c in n.get("children").and_then(Value::as_array).into_iter().flatten() {
                let c = c.as_u64().map(|c| c as usize).filter(|&c| c < nodes.len()).ok_or(format!("node {i} has a bad child"))?;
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

    fn accessor_f32(&self, idx: usize, comps: usize) -> Result<Vec<f64>, String> {
        let a = self.arr("accessors").get(idx).ok_or("accessor index out of range")?;
        let count = a["count"].as_u64().ok_or("accessor without count")? as usize;
        let ctype = a["componentType"].as_u64().unwrap_or(0);
        let Some(bvi) = a.get("bufferView").and_then(Value::as_u64) else {
            return Ok(vec![0.0; count * comps]);
        };
        let bv = self.arr("bufferViews").get(bvi as usize).ok_or("bufferView index out of range")?;
        if bv["buffer"].as_u64().unwrap_or(0) != 0 {
            return Err("only the .glb's own buffer is supported".into());
        }
        let esize = match ctype {
            5126 => 4,
            5125 => 4,
            5123 => 2,
            5121 => 1,
            _ => return Err(format!("unsupported accessor component type {ctype}")),
        };
        let stride = bv["byteStride"].as_u64().map(|s| s as usize).unwrap_or(esize * comps);
        let base = bv["byteOffset"].as_u64().unwrap_or(0) as usize + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        if count > 0 {
            let last = base + stride * (count - 1) + esize * comps;
            if last > self.bin.len() {
                return Err("accessor runs past the binary chunk".into());
            }
        }
        let b = &self.bin;
        let mut out = Vec::with_capacity(count * comps);
        for i in 0..count {
            for c in 0..comps {
                let o = base + i * stride + c * esize;
                out.push(match ctype {
                    5126 => f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64,
                    5125 => u32_at(b, o) as f64,
                    5123 => u16::from_le_bytes([b[o], b[o + 1]]) as f64,
                    _ => b[o] as f64,
                });
            }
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
            let Some(pa) = p["attributes"]["POSITION"].as_u64() else { continue };
            let raw = self.accessor_f32(pa as usize, 3)?;
            let pos: Vec<V3> = raw.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
            let flat: Vec<u32> = match p.get("indices").and_then(Value::as_u64) {
                Some(ia) => self.accessor_f32(ia as usize, 1)?.into_iter().map(|v| v as u32).collect(),
                None => (0..pos.len() as u32).collect(),
            };
            let idx: Vec<[u32; 3]> = flat
                .chunks_exact(3)
                .filter(|c| c.iter().all(|&v| (v as usize) < pos.len()))
                .map(|c| [c[0], c[1], c[2]])
                .collect();
            let mut color = [0.8, 0.8, 0.8, 1.0];
            if let Some(mi) = p.get("material").and_then(Value::as_u64) {
                if let Some(f) = self.arr("materials").get(mi as usize).and_then(|m| m["pbrMetallicRoughness"]["baseColorFactor"].as_array()) {
                    for (k, v) in f.iter().take(4).enumerate() {
                        color[k] = v.as_f64().unwrap_or(color[k]);
                    }
                }
            }
            out.push(Prim { pos, idx, color });
        }
        Ok(out)
    }

    /// Bounds of mesh `m` in mesh space, from the POSITION accessors' min/max (or the data).
    pub fn mesh_bounds(&self, m: usize) -> Option<(V3, V3)> {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in self.mesh_prims(m).ok()? {
            for v in p.pos {
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k]);
                    hi[k] = hi[k].max(v[k]);
                }
            }
        }
        (lo[0] <= hi[0]).then_some((lo, hi))
    }

    /// Append float data to the binary chunk as a new bufferView + accessor; returns the accessor index.
    pub fn push_floats(&mut self, data: &[f32], kind: &str, with_bounds: bool) -> usize {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let comps = match kind {
            "SCALAR" => 1,
            "VEC3" => 3,
            _ => 4,
        };
        let offset = self.bin.len();
        for v in data {
            self.bin.extend_from_slice(&v.to_le_bytes());
        }
        let obj = self.json.as_object_mut().expect("object");
        let views = obj.entry("bufferViews").or_insert_with(|| json!([])).as_array_mut().expect("array");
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
        let accs = obj.entry("accessors").or_insert_with(|| json!([])).as_array_mut().expect("array");
        accs.push(acc);
        let n = accs.len() - 1;
        self.sync_buffer_len();
        n
    }

    fn sync_buffer_len(&mut self) {
        let len = self.bin.len().div_ceil(4) * 4;
        let obj = self.json.as_object_mut().expect("object");
        let bufs = obj.entry("buffers").or_insert_with(|| json!([])).as_array_mut().expect("array");
        if bufs.is_empty() {
            bufs.push(json!({}));
        }
        bufs[0]["byteLength"] = json!(len);
    }

}
