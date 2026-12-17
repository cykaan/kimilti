// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! What there is to see in an `.fbx` file: its meshes, how the bones hold them, the shapes a face
//! can take, colours and pictures. It goes into the `.glb` the skeleton is in already.

use super::{Node, Prop, Scene};
use crate::glb::Glb;
use crate::math::*;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

/// Something said of every corner of every face, or of every point, or of every face.
struct Layer {
    values: Vec<f64>,
    places: Vec<f64>,
    by: By,
    wide: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum By {
    Corner,
    Point,
    Face,
    All,
}

impl Layer {
    fn read(mesh: &Node, layer: &str, values: &str, places: &str, wide: usize) -> Option<Layer> {
        let n = mesh.all(layer).min_by_key(|l| l.int(0).unwrap_or(0))?;
        let word = |k: &str| n.kid(k).map_or("", |k| k.text(0));
        let by = match word("MappingInformationType") {
            "ByPolygonVertex" => By::Corner,
            "ByVertice" | "ByVertex" => By::Point,
            "ByPolygon" => By::Face,
            "AllSame" => By::All,
            _ => return None,
        };
        let direct = word("ReferenceInformationType") == "Direct";
        let list = Layer {
            values: n.list(values),
            places: if direct { Vec::new() } else { n.list(places) },
            by,
            wide,
        };
        (!list.values.is_empty()).then_some(list)
    }

    fn at(&self, corner: usize, point: usize, face: usize) -> Option<&[f64]> {
        let k = match self.by {
            By::Corner => corner,
            By::Point => point,
            By::Face => face,
            By::All => 0,
        };
        let k = match self.places.is_empty() {
            true => k,
            false => *self.places.get(k)? as usize,
        };
        self.values
            .get(k.checked_mul(self.wide)?..)?
            .get(..self.wide)
    }
}

/// One point of the model as it is drawn.
#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct Corner {
    point: u32,
    normal: [u32; 3],
    place: [u32; 2],
    colour: [u8; 4],
}

/// The corners of one material, where each is among them, and the triangles they make.
type Part = (Vec<Corner>, HashMap<Corner, u32>, Vec<u32>);

/// A face of more than three corners in triangles, by the numbers of its corners: ears cut off one
/// by one, so that one with a dent comes out right.
fn cut(corners: &[V3], out: &mut Vec<[usize; 3]>) {
    let n = corners.len();
    if n == 3 {
        out.push([0, 1, 2]);
        return;
    }
    let mut up = [0.0; 3];
    for k in 0..n {
        up = add(up, cross(corners[k], corners[(k + 1) % n]));
    }
    let side = |a: usize, b: usize, c: usize| {
        let (a, b, c) = (corners[a], corners[b], corners[c]);
        dot(cross(sub(b, a), sub(c, a)), up)
    };
    let mut left: Vec<usize> = (0..n).collect();
    while left.len() > 3 {
        let m = left.len();
        let three = |k: usize| [left[(k + m - 1) % m], left[k], left[(k + 1) % m]];
        let ear = (0..m).find(|&k| {
            let [a, b, c] = three(k);
            side(a, b, c) > 0.0
                && left.iter().all(|&p| {
                    [a, b, c].contains(&p)
                        || side(a, b, p) < 0.0
                        || side(b, c, p) < 0.0
                        || side(c, a, p) < 0.0
                })
        });
        // One so thin that no ear is found is cut anyhow.
        let k = ear.unwrap_or(1);
        out.push(three(k));
        left.remove(k);
    }
    out.push([left[0], left[1], left[2]]);
}

/// How far each point of a mesh goes for one shape.
struct Shape {
    name: String,
    weight: f64,
    moves: HashMap<usize, (V3, V3)>,
}

/// Which bones hold each point, and how the skin was put on them.
struct Skin {
    joints: Vec<(usize, M4)>,
    /// From the mesh to the scene as they were then.
    mesh: M4,
    holds: Vec<Vec<(u16, f64)>>,
}

