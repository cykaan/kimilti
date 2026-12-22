// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Broken .glb files are answered with an error, never with a crash.

use kimilti::{animate, glb::Glb, Options};
use serde_json::{json, Value};

const SCENE: &[u8] = include_bytes!("../examples/pas.glb");

/// The scene with its JSON changed.
fn with(change: impl Fn(&mut Value)) -> Vec<u8> {
    let mut glb = Glb::parse(SCENE).unwrap();
    change(&mut glb.json);
    glb.to_bytes()
}

fn run(file: &[u8]) -> Result<(), String> {
    let what = Options {
        gif: None,
        ..Options::default()
    };
    animate(file, "klip a\ntop: git (1,0,0), 0..1", &what).map(|_| ())
}

#[test]
fn what_is_not_a_list_or_points_to_nothing_is_told() {
    type Change = fn(&mut Value);
    let broken: [(&str, Change); 9] = [
        ("nodes", |j| j["nodes"] = json!({})),
        ("a node", |j| j["nodes"][0] = json!(1)),
        ("accessors", |j| j["accessors"] = json!("x")),
        ("animations", |j| j["animations"] = json!(7)),
        ("buffers", |j| j["buffers"] = json!(true)),
        ("a node's mesh", |j| j["nodes"][0]["mesh"] = json!(99999)),
        ("children", |j| j["nodes"][0]["children"] = json!(3)),
        ("primitives", |j| j["meshes"][0]["primitives"] = json!(1)),
        ("a place", |j| {
            j["nodes"][0].as_object_mut().unwrap().remove("matrix");
            j["nodes"][0]["translation"] = json!([1e300, 0, 0]);
        }),
    ];
    assert!(run(SCENE).is_ok());
    for (what, change) in broken {
        assert!(run(&with(change)).is_err(), "{what}");
    }
}

#[test]
fn counts_and_offsets_past_the_end_are_told() {
    for (key, field) in [
        ("accessors", "count"),
        ("accessors", "byteOffset"),
        ("bufferViews", "byteOffset"),
        ("bufferViews", "byteStride"),
    ] {
        for v in [u64::MAX, u64::from(u32::MAX), 1 << 40] {
            let file = with(|j| {
                for a in j[key].as_array_mut().unwrap() {
                    a[field] = json!(v);
                }
            });
            // Reading any mesh of it says so; nothing overflows.
            let glb = Glb::parse(&file).unwrap();
            assert!(glb.mesh_prims(0).is_err(), "{key} {field} {v}");
        }
    }
}

#[test]
fn a_file_cut_short_anywhere_is_told() {
    for n in (0..SCENE.len()).step_by(SCENE.len() / 97) {
        assert!(run(&SCENE[..n]).is_err(), "{n}");
    }
}
