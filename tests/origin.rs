// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Where a part has its origin is up to whoever made the model: at its middle, at a corner, at the
//! middle of the whole scene. The same motion comes out whichever it is.

use kimilti::image::{Image, Wrap};
use kimilti::{animate, glb::Glb, Options};
use serde_json::{json, Value};

/// Moves a node in its parent.
fn shift(node: &mut Value, by: [f64; 3]) {
    let add = |list: &mut Value, from: usize| {
        for k in 0..3 {
            list[from + k] = json!(list[from + k].as_f64().unwrap() + by[k]);
        }
    };
    if node["matrix"].is_array() {
        return add(&mut node["matrix"], 12);
    }
    if node["translation"].is_null() {
        node["translation"] = json!([0.0, 0.0, 0.0]);
    }
    add(&mut node["translation"], 0);
}

/// The scene with the origin of every part somewhere else, and each part (and what is attached to it)
/// where it was.
fn moved(scene: &[u8]) -> Vec<u8> {
    let mut glb = Glb::parse(scene).unwrap();
    glb.json.as_object_mut().unwrap().remove("animations");
    let float = |b: &[u8], at: usize| f32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let nodes = glb.json["nodes"].as_array().unwrap().clone();
    for (i, n) in nodes.iter().enumerate() {
        let turned = n["rotation"].is_array() || n["matrix"].is_array() || n["scale"].is_array();
        if n["mesh"].is_null() || n["skin"].is_u64() || turned {
            continue;
        }
        let by = [1, 2, 3].map(|k| ((i * 7 + k * 5) % 11) as f32 * 0.5 - 2.5);
        let mut mesh = glb.json["meshes"][n["mesh"].as_u64().unwrap() as usize].clone();
        for p in mesh["primitives"].as_array_mut().unwrap() {
            let old = p["attributes"]["POSITION"].as_u64().unwrap() as usize;
            let mut a = glb.json["accessors"][old].clone();
            let view = glb.json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize].clone();
            let from =
                view["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0);
            let step = view["byteStride"].as_u64().unwrap_or(12) as usize;
            let count = a["count"].as_u64().unwrap() as usize;
            let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
            let at = glb.bin.len().next_multiple_of(4);
            glb.bin.resize(at, 0);
            for v in 0..count {
                for k in 0..3 {
                    let x = float(&glb.bin, from as usize + v * step + 4 * k) - by[k];
                    (low[k], high[k]) = (low[k].min(x), high[k].max(x));
                    glb.bin.extend(x.to_le_bytes());
                }
            }
            let views = glb.json["bufferViews"].as_array_mut().unwrap();
            views.push(json!({"buffer": 0, "byteOffset": at, "byteLength": count * 12}));
            a["bufferView"] = json!(views.len() - 1);
            a["byteOffset"] = json!(0);
            (a["min"], a["max"]) = (json!(low), json!(high));
            let all = glb.json["accessors"].as_array_mut().unwrap();
            all.push(a);
            p["attributes"]["POSITION"] = json!(all.len() - 1);
        }
        let meshes = glb.json["meshes"].as_array_mut().unwrap();
        meshes.push(mesh);
        let mesh = meshes.len() - 1;
        let n = &mut glb.json["nodes"][i];
        n["mesh"] = json!(mesh);
        shift(n, by.map(f64::from));
        for c in nodes[i]["children"].as_array().into_iter().flatten() {
            let c = &mut glb.json["nodes"][c.as_u64().unwrap() as usize];
            shift(c, by.map(|x| -f64::from(x)));
        }
    }
    glb.json["buffers"][0]["byteLength"] = json!(glb.bin.len());
    glb.to_bytes()
}

/// The scene as it was before anything moved.
fn still(scene: &[u8]) -> Vec<u8> {
    let mut glb = Glb::parse(scene).unwrap();
    glb.json.as_object_mut().unwrap().remove("animations");
    glb.to_bytes()
}

#[test]
fn the_same_motion_wherever_the_origins_are() {
    let examples = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/");
    for (name, clip) in [
        ("yakala", "at_yakala"),
        ("ver", ""),
        ("araba", "arabaya_bin"),
        ("siper", "vurulur"),
    ] {
        let scene = std::fs::read(format!("{examples}{name}.glb")).unwrap();
        let script = std::fs::read_to_string(format!("{examples}{name}.kimilti")).unwrap();
        let (_, script) = kimilti::build::split_combined(&script).unwrap();
        // Struck with a rifle in its hands: they have it all the while.
        let hit = "govde: duruş tüfek tufek\ngovde: sarsıl, soldan, sert, 0.3..0.9";
        let script = match name {
            "siper" => format!("{script}\nklip vurulur\n{hit}"),
            _ => script,
        };
        let picture = |scene: &[u8]| {
            let what = Options {
                frames: 8,
                cell: 160,
                clip: Some(clip.to_string()).filter(|c| !c.is_empty()),
                ..Options::default()
            };
            let made = animate(scene, &script, &what).unwrap_or_else(|e| panic!("{name}: {e}"));
            let shown = Image::read(&made.preview.unwrap()).unwrap();
            (shown, made.report.warnings)
        };
        let ((a, said), (b, says)) = (picture(&still(&scene)), picture(&moved(&scene)));
        assert_eq!(said.len(), says.len(), "{name}: {says:?}");
        let places = (0..320 * 320).map(|i| [(i % 320) as f32 + 0.5, (i / 320) as f32 + 0.5]);
        let seen = |i: &Image, [u, v]: [f32; 2]| i.at(u / 320.0, v / 320.0, 0.0, [Wrap::Clamp; 2]);
        let apart = places
            .filter(|&p| {
                let (a, b) = (seen(&a, p), seen(&b, p));
                (0..3).any(|k| (a[k] - b[k]).abs() > 0.2)
            })
            .count();
        assert!(
            apart < 40,
            "{name}: {apart} places in the picture are not the same"
        );
    }
}