impl Scene<'_> {
    /// Puts everything there is to see into `glb`, whose nodes are the models in their order.
    /// `files` are pictures kept beside the file. Returns what could not be had.
    pub(super) fn dress(
        &self,
        glb: &mut Glb,
        files: &[(String, Vec<u8>)],
    ) -> Result<Vec<String>, String> {
        let mut paints = Paints {
            scene: self,
            files,
            made: HashMap::new(),
            pictures: HashMap::new(),
            missing: Vec::new(),
        };
        let mut any = false;
        for i in 0..self.models.len() {
            let Some(mesh) = self.worn(i) else { continue };
            any |= self.mesh(glb, i, mesh, &mut paints)?;
        }
        if !any {
            return Err("this .fbx has only a skeleton in it, nothing to see; play it on a model instead: oyna \"dans.fbx\"".into());
        }
        paints.missing.sort();
        paints.missing.dedup();
        Ok(paints.missing)
    }

    /// The bones that hold a mesh.
    fn skin(&self, mesh: &Node, points: usize) -> Option<Skin> {
        let parts = &self.parts;
        let mut below = self.below(mesh.id()).iter();
        let skin = below.find(|d| parts.get(&d.0).is_some_and(|d| d.text(2) == "Skin"))?;
        let mut joints = Vec::new();
        let mut whole = None;
        let mut holds: Vec<Vec<(u16, f64)>> = vec![Vec::new(); points];
        for (c, _) in self.below(skin.0) {
            let Some(c) = parts.get(c) else { continue };
            let bone = self.below(c.id()).iter().find_map(|b| self.index.get(&b.0));
            let matrix = |k: &str| <M4>::try_from(c.list(k)).ok();
            let (Some(&bone), Some(link)) = (bone, matrix("TransformLink")) else {
                continue;
            };
            m_inverse(&link)?;
            if whole.is_none() {
                whole = matrix("Transform").map(|t| m_mul(&link, &t));
            }
            let (which, weights) = (c.list("Indexes"), c.list("Weights"));
            if which.is_empty() || joints.len() >= usize::from(u16::MAX) {
                continue;
            }
            let j = joints.len() as u16;
            joints.push((bone, link));
            for (p, w) in which.iter().zip(&weights).filter(|w| *w.1 > 0.0) {
                if let Some(h) = holds.get_mut(*p as usize) {
                    h.push((j, *w));
                }
            }
        }
        for h in &mut holds {
            h.sort_by(|a, b| b.1.total_cmp(&a.1));
            h.truncate(4);
            let sum: f64 = h.iter().map(|w| w.1).sum();
            match sum > 0.0 {
                true => h.iter_mut().for_each(|w| w.1 /= sum),
                // One that nothing holds goes with the first.
                false => *h = vec![(0, 1.0)],
            }
        }
        (!joints.is_empty()).then_some(Skin {
            joints,
            mesh: whole.unwrap_or(M_ID),
            holds,
        })
    }

    /// The mesh of a model.
    pub(super) fn worn(&self, model: usize) -> Option<&Node> {
        let mine = self.below(self.models[model].id()).iter();
        let mesh = mine.filter_map(|m| self.lumps.get(&m.0)).next()?;
        (mesh.text(2) == "Mesh").then_some(*mesh)
    }

    /// What moves a mesh to each shape it can take, with the shape.
    pub(super) fn channels(&self, mesh: &Node) -> Vec<(&Node, &Node)> {
        let all = self.below(mesh.id()).iter().flat_map(|d| self.below(d.0));
        all.filter_map(|(c, _)| {
            let c = self
                .parts
                .get(c)
                .filter(|c| c.text(2) == "BlendShapeChannel")?;
            // Of several on the way, the last is the whole of it.
            let mut all = self
                .below(c.id())
                .iter()
                .filter_map(|l| self.lumps.get(&l.0));
            Some((*c, *all.next_back()?))
        })
        .collect()
    }

    /// The shapes a mesh can take.
    fn shapes(&self, mesh: &Node) -> Vec<Shape> {
        let mut out = Vec::new();
        for (c, lump) in self.channels(mesh) {
            let (which, places) = (lump.list("Indexes"), lump.list("Vertices"));
            let normals = lump.list("Normals");
            let three = |v: &[f64], k: usize| match v.get(3 * k..3 * k + 3) {
                Some(v) => [v[0], v[1], v[2]],
                None => [0.0; 3],
            };
            let moves = which.iter().enumerate();
            let moves = moves.map(|(k, p)| (*p as usize, (three(&places, k), three(&normals, k))));
            out.push(Shape {
                name: c
                    .called()
                    .rsplit('.')
                    .next()
                    .unwrap_or_default()
                    .to_string(),
                weight: c
                    .number("DeformPercent")
                    .or(c.kid("DeformPercent").and_then(|d| d.props.first()?.num()))
                    .unwrap_or(0.0)
                    / 100.0,
                moves: moves.collect(),
            });
        }
        out
    }

    fn mesh(
        &self,
        glb: &mut Glb,
        node: usize,
        mesh: &Node,
        paints: &mut Paints,
    ) -> Result<bool, String> {
        let model = self.models[node];
        let points = mesh.list("Vertices");
        let points = points.as_chunks::<3>().0;
        let order = mesh.list("PolygonVertexIndex");
        let v = |k: &str, d: f64| model.vector(k).unwrap_or([d; 3]);
        let own = m_mul(
            &m_trs(
                v("GeometricTranslation", 0.0),
                super::euler(v("GeometricRotation", 0.0), 0),
                [1.0; 3],
            ),
            &m_trs([0.0; 3], QI, v("GeometricScaling", 1.0)),
        );
        let skin = self.skin(mesh, points.len());
        // A mesh on bones is kept where it was when they were put in; the bones do the rest.
        let place = match &skin {
            Some(s) => m_mul(&self.scene_turn(), &m_mul(&s.mesh, &own)),
            None => own,
        };
        let Some(inverse) = m_inverse(&place) else {
            return Ok(false);
        };
        let size = self.size;
        let at = |p: V3| scale(m_point(&place, p), size);
        let way = |n: V3| {
            // What is stretched one way leans its normals the other.
            let v: V3 = std::array::from_fn(|c| {
                inverse[4 * c] * n[0] + inverse[4 * c + 1] * n[1] + inverse[4 * c + 2] * n[2]
            });
            norm(v)
        };
        let mirrored = {
            let [x, y, z] = [0, 1, 2].map(|k| [place[4 * k], place[4 * k + 1], place[4 * k + 2]]);
            dot(cross(x, y), z) < 0.0
        };
        let normals = Layer::read(mesh, "LayerElementNormal", "Normals", "NormalsIndex", 3);
        let places = Layer::read(mesh, "LayerElementUV", "UV", "UVIndex", 2);
        let colours = Layer::read(mesh, "LayerElementColor", "Colors", "ColorIndex", 4);
        let which = Layer {
            values: mesh
                .kid("LayerElementMaterial")
                .map(|l| l.list("Materials"))
                .unwrap_or_default(),
            places: Vec::new(),
            by: match mesh
                .kid("LayerElementMaterial")
                .and_then(|l| l.kid("MappingInformationType"))
            {
                Some(m) if m.text(0) == "ByPolygon" => By::Face,
                _ => By::All,
            },
            wide: 1,
        };
        let full = |v: Option<&[f64]>| v.is_some_and(|v| v.iter().all(|v| v.is_finite()));

        // Triangles by material, each corner once for all that is said of it.
        let mut parts: BTreeMap<usize, Part> = BTreeMap::new();
        let mut first = 0;
        let mut face = 0;
        let mut three = Vec::new();
        for k in 0..order.len() {
            if order[k] >= 0.0 {
                continue;
            }
            let corners: Vec<(usize, usize)> = (first..=k)
                .map(|c| {
                    let p = order[c];
                    (c, if p < 0.0 { -p - 1.0 } else { p } as usize)
                })
                .collect();
            (first, face) = (k + 1, face + 1);
            if corners.len() < 3 || corners.iter().any(|c| c.1 >= points.len()) {
                continue;
            }
            let material = which.at(0, 0, face - 1).map_or(0.0, |m| m[0]).max(0.0) as usize;
            three.clear();
            let places_: Vec<V3> = corners.iter().map(|c| points[c.1]).collect();
            cut(&places_, &mut three);
            let part = parts.entry(material).or_default();
            for t in &three {
                let t = if mirrored { [t[0], t[2], t[1]] } else { *t };
                for c in t {
                    let (c, p) = corners[c];
                    let normal = normals.as_ref().and_then(|n| n.at(c, p, face - 1));
                    let normal = normal.filter(|n| full(Some(n))).unwrap_or(&[0.0, 1.0, 0.0]);
                    let normal = way([normal[0], normal[1], normal[2]]);
                    let place = places.as_ref().and_then(|n| n.at(c, p, face - 1));
                    let place = place.filter(|n| full(Some(n))).unwrap_or(&[0.0, 0.0]);
                    let colour = colours.as_ref().and_then(|n| n.at(c, p, face - 1));
                    let colour = colour.unwrap_or(&[1.0; 4]);
                    let corner = Corner {
                        point: p as u32,
                        normal: normal.map(|v| (v as f32 + 0.0).to_bits()),
                        place: [place[0], 1.0 - place[1]].map(|v| (v as f32 + 0.0).to_bits()),
                        colour: std::array::from_fn(|k| {
                            (colour[k].clamp(0.0, 1.0) * 255.0).round() as u8
                        }),
                    };
                    let next = part.0.len() as u32;
                    let i = *part.1.entry(corner).or_insert(next);
                    if i == next {
                        part.0.push(corner);
                    }
                    part.2.push(i);
                }
            }
        }
        if parts.is_empty() {
            return Ok(false);
        }
        let shapes = self.shapes(mesh);
        let materials: Vec<i64> = {
            let all: HashMap<i64, &Node> = self.by_id("Material");
            let mine = self.below(model.id()).iter().map(|m| m.0);
            mine.filter(|m| all.contains_key(m)).collect()
        };
        let mut prims = Vec::new();
        for (material, (corners, _, idx)) in parts {
            let n = corners.len();
            let wide = |f: &dyn Fn(&Corner) -> V3| -> Vec<f32> {
                corners
                    .iter()
                    .flat_map(|c| f(c).map(|v| v as f32))
                    .collect()
            };
            let mut attributes = json!({});
            let placed = wide(&|c| at(points[c.point as usize]));
            attributes["POSITION"] = json!(glb.push_points(&placed, "VEC3"));
            if normals.is_some() {
                let all = wide(&|c| c.normal.map(|v| f64::from(f32::from_bits(v))));
                attributes["NORMAL"] = json!(glb.push_points(&all, "VEC3"));
            }
            if places.is_some() {
                let all = corners.iter().flat_map(|c| c.place.map(f32::from_bits));
                let all: Vec<f32> = all.collect();
                attributes["TEXCOORD_0"] = json!(glb.push_points(&all, "VEC2"));
            }
            if colours.is_some() {
                let all: Vec<u8> = corners.iter().flat_map(|c| c.colour).collect();
                let i = glb.push_raw(&all, n, 5121, "VEC4", None);
                glb.json["accessors"][i]["normalized"] = json!(true);
                attributes["COLOR_0"] = json!(i);
            }
            if let Some(s) = &skin {
                let (mut joints, mut weights) = (Vec::new(), Vec::new());
                for c in &corners {
                    let h = &s.holds[c.point as usize];
                    for k in 0..4 {
                        let (j, w) = h.get(k).copied().unwrap_or((0, 0.0));
                        joints.extend_from_slice(&j.to_le_bytes());
                        weights.push(w as f32);
                    }
                }
                attributes["JOINTS_0"] = json!(glb.push_raw(&joints, n, 5123, "VEC4", None));
                attributes["WEIGHTS_0"] = json!(glb.push_points(&weights, "VEC4"));
            }
            let indices = match n < usize::from(u16::MAX) {
                true => {
                    let all: Vec<u8> = idx.iter().flat_map(|i| (*i as u16).to_le_bytes()).collect();
                    glb.push_indices(&all, idx.len(), 5123)
                }
                false => {
                    let all: Vec<u8> = idx.iter().flat_map(|i| i.to_le_bytes()).collect();
                    glb.push_indices(&all, idx.len(), 5125)
                }
            };
            let mut prim = json!({"attributes": attributes, "indices": indices});
            if let Some(m) = materials.get(material).or(materials.first()) {
                prim["material"] = json!(paints.material(glb, *m));
            }
            if !shapes.is_empty() {
                let targets: Vec<Value> = shapes
                    .iter()
                    .map(|s| {
                        let mut t = json!({});
                        let moved = |of: &dyn Fn(&(V3, V3)) -> V3| -> Vec<(u32, [f32; 3])> {
                            let all = corners.iter().enumerate();
                            let all = all.filter_map(|(k, c)| {
                                let v = of(s.moves.get(&(c.point as usize))?);
                                let v = v.map(|v| v as f32);
                                (v != [0.0; 3]).then_some((k as u32, v))
                            });
                            all.collect()
                        };
                        let went = moved(&|m| scale(m_dir(&place, m.0), size));
                        t["POSITION"] = json!(glb.push_sparse(&went, n));
                        if normals.is_some() {
                            let turned = moved(&|m| {
                                if len(m.1) > 1e-6 {
                                    m_dir(&place, m.1)
                                } else {
                                    m.1
                                }
                            });
                            t["NORMAL"] = json!(glb.push_sparse(&turned, n));
                        }
                        t
                    })
                    .collect();
                prim["targets"] = json!(targets);
            }
            prims.push(prim);
        }
        let mut made = json!({"name": model.called(), "primitives": prims});
        if !shapes.is_empty() {
            made["weights"] = json!(shapes.iter().map(|s| s.weight).collect::<Vec<_>>());
            made["extras"] =
                json!({"targetNames": shapes.iter().map(|s| &s.name).collect::<Vec<_>>()});
        }
        let k = glb.add_to("meshes", made);
        glb.json["nodes"][node]["mesh"] = json!(k);
        if let Some(s) = skin {
            let back = s.joints.iter().flat_map(|(_, link)| {
                let there = self.converted(&m_mul(&self.scene_turn(), link));
                m_inverse(&there).unwrap_or(M_ID).map(|v| v as f32)
            });
            let mut back: Vec<f32> = back.collect();
            // Exactly what the last row of such a matrix is.
            for m in back.as_chunks_mut::<16>().0 {
                (m[3], m[7], m[11], m[15]) = (0.0, 0.0, 0.0, 1.0);
            }
            let back = glb.push_floats(&back, "MAT4", false);
            let joints: Vec<usize> = s.joints.iter().map(|j| j.0).collect();
            let k = glb.add_to(
                "skins",
                json!({"joints": joints, "inverseBindMatrices": back}),
            );
            glb.json["nodes"][node]["skin"] = json!(k);
        }
        Ok(true)
    }
}

// ---- Colours and pictures.

struct Paints<'a> {
    scene: &'a Scene<'a>,
    files: &'a [(String, Vec<u8>)],
    made: HashMap<i64, usize>,
    /// Textures by what they are of.
    pictures: HashMap<i64, Option<usize>>,
    missing: Vec<String>,
}

/// The last part of a path written on any system.
pub(super) fn last(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

impl Paints<'_> {
    fn material(&mut self, glb: &mut Glb, id: i64) -> usize {
        if let Some(&k) = self.made.get(&id) {
            return k;
        }
        let all: HashMap<i64, &Node> = self.scene.by_id("Material");
        let m = all[&id];
        let on: Vec<(i64, String)> = {
            let on = self.scene.below(id).iter();
            on.map(|(t, what)| (*t, what.to_string())).collect()
        };
        let picture = |me: &mut Self, glb: &mut Glb, names: &[&str]| -> Option<(i64, usize)> {
            let t = on.iter().find(|t| names.contains(&t.1.as_str()))?.0;
            Some((t, me.picture(glb, t)?))
        };
        let base = picture(self, glb, &["DiffuseColor", "Diffuse", "Maya|baseColor"]);
        let normal = picture(self, glb, &["NormalMap", "Maya|normalCamera"]);
        // A bump is a picture of heights, unless it is called something else.
        let bump = on.iter().find(|t| t.1 == "Bump").map(|t| t.0);
        let bump = bump.filter(|t| {
            normal.is_none() && {
                let name = self
                    .scene
                    .picture_name(*t)
                    .unwrap_or_default()
                    .to_lowercase();
                name.contains("normal") || name.contains("nrm") || name.contains("_n.")
            }
        });
        let normal = normal.or_else(|| bump.and_then(|t| Some((t, self.picture(glb, t)?))));
        let glow = picture(self, glb, &["EmissiveColor", "Emissive"]);
        let clear = on.iter().find(|t| {
            matches!(
                t.1.as_str(),
                "TransparentColor" | "TransparencyFactor" | "Opacity"
            )
        });

        let linear = |v: f64| v.clamp(0.0, 1.0).powf(2.2);
        let number = |k: &str| m.number(k);
        let colour = m
            .vector("DiffuseColor")
            .or(m.vector("Diffuse"))
            .unwrap_or([0.8; 3]);
        let colour = if base.is_some() {
            [1.0; 3]
        } else {
            colour.map(linear)
        };
        let alpha = number("Opacity").unwrap_or_else(|| {
            let through = m.vector("TransparentColor").unwrap_or([0.0; 3]);
            let through = (through[0] + through[1] + through[2]) / 3.0;
            1.0 - through * number("TransparencyFactor").unwrap_or(0.0)
        });
        // A clearness told by a picture is in the picture.
        let alpha = if clear.is_some() {
            1.0
        } else {
            alpha.clamp(0.0, 1.0)
        };
        let shine = number("ShininessExponent")
            .or(number("Shininess"))
            .unwrap_or(20.0);
        let rough = (1.0 - shine.max(0.0).sqrt() / 10.0).clamp(0.2, 1.0);
        let mut pbr = json!({
            "baseColorFactor": [colour[0], colour[1], colour[2], alpha],
            "metallicFactor": 0.0, "roughnessFactor": rough,
        });
        if let Some((_, t)) = base {
            pbr["baseColorTexture"] = json!({"index": t});
        }
        let mut out = json!({
            "name": m.called(), "pbrMetallicRoughness": pbr, "doubleSided": true,
        });
        if let Some((_, t)) = normal {
            out["normalTexture"] = json!({"index": t});
        }
        let light = m.vector("EmissiveColor").unwrap_or([0.0; 3]);
        let light = scale(
            light.map(linear),
            number("EmissiveFactor").unwrap_or(1.0).clamp(0.0, 1.0),
        );
        if let Some((_, t)) = glow {
            out["emissiveTexture"] = json!({"index": t});
            out["emissiveFactor"] = json!([1.0, 1.0, 1.0]);
        } else if light.iter().any(|v| *v > 0.0) {
            out["emissiveFactor"] = json!(light);
        }
        if clear.is_some() && base.is_some() {
            // Hair and lashes: cut out, so that what is behind is drawn in any order.
            out["alphaMode"] = json!("MASK");
        } else if alpha < 0.999 {
            out["alphaMode"] = json!("BLEND");
        }
        let k = glb.add_to("materials", out);
        self.made.insert(id, k);
        k
    }

    /// The texture `id`, if its picture can be had.
    fn picture(&mut self, glb: &mut Glb, id: i64) -> Option<usize> {
        if let Some(k) = self.pictures.get(&id) {
            return *k;
        }
        let k = self.paint(glb, id);
        self.pictures.insert(id, k);
        k
    }

    fn paint(&mut self, glb: &mut Glb, id: i64) -> Option<usize> {
        let name = self.scene.picture_name(id)?;
        let held = self.scene.held(id).or_else(|| {
            let same = |f: &&(String, Vec<u8>)| last(&f.0).eq_ignore_ascii_case(last(&name));
            Some(self.files.iter().find(same)?.1.clone())
        });
        let Some(bytes) = held else {
            self.missing
                .push(format!("{} (not found beside the file)", last(&name)));
            return None;
        };
        let (kind, bytes) = match bytes.as_slice() {
            [0x89, b'P', b'N', b'G', ..] => ("image/png", bytes),
            [0xFF, 0xD8, ..] => ("image/jpeg", bytes),
            _ => match crate::image::tga(&bytes) {
                Some(png) => ("image/png", png),
                None => {
                    self.missing
                        .push(format!("{} (not a PNG, JPEG or TGA)", last(&name)));
                    return None;
                }
            },
        };
        let view = glb.push_view(&bytes);
        let title = last(&name).rsplit_once('.').map_or(last(&name), |n| n.0);
        let image = glb.add_to(
            "images",
            json!({"name": title, "mimeType": kind, "bufferView": view}),
        );
        if glb.json["samplers"].is_null() {
            let usual =
                json!({"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497});
            glb.json["samplers"] = json!([usual]);
        }
        Some(glb.add_to("textures", json!({"source": image, "sampler": 0})))
    }
}

impl Scene<'_> {
    /// What the picture of a texture is called, with its path.
    fn picture_name(&self, texture: i64) -> Option<String> {
        let all: HashMap<i64, &Node> = self.by_id("Texture");
        let t = all.get(&texture)?;
        let name = |k: &str| t.kid(k).map(|k| k.text(0)).filter(|s| !s.is_empty());
        name("RelativeFilename")
            .or(name("FileName"))
            .map(str::to_string)
    }

    /// The picture itself, if it is inside the file.
    fn held(&self, texture: i64) -> Option<Vec<u8>> {
        let videos: HashMap<i64, &Node> = self.by_id("Video");
        let mine = self.below(texture).iter().filter_map(|v| videos.get(&v.0));
        let inside = |v: &Node| -> Option<Vec<u8>> {
            let c = v.kid("Content")?;
            let mut all = Vec::new();
            for p in &c.props {
                match p {
                    Prop::Raw(b) => all.extend_from_slice(b),
                    Prop::Text(s) => all.extend(letters(s)),
                    _ => {}
                }
            }
            (all.len() > 8).then_some(all)
        };
        // Some keep it once, for all that use a file of that name.
        let mut held = mine.filter_map(|v| inside(v));
        held.next().or_else(|| {
            let name = self.picture_name(texture)?;
            let of = |v: &&Node| {
                let file = v.kid("RelativeFilename").or(v.kid("Filename"));
                file.is_some_and(|f| last(f.text(0)) == last(&name))
            };
            self.objects.all("Video").filter(of).find_map(inside)
        })
    }

    /// The pictures that are not inside the file, by the paths it gives.
    pub(super) fn outside(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in self.objects.all("Texture").map(Node::id) {
            if let Some(n) = self.picture_name(t).filter(|_| self.held(t).is_none()) {
                out.push(n);
            }
        }
        out.sort();
        out.dedup();
        out
    }
}

/// Bytes written as letters (base 64).
fn letters(s: &str) -> Vec<u8> {
    let (mut out, mut held, mut bits) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        held = held << 6 | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
            held &= (1 << bits) - 1;
        }
    }
    out
}
