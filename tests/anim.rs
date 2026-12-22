// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
use kimilti::anim::plan;
use kimilti::glb::Glb;
use kimilti::lang::{parse, Kind};
use kimilti::math::*;
use kimilti::{animate, Options};
use serde_json::{json, Value};
use std::collections::HashMap;

/// A `.glb` with one unit cube (0..1 on every axis) per named node, placed at `at` (file axes).
fn cubes(nodes: &[(&str, V3)], forma: bool) -> Vec<u8> {
    let mut g = Glb {
        json: json!({"asset": {"version": "2.0", "generator": if forma { "forma-core 0.4" } else { "test" }}}),
        bin: Vec::new(),
    };
    let mut pos = Vec::new();
    for i in 0..8 {
        pos.extend([(i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2 & 1) as f32]);
    }
    let pa = g.push_floats(&pos, "VEC3", true);
    // Triangles as float indices are not valid glTF; the tests only need a non-indexed soup.
    let tri_pos: Vec<f32> = [0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5]
        .iter()
        .flat_map(|&i: &usize| pos[i * 3..i * 3 + 3].to_vec())
        .collect();
    let ta = g.push_floats(&tri_pos, "VEC3", true);
    let _ = pa;
    g.json["meshes"] = json!([{"primitives": [{"attributes": {"POSITION": ta}}]}]);
    let ns: Vec<Value> = nodes
        .iter()
        .map(|(n, t)| json!({"name": n, "mesh": 0, "translation": t}))
        .collect();
    g.json["scenes"] = json!([{"nodes": (0..nodes.len()).collect::<Vec<_>>()}]);
    g.json["nodes"] = json!(ns);
    g.to_bytes()
}

fn local_at(glb: &[u8], script: &str, node: usize, t: f64) -> (V3, Q, V3) {
    let g = Glb::parse(glb).unwrap();
    let s = parse(script).unwrap();
    let (p, _) = plan(&g, &s, g.from_forma()).unwrap();
    p.local_at(node, t)
}

fn close(a: V3, b: V3) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6)
}

#[test]
fn turkish_and_english_scripts_mean_the_same() {
    let tr =
        parse("süre 2\nkapı: Döndür z 0 90, 0..1.5, yumuşak, menteşe=alt, tekrar=2\n").unwrap();
    let en =
        parse("duration 2\nkapı: rotate z 0 90, 0..1.5, smooth, pivot=bottom, repeat=2\n").unwrap();
    let ascii =
        parse("sure 2\nkapı: dondur z 0 90, 0s..1.5s, yumusak, mentese=alt, tekrar=2\n").unwrap();
    for s in [&en, &ascii] {
        assert_eq!(format!("{:?}", tr.motions), format!("{:?}", s.motions));
        assert_eq!(tr.duration, s.duration);
    }
}

#[test]
fn door_turns_about_its_hinge() {
    let glb = cubes(&[("kapi", [0.0; 3])], false);
    // Hinge on the cube's x=0, z=0 edge; a quarter turn about Y moves the far corner (1,0,0) to (0,0,-1).
    let (t, r, s) = local_at(&glb, "kapi: döndür y 0 90, 0..1, menteşe=(0,0,0)", 0, 1.0);
    let corner = add(t, q_rot(r, mul(s, [1.0, 0.0, 0.0])));
    assert!(close(corner, [0.0, 0.0, -1.0]), "{corner:?}");
    // With the default pivot (centre) the centre stays put.
    let (t, r, s) = local_at(&glb, "kapi: döndür y 90, 0..1", 0, 1.0);
    let centre = add(t, q_rot(r, mul(s, [0.5, 0.5, 0.5])));
    assert!(close(centre, [0.5, 0.5, 0.5]), "{centre:?}");
}

#[test]
fn forma_files_take_z_up_offsets() {
    let glb = cubes(&[("top", [2.0, 0.0, 0.0])], true);
    // Forma's +Z (up) is glTF's +Y; Forma's +Y is glTF's -Z.
    let (t, _, _) = local_at(&glb, "top: git (0, 1, 3), 0..1", 0, 1.0);
    assert!(close(t, [2.0, 3.0, -1.0]), "{t:?}");
    let glb = cubes(&[("top", [2.0, 0.0, 0.0])], false);
    let (t, _, _) = local_at(&glb, "top: git (0, 1, 3), 0..1", 0, 1.0);
    assert!(close(t, [2.0, 1.0, 3.0]), "{t:?}");
}

#[test]
fn pingpong_and_repeat_come_back() {
    let glb = cubes(&[("top", [0.0; 3])], false);
    let sc = "süre 2\ntop: git (0,1,0), 0..0.5, git-gel, tekrar";
    for (t, y) in [
        (0.0, 0.0),
        (0.5, 1.0),
        (1.0, 0.0),
        (1.25, 0.5),
        (1.5, 1.0),
        (2.0, 0.0),
    ] {
        let (p, _, _) = local_at(&glb, sc, 0, t);
        assert!((p[1] - y).abs() < 1e-9, "t={t}: {p:?}");
    }
    // Before a motion starts the node waits at the motion's start pose.
    let (p, _, _) = local_at(&glb, "top: git (0,5,0) (0,6,0), 1..2", 0, 0.2);
    assert!(close(p, [0.0, 5.0, 0.0]), "{p:?}");
}

#[test]
fn bottom_pivot_keeps_the_base_on_the_floor() {
    let glb = cubes(&[("masa", [3.0, 0.0, 0.0])], false);
    let (t, r, s) = local_at(&glb, "masa: ölçekle 1 2, 0..1, menteşe=alt", 0, 1.0);
    let base = add(t, q_rot(r, mul(s, [0.5, 0.0, 0.5])));
    let top = add(t, q_rot(r, mul(s, [0.5, 1.0, 0.5])));
    assert!(close(base, [3.5, 0.0, 0.5]), "{base:?}");
    assert!((top[1] - 2.0).abs() < 1e-9, "{top:?}");
}

#[test]
fn output_is_well_formed_and_deterministic() {
    let glb = cubes(&[("a", [0.0; 3]), ("b", [2.0, 0.0, 0.0])], false);
    let sc = "süre 1\nfps 10\na: döndür y 360, 0..1\nb: git (0,1,0), 0..0.35, aniden";
    let opts = Options {
        frames: 4,
        ..Options::default()
    };
    let one = animate(&glb, sc, &opts).unwrap();
    let two = animate(&glb, sc, &opts).unwrap();
    assert_eq!(one.glb, two.glb);
    assert_eq!(one.preview, two.preview);
    assert!(one.preview.as_ref().unwrap().starts_with(b"\x89PNG"));

    let g = Glb::parse(&one.glb).unwrap();
    let j = &g.json;
    assert_eq!(
        j["buffers"][0]["byteLength"].as_u64().unwrap() as usize,
        g.bin.len()
    );
    let anim = &j["animations"][0];
    assert_eq!(anim["name"], "kimilti");
    assert_eq!(anim["channels"].as_array().unwrap().len(), 6);
    for s in anim["samplers"].as_array().unwrap() {
        let input = &j["accessors"][s["input"].as_u64().unwrap() as usize];
        let output = &j["accessors"][s["output"].as_u64().unwrap() as usize];
        assert_eq!(input["count"], output["count"]);
        assert!(
            input["min"][0].as_f64().unwrap() >= 0.0
                && input["max"][0].as_f64().unwrap() <= 1.0 + 1e-6
        );
    }
    // Every bufferView stays inside the binary chunk.
    for v in j["bufferViews"].as_array().unwrap() {
        let end = v["byteOffset"].as_u64().unwrap_or(0) + v["byteLength"].as_u64().unwrap();
        assert!(end as usize <= g.bin.len());
    }
    // A full turn ends where it started.
    assert_eq!(one.report.fps, 10.0);
}

#[test]
fn step_ease_jumps_at_the_end() {
    let glb = cubes(&[("b", [0.0; 3])], false);
    let (p, _, _) = local_at(&glb, "b: git (0,1,0), 0..1, aniden", 0, 0.99);
    assert_eq!(p[1], 0.0);
    let (p, _, _) = local_at(&glb, "b: git (0,1,0), 0..1, aniden", 0, 1.0);
    assert_eq!(p[1], 1.0);
}

#[test]
fn helpful_errors() {
    let glb = cubes(&[("kapi", [0.0; 3]), ("masa", [0.0; 3])], false);
    let e = |s: &str| animate(&glb, s, &Options::default()).err().unwrap();
    let err = e("pencere: döndür z 90");
    assert!(
        err.contains("no node named 'pencere'") && err.contains("kapi") && err.contains("masa"),
        "{err}"
    );
    assert!(e("kapi: döndür z 90, tekrar").contains("süre"));
    assert!(e("kapi: uç (0,0,1)").contains("unknown motion"));
    assert!(e("kapi: döndür q 90").contains("not an axis"));
    assert!(e("kapi: git (0,0,1), 2..1").contains("must end after"));
    assert!(e("kapi: git (0,0,1), uçarak").contains("unknown option"));
    assert!(e("").contains("no motions"));
    assert!(animate(b"not a glb", "kapi: git (0,0,1)", &Options::default()).is_err());
}

#[test]
fn path_runs_at_constant_speed_and_closes() {
    let glb = cubes(&[("araba", [0.0; 3])], false);
    // A square loop 4 x 4: a quarter of the time covers about a quarter of the way round.
    let sc = "araba: yol (0,0,0) (4,0,0) (4,0,4) (0,0,4), 0..4, kapalı";
    let (p0, _, _) = local_at(&glb, sc, 0, 0.0);
    let (p4, _, _) = local_at(&glb, sc, 0, 4.0);
    assert!(close(p0, [0.0; 3]) && close(p4, [0.0; 3]), "{p0:?} {p4:?}");
    let pts: Vec<V3> = (0..=40)
        .map(|k| local_at(&glb, sc, 0, k as f64 * 0.1).0)
        .collect();
    let steps: Vec<f64> = pts.windows(2).map(|w| len(sub(w[1], w[0]))).collect();
    let (lo, hi) = steps
        .iter()
        .fold((f64::MAX, 0.0f64), |(a, b), &s| (a.min(s), b.max(s)));
    assert!(hi / lo < 1.15, "speed varies: {lo} .. {hi}");
    // The curve passes through the given points.
    let pass = |q: V3| pts.iter().any(|p| len(sub(*p, q)) < 0.05);
    assert!(pass([4.0, 0.0, 0.0]) && pass([4.0, 0.0, 4.0]) && pass([0.0, 0.0, 4.0]));
}

#[test]
fn path_faces_the_way_it_moves() {
    let glb = cubes(&[("kus", [0.0; 3])], false);
    // Straight along +Z (file axes): forward +X must turn to +Z, staying upright.
    let (_, r, _) = local_at(&glb, "kus: yol (0,0,0) (0,0,10), 0..1, dön", 0, 0.5);
    let f = q_rot(r, [1.0, 0.0, 0.0]);
    let up = q_rot(r, [0.0, 1.0, 0.0]);
    assert!(
        close(f, [0.0, 0.0, 1.0]) && close(up, [0.0, 1.0, 0.0]),
        "{f:?} {up:?}"
    );
    // A chosen forward axis: dön=-z means the node's -Z leads.
    let (_, r, _) = local_at(&glb, "kus: yol (0,0,0) (10,0,0), 0..1, dön=-z", 0, 0.5);
    assert!(close(q_rot(r, [0.0, 0.0, -1.0]), [1.0, 0.0, 0.0]));
    // Forma files: script axes are Z-up, so forward +X along a path in +Y faces glTF -Z.
    let glb = cubes(&[("kus", [0.0; 3])], true);
    let (_, r, _) = local_at(&glb, "kus: yol (0,0,0) (0,10,0), 0..1, dön", 0, 0.5);
    assert!(close(q_rot(r, [1.0, 0.0, 0.0]), [0.0, 0.0, -1.0]));
}

#[test]
fn path_pingpong_and_errors() {
    let glb = cubes(&[("top", [0.0; 3])], false);
    let sc = "top: yol (0,0,0) (2,0,0) (2,2,0), 0..1, git-gel";
    let (end, _, _) = local_at(&glb, sc, 0, 1.0);
    let (back, _, _) = local_at(&glb, sc, 0, 2.0);
    assert!(
        close(end, [2.0, 2.0, 0.0]) && close(back, [0.0; 3]),
        "{end:?} {back:?}"
    );
    let e = |s: &str| animate(&glb, s, &Options::default()).err().unwrap();
    assert!(e("top: yol (1,2,3)").contains("at least 2 points"));
    assert!(e("top: git (0,0,1), kapalı").contains("only applies to yol"));
    assert!(e("top: yol (0,0,0) (1,0,0), dön=q").contains("forward axis"));
}

/// Walk a GIF and LZW-decode every frame; returns (width, height, frames, delay_cs).
/// Size, frames as palette indices (the clear colour taken from the frame before), delay.
fn decode_gif(b: &[u8]) -> (usize, usize, Vec<Vec<u8>>, u16) {
    assert_eq!(&b[..6], b"GIF89a");
    let w = u16::from_le_bytes([b[6], b[7]]) as usize;
    let h = u16::from_le_bytes([b[8], b[9]]) as usize;
    let mut i = 13 + 3 * 256;
    let (mut frames, mut delay): (Vec<Vec<u8>>, _) = (Vec::new(), 0);
    let mut clear = None;
    loop {
        match b[i] {
            0x21 => {
                if b[i + 1] == 0xF9 {
                    delay = u16::from_le_bytes([b[i + 4], b[i + 5]]);
                    clear = (b[i + 3] & 1 == 1).then_some(b[i + 6]);
                }
                i += 2;
                while b[i] != 0 {
                    i += b[i] as usize + 1;
                }
                i += 1;
            }
            0x2C => {
                i += 10;
                let min = b[i] as u32;
                i += 1;
                let mut data = Vec::new();
                while b[i] != 0 {
                    data.extend_from_slice(&b[i + 1..i + 1 + b[i] as usize]);
                    i += b[i] as usize + 1;
                }
                i += 1;
                let mut now = lzw_decode(&data, min, w * h);
                for (k, v) in now.iter_mut().enumerate().filter(|v| Some(*v.1) == clear) {
                    *v = frames.last().expect("nothing is clear in the first")[k];
                }
                frames.push(now);
            }
            0x3B => break,
            x => panic!("unexpected GIF block {x:#x}"),
        }
    }
    (w, h, frames, delay)
}

fn lzw_decode(data: &[u8], min: u32, n: usize) -> Vec<u8> {
    let clear = 1u32 << min;
    let end = clear + 1;
    let mut dict: Vec<Vec<u8>> = (0..clear).map(|c| vec![c as u8]).collect();
    dict.push(vec![]);
    dict.push(vec![]);
    let (mut width, mut pos) = (min + 1, 0usize);
    let read = |pos: &mut usize, width: u32| -> u32 {
        let mut v = 0;
        for k in 0..width {
            let bit = (data[(*pos + k as usize) / 8] >> ((*pos + k as usize) % 8)) & 1;
            v |= (bit as u32) << k;
        }
        *pos += width as usize;
        v
    };
    let mut out = Vec::new();
    let mut prev: Option<Vec<u8>> = None;
    loop {
        let code = read(&mut pos, width);
        if code == clear {
            dict.truncate(end as usize + 1);
            width = min + 1;
            prev = None;
            continue;
        }
        if code == end {
            break;
        }
        let entry = if (code as usize) < dict.len() {
            dict[code as usize].clone()
        } else {
            let p = prev.clone().expect("code before data");
            let mut e = p.clone();
            e.push(p[0]);
            e
        };
        out.extend_from_slice(&entry);
        if let Some(p) = prev {
            let mut e = p;
            e.push(entry[0]);
            dict.push(e);
            if dict.len() == (1 << width) && width < 12 {
                width += 1;
            }
        }
        prev = Some(entry);
    }
    assert_eq!(out.len(), n, "decoded pixel count");
    out
}

#[test]
fn animated_gif_decodes_and_moves() {
    let glb = cubes(&[("top", [0.0; 3]), ("zemin", [3.0, -1.0, 0.0])], false);
    let opts = Options {
        frames: 0,
        gif: Some((10.0, 96)),
        ..Options::default()
    };
    let out = animate(
        &glb,
        "süre 2\ntop: yol (0,0,0) (2,1,0) (4,0,0), 0..2, dön",
        &opts,
    )
    .unwrap();
    let (w, h, frames, delay) = decode_gif(out.gif.as_ref().unwrap());
    assert_eq!((w, h, delay), (96, 96, 10));
    assert_eq!(frames.len(), 20, "2 s at 10 fps");
    assert_ne!(
        frames[0], frames[10],
        "the picture should change as the node moves"
    );
    assert!(out.preview.is_none());
}

/// The colour in the middle of the first frame of a GIF.
fn middle(gif: &[u8]) -> [u8; 3] {
    let (w, h, frames, _) = decode_gif(gif);
    let i = 13 + 3 * frames[0][h / 2 * w + w / 2] as usize;
    [gif[i], gif[i + 1], gif[i + 2]]
}

#[test]
fn previews_show_the_colours_a_model_wears() {
    let opts = Options {
        frames: 0,
        gif: Some((5.0, 96)),
        ..Options::default()
    };
    // One square facing the viewer, wearing a picture of one pixel.
    let worn = |picture: &[u8], uv: bool, material: Value| {
        let mut g = Glb::parse(&cubes(&[("kare", [0.0; 3])], false)).unwrap();
        // Right and up as the preview sees them, so the square fills its middle.
        let (r, u) = ([0.5, 0.0, -0.5], [-0.2, 0.9, -0.2]);
        let at = |a: f64, b: f64| (0..3).map(move |k| (a * r[k] + b * u[k]) as f32);
        let corners = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
        ];
        let pos: Vec<f32> = corners.iter().flat_map(|&(a, b)| at(a, b)).collect();
        let pa = g.push_floats(&pos, "VEC3", true);
        let ua = g.push_floats(&[0.5; 12], "VEC2", false);
        while !g.bin.len().is_multiple_of(4) {
            g.bin.push(0);
        }
        let from = g.bin.len();
        g.bin.extend_from_slice(picture);
        let views = g.json["bufferViews"].as_array_mut().unwrap();
        views.push(json!({"buffer": 0, "byteOffset": from, "byteLength": picture.len()}));
        let view = views.len() - 1;
        g.json["images"] = json!([{"bufferView": view, "mimeType": "image/png"}]);
        g.json["textures"] = json!([{"source": 0}]);
        g.json["materials"] = json!([material]);
        let mut at = json!({"POSITION": pa});
        if uv {
            at["TEXCOORD_0"] = json!(ua);
        }
        g.json["meshes"] = json!([{"primitives": [{"attributes": at, "material": 0}]}]);
        animate(&g.to_bytes(), "süre 1\nkare: git (0,0,0.01)", &opts).unwrap()
    };
    let skin = kimilti::render::png(1, 1, &[200, 140, 100]);
    let textured = json!({"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}});
    let out = worn(&skin, true, textured.clone());
    let c = middle(out.gif.as_ref().unwrap());
    // Lighter or darker by the light on it, but the same colour.
    let part = |k: usize| c[k] as f64 / c[0] as f64;
    assert!(
        (part(1) - 0.70).abs() < 0.03 && (part(2) - 0.50).abs() < 0.03,
        "{c:?}"
    );
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
    // A picture that cannot be read leaves the plain colour, and the report says so.
    let out = worn(b"RIFF\0\0\0\0WEBPVP8 ", true, textured);
    let c = middle(out.gif.as_ref().unwrap());
    assert!(c[0].abs_diff(c[1]) < 4 && c[0].abs_diff(c[2]) < 4, "{c:?}");
    let told = out.report.warnings.join("\n");
    assert!(told.contains("WebP") && told.contains("preview"), "{told}");
    // Clear by its alpha: what is behind shows.
    let glass = json!({"alphaMode": "BLEND",
        "pbrMetallicRoughness": {"baseColorFactor": [1.0, 0.0, 0.0, 0.3]}});
    let c = middle(worn(&skin, false, glass).gif.as_ref().unwrap());
    assert!(c[0] > c[1] + 20 && c[1] > 120, "{c:?}");
}

#[test]
fn look_keeps_facing_a_point_or_a_moving_node() {
    let glb = cubes(&[("kafa", [0.0; 3]), ("top", [5.0, 0.0, 0.0])], false);
    // Front +X turns to the point straight up the Z axis.
    let (_, r, _) = local_at(&glb, "kafa: bak (0,0,10), 0..1", 0, 0.5);
    assert!(close(q_rot(r, [1.0, 0.0, 0.0]), [0.0, 0.0, 1.0]));
    // Following a node that moves: at the end the ball is at (5,0,5) + centre (0.5,0.5,0.5).
    let sc = "süre 1\ntop: git (0,0,5), 0..1\nkafa: bak top, 0..1";
    let (pos, r, _) = local_at(&glb, sc, 0, 1.0);
    let want = norm(sub([5.5, 0.5, 5.5], pos));
    assert!(
        close(q_rot(r, [1.0, 0.0, 0.0]), want),
        "{:?} vs {want:?}",
        q_rot(r, [1.0, 0.0, 0.0])
    );
    // Two nodes looking at each other do not recurse.
    let sc = "süre 1\nkafa: bak top, 0..1\ntop: bak kafa, 0..1";
    let _ = local_at(&glb, sc, 1, 0.5);
    let e = |s: &str| animate(&glb, s, &Options::default()).err().unwrap();
    assert!(e("kafa: bak kafa").contains("itself"));
    assert!(e("kafa: bak yok").contains("no node named 'yok'"));
}

#[test]
fn camera_view_preview() {
    let mut g = Glb::parse(&cubes(&[("kutu", [0.0; 3])], false)).unwrap();
    g.json["cameras"] =
        json!([{"type": "perspective", "perspective": {"yfov": 0.8, "znear": 0.05}}]);
    g.json["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "kam", "camera": 0, "translation": [0.5, 0.5, 6.0]}));
    g.json["scenes"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!(1));
    let glb = g.to_bytes();
    let mut opts = Options {
        frames: 2,
        gif: Some((5.0, 64)),
        camera: Some("kam".into()),
        ..Options::default()
    };
    // Camera moves through the cube: the near plane must clip, not crash.
    let out = animate(&glb, "kam: git (0,0,0) (0,0,-6), 0..1", &opts).unwrap();
    assert!(out.preview.unwrap().starts_with(b"\x89PNG"));
    let (_, _, frames, _) = decode_gif(out.gif.as_ref().unwrap());
    assert_ne!(frames[0], frames[3]);
    opts.camera = Some("yok".into());
    let err = animate(&glb, "kam: git (0,0,-1)", &opts).err().unwrap();
    assert!(
        err.contains("no camera named 'yok'") && err.contains("kam"),
        "{err}"
    );
}

/// World positions of every node's origin at time t after running a script.
fn world_after(glb: &[u8], script: &str, t: f64) -> (Vec<String>, Vec<M4>) {
    let out = animate(
        glb,
        script,
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .unwrap();
    let g = Glb::parse(&out.glb).unwrap();
    let sc = parse(script).unwrap();
    let (p, _) = plan(&g, &sc, false).unwrap();
    (
        p.nodes.iter().map(|n| n.name.clone()).collect(),
        p.world_at(t),
    )
}

#[test]
fn attached_parts_follow_their_parent_without_shear() {
    // A long thin "upper arm" (scaled node, like Forma exports) and a forearm attached to it.
    let mut g = Glb::parse(&cubes(
        &[("ust", [0.0; 3]), ("alt", [2.0, 0.0, 0.0])],
        false,
    ))
    .unwrap();
    g.json["nodes"][0]["scale"] = json!([2.0, 0.25, 0.25]);
    let glb = g.to_bytes();
    let sc = "bağla alt -> ust
ust: döndür z 0 90, 0..1, menteşe=(0,0,0)";
    let (names, w) = world_after(&glb, sc, 1.0);
    let alt = names.iter().position(|n| n == "alt").unwrap();
    // The forearm's origin (2,0,0) swings with the arm to (0,2,0).
    let o = m_point(&w[alt], [0.0; 3]);
    assert!(close(o, [0.0, 2.0, 0.0]), "{o:?}");
    // No shear: its unit axes stay unit length and perpendicular.
    let (x, y) = (
        m_dir(&w[alt], [1.0, 0.0, 0.0]),
        m_dir(&w[alt], [0.0, 1.0, 0.0]),
    );
    assert!(
        (len(x) - 1.0).abs() < 1e-9 && (len(y) - 1.0).abs() < 1e-9 && dot(x, y).abs() < 1e-9,
        "{x:?} {y:?}"
    );
    // At rest nothing moved: the attached part keeps its place.
    let (_, w0) = world_after(&glb, sc, 0.0);
    assert!(close(m_point(&w0[alt], [0.0; 3]), [2.0, 0.0, 0.0]));
    let ust = names.iter().position(|n| n == "ust").unwrap();
    let shape = names
        .iter()
        .position(|n| n == "ust_sekil")
        .expect("the scaled mesh moved to a shape child");
    assert!(
        close(m_dir(&w0[shape], [1.0, 0.0, 0.0]), [2.0, 0.0, 0.0])
            && close(m_point(&w0[ust], [0.0; 3]), [0.0; 3])
    );
}

#[test]
fn attach_errors_and_validity() {
    let glb = cubes(
        &[
            ("a", [0.0; 3]),
            ("b", [1.0, 0.0, 0.0]),
            ("c", [2.0, 0.0, 0.0]),
        ],
        false,
    );
    let e = |s: &str| animate(&glb, s, &Options::default()).err().unwrap();
    assert!(e("bağla a -> a").contains("itself"));
    assert!(e("bağla a -> b\nbağla b -> a").contains("loop"));
    assert!(e("bağla a").contains("two nodes"));
    assert!(e("bağla a -> yok").contains("no node named 'yok'"));
    // A chain alone (no motion) is a valid script, and the result keeps one root per chain.
    let out = animate(
        &glb,
        "attach c to b\nattach b to a",
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .unwrap();
    let g = Glb::parse(&out.glb).unwrap();
    assert_eq!(g.json["scenes"][0]["nodes"], json!([0]));
}

/// A thin strip along +X from 0 to 2 (non-indexed triangles), as one node named "kol".
fn strip() -> Vec<u8> {
    let mut g = Glb {
        json: json!({"asset": {"version": "2.0"}}),
        bin: Vec::new(),
    };
    let mut pos = Vec::new();
    for k in 0..8 {
        let (x0, x1) = (k as f32 * 0.25, (k + 1) as f32 * 0.25);
        pos.extend([
            x0, 0.0, 0.0, x1, 0.0, 0.0, x1, 0.1, 0.0, x0, 0.0, 0.0, x1, 0.1, 0.0, x0, 0.1, 0.0,
        ]);
    }
    let a = g.push_floats(&pos, "VEC3", true);
    g.json["meshes"] = json!([{"primitives": [{"attributes": {"POSITION": a}}]}]);
    g.json["nodes"] = json!([{"name": "kol", "mesh": 0}]);
    g.json["scenes"] = json!([{"nodes": [0]}]);
    g.to_bytes()
}

#[test]
fn skinned_strip_bends_at_the_elbow() {
    let sc = "kemik ust (0,0,0) (1,0,0)\nkemik alt (1,0,0) (2,0,0) -> ust\nderi kol: ust alt\nalt: döndür z 0 90, 0..1";
    let out = animate(
        &strip(),
        sc,
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .unwrap();
    let g = Glb::parse(&out.glb).unwrap();
    assert_eq!(g.json["skins"][0]["joints"].as_array().unwrap().len(), 2);
    let prims = g
        .mesh_prims(g.json["nodes"][0]["mesh"].as_u64().unwrap() as usize)
        .unwrap();
    let sk = prims[0].skin.as_ref().unwrap();
    for (_, w) in sk {
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
    // Pose at t=1 through the skin, the way a viewer does it.
    let script = parse(sc).unwrap();
    let (p, _) = plan(&g, &script, false).unwrap();
    let world = p.world_at(1.0);
    let (joints, ibm) = g.skin_of(0).unwrap().unwrap();
    let pose = |i: usize| -> V3 {
        let (j, w) = sk[i];
        (0..4).fold([0.0; 3], |o, k| {
            let m = m_mul(&world[joints[j[k] as usize]], &ibm[j[k] as usize]);
            add(o, scale(m_point(&m, prims[0].pos[i]), w[k] as f64))
        })
    };
    // The tip (2,0,0) swings up to (1,1,0); the shoulder end (0,0,0) stays.
    let tip = (0..prims[0].pos.len())
        .find(|&i| close(prims[0].pos[i], [2.0, 0.0, 0.0]))
        .unwrap();
    let root = (0..prims[0].pos.len())
        .find(|&i| close(prims[0].pos[i], [0.0, 0.0, 0.0]))
        .unwrap();
    assert!(close(pose(tip), [1.0, 1.0, 0.0]), "{:?}", pose(tip));
    assert!(close(pose(root), [0.0; 3]));
}

#[test]
fn skin_errors() {
    let e = |s: &str| animate(&strip(), s, &Options::default()).err().unwrap();
    assert!(e("kemik a (0,0,0) (0,0,0)").contains("must differ"));
    assert!(e("kemik a (0,0,0) (1,0,0) -> b").contains("must be defined above"));
    assert!(e("kemik kol (0,0,0) (1,0,0)").contains("already a node"));
    assert!(e("kemik a (0,0,0) (1,0,0)\nderi kol: b").contains("no bone named 'b'"));
    assert!(e("kemik a (0,0,0) (1,0,0)\nderi kol").contains("part and its bones"));
}

#[test]
fn clips_become_separate_animations() {
    let glb = cubes(&[("a", [0.0; 3]), ("b", [2.0, 0.0, 0.0])], false);
    let sc = "klip yuru\nsüre 2\na: git (1,0,0), 0..2\nklip zipla\nb: git (0,1,0), 0..0.5, git-gel";
    let out = animate(
        &glb,
        sc,
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .unwrap();
    let g = Glb::parse(&out.glb).unwrap();
    let names: Vec<&str> = g.json["animations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["yuru", "zipla"]);
    assert_eq!(
        out.report.clips.iter().map(|c| c.1).collect::<Vec<_>>(),
        [2.0, 1.0]
    );
    // The preview follows the chosen clip.
    let opts = Options {
        frames: 0,
        clip: Some("zipla".into()),
        ..Options::default()
    };
    assert_eq!(animate(&glb, sc, &opts).unwrap().report.duration, 1.0);
    let opts = Options {
        frames: 0,
        clip: Some("yok".into()),
        ..Options::default()
    };
    let err = animate(&glb, sc, &opts).err().unwrap();
    assert!(
        err.contains("no clip named 'yok'") && err.contains("yuru"),
        "{err}"
    );
    // Top-level motions stay a clip of their own, named after --name.
    let out = animate(
        &glb,
        "a: git (1,0,0)\nklip ek\nb: git (1,0,0)",
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .unwrap();
    assert_eq!(
        out.report
            .clips
            .iter()
            .map(|c| c.0.as_str())
            .collect::<Vec<_>>(),
        ["kimilti", "ek"]
    );
    let e = |s: &str| animate(&glb, s, &Options::default()).err().unwrap();
    assert!(e("klip bos\nklip dolu\na: git (1,0,0)").contains("clip 'bos' has no motions"));
    assert!(e("klip x\na: git (1,0,0)\nklip x\nb: git (1,0,0)").contains("twice"));
}

#[test]
fn attached_part_turns_about_its_joint_by_default() {
    // Two unit cubes side by side along X: b is attached to a and meets it at x = 1.
    let glb = cubes(&[("a", [0.0; 3]), ("b", [1.0, 0.0, 0.0])], false);
    let sc = "bağla b -> a\nb: döndür z 0 90, 0..1";
    let (names, w) = world_after(&glb, sc, 1.0);
    let b = names.iter().position(|n| n == "b").unwrap();
    // Turning about the shared face's centre (1, 0.5, 0.5): the far corner (2,0,0) ends at (1.5,1.5,0).
    let far = m_point(&w[b], [1.0, 0.0, 0.0]);
    assert!(close(far, [1.5, 1.5, 0.0]), "{far:?}");
}

#[test]
fn ready_made_motions() {
    let glb = cubes(&[("top", [0.0; 3])], false);
    let at = |sc: &str, t: f64| local_at(&glb, sc, 0, t);
    // zıpla: up the file's up axis (+Y for non-Forma files) and back down.
    assert!(close(at("top: zıpla 2, 0..1", 0.5).0, [0.0, 2.0, 0.0]));
    assert!(close(at("top: zıpla 2, 0..1", 1.0).0, [0.0; 3]));
    let forma = cubes(&[("top", [0.0; 3])], true);
    assert!(
        close(
            local_at(&forma, "top: jump 2, 0..1", 0, 0.5).0,
            [0.0, 2.0, 0.0]
        ),
        "Forma +Z is glTF +Y"
    );
    // salla: +angle at a quarter, -angle at three quarters, back at the end.
    let ang = |t: f64| {
        let r = at("top: salla z 30, 0..1, menteşe=köken", t).1;
        2.0 * r[2].atan2(r[3]).to_degrees()
    };
    assert!(
        (ang(0.25) - 30.0).abs() < 1e-6 && (ang(0.75) + 30.0).abs() < 1e-6 && ang(1.0).abs() < 1e-6
    );
    // nabız: 25% bigger right after the beat starts, easing back to normal by the end.
    assert!((at("top: nabız 0.25, 0..1", 0.08).2[0] - 1.25).abs() < 1e-9);
    assert!(at("top: nabız 0.25, 0..1", 0.5).2[0] < 1.1);
    assert!((at("top: pulse 0.25, 0..1", 1.0).2[0] - 1.0).abs() < 1e-9);
    // titre: moves a little, never more than the amplitude, rests at both ends.
    let shake: Vec<V3> = (0..=20)
        .map(|k| at("top: titre 0.1, 0..1", k as f64 / 20.0).0)
        .collect();
    assert!(close(shake[0], [0.0; 3]) && close(shake[20], [0.0; 3]));
    assert!(
        shake.iter().any(|p| len(*p) > 0.02)
            && shake
                .iter()
                .all(|p| p.iter().all(|c| c.abs() <= 0.1 + 1e-9))
    );
    let e = |s: &str| animate(&glb, s, &Options::default()).err().unwrap();
    assert!(e("top: zıpla 1, yumuşak").contains("has its own"));
    assert!(e("top: salla q 10").contains("not an axis"));
}

#[test]
fn combined_file_splits_at_the_motion_line() {
    use kimilti::build::split_combined;
    let (m, k) = split_combined("a = box(1,1,1)\n--- Hareket ---\na: zıpla\n").unwrap();
    assert_eq!((m.as_str(), k.as_str()), ("a = box(1,1,1)\n", "a: zıpla"));
    assert!(split_combined("a = box(1,1,1)\n---motion---\n").is_some());
    assert!(split_combined("a = box(1,1,1)\na: zıpla\n").is_none());
    assert!(split_combined("--- other ---\n").is_none());
}

#[test]
fn build_runs_forma_when_available() {
    // Only where Sculta-TR is installed (CI may not have it).
    let Ok(forma) = kimilti::build::find_forma(None) else {
        return;
    };
    let glb = kimilti::build::run_forma(
        &forma,
        "a = box(1, 1, 1)\nb = sphere(0.5) | move(2, 0, 0)\n",
        std::path::Path::new("."),
    )
    .unwrap();
    let out = animate(
        &glb,
        "b: zıpla 1, 0..1",
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .unwrap();
    assert_eq!(out.report.nodes.len(), 1);
    let err = kimilti::build::run_forma(
        &forma,
        "x = box(1,1,1) | cut(box(3,3,3))",
        std::path::Path::new("."),
    )
    .unwrap_err();
    assert!(
        err.starts_with("model (sculta):") && err.contains("empty result"),
        "{err}"
    );
}

#[test]
fn walk_cycle_alternates_legs_and_keeps_feet_on_the_ground() {
    // Y-up file: a body cube on top of two leg cubes (each 1 long), walking 4 along +X in 2 s.
    let glb = cubes(
        &[
            ("govde", [0.0, 1.0, 0.0]),
            ("sol", [0.0, 0.0, 0.0]),
            ("sag", [0.0, 0.0, 0.0]),
            ("zemin", [5.0, -1.0, 0.0]),
        ],
        false,
    );
    let script = "süre 2\ngovde: yürü (4,0,0), 0..2, bacaklar=sol sag, adım=1";
    let foot = |names: &[String], w: &[M4], n: &str| {
        m_point(
            &w[names.iter().position(|x| x == n).unwrap()],
            [0.5, 0.0, 0.5],
        )
    };
    let dip = 1.0 - 25f64.to_radians().cos();
    // A quarter stride in: legs fully spread the first way, body at its lowest.
    let (names, w) = world_after(&glb, script, 0.25);
    let body = m_point(
        &w[names.iter().position(|x| x == "govde").unwrap()],
        [0.0; 3],
    );
    assert!(
        (body[0] - 0.5).abs() < 1e-6 && (body[1] - (1.0 - dip)).abs() < 1e-6,
        "{body:?}"
    );
    let (l, r) = (foot(&names, &w, "sol"), foot(&names, &w, "sag"));
    assert!(
        l[0] > body[0] + 0.3 && r[0] < body[0] + 0.2,
        "left forward, right back: {l:?} {r:?}"
    );
    assert!(
        l[1].abs() < 1e-6 && r[1].abs() < 1e-6,
        "feet touch the ground: {l:?} {r:?}"
    );
    // Three quarters in: the other way round.
    let (names, w) = world_after(&glb, script, 0.75);
    let (l, r) = (foot(&names, &w, "sol"), foot(&names, &w, "sag"));
    assert!(r[0] > l[0] + 0.3, "{l:?} {r:?}");
    // Legs pass each other with the body at full height; the walk ends standing at the goal.
    let (names, w) = world_after(&glb, script, 2.0);
    let body = m_point(
        &w[names.iter().position(|x| x == "govde").unwrap()],
        [0.0; 3],
    );
    assert!(close(body, [4.0, 1.0, 0.0]), "{body:?}");
    // The floor is left alone.
    let out = animate(
        &glb,
        script,
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(out.report.nodes.iter().all(|(n, _, _)| n != "zemin"));
}

#[test]
fn walk_errors() {
    let glb = cubes(
        &[
            ("govde", [0.0, 1.0, 0.0]),
            ("sol", [0.0; 3]),
            ("sag", [0.0; 3]),
        ],
        false,
    );
    for (script, want) in [
        ("govde: yürü, 0..2, bacaklar=sol", "two parts"),
        (
            "govde: yürü, 0..2, bacaklar=sol sag, tekrar",
            "repeats its steps",
        ),
        ("govde: yürü, 0..2, yumuşak", "own"),
        ("govde: yürü, 0..2, açı=120", "between 0 and 80"),
        ("govde: yürü (0,0,0) (1,0,0)", "optional distance"),
    ] {
        let e = parse(script).unwrap_err();
        assert!(e.contains(want), "{script}: {e}");
    }
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let e = animate(&glb, "govde: yürü, 0..2, bacaklar=sol yok", &opts)
        .err()
        .unwrap();
    assert!(e.contains("no node named 'yok'"), "{e}");
    let e = animate(&glb, "govde: yürü, 0..2, bacaklar=sol govde", &opts)
        .err()
        .unwrap();
    assert!(e.contains("walking body itself"), "{e}");
    let e = animate(&glb, "govde: yürü, 0..2, yön=y", &opts)
        .err()
        .unwrap();
    assert!(e.contains("straight up"), "{e}");
}

#[test]
fn walk_bends_knees_in_the_swing_and_elbows_forward() {
    // Y-up file, unit cubes: body on thighs on shins; arms on the body's sides with forearms.
    let glb = cubes(
        &[
            ("govde", [0.0, 2.0, 0.0]),
            ("su", [0.0, 1.0, 0.0]),
            ("ru", [0.0, 1.0, 0.0]),
            ("sb", [0.0; 3]),
            ("rb", [0.0; 3]),
            ("sk", [0.0, 1.9, 1.2]),
            ("sok", [0.0, 0.9, 1.2]),
        ],
        false,
    );
    let script = "süre 2\ngovde: yürü (4,0,0), 0..2, bacaklar=su ru, dizler=sb rb, kollar=sk govde2, dirsekler=sok x";
    assert!(animate(
        &glb,
        script,
        &Options {
            frames: 0,
            ..Options::default()
        }
    )
    .is_err());
    let script = "süre 2\ngovde: yürü (4,0,0), 0..2, bacaklar=su ru, dizler=sb rb";
    let pt = |names: &[String], w: &[M4], n: &str, p: V3| {
        m_point(&w[names.iter().position(|x| x == n).unwrap()], p)
    };
    let (bottom, top) = ([0.5, 0.0, 0.5], [0.5, 1.0, 0.5]);
    // Legs fully spread: both knees straight, both feet on the ground (dip from the whole leg).
    let (names, w) = world_after(&glb, script, 0.25);
    for shin in ["sb", "rb"] {
        let f = pt(&names, &w, shin, bottom);
        assert!(f[1].abs() < 1e-6, "{shin} foot on the ground: {f:?}");
    }
    // Legs passing: the swinging leg's knee is bent, its foot back and off the ground; the
    // standing leg is straight and carries the body at full height.
    let (names, w) = world_after(&glb, script, 1.0);
    let (knee, foot) = (pt(&names, &w, "sb", top), pt(&names, &w, "sb", bottom));
    assert!(
        foot[0] < knee[0] - 0.5 && foot[1] > 0.2,
        "knee bends back: {knee:?} {foot:?}"
    );
    let stand = pt(&names, &w, "rb", bottom);
    assert!(stand[1].abs() < 1e-6, "{stand:?}");
    // The walk ends standing straight.
    let (names, w) = world_after(&glb, script, 2.0);
    let foot = pt(&names, &w, "sb", bottom);
    assert!(close(foot, [4.5, 0.0, 0.5]), "{foot:?}");
    // Elbows: the forearm points forward of the elbow.
    let script = "süre 2\ngovde: yürü (4,0,0), 0..2, kollar=sk su, dirsekler=sok sb";
    let (names, w) = world_after(&glb, script, 1.0);
    let (elbow, hand) = (pt(&names, &w, "sok", top), pt(&names, &w, "sok", bottom));
    assert!(hand[0] > elbow[0] + 0.2, "{elbow:?} {hand:?}");
    let e = parse("govde: yürü, dizler=a b").map(|_| ()).and_then(|_| {
        animate(
            &glb,
            "govde: yürü, dizler=sb rb",
            &Options {
                frames: 0,
                ..Options::default()
            },
        )
        .map(|_| ())
    });
    assert!(e.unwrap_err().contains("need bacaklar"));
}

#[test]
fn run_leaves_the_ground_and_walk_turns_along_a_path() {
    let glb = cubes(
        &[
            ("govde", [0.0, 2.0, 0.0]),
            ("su", [0.0, 1.0, 0.0]),
            ("ru", [0.0, 1.0, 0.0]),
            ("sb", [0.0; 3]),
            ("rb", [0.0; 3]),
        ],
        false,
    );
    let pt = |names: &[String], w: &[M4], n: &str, p: V3| {
        m_point(&w[names.iter().position(|x| x == n).unwrap()], p)
    };
    let bottom = [0.5, 0.0, 0.5];
    // A run: legs spread with both feet in the air, the body lifted by a tenth of the leg (2).
    let run = "süre 1.4\ngovde: koş (6,0,0), 0..1.4, bacaklar=su ru, dizler=sb rb";
    let (names, w) = world_after(&glb, run, 0.175);
    let body = pt(&names, &w, "govde", [0.0; 3]);
    assert!((body[1] - 2.2).abs() < 1e-6, "{body:?}");
    for shin in ["sb", "rb"] {
        assert!(pt(&names, &w, shin, bottom)[1] > 0.3, "{shin} in the air");
    }
    // Legs passing: back on the ground at full height.
    let (names, w) = world_after(&glb, run, 0.35);
    assert!(pt(&names, &w, "sb", bottom)[1].abs() < 1e-6 && pt(&names, &w, "rb", bottom)[1] > 0.3);
    // Along an L-shaped path (Y-up file: ground is X/Z): ends at the corner's far end, facing +Z
    // there, and the legs swing along that new heading.
    let path = "süre 4\ngovde: yürü yol (0,0,0) (3,0,0) (3,0,3), 0..4, bacaklar=su ru";
    let (names, w) = world_after(&glb, path, 4.0);
    assert!(
        close(pt(&names, &w, "govde", [0.0; 3]), [3.0, 2.0, 3.0]) || {
            // The body turns about its centre, so its origin swings around; check the centre.
            let c = pt(&names, &w, "govde", [0.5, 0.5, 0.5]);
            close(c, [3.5, 2.5, 3.5])
        }
    );
    let (names, w) = world_after(&glb, path, 3.75);
    let front = sub(
        pt(&names, &w, "govde", [1.0, 0.5, 0.5]),
        pt(&names, &w, "govde", [0.0, 0.5, 0.5]),
    );
    assert!(front[2] > 0.9, "faces +Z: {front:?}");
    let (l, r) = (pt(&names, &w, "su", bottom), pt(&names, &w, "ru", bottom));
    let d = sub(l, r);
    let along = dot(d, norm(front)).abs();
    assert!(
        along > 0.5 && (len(d).powi(2) - along * along).max(0.0).sqrt() < 1e-6,
        "legs swing along the heading: {l:?} {r:?}"
    );
    for (script, want) in [
        ("govde: koş (1,0,0) (2,0,0)", "optional distance or a path"),
        ("govde: yürü yol (1,0,0)", "2 to 256"),
    ] {
        let e = parse(script).unwrap_err();
        assert!(e.contains(want), "{script}: {e}");
    }
}

#[test]
fn devam_carries_on_from_the_last_movement() {
    let glb = cubes(&[("kutu", [0.0; 3])], false);
    let (t, _, _) = local_at(
        &glb,
        "kutu: git (2,0,0), 0..1\nkutu: git (0,3,0), 1..2, devam",
        0,
        2.0,
    );
    assert!(close(t, [2.0, 3.0, 0.0]), "{t:?}");
    let (t, _, _) = local_at(
        &glb,
        "kutu: git (2,0,0), 0..1\nkutu: git (0,3,0), 1..2",
        0,
        2.0,
    );
    assert!(close(t, [0.0, 3.0, 0.0]), "{t:?}");
    // A hop after a move lands where the move ended; a path carries on from there too.
    let (t, _, _) = local_at(&glb, "kutu: git (2,0,0), 0..1\nkutu: zıpla, 1..2, devam\nkutu: yol (0,0,0) (1,0,0) (1,0,1), 2..3, sonra", 0, 1.5);
    assert!(close(t, [2.0, 1.0, 0.0]), "{t:?}");
    let (t, _, _) = local_at(&glb, "kutu: git (2,0,0), 0..1\nkutu: zıpla, 1..2, devam\nkutu: yol (0,0,0) (1,0,0) (1,0,1), 2..3, sonra", 0, 3.0);
    assert!(close(t, [3.0, 0.0, 1.0]), "{t:?}");
    let e = parse("kutu: döndür y 90, devam").unwrap_err();
    assert!(e.contains("applies to git"), "{e}");
}

#[test]
fn walk_then_run_around_a_corner() {
    // Y-up file: ground is X/Z. Walk 4 along +X, then run 4 along +Z from where the walk ended.
    let glb = cubes(
        &[
            ("govde", [0.0, 2.0, 0.0]),
            ("su", [0.0, 1.0, 0.0]),
            ("ru", [0.0, 1.0, 0.0]),
        ],
        false,
    );
    let script = "süre 4\ngovde: yürü (4,0,0), 0..2, bacaklar=su ru\ngovde: koş (0,0,4), 2..4, devam, bacaklar=su ru";
    let pt = |names: &[String], w: &[M4], n: &str, p: V3| {
        m_point(&w[names.iter().position(|x| x == n).unwrap()], p)
    };
    let (names, w) = world_after(&glb, script, 4.0);
    let centre = pt(&names, &w, "govde", [0.5, 0.5, 0.5]);
    assert!(close(centre, [4.5, 2.5, 4.5]), "{centre:?}");
    // Running along +Z the body faces +Z, and the legs swing along it.
    let (names, w) = world_after(&glb, script, 3.0 + 0.7 / 4.0);
    let front = sub(
        pt(&names, &w, "govde", [1.0, 0.5, 0.5]),
        pt(&names, &w, "govde", [0.0, 0.5, 0.5]),
    );
    assert!(close(front, [0.0, 0.0, 1.0]), "{front:?}");
    let d = sub(
        pt(&names, &w, "su", [0.5, 0.0, 0.5]),
        pt(&names, &w, "ru", [0.5, 0.0, 0.5]),
    );
    assert!(d[0].abs() < 1e-6 && d[2].abs() > 0.5, "{d:?}");
}

#[test]
fn smooth_hand_over_between_walks() {
    let glb = cubes(
        &[
            ("govde", [0.0, 2.0, 0.0]),
            ("su", [0.0, 1.0, 0.0]),
            ("ru", [0.0, 1.0, 0.0]),
        ],
        false,
    );
    let pt = |names: &[String], w: &[M4], n: &str, p: V3| {
        m_point(&w[names.iter().position(|x| x == n).unwrap()], p)
    };
    // Speed: a walk at 1/s flowing into a run at 3/s meet at 2/s, with no jump.
    let script = "süre 4\ngovde: yürü (2,0,0), 0..2, bacaklar=su ru\ngovde: koş (6,0,0), 2..4, devam, bacaklar=su ru";
    let x = |t: f64| {
        let (names, w) = world_after(&glb, script, t);
        pt(&names, &w, "govde", [0.5, 0.5, 0.5])[0]
    };
    let h = 1e-3;
    let (before, after) = ((x(2.0) - x(2.0 - h)) / h, (x(2.0 + h) - x(2.0)) / h);
    assert!(
        (before - 2.0).abs() < 0.02 && (after - 2.0).abs() < 0.02,
        "{before} {after}"
    );
    assert!((x(4.0) - 8.5).abs() < 1e-6 && (x(0.0) - 0.5).abs() < 1e-6);
    // Facing: after walking round to +Z, walking on the spot keeps facing +Z and steps along it.
    let script = "süre 6\ngovde: yürü yol (0,0,0) (3,0,0) (3,0,3), 0..4, bacaklar=su ru\ngovde: yürü, 4..6, devam, bacaklar=su ru";
    let (names, w) = world_after(&glb, script, 4.25);
    let front = sub(
        pt(&names, &w, "govde", [1.0, 0.5, 0.5]),
        pt(&names, &w, "govde", [0.0, 0.5, 0.5]),
    );
    assert!(front[2] > 0.9, "{front:?}");
    let d = sub(
        pt(&names, &w, "su", [0.5, 0.0, 0.5]),
        pt(&names, &w, "ru", [0.5, 0.0, 0.5]),
    );
    assert!(dot(d, norm(front)).abs() > 0.5, "{d:?} {front:?}");
    // No jump in place or facing at the hand-over.
    let (n1, w1) = world_after(&glb, script, 4.0 - 1e-4);
    let (n2, w2) = world_after(&glb, script, 4.0 + 1e-4);
    for p in [[0.0, 0.5, 0.5], [1.0, 0.5, 0.5]] {
        let (a, b) = (pt(&n1, &w1, "govde", p), pt(&n2, &w2, "govde", p));
        assert!(len(sub(a, b)) < 0.01, "{a:?} {b:?}");
    }
}

#[test]
fn times_can_count_beats() {
    let s = parse("tempo 120\nsüre 8v\nkutu: git (1,0,0), 2v..4v").unwrap();
    assert_eq!(s.duration, Some(4.0));
    assert_eq!((s.motions[0].start, s.motions[0].end), (1.0, Some(2.0)));
    // The first beat can come a little after the start.
    let s = parse("tempo 100 0.3\nkutu: zıpla, 0v..1vuruş, tekrar").unwrap();
    assert!(
        (s.motions[0].start - 0.3).abs() < 1e-12 && (s.motions[0].end.unwrap() - 0.9).abs() < 1e-12
    );
    // A walk's stride in beats.
    let s = parse("bpm 60\ngovde: yürü, 0..4, adım=2v").unwrap();
    let Kind::Walk(w) = &s.motions[0].kind else {
        panic!()
    };
    assert_eq!(w.stride, 2.0);
    // A song's beat, which a tempo line overrides but whose first beat it keeps.
    let song = Some(kimilti::beat::Tempo {
        bpm: 128.0,
        first: 0.25,
    });
    let s = kimilti::lang::parse_with("kutu: zıpla, 1v..2v", song).unwrap();
    assert!((s.motions[0].start - (0.25 + 60.0 / 128.0)).abs() < 1e-12);
    let s = kimilti::lang::parse_with("tempo 64\nkutu: zıpla, 1v..2v", song).unwrap();
    assert!(
        (s.motions[0].start - 1.1875).abs() < 1e-12,
        "{}",
        s.motions[0].start
    );
    for (src, want) in [
        ("kutu: git (1,0,0), 0..4v", "tempo 120"),
        ("tempo 1000\nkutu: zıpla", "between 20 and 400"),
        ("süre 4v\nkutu: zıpla", "counts beats"),
    ] {
        let e = parse(src).unwrap_err();
        assert!(e.contains(want), "{src}: {e}");
    }
}

#[test]
fn davula_plays_on_each_drum_hit() {
    let glb = cubes(&[("kalp", [0.0; 3])], false);
    let song = kimilti::beat::Song {
        tempo: kimilti::beat::Tempo {
            bpm: 120.0,
            first: 0.0,
        },
        length: 3.0,
        hits: vec![(0.5, 1.0), (1.0, 0.3), (2.25, 1.0)],
        sections: Vec::new(),
    };
    let opts = Options {
        frames: 0,
        song: Some(song.clone()),
        ..Options::default()
    };
    let out = animate(&glb, "kalp: nabız 0.4, davula", &opts).unwrap();
    assert_eq!(out.report.nodes[0].2, 3, "one play per hit");
    assert!((out.report.duration - 3.0).abs() < 1e-9);
    // Right after a loud hit it is 40% bigger, after a soft one less; back to normal between.
    let s = kimilti::lang::parse_with("kalp: nabız 0.4, davula", Some(song.tempo)).unwrap();
    assert!(s.motions[0].on_hits);
    let g = Glb::parse(&out.glb).unwrap();
    let names: Vec<String> = g.nodes().unwrap().iter().map(|n| n.name.clone()).collect();
    assert_eq!(names, ["kalp"]);
    let e = animate(
        &glb,
        "kalp: nabız 0.4, davula",
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .err()
    .unwrap();
    assert!(e.contains("--muzik"), "{e}");
    assert!(parse("top: yürü, davula")
        .unwrap_err()
        .contains("each drum hit"));
}

#[test]
fn output_is_signed_and_still_read_as_forma_when_fed_back() {
    let script = "kutu: git (0,0,1), 0..1";
    let sign = |bytes: &[u8]| animate(bytes, script, &Options::default()).unwrap().glb;
    let ver = format!("kimilti {}", env!("CARGO_PKG_VERSION"));
    // Forma's file, with and without the forma_yup mark.
    for mark in [true, false] {
        let mut src = Glb::parse(&cubes(&[("kutu", [0.0, 0.0, 0.0])], true)).unwrap();
        if mark {
            src.json["asset"]["extras"] = json!({"forma_yup": true});
        }
        let src = src.to_bytes();
        let once = sign(&src);
        let g = Glb::parse(&once).unwrap();
        assert_eq!(g.json["asset"]["generator"], ver.as_str());
        assert_eq!(
            g.json["asset"]["extras"]["source_generator"],
            "forma-core 0.4"
        );
        assert_eq!(
            g.json["asset"]["extras"]["forma_yup"].as_bool(),
            mark.then_some(true)
        );
        assert!(
            g.from_forma(),
            "kımıltı's own output must still count as Forma's"
        );
        // Same Z-up move on the signed file as on Forma's own.
        let (a, _, _) = local_at(&src, script, 0, 1.0);
        let (b, _, _) = local_at(&once, script, 0, 1.0);
        assert!(close(a, b) && close(a, [0.0, 1.0, 0.0]), "{a:?} {b:?}");
        // A second pass keeps Forma as the source instead of naming kımıltı.
        let twice = Glb::parse(&sign(&once)).unwrap();
        assert_eq!(
            twice.json["asset"]["extras"]["source_generator"],
            "forma-core 0.4"
        );
        assert!(twice.from_forma());
    }
    // A file from elsewhere stays Y-up after signing.
    let other = Glb::parse(&sign(&cubes(&[("kutu", [0.0, 0.0, 0.0])], false))).unwrap();
    assert_eq!(other.json["asset"]["extras"]["source_generator"], "test");
    assert!(!other.from_forma());
}

#[test]
fn gif_carries_a_comment_and_credit_note_reads_right() {
    let glb = cubes(&[("kutu", [0.0, 0.0, 0.0])], true);
    let opts = Options {
        gif: Some((5.0, 64)),
        ..Options::default()
    };
    let gif = animate(&glb, "kutu: git (1,0,0), 0..1", &opts)
        .unwrap()
        .gif
        .unwrap();
    let want = format!("Made with kımıltı (kimilti {})", env!("CARGO_PKG_VERSION"));
    let mut block = vec![0x21, 0xFE, want.len() as u8];
    block.extend_from_slice(want.as_bytes());
    block.push(0);
    assert!(gif.windows(block.len()).any(|w| w == block.as_slice()));
    assert!(kimilti::credit::note(true).contains("kımıltı"));
    assert!(kimilti::credit::note(false).contains("Made with kımıltı"));
}

#[test]
fn sculta_files_are_recognised_like_forma_files() {
    // Forma was renamed Sculta: its files say "sculta-core" and carry `sculta_yup`.
    for asset in [
        json!({"version": "2.0", "generator": "sculta-core 0.4"}),
        json!({"version": "2.0", "generator": "x", "extras": {"sculta_yup": true}}),
        json!({"version": "2.0", "generator": "forma-core 0.4"}),
    ] {
        let g = Glb {
            json: json!({ "asset": asset }),
            bin: Vec::new(),
        };
        assert!(g.from_forma(), "{}", g.json);
    }
    let g = Glb {
        json: json!({"asset": {"version": "2.0", "generator": "blender"}}),
        bin: Vec::new(),
    };
    assert!(!g.from_forma());
}

/// A figure with two-part legs, each part 1 long: soles at height 0 right under the body's middle.
fn walker() -> Vec<u8> {
    cubes(
        &[
            ("govde", [0.0, 2.0, 0.0]),
            ("su", [0.0, 1.0, 0.0]),
            ("ru", [0.0, 1.0, 0.0]),
            ("sb", [0.0; 3]),
            ("rb", [0.0; 3]),
        ],
        false,
    )
}

/// Middles of the two soles and of the body's base, `n + 1` times over `0..end`.
fn footsteps(glb: &[u8], script: &str, end: f64, n: usize) -> Vec<[V3; 3]> {
    let mut g = Glb::parse(glb).unwrap();
    for (c, p) in [(1, 0), (2, 0), (3, 1), (4, 2)] {
        g.reparent(c, p).unwrap();
    }
    let (p, w) = plan(&g, &parse(script).unwrap(), false).unwrap();
    assert!(w.is_empty(), "{w:?}");
    (0..=n)
        .map(|i| {
            let m = p.world_at(end * i as f64 / n as f64);
            [3, 4, 0].map(|k: usize| m_point(&m[k], [0.5, 0.0, 0.5]))
        })
        .collect()
}

#[test]
fn feet_land_on_every_step_of_the_stairs_and_stay_there() {
    let legs = "bacaklar=su ru, dizler=sb rb";
    // Five steps up from x = 2.5, each 0.4 high and 1.2 deep, then a landing. And back down.
    let up = |x: f64| 0.4 * ((x - 2.5) / 1.2).ceil().clamp(0.0, 5.0);
    let down = |x: f64| 2.0 - 0.4 * ((x - 2.5) / 1.2).floor().clamp(-0.0, 5.0);
    let up: (&str, &dyn Fn(f64) -> f64) = ("(0,0,0) (2,0,0) (8,2,0) (10,2,0)", &up);
    let down: (&str, &dyn Fn(f64) -> f64) = ("(0,0,0) (2,0,0) (8,-2,0) (10,-2,0)", &down);
    for (verb, (path, ground), base) in [("yürü", up, 0.0), ("yürü", down, 2.0), ("koş", up, 0.0)]
    {
        let script = format!("govde: {verb} yol {path}, 0..8, basamak=0.4, {legs}");
        let all = footsteps(&walker(), &script, 8.0, 1600);
        let mut treads = std::collections::BTreeSet::new();
        for foot in 0..2 {
            let mut still = 0;
            for (i, w) in all.windows(2).enumerate() {
                let (a, b) = (w[0][foot], w[1][foot]);
                let floor = ground(a[0]) - base;
                assert!(
                    a[1] > floor - 0.02,
                    "{script} #{i}: foot in the step {a:?} < {floor}"
                );
                if len(sub(a, b)) < 1e-6 {
                    still += 1;
                    assert!(
                        (a[1] - floor).abs() < 1e-6,
                        "{script} #{i}: {a:?} over {floor}"
                    );
                    treads.insert((a[1] * 10.0).round() as i64);
                }
                // Feet never jump.
                assert!(len(sub(a, b)) < 0.08, "{script} #{i}: {a:?} {b:?}");
            }
            assert!(
                still > if verb == "koş" { 200 } else { 700 },
                "{script}: planted {still}"
            );
        }
        assert_eq!(
            treads.len(),
            6,
            "{script}: every level is stepped on: {treads:?}"
        );
        // The body rises and sinks gently (well under the pull of gravity for legs this long,
        // about 22 units/s²) and ends standing on the landing.
        if verb == "yürü" {
            let body: Vec<f64> = all.iter().step_by(7).map(|f| f[2][1]).collect();
            for w in body.windows(3) {
                let pull = (w[0] - 2.0 * w[1] + w[2]) / (0.035 * 0.035);
                assert!(pull.abs() < 16.0, "{script}: body jolts by {pull}");
            }
        }
        let end = all.last().unwrap();
        let h = if base > 0.0 { -2.0 } else { 2.0 };
        assert!(close(end[2], [10.5, h + 2.0, 0.5]), "{:?}", end[2]);
        assert!(close(end[0], [10.5, h, 0.5]) && close(end[1], [10.5, h, 0.5]));
    }
}

#[test]
fn slopes_keep_the_body_upright_and_the_feet_down() {
    let glb = walker();
    let script = "govde: yürü (8,2,0), 0..6, bacaklar=su ru, dizler=sb rb";
    for f in footsteps(&glb, script, 6.0, 600) {
        for foot in &f[..2] {
            assert!(foot[1] > (foot[0] - 0.5) * 0.25 - 1e-6, "{foot:?}");
        }
        let low = f[0][1].min(f[1][1]);
        assert!(f[2][1] - low > 1.5, "stands tall: {f:?}");
    }
    let (_, r, _) = local_at(&glb, script, 0, 3.0);
    assert!(close(q_rot(r, [0.0, 1.0, 0.0]), [0.0, 1.0, 0.0]), "{r:?}");
    // With no time given, the climb takes as many strides as it needs.
    let g = Glb::parse(&glb).unwrap();
    let s = parse("govde: yürü (8,2,0), bacaklar=su ru, dizler=sb rb").unwrap();
    assert!(plan(&g, &s, false).unwrap().0.duration >= 2.0);
}

#[test]
fn climb_errors_and_warnings() {
    let glb = walker();
    let run = |s: &str| {
        let g = Glb::parse(&glb).unwrap();
        plan(&g, &parse(s)?, false).map(|(_, w)| w.join("\n"))
    };
    let legs = "bacaklar=su ru, dizler=sb rb";
    for (script, want) in [
        (
            format!("govde: yürü (4,0,0), basamak=0.2, {legs}"),
            "path that climbs",
        ),
        (
            format!("govde: yürü (4,1,0), basamak=0, {legs}"),
            "height of one step",
        ),
        (
            format!("govde: yürü yol (0,0,0) (0,2,0) (4,2,0), {legs}"),
            "straight up",
        ),
    ] {
        let e = run(&script).unwrap_err();
        assert!(e.contains(want), "{script}: {e}");
    }
    let w = run(&format!("govde: yürü (40,2,0), 0..2, adım=1, {legs}")).unwrap();
    assert!(w.contains("too long for the legs"), "{w}");
    let w = run("govde: yürü (4,1,0), bacaklar=su ru").unwrap();
    assert!(w.contains("dizler="), "{w}");
    assert_eq!(
        format!(
            "{:?}",
            parse("g: yürü (4,1,0), basamak=0.2").unwrap().motions
        ),
        format!(
            "{:?}",
            parse("g: walk (4,1,0), stairs=0.2").unwrap().motions
        )
    );
}

/// A game figure: body on two-part legs, two-part arms and a head, every part a unit cube.
/// Y-up file, front +X, so its right is +Z.
const FIGURE: &str =
    "figür govde: bacaklar=su ru, dizler=sb rb, kollar=sk rk, dirsekler=so ro, kafa=kafa\n";

fn figure() -> Vec<u8> {
    cubes(
        &[
            ("govde", [0.0, 2.0, 0.0]),
            ("su", [0.0, 1.0, -0.5]),
            ("ru", [0.0, 1.0, 0.5]),
            ("sb", [0.0, 0.0, -0.5]),
            ("rb", [0.0, 0.0, 0.5]),
            ("sk", [0.0, 2.0, -1.0]),
            ("rk", [0.0, 2.0, 1.0]),
            ("so", [0.0, 1.0, -1.0]),
            ("ro", [0.0, 1.0, 1.0]),
            ("kafa", [0.0, 3.0, 0.0]),
        ],
        false,
    )
}

/// World matrices of the figure's parts by name, `n + 1` times over the whole script, as baked.
struct Played {
    names: Vec<String>,
    frames: Vec<Vec<M4>>,
    seconds: f64,
}

impl Played {
    fn new(script: &str, n: usize) -> Played {
        Played::of(&figure(), &format!("{FIGURE}{script}"), n)
    }

    fn of(glb: &[u8], script: &str, n: usize) -> Played {
        let src = script;
        let opts = Options {
            frames: 0,
            ..Options::default()
        };
        // Attached as `animate` does it, then planned again to look at any moment.
        let out = animate(glb, src, &opts).unwrap();
        assert!(
            out.report.warnings.is_empty(),
            "{script}: {:?}",
            out.report.warnings
        );
        let mut g = Glb::parse(&out.glb).unwrap();
        g.json.as_object_mut().unwrap().remove("animations");
        let (p, _) = plan(&g, &parse(src).unwrap(), false).unwrap();
        Played {
            names: p.nodes.iter().map(|n| n.name.clone()).collect(),
            frames: (0..=n)
                .map(|i| p.world_at(p.duration * i as f64 / n as f64))
                .collect(),
            seconds: p.duration,
        }
    }

    fn at(&self, frame: usize, part: &str, p: V3) -> V3 {
        let i = self.names.iter().position(|n| n == part).unwrap();
        m_point(&self.frames[frame][i], p)
    }
}

const SOLE: V3 = [0.5, 0.0, 0.5];
const PARTS: [&str; 10] = [
    "govde", "su", "ru", "sb", "rb", "sk", "rk", "so", "ro", "kafa",
];

#[test]
fn every_move_is_smooth_stays_above_the_floor_and_comes_back() {
    for a in kimilti::act::ACTIONS.iter().filter(|a| {
        !a.reaches
            && !a.walls
            && !a.covers
            && ![
                "el-sik", "cak", "kaldir", "sendele", "ok-at", "bin", "binili", "attan-in", "tut",
                "birak", "bicakla", "surukle", "suruklen", "kurtar", "kurtaril", "timar", "yemle",
                "yedek", "ver", "pas", "durdur",
            ]
            .contains(&a.names[0])
    }) {
        // A kind of its own of a move (`ol-arka`) goes by its second name.
        let own = |n: &&&str| n.starts_with(&format!("{}-", a.names[0]));
        let verb = *a.names.get(1).filter(own).unwrap_or(&a.names[0]);
        let n = 400;
        let p = Played::new(&format!("govde: {verb}"), n);
        assert!(
            (p.seconds - a.seconds).abs() < 1e-9,
            "{verb}: {}",
            p.seconds
        );
        // Getting up, from the ground or a seat, ends other than it begins: standing.
        let stand = Played::new("govde: atla", 1);
        let first = if ["kalk", "dogrul"].contains(&a.names[0]) {
            &stand
        } else {
            &p
        };
        let rest = |part: &str| first.at(0, part, SOLE);
        let mut moved = 0.0f64;
        for i in 0..=n {
            for part in PARTS {
                for c in 0..8 {
                    let q = [c & 1, c >> 1 & 1, c >> 2 & 1].map(|b| b as f64);
                    let w = p.at(i, part, q);
                    // Shins this fat tip over their edges; their soles are checked below.
                    // In the water hands and feet go below its top, where the floor would be.
                    if !part.ends_with('b') && !a.floats {
                        // So do a head that is a cube, turned aside where it lies, and the knees.
                        let deep = match part {
                            // On one knee.
                            _ if verb == "sar-bacak" => 0.14,
                            _ if !verb.starts_with("ol-") && !verb.starts_with("dogrul-") => 0.06,
                            "kafa" => 0.22,
                            "su" | "ru" => 0.12,
                            _ => 0.06,
                        };
                        assert!(w[1] > -deep, "{verb} #{i}: {part} in the floor {w:?}");
                    }
                    if i > 0 {
                        let d = len(sub(w, p.at(i - 1, part, q)));
                        let speed = d * n as f64 / p.seconds;
                        // A sword arm is the fastest, at about 60 (25 m/s for a figure of human size).
                        assert!(speed < 80.0, "{verb} #{i}: {part} jumps, {speed}/s");
                        moved = moved.max(len(sub(w, p.at(0, part, q))));
                    }
                }
            }
            for shin in ["sb", "rb"].into_iter().filter(|_| !a.floats) {
                let s = p.at(i, shin, SOLE);
                assert!(s[1] > -0.06, "{verb} #{i}: {shin} {s:?}");
            }
        }
        assert!(moved > if a.loops { 0.02 } else { 0.1 }, "{verb}: {moved}");
        // In the water it stays down there; the swimming test follows it.
        if a.floats {
            continue;
        }
        // Ends standing as it began, at most further along; only dying stays down.
        for part in PARTS {
            let d = sub(p.at(n, part, SOLE), rest(part));
            if a.stays() {
                // These arms are as thick as the body: it lies on them, on its side or its face.
                let most = match verb {
                    "ol-oturan-yan" => 3.0,
                    _ if a.sits => 2.8,
                    "ol-yan" | "ol-karin" => 1.7,
                    "yat" | "surun" => 2.1,
                    "ol-arka" | "ol-diz" | "ol-yatan" => 1.1,
                    _ => 0.8,
                };
                assert!(
                    p.at(n, "kafa", [0.5, 0.5, 0.5])[1] < most,
                    "{verb}: stays down, {:?}",
                    p.at(n, "kafa", [0.5, 0.5, 0.5])
                );
            } else {
                let far = a.travel.unwrap_or(0.0) * 2.0;
                assert!(close(d, [far, 0.0, 0.0]), "{verb}: {part} off by {d:?}");
            }
        }
    }
}

#[test]
fn standing_feet_do_not_slide_in_a_move() {
    // Feet that stay on the ground all through, for each move done on the spot.
    for (verb, feet) in [
        ("bekle", &["sb", "rb"][..]),
        ("vur", &["sb", "rb"]),
        ("savur", &["sb", "rb"]),
        ("tekme", &["sb"]),
        ("tekme, sol", &["rb"]),
        ("savun", &["sb", "rb"]),
        ("sarsıl", &["sb", "rb"]),
        ("çömel", &["sb", "rb"]),
        ("selamla", &["sb", "rb"]),
        ("al", &["sb", "rb"]),
        ("otur", &["sb", "rb"]),
        ("fırlat", &["sb", "rb"]),
        ("kutla", &["sb", "rb"]),
        ("kullan", &["sb", "rb"]),
        ("iç", &["sb", "rb"]),
        ("kucakla", &["sb", "rb"]),
    ] {
        let p = Played::new(&format!("govde: {verb}"), 200);
        for foot in feet {
            for i in 0..=200 {
                let d = len(sub(p.at(i, foot, SOLE), p.at(0, foot, SOLE)));
                assert!(d < 0.03, "{verb} #{i}: {foot} slides {d}");
            }
        }
    }
}

#[test]
fn leaps_and_rolls_go_where_they_are_sent() {
    // Onto a ledge 1 high and to the side: turns to face it, flies over, lands on both feet.
    let p = Played::new("govde: atla (0,1,4), yükseklik=1.5", 300);
    let air = (0..=300)
        .filter(|&i| ["sb", "rb"].iter().all(|f| p.at(i, f, SOLE)[1] > 0.05))
        .filter(|&i| p.at(i, "govde", SOLE)[2] < 4.4)
        .count();
    assert!(air > 60, "in the air: {air}");
    let end = p.at(300, "govde", [0.5, 0.0, 0.5]);
    assert!(close(end, [0.5, 3.0, 4.5]), "{end:?}");
    let front = sub(
        p.at(300, "govde", [1.0, 0.5, 0.5]),
        p.at(300, "govde", [0.0, 0.5, 0.5]),
    );
    assert!(close(front, [0.0, 0.0, 1.0]), "{front:?}");
    // A roll goes head over heels.
    let p = Played::new("govde: yuvarlan (3,0,0)", 200);
    let upside = (0..=200)
        .any(|i| p.at(i, "govde", [0.5, 1.0, 0.5])[1] < p.at(i, "govde", [0.5, 0.0, 0.5])[1] - 0.5);
    assert!(upside);
    assert!(close(p.at(200, "govde", [0.0; 3]), [3.0, 2.0, 0.0]));
}

#[test]
fn moves_mirror_follow_on_and_loop() {
    // The left-handed punch is the mirror image of the right-handed one.
    let (r, l) = (
        Played::new("govde: vur", 60),
        Played::new("govde: vur, sol", 60),
    );
    for i in 0..=60 {
        let (a, b) = (
            r.at(i, "ro", [1.0, 0.0, 1.0]),
            l.at(i, "so", [1.0, 0.0, 0.0]),
        );
        assert!(close(a, [b[0], b[1], 1.0 - b[2]]), "#{i}: {a:?} {b:?}");
    }
    let reach = (0..=60).map(|i| r.at(i, "ro", SOLE)[0]).fold(0.0, f64::max);
    assert!(reach > 2.0, "the fist goes out: {reach}");
    // After walking round to +Z, a punch goes that way from where the walk ended.
    let p = Played::new(
        "govde: yürü yol (0,0,0) (3,0,0) (3,0,3), 0..3\ngovde: vur, 3..3.6, devam",
        360,
    );
    let fist = p.at(327, "ro", SOLE);
    assert!(fist[2] > 4.5 && (fist[0] - 3.5).abs() < 1.2, "{fist:?}");
    // Idle breathes a whole number of times, so the clip loops; and it is slow.
    let p = Played::new("süre 7\ngovde: bekle", 700);
    let low = (1..700)
        .filter(|&i| {
            let y = |i: usize| p.at(i, "govde", [0.5, 0.0, 0.5])[1];
            y(i) < y(i - 1) && y(i) <= y(i + 1)
        })
        .count();
    assert_eq!(low, 2);
    // Repeating plays it again and again.
    let p = Played::new("süre 1.2\ngovde: vur, tekrar", 120);
    for part in PARTS {
        assert!(close(p.at(30, part, SOLE), p.at(90, part, SOLE)));
    }
}

#[test]
fn figure_line_names_the_parts_once() {
    let long = parse("govde: vur, bacaklar=su ru, dizler=sb rb, kollar=sk rk, dirsekler=so ro, kafa=kafa\ngovde: yürü, 1..2, bacaklar=su ru, dizler=sb rb, kollar=sk rk, dirsekler=so ro").unwrap();
    for src in [
        format!("\n{FIGURE}govde: vur\ngovde: yürü, 1..2"),
        "govde: punch\ngovde: walk, 1..2\nfigure govde: legs=su ru, knees=sb rb, arms=sk rk, elbows=so ro, head=kafa".into(),
    ] {
        let s = parse(&src).unwrap();
        for (a, b) in s.motions.iter().zip(&long.motions) {
            assert_eq!(a.kind, b.kind);
            assert_eq!((a.start, a.end), (b.start, b.end));
        }
    }
    // In clips too; parts given on the line itself win.
    let s = parse(&format!("{FIGURE}klip a\ngovde: yürü, bacaklar=x y")).unwrap();
    let Kind::Walk(w) = &s.clips[0].1.motions[0].kind else {
        panic!()
    };
    assert_eq!(
        (w.legs.join(" "), w.knees.len(), w.arms.len()),
        ("x y".into(), 0, 2)
    );
    for (src, want) in [
        ("figür govde", "takes a body"),
        ("figür govde: kanat=k", "unknown part"),
        ("figür govde: dizler=a b", "need bacaklar"),
        ("figür a: kafa=b\nfigür a: kafa=c\na: vur", "twice"),
        ("govde: vur 3", "on the spot"),
        ("govde: atla 3 4", "optional distance"),
        ("govde: vur, yumuşak", "has its own"),
        ("govde: vur, git-gel", "comes back by itself"),
        ("govde: vur, yükseklik=2", "unknown option"),
    ] {
        let e = parse(src).unwrap_err();
        assert!(e.contains(want), "{src}: {e}");
    }
    // Going down takes knees: say so instead of just leaning.
    let g = Glb::parse(&figure()).unwrap();
    let warns = |s: &str| plan(&g, &parse(s).unwrap(), false).unwrap().1.join(" ");
    for verb in ["çömel", "atla", "al"] {
        let w = warns(&format!("govde: {verb}, bacaklar=su ru"));
        assert!(w.contains("dizler="), "{verb}: {w}");
    }
    assert_eq!(warns("govde: vur, bacaklar=su ru"), "");
    assert_eq!(warns("govde: çömel, bacaklar=su ru, dizler=sb rb"), "");
    // A figure with no limbs named still plays its body's part.
    let g = Glb::parse(&figure()).unwrap();
    let (p, _) = plan(&g, &parse("govde: sarsıl").unwrap(), false).unwrap();
    assert!(len(sub(p.local_at(0, 0.1).0, [0.0, 2.0, 0.0])) > 0.05);
}

#[test]
fn upper_body_moves_play_over_walks_and_jumps() {
    let n = 600;
    for (base, act, from, to) in [
        ("yürü (6,0,0), 0..3", "vur, 1..1.6", 1.0, 1.6),
        ("koş (9,0,0), 0..3", "savur, 1.2..2", 1.2, 2.0),
        // Round a bend, up some stairs, and in mid-air.
        (
            "yürü yol (0,0,0) (3,0,0) (3,0,3), 0..3",
            "savur, sol, 1..1.8",
            1.0,
            1.8,
        ),
        (
            "yürü yol (0,0,0) (2,0,0) (5,1.2,0), 0..3, basamak=0.4",
            "savun, 0.5..2.5",
            0.5,
            2.5,
        ),
        ("atla (4,0,0), 0..3", "savur, 0.8..2.2", 0.8, 2.2),
        ("bekle, 0..3", "selamla, 0.5..2.3", 0.5, 2.3),
        // Still going when the walk ends.
        ("yürü (4,0,0), 0..2.5\nsüre 3", "sarsıl, 2.2..2.9", 2.2, 2.9),
    ] {
        let alone = Played::new(&format!("govde: {base}"), n);
        let both = Played::new(&format!("govde: {base}\ngovde: {act}"), n);
        let what = format!("{base} + {act}");
        let mut leant = 0.0f64;
        for i in 0..=n {
            let t = both.seconds * i as f64 / n as f64;
            // The legs do exactly what they did.
            for part in ["su", "ru", "sb", "rb"] {
                for p in [SOLE, [1.0, 1.0, 0.0]] {
                    let (a, b) = (alone.at(i, part, p), both.at(i, part, p));
                    assert!(len(sub(a, b)) < 1e-6, "{what} at {t}: {part} {a:?} {b:?}");
                }
            }
            let mut off = 0.0f64;
            for part in ["govde", "sk", "rk", "so", "ro", "kafa"] {
                off = off.max(len(sub(alone.at(i, part, SOLE), both.at(i, part, SOLE))));
                if i > 0 {
                    let step = len(sub(both.at(i, part, SOLE), both.at(i - 1, part, SOLE)));
                    let speed = step * n as f64 / both.seconds;
                    // As for a sword arm standing still (see above).
                    assert!(speed < 80.0, "{what} at {t}: {part} jumps, {speed}/s");
                }
            }
            if t < from - 1e-9 || t > to + 1e-9 {
                assert!(off < 1e-6, "{what} at {t}: off by {off} outside the move");
            }
            leant = leant.max(off);
        }
        assert!(leant > 0.5, "{what}: the arms do the move ({leant})");
    }
    // The parts named on the walk are enough.
    let glb = figure();
    let parts = "bacaklar=su ru, dizler=sb rb, kollar=sk rk, dirsekler=so ro";
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let src = format!("govde: yürü (4,0,0), 0..2, {parts}\ngovde: vur, 0.5..1.1");
    let out = animate(&glb, &src, &opts).unwrap();
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
    // A kick needs the legs: it cannot be done over a walk, and says so.
    let src = format!("govde: yürü (4,0,0), 0..2, {parts}\ngovde: tekme, 0.5..1.3, {parts}");
    let w = animate(&glb, &src, &opts)
        .unwrap()
        .report
        .warnings
        .join(" ");
    assert!(w.contains("takes over"), "{w}");
}

/// A four-legged figure: a long body on two-part legs (each part 1 high), neck, head and tail.
/// Y-up file, front +X; shoulders at x = 2, hips at x = -2, the body's middle at x = 0.
const BEAST: &str = "figür govde: ön-bacaklar=lf rf, ön-dizler=lfa rfa, arka-bacaklar=lh rh, arka-dizler=lha rha, boyun=boyun, kafa=kafa, kuyruk=kuyruk\n";
const FEET: [&str; 4] = ["lfa", "rfa", "lha", "rha"];

fn beast() -> Vec<u8> {
    let mut g = Glb {
        json: json!({"asset": {"version": "2.0", "generator": "test"}}),
        bin: Vec::new(),
    };
    // A part `size` big whose middle is at its own origin, placed at `at`.
    let parts: [(&str, V3, V3); 12] = [
        ("govde", [0.0, 2.4, 0.0], [4.6, 1.0, 1.2]),
        ("lf", [2.0, 1.5, -0.4], [0.3, 1.0, 0.3]),
        ("rf", [2.0, 1.5, 0.4], [0.3, 1.0, 0.3]),
        ("lh", [-2.0, 1.5, -0.4], [0.3, 1.0, 0.3]),
        ("rh", [-2.0, 1.5, 0.4], [0.3, 1.0, 0.3]),
        ("lfa", [2.0, 0.5, -0.4], [0.2, 1.0, 0.2]),
        ("rfa", [2.0, 0.5, 0.4], [0.2, 1.0, 0.2]),
        ("lha", [-2.0, 0.5, -0.4], [0.2, 1.0, 0.2]),
        ("rha", [-2.0, 0.5, 0.4], [0.2, 1.0, 0.2]),
        ("boyun", [2.8, 3.2, 0.0], [0.8, 1.2, 0.5]),
        ("kafa", [3.6, 3.8, 0.0], [1.0, 0.5, 0.5]),
        ("kuyruk", [-2.7, 2.5, 0.0], [1.0, 0.2, 0.2]),
    ];
    let mut meshes = Vec::new();
    let mut nodes = Vec::new();
    for (i, (name, at, size)) in parts.iter().enumerate() {
        let corner = |c: usize| [0, 1, 2].map(|k| ((c >> k & 1) as f64 - 0.5) * size[k]);
        let soup: Vec<f32> = [0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5]
            .iter()
            .flat_map(|&c| corner(c).map(|v| v as f32))
            .collect();
        let a = g.push_floats(&soup, "VEC3", true);
        meshes.push(json!({"primitives": [{"attributes": {"POSITION": a}}]}));
        nodes.push(json!({"name": name, "mesh": i, "translation": at}));
    }
    g.json["meshes"] = json!(meshes);
    g.json["scenes"] = json!([{"nodes": (0..nodes.len()).collect::<Vec<_>>()}]);
    g.json["nodes"] = json!(nodes);
    g.to_bytes()
}

/// The middle of a lower leg's sole.
const HOOF: V3 = [0.0, -0.5, 0.0];

#[test]
fn beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() {
    let flat = |_: f64| 0.0;
    let ramp = |x: f64| (x.clamp(6.0, 14.0) - 6.0) * 0.25;
    let stairs = |x: f64| 0.4 * ((x - 6.0) / 1.6).ceil().clamp(0.0, 5.0);
    let down = |x: f64| -0.25 * (x.clamp(6.0, 14.0) - 6.0);
    let up = "yol (0,0,0) (6,0,0) (14,2,0) (20,2,0)";
    let cases: [(String, &dyn Fn(f64) -> f64); 8] = [
        ("yürü (20,0,0), 0..8".into(), &flat),
        ("tırıs (20,0,0), 0..6".into(), &flat),
        ("koş (20,0,0), 0..4".into(), &flat),
        (format!("yürü {up}, 0..8"), &ramp),
        (format!("koş {up}, 0..4"), &ramp),
        (
            "yürü yol (0,0,0) (6,0,0) (14,-2,0) (20,-2,0), 0..8".into(),
            &down,
        ),
        (format!("yürü {up}, 0..10, basamak=0.4"), &stairs),
        (format!("tırıs {up}, 0..8, basamak=0.4"), &stairs),
    ];
    for (line, ground) in cases {
        let n = 1600;
        let p = Played::of(&beast(), &format!("{BEAST}govde: {line}"), n);
        for foot in FEET {
            let mut planted = 0;
            for i in 0..=n {
                let w = p.at(i, foot, HOOF);
                let floor = ground(w[0]);
                assert!(
                    w[1] > floor - 0.03,
                    "{line} #{i}: {foot} in the ground {w:?} < {floor}"
                );
                if i > 0 {
                    let step = len(sub(w, p.at(i - 1, foot, HOOF)));
                    assert!(step < 0.2, "{line} #{i}: {foot} jumps {step}");
                    if step < 1e-6 {
                        planted += 1;
                        assert!(
                            (w[1] - floor).abs() < 1e-3,
                            "{line} #{i}: {foot} stands at {w:?}, not {floor}"
                        );
                    }
                }
            }
            let least = if line.starts_with("koş") {
                0.2
            } else if line.starts_with('t') {
                0.35
            } else {
                0.5
            };
            assert!(
                planted as f64 > least * n as f64,
                "{line}: {foot} planted {planted}"
            );
        }
        // The back is level on the flat and follows the hill; it ends standing at the goal.
        let end = p.at(n, "govde", [0.0; 3]);
        assert!(
            close(end, [20.0, ground(20.0) + 2.4, 0.0]),
            "{line}: {end:?}"
        );
        let tilt = |i: usize| {
            let d = sub(
                p.at(i, "govde", [2.0, 0.0, 0.0]),
                p.at(i, "govde", [-2.0, 0.0, 0.0]),
            );
            d[1] / d[0]
        };
        if line.starts_with("yürü") {
            let middle = (0..=n)
                .filter(|&i| (9.0..11.0).contains(&p.at(i, "govde", [0.0; 3])[0]))
                .map(tilt);
            let (sum, count) = middle.fold((0.0, 0.0), |(s, c), t| (s + t, c + 1.0));
            let want = (ground(12.0) - ground(8.0)) / 4.0;
            assert!(
                (sum / count - want).abs() < 0.08,
                "{line}: tilt {}",
                sum / count
            );
        }
    }
}

#[test]
fn beast_gaits_have_their_footfalls_and_loop_in_place() {
    for (verb, seconds) in [("yürü", 1.1), ("tırıs", 0.62), ("koş", 0.48)] {
        let n = 480;
        let p = Played::of(&beast(), &format!("{BEAST}govde: {verb}"), n);
        assert!((p.seconds - seconds).abs() < 1e-9, "{verb}");
        // One stride, the end the same as the start, in speed as well.
        for part in ["govde", "kafa", "kuyruk", "lfa", "rha"] {
            let at = |i: usize| p.at(i, part, HOOF);
            assert!(close(at(0), at(n)), "{verb} {part}");
            let (go, stop) = (sub(at(1), at(0)), sub(at(n), at(n - 1)));
            assert!(len(sub(go, stop)) < 0.01, "{verb} {part}: {go:?} {stop:?}");
        }
        let down =
            |i: usize| -> Vec<bool> { FEET.iter().map(|f| p.at(i, f, HOOF)[1] < 0.02).collect() };
        let count = |i: usize| down(i).iter().filter(|d| **d).count();
        let most = (0..n).map(count).max().unwrap();
        let least = (0..n).map(count).min().unwrap();
        match verb {
            // Always two or three feet down.
            "yürü" => assert!(least >= 2 && most == 3, "{least} {most}"),
            // Diagonal pairs together.
            "tırıs" => {
                let pairs = (0..n).filter(|&i| {
                    let d = down(i);
                    d[0] == d[3] && d[1] == d[2]
                });
                assert!(pairs.count() > n * 9 / 10 && most == 2);
            }
            // A moment with all four in the air.
            _ => assert!(least == 0 && most <= 2, "{least} {most}"),
        }
    }
    // In place for as long as asked: whole strides.
    let p = Played::of(&beast(), &format!("{BEAST}süre 3\ngovde: tırıs"), 300);
    assert!(close(p.at(0, "lfa", HOOF), p.at(300, "lfa", HOOF)));
    assert!(close(p.at(0, "lfa", HOOF), p.at(60, "lfa", HOOF)));
}

#[test]
fn every_beast_move_is_smooth_stays_above_the_floor_and_comes_back() {
    for a in kimilti::beast::ACTIONS {
        let verb = a.names[0];
        let n = 400;
        let way = if a.travel { " (4,0,0)" } else { "" };
        let p = Played::of(&beast(), &format!("{BEAST}govde: {verb}{way}"), n);
        assert!((p.seconds - a.seconds).abs() < 1e-9, "{verb}");
        let mut moved = 0.0f64;
        for i in 0..=n {
            for part in &p.names {
                let w = p.at(i, part, HOOF);
                assert!(w[1] > -0.08, "{verb} #{i}: {part} in the floor {w:?}");
                if i > 0 {
                    let speed = len(sub(w, p.at(i - 1, part, HOOF))) * n as f64 / p.seconds;
                    assert!(speed < 40.0, "{verb} #{i}: {part} jumps, {speed}/s");
                }
                moved = moved.max(len(sub(w, p.at(0, part, HOOF))));
            }
            // Hind feet stay where they are in all but the leap and the fall.
            if !a.travel && !a.stays() {
                for foot in ["lha", "rha"] {
                    let d = len(sub(p.at(i, foot, HOOF), p.at(0, foot, HOOF)));
                    assert!(d < 0.03, "{verb} #{i}: {foot} slides {d}");
                }
            }
        }
        assert!(moved > 0.15, "{verb} moves {moved}");
        for part in &p.names {
            let d = sub(p.at(n, part, HOOF), p.at(0, part, HOOF));
            if a.stays() {
                assert!(p.at(n, "govde", [0.0; 3])[1] < 0.8, "lies on its side");
            } else {
                let far = if a.travel { 4.0 } else { 0.0 };
                assert!(close(d, [far, 0.0, 0.0]), "{verb}: {part} off by {d:?}");
            }
        }
    }
    // Rearing lifts the shoulders high above the hips.
    let p = Played::of(&beast(), &format!("{BEAST}govde: şahlan"), 100);
    let (s, h) = (
        p.at(50, "govde", [2.0, 0.0, 0.0]),
        p.at(50, "govde", [-2.0, 0.0, 0.0]),
    );
    assert!(s[1] - h[1] > 2.5, "{s:?} {h:?}");
}

#[test]
fn beast_words_and_errors() {
    for (src, want) in [
        ("govde: şahlan", "four-legged"),
        ("govde: tırıs", "four-legged"),
        ("figür govde: ön-bacaklar=a b\ngovde: yürü", "arka-bacaklar"),
        (
            "figür govde: ön-bacaklar=a b, arka-bacaklar=c d\ngovde: savur",
            "it can: yürü, tırıs, koş",
        ),
        (
            "figür govde: ön-bacaklar=a b, arka-bacaklar=c d\ngovde: yuvarlan (1,0,0)",
            "cannot do",
        ),
    ] {
        let e = parse(src).unwrap_err();
        assert!(e.contains(want) && e.starts_with("line "), "{src}: {e}");
    }
    let tr = parse(&format!("{BEAST}govde: saldır\ngovde: koş (4,0,0), 1..2")).unwrap();
    let en = parse("figure govde: front-legs=lf rf, front-knees=lfa rfa, hind-legs=lh rh, hind-knees=lha rha, neck=boyun, head=kafa, tail=kuyruk\ngovde: bite\ngovde: run (4,0,0), 1..2").unwrap();
    assert_eq!(tr.motions[1].kind, en.motions[1].kind);
    assert_eq!(tr.motions[0].end, en.motions[0].end);
    // On a figure with two legs the same word is a punch.
    let s = parse(&format!("{FIGURE}govde: saldır")).unwrap();
    assert!(
        matches!(&s.motions[0].kind, Kind::Act(a) if kimilti::act::ACTIONS[a.action].names[0] == "vur")
    );
    // Legs in one piece cannot bend: say so.
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let stiff = BEAST.replace("ön-dizler=lfa rfa, ", "");
    let g = animate(&beast(), &format!("{stiff}govde: yürü (4,0,0)"), &opts).unwrap();
    let w = g.report.warnings.join(" ");
    assert!(
        w.contains("ön-dizler=") && !w.contains("arka-dizler="),
        "{w}"
    );
    // Steps longer than the legs are pointed out.
    let g = animate(
        &beast(),
        &format!("{BEAST}govde: yürü (40,0,0), 0..4, adım=1"),
        &Options {
            frames: 0,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(g
        .report
        .warnings
        .join(" ")
        .contains("too long for the legs"));
}

/// A one-piece figure with a skeleton, made as most are: arms straight out to the sides, facing
/// +Z, bones named as Mixamo does, under an armature lying on its back at a hundredth of the size.
/// Its left is +X. Boxes of flesh hang on the bones.
fn skeleton(prefix: &str) -> Vec<u8> {
    rigged(&body_bones(prefix))
}

fn body_bones(prefix: &str) -> Vec<Bone> {
    // Name, parent, joint (metres), and the middle and size of its flesh.
    type Bone = (&'static str, Option<usize>, V3, V3, V3);
    let bones: [Bone; 17] = [
        (
            "Hips",
            None,
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.3, 0.2, 0.2],
        ),
        (
            "Spine",
            Some(0),
            [0.0, 1.1, 0.0],
            [0.0, 1.3, 0.0],
            [0.35, 0.4, 0.2],
        ),
        (
            "Neck",
            Some(1),
            [0.0, 1.5, 0.0],
            [0.0, 1.52, 0.0],
            [0.1, 0.06, 0.1],
        ),
        (
            "Head",
            Some(2),
            [0.0, 1.55, 0.0],
            [0.0, 1.68, 0.0],
            [0.2, 0.25, 0.2],
        ),
        (
            "LeftShoulder",
            Some(1),
            [0.05, 1.45, 0.0],
            [0.1, 1.45, 0.0],
            [0.1, 0.1, 0.1],
        ),
        (
            "LeftArm",
            Some(4),
            [0.2, 1.45, 0.0],
            [0.33, 1.45, 0.0],
            [0.26, 0.1, 0.1],
        ),
        (
            "LeftForeArm",
            Some(5),
            [0.46, 1.45, 0.0],
            [0.58, 1.45, 0.0],
            [0.24, 0.08, 0.08],
        ),
        (
            "LeftHand",
            Some(6),
            [0.7, 1.45, 0.0],
            [0.77, 1.45, 0.0],
            [0.14, 0.04, 0.08],
        ),
        (
            "RightShoulder",
            Some(1),
            [-0.05, 1.45, 0.0],
            [-0.1, 1.45, 0.0],
            [0.1, 0.1, 0.1],
        ),
        (
            "RightArm",
            Some(8),
            [-0.2, 1.45, 0.0],
            [-0.33, 1.45, 0.0],
            [0.26, 0.1, 0.1],
        ),
        (
            "RightForeArm",
            Some(9),
            [-0.46, 1.45, 0.0],
            [-0.58, 1.45, 0.0],
            [0.24, 0.08, 0.08],
        ),
        (
            "LeftUpLeg",
            Some(0),
            [0.1, 0.92, 0.0],
            [0.1, 0.7, 0.0],
            [0.14, 0.44, 0.14],
        ),
        (
            "LeftLeg",
            Some(11),
            [0.1, 0.5, 0.01],
            [0.1, 0.3, 0.0],
            [0.12, 0.4, 0.12],
        ),
        (
            "LeftFoot",
            Some(12),
            [0.1, 0.08, 0.0],
            [0.1, 0.04, 0.06],
            [0.1, 0.08, 0.24],
        ),
        (
            "RightUpLeg",
            Some(0),
            [-0.1, 0.92, 0.0],
            [-0.1, 0.7, 0.0],
            [0.14, 0.44, 0.14],
        ),
        (
            "RightLeg",
            Some(14),
            [-0.1, 0.5, 0.01],
            [-0.1, 0.3, 0.0],
            [0.12, 0.4, 0.12],
        ),
        (
            "RightFoot",
            Some(15),
            [-0.1, 0.08, 0.0],
            [-0.1, 0.04, 0.06],
            [0.1, 0.08, 0.24],
        ),
    ];
    bones
        .map(|(n, p, at, mid, size)| (format!("{prefix}{n}"), p, at, mid, size))
        .to_vec()
}

/// A bone: its name, the one it hangs from, its joint, and the middle and size of its flesh.
type Bone = (String, Option<usize>, V3, V3, V3);

/// A skinned file of boxes with these bones, as Blender writes them: centimetres, Z up.
fn rigged(bones: &[Bone]) -> Vec<u8> {
    let mut g = Glb {
        json: json!({"asset": {"version": "2.0", "generator": "test"}}),
        bin: Vec::new(),
    };
    let lying = q_axis_angle([1.0, 0.0, 0.0], -90.0);
    let armature = m_trs([0.0; 3], lying, [0.01; 3]);
    let place = |p: V3| m_trs(p, lying, [0.01; 3]);
    let (mut pos, mut joint, mut weight, mut ibm) = (vec![], vec![], vec![], vec![]);
    let roots: Vec<usize> = (0..bones.len())
        .filter(|&k| bones[k].1.is_none())
        .map(|k| k + 2)
        .collect();
    let mut nodes = vec![
        json!({"name": "Armature", "rotation": lying, "scale": [0.01, 0.01, 0.01], "children": roots}),
        json!({"name": "Body", "mesh": 0, "skin": 0}),
    ];
    for (i, (name, parent, at, middle, size)) in bones.iter().enumerate() {
        let up = parent.map_or(armature, |p| place(bones[p].2));
        let (t, r, s) = m_decompose(&m_mul(&m_inverse(&up).unwrap(), &place(*at)));
        let kids: Vec<usize> = (0..bones.len())
            .filter(|&k| bones[k].1 == Some(i))
            .map(|k| k + 2)
            .collect();
        let mut n = json!({"name": name, "translation": t, "rotation": r, "scale": s});
        if !kids.is_empty() {
            n["children"] = json!(kids);
        }
        nodes.push(n);
        ibm.extend(m_inverse(&place(*at)).unwrap().map(|v| v as f32));
        for c in [0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5, 0, 4, 5, 0, 5, 1] {
            for k in 0..3 {
                pos.push((middle[k] + ((c >> k & 1) as f64 - 0.5) * size[k]) as f32);
            }
            joint.extend([i as f32, 0.0, 0.0, 0.0]);
            weight.extend([1.0f32, 0.0, 0.0, 0.0]);
        }
    }
    let p = g.push_floats(&pos, "VEC3", true);
    let j = g.push_floats(&joint, "VEC4", false);
    let w = g.push_floats(&weight, "VEC4", false);
    let b = g.push_floats(&ibm, "MAT4", false);
    g.json["meshes"] =
        json!([{"primitives": [{"attributes": {"POSITION": p, "JOINTS_0": j, "WEIGHTS_0": w}}]}]);
    g.json["skins"] =
        json!([{"joints": (2..bones.len() + 2).collect::<Vec<_>>(), "inverseBindMatrices": b}]);
    g.json["nodes"] = json!(nodes);
    g.json["scenes"] = json!([{"nodes": [0, 1]}]);
    g.to_bytes()
}

/// Plays the last animation of a written file: every node's place, `n + 1` times.
fn replay(bytes: &[u8], n: usize) -> (Vec<String>, Vec<Vec<M4>>) {
    let g = Glb::parse(bytes).unwrap();
    let nodes = g.nodes().unwrap();
    let anims = g.json["animations"].as_array().unwrap();
    let a = anims.last().unwrap();
    type Track = (usize, String, Vec<f64>, Vec<f64>);
    let tracks: Vec<Track> = a["channels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let s = &a["samplers"][c["sampler"].as_u64().unwrap() as usize];
            let path = c["target"]["path"].as_str().unwrap().to_string();
            let wide = if path == "rotation" { 4 } else { 3 };
            let read = |v: &Value, k| g.accessor_f32(v.as_u64().unwrap() as usize, k).unwrap();
            let node = c["target"]["node"].as_u64().unwrap() as usize;
            (node, path, read(&s["input"], 1), read(&s["output"], wide))
        })
        .collect();
    let end = tracks
        .iter()
        .map(|t| *t.2.last().unwrap())
        .fold(0.0, f64::max);
    let frames = (0..=n)
        .map(|i| {
            let t = end * i as f64 / n as f64;
            let mut local: Vec<(V3, Q, V3)> = nodes.iter().map(|n| (n.t, n.r, n.s)).collect();
            for (node, path, times, v) in &tracks {
                let k = times.partition_point(|&x| x <= t).clamp(1, times.len() - 1) - 1;
                let u = ((t - times[k]) / (times[k + 1] - times[k])).clamp(0.0, 1.0);
                let v3 = |k: usize| [v[3 * k], v[3 * k + 1], v[3 * k + 2]];
                let v4 = |k: usize| [v[4 * k], v[4 * k + 1], v[4 * k + 2], v[4 * k + 3]];
                match path.as_str() {
                    "translation" => local[*node].0 = lerp(v3(k), v3(k + 1), u),
                    "rotation" => local[*node].1 = q_lerp(v4(k), v4(k + 1), u),
                    _ => local[*node].2 = lerp(v3(k), v3(k + 1), u),
                }
            }
            (0..nodes.len())
                .map(|i| {
                    let m = |i: usize| m_trs(local[i].0, local[i].1, local[i].2);
                    let mut w = m(i);
                    let mut p = nodes[i].parent;
                    while let Some(j) = p {
                        w = m_mul(&m(j), &w);
                        p = nodes[j].parent;
                    }
                    w
                })
                .collect()
        })
        .collect();
    (nodes.into_iter().map(|n| n.name).collect(), frames)
}

#[test]
fn skeletons_play_the_moves() {
    let glb = skeleton("mixamorig:");
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let play = |line: &str, n: usize| {
        let out = animate(&glb, &format!("figür adam: otomatik\nadam: {line}"), &opts).unwrap();
        assert!(
            out.report.warnings.is_empty(),
            "{line}: {:?}",
            out.report.warnings
        );
        let (names, frames) = replay(&out.glb, n);
        move |i: usize, bone: &str, p: V3| {
            let k = names
                .iter()
                .position(|n| n.ends_with(&format!(":{bone}")))
                .unwrap();
            m_point(&frames[i][k], p)
        }
    };
    let o = [0.0; 3];
    let length = |a: V3, b: V3| len(sub(a, b));
    for a in kimilti::act::ACTIONS.iter().filter(|a| {
        !a.reaches
            && !a.walls
            && !a.covers
            && ![
                "el-sik", "cak", "kaldir", "sendele", "ok-at", "bin", "binili", "attan-in", "tut",
                "birak", "bicakla", "surukle", "suruklen", "kurtar", "kurtaril", "timar", "yemle",
                "yedek", "ver", "pas", "durdur",
            ]
            .contains(&a.names[0])
    }) {
        let at = play(a.names[0], 120);
        for i in 0..=120 {
            // Bones keep their lengths.
            for (a, b, l) in [
                ("LeftUpLeg", "LeftLeg", 0.4201),
                ("LeftLeg", "LeftFoot", 0.4201),
                ("RightArm", "RightForeArm", 0.26),
                ("Hips", "Spine", 0.1),
            ] {
                assert!(
                    (length(at(i, a, o), at(i, b, o)) - l).abs() < 1e-3,
                    "{a} {b}"
                );
            }
        }
        if a.steps.is_some() {
            // Goes on as it began.
            for bone in ["Head", "LeftHand", "RightForeArm", "LeftFoot", "RightFoot"] {
                let (b, e) = (at(0, bone, o), at(120, bone, o));
                assert!(length(b, e) < 1e-3, "{}: {bone} {b:?} {e:?}", a.names[0]);
            }
            continue;
        }
        // It starts with its arms down at its sides, whatever pose it was made in (but for the
        // ones that start lying down or sitting).
        if ["oturmus", "comelik", "yatik", "yarali"].contains(&a.names[0]) {
            continue;
        }
        let starts = if ["kalk", "dogrul"].contains(&a.names[0]) {
            120
        } else {
            0
        };
        let (shoulder, hand) = (at(starts, "LeftArm", o), at(starts, "LeftHand", o));
        assert!(
            shoulder[1] - hand[1] > 0.48 && hand[0] - shoulder[0] < 0.08,
            "{hand:?}"
        );
        let standing = at(120, "Head", o)[1];
        // A dive ends in the water, as far down as the script says.
        assert!(
            if a.floats {
                standing < 1.2
            } else if a.stays() {
                standing < if a.sits { 1.25 } else { 0.5 }
            } else {
                (standing - 1.55).abs() < 1e-3
            },
            "{standing}"
        );
    }
    // Goes the way it faces (+Z): the fist out in front, the fall backwards.
    let at = play("vur", 100);
    let reach = (0..=100)
        .map(|i| at(i, "RightForeArm", o)[2])
        .fold(0.0, f64::max);
    assert!(reach > 0.2, "{reach}");
    assert!(play("öl", 100)(100, "Head", o)[2] < -0.5);
    // Walks with each foot still and level while it stands, on the flat and up stairs.
    for (line, top) in [
        ("yürü (0,0,4), 0..5", 0.0),
        (
            "yürü yol (0,0,0) (0,0,1) (0,0.9,2.5) (0,0.9,4), 0..6, basamak=0.18",
            0.9,
        ),
    ] {
        let n = 2400;
        let at = play(line, n);
        let mut still = 0;
        for i in 1..=n {
            for foot in ["LeftFoot", "RightFoot"] {
                let (a, b) = (at(i - 1, foot, o), at(i, foot, o));
                // Slower than 6 cm/s (between the file's 30 poses a second a foot drifts a hair).
                if length(a, b) < 1.2e-4 {
                    still += 1;
                    let toe = sub(at(i, foot, [0.0, -20.0, 0.0]), b);
                    assert!(toe[1].abs() < 0.015, "{line} #{i}: {foot} tips {toe:?}");
                }
                assert!(b[1] > 0.07, "{line} #{i}: {foot} sinks to {b:?}");
            }
        }
        assert!(still > n, "{line}: stood still {still} of {}", 2 * n);
        let end = at(n, "Hips", o);
        assert!(length(end, [0.0, 1.0 + top, 4.0]) < 1e-3, "{end:?}");
    }
}

/// Where a bone of the test skeleton is, `n + 1` times over the script.
fn bones(script: &str, n: usize) -> impl Fn(usize, &str) -> V3 {
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let out = animate(
        &skeleton("mixamorig:"),
        &format!("figür adam: otomatik\n{script}"),
        &opts,
    )
    .unwrap();
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
    let (names, frames) = replay(&out.glb, n);
    move |i, bone| {
        // It has no bone for its right hand: that is the end of its forearm.
        let (bone, p) = match bone {
            "RightHand" => ("RightForeArm", [-24.0, 0.0, 0.0]),
            _ => (bone, [0.0; 3]),
        };
        let k = names
            .iter()
            .position(|n| n.ends_with(&format!(":{bone}")))
            .unwrap();
        m_point(&frames[i][k], p)
    }
}

#[test]
fn steps_back_and_aside_keep_planted_feet_and_the_way_it_faces() {
    let n = 2000;
    for (line, to) in [
        ("gerile 2", [0.0, 0.0, -2.0]),
        ("yanla 2", [-2.0, 0.0, 0.0]),
        ("it 2", [0.0, 0.0, 2.0]),
        ("pull 2", [0.0, 0.0, -2.0]),
        ("sinsi 2", [0.0, 0.0, 2.0]),
        ("strafe 2, left", [2.0, 0.0, 0.0]),
    ] {
        let at = bones(&format!("adam: {line}"), n);
        let (from, end) = (at(0, "Hips"), at(n, "Hips"));
        assert!(len(sub(sub(end, from), to)) < 1e-3, "{line}: {end:?}");
        let mut still = 0;
        for i in 1..=n {
            let (l, r) = (at(i, "LeftArm"), at(i, "RightArm"));
            assert!(l[0] - r[0] > 0.2 && (l[2] - r[2]).abs() < 0.08, "{line}");
            let mut planted = 0;
            for foot in ["LeftFoot", "RightFoot"] {
                let (a, b) = (at(i - 1, foot), at(i, foot));
                planted += usize::from(len(sub(a, b)) < 1.5e-4);
                assert!(b[1] > 0.07, "{line} #{i}: {foot} sinks to {b:?}");
            }
            still += usize::from(planted > 0);
        }
        assert!(still > n * 9 / 10, "{line}: {still} of {n}");
    }
    // On the way the figure faces, after a turn too.
    let at = bones("adam: yürü (3,0,0), 0..2\nadam: gerile 2, 2..4, devam", 10);
    let moved = sub(at(10, "Hips"), at(0, "Hips"));
    assert!(
        (moved[0] - 1.0).abs() < 1e-2 && moved[2].abs() < 1e-2,
        "{moved:?}"
    );
}

#[test]
fn climbs_hand_over_hand() {
    let n = 1000;
    let at = bones("adam: tırman 3", n);
    assert!((at(n, "Hips")[1] - at(0, "Hips")[1] - 3.0).abs() < 1e-3);
    for i in n / 4..n * 3 / 4 {
        // Always holding on by a hand and a foot at least.
        for pair in [["LeftHand", "RightHand"], ["LeftFoot", "RightFoot"]] {
            let slow = pair
                .iter()
                .map(|b| len(sub(at(i, b), at(i - 1, b))))
                .fold(f64::MAX, f64::min);
            assert!(slow < 5e-4, "#{i}: {pair:?} {slow}");
        }
    }
}

#[test]
fn swims_lying_down() {
    let at = bones("adam: yüz 3", 400);
    assert!((at(400, "Hips")[2] - at(0, "Hips")[2] - 3.0).abs() < 1e-2);
    for i in 0..=400 {
        let (head, hips) = (at(i, "Head"), at(i, "Hips"));
        assert!(head[2] - hips[2] > 0.4 && head[1] - hips[1] < 0.25);
    }
}

#[test]
fn aims_for_as_long_as_told_and_on_the_move() {
    // Longer: up and down as fast as ever, steady in between.
    let at = bones("adam: nişan-al, 0..6", 600);
    let hand = |i| at(i, "RightHand");
    let up = sub(hand(300), at(300, "RightArm"));
    assert!(up[2] > 0.4 && up[1].abs() < 0.1, "{up:?}");
    for i in 35..565 {
        assert!(len(sub(hand(i), hand(300))) < 5e-3, "#{i}");
    }
    assert!(hand(0)[2] < 0.15 && hand(600)[2] < 0.15);
    // While walking or stepping aside the legs do as they did.
    for go in ["yürü (0,0,3), 0..4", "yanla 2, 0..4", "gerile 2, 0..4"] {
        let plain = bones(&format!("adam: {go}"), 200);
        let both = bones(&format!("adam: {go}\nadam: nişan-al, 1..3"), 200);
        for i in 0..=200 {
            for foot in ["LeftFoot", "RightFoot"] {
                let off = len(sub(plain(i, foot), both(i, foot)));
                assert!(off < 5e-3, "{go} #{i}: {foot} {off}");
            }
        }
        let up = sub(both(100, "RightHand"), both(100, "RightArm"));
        assert!(up[2] > 0.4, "{go}: {up:?}");
    }
}

#[test]
fn shoots_as_many_times_as_told() {
    let kicks = |script: &str, seconds: f64| {
        let n = 1200;
        let at = bones(script, n);
        // The gun hand goes up with each shot and comes back.
        let high = |i: usize| at(i, "RightHand")[1] - at(i, "RightArm")[1];
        let mut times = Vec::new();
        for i in 1..n {
            let h = high(i);
            if h > 0.05 && h > high(i - 1) && h >= high(i + 1) {
                times.push(i as f64 / n as f64 * seconds);
            }
        }
        assert!(at(0, "RightHand")[1] < 1.1 && at(n, "RightHand")[1] < 1.1);
        times
    };
    assert_eq!(kicks("adam: ateş", 0.9).len(), 1);
    let four = parse("figür a: kollar=b c\na: ateş 4").unwrap();
    assert!((four.motions[0].end.unwrap() - 1.71).abs() < 1e-9);
    let t = kicks("adam: ateş 4", 0.9 + 3.0 * 0.27);
    assert_eq!(t.len(), 4, "{t:?}");
    assert!(
        t.windows(2).all(|w| (w[1] - w[0] - 0.27).abs() < 0.05),
        "{t:?}"
    );
    // With more time it aims for longer first.
    let t = kicks("adam: ateş 2, 0..3", 3.0);
    assert!(t.len() == 2 && t[0] > 1.9, "{t:?}");
    for src in ["govde: ateş 0", "govde: ateş 1.5", "govde: shoot (1,0,0)"] {
        assert!(parse(src).unwrap_err().contains("number of times"));
    }
}

#[test]
fn rolls_and_leaps_on_the_spot_for_a_game_that_moves_the_figure() {
    let far = |line: &str| {
        let at = bones(&format!("adam: {line}"), 90);
        let o = at(0, "Hips");
        let off = |i: usize| (at(i, "Hips")[0] - o[0]).hypot(at(i, "Hips")[2] - o[2]);
        let most = (0..=90).map(off).fold(0.0, f64::max);
        let high = (0..=90).map(|i| at(i, "Hips")[1]).fold(0.0, f64::max);
        (most, off(90), high)
    };
    let (_, end, _) = far("yuvarlan");
    assert!(end > 1.5, "{end}");
    for line in ["yuvarlan, yerinde", "roll, in-place"] {
        let (most, end, _) = far(line);
        assert!(end < 1e-6 && most < 0.5, "{line}: {most} {end}");
    }
    let (_, end, high) = far("atla, yerinde");
    assert!(end < 1e-6 && high > 1.3, "{end} {high}");
    for src in ["a: yuvarlan (2,0,0), yerinde", "a: gerile 2, in-place"] {
        assert!(parse(src).unwrap_err().contains("goes nowhere"), "{src}");
    }
}

#[test]
fn gets_up_from_where_it_fell() {
    for side in ["", ", sol"] {
        let fell = bones(&format!("adam: öl{side}"), 100);
        let up = bones(&format!("adam: doğrul{side}"), 400);
        let all = [
            "Hips",
            "Head",
            "LeftHand",
            "RightHand",
            "LeftFoot",
            "RightFoot",
        ];
        for b in all {
            let off = len(sub(fell(100, b), up(0, b)));
            assert!(off < 1e-3, "{side} {b}: {off}");
            // No jolt on the way (the file has 30 poses a second, 2 s long).
            for i in 1..=400 {
                let step = len(sub(up(i, b), up(i - 1, b)));
                assert!(step < 0.03, "{side} {b} #{i}: {step}");
                assert!(up(i, b)[1] > -0.02, "{side} {b} #{i} under the floor");
            }
        }
        assert!((up(400, "Head")[1] - 1.55).abs() < 1e-3);
    }
}

#[test]
fn stands_up_from_wherever_it_is() {
    // After a fall `kalk` is `doğrul`; after sitting, or by itself, it is from the seat.
    let glb = |s: &str| {
        let src = format!("{FIGURE}{s}");
        animate(&figure(), &src, &Options::default()).unwrap().glb
    };
    let fell = |up: &str| glb(&format!("govde: öl, 0..1.4\ngovde: {up}, 1.4..3.4, devam"));
    assert!(fell("kalk") == fell("doğrul"));
    assert!(glb("govde: kalk") != glb("govde: doğrul"));
    let sat = |up: &str| {
        glb(&format!(
            "govde: öl, 0..1\ngovde: otur, 1..3\ngovde: {up}, 3..4"
        ))
    };
    assert!(sat("kalk") != sat("doğrul"));
}

#[test]
fn sits_as_high_as_its_knees_for_as_long_as_told() {
    let at = bones("adam: otur, 0..8", 800);
    let knee = at(0, "LeftLeg")[1];
    for i in 100..700 {
        let hips = at(i, "Hips");
        let above = at(i, "LeftUpLeg")[1] - knee;
        assert!(above.abs() < 0.08, "#{i}: {above}");
        assert!(hips[2] < -0.3, "on a seat behind it: {hips:?}");
        for foot in ["LeftFoot", "RightFoot"] {
            assert!(len(sub(at(i, foot), at(0, foot))) < 5e-3, "#{i} {foot}");
        }
    }
}

#[test]
fn carries_while_walking_and_drinks_while_sitting() {
    let plain = bones("süre 2\nadam: yürü", 200);
    let both = bones("süre 2\nadam: yürü\nadam: kucakla, 0.2..1.8", 200);
    for i in 0..=200 {
        for foot in ["LeftFoot", "RightFoot"] {
            assert!(len(sub(plain(i, foot), both(i, foot))) < 5e-3, "#{i}");
        }
    }
    for hand in ["LeftHand", "RightHand"] {
        assert!(sub(both(100, hand), both(100, "Hips"))[2] > 0.25, "{hand}");
    }
    let at = bones("adam: otur, 0..4\nadam: iç, 1..3", 400);
    let reach = len(sub(at(200, "RightHand"), at(200, "Head")));
    assert!(reach < 0.35, "hand at the mouth: {reach}");
    assert!(at(200, "Hips")[1] < 0.65, "still sitting");
}

/// A clip by itself: its name, its `extras.kimilti`, the nodes, and where each is in every frame.
type Clip = (String, Value, Vec<String>, Vec<Vec<M4>>);

fn clips(glb: &[u8], script: &str, n: usize) -> Vec<Clip> {
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let out = animate(glb, script, &opts).unwrap();
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
    let whole = Glb::parse(&out.glb).unwrap();
    let all = whole.json["animations"].as_array().unwrap().clone();
    all.into_iter()
        .map(|a| {
            let mut one = Glb::parse(&out.glb).unwrap();
            let (name, facts) = (a["name"].clone(), a["extras"]["kimilti"].clone());
            one.json["animations"] = Value::Array(vec![a]);
            let (names, frames) = replay(&one.to_bytes(), n);
            (name.as_str().unwrap().into(), facts, names, frames)
        })
        .collect()
}

#[test]
fn sits_breathes_and_stands_up_as_one() {
    let src = |how: &str| {
        format!(
            "figür adam: otomatik\nklip bekle, döngü\nsüre 3\nadam: bekle\n\
             klip yürü, döngü\nadam: yürü\nklip otur\nadam: otur{how}\n\
             klip oturmuş, döngü\nadam: otur{how}, döngü\nklip kalk\nadam: kalk{how}\n"
        )
    };
    let turkish = animate(
        &skeleton("mixamorig:"),
        &src(", yükseklik=0.45"),
        &Options::default(),
    );
    let english = animate(
        &skeleton("mixamorig:"),
        &src(", height=0.45")
            .replace("adam: otur", "adam: sit")
            .replace("adam: kalk", "adam: stand-up")
            .replace(", döngü", ", loop"),
        &Options::default(),
    );
    assert!(
        turkish.unwrap().glb == english.unwrap().glb,
        "the same in both languages"
    );
    for (how, seat) in [
        (", yükseklik=0.45", 0.45),
        ("", 0.45),
        (", yükseklik=0.3, sol", 0.3),
        (", yükseklik=0", 0.0),
    ] {
        let n = 200;
        let all = clips(&skeleton("mixamorig:"), &src(how), n);
        let names: Vec<_> = all.iter().map(|c| c.0.as_str()).collect();
        assert_eq!(
            names,
            ["bekle_loop", "yürü_loop", "otur", "oturmuş_loop", "kalk"]
        );
        // Everything that is there at one moment: every joint and a point beside each.
        let pose = |c: usize, i: usize| -> Vec<V3> {
            all[c].3[i]
                .iter()
                .flat_map(|m| [m_point(m, [0.0; 3]), m_point(m, [5.0, 5.0, 0.0])])
                .collect()
        };
        let joint = |c: usize, i: usize, b: &str| {
            let k = all[c].2.iter().position(|x| x.ends_with(&format!(":{b}")));
            m_point(&all[c].3[i][k.unwrap()], [0.0; 3])
        };
        let off = |a: Vec<V3>, b: Vec<V3>| {
            let d = a.iter().zip(&b).map(|(a, b)| len(sub(*a, *b)));
            d.fold(0.0, f64::max)
        };
        // Each clip starts where the one before it ends.
        for (a, b, what) in [
            (pose(0, 0), pose(2, 0), "bekle - otur"),
            (pose(2, n), pose(3, 0), "otur - oturmuş"),
            (pose(3, n), pose(3, 0), "oturmuş - itself"),
            (pose(3, n), pose(4, 0), "oturmuş - kalk"),
            (pose(4, n), pose(0, 0), "kalk - bekle"),
        ] {
            let d = off(a, b);
            assert!(d < 0.01, "{how}: {what}: {d}");
        }
        let breath = (0..=n)
            .map(|i| len(sub(joint(3, i, "Head"), joint(3, 0, "Head"))))
            .fold(0.0, f64::max);
        assert!((0.003..0.1).contains(&breath), "{how}: breathes {breath}");
        for c in &all[2..] {
            assert_eq!(c.1["seat"], seat, "{how}");
            assert_eq!(c.1["speed"], 0.0);
        }
        assert!(all[0].1["seat"].is_null() && all[1].1["seat"].is_null());
        let hip = joint(2, n, "LeftUpLeg");
        if seat > 0.0 {
            assert!((hip[1] - seat).abs() < 0.01, "{how}: hips at {hip:?}");
            for c in 2..5 {
                for i in 0..=n {
                    for f in ["LeftFoot", "RightFoot"] {
                        let d = len(sub(joint(c, i, f), joint(0, 0, f)));
                        assert!(d < 5e-3, "{how}: clip {c} #{i}: {f} moves {d}");
                    }
                }
            }
            if seat > 0.4 {
                let knee = joint(2, n, "LeftLeg");
                let (thigh, shin) = (sub(hip, knee), sub(joint(2, n, "LeftFoot"), knee));
                let square = dot(thigh, shin) / (len(thigh) * len(shin));
                assert!(square.abs() < 0.2, "{how}: knee {square}");
            }
        } else {
            // Cross-legged: knees apart, one foot by the other.
            let (l, r) = (joint(2, n, "LeftLeg"), joint(2, n, "RightLeg"));
            assert!(
                hip[1] < 0.2 && (l[0] - r[0]).abs() > 0.5,
                "{hip:?} {l:?} {r:?}"
            );
            let feet = sub(joint(2, n, "LeftFoot"), joint(2, n, "RightFoot"));
            assert!(feet[0].abs() < 0.35, "{feet:?}");
        }
        // The end of the right forearm, which has no bone for its hand.
        let k = all[2].2.iter().position(|x| x.ends_with(":RightForeArm"));
        let right = m_point(&all[2].3[n][k.unwrap()], [-24.0, 0.0, 0.0]);
        for (hand, at, knee) in [
            ("left", joint(2, n, "LeftHand"), "LeftLeg"),
            ("right", right, "RightLeg"),
        ] {
            let d = len(sub(at, joint(2, n, knee)));
            assert!(d < 0.25, "{how}: {hand} off its knee by {d}");
        }
    }
    let e = |s: &str| {
        let src = format!("figür adam: otomatik\nadam: {s}");
        match animate(&skeleton("mixamorig:"), &src, &Options::default()) {
            Err(e) => e,
            Ok(_) => panic!("{s} is accepted"),
        }
    };
    assert!(e("otur, yükseklik=2").contains("cannot sit"));
    assert!(e("kalk, döngü").contains("only otur/sit"));
}

#[test]
fn clips_say_how_fast_their_feet_go() {
    // Any point of a foot that is on the ground, as it is played from the file.
    let script = "figür adam: otomatik\nklip yürü, döngü\nadam: yürü\nklip koş, loop\nadam: koş\n\
                  klip geri, döngü\nadam: gerile\nklip git\nadam: yürü (0,0,3)\nklip dur\nadam: bekle\n";
    let n = 3000;
    for (name, facts, names, frames) in clips(&skeleton("mixamorig:"), script, n) {
        assert_eq!(facts["loop"], name.ends_with("_loop"));
        assert_eq!(facts["front"], serde_json::json!([0.0, 0.0, 1.0]), "{name}");
        let speed = facts["speed"].as_f64().unwrap();
        if ["git", "dur"].contains(&name.as_str()) {
            assert_eq!(speed, 0.0, "{name}");
            assert_eq!(facts["step"].is_null(), name == "dur");
            continue;
        }
        let step = facts["step"].as_f64().unwrap();
        let k = |b: &str| names.iter().position(|x| x.ends_with(b)).unwrap();
        let feet = [k(":LeftFoot"), k(":RightFoot")];
        let sole = |i: usize, f: usize| m_point(&frames[i][feet[f]], [0.0; 3]);
        // Height of the foot's joint when it stands.
        let ground = 0.08;
        // How many strides the clip holds: how often a foot swings ahead past the body.
        let strides = (1..=n)
            .filter(|&i| (sole(i - 1, 1)[2] < 0.0) != (sole(i, 1)[2] < 0.0))
            .count() as f64
            / 2.0;
        let dt = strides * 2.0 * step / n as f64;
        // A foot on the ground goes the other way from the figure; one swinging ahead over it
        // does not count.
        let ahead = if name.starts_with("geri") { -1.0 } else { 1.0 };
        let (mut way, mut time) = (0.0, 0.0);
        for i in 1..=n {
            for f in 0..2 {
                let (a, b) = (sole(i - 1, f), sole(i, f));
                let back = (a[2] - b[2]) * ahead;
                if a[1].max(b[1]) < ground + 0.02 && back > 0.0 {
                    way += back;
                    time += dt;
                }
            }
        }
        let real = way / time;
        assert!(
            (speed / real - 1.0).abs() < 0.05,
            "{name}: says {speed}, goes {real}"
        );
    }
}

#[test]
fn a_walk_on_the_spot_has_no_seam() {
    // Both feet do the same, half a stride apart, and neither goes into the ground (0.08: the
    // height of the ankles), wherever the loop begins.
    let n = 1200;
    let src = "figür adam: otomatik\nklip a, döngü\nadam: yürü\nklip b, loop\nadam: run";
    for (name, _, names, frames) in clips(&skeleton("mixamorig:"), src, n) {
        let k = |b: &str| names.iter().position(|x| x.ends_with(b)).unwrap();
        let (l, r) = (k(":LeftFoot"), k(":RightFoot"));
        let at = |i: usize, f: usize| m_point(&frames[i % n][f], [0.0; 3]);
        let mut high = 0.0f64;
        for i in 0..n {
            let d = sub(at(i, l), at(i + n / 2, r));
            assert!(d[1].hypot(d[2]) < 0.025, "{name} #{i}: {d:?}");
            assert!(at(i, l)[1] > 0.08 - 0.012, "{name} #{i}: {:?}", at(i, l));
            high = high.max(at(i, l)[1]);
        }
        assert!(high > 0.15, "{name}: lifts its foot {high}");
    }
}

/// The figure made of cubes, with a crate, a stick and a ball lying before it.
fn with_things() -> Vec<u8> {
    with(&[
        ("kutu", [1.3, 0.0, 0.1], [0.8, 0.8, 0.8]),
        ("sopa", [1.2, 0.0, 1.4], [2.0, 0.1, 0.1]),
        ("top", [1.2, 0.0, 1.3], [0.4, 0.4, 0.4]),
    ])
}

/// The figure made of cubes and some boxes: name, lowest corner, size.
fn with(things: &[(&str, V3, V3)]) -> Vec<u8> {
    let mut g = Glb::parse(&figure()).unwrap();
    let mesh = g.json["nodes"][0]["mesh"].clone();
    for (name, t, s) in things {
        let nodes = g.json["nodes"].as_array_mut().unwrap();
        nodes.push(serde_json::json!({"name": name, "mesh": mesh, "translation": t, "scale": s}));
        let n = nodes.len() - 1;
        let roots = g.json["scenes"][0]["nodes"].as_array_mut().unwrap();
        roots.push(n.into());
    }
    g.to_bytes()
}

/// Where the point `p` of a thing is, as another sees it.
fn seen(p: &Played, i: usize, from: &str, part: &str, at: V3) -> V3 {
    let k = p.names.iter().position(|n| n == from).unwrap();
    m_point(&m_inverse(&p.frames[i][k]).unwrap(), p.at(i, part, at))
}

const MID: V3 = [0.5, 0.5, 0.5];

#[test]
fn takes_carries_and_puts_down_a_crate() {
    let src = format!(
        "{FIGURE}govde: tut kutu, 0..1.5\ngovde: yürü (4,0,0), 1.5..3.5, devam\n\
         govde: bırak kutu, 3.5..5, devam, yükseklik=0.5"
    );
    let n = 500; // a hundredth of a second each
    let p = Played::of(&with_things(), &src, n);
    let start = [1.7, 0.4, 0.5];
    for i in 0..=n {
        let at = p.at(i, "kutu", MID);
        if i <= 65 {
            assert!(close(at, start), "#{i}: nobody has it yet {at:?}");
        }
        if (66..430).contains(&i) {
            // Both hands on its sides.
            for arm in ["so", "ro"] {
                let hand = seen(&p, i, "kutu", arm, SOLE);
                let off: f64 = (0..3)
                    .map(|k| (hand[k] - hand[k].clamp(0.0, 1.0)).powi(2))
                    .sum();
                assert!(off.sqrt() * 0.8 < 0.25, "#{i}: {arm} off it {hand:?}");
            }
        }
        if (145..350).contains(&i) {
            let d = sub(
                seen(&p, i, "govde", "kutu", MID),
                seen(&p, 145, "govde", "kutu", MID),
            );
            assert!(len(d) < 0.01, "#{i}: carried still {d:?}");
        }
        if i > 0 {
            let step = len(sub(at, p.at(i - 1, "kutu", MID)));
            assert!(step < 0.09, "#{i}: jumps {step}");
        }
        for foot in ["sb", "rb"] {
            let d = len(sub(p.at(i, foot, SOLE), p.at(0, foot, SOLE)));
            assert!(i > 150 || d < 0.03, "#{i}: {foot} slides {d}");
        }
    }
    // On the table it was put on, the right way up and in front of the figure, and left there.
    let end = p.at(n, "kutu", MID);
    assert!(
        (end[1] - 0.9).abs() < 1e-6 && (end[2] - 0.5).abs() < 0.01,
        "{end:?}"
    );
    assert!((5.5..6.5).contains(&end[0]), "{end:?}");
    assert!(close(end, p.at(450, "kutu", MID)));
    let up = sub(p.at(n, "kutu", [0.5, 1.0, 0.5]), end);
    assert!(close(up, [0.0, 0.4, 0.0]), "{up:?}");
}

#[test]
fn a_stick_swings_with_the_hand_and_a_ball_flies() {
    let things = with_things();
    let src = format!("{FIGURE}govde: tut sopa\ngovde: savur, 1.5..2.4");
    let p = Played::of(&things, &src, 240);
    for i in 144..=240 {
        for q in [[0.0; 3], [1.0; 3]] {
            let d = len(sub(
                seen(&p, i, "ro", "sopa", q),
                seen(&p, 144, "ro", "sopa", q),
            ));
            assert!(d < 0.02, "#{i}: slips in the hand by {d}");
        }
    }
    let tip = |i: usize| p.at(i, "sopa", [1.0, 0.5, 0.5]);
    let most = (150..=240).map(|i| tip(i)[1]).fold(0.0, f64::max);
    assert!(most > 4.0, "swung overhead: {most}");
    // Thrown: up, over and down onto where it was sent; the clip waits for it to land.
    let src = format!("{FIGURE}govde: tut top\ngovde: fırlat top (9,0,1), 1.5..2.4");
    let p = Played::of(&things, &src, 400);
    assert!(p.seconds > 2.5, "{}", p.seconds);
    let end = p.at(400, "top", MID);
    assert!(close(end, [9.5, 0.2, 1.5]), "{end:?}");
    for i in 1..=400 {
        let step = len(sub(p.at(i, "top", MID), p.at(i - 1, "top", MID)));
        assert!(step < 0.4, "#{i}: jumps {step}");
    }
}

#[test]
fn things_in_hand_from_the_start() {
    let things = with_things();
    let opts = Options::default();
    // A walk with a crate loops; the same in English is the same file.
    let tr = format!(
        "{FIGURE}klip a, döngü\ngovde: tut kutu, elde\ngovde: yürü\nklip b\ngovde: bırak kutu"
    );
    let en = format!("{FIGURE}klip a, loop\ngovde: hold kutu, in-hand\ngovde: walk\nklip b\ngovde: put-down kutu");
    let (tr, en) = (
        animate(&things, &tr, &opts).unwrap(),
        animate(&things, &en, &opts).unwrap(),
    );
    assert!(tr.glb == en.glb);
    let walk = clips(
        &things,
        &format!("{FIGURE}klip a, döngü\ngovde: tut kutu, elde\ngovde: yürü"),
        60,
    );
    let (_, facts, names, frames) = &walk[0];
    assert!(facts["speed"].as_f64().unwrap() > 1.0, "{facts}");
    let k = names.iter().position(|n| n == "kutu").unwrap();
    assert!(m_point(&frames[0][k], MID)[1] > 2.0, "up in its arms");
    assert!(close(
        m_point(&frames[0][k], MID),
        m_point(&frames[60][k], MID)
    ));
    let e = |s: &str| match animate(&things, &format!("{FIGURE}govde: {s}"), &opts) {
        Err(e) => e,
        Ok(_) => panic!("{s} is accepted"),
    };
    for (src, want) in [
        ("tut", "name of a thing"),
        ("tut masa", "masa"),
        ("tut kafa", "part of the figure"),
        ("tut kutu\ngovde: tut kutu, 2..3", "already held"),
        ("tut kutu\ngovde: fırlat kutu, 2..3", "both hands"),
    ] {
        let got = e(src);
        assert!(got.contains(want), "{src}: {got}");
    }
    let far = animate(
        &things,
        &format!("{FIGURE}govde: yürü (-5,0,0), 0..2\ngovde: tut kutu, 2..4, devam"),
        &opts,
    );
    let far = far.unwrap().report.warnings;
    assert!(far.iter().any(|w| w.contains("out of reach")), "{far:?}");
}

#[test]
fn opens_and_closes_doors_lids_and_levers() {
    // A door with its hinge on the left (-Z), a lid, a lever.
    let things = with(&[
        ("kapi", [1.3, 0.0, -0.6], [0.1, 4.6, 2.0]),
        ("kapak", [1.4, 1.0, -0.4], [1.0, 0.1, 1.8]),
        ("salter", [1.3, 1.2, 1.2], [0.1, 1.2, 0.1]),
    ]);
    let n = 320;
    // What, the angle it opens, a point that must not move, one that does, and where that goes.
    for (name, deg, hinge, edge, to) in [
        (
            "kapi",
            90.0,
            [0.5, 0.0, 0.0],
            [0.5, 0.0, 1.0],
            [3.35, 0.0, -0.6],
        ),
        (
            "kapak",
            90.0,
            [1.0, 0.0, 0.5],
            [0.0, 0.0, 0.5],
            [2.4, 2.0, 0.5],
        ),
        (
            "salter",
            60.0,
            [0.5, 0.0, 0.5],
            [0.5, 1.0, 0.5],
            [0.3107695, 1.8, 1.25],
        ),
    ] {
        let open = Played::of(&things, &format!("{FIGURE}govde: aç {name} {deg}"), n);
        assert!(
            close(open.at(n, name, edge), to),
            "{name}: {:?}",
            open.at(n, name, edge)
        );
        let both = format!("{FIGURE}govde: aç {name} {deg}\ngovde: kapat {name}, 1.6..3.2");
        let opts = Options::default();
        let out = animate(&things, &both, &opts).unwrap();
        let g = Glb::parse(&out.glb).unwrap();
        let (p, _) = plan(&g, &parse(&both).unwrap(), false).unwrap();
        let k = p.nodes.iter().position(|x| x.name == name).unwrap();
        let at = |t: f64, q: V3| m_point(&p.world_at(t)[k], q);
        assert!(close(at(3.2, edge), at(0.0, edge)), "{name}: shut again");
        assert!(close(at(1.6, edge), to), "{name}");
        let mut held = 0;
        for i in 0..=n {
            let t = 3.2 * i as f64 / n as f64;
            assert!(
                close(at(t, hinge), at(0.0, hinge)),
                "{name} #{i}: off its hinge"
            );
            if i > 0 {
                let d = len(sub(at(t, edge), at(t - 3.2 / n as f64, edge)));
                assert!(d < 0.09, "{name} #{i}: jumps {d}");
            }
            // While a hand has it, the hand stays at one place of it.
            let hands = ["so", "ro"].map(|arm| {
                let h = seen(&open, i, name, arm, SOLE);
                (0..3)
                    .map(|k| (h[k] - h[k].clamp(0.0, 1.0)).powi(2))
                    .sum::<f64>()
                    .sqrt()
            });
            held += usize::from(hands[0].min(hands[1]) < 0.3);
        }
        assert!(held > 20, "{name}: in its hand for {held} of {n}");
    }
    // By itself in a clip, `kapat` finds it open; hinge and hand can be told; two languages.
    let glb = |s: &str| {
        animate(&things, &format!("{FIGURE}govde: {s}"), &Options::default())
            .unwrap()
            .glb
    };
    let p = Played::of(&things, &format!("{FIGURE}govde: kapat kapak"), 10);
    assert!(p.at(0, "kapak", [0.0, 0.0, 0.5])[1] > 1.9 && p.at(10, "kapak", MID)[1] < 1.1);
    assert!(glb("aç kapi, menteşe=sağ") == glb("open kapi, hinge=right"));
    let p = Played::of(&things, &format!("{FIGURE}govde: aç kapi, sol"), 10);
    assert!(close(p.at(10, "kapi", [0.5, 0.0, 0.0]), [3.35, 0.0, 1.4]));
    for (src, want) in [
        ("aç", "name of a thing"),
        ("aç kapi 400", "1 to 180"),
        ("aç kapi, menteşe=üst", "sol/left"),
        ("aç kapi\ngovde: aç kapi, 2..3", "already open"),
    ] {
        let src = format!("{FIGURE}govde: {src}");
        match animate(&things, &src, &Options::default()) {
            Err(e) => assert!(e.contains(want), "{src}: {e}"),
            Ok(_) => panic!("{src} is accepted"),
        }
    }
}

#[test]
fn gets_over_walls_and_up_onto_them() {
    let n = 300;
    for (near, thick, high) in [
        (1.2, 0.5, 2.0),
        (0.8, 0.3, 1.2),
        (1.5, 1.4, 0.8),
        (1.0, 0.6, 2.3),
    ] {
        let things = with(&[("duvar", [0.5 + near, 0.0, -2.0], [thick, high, 5.0])]);
        for verb in ["aş", "çık"] {
            let p = Played::of(&things, &format!("{FIGURE}govde: {verb} duvar"), n);
            let on = if verb == "çık" { high } else { 0.0 };
            let what = format!("{verb} {near} {thick} {high}");
            // Ends standing as it stood, behind the wall or on top of it.
            let d = sub(p.at(n, "govde", MID), p.at(0, "govde", MID));
            assert!(
                (d[1] - on).abs() < 1e-3 && d[2].abs() < 1e-6,
                "{what}: {d:?}"
            );
            let foot = p.at(n, "sb", SOLE);
            if verb == "aş" {
                assert!(foot[0] > 0.5 + near + thick + 0.4, "{what}: {foot:?}");
            } else {
                assert!(
                    foot[0] > 0.5 + near && foot[0] < 0.5 + near + thick,
                    "{what}: {foot:?}"
                );
            }
            let mut held = 0;
            for i in 0..=n {
                // Neither the feet nor the knees go through it, nor through the ground.
                for (part, q) in [
                    ("sb", SOLE),
                    ("rb", SOLE),
                    ("sb", [0.5, 1.0, 0.5]),
                    ("rb", [0.5, 1.0, 0.5]),
                ] {
                    let f = p.at(i, part, q);
                    let inside = f[0] > 0.5 + near + 0.02 && f[0] < 0.5 + near + thick - 0.02;
                    assert!(
                        !inside || f[1] > high - if q == SOLE { 0.03 } else { 0.1 },
                        "{what} #{i}: {part} in it {f:?}"
                    );
                    assert!(f[1] > -0.03, "{what} #{i}: {part} underground {f:?}");
                }
                for part in ["govde", "sb", "rb", "so"] {
                    if i > 0 {
                        let step = len(sub(p.at(i, part, MID), p.at(i - 1, part, MID)));
                        assert!(step < 0.14, "{what} #{i}: {part} jumps {step}");
                    }
                }
                let hand = p.at(i, "ro", SOLE);
                held += usize::from((hand[1] - high).abs() < 0.12 && hand[0] > 0.5 + near);
            }
            if high >= 1.2 {
                assert!(held > 20, "{what}: hands on it for {held} of {n}");
            }
        }
    }
    // From wherever it has walked to, the way it faces; on top it walks on.
    let things = with(&[("duvar", [-1.0, 0.0, 4.5], [4.0, 1.5, 3.0])]);
    let src = format!(
        "{FIGURE}govde: yürü (0,0,2.5), 0..2\ngovde: çık duvar, 2..4, devam\n\
         govde: yürü (0,0,1), 4..5, devam"
    );
    let p = Played::of(&things, &src, 50);
    let foot = p.at(50, "sb", SOLE);
    assert!(
        (foot[1] - 1.5).abs() < 0.05 && foot[2] > 5.5 && foot[2] < 7.5,
        "{foot:?}"
    );
    let opts = Options::default();
    let glb = |things: &[u8], s: &str| animate(things, &format!("{FIGURE}govde: {s}"), &opts);
    let wall = |near: f64, thick: f64, high: f64| {
        with(&[("duvar", [0.5 + near, 0.0, -2.0], [thick, high, 5.0])])
    };
    let things = wall(1.2, 0.5, 2.0);
    for (tr, en) in [
        ("aş duvar", "vault duvar"),
        ("çık duvar, sol", "climb-onto duvar, left"),
    ] {
        assert!(glb(&things, tr).unwrap().glb == glb(&things, en).unwrap().glb);
    }
    for (things, src, want) in [
        (wall(1.2, 0.5, 4.0), "aş duvar", "high"),
        (wall(1.2, 3.0, 1.0), "aş duvar", "thick"),
        (wall(4.0, 0.5, 1.0), "çık duvar", "in front of the figure"),
        (wall(-4.0, 0.5, 1.0), "çık duvar", "not in front"),
        (wall(1.2, 0.5, 1.0), "aş", "name of a thing"),
    ] {
        match glb(&things, src) {
            Err(e) => assert!(e.contains(want), "{src}: {e}"),
            Ok(_) => panic!("{src} is accepted"),
        }
    }
}

#[test]
fn pulls_doors_and_drawers_towards_itself() {
    let things = with(&[
        ("kapi", [1.4, 0.0, -2.1], [0.1, 4.6, 2.0]),
        ("cekmece", [1.5, 1.2, 0.0], [1.0, 0.4, 1.0]),
    ]);
    let opts = Options::default();
    let warnings = |s: &str| {
        let out = animate(&things, &format!("{FIGURE}govde: {s}"), &opts);
        out.unwrap().report.warnings
    };
    // The figure stands beside the handle, so the hinge is on the other side.
    let p = Played::of(&things, &format!("{FIGURE}govde: aç kapi, çekerek"), 20);
    let edge = p.at(20, "kapi", [1.0, 0.0, 1.0]);
    assert!(close(edge, [-0.55, 0.0, -2.05]), "{edge:?}");
    assert!(warnings("aç kapi, çekerek").is_empty());
    let back = Played::of(&things, &format!("{FIGURE}govde: kapat kapi, iterek"), 20);
    assert!(close(back.at(0, "kapi", [1.0, 0.0, 1.0]), edge));
    assert!(close(back.at(20, "kapi", MID), p.at(0, "kapi", MID)));
    // A drawer, known by its name or told: it slides.
    let p = Played::of(&things, &format!("{FIGURE}govde: aç cekmece 0.6"), 20);
    let d = sub(p.at(20, "cekmece", MID), p.at(0, "cekmece", MID));
    assert!(close(d, [-0.6, 0.0, 0.0]), "{d:?}");
    let far = animate(&things, &format!("{FIGURE}govde: aç cekmece 30"), &opts);
    assert!(far.is_err_and(|e| e.contains("deep")));
}

#[test]
fn runs_over_a_wall_without_stopping() {
    for (near, thick, high) in [(2.2, 0.5, 1.6), (2.6, 0.8, 2.0), (1.8, 0.3, 0.7)] {
        let things = with(&[("duvar", [6.5 + near, 0.0, -2.0], [thick, high, 5.0])]);
        let src = format!(
            "{FIGURE}govde: koş (6,0,0), 0..0.7\ngovde: aş duvar, 0.7..1.4, devam\n\
             govde: koş (6,0,0), 1.4..2.1, devam"
        );
        let n = 420;
        let p = Played::of(&things, &src, n);
        let what = format!("{near} {thick} {high}");
        let x = |i: usize| p.at(i, "govde", [0.5, 0.0, 0.5])[0];
        for i in 1..=n {
            // Its hips go on at the speed of the run all the way.
            let speed = (x(i) - x(i - 1)) * n as f64 / 2.1;
            assert!((6.0..12.0).contains(&speed), "{what} #{i}: {speed}");
            for part in ["sb", "rb"] {
                let f = p.at(i, part, SOLE);
                let inside = f[0] > 6.5 + near + 0.02 && f[0] < 6.5 + near + thick - 0.02;
                assert!(
                    !inside || f[1] > high - 0.03,
                    "{what} #{i}: {part} in it {f:?}"
                );
                let step = len(sub(f, p.at(i - 1, part, SOLE)));
                assert!(step < 0.25, "{what} #{i}: {part} jumps {step}");
            }
        }
        assert!((x(n) - 18.5).abs() < 0.3, "{what}: {}", x(n));
    }
}

#[test]
fn jumps_for_a_high_edge_and_slides_under_a_low_one() {
    let n = 400;
    for high in [3.4, 4.2, 4.6] {
        let things = with(&[("duvar", [1.5, 0.0, -2.0], [3.0, high, 5.0])]);
        let p = Played::of(&things, &format!("{FIGURE}govde: çık duvar, 0..2.6"), n);
        let d = sub(p.at(n, "govde", MID), p.at(0, "govde", MID));
        assert!((d[1] - high).abs() < 1e-3, "{high}: {d:?}");
        let mut held = 0;
        for i in 0..=n {
            for part in ["sb", "rb"] {
                let f = p.at(i, part, SOLE);
                assert!(
                    f[0] < 1.53 || f[1] > high - 0.03,
                    "{high} #{i}: {part} in it {f:?}"
                );
                assert!(f[1] > -0.03, "{high} #{i}: {part} underground {f:?}");
            }
            held += usize::from((p.at(i, "ro", SOLE)[1] - high).abs() < 0.15);
        }
        assert!(held > 120, "{high}: holds on for {held} of {n}");
    }
    let things = with(&[("duvar", [1.5, 0.0, -2.0], [3.0, 6.0, 5.0])]);
    let high = animate(
        &things,
        &format!("{FIGURE}govde: çık duvar"),
        &Options::default(),
    );
    assert!(high.is_err_and(|e| e.contains("at most")));
    // Down to less than two thirds of its height (its long arms touch the ground), the way it was going, and up again.
    let src = format!("{FIGURE}govde: koş (0,0,-6), 0..0.7\ngovde: kay, 0.7..1.8, devam");
    let p = Played::of(&figure(), &src, n);
    let tall = |i: usize| {
        let corners = (0..8).map(|c| [0, 1, 2].map(|k| f64::from(c >> k & 1)));
        corners.map(|q| p.at(i, "kafa", q)[1]).fold(0.0, f64::max)
    };
    let most = (235..300).map(tall).fold(0.0, f64::max);
    assert!(most < 0.75 * tall(0), "{most} of {}", tall(0));
    let d = sub(p.at(n, "govde", MID), p.at(0, "govde", MID));
    assert!(
        d[0].abs() < 0.01 && d[1].abs() < 0.01 && d[2] < -11.0,
        "{d:?}"
    );
}

#[test]
fn a_person_slides_under_a_bar() {
    let all = clips(
        &skeleton("mixamorig:"),
        "figür adam: otomatik\nklip a\nadam: kay",
        100,
    );
    let (_, _, names, frames) = &all[0];
    let k = names.iter().position(|x| x.ends_with(":Head")).unwrap();
    let head = |i: usize| m_point(&frames[i][k], [0.0; 3])[1];
    let most = (25..60).map(head).fold(0.0, f64::max);
    assert!(most < 0.55 * head(0), "{most} of {}", head(0));
}

#[test]
fn steps_out_of_a_doors_way_and_back() {
    // Right in front of the middle of a door.
    let things = with(&[("kapi", [1.5, 0.0, -0.5], [0.1, 4.6, 2.0])]);
    let n = 240;
    for src in [
        "aç kapi, çekerek",
        "kapat kapi, iterek",
        "kapat kapi, 0..2.4",
    ] {
        let script = format!("{FIGURE}govde: {src}");
        let out = animate(&things, &script, &Options::default()).unwrap();
        assert!(
            out.report.warnings.is_empty(),
            "{src}: {:?}",
            out.report.warnings
        );
        let p = Played::of(&things, &script, n);
        assert!((p.seconds - 2.4).abs() < 1e-6, "{src}: {}", p.seconds);
        assert!(
            close(p.at(n, "govde", MID), p.at(0, "govde", MID)),
            "{src}: back"
        );
        let mut away = 0.0f64;
        for i in 0..=n {
            let feet = ["sb", "rb"].map(|f| p.at(i, f, SOLE));
            // One foot at a time, and neither through the ground or far from the body.
            assert!(
                feet.iter().any(|f| f[1].abs() < 0.03),
                "{src} #{i}: {feet:?}"
            );
            if i > 0 {
                for (f, at) in ["sb", "rb"].iter().zip(feet) {
                    let d = len(sub(at, p.at(i - 1, f, SOLE)));
                    assert!(at[1] > 0.02 || d < 0.05, "{src} #{i}: {f} slides {d}");
                }
            }
            away = away.max(len(sub(feet[0], p.at(0, "sb", SOLE))));
        }
        assert!((0.5..2.0).contains(&away), "{src}: steps {away}");
    }
}

#[test]
fn hangs_goes_along_and_comes_down() {
    let things = with(&[("duvar", [1.5, 0.0, -6.0], [3.0, 4.4, 16.0])]);
    let src = format!(
        "{FIGURE}govde: asıl duvar, 0..1\ngovde: asıl duvar, döngü, 1..2, devam\n\
         govde: yanla duvar 3, 2..5, devam\ngovde: {{}}, devam"
    );
    for (last, y, t) in [("çık duvar, 5..7", 4.4, 7.0), ("in duvar, 5..6", 0.0, 6.0)] {
        let n = (t * 100.0) as usize;
        let p = Played::of(&things, &src.replace("{}", last), n);
        for i in 1..=n {
            for part in ["govde", "sb", "rb", "so", "ro", "kafa"] {
                let d = len(sub(p.at(i, part, MID), p.at(i - 1, part, MID)));
                assert!(d < 0.25, "{last} #{i}: {part} jumps {d}");
            }
            if (60..500).contains(&i) {
                // Never both hands off the edge, and the one on it does not slide.
                let on = ["so", "ro"].map(|h| {
                    let (a, b) = (p.at(i, h, SOLE), p.at(i - 1, h, SOLE));
                    (a[1] - 4.4).abs() < 0.12 && len(sub(a, b)) < 0.012
                });
                assert!(on[0] || on[1], "#{i}: lets go");
            }
        }
        let d = sub(p.at(n, "govde", MID), p.at(0, "govde", MID));
        assert!(
            (d[1] - y).abs() < 1e-3 && (d[2] - 3.0).abs() < 1e-3,
            "{last}: {d:?}"
        );
    }
    // Each by itself in a clip, hanging there from the start; the loop says how fast it goes.
    let src = format!(
        "{FIGURE}klip a, döngü\ngovde: asıl duvar, döngü\nklip b, döngü\ngovde: yanla duvar, sol\n\
         klip c\ngovde: çık duvar, asılı\nklip d\ngovde: in duvar"
    );
    for (name, facts, names, frames) in clips(&things, &src, 60) {
        let k = names.iter().position(|n| n == "ro").unwrap();
        let hand = m_point(&frames[0][k], SOLE);
        assert!((hand[1] - 4.4).abs() < 0.25, "{name}: {hand:?}");
        let speed = facts["speed"].as_f64().unwrap();
        assert_eq!(speed > 0.3, name == "b_loop", "{name}: {speed}");
        if name.ends_with("_loop") {
            assert!(close(hand, m_point(&frames[60][k], SOLE)), "{name}");
        }
    }
    let low = with(&[("duvar", [1.5, 0.0, -6.0], [3.0, 2.0, 16.0])]);
    let low = animate(
        &low,
        &format!("{FIGURE}govde: asıl duvar"),
        &Options::default(),
    );
    assert!(low.is_err_and(|e| e.contains("too low")));
}

#[test]
fn climbs_a_pole_and_slides_down() {
    let things = with(&[("ip", [1.2, 0.0, 0.45], [0.1, 9.0, 0.1])]);
    let src = format!("{FIGURE}govde: tırman ip 3, 0..3\ngovde: in ip, 3..4, devam");
    let n = 400;
    let p = Played::of(&things, &src, n);
    for i in 0..=n {
        if (60..370).contains(&i) {
            for h in ["so", "ro"] {
                let at = p.at(i, h, SOLE);
                let off = (at[0] - 1.25).hypot(at[2] - 0.5);
                assert!(off < 0.25, "#{i}: {h} off it by {off}");
            }
        }
        if i > 0 {
            for part in ["govde", "sb", "so", "ro"] {
                let d = len(sub(p.at(i, part, MID), p.at(i - 1, part, MID)));
                assert!(d < 0.25, "#{i}: {part} jumps {d}");
            }
        }
    }
    let up = p.at(300, "govde", MID)[1] - p.at(0, "govde", MID)[1];
    assert!((up - 3.0).abs() < 0.2, "{up}");
    assert!(close(p.at(n, "govde", MID), p.at(0, "govde", MID)));
    let e = |s: &str| {
        let out = animate(&things, &format!("{FIGURE}govde: {s}"), &Options::default());
        out.err().unwrap_or_default()
    };
    assert!(e("tırman ip 8").contains("needs"));
    assert!(e("in ip").contains("climb first"));
}

/// Two skeletons in one file, face to face.
fn pair() -> Vec<u8> {
    let mut g = Glb::parse(&skeleton("mixamorig:")).unwrap();
    let n = g.json["nodes"].as_array().unwrap().len() as u64;
    let shift = |v: &mut Value| {
        for c in v.as_array_mut().into_iter().flatten() {
            *c = (c.as_u64().unwrap() + n).into();
        }
    };
    let mut more = g.json["nodes"].as_array().unwrap().clone();
    let skins = g.json["skins"].as_array().unwrap().len() as u64;
    for m in &mut more {
        shift(&mut m["children"]);
        if m["children"].is_null() {
            m.as_object_mut().unwrap().remove("children");
        }
        if let Some(s) = m["skin"].as_u64() {
            m["skin"] = (s + skins).into();
        } else {
            m.as_object_mut().unwrap().remove("skin");
        }
    }
    g.json["nodes"].as_array_mut().unwrap().extend(more);
    let mut more = g.json["skins"].as_array().unwrap().clone();
    for s in &mut more {
        shift(&mut s["joints"]);
        if let Some(r) = s["skeleton"].as_u64() {
            s["skeleton"] = (r + n).into();
        } else {
            s.as_object_mut().unwrap().remove("skeleton");
        }
    }
    g.json["skins"].as_array_mut().unwrap().extend(more);
    let mut roots = g.json["scenes"][0]["nodes"].clone();
    shift(&mut roots);
    let turned = serde_json::json!({
        "name": "ikinci", "children": roots, "rotation": [0, 1, 0, 0], "translation": [0, 0, 0.8],
    });
    let nodes = g.json["nodes"].as_array_mut().unwrap();
    nodes.push(turned);
    let last = nodes.len() - 1;
    g.json["scenes"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(last.into());
    g.to_bytes()
}

#[test]
fn two_figures_take_hands() {
    let two = pair();
    let figures = "figür adam: otomatik\nfigür eda: otomatik\n";
    let src = format!(
        "{figures}klip a\nadam: el-sık eda\nklip b\nadam: çak eda, sol\n\
         klip c\neda: öl, 0..1.2\nadam: kaldır eda, 1.4..3.8\n\
         klip d\neda: otur, 0..1.2, yükseklik=0\nadam: kaldır eda, 1.4..3.8"
    );
    let n = 200;
    for (name, _, names, frames) in clips(&two, &src, n) {
        let bone = if name == "b" {
            ":LeftForeArm"
        } else {
            ":RightForeArm"
        };
        let k: Vec<usize> = (0..names.len())
            .filter(|&i| names[i].ends_with(bone))
            .collect();
        assert_eq!(k.len(), 2);
        // The end of the forearm, where it has no bone for its hand.
        let x = if name == "b" { 24.0 } else { -24.0 };
        let hand = |i: usize, f: usize| m_point(&frames[i][k[f]], [x, 0.0, 0.0]);
        let together = (0..=n)
            .filter(|&i| len(sub(hand(i, 0), hand(i, 1))) < 0.1)
            .count();
        assert!(
            together > if name == "b" { 10 } else { 30 },
            "{name}: {together}"
        );
        assert!(
            len(sub(hand(0, 0), hand(0, 1))) > 0.4,
            "{name}: apart at first"
        );
        // Both stand in the end as they stood.
        let heads: Vec<usize> = (0..names.len())
            .filter(|&i| names[i].ends_with(":Head"))
            .collect();
        for h in heads {
            let d = sub(
                m_point(&frames[n][h], [0.0; 3]),
                m_point(&frames[0][h], [0.0; 3]),
            );
            assert!(len(d) < 0.02, "{name}: {d:?}");
        }
    }
    let opts = Options::default();
    let en = format!("{figures}adam: shake-hands eda");
    let tr = format!("{figures}adam: el-sık eda");
    assert!(animate(&two, &en, &opts).unwrap().glb == animate(&two, &tr, &opts).unwrap().glb);
    let one = animate(&skeleton("mixamorig:"), &tr, &opts).err().unwrap();
    assert!(one.contains("1 skeletons"), "{one}");
}

#[test]
fn blows_land_on_the_other_figure() {
    let two = pair();
    let figures = "figür adam: otomatik\nfigür eda: otomatik\n";
    let opts = Options::default();
    let src = format!(
        "{figures}klip vur\nadam: vur eda\nklip sol\nadam: vur eda, sol\nklip blok\nadam: vur eda, savun\n\
         klip egil\nadam: vur eda, çömel\nklip geri\nadam: vur eda, sıyrıl\nklip iska\nadam: vur eda, ıska\n\
         klip tekme\nadam: tekme eda\nklip ittir\nadam: ittir eda\nklip yere\nadam: yere-ser eda\n\
         adam: kaldır eda, 2.2..4.6"
    );
    let out = animate(&two, &src, &opts).unwrap();
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
    let n = 240;
    for (k, (name, facts, names, frames)) in clips(&two, &src, n).into_iter().enumerate() {
        let seconds = out.report.clips[k].1;
        let of = |bone: &str| -> Vec<usize> {
            (0..names.len())
                .filter(|&i| names[i].ends_with(bone))
                .collect()
        };
        let at = |i: usize, bone: &str, who: usize| m_point(&frames[i][of(bone)[who]], [0.0; 3]);
        let head = |i: usize| at(i, ":Head", 1);
        let fist = |i: usize, side: &str| {
            let x = if side == "Left" { 24.0 } else { -24.0 };
            m_point(&frames[i][of(&format!(":{side}ForeArm"))[0]], [x, 0.0, 0.0])
        };
        let hit = &facts["hits"][0];
        if ["egil", "geri", "iska"].contains(&name.as_str()) {
            assert!(hit.is_null(), "{name}: {hit}");
            if name == "iska" {
                assert!(len(sub(head(0), head(n / 2))) < 1e-6);
            } else {
                // Not where the fist goes any more.
                let i = (0.27 / seconds * n as f64).round() as usize;
                assert!(len(sub(fist(i, "Right"), head(i))) > 0.25, "{name}");
            }
            continue;
        }
        assert_eq!(
            (hit["by"].as_str(), hit["on"].as_str()),
            (Some("adam"), Some("eda"))
        );
        let i = (hit["time"].as_f64().unwrap() / seconds * n as f64).round() as usize;
        let (near, what) = match name.as_str() {
            "vur" => (len(sub(fist(i, "Right"), head(i))), "hit"),
            "sol" => (len(sub(fist(i, "Left"), head(i))), "hit"),
            "blok" => (len(sub(fist(i, "Right"), head(i))) - 0.2, "block"),
            "tekme" => (
                len(sub(at(i, ":RightFoot", 0), at(i, ":Hips", 1))) - 0.15,
                "hit",
            ),
            "ittir" => (
                len(sub(fist(i, "Right"), at(i, ":Spine", 1))) - 0.25,
                "stagger",
            ),
            _ => {
                // Each hand by the shoulder across from it.
                let off = |a: &str, b: &str| len(sub(fist(i, a), at(i, &format!(":{b}Arm"), 1)));
                (off("Right", "Left").max(off("Left", "Right")), "fall")
            }
        };
        assert!(near < 0.25, "{name}: {near}");
        assert_eq!(hit["answer"], what, "{name}");
        // Stands still until it lands, unless it sees it coming.
        let moved = len(sub(head(i.saturating_sub(2)), head(0)));
        assert!((moved < 0.02) == (name != "blok"), "{name}: {moved}");
        let back = len(sub(head(n), head(0)));
        if name == "ittir" {
            assert!((0.4..0.8).contains(&back), "{back}");
        } else {
            assert!(back < 0.05, "{name}: {back}");
        }
    }
    let tell = |s: &str| animate(&two, &format!("{figures}{s}"), &opts);
    assert!(tell("adam: shove eda, fall").unwrap().glb == tell("adam: ittir eda, öl").unwrap().glb);
    let far = tell("adam: ittir eda\nadam: vur eda, 1.5..2.1").unwrap();
    assert!(far
        .report
        .warnings
        .iter()
        .any(|w| w.contains("too far from 'eda'")));
    for (s, e) in [
        ("eda: öl\nadam: vur eda, 2..2.6", "not on its feet"),
        ("adam: vur adam", "two figures"),
        ("adam: vur eda, 0..0.6, tekrar", "cannot repeat"),
        ("adam: vur eda, yüz", "unknown option"),
    ] {
        let got = tell(s).err().unwrap();
        assert!(got.contains(e), "{s}: {got}");
    }
    // Nothing to hit with: no hit either.
    for (verb, part) in [("tekme", "legs"), ("vur", "arms"), ("yere-ser", "arms")] {
        let boxes = cubes(&[("a", [0.0; 3]), ("b", [1.0, 0.0, 0.0])], false);
        let got = animate(&boxes, &format!("a: {verb} b"), &opts)
            .err()
            .unwrap();
        assert!(got.contains(part), "{verb}: {got}");
    }
}

/// Two figures of boxes, the second facing the first that far away, and things to fight with.
fn armed(far: f64) -> (Vec<u8>, String) {
    let one = [
        ("govde", [0.0, 2.0, 0.0]),
        ("su", [0.0, 1.0, -0.5]),
        ("ru", [0.0, 1.0, 0.5]),
        ("sb", [0.0, 0.0, -0.5]),
        ("rb", [0.0, 0.0, 0.5]),
        ("sk", [0.0, 2.0, -1.0]),
        ("rk", [0.0, 2.0, 1.0]),
        ("so", [0.0, 1.0, -1.0]),
        ("ro", [0.0, 1.0, 1.0]),
        ("kafa", [0.0, 3.0, 0.0]),
    ];
    let two = one.map(|(n, p): (&str, V3)| (format!("{n}2"), [far - p[0], p[1], -p[2]]));
    let mut all = one.to_vec();
    all.extend(two.iter().map(|(n, p)| (n.as_str(), *p)));
    let mut g = Glb::parse(&cubes(&all, false)).unwrap();
    let mesh = g.json["nodes"][0]["mesh"].clone();
    // Their sizes and middles; the mesh is a cube from 0 to 1.
    for (name, size, at) in [
        ("yay", [0.06, 1.8, 0.06], [0.6, 1.0, -0.5]),
        ("ust", [0.02, 0.9, 0.02], [0.5, 1.45, -0.5]),
        ("alt", [0.02, 0.9, 0.02], [0.5, 0.55, -0.5]),
        ("ok", [0.04, 1.6, 0.04], [-0.1, 2.3, 1.3]),
        ("kilic", [0.06, 1.5, 0.1], [0.55, 0.3, 1.5]),
        ("kalkan", [0.1, 1.0, 1.0], [far + 0.4, 1.0, 1.5]),
    ] {
        let nodes = g.json["nodes"].as_array_mut().unwrap();
        let at: V3 = std::array::from_fn(|k| at[k] - 0.5 * size[k]);
        nodes.push(json!({"name": name, "mesh": mesh, "scale": size, "translation": at}));
        let i = nodes.len() - 1;
        g.json["scenes"][0]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(i.into());
    }
    let second = FIGURE.trim_end().replace("figür govde", "figür govde2");
    let second = ["su", "ru", "sb", "rb", "sk", "rk", "so", "ro"]
        .iter()
        .fold(second, |s, n| s.replace(n, &format!("{n}2")))
        .replace("=kafa", "=kafa2");
    (g.to_bytes(), format!("{FIGURE}{second}\n"))
}

#[test]
fn a_blade_lands_where_it_is_aimed_and_stops_there() {
    let (glb, figures) = armed(3.6);
    let n = 400;
    let src = format!(
        "{figures}klip kalkan\ngovde: tut kilic, elde\ngovde2: tut kalkan, kalkan, elde\n\
         govde: savur govde2, savun\nklip kes\ngovde: tut kilic, elde\ngovde: savur govde2\n\
         klip sapla\ngovde: tut kilic, elde\ngovde: sapla govde2\n\
         klip kac\ngovde: tut kilic, elde\ngovde: savur govde2, çömel"
    );
    let opts = Options::default();
    let out = animate(&glb, &src, &opts).unwrap();
    for (c, (name, facts, names, frames)) in clips(&glb, &src, n).into_iter().enumerate() {
        let seconds = out.report.clips[c].1;
        let k = |s: &str| names.iter().position(|x| x == s).unwrap();
        // The nearest any bit of the blade comes to a box.
        let gap = |i: usize, thing: &str| {
            let back = m_inverse(&frames[i][k(thing)]).unwrap();
            let (_, _, size) = m_decompose(&frames[i][k(thing)]);
            (0..=60)
                .map(|j| {
                    let p = [0.5, f64::from(j) / 60.0, 0.5];
                    let q = m_point(&back, m_point(&frames[i][k("kilic")], p));
                    len(std::array::from_fn(|a| {
                        ((q[a] - 0.5).abs() - 0.5).max(0.0) * size[a]
                    }))
                })
                .fold(f64::MAX, f64::min)
        };
        let hit = &facts["hits"][0];
        if name == "kac" {
            assert!(hit.is_null());
            let near = (0..=n).map(|i| gap(i, "kafa2")).fold(f64::MAX, f64::min);
            assert!(near > 0.05, "{near}");
            continue;
        }
        let at = |t: f64| (t / seconds * n as f64).round() as usize;
        let i = at(hit["time"].as_f64().unwrap());
        let thing = if name == "kalkan" { "kalkan" } else { "govde2" };
        assert!(gap(i, thing) < 0.16, "{name}: {}", gap(i, thing));
        assert!(gap(at(0.1), thing) > 0.3, "{name}: {}", gap(at(0.1), thing));
        if name == "kalkan" {
            assert_eq!(hit["answer"], "block");
            assert!(gap(i + 15, thing) < 0.2, "stays: {}", gap(i + 15, thing));
        }
    }
}

/// A figure of boxes with an animal of boxes on its right.
fn stable() -> (Vec<u8>, String) {
    let mut g = Glb::parse(&figure()).unwrap();
    for (name, size, at) in [
        ("at", [5.0, 1.0, 1.0], [0.5, 4.5, 2.8]),
        ("a1", [0.4, 2.0, 0.4], [2.5, 3.0, 2.5]),
        ("a2", [0.4, 2.0, 0.4], [2.5, 3.0, 3.1]),
        ("a3", [0.4, 2.0, 0.4], [2.5, 1.0, 2.5]),
        ("a4", [0.4, 2.0, 0.4], [2.5, 1.0, 3.1]),
        ("a5", [0.4, 2.0, 0.4], [-1.5, 3.0, 2.5]),
        ("a6", [0.4, 2.0, 0.4], [-1.5, 3.0, 3.1]),
        ("a7", [0.4, 2.0, 0.4], [-1.5, 1.0, 2.5]),
        ("a8", [0.4, 2.0, 0.4], [-1.5, 1.0, 3.1]),
    ] {
        let at: V3 = std::array::from_fn(|k| at[k] - 0.5 * size[k]);
        let nodes = g.json["nodes"].as_array_mut().unwrap();
        nodes.push(json!({"name": name, "mesh": 0, "scale": size, "translation": at}));
        let i = nodes.len() - 1;
        g.json["scenes"][0]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(i.into());
    }
    let figures = format!(
        "{FIGURE}figür at: ön-bacaklar=a1 a2, ön-dizler=a3 a4, arka-bacaklar=a5 a6, arka-dizler=a7 a8\n"
    );
    (g.to_bytes(), figures)
}

/// The skeleton of a horse, its front to +Z, as different people name and build them. Feet with
/// no parent stand by themselves.
fn animal(how: &str) -> Vec<u8> {
    let mut bones: Vec<Bone> = Vec::new();
    let mut bone = |name: String, up: Option<&str>, at: V3, size: V3, down: f64| {
        let up = up.map(|u| bones.iter().position(|b| b.0 == u).unwrap());
        let mid = [at[0], at[1] - 0.5 * down, at[2]];
        bones.push((name, up, at, mid, size));
    };
    let own = |s: &str| s.to_string();
    // Trunk: the hips, the chest, neck, head and tail.
    let (hips, chest) = ("Hips", "Chest");
    if how == "dots" {
        bone(own("root"), None, [0.0, 1.2, -0.4], [0.1; 3], 0.0);
    }
    let root = (how == "dots").then_some("root");
    bone(own(hips), root, [0.0, 1.3, -0.6], [0.5, 0.5, 0.8], 0.0);
    bone(
        own(chest),
        Some(hips),
        [0.0, 1.3, 0.1],
        [0.5, 0.5, 0.9],
        0.0,
    );
    bone(
        own("Neck1"),
        Some(chest),
        [0.0, 1.5, 0.6],
        [0.2, 0.5, 0.3],
        -0.5,
    );
    bone(
        own("Head"),
        Some("Neck1"),
        [0.0, 2.0, 0.9],
        [0.2, 0.2, 0.5],
        0.0,
    );
    let tail = if how == "dots" { "root" } else { hips };
    bone(
        own("Tail1"),
        Some(tail),
        [0.0, 1.4, -1.0],
        [0.1, 0.6, 0.1],
        0.6,
    );
    for (s, x) in [("L", 0.2), ("R", -0.2)] {
        let long = if s == "L" { "Left" } else { "Right" };
        // Top, knee, hock and foot of the hind leg; top, knee and foot of the fore leg.
        let (hind, fore): (Vec<String>, Vec<String>) = match how {
            "three" => (
                ["BackLeg", "BackUpperLeg", "BackLowerLeg", "IKBackLeg"]
                    .map(|n| format!("{n}.{s}"))
                    .into(),
                ["FrontUpperLeg", "FrontLowerLeg", "IKFrontLeg"]
                    .map(|n| format!("{n}.{s}"))
                    .into(),
            ),
            "dots" => (
                ["upper", "lower", "paw"]
                    .map(|n| format!("hind.{s}.{n}"))
                    .into(),
                ["upper", "lower", "paw"]
                    .map(|n| format!("front.{s}.{n}"))
                    .into(),
            ),
            "rigify" => (
                ["thigh", "shin", "foot"].map(|n| format!("{n}.{s}")).into(),
                ["front_thigh", "front_shin", "front_foot"]
                    .map(|n| format!("{n}.{s}"))
                    .into(),
            ),
            "biped" => (
                ["Thigh", "Calf", "HorseLink", "Foot"]
                    .map(|n| format!("Bip01 {s} {n}"))
                    .into(),
                ["UpperArm", "Forearm", "Hand"]
                    .map(|n| format!("Bip01 {s} {n}"))
                    .into(),
            ),
            "words" => (
                ["HindThigh", "HindShin", "HindHoof"]
                    .map(|n| format!("{long}{n}"))
                    .into(),
                ["FrontThigh", "FrontShin", "FrontHoof"]
                    .map(|n| format!("{long}{n}"))
                    .into(),
            ),
            _ => {
                let s = if s == "L" { "sol" } else { "sag" };
                (
                    ["arka_ust", "arka_alt", "arka_ayak"]
                        .map(|n| format!("{s}_{n}"))
                        .into(),
                    ["on_ust", "on_alt", "on_ayak"]
                        .map(|n| format!("{s}_{n}"))
                        .into(),
                )
            }
        };
        let apart = how == "three";
        let full = [
            [x, 1.2, -0.7],
            [x, 0.9, -0.5],
            [x, 0.55, -0.85],
            [x, 0.1, -0.75],
        ];
        let at: Vec<V3> = match hind.len() {
            4 => full.to_vec(),
            // The last one from the hock to the ground.
            _ if how == "dots" => full[..3].to_vec(),
            _ => vec![full[0], full[2], full[3]],
        };
        let from = if apart {
            // Out from the middle of the hips first.
            bone(
                format!("BackShoulder.{s}"),
                Some(hips),
                [0.5 * x, 1.2, -0.7],
                [0.1; 3],
                0.0,
            );
            format!("BackShoulder.{s}")
        } else {
            own(hips)
        };
        let legs = [
            (hind, at, from),
            (
                fore,
                vec![[x, 1.2, 0.55], [x, 0.65, 0.58], [x, 0.1, 0.55]],
                own(chest),
            ),
        ];
        for (names, at, from) in legs {
            let mut up = Some(from);
            for (k, n) in names.iter().enumerate() {
                let end = at.get(k + 1).map_or(0.0, |p| p[1]);
                let foot = at[k][1] < 0.2;
                let size = if foot {
                    [0.12, 0.1, 0.2]
                } else {
                    [0.1, at[k][1] - end, 0.1]
                };
                let hangs = up.clone().filter(|_| !(foot && apart));
                bone(n.clone(), hangs.as_deref(), at[k], size, at[k][1] - end);
                up = Some(n.clone());
            }
        }
    }
    rigged(&bones)
}

#[test]
fn skeletons_of_animals_are_told_by_how_they_are_built() {
    let n = 240;
    for how in ["three", "dots", "rigify", "biped", "words", "türkçe"] {
        let glb = animal(how);
        let found = kimilti::skeleton(&glb).unwrap();
        assert!(found.contains("four-legged"), "{how}: {found}");
        let (shin, foot) = match how {
            "three" => ("BackLowerLeg.L", "IKBackLeg.L"),
            "dots" => ("hind.L.paw", "hind.L.paw"),
            "rigify" => ("shin.L", "foot.L"),
            "biped" => ("Bip01 L HorseLink", "Bip01 L Foot"),
            "words" => ("LeftHindShin", "LeftHindHoof"),
            _ => ("sol_arka_alt", "sol_arka_ayak"),
        };
        assert!(found.contains(shin), "{how}: {found}");
        let src = "figür at: otomatik\nklip a, döngü\nat: yürü\nklip b\nat: koş (0,0,9), 0..2\nklip c\nat: şahlan";
        for (name, _, names, frames) in clips(&glb, src, n) {
            let k = |s: &str| names.iter().position(|x| x == s).unwrap();
            let at = |i: usize, s: &str, p: V3| m_point(&frames[i][k(s)], p);
            let o = [0.0; 3];
            // The foot as the shin had it when it was made.
            let rest = Glb::parse(&glb).unwrap();
            let nodes = rest.nodes().unwrap();
            let place = |s: &str| {
                let mut i = nodes.iter().position(|x| x.name == s).unwrap();
                let mut m = m_trs(nodes[i].t, nodes[i].r, nodes[i].s);
                while let Some(p) = nodes[i].parent {
                    m = m_mul(&m_trs(nodes[p].t, nodes[p].r, nodes[p].s), &m);
                    i = p;
                }
                m
            };
            let own = m_point(&m_inverse(&place(shin)).unwrap(), m_point(&place(foot), o));
            let (mut low, mut high) = (f64::MAX, f64::MIN);
            for i in 0..=n {
                let gap = len(sub(at(i, shin, own), at(i, foot, o)));
                assert!(gap < 0.03, "{how} {name} {i}: {gap}");
                let y = at(i, foot, o)[1];
                (low, high) = (low.min(y), high.max(y));
                // The tail and the head stay where they are on it.
                let d = len(sub(at(i, "Tail1", o), at(i, "Hips", o)));
                assert!((d - 0.4123).abs() < 0.01, "{how} {name} {i}: tail {d}");
            }
            let stood = m_point(&place(foot), o)[1];
            // (Where it has no bone for the foot that is the hock, which goes down with the leg.)
            let near = if how == "dots" { 0.2 } else { 0.06 };
            assert!((low - stood).abs() < near, "{how} {name}: {low} {stood}");
            if name == "b" {
                assert!((at(n, "Hips", o)[2] - at(0, "Hips", o)[2] - 9.0).abs() < 0.05);
                assert!(high > stood + 0.1, "{how}: lifts its feet, {high}");
            }
            if name == "c" {
                let up = (0..=n).map(|i| at(i, "Head", o)[1]).fold(0.0, f64::max);
                assert!(up > 2.5, "{how}: {up}");
            }
        }
    }
}

#[test]
fn rides_gets_on_and_off_and_falls() {
    let (glb, figures) = stable();
    let n = 300;
    let src = format!(
        "{figures}klip bin\nat: bekle, 0..6\ngovde: bin at, 0..2.4\ngovde: in at, 3..5\n\
         klip git\nat: koş (30,0,0), 0..3\ngovde: bin at, üstünde\ngovde: selamla, 1..2\n\
         klip dus\nat: bekle\ngovde: bin at, üstünde\ngovde: öl, 0.2..1.6\ngovde: doğrul, 2..4, devam\n\
         klip sonra\nat: yürü (6,0,0), 0..2\nat: bekle, 2..6, devam\ngovde: bin at, üstünde\n\
         govde: in at, 2.2..4.2\ngovde: yürü (3,0,0), 4.2..6, devam"
    );
    for (name, _, names, frames) in clips(&glb, &src, n) {
        let k = |s: &str| names.iter().position(|x| x == s).unwrap();
        let mid = |i: usize, s: &str| m_point(&frames[i][k(s)], [0.5; 3]);
        // From the middle of the animal's back to the rider's hips.
        let sits = |i: usize| {
            let back = m_point(&frames[i][k("at_sekil")], [0.5, 1.0, 0.5]);
            sub(m_point(&frames[i][k("govde")], [0.5, 0.0, 0.5]), back)
        };
        let seated = |i: usize| {
            let d = sits(i);
            d[0].abs() < 1.0 && (0.0..0.5).contains(&d[1]) && d[2].abs() < 0.25
        };
        // No limb comes off, and nothing jumps.
        for i in 1..=n {
            for s in ["govde", "kafa", "su", "rb", "ro"] {
                let way = len(sub(mid(i, s), mid(i - 1, s)));
                let horse = len(sub(mid(i, "at"), mid(i - 1, "at")));
                assert!(way < horse + 0.45, "{name}: {s} {i}: {way}");
                let turn = |i: usize| m_decompose(&frames[i][k(s)]).1;
                let by = q_angle(turn(i - 1), turn(i));
                assert!(by < 30.0, "{name}: {s} {i}: {by}");
            }
        }
        match name.as_str() {
            "bin" => {
                assert!(!seated(0) && seated(n * 27 / 60) && !seated(n));
                // Down on the ground where it stands, as high as it was.
                assert!(
                    (mid(n, "govde")[1] - mid(0, "govde")[1]).abs() < 0.02,
                    "{:?} {:?}",
                    mid(n, "govde"),
                    mid(0, "govde")
                );
                assert!(sits(n)[2] < -0.8);
            }
            "git" => {
                assert!((0..=n).all(seated), "{:?}", sits(n / 2));
                assert!(mid(n, "govde")[0] > 29.0);
            }
            "dus" => {
                assert!(seated(0));
                let lies = mid(n * 18 / 40, "kafa");
                assert!(lies[1] < 1.5, "{lies:?}");
                assert!((mid(n, "kafa")[1] - 3.5).abs() < 0.05);
            }
            _ => {
                let (off, end) = (mid(n * 43 / 60, "govde"), mid(n, "govde"));
                assert!(
                    off[0] > 5.5 && (end[1] - 2.5).abs() < 0.05,
                    "{off:?} {end:?}"
                );
                assert!((end[0] - off[0] - 3.0).abs() < 0.2, "{off:?} {end:?}");
            }
        }
    }
    let opts = Options::default();
    let tell = |s: &str| animate(&glb, &format!("{figures}{s}"), &opts);
    // Upright until the animal sets off; on the go from the start in a loop.
    let src = format!(
        "{figures}klip a\nat: koş (20,0,0), 1..3\ngovde: bin at, üstünde\n\
         klip b, döngü\nat: koş\ngovde: bin at, üstünde"
    );
    let leans: Vec<Vec<f64>> = clips(&glb, &src, n)
        .iter()
        .map(|(_, _, names, frames)| {
            let k = names.iter().position(|x| x == "govde").unwrap();
            let up = |i: usize| m_dir(&frames[i][k], [0.0, 1.0, 0.0])[0];
            vec![up(0), up(n / 2), up(n)]
        })
        .collect();
    assert!(leans[0][0] < 0.08 && leans[0][1] > 0.15, "{leans:?}");
    assert!(
        leans[1][0] > 0.15 && (leans[1][0] - leans[1][2]).abs() < 1e-3,
        "{leans:?}"
    );
    let tr = "at: bekle\ngovde: bin at\ngovde: in at, 3..5";
    let en = "at: idle\ngovde: mount-up at\ngovde: let-go at, 3..5";
    assert!(tell(tr).unwrap().glb == tell(en).unwrap().glb);
    for (s, e) in [
        ("govde: bin at", "does something in this clip"),
        ("at: bekle\ngovde: bin kafa", "four-legged figure"),
        ("at: bekle\ngovde: in at", "does not sit on"),
        (
            "at: bekle\ngovde: bin at, üstünde\ngovde: yürü (1,0,0)",
            "sits on 'at'",
        ),
        (
            "at: bekle\ngovde: bin at, üstünde\ngovde: atla",
            "get off first",
        ),
        (
            "at: bekle\ngovde: git (0,0,-9), 0..1\ngovde: bin at, 1..3, devam",
            "right beside it",
        ),
    ] {
        let got = tell(s).err().unwrap();
        assert!(got.contains(e), "{s}: {got}");
    }
}

#[test]
fn both_face_each_other_whoever_begins() {
    let (glb, figures) = armed(3.6);
    let opts = Options::default();
    let src = "govde: tut kilic, elde\ngovde2: tut kalkan, kalkan, elde\n\
               govde: savur govde2, savun, 0..0.8\ngovde2: vur govde, savun, 1.4..2\n\
               govde: savur govde2, savun, 2.4..3.2";
    let tell = |s: &str| animate(&glb, &format!("{figures}{s}"), &opts).unwrap();
    let all = tell(src);
    let warned = &all.report.warnings;
    assert!(
        !warned.iter().any(|w| w.contains("does not face")),
        "{warned:?}"
    );
    // The same as if it were told.
    let told = src.replace("tut kalkan, kalkan", "tut kalkan, kalkan, yön=-x");
    assert!(tell(&told).glb == all.glb);
}

#[test]
fn draws_a_bow_and_shoots() {
    let (glb, figure) = armed(40.0);
    let n = 480;
    let src = format!(
        "{figure}klip a\ngovde: tut yay, yay, kiriş=ust alt, elde\ngovde: ok-at ok (12,2,0), 0..2.4\n\
         klip b\ngovde2: tut kalkan, kalkan, elde\ngovde2: savun, yön=-x"
    );
    let all = clips(&glb, &src, n);
    let (_, _, names, frames) = &all[0];
    let k = |s: &str| names.iter().position(|x| x == s).unwrap();
    let mid = |i: usize, s: &str| {
        // All the boxes are the same mesh.
        m_point(&frames[i][k(s)], [0.5; 3])
    };
    let seconds = 2.4;
    let at = |t: f64| (t / seconds * n as f64).round() as usize;
    // On its back until it is taken, out on the string, and where it was sent.
    assert!(len(sub(mid(0, "ok"), mid(at(0.2), "ok"))) < 0.3);
    let (drawn, flown) = (mid(at(1.6), "ok"), mid(at(2.1), "ok"));
    assert!(drawn[0] > 0.5 && (drawn[1] - 3.0).abs() < 0.4, "{drawn:?}");
    assert!(flown[0] > 10.0, "{flown:?}");
    assert!(len(sub(mid(n, "ok"), flown)) < 1e-6);
    // The string comes back with the hand, and is straight again after.
    let bent = |i: usize| {
        let (a, b) = (frames[i][k("ust")], frames[i][k("alt")]);
        let (a, b) = (
            norm(m_dir(&a, [0.0, 1.0, 0.0])),
            norm(m_dir(&b, [0.0, 1.0, 0.0])),
        );
        dot(a, b).clamp(-1.0, 1.0).acos().to_degrees()
    };
    assert!(bent(0) < 1.0 && bent(at(1.6)) > 40.0 && bent(at(2.0)) < 3.0);
    // The arm goes round smoothly from the quiver to the string.
    let arm = k("rk");
    for i in 1..=n {
        let turn = |i: usize| m_decompose(&frames[i][arm]).1;
        assert!(q_angle(turn(i - 1), turn(i)) < 12.0, "{i}");
    }
    // A shield stays upright in front, whatever the forearm does.
    let (_, _, names, frames) = &all[1];
    let k = names.iter().position(|x| x == "kalkan").unwrap();
    let (low, up) = (&frames[0][k], &frames[n / 2][k]);
    assert!(up[13] > low[13] + 0.2 && up[12] < low[12] - 0.2);
    assert!(norm(m_dir(up, [0.0, 1.0, 0.0]))[1] > 0.95);

    let opts = Options::default();
    let tell = |s: &str| animate(&glb, &format!("{figure}{s}"), &opts);
    let en = "govde: hold yay, bow, string=ust alt, in-hand\ngovde: shoot-arrow ok (12,2,0)";
    let tr = "govde: tut yay, yay, kiriş=ust alt, elde\ngovde: ok-at ok (12,2,0)";
    assert!(tell(en).unwrap().glb == tell(tr).unwrap().glb);
    for (s, e) in [
        ("govde: ok-at ok (12,2,0)", "needs a bow"),
        ("govde: ok-at", "name of a thing"),
        ("govde: tut yay, yay, elde\ngovde: ok-at govde (6,1,0)", "not an arrow"),
        ("govde: tut yay, yay, elde\ngovde: ok-at rk (6,1,0)", "not an arrow"),
        ("govde: tut yay, kiriş=ust so, elde\ngovde: selamla", "part of one"),
        ("govde: tut yay, yay, elde\ngovde: ok-at yay (6,1,0)", "bow itself"),
        (
            "govde: tut yay, yay, elde\ngovde: tut ok, elde\ngovde: ok-at ok (6,1,0)",
            "in a hand already",
        ),
        ("govde: tut yay, kiriş=yay alt, elde\ngovde: bekle", "cannot be the string"),
        (
            "govde: tut yay, yay, elde\ngovde: ok-at ok (12,2,0), 0..2\ngovde: ok-at ok (12,2,0), 2..4",
            "shot already",
        ),
    ] {
        let got = tell(s).err().unwrap();
        assert!(got.contains(e), "{s}: {got}");
    }
}

#[test]
fn looping_clips_are_named_so() {
    let src = "klip yürü, döngü\ngovde: salla\nclip b, loop\ngovde: salla\nklip c_loop, döngü\ngovde: salla\nklip d\ngovde: salla";
    let opts = |clip: &str| Options {
        clip: Some(clip.into()),
        ..Options::default()
    };
    let out = animate(&figure(), src, &opts("yürü")).unwrap();
    let names: Vec<_> = out.report.clips.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(names, ["yürü_loop", "b_loop", "c_loop", "d"]);
    let json = Glb::parse(&out.glb).unwrap().json;
    assert_eq!(json["animations"][0]["name"], "yürü_loop");
    assert!(animate(&figure(), src, &opts("yürü_loop")).is_ok());
}

#[test]
fn turning_points_are_never_quite_even() {
    // Godot's import drops a key with the same speed before and after it, even where the part
    // turns back: the peak of a running knee.
    let out = animate(
        &figure(),
        &format!("{FIGURE}süre 1.4\ngovde: koş"),
        &Options::default(),
    )
    .unwrap();
    let glb = Glb::parse(&out.glb).unwrap();
    let a = &glb.json["animations"][0];
    let mut peaks = 0;
    for c in a["channels"].as_array().unwrap() {
        if c["target"]["path"] != "rotation" {
            continue;
        }
        let s = &a["samplers"][c["sampler"].as_u64().unwrap() as usize];
        let read = |k: &str, n| {
            glb.accessor_f32(s[k].as_u64().unwrap() as usize, n)
                .unwrap()
        };
        let (t, q) = (read("input", 1), read("output", 4));
        let q = |k: usize| [q[4 * k], q[4 * k + 1], q[4 * k + 2], q[4 * k + 3]];
        for k in 1..t.len() - 2 {
            let (come, go) = (q_angle(q(k - 1), q(k)), q_angle(q(k), q(k + 1)));
            if come.min(go) > 1.0 && q_angle(q(k - 1), q(k + 1)) < 0.5 * (come + go) {
                peaks += 1;
                let speeds = come / (t[k] - t[k - 1]) - go / (t[k + 1] - t[k]);
                assert!(speeds.abs() > 1.2, "{k}: {speeds}");
            }
        }
    }
    assert!(peaks > 0);
}

#[test]
fn stepping_moves_take_a_distance() {
    for (src, want) in [
        ("govde: gerile (1,0,0)", "optional distance"),
        ("govde: yanla 1 2", "optional distance"),
        ("govde: tırman 0", "more than 0"),
        ("govde: nişan-al 2", "on the spot"),
    ] {
        let e = parse(src).unwrap_err();
        assert!(e.contains(want), "{src}: {e}");
    }
}

#[test]
fn skeleton_bones_are_found_or_named() {
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let glb = skeleton("mixamorig:");
    let hint = kimilti::skeleton(&glb).unwrap();
    assert!(
        hint.contains("two-legged") && hint.contains("mixamorig:LeftForeArm"),
        "{hint}"
    );
    assert!(kimilti::skeleton(&figure()).is_none());
    // Named by hand it is the same; names with colons go in quotes.
    let m = |s: &str| format!("mixamorig:Left{s} mixamorig:Right{s}");
    let by_hand = format!(
        "figür \"mixamorig:Hips\": bacaklar={}, dizler={}, kollar={}, dirsekler={}, kafa=mixamorig:Head\n\"mixamorig:Hips\": savur",
        m("UpLeg"), m("Leg"), m("Arm"), m("ForeArm")
    );
    let a = animate(&glb, &by_hand, &opts).unwrap();
    let b = animate(&glb, "adam: savur\nfigür adam: otomatik", &opts).unwrap();
    assert_eq!(a.glb, b.glb);
    // The stand-in stays out of the file: the same nodes, and only turns but for the hips.
    let (was, is) = (Glb::parse(&glb).unwrap(), Glb::parse(&a.glb).unwrap());
    assert_eq!(was.nodes().unwrap().len(), is.nodes().unwrap().len());
    let moved = is.json["animations"][0]["channels"]
        .as_array()
        .unwrap()
        .iter();
    let moved: Vec<u64> = moved
        .filter(|c| c["target"]["path"] == "translation")
        .map(|c| c["target"]["node"].as_u64().unwrap())
        .collect();
    assert_eq!(moved, [2]);
    for (glb, src, want) in [
        (&figure(), "figür a: otomatik\na: vur", "has none"),
        (
            &skeleton("mixamorig:"),
            "figür Body: otomatik\nBody: vur",
            "another name",
        ),
        (
            &skeleton("b_"),
            "figür a: otomatik\na: şahlan",
            "four-legged",
        ),
    ] {
        let e = animate(glb, src, &opts).err().unwrap();
        assert!(e.contains(want) && e.starts_with("line "), "{src}: {e}");
    }
}

/// The same figure with fingers, as Mixamo names them, palms down.
fn handed() -> Vec<Bone> {
    let mut bones = body_bones("mixamorig:");
    let arm = bones.iter().position(|b| b.0.ends_with("RightForeArm"));
    let hand = ([-0.7, 1.45, 0.0], [-0.74, 1.45, 0.0], [0.08, 0.03, 0.08]);
    bones.push(("mixamorig:RightHand".into(), arm, hand.0, hand.1, hand.2));
    for (side, x) in [("Left", 1.0), ("Right", -1.0)] {
        let hand = bones
            .iter()
            .position(|b| b.0.ends_with(&format!("{side}Hand")));
        for (f, z) in [
            ("Index", 0.03),
            ("Middle", 0.01),
            ("Ring", -0.01),
            ("Pinky", -0.03),
        ] {
            let mut up = hand;
            for j in 0..4 {
                let at = [x * (0.79 + 0.03 * f64::from(j)), 1.45, z];
                let mid = [at[0] + x * 0.015, 1.45, z];
                let name = format!("mixamorig:{side}Hand{f}{}", j + 1);
                bones.push((name, up, at, mid, [0.03, 0.014, 0.014]));
                up = Some(bones.len() - 1);
            }
        }
        let mut up = hand;
        for j in 0..4 {
            let d = 0.025 * f64::from(j);
            let at = [x * (0.72 + 0.7 * d), 1.445, 0.03 + 0.7 * d];
            let name = format!("mixamorig:{side}HandThumb{}", j + 1);
            bones.push((name, up, at, at, [0.014; 3]));
            up = Some(bones.len() - 1);
        }
    }
    bones
}

#[test]
fn fingers_close_round_things_and_into_fists() {
    let mut g = Glb::parse(&rigged(&handed())).unwrap();
    // A stick as thick as a broom's, standing at the figure's right.
    let stick = Glb::parse(&cubes(&[("x", [0.0; 3])], false)).unwrap();
    let pos = stick.mesh_prims(0).unwrap()[0].pos.clone();
    let pos: Vec<f32> = pos.iter().flatten().map(|v| *v as f32).collect();
    let a = g.push_floats(&pos, "VEC3", true);
    let mesh = json!({"primitives": [{"attributes": {"POSITION": a}}]});
    g.json["meshes"].as_array_mut().unwrap().push(mesh);
    let nodes = g.json["nodes"].as_array_mut().unwrap();
    nodes.push(json!({"name": "sopa", "mesh": 1, "translation": [-0.5, 0.0, 0.3], "scale": [0.03, 0.9, 0.03]}));
    let n = nodes.len() - 1;
    g.json["scenes"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!(n));
    let glb = g.to_bytes();
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let play = |src: &str| {
        let out = animate(&glb, &format!("figür adam: otomatik\n{src}"), &opts).unwrap();
        replay(&out.glb, 40)
    };
    // From the wrist to the tips of the fingers, at a frame.
    let reach = |(names, frames): &(Vec<String>, Vec<Vec<M4>>), i: usize, side: &str| -> f64 {
        let at = |n: &str| {
            let k = names
                .iter()
                .position(|m| *m == format!("mixamorig:{side}Hand{n}"));
            m_point(&frames[i][k.unwrap()], [0.0; 3])
        };
        ["Index4", "Middle4", "Ring4", "Pinky4"]
            .map(|f| len(sub(at(f), at(""))))
            .iter()
            .sum::<f64>()
            / 4.0
    };
    let straight = 0.18;
    let idle = play("adam: bekle");
    for side in ["Left", "Right"] {
        let d = reach(&idle, 10, side) / straight;
        assert!((0.8..0.97).contains(&d), "{side} hangs loose: {d}");
    }
    // Fists for a punch, from a loose hand and back to one.
    let punch = play("adam: vur");
    for (i, want) in [(0, 0.8..0.97), (20, 0.3..0.65), (40, 0.8..0.97)] {
        let d = reach(&punch, i, "Right") / straight;
        assert!(want.contains(&d), "#{i}: {d}");
    }
    // One told what to do, the other not.
    let points = play("adam: bekle, 0..2\nadam: el yumruk, sol");
    assert!(reach(&points, 20, "Left") < 0.65 * straight);
    assert!(reach(&points, 20, "Right") > 0.8 * straight);
    // Round a stick: it lies in the palm, inside the fingers.
    let holds = play("adam: tut sopa, elde\nadam: savur");
    let (names, frames) = &holds;
    let find = |n: &str| names.iter().position(|m| m.ends_with(n)).unwrap();
    for (i, f) in frames.iter().enumerate() {
        assert!(reach(&holds, i, "Right") < 0.8 * straight, "#{i}");
        let back = m_inverse(&f[find("sopa")]).unwrap();
        for j in ["Index2", "Pinky2"] {
            let p = m_point(&back, m_point(&f[find(&format!("RightHand{j}"))], [0.0; 3]));
            // Off the stick's middle line, in metres.
            let off = (0.03 * (p[0] - 0.5)).hypot(0.03 * (p[2] - 0.5));
            assert!((0.004..0.05).contains(&off), "#{i} {j}: {off}");
        }
    }
    // Only their turns are written, and few keys where nothing changes.
    let out = animate(&glb, "figür adam: otomatik\nadam: bekle", &opts).unwrap();
    let g = Glb::parse(&out.glb).unwrap();
    let a = &g.json["animations"][0];
    let thumb = find("LeftHandThumb1");
    let mine: Vec<&Value> = a["channels"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["target"]["node"] == thumb)
        .collect();
    assert_eq!(mine.len(), 1);
    let s = &a["samplers"][mine[0]["sampler"].as_u64().unwrap() as usize];
    let keys = &g.json["accessors"][s["input"].as_u64().unwrap() as usize]["count"];
    assert_eq!(keys, 2);
}

#[test]
fn a_face_of_parts_blinks_talks_and_frowns() {
    let glb = with(&[
        ("goz1", [1.0, 3.6, 0.2], [0.05, 0.2, 0.1]),
        ("goz2", [1.0, 3.6, 0.7], [0.05, 0.2, 0.1]),
        ("kas1", [1.0, 3.85, 0.15], [0.05, 0.04, 0.2]),
        ("kas2", [1.0, 3.85, 0.65], [0.05, 0.04, 0.2]),
        ("agiz", [1.0, 3.2, 0.4], [0.05, 0.04, 0.2]),
    ]);
    let figure = format!(
        "{}, gözler=goz1 goz2, kaşlar=kas1 kas2, ağız=agiz\n",
        FIGURE.trim_end()
    );
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let run = |s: &str| animate(&glb, &format!("{figure}{s}"), &opts).unwrap();
    // Height of a part as the head sees it, and how high its middle is there.
    let tall = |(names, frames): &(Vec<String>, Vec<Vec<M4>>), i: usize, part: &str| {
        let find = |n: &str| names.iter().position(|m| m == n).unwrap();
        let back = m_inverse(&frames[i][find("kafa")]).unwrap();
        let m = m_mul(&back, &frames[i][find(part)]);
        let (lo, hi) = (m_point(&m, [0.5, 0.0, 0.5]), m_point(&m, [0.5, 1.0, 0.5]));
        (len(sub(hi, lo)), 0.5 * (lo[1] + hi[1]))
    };
    // It walks, and blinks and talks as it goes.
    let out = run("govde: yürü (3,0,0), 0..3\ngovde: göz-kırp, 1..1.4\ngovde: konuş \"baba\", 2");
    let p = replay(&out.glb, 300);
    let shut: Vec<usize> = (0..=300)
        .filter(|&i| tall(&p, i, "goz1").0 < 0.06)
        .collect();
    assert!(
        !shut.is_empty() && shut.iter().all(|i| (100..140).contains(i)),
        "{shut:?}"
    );
    assert!((tall(&p, 20, "goz1").0 - 0.2).abs() < 1e-6);
    assert!(
        (tall(&p, 20, "goz1").1 - 0.7).abs() < 0.01,
        "goes with the head"
    );
    let open = |i: usize| tall(&p, i, "agiz").0 > 0.1;
    let times = (1..=300).filter(|&i| open(i) && !open(i - 1)).count();
    assert_eq!(times, 2, "ba-ba");
    assert!(!open(0) && !open(300));
    let g = Glb::parse(&run("govde: konuş \"baba\", 1..").glb).unwrap();
    let last = g.json["accessors"].as_array().unwrap().iter();
    let last = last.filter_map(|a| a["max"][0].as_f64().filter(|_| a["type"] == "SCALAR"));
    let last = last.fold(0.0, f64::max);
    assert!(
        (1.4..1.8).contains(&last),
        "from 1 on, for as long as it takes: {last}"
    );
    // A wink is the one eye; both languages say the same.
    let a = run("govde: göz-kırp sol, 0..0.5");
    let b = run("govde: blink, 0..0.5, left");
    assert_eq!(a.glb, b.glb);
    let p = replay(&a.glb, 100);
    let least = |part: &str| (0..=100).map(|i| tall(&p, i, part).0).fold(1.0, f64::min);
    assert!(least("goz1") < 0.06 && least("goz2") > 0.19);
    // The ends of the brows by the nose go down in anger and up in sorrow.
    let inner = |mood: &str| {
        let p = replay(&run(&format!("süre 1\ngovde: ifade {mood}")).glb, 10);
        let find = |n: &str| p.0.iter().position(|m| m == n).unwrap();
        let y = |part: &str, z: f64| m_point(&p.1[5][find(part)], [0.5, 0.5, z])[1];
        // The first one is at its left, which is -Z for a figure facing +X.
        (
            y("kas1", 1.0) - y("kas1", 0.0),
            y("kas2", 0.0) - y("kas2", 1.0),
        )
    };
    let (angry, sad) = (inner("kızgın"), inner("sad"));
    assert!(angry.0 < -0.03 && angry.1 < -0.03, "{angry:?}");
    assert!(sad.0 > 0.03 && sad.1 > 0.03, "{sad:?}");
    for (src, want) in [
        ("govde: el yumruk", "no fingers"),
        ("govde: el karate", "does not know"),
        ("govde: ifade garip", "mutlu"),
        ("govde: konuş merhaba", "quotes"),
        ("govde: göz-kırp, yumuşak", "shape"),
        ("govde: göz-kırp, git-gel", "does not apply"),
        ("govde: konuş \"merhaba dünya\", 0.2", "too short"),
    ] {
        let e = animate(&glb, &format!("{figure}{src}"), &opts)
            .err()
            .unwrap();
        assert!(e.contains(want) && e.starts_with("line 2"), "{src}: {e}");
    }
    let e = animate(&glb, &format!("{FIGURE}govde: göz-kırp"), &opts)
        .err()
        .unwrap();
    assert!(e.contains("gözler=") && e.contains("no such shapes"), "{e}");
}

#[test]
fn a_face_of_shapes_blinks_and_talks() {
    let mut g = Glb::parse(&cubes(&[("yuz", [0.0; 3])], false)).unwrap();
    let n = g.mesh_prims(0).unwrap()[0].pos.len();
    let whole = g.push_floats(&vec![0.5; 3 * n], "VEC3", true);
    // One that only says which points move: the second, by (1, 2, 3).
    let which = g.push_floats(&[f32::from_bits(1)], "SCALAR", false);
    let what = g.push_floats(&[1.0, 2.0, 3.0], "VEC3", false);
    let view = |g: &Glb, a: usize| g.json["accessors"][a]["bufferView"].clone();
    let (i, v) = (view(&g, which), view(&g, what));
    let accessors = g.json["accessors"].as_array_mut().unwrap();
    accessors.push(json!({"componentType": 5126, "count": n, "type": "VEC3",
        "min": [0.0, 0.0, 0.0], "max": [1.0, 2.0, 3.0], "sparse": {"count": 1,
        "indices": {"bufferView": i, "componentType": 5125}, "values": {"bufferView": v}}}));
    let some = accessors.len() - 1;
    g.json["meshes"][0]["primitives"][0]["targets"] =
        json!([{"POSITION": whole}, {"POSITION": some}, {"POSITION": whole}]);
    g.json["meshes"][0]["extras"] = json!({"targetNames": ["eyesClosed", "jawOpen", "nose"]});
    g.json["meshes"][0]["weights"] = json!([0.0, 0.0, 0.25]);
    assert_eq!(g.morph(0, 1).unwrap()[0][1], [1.0, 2.0, 3.0]);
    assert_eq!(g.morph(0, 1).unwrap()[0][2], [0.0; 3]);
    let opts = Options {
        frames: 4,
        cell: 64,
        ..Options::default()
    };
    let src = "süre 3\nyuz: göz-kırp\nyuz: konuş \"baba\", 1..2";
    let out = animate(&g.to_bytes(), src, &opts).unwrap();
    let g = Glb::parse(&out.glb).unwrap();
    let a = &g.json["animations"][0];
    assert_eq!(a["channels"].as_array().unwrap().len(), 1);
    assert_eq!(
        a["channels"][0]["target"],
        json!({"node": 0, "path": "weights"})
    );
    let read = |k: &str| {
        let i = a["samplers"][0][k].as_u64().unwrap() as usize;
        g.accessor_f32(i, 1).unwrap()
    };
    let (times, weights) = (read("input"), read("output"));
    let most = |k: usize, from: f64, to: f64| {
        let all = times.iter().zip(weights.as_chunks::<3>().0);
        all.filter(|(t, _)| (from..=to).contains(*t))
            .map(|(_, w)| w[k])
            .fold(0.0, f64::max)
    };
    assert_eq!(times.len() * 3, weights.len());
    assert!(most(0, 1.0, 1.5) > 0.99, "shuts its eyes");
    assert!(most(1, 1.0, 2.0) > 0.7 && most(1, 0.0, 1.0) == 0.0 && most(1, 2.0, 3.0) < 1e-6);
    // What it has at rest stays.
    assert!(weights.as_chunks::<3>().0.iter().all(|w| w[2] == 0.25));
}

/// The figure made of cubes with two eyes and a mouth on its head, its front +X.
fn with_a_face() -> (Vec<u8>, String) {
    let glb = with(&[
        ("goz1", [1.0, 3.6, 0.2], [0.05, 0.2, 0.1]),
        ("goz2", [1.0, 3.6, 0.7], [0.05, 0.2, 0.1]),
        ("agiz", [1.0, 3.2, 0.4], [0.05, 0.04, 0.2]),
        ("kus", [10.0, 3.2, -10.0], [1.0, 1.0, 1.0]),
    ]);
    let figure = format!("{}, gözler=goz1 goz2, ağız=agiz\n", FIGURE.trim_end());
    (glb, figure)
}

#[test]
fn eyes_then_head_turn_to_what_is_watched() {
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let (glb, figure) = with_a_face();
    let run = |s: &str, n: usize| {
        replay(
            &animate(&glb, &format!("{figure}{s}"), &opts).unwrap().glb,
            n,
        )
    };
    type Seen = (Vec<String>, Vec<Vec<M4>>);
    let find = |p: &Seen, n: &str| p.0.iter().position(|m| m == n).unwrap();
    // Degrees to its left, and up, that its face is turned.
    let faces = |p: &Seen, i: usize| {
        let d = norm(m_dir(&p.1[i][find(p, "kafa")], [1.0, 0.0, 0.0]));
        ((-d[2]).atan2(d[0]).to_degrees(), d[1].asin().to_degrees())
    };
    // How far an eye has slid to the left on the face.
    let slid = |p: &Seen, i: usize| {
        let back = m_inverse(&p.1[i][find(p, "kafa")]).unwrap();
        0.25 - m_point(&back, m_point(&p.1[i][find(p, "goz1")], MID))[2]
    };
    // A bird 45 degrees to its left: the eyes are there first, the head takes most of it over.
    let p = run("süre 3\ngovde: izle kus, 0.5..2", 300);
    assert!(faces(&p, 50).0.abs() < 0.5);
    assert!(slid(&p, 58) > 0.02 && faces(&p, 58).0 < 15.0, "eyes first");
    let (left, up) = faces(&p, 195);
    assert!(
        (30.0..45.0).contains(&left) && up.abs() < 5.0,
        "{left} {up}"
    );
    assert!(slid(&p, 195) > 0.005);
    assert!(faces(&p, 300).0.abs() < 1.0, "ahead again");
    for i in 1..=300 {
        let step = (faces(&p, i).0 - faces(&p, i - 1).0).abs();
        assert!(step < 3.0, "#{i}: jerks by {step}");
    }
    // No further round than a neck goes, and not at all for what is behind it.
    let p = run("süre 2\ngovde: izle (0,3.5,-9)", 20);
    assert!((60.0..70.0).contains(&faces(&p, 10).0));
    assert!((faces(&p, 0).0 - faces(&p, 20).0).abs() < 1e-3, "loops");
    let p = run("süre 2\ngovde: izle (-9,3.5,-0.5)", 20);
    assert!(faces(&p, 10).0.abs() < 1e-6);
    // To the right and up, whatever its body does meanwhile.
    let p = run("govde: yürü (0,0,6), 0..4\ngovde: izle sağ", 80);
    let body = norm(m_dir(&p.1[40][find(&p, "govde")], [1.0, 0.0, 0.0]));
    let head = norm(m_dir(&p.1[40][find(&p, "kafa")], [1.0, 0.0, 0.0]));
    assert!((0.5..0.8).contains(&dot(body, head)) && cross(body, head)[1] < 0.0);
    let p = run("süre 4.4\ngovde: izle etraf", 88);
    let all: Vec<f64> = (0..=88).map(|i| faces(&p, i).0).collect();
    let (lo, hi) = (
        all.iter().copied().fold(0.0, f64::min),
        all.iter().copied().fold(0.0, f64::max),
    );
    assert!(
        lo < -35.0 && hi > 30.0 && all[0] == 0.0 && all[88].abs() < 0.5,
        "{lo} {hi}"
    );
    // A skeleton, its eyes bones.
    let mut bones = handed();
    let head = bones.iter().position(|b| b.0.ends_with("Head"));
    for (n, x) in [("LeftEye", 0.04), ("RightEye", -0.04)] {
        bones.push((n.into(), head, [x, 1.68, 0.08], [x, 1.68, 0.09], [0.02; 3]));
    }
    let src = "figür adam: otomatik\nsüre 2\nadam: bekle\nadam: izle (4,1.68,4)";
    let p = replay(&animate(&rigged(&bones), src, &opts).unwrap().glb, 20);
    let turned = |n: &str| {
        let k = p.0.iter().position(|m| m.ends_with(n)).unwrap();
        // Its bones are made lying on their backs.
        let d = norm(m_dir(&p.1[10][k], [0.0, -1.0, 0.0]));
        d[0].atan2(d[2]).to_degrees()
    };
    assert!((33.0..42.0).contains(&turned("Head")), "{}", turned("Head"));
    assert!(
        (turned("LeftEye") - 45.0).abs() < 2.0,
        "{}",
        turned("LeftEye")
    );
    for (src, want) in [
        ("govde: izle", "what to look at"),
        ("govde: izle kafa", "at itself"),
        ("govde: izle yok", "no node"),
        ("kus: izle govde", "no head"),
        ("govde: izle kus, elleriyle", "does not apply"),
    ] {
        let e = animate(&glb, &format!("{figure}{src}"), &opts)
            .err()
            .unwrap();
        assert!(e.contains(want) && e.starts_with("line 2"), "{src}: {e}");
    }
}

#[test]
fn faces_feel_what_the_figure_does() {
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    let (glb, figure) = with_a_face();
    let run = |s: &str, n: usize| {
        replay(
            &animate(&glb, &format!("{figure}{s}"), &opts).unwrap().glb,
            n,
        )
    };
    let tall = |p: &(Vec<String>, Vec<Vec<M4>>), i: usize, n: &str| {
        let k = p.0.iter().position(|m| m == n).unwrap();
        len(m_dir(&p.1[i][k], [0.0, 1.0, 0.0]))
    };
    // Struck: eyes shut, teeth shown, and over it by the end.
    let p = run("govde: sarsıl", 50);
    assert!((tall(&p, 0, "goz1") - 0.2).abs() < 1e-6);
    assert!(tall(&p, 20, "goz1") < 0.05 && tall(&p, 20, "agiz") > 0.07);
    assert!((tall(&p, 50, "goz1") - 0.2).abs() < 1e-3);
    // Dead: they stay shut, until it gets up.
    let p = run("govde: öl, 0..1.4\ngovde: doğrul, 2..4, devam", 40);
    assert!(tall(&p, 18, "goz1") < 0.05 && (tall(&p, 40, "goz1") - 0.2).abs() < 1e-3);
    // What the script says goes first.
    let p = run("govde: sarsıl, 0..1\ngovde: ifade şaşkın", 20);
    assert!(tall(&p, 8, "goz1") > 0.2);
    // Hands that talk along, for as long as the talk; a nod and a shake of the head.
    let p = run(
        "govde: konuş \"Bunu dün gördüm, kocaman bir şeydi\", elleriyle",
        100,
    );
    let k = p.0.iter().position(|m| m == "ro").unwrap();
    let hand = |i: usize| m_point(&p.1[i][k], SOLE)[1];
    let high = (0..=100).filter(|&i| hand(i) > hand(0) + 0.4).count();
    assert!(high > 50, "{high}");
    assert!((hand(100) - hand(0)).abs() < 1e-3);
    let dir = |src: &str, i: usize| {
        let p = run(src, 100);
        let k = p.0.iter().position(|m| m == "kafa").unwrap();
        norm(m_dir(&p.1[i][k], [1.0, 0.0, 0.0]))
    };
    assert!(dir("govde: evet", 20)[1] < -0.2);
    assert!(dir("govde: hayır", 17)[2] * dir("govde: no", 40)[2] < -0.1);
    // A figure's front told once goes for all it does.
    let far = |s: &str| animate(&glb, s, &opts).unwrap().glb;
    let a = far(&format!("{figure}govde: savur, yön=-x"));
    let b = far(&format!("{}, yön=-x\ngovde: savur", figure.trim_end()));
    assert_eq!(a, b);
}

#[test]
fn what_hangs_swings_and_comes_to_rest() {
    let opts = Options {
        frames: 0,
        ..Options::default()
    };
    // A cape of two pieces down the figure's back (its front is +X), and a banner on a pole.
    let glb = with(&[
        ("pel1", [-0.1, 1.9, 0.2], [0.06, 1.0, 0.6]),
        ("pel2", [-0.1, 1.0, 0.2], [0.06, 1.0, 0.6]),
        ("direk", [5.0, 0.0, 4.0], [0.1, 4.0, 0.1]),
        ("flama", [5.0, 2.0, 4.0], [0.1, 1.9, 0.5]),
    ]);
    let lines = format!("{FIGURE}sarkan pel1 pel2 -> govde\nsarkan flama -> direk\n");
    let run = |s: &str| animate(&glb, &format!("{lines}{s}"), &opts).unwrap();
    type Seen = (Vec<String>, Vec<Vec<M4>>);
    let find = |p: &Seen, n: &str| p.0.iter().position(|m| m == n).unwrap();
    // The lower end of a piece, as the figure's body sees it.
    let end = |p: &Seen, i: usize, n: &str| {
        let back = m_inverse(&p.1[i][find(p, "govde")]).unwrap();
        m_point(&back, m_point(&p.1[i][find(p, n)], [0.5, 0.0, 0.5]))
    };
    let made = [-0.07, -1.0, 0.5];
    let near = |a: V3, b: V3, by: f64| len(sub(a, b)) < by;
    // Off to a run and to a stop: behind it as it goes, and hanging as made before and after.
    let p = replay(&run("süre 5\ngovde: koş (8,0,0), 0.3..2.3").glb, 250);
    assert!(
        near(end(&p, 0, "pel2"), made, 0.02),
        "{:?}",
        end(&p, 0, "pel2")
    );
    assert!(
        near(end(&p, 250, "pel2"), made, 0.02),
        "{:?}",
        end(&p, 250, "pel2")
    );
    assert!(end(&p, 70, "pel2")[0] < -0.6, "{:?}", end(&p, 70, "pel2"));
    let swings = (116..250)
        .filter(|&i| !near(end(&p, i, "pel2"), made, 0.05))
        .count();
    assert!(swings > 8, "swings on for a while: {swings}");
    for i in 0..=250 {
        // Hinged where it was, the second piece to the first, and not through the figure.
        let top = |n: &str, y: f64| m_point(&p.1[i][find(&p, n)], [0.5, y, 0.5]);
        // (A part others hang from keeps its size to its shape alone.)
        let upper = m_point(&p.1[i][find(&p, "pel1")], [0.03, 0.05, 0.3]);
        assert!(len(sub(upper, top("pel2", 0.95))) < 0.02, "#{i}");
        assert!(
            end(&p, i, "pel2")[0] < 0.02,
            "#{i} {:?}",
            end(&p, i, "pel2")
        );
        if i > 0 {
            let d = len(sub(end(&p, i, "pel2"), end(&p, i - 1, "pel2")));
            assert!(d < 0.35, "#{i}: jumps {d}");
        }
    }
    // Nothing blows and the pole stands still: the banner has no keys at all.
    let names = |bytes: &[u8]| -> Vec<String> {
        let g = Glb::parse(bytes).unwrap();
        let nodes = g.nodes().unwrap();
        let a = g.json["animations"][0]["channels"]
            .as_array()
            .unwrap()
            .clone();
        let of = |c: &Value| {
            nodes[c["target"]["node"].as_u64().unwrap() as usize]
                .name
                .clone()
        };
        a.iter().map(of).collect()
    };
    let walk = run("govde: yürü (2,0,0), 0..1.5");
    assert!(names(&walk.glb).contains(&"pel2".into()));
    // On the spot the ground goes by, and the air: blown back, and round without a seam.
    let out = run("klip koş, döngü\ngovde: koş");
    let p = replay(&out.glb, 40);
    assert!((0..=40).all(|i| end(&p, i, "pel2")[0] < -0.5));
    assert!(near(end(&p, 0, "pel2"), end(&p, 40, "pel2"), 1e-3));
    // Wind moves the banner though nothing else does; without it, it is left alone.
    let still = "süre 3\nkafa: döndür y 20, 0..1";
    assert!(!names(&run(still).glb).contains(&"flama".into()));
    let windy = format!("sarkan|flama -> direk, rüzgar=(3,0,0)\n{still}").replace('|', " ");
    let blown = animate(&glb, &windy, &opts).unwrap().glb;
    assert!(names(&blown).contains(&"flama".into()));
    let p = replay(&blown, 60);
    let low = m_point(&p.1[30][find(&p, "flama")], [0.5, 0.0, 0.5]);
    assert!(low[0] > 5.3, "{low:?}");
    // The same every time, in both languages.
    let a = animate(
        &glb,
        "dangle flama -> direk, stiff=0.2\ndirek: salla",
        &opts,
    )
    .unwrap();
    let b = animate(
        &glb,
        "sarkan flama -> direk, sertlik=0.2\ndirek: salla",
        &opts,
    )
    .unwrap();
    assert_eq!(a.glb, b.glb);
    for (src, want) in [
        ("sarkan", "from the top down"),
        ("sarkan flama\ndirek: salla", "hangs from nothing"),
        (
            "sarkan flama -> direk, sertlik=3\ndirek: salla",
            "0 (a loose cloth)",
        ),
        (
            "sarkan flama -> direk, renk=3\ndirek: salla",
            "unknown option",
        ),
        ("sarkan otomatik\ndirek: salla", "no bones named"),
        ("sarkan yok -> direk\ndirek: salla", "no node"),
    ] {
        let e = animate(&glb, src, &opts).err().unwrap();
        assert!(e.contains(want) && e.starts_with("line 1"), "{src}: {e}");
    }
    // A part there is nothing of cannot swing, and says so.
    let mut g = Glb::parse(&glb).unwrap();
    let nodes = g.json["nodes"].as_array_mut().unwrap();
    nodes.push(json!({"name": "bos"}));
    let (n, pole) = (
        nodes.len() - 1,
        nodes.iter().position(|n| n["name"] == "direk"),
    );
    nodes[pole.unwrap()]["children"] = json!([n]);
    let src = "sarkan bos\ndirek: salla";
    let e = animate(&g.to_bytes(), src, &opts).err().unwrap();
    assert!(e.contains("no length") && e.starts_with("line 1"), "{e}");
    // A skeleton's hair is found by its name; only its turns are written.
    let mut bones = body_bones("mixamorig:");
    let mut up = bones.iter().position(|b| b.0.ends_with("Head"));
    for k in 0..3 {
        let at = [0.0, 1.75 - 0.15 * f64::from(k), -0.12];
        let mid = [0.0, at[1] - 0.07, -0.12];
        bones.push((format!("Hair{}", k + 1), up, at, mid, [0.05, 0.15, 0.05]));
        up = Some(bones.len() - 1);
    }
    let src = "figür adam: otomatik\nsarkan otomatik\nadam: koş (3,0,0), 0..1.5";
    let g = animate(&rigged(&bones), src, &opts).unwrap().glb;
    let hair = names(&g).iter().filter(|n| n.starts_with("Hair")).count();
    assert_eq!(hair, 3);
    let p = replay(&g, 30);
    let at = |i: usize, n: &str| {
        let k = p.0.iter().position(|m| m.ends_with(n)).unwrap();
        m_point(&p.1[i][k], [0.0; 3])
    };
    // It runs to +X: the hair is behind its head half way, and not at the start.
    let behind = |i: usize| at(i, "Head")[0] - at(i, "Hair3")[0];
    assert!(
        behind(15) > behind(0) + 0.05,
        "{} {}",
        behind(15),
        behind(0)
    );
}

#[test]
fn packed_models_open() {
    // Made with the official encoder: every second view holds what the one before unpacks to.
    let file = include_bytes!("data/meshopt.glb");
    let g = Glb::parse(file).unwrap();
    assert!(g.json["extensionsUsed"].is_null() && g.json["extensionsRequired"].is_null());
    let views = g.json["bufferViews"].as_array().unwrap();
    let held = |v: &Value| {
        assert!(v["extensions"].is_null() && v["buffer"] == 0);
        let from = v["byteOffset"].as_u64().unwrap() as usize;
        &g.bin[from..from + v["byteLength"].as_u64().unwrap() as usize]
    };
    assert_eq!(views.len(), 36);
    for (k, pair) in views.chunks(2).enumerate() {
        let (got, want) = (held(&pair[0]), held(&pair[1]));
        assert_eq!(got.len(), want.len());
        // Those that are rounded may be off by the last bit.
        let off = got.iter().zip(want).filter(|(a, b)| a != b).count();
        assert!(
            off <= if (8..14).contains(&k) { 2 } else { 0 },
            "{k}: {off}"
        );
    }
    // Broken data is refused or comes out wrong, but never stops the program.
    for k in (20..file.len()).step_by(97) {
        let mut bad = file.to_vec();
        bad[k] ^= 0xFF;
        let _ = Glb::parse(&bad);
    }
    // Draco is told apart, unless the plain numbers are there too.
    let mut g = Glb::parse(&cubes(&[("kutu", [0.0; 3])], false)).unwrap();
    g.json["meshes"][0]["primitives"][0]["extensions"] = json!({"KHR_draco_mesh_compression": {}});
    assert!(Glb::parse(&g.to_bytes()).is_ok());
    for a in g.json["accessors"].as_array_mut().unwrap() {
        a.as_object_mut().unwrap().remove("bufferView");
    }
    let told = Glb::parse(&g.to_bytes()).err().unwrap();
    assert!(told.contains("Draco"), "{told}");
}

#[test]
fn packed_models_move_like_plain_ones() {
    let file = include_bytes!("data/oda_paketli.glb");
    let script = "süre 2\npervane: döndür z 0 360, 0..2, menteşe=merkez";
    let out = animate(file, script, &Options::default()).unwrap();
    assert!(out.report.warnings.iter().any(|w| w.contains("packed")));
    // Said of packed files only, whatever their size.
    let plain = animate(&out.glb, script, &Options::default()).unwrap();
    assert!(!plain.report.warnings.iter().any(|w| w.contains("packed")));
    let g = Glb::parse(&out.glb).unwrap();
    assert!(g.json["extensionsRequired"].is_null());
    for p in g.json["accessors"].as_array().unwrap() {
        assert!(p["normalized"].is_null() && p["type"] != "VEC3" || p["componentType"] == 5126);
    }
    // The fan turns about its own middle, though its mesh is in a node under it.
    let i = g.json["nodes"].as_array().unwrap().iter();
    let i = i.clone().position(|n| n["name"] == "pervane").unwrap();
    let middle = |t: f64| {
        let s = parse(script).unwrap();
        let g = Glb::parse(file).unwrap();
        let (p, _) = plan(&g, &s, g.from_forma()).unwrap();
        let all = p.world_at(t);
        let n = g.nodes().unwrap();
        let c = n.iter().position(|n| n.parent == Some(i)).unwrap();
        let (lo, hi) = g.mesh_bounds(n[c].mesh.unwrap()).unwrap();
        m_point(&all[c], scale(add(lo, hi), 0.5))
    };
    let (a, b) = (middle(0.0), middle(0.7));
    assert!(len(sub(a, b)) < 0.01, "{a:?} {b:?}");
}

#[test]
fn borrowed_clips_keep_their_pose_and_their_feet() {
    let lender = include_bytes!("../examples/iskelet.glb");
    let opts = Options {
        files: vec![("verici.glb".into(), lender.to_vec())],
        ..Options::default()
    };
    let names = kimilti::files("figür a: otomatik\na: oyna \"verici.glb\" \"vur\"", None);
    assert_eq!(names, ["verici.glb"]);
    let play = |glb: &[u8], what: &str| {
        let out = animate(
            glb,
            &format!("figür adam: otomatik\nadam: oyna {what}"),
            &opts,
        );
        out.map(|o| Glb::parse(&o.glb).unwrap())
    };
    // Where each node is in the animation of this name.
    let at = |g: &Glb, name: &str, t: f64| -> HashMap<String, M4> {
        let nodes = g.nodes().unwrap();
        let all = g.json["animations"].as_array().unwrap();
        let a = all.iter().rfind(|a| a["name"] == name).unwrap();
        let mut now: Vec<(V3, Q, V3)> = nodes.iter().map(|n| (n.t, n.r, n.s)).collect();
        for c in a["channels"].as_array().unwrap() {
            let s = &a["samplers"][c["sampler"].as_u64().unwrap() as usize];
            let read =
                |k: &str, n: usize| g.accessor_f32(s[k].as_u64().unwrap() as usize, n).unwrap();
            let times = read("input", 1);
            let k = times
                .partition_point(|x| *x <= t + 1e-6)
                .clamp(1, times.len())
                - 1;
            let i = c["target"]["node"].as_u64().unwrap() as usize;
            match c["target"]["path"].as_str().unwrap() {
                "translation" => now[i].0.copy_from_slice(&read("output", 3)[3 * k..][..3]),
                "rotation" => now[i].1.copy_from_slice(&read("output", 4)[4 * k..][..4]),
                _ => {}
            }
        }
        let mut out = HashMap::new();
        for (i, n) in nodes.iter().enumerate() {
            let mut m = m_trs(now[i].0, now[i].1, now[i].2);
            let mut up = n.parent;
            while let Some(p) = up {
                m = m_mul(&m_trs(now[p].0, now[p].1, now[p].2), &m);
                up = nodes[p].parent;
            }
            out.insert(n.name.clone(), m);
        }
        out
    };
    let place = |m: &HashMap<String, M4>, n: &str| m_point(&m[n], [0.0; 3]);
    let source = Glb::parse(lender).unwrap();
    // The same body: the same clip, whatever it is.
    for clip in ["vur", "tekme", "yuvarlan"] {
        let own = play(lender, &format!("\"verici.glb\" \"{clip}\"")).unwrap();
        for k in 0..20 {
            let t = k as f64 / 30.0;
            let (a, b) = (at(&source, clip, t), at(&own, "kimilti", t));
            for n in ["kafa", "sol_ayak", "sag_alt_kol", "sol_alt_bacak"] {
                let off = len(sub(place(&a, n), place(&b, n)));
                assert!(off < 0.02, "{clip} {n} at {t}: {off}");
            }
        }
    }
    // A body twice the size, facing elsewhere, under other names: twice the way, its own way.
    let mut big = source.clone();
    big.json.as_object_mut().unwrap().remove("animations");
    let root = big.json["nodes"].as_array().unwrap().len();
    let q = q_axis_angle([0.0, 1.0, 0.0], 90.0);
    let tops = big.json["scenes"][0]["nodes"].clone();
    let nodes = big.json["nodes"].as_array_mut().unwrap();
    nodes.push(json!({"name": "dev", "children": tops, "scale": [2.0, 2.0, 2.0], "rotation": q}));
    big.json["scenes"][0]["nodes"] = json!([root]);
    let big = play(&big.to_bytes(), "\"verici.glb\" atla").unwrap();
    let way = |g: &Glb, name: &str| {
        let of = |t: f64| place(&at(g, name, t), "kalca");
        sub(of(10.0), of(0.0))
    };
    let (a, b) = (way(&source, "atla"), way(&big, "kimilti"));
    assert!(a[0] > 1.0, "{a:?}");
    assert!(
        close_to(b, scale(q_rot(q, a), 2.0), 0.02),
        "{b:?}, not twice {a:?}"
    );
    // On the spot it goes nowhere, and says how fast its feet would take it.
    let still = play(lender, "\"verici.glb\" koş, yerinde").unwrap();
    assert!(len(way(&still, "kimilti")) < 0.02);
    let all = still.json["animations"].as_array().unwrap();
    let speed = all[all.len() - 1]["extras"]["kimilti"]["speed"].as_f64();
    assert!(speed.unwrap() > 2.0, "{speed:?}");
    let thrice = "figür a: otomatik\na: oyna \"verici.glb\" vur, tekrar=3";
    let report = animate(lender, thrice, &opts).unwrap().report;
    assert_eq!(report.nodes, [("a".to_string(), 1, 3)]);
    let error = |what: &str| play(lender, what).err().unwrap();
    assert!(error("\"yok.glb\"").contains("yok.glb"));
    assert!(error("\"verici.glb\"").contains("several clips"));
    assert!(error("\"verici.glb\" uç").contains("no clip"));
    assert!(error("\"verici.glb\" vur\nadam: yürü").contains("klip of their own"));
    assert!(error("\"verici.glb\" vur, git-gel").contains("does not apply"));
}

fn close_to(a: V3, b: V3, off: f64) -> bool {
    len(sub(a, b)) < off
}

#[test]
fn bodies_of_parts_borrow_clips_and_stay_on_the_floor() {
    let model = include_bytes!("../examples/aktar.glb");
    let g = Glb::parse(model).unwrap();
    let nodes = g.nodes().unwrap();
    let all = g.json["animations"].as_array().unwrap();
    let names: Vec<&str> = all.iter().map(|a| a["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["selamla", "tekme", "yuvarlan", "koş_loop"]);
    // At rest in the clip, each of the three stands straight on its own feet.
    for c in all[0]["channels"].as_array().unwrap() {
        let i = c["target"]["node"].as_u64().unwrap() as usize;
        if !nodes[i].name.contains("baldir") || c["target"]["path"] != "rotation" {
            continue;
        }
        let s = &all[0]["samplers"][c["sampler"].as_u64().unwrap() as usize];
        let q = g
            .accessor_f32(s["output"].as_u64().unwrap() as usize, 4)
            .unwrap();
        let turned = q_angle([q[0], q[1], q[2], q[3]], nodes[i].r);
        assert!(turned < 8.0, "{} leans {turned}", nodes[i].name);
    }
}

#[test]
fn animals_borrow_clips_whatever_bones_they_are_made_of() {
    // A horse with feet walks off, then rears; others of the same size but other bones, some with
    // a joint more in the hind leg and feet kept apart, do the same.
    let words = "süre 3\nfigür at: otomatik\nat: yürü (0,0,1.5), 0..2\nat: şahlan, 2..3";
    let own = animate(&animal("rigify"), words, &Options::default()).unwrap();
    let opts = Options {
        files: vec![
            ("at.glb".into(), own.glb.clone()),
            (
                "kurt.glb".into(),
                include_bytes!("../examples/kurt.glb").to_vec(),
            ),
            (
                "insan.glb".into(),
                include_bytes!("../examples/iskelet.glb").to_vec(),
            ),
        ],
        ..Options::default()
    };
    let n = 90;
    let (names, want) = replay(&own.glb, n);
    let at = |names: &[String], m: &[M4], bone: &str| {
        let k = names.iter().position(|x| x == bone).unwrap();
        m_point(&m[k], [0.0; 3])
    };
    let play = |how: &str, what: &str| {
        let words = format!("figür at: otomatik\nat: oyna {what}");
        animate(&animal(how), &words, &opts)
    };
    for (how, hind, fore) in [
        ("rigify", "foot.L", "front_foot.R"),
        ("three", "IKBackLeg.L", "IKFrontLeg.R"),
        ("biped", "Bip01 L Foot", "Bip01 R Hand"),
        ("words", "LeftHindHoof", "RightFrontHoof"),
        ("türkçe", "sol_arka_ayak", "sag_on_ayak"),
    ] {
        let out = play(how, "\"at.glb\"").unwrap();
        assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
        assert_eq!(out.glb, play(how, "\"at.glb\"").unwrap().glb);
        let (mine, got) = replay(&out.glb, n);
        for k in 0..=n {
            for (a, b) in [(hind, "foot.L"), (fore, "front_foot.R"), ("Head", "Head")] {
                let off = sub(at(&mine, &got[k], a), at(&names, &want[k], b));
                assert!(len(off) < 0.06, "{how} {a} {k}: {off:?}");
            }
        }
    }
    // One made of parts lends as well; a wolf's howl lifts the head of a horse.
    let (names, got) = replay(&play("three", "\"kurt.glb\" ulu").unwrap().glb, n);
    let high = |k: usize| at(&names, &got[k], "Head")[1];
    assert!((0..=n).all(|k| high(k) > 1.7), "{}", high(n / 2));
    let low = (0..=n).map(|k| at(&names, &got[k], "IKFrontLeg.L")[1]);
    assert!(low.fold(0.0, f64::max) < 0.2);
    // Grazing, its head goes down, and not into the ground.
    let (names, got) = replay(&play("words", "\"kurt.glb\" ye").unwrap().glb, n);
    let low = (0..=n).map(|k| at(&names, &got[k], "Head")[1]);
    let low = low.fold(f64::MAX, f64::min);
    assert!((0.05..0.9).contains(&low), "{low}");
    // Two legs and four do not mix.
    let error = play("words", "\"insan.glb\" vur").err().unwrap();
    assert!(error.contains("two-legged"), "{error}");
    let man = include_bytes!("../examples/iskelet.glb");
    let words = "figür a: otomatik\na: oyna \"kurt.glb\" ulu";
    let error = animate(man, words, &opts).err().unwrap();
    assert!(error.contains("animal"), "{error}");
}

#[test]
fn one_clip_leads_to_another_without_sliding() {
    let src =
        "figür adam: otomatik\nklip bekle, döngü\nadam: bekle\nklip yürü, döngü\nadam: yürü\n\
               klip koş, döngü\nadam: koş\nklip git\nadam: yürü (0,0,3)\n\
               geçiş bekle -> yürü -> koş -> bekle\ngeçiş koş -> yürü, 0.6\n";
    let n = 120;
    let all = clips(&skeleton("mixamorig:"), src, n);
    let of = |name: &str| all.iter().find(|c| c.0 == name).unwrap();
    let names = &of("yürü_koş").2;
    let k = |b: &str| names.iter().position(|x| x.ends_with(b)).unwrap();
    let place = |m: &[M4], b: &str| m_point(&m[k(b)], [0.0; 3]);
    for (from, to) in [
        ("bekle", "yürü"),
        ("yürü", "koş"),
        ("koş", "bekle"),
        ("koş", "yürü"),
    ] {
        let (a, b) = (of(&format!("{from}_loop")), of(&format!("{to}_loop")));
        let (name, facts, _, frames) = of(&format!("{from}_{to}"));
        // It begins as the one does, and ends where the other begins.
        for (x, y) in [(&frames[0], &a.3[0]), (&frames[n], &b.3[0])] {
            let off = x.iter().zip(y).flat_map(|(p, q)| p.iter().zip(q));
            let off = off.map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
            assert!(off < 1e-3, "{name}: {off}");
        }
        let speeds: Vec<f64> = (0..2)
            .map(|i| facts["speeds"][i].as_f64().unwrap())
            .collect();
        assert_eq!(speeds[0], a.1["speed"].as_f64().unwrap());
        assert_eq!(speeds[1], b.1["speed"].as_f64().unwrap());
        assert_eq!(facts["loop"], false);
        // On the ground that goes by, a foot that is down for a while stays where it is.
        let whole = animate(&skeleton("mixamorig:"), src, &Options::default()).unwrap();
        let long = whole.report.clips.iter().find(|c| c.0 == *name).unwrap().1;
        assert!((0.3..1.3).contains(&long) && (from != "koş" || to != "yürü" || long == 0.6));
        for foot in [":LeftFoot", ":RightFoot"] {
            let at = |i: usize| {
                let t = long * i as f64 / n as f64;
                let way = speeds[0] * t + (speeds[1] - speeds[0]) * t * t / (2.0 * long);
                add(place(&frames[i], foot), [0.0, 0.0, way])
            };
            let mut i = 0;
            while i <= n {
                let from = i;
                while i <= n && at(i)[1] < 0.083 {
                    i += 1;
                }
                // Not just as it lands or leaves.
                if i > from + 12 {
                    for j in from + 5..i - 5 {
                        let d = sub(at(j), at(from + 5));
                        assert!(d[0].hypot(d[2]) < 0.03, "{name} {foot} {j}: {d:?}");
                    }
                }
                i += 1;
            }
        }
        // Knees bend ahead, never back.
        for (i, m) in frames.iter().enumerate() {
            for s in [":Left", ":Right"] {
                let [hip, knee, foot] =
                    ["UpLeg", "Leg", "Foot"].map(|b| place(m, &format!("{s}{b}")));
                let line = norm(sub(foot, hip));
                let bend = sub(knee, hip);
                let bend = sub(bend, scale(line, dot(bend, line)));
                let front = cross([1.0, 0.0, 0.0], line);
                let front = if front[2] > 0.0 {
                    front
                } else {
                    scale(front, -1.0)
                };
                assert!(dot(bend, front) > -0.02, "{name} {s} {i}: {bend:?}");
            }
        }
    }
    let error = |more: &str| {
        let src = format!("{src}{more}");
        let e = animate(&skeleton("mixamorig:"), &src, &Options::default());
        e.err().unwrap()
    };
    assert!(error("geçiş yürü -> uç").contains("no klip 'uç'"));
    assert!(error("geçiş git -> bekle").contains("stays in place"));
    assert!(error("geçiş yürü -> koş, 2").contains("'yürü_koş' already"));
    assert!(error("geçiş yürü").contains("geçiş yürü -> koş"));
    assert!(error("geçiş yürü -> bekle, 90").contains("seconds"));
}

#[test]
fn clips_go_round_without_sliding() {
    let src =
        "figür adam: otomatik\nklip bekle, döngü\nadam: bekle\nklip yürü, döngü\nadam: yürü\n\
               klip koş, döngü\nadam: koş\nklip öl\nadam: öl\n\
               dönüş bekle yürü koş, sol sağ\ndönüş bekle, sol 180\ndönüş bekle, sağ 90, yerinde\n\
               turn yürü, left 30\n";
    let n = 120;
    let all = clips(&skeleton("mixamorig:"), src, n);
    let whole = animate(&skeleton("mixamorig:"), src, &Options::default()).unwrap();
    let of = |name: &str| all.iter().find(|c| c.0.trim_end_matches("_loop") == name);
    let yaw = |d: f64, p: V3| {
        let (s, c) = d.to_radians().sin_cos();
        [c * p[0] + s * p[2], p[1], c * p[2] - s * p[0]]
    };
    for (name, from, turn) in [
        ("bekle_sol", "bekle", 90.0),
        ("bekle_sağ", "bekle", -90.0),
        ("bekle_sol_180", "bekle", 180.0),
        ("bekle_sağ_90", "bekle", 0.0),
        ("yürü_sol", "yürü", 0.0),
        ("yürü_sağ", "yürü", 0.0),
        ("yürü_left_30", "yürü", 0.0),
        ("koş_sol", "koş", 0.0),
        ("koş_sağ", "koş", 0.0),
    ] {
        let (_, facts, names, frames) = of(name).unwrap_or_else(|| panic!("{name}"));
        let k = |b: &str| names.iter().position(|x| x.ends_with(b)).unwrap();
        let place = |m: &[M4], b: &str| m_point(&m[k(b)], [0.0; 3]);
        let long = whole.report.clips.iter();
        let long = long.filter(|c| c.0.trim_end_matches("_loop") == name);
        let long = long.map(|c| c.1).next().unwrap();
        let fact = |f: &str| facts[f].as_f64().unwrap_or(0.0);
        assert_eq!(fact("turn"), turn, "{name}");
        let (speed, rate) = (fact("speed"), fact("turn_speed"));
        let was = of(from).unwrap();
        assert_eq!(speed, was.1["speed"].as_f64().unwrap(), "{name}");
        assert_eq!(facts["loop"], from != "bekle");
        // It ends as it began, but for the way it faces.
        for b in [":Head", ":LeftHand", ":LeftFoot", ":RightFoot"] {
            let (p, q) = (place(&frames[0], b), place(&frames[n], b));
            let d = sub(yaw(turn, p), q);
            assert!(len(d) < 2e-3, "{name} {b}: {d:?}");
        }
        // It goes the way it says: to the left is +, and leans there.
        if name.contains("sol") || name.contains("left") {
            assert!(rate + turn > 0.0, "{name}");
        } else {
            assert!(rate + turn < 0.0, "{name}");
        }
        if from != "bekle" {
            let side = |m: &[M4]| place(m, ":Head")[0] - place(m, ":Hips")[0];
            let lean: f64 = (0..n).map(|i| side(&frames[i])).sum::<f64>() / n as f64;
            assert!(lean * rate > 0.0, "{name} {lean}");
        }
        // Driven as the facts say, a foot that is down moves no more than it did straight on.
        let slide = |frames: &[Vec<M4>], rate: f64, foot: &str| {
            let r = rate.to_radians();
            let at = |i: usize| {
                let t = long * i as f64 / n as f64;
                let (x, z) = match r == 0.0 {
                    true => (0.0, speed * t),
                    false => (speed * (1.0 - (r * t).cos()) / r, speed * (r * t).sin() / r),
                };
                add([x, 0.0, z], yaw(rate * t, place(&frames[i], foot)))
            };
            let low = (0..=n).map(|i| at(i)[1]).fold(f64::MAX, f64::min);
            let (mut i, mut most) = (0, None::<f64>);
            while i <= n {
                let from = i;
                while i <= n && at(i)[1] < low + 0.015 {
                    i += 1;
                }
                // Not just as it lands or leaves.
                if i > from + 6 {
                    for j in from + 3..i - 3 {
                        let d = sub(at(j), at(from + 3));
                        most = Some(most.unwrap_or(0.0).max(d[0].hypot(d[2])));
                    }
                }
                i += 1;
            }
            most
        };
        for foot in [":LeftFoot", ":RightFoot"] {
            let (old, new) = (slide(&was.3, 0.0, foot), slide(frames, rate, foot));
            // Running, a foot hardly lands before it leaves.
            assert!(new.is_some() || from == "koş", "{name} {foot}");
            let (old, new) = (old.unwrap_or(0.02), new.unwrap_or(0.0));
            assert!(new < old + 0.01, "{name} {foot}: {new}, not {old}");
        }
    }
    let error = |more: &str| {
        let src = format!("{src}{more}");
        let e = animate(&skeleton("mixamorig:"), &src, &Options::default());
        e.err().unwrap()
    };
    assert!(error("dönüş uç, sol").contains("no klip 'uç'"));
    assert!(error("dönüş öl, sol").contains("on its feet"));
    assert!(error("dönüş yürü").contains("dönüş bekle yürü koş"));
    assert!(error("dönüş yürü, sol 400").contains("360"));
    assert!(error("dönüş bekle, sağ 90").contains("'bekle_sağ_90' already"));
    let bare = "klip a, döngü\n\"mixamorig:Hips\": döndür y 5, 0..1\ndönüş a, sol";
    let e = animate(&skeleton("mixamorig:"), bare, &Options::default());
    let e = e.err().unwrap();
    assert!(e.contains("figür"), "{e}");
}

#[test]
fn clips_go_every_way_facing_ahead() {
    let src =
        "figür adam: otomatik\nklip bekle, döngü\nadam: bekle\nklip yürü, döngü\nadam: yürü\n\
               klip koş, döngü\nadam: koş\nklip gerile, döngü\nadam: gerile\n\
               yön yürü koş, hepsi\ndirection yürü, left\n\
               dönüş gerile, sol\ngeçiş yürü -> gerile\n";
    let n = 120;
    let all = clips(&skeleton("mixamorig:"), src, n);
    let of = |name: &str| {
        let c = all.iter().find(|c| c.0 == name);
        c.unwrap_or_else(|| panic!("{name}"))
    };
    let whole = animate(&skeleton("mixamorig:"), src, &Options::default()).unwrap();
    let h = 0.5f64.sqrt();
    for (end, x, z) in [
        ("yan_sol", 1.0, 0.0),
        ("yan_sağ", -1.0, 0.0),
        ("geri", 0.0, -1.0),
        ("sol_ön", h, h),
        ("sağ_ön", -h, h),
        ("sol_geri", h, -h),
        ("sağ_geri", -h, -h),
        ("side_left", 1.0, 0.0),
    ] {
        for from in ["yürü", "koş"] {
            if from == "koş" && end == "side_left" {
                continue;
            }
            let name = format!("{from}_{end}_loop");
            let (was, (_, facts, names, frames)) = (of(&format!("{from}_loop")), of(&name));
            let k = |b: &str| names.iter().position(|x| x.ends_with(b)).unwrap();
            let place = |m: &[M4], b: &str| m_point(&m[k(b)], [0.0; 3]);
            for (i, want) in [x, 0.0, z].iter().enumerate() {
                let got = facts["way"][i].as_f64().unwrap();
                assert!((got - want).abs() < 1e-3, "{name} {got} {want}");
            }
            let speed = facts["speed"].as_f64().unwrap();
            let part = speed / was.1["speed"].as_f64().unwrap();
            assert!((0.6..0.95).contains(&part), "{name} {part}");
            assert_eq!(facts["loop"], true);
            for b in [":Head", ":LeftHand", ":LeftFoot", ":RightFoot"] {
                let d = len(sub(place(&frames[0], b), place(&frames[n], b)));
                assert!(d < 2e-3, "{name} {b} {d}");
            }
            // The shoulders are as square to the front as they were, all in all.
            let square = |all: &[Vec<M4>]| {
                let sum = all[..n].iter().fold([0.0; 3], |s, m| {
                    add(s, sub(place(m, ":LeftArm"), place(m, ":RightArm")))
                });
                norm(sum)
            };
            let turned = len(sub(square(frames), square(&was.3)));
            assert!(turned < 0.06, "{name} {turned}");
            // Driven that way, a foot that is down moves no more than it did.
            let long = whole.report.clips.iter().find(|c| c.0 == name).unwrap().1;
            let slide = |frames: &[Vec<M4>], way: V3, foot: &str| {
                let at = |i: usize| {
                    let gone = scale(way, long * i as f64 / n as f64);
                    add(gone, place(&frames[i], foot))
                };
                let low = (0..=n).map(|i| at(i)[1]).fold(f64::MAX, f64::min);
                let (mut i, mut most) = (0, 0.0f64);
                while i <= n {
                    let from = i;
                    while i <= n && at(i)[1] < low + 0.015 {
                        i += 1;
                    }
                    if i > from + 6 {
                        for j in from + 3..i - 3 {
                            let d = sub(at(j), at(from + 3));
                            most = most.max(d[0].hypot(d[2]));
                        }
                    }
                    i += 1;
                }
                most
            };
            for foot in [":LeftFoot", ":RightFoot"] {
                let old = [0.0, 0.0, was.1["speed"].as_f64().unwrap()];
                let old = slide(&was.3, old, foot);
                let new = slide(frames, scale([x, 0.0, z], speed), foot);
                assert!(
                    new < old.max(0.02) + 0.01,
                    "{name} {foot}: {new}, not {old}"
                );
            }
        }
    }
    // Others know now when a clip does not go ahead.
    assert_eq!(of("gerile_sol_loop").1["way"][2].as_f64(), Some(-1.0));
    let ways = &of("yürü_gerile").1["ways"];
    assert_eq!(
        (ways[0][2].as_f64(), ways[1][2].as_f64()),
        (Some(1.0), Some(-1.0))
    );
    let error = |more: &str| {
        let src = format!("{src}{more}");
        let e = animate(&skeleton("mixamorig:"), &src, &Options::default());
        e.err().unwrap()
    };
    assert!(error("yön uç, sol").contains("no klip 'uç'"));
    assert!(error("yön bekle, sol").contains("does not walk ahead"));
    assert!(error("yön gerile, sol").contains("does not walk ahead"));
    assert!(error("yön yürü").contains("hepsi"));
    assert!(error("yön yürü, yukarı").contains("hepsi"));
}

#[test]
fn a_weapon_stays_up_whatever_the_rest_does() {
    let scene = include_bytes!("../examples/silahli.glb");
    let head = "figür adam: otomatik\n";
    let src = format!(
        "{head}klip dur, döngü\nadam: bekle\nadam: duruş tüfek tufek\n\
         klip koş, döngü\nadam: koş\nadam: duruş tüfek tufek\n\
         klip in, döngü\nadam: bekle\nadam: stance rifle tufek, ready\n\
         klip sol, döngü\nadam: yürü\nadam: duruş tabanca silah, sol\n\
         klip kalkan, döngü\nadam: yürü\nadam: duruş kılıç-kalkan kilic kalkan\n\
         klip at\nadam: duruş tüfek tufek\nadam: ateş, 0.2..1.1\n\
         yön koş, sol\ndönüş dur, sol\ngeçiş dur -> koş\ngeçiş in -> dur\n"
    );
    let n = 40;
    let all = clips(scene, &src, n);
    let of = |name: &str| {
        let c = all.iter().find(|c| c.0.trim_end_matches("_loop") == name);
        c.unwrap_or_else(|| panic!("{name}"))
    };
    let k = |b: &str| of("dur").2.iter().position(|x| x == b).unwrap();
    // Made pointing to +X, like the figure.
    let points = |m: &[M4], thing: &str, way: V3| norm(m_dir(&m[k(thing)], way));
    let ahead = [1.0, 0.0, 0.0];
    // Where each stands in the scene, its nodes being at the origin.
    let place = |thing: &str| match thing {
        "kalkan" => [0.3, 0.3, -0.9],
        _ => [0.0, 0.2, -0.9],
    };
    for name in ["dur", "koş", "koş_yan_sol", "dur_koş", "sol"] {
        let thing = if name == "sol" { "silah" } else { "tufek" };
        for (i, m) in of(name).3.iter().enumerate() {
            let off = len(sub(points(m, thing, ahead), ahead));
            assert!(off < 0.02, "{name} {i}: {off}");
        }
    }
    // Turned on the spot it ends to the left, lowered it points down.
    let end = points(&of("dur_sol").3[n], "tufek", ahead);
    assert!(len(sub(end, [0.0, 0.0, -1.0])) < 0.03, "{end:?}");
    assert!(points(&of("in").3[0], "tufek", ahead)[1] < -0.3);
    assert!(points(&of("in_dur").3[n], "tufek", ahead)[1].abs() < 0.02);
    // Both hands keep their place on it.
    for name in ["koş", "koş_yan_sol"] {
        let frames = &of(name).3;
        for side in ["sol", "sag"] {
            let on = |m: &[M4]| {
                let back = m_inverse(&m[k("tufek")]).unwrap();
                let l = m_mul(&back, &m[k(&format!("{side}_alt_kol"))]);
                // The skeleton's arms end 0.25 along from the elbow.
                m_point(&l, [0.0, 0.25, 0.0])
            };
            let first = on(&frames[0]);
            for m in frames {
                assert!(len(sub(on(m), first)) < 0.02, "{name} {side}");
            }
        }
    }
    // Left-handed the other arm has it; the shield is before the left one.
    let near = |name: &str, thing: &str, side: &str| {
        let m = &of(name).3[0];
        let elbow = m_point(&m[k(&format!("{side}_alt_kol"))], [0.0; 3]);
        let rest = place(thing);
        len(sub(m_point(&m[k(thing)], rest), elbow))
    };
    assert!(near("kalkan", "kalkan", "sol") < near("kalkan", "kalkan", "sag"));
    assert!(near("kalkan", "kilic", "sag") < near("kalkan", "kilic", "sol"));
    // It kicks up as it fires, and is back after that.
    let high = |i: usize| points(&of("at").3[i], "tufek", ahead)[1];
    let most = (0..=n).map(high).fold(0.0, f64::max);
    assert!(
        (0.05..0.2).contains(&most) && high(0).abs() < 0.01 && high(n).abs() < 0.01,
        "{most}"
    );

    let error = |line: &str| {
        let src = format!("{head}klip a\nadam: bekle, 0..2\n{line}");
        animate(scene, &src, &Options::default()).err().unwrap()
    };
    assert!(error("adam: duruş mızrak").contains("tüfek/rifle"));
    assert!(error("adam: duruş yumruk silah").contains("tüfek/rifle"));
    assert!(error("adam: duruş tüfek yok").contains("yok"));
    assert!(error("adam: duruş tüfek tufek\nadam: duruş yumruk").contains("two duruş"));
    assert!(error("adam: tut kilic, elde\nadam: duruş kılıç kilic").contains("held already"));
    let wolf = include_bytes!("../examples/kurt.glb");
    let four =
        "figür govde: ön-bacaklar=sol_on_ust sag_on_ust, arka-bacaklar=sol_arka_ust sag_arka_ust";
    let four = format!("{four}\ngovde: duruş yumruk");
    let e = animate(wolf, &four, &Options::default());
    let e = e.err().unwrap();
    assert!(e.contains("two arms"), "{e}");
}

#[test]
fn weapons_are_drawn_and_put_back() {
    let scene = include_bytes!("../examples/kusam.glb");
    let head = "figür adam: otomatik\n";
    let src = format!(
        "{head}klip sırtta, döngü\nadam: yürü\nadam: kuşan tüfek tufek sarjor\n\
         klip tut, döngü\nadam: bekle\nadam: duruş tüfek tufek sarjor\n\
         klip çek\nsüre 1.5\nadam: bekle\nadam: silah-çek tüfek tufek sarjor, 0.2..1.2\n\
         klip koy\nsüre 1.5\nadam: bekle\nadam: holster rifle tufek sarjor, 0.2..1.2\n\
         klip iki\nsüre 3\nadam: bekle\nadam: draw pistol silah, 0.2..0.8\n\
         adam: kılıfla tabanca silah, 1.6..2.2\n\
         klip doldur\nsüre 2\nadam: bekle\nadam: duruş tüfek tufek sarjor\nadam: doldur, 0..2\n"
    );
    let n = 120;
    let all = clips(scene, &src, n);
    let of = |name: &str| {
        let c = all.iter().find(|c| c.0.trim_end_matches("_loop") == name);
        c.unwrap_or_else(|| panic!("{name}"))
    };
    let k = |b: &str| of("çek").2.iter().position(|x| x == b).unwrap();
    // Where they stand in the scene.
    let mid = |m: &[M4], thing: &str| {
        let at = match thing {
            "silah" => [0.43, 0.13, 0.9],
            "sarjor" => [0.06, 0.11, 0.9],
            _ => [-0.1, 0.2, 0.9],
        };
        m_point(&m[k(thing)], at)
    };
    let near = |a: V3, b: V3| len(sub(a, b));
    let (worn, held) = (&of("sırtta").3, &of("tut").3[0]);
    // On the back it goes along with the walk, behind the body, pointing down.
    let way = |m: &[M4]| norm(m_dir(&m[k("tufek")], [1.0, 0.0, 0.0]));
    for m in worn {
        assert!(mid(m, "tufek")[0] < -0.1 && way(m)[1] < -0.6);
    }
    // Drawn, it is where the stance has it; put back, where it was.
    let (draw, stow) = (&of("çek").3, &of("koy").3);
    assert!(near(mid(&draw[n], "tufek"), mid(held, "tufek")) < 0.01);
    assert!(near(mid(&stow[0], "tufek"), mid(held, "tufek")) < 0.01);
    assert!(near(mid(&draw[0], "tufek"), mid(&stow[n], "tufek")) < 0.01);
    assert!(mid(&draw[0], "tufek")[0] < -0.1);
    // And nothing jumps on the way: no more than 5 m/s.
    for (name, long) in [("çek", 1.5), ("koy", 1.5), ("iki", 3.0), ("doldur", 2.0)] {
        for thing in ["tufek", "sarjor", "silah"] {
            for (i, w) in of(name).3.windows(2).enumerate() {
                let d = near(mid(&w[0], thing), mid(&w[1], thing)) * n as f64 / long;
                assert!(d < 5.0, "{name} {thing} {i}: {d}");
            }
        }
    }
    let two = &of("iki").3;
    assert!(near(mid(&two[0], "silah"), mid(&two[n], "silah")) < 0.01);
    assert!(mid(&two[n / 2], "silah")[1] > mid(&two[0], "silah")[1] + 0.3);
    // The magazine leaves the gun and comes back to it.
    let off = |m: &[M4]| {
        let back = m_inverse(&m[k("tufek")]).unwrap();
        len(sub(m_point(&back, mid(m, "sarjor")), [0.06, 0.11, 0.9]))
    };
    let load = &of("doldur").3;
    assert!(off(&load[0]) < 1e-3 && off(&load[n]) < 1e-3 && off(&load[n / 2]) > 0.25);
    assert!(draw.iter().chain(worn).all(|m| off(m) < 0.02));

    let error = |line: &str| {
        let src = format!("{head}klip a\nadam: bekle, 0..3\n{line}");
        animate(scene, &src, &Options::default()).err().unwrap()
    };
    assert!(error("adam: doldur").contains("in hand"));
    assert!(error("adam: silah-çek tabanca").contains("name of the weapon"));
    assert!(error("adam: duruş kılıç kilic\nadam: doldur").contains("in hand"));
    let twice = "adam: silah-çek tabanca silah, 0..1\nadam: silah-çek tabanca silah, 2..3";
    assert!(error(twice).contains("take turns"));
}

#[test]
fn blows_tell_by_side_and_place() {
    let scene = include_bytes!("../examples/vurulma.glb");
    let head = "figür adam: otomatik\n";
    let words = [
        "",
        ", arkadan",
        ", soldan",
        ", sağdan",
        ", kafa",
        ", karın",
        ", arkadan, kafa",
        ", from-left, head",
    ];
    let mut src = head.to_string();
    for (i, w) in words.iter().enumerate() {
        src += &format!("klip v{i}\nadam: sarsıl{w}\nklip o{i}\nadam: öl{w}\n");
        let up = "adam: doğrul, 1.5..3.5, devam";
        src += &format!("klip k{i}\nadam: öl{w}, 0..1.5\n{up}\n");
    }
    src +=
        "klip diz\nadam: öl, dizüstü\nklip uç\nadam: die, blown\nklip sert\nadam: sarsıl, sert\n\
            klip silah\nadam: duruş tüfek tufek\nadam: öl, sağdan\n";
    let n = 105;
    let all = clips(scene, &src, n);
    let of = |name: &str| {
        let c = all.iter().find(|c| c.0 == name);
        &c.unwrap_or_else(|| panic!("{name}")).3
    };
    let names = &all[0].2;
    let k = |b: &str| names.iter().position(|x| x == b).unwrap();
    let at = |m: &[M4], b: &str| m_point(&m[k(b)], [0.0; 3]);
    // Its front is +X, its right +Z. How far the head goes at most, each way.
    let most = |name: &str, c: usize| {
        let all = of(name)
            .iter()
            .map(|m| at(m, "kafa")[c] - at(&of(name)[0], "kafa")[c]);
        all.fold(0.0f64, |a, b| if b.abs() > a.abs() { b } else { a })
    };
    assert!(most("v0", 0) < -0.1 && most("v1", 0) > 0.1);
    assert!(most("v2", 2) > 0.1 && most("v3", 2) < -0.1);
    assert!(most("v5", 1) < -0.15);
    assert!(most("sert", 0) < 1.2 * most("v0", 0));
    // Down they lie on the floor, the way they were struck.
    for (name, x, z) in [
        ("o0", -0.6, 0.0),
        ("o1", 0.6, 0.0),
        ("o2", 0.0, 0.6),
        ("o3", 0.0, -0.6),
        ("diz", 0.6, 0.0),
        ("uç", -1.5, 0.0),
    ] {
        let m = &of(name)[n];
        let (h, hips) = (at(m, "kafa"), at(m, "kalca"));
        assert!(h[1] < 0.45 && hips[1] < 0.45, "{name} {h:?} {hips:?}");
        assert!(h[0] * x >= x * x && h[2] * z >= z * z, "{name} {h:?}");
    }
    // And get up from there with no jump, to stand where they stood.
    for i in 0..words.len() {
        let frames = of(&format!("k{i}"));
        for (a, b) in frames.iter().zip(&frames[1..]) {
            for part in ["kalca", "kafa", "sol_alt_kol", "sag_alt_kol"] {
                let d = len(sub(at(a, part), at(b, part)));
                assert!(d < 0.28, "k{i} {part} {d}");
            }
        }
        assert!(len(sub(at(&frames[n], "kafa"), at(&frames[0], "kafa"))) < 0.02);
    }
    // The rifle leaves the hands and lies flat.
    let gun = |m: &[M4]| m_point(&m[k("tufek")], [0.0, 0.2, 0.9]);
    let frames = of("silah");
    assert!(gun(&frames[0])[1] > 1.1 && gun(&frames[n])[1] < 0.12);
    assert!(m_dir(&frames[n][k("tufek")], [1.0, 0.0, 0.0])[1].abs() < 0.02);

    let error = |line: &str| {
        let src = format!("{head}klip a\n{line}");
        animate(scene, &src, &Options::default()).err().unwrap()
    };
    assert!(error("adam: sarsıl, soldan, sağdan").contains("one side"));
    assert!(error("adam: sarsıl, savrularak").contains("savrularak"));
    assert!(error("adam: öl, arkadan, savrularak").contains("blast in front"));
    let far = "adam: öl, savrularak, 0..1.6\nadam: doğrul, 1.6..3.6, devam";
    assert!(error(far).contains("klip of its own"));
}

#[test]
fn blows_tell_on_partners_riders_and_beasts() {
    let figures = |script: &str| {
        let lines = script.split("--- hareket ---").nth(1).unwrap().lines();
        let lines = lines.filter(|l| l.starts_with("figür"));
        lines.map(|l| l.to_string() + "\n").collect::<String>()
    };
    let at = |all: &[Clip], name: &str, part: &str, frame: usize, p: V3| {
        let c = all.iter().find(|c| c.0 == name).unwrap();
        let k = c.2.iter().position(|x| x == part).unwrap();
        m_point(&c.3[frame][k], p)
    };
    // The one who is struck takes it the way the line says.
    let scene = include_bytes!("../examples/ikili.glb");
    let head = figures(include_str!("../examples/ikili.kimilti"));
    let src = format!(
        "{head}klip a\ngovde: vur govde2, öl\nklip b\ngovde: vur govde2, öl, arkadan\n\
         klip c\ngovde: vur govde2\nklip d\ngovde: vur govde2, karın, sert\n"
    );
    let all = clips(scene, &src, 60);
    let top = |name: &str, f: usize| {
        let of = |p: V3| at(&all, name, "govde2", f, p);
        sub(of([0.0, 1.0, 0.0]), of([0.0; 3]))
    };
    // It faces -X: on its back with the head away, on its face with the head this way.
    assert!(top("a", 60)[0] * top("b", 60)[0] < -0.5);
    let low = |name: &str| (0..=60).map(|f| top(name, f)[1]).fold(1.0, f64::min);
    assert!(low("d") < low("c") - 0.05, "{} {}", low("d"), low("c"));

    // Out of the saddle, away from the side it is struck on (+Z is its right).
    let scene = include_bytes!("../examples/binici.glb");
    let head = figures(include_str!("../examples/binici.kimilti"));
    let fall = |side: &str| {
        format!("at_govde: bekle, 0..3\ngovde: bin at_govde, üstünde\ngovde: öl, {side}, 0.5..2\n")
    };
    let src = format!("{head}klip l\n{}klip r\n{}", fall("soldan"), fall("sağdan"));
    let all = clips(scene, &src, 60);
    let went = |name: &str| {
        let z = |f| at(&all, name, "govde", f, [0.0, 0.9, 0.0])[2];
        z(60) - z(0)
    };
    assert!(
        went("l") > 0.5 && went("r") < -0.5,
        "{} {}",
        went("l"),
        went("r")
    );

    // A beast goes down on the other side, and the rest is told to make no difference.
    let scene = include_bytes!("../examples/kurt.glb");
    let head = figures(include_str!("../examples/kurt.kimilti"));
    let src = format!("{head}klip l\ngovde: öl, soldan\nklip r\ngovde: öl, sağdan\n");
    let all = clips(scene, &src, 20);
    let up = |name: &str| {
        let of = |p: V3| at(&all, name, "govde", 20, p);
        sub(of([0.0, 1.0, 0.0]), of([0.0; 3]))[2]
    };
    assert!(up("l") > 0.9 && up("r") < -0.9);
    let warned = |line: &str| {
        let src = format!("{head}govde: {line}");
        let out = animate(scene, &src, &Options::default()).unwrap();
        out.report
            .warnings
            .iter()
            .any(|w| w.contains("no difference"))
    };
    assert!(warned("sarsıl, kafa") && warned("öl, arkadan") && warned("sarsıl, hafif"));
    assert!(!warned("sarsıl") && !warned("öl, soldan"));
}

#[test]
fn behind_cover_it_is_out_of_sight_until_it_looks() {
    let scene = include_bytes!("../examples/siper.glb");
    let script = include_str!("../examples/siper.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head = script.lines().find(|l| l.starts_with("figür")).unwrap();
    let src = format!(
        "{head}\nklip dur\ngovde: siper sandik\nklip bekle, döngü\ngovde: siper sandik, döngü\n\
         klip üst\ngovde: gözetle sandik\nklip sol\ngovde: peek sandik, left\n\
         klip sağ\ngovde: gözetle sandik, sağ\n\
         klip hepsi\ngovde: siper sandik, 0..0.8\ngovde: siperden-ateş sandik 2, 0.8..3\n\
         govde: gözetle sandik, sol, 3..5\ngovde: kalk, 5..5.8\n\
         klip duvar\ngovde: koş (-2.35,0,0), 0..1.1\ngovde: siper duvar, 1.1..1.7, devam\n\
         govde: gözetle duvar, sağ, 1.7..4, devam\n"
    );
    let n = 160;
    let all = clips(scene, &src, n);
    let of = |name: &str| &all.iter().find(|c| c.0.starts_with(name)).unwrap().3;
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    // The head is a ball 0.18 round; the crate is 1.0 high and 0.45 to either side of it.
    let (h, g) = (k("kafa"), k("govde"));
    let is = |m: &[M4]| m_point(&m[h], [0.0, 1.74, 0.0]);
    let top = |m: &[M4]| is(m)[1];
    assert!(
        (top(&of("dur")[0]) - 1.74).abs() < 0.01,
        "{}",
        top(&of("dur")[0])
    );
    let hidden = |m: &[M4]| top(m) + 0.18 < 1.0;
    assert!(hidden(&of("dur")[n]));
    assert!(of("bekle").iter().all(|m| hidden(m)));
    for (name, side) in [("üst", 0.0), ("sol", -1.0), ("sağ", 1.0)] {
        let all = of(name);
        assert!(hidden(&all[0]) && hidden(&all[n]), "{name}");
        // Its right is +Z.
        let m = is(&all[n / 2]);
        match side == 0.0 {
            true => assert!(m[1] > 1.03 && m[1] < 1.4 && m[2].abs() < 0.1, "{m:?}"),
            false => assert!(side * m[2] > 0.45 && m[1] < 1.0, "{name} {m:?}"),
        }
        // It does not go through the crate, which begins at 0.6.
        for m in all
            .iter()
            .map(|m| is(m))
            .filter(|p| p[2].abs() < 0.45 && p[1] < 1.0)
        {
            assert!(m[0] + 0.18 < 0.63, "{name} {m:?}");
        }
    }
    // One after the other without a jump, and up again in the end.
    let frames = of("hepsi");
    for (a, b) in frames.iter().zip(&frames[1..]) {
        for (i, p) in [
            (h, [0.0, 1.74, 0.0]),
            (g, [0.0, 1.2, 0.0]),
            (k("sol_baldir"), [0.0, 0.21, -0.12]),
            (k("sag_baldir"), [0.0, 0.21, 0.12]),
        ] {
            let d = len(sub(m_point(&a[i], p), m_point(&b[i], p)));
            assert!(d < 0.16, "{d}");
        }
    }
    assert!(len(sub(is(&frames[n]), is(&frames[0]))) < 0.01);
    // Behind a wall higher than itself it only looks round the side.
    let last = is(&of("duvar")[n * 7 / 10]);
    assert!(last[2].abs() > 0.5 && last[0] < -2.2, "{last:?}");

    let error = |line: &str| {
        let src = format!("{head}\nklip a\ngovde: {line}");
        animate(scene, &src, &Options::default()).err().unwrap()
    };
    assert!(error("siper zemin").contains("too low") || error("siper zemin").contains("front"));
    assert!(error("siper duvar").contains("not in front"));
    assert!(error("siper").contains("name of a thing"));
    assert!(error("gözetle sandik, yukarı").contains("unknown option"));
}

#[test]
fn it_lies_down_crawls_and_gets_up() {
    let scene = include_bytes!("../examples/siper.glb");
    let script = include_str!("../examples/siper.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head = script.lines().find(|l| l.starts_with("figür")).unwrap();
    let src = format!(
        "{head}\nklip git\ngovde: yat, 0..1.6\ngovde: sürün 1, 1.6..4.2, devam\n\
         govde: doğrul, 4.2..6.2, devam\nklip yerinde, döngü\ngovde: crawl\n\
         klip bekle, döngü\ngovde: prone, loop\nklip alçak, döngü\ngovde: sinsi, alçak\n\
         klip sinsi, döngü\ngovde: sinsi\nklip çömel, döngü\ngovde: çömel, döngü\n"
    );
    let n = 240;
    let all = clips(scene, &src, n);
    let clip = |name: &str| all.iter().find(|c| c.0.starts_with(name)).unwrap();
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let at = |m: &[M4], p: &str| {
        let rest = match p {
            "kafa" => [0.0, 1.74, 0.0],
            "govde" => [0.0, 1.2, 0.0],
            "sol_on_kol" => [0.0, 1.04, -0.28],
            _ => [0.0, 0.21, 0.12],
        };
        m_point(&m[k(p)], rest)
    };
    let go = &clip("git").3;
    for (a, b) in go.iter().zip(&go[1..]) {
        for p in ["kafa", "govde", "sol_on_kol", "sag_baldir"] {
            let d = len(sub(at(a, p), at(b, p)));
            assert!(d < 0.14, "{p} {d}");
        }
    }
    // Flat on the ground in between, and standing a metre further on.
    assert!(at(&go[n * 3 / 6], "kafa")[1] < 0.75);
    let d = sub(at(&go[n], "kafa"), at(&go[0], "kafa"));
    assert!(len(sub(d, [1.0, 0.0, 0.0])) < 0.02, "{d:?}");
    // In place it stays low all the time, and says how fast the ground goes by.
    for name in ["yerinde", "bekle"] {
        let c = clip(name);
        for m in &c.3 {
            let y = at(m, "govde")[1];
            assert!((0.1..0.45).contains(&y), "{name} {y}");
        }
    }
    assert!(clip("yerinde").1["speed"].as_f64().unwrap() > 0.2);
    let mean = |name: &str| {
        let all = &clip(name).3;
        all.iter().map(|m| at(m, "kafa")[1]).sum::<f64>() / all.len() as f64
    };
    assert!(mean("alçak") < mean("sinsi") - 0.1 && mean("çömel") < 1.5);
}

#[test]
fn from_down_low_it_goes_straight_on() {
    let scene = include_bytes!("../examples/siper.glb");
    let script = include_str!("../examples/siper.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head = script.lines().find(|l| l.starts_with("figür")).unwrap();
    let lows = [
        ("siper", "siper sandik, 0..0.8"),
        ("yat", "yat, 0..0.8"),
        ("otur", "otur, 0..0.8"),
        ("yere", "otur, yükseklik=0, 0..0.8"),
        ("çömel", "çömel, döngü, 0..0.8"),
    ];
    let nexts = [
        ("koş", "koş (-2.4,0,0), 1.2..2.4"),
        ("yürü", "yürü (0,1.6,0), 1.2..3"),
        ("sinsi", "sinsi (-1.6,0,0), alçak, 1.2..3"),
        ("öl", "öl, 1.2..2.6"),
        ("yan", "öl, sağdan, 1.2..2.7"),
        ("yüz", "öl, arkadan, 1.2..2.7"),
        ("atla", "atla, 1.2..2.2"),
        ("sars", "sarsıl, bacak, 1.2..1.8"),
        ("el", "selamla, 1.2..2.4"),
    ];
    let mut src = head.to_string() + "\n";
    for (a, low) in lows {
        for (b, next) in nexts {
            src += &format!("klip {a}_{b}\nsüre 3\ngovde: {low}\ngovde: {next}\n");
        }
    }
    let n = 360;
    let all = clips(scene, &src, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let parts = [
        (k("kafa"), [0.0, 1.74, 0.0], 0.14),
        (k("govde"), [0.0, 0.9, 0.0], 0.12),
        (k("sol_baldir"), [0.0, 0.0, 0.12], 0.17),
        (k("sag_baldir"), [0.0, 0.0, 0.12], 0.17),
    ];
    // Nothing jumps once it is down (the first moves are tested on their own).
    for (name, _, _, frames) in &all {
        for (f, w) in frames.windows(2).enumerate().skip(n * 8 / 30 + 1) {
            for (i, p, most) in parts {
                let d = len(sub(m_point(&w[0][i], p), m_point(&w[1][i], p)));
                assert!(d < most, "{name} #{f}: {i} {d}");
            }
        }
        for m in frames {
            assert!(m_point(&m[k("govde")], [0.0, 1.2, 0.0])[1] > 0.05, "{name}");
        }
    }
    let end = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3[n];
    let top = |name: &str| m_point(&end(name)[k("kafa")], [0.0, 1.74, 0.0])[1];
    // Up and away; down for good; still seated.
    for (a, _) in lows {
        let up = top(&format!("{a}_koş"));
        assert!((up - 1.74).abs() < 0.02, "{a} {up}");
        assert!(
            top(&format!("{a}_öl")) < if a == "otur" { 1.2 } else { 0.5 },
            "{a}"
        );
    }
    let x = |name: &str| m_point(&end(name)[k("kafa")], [0.0, 1.74, 0.0])[0];
    assert!((x("siper_koş") + 2.4).abs() < 0.05);
    assert!((0.9..1.4).contains(&top("otur_el")), "{}", top("otur_el"));
    assert!(top("siper_sars") < 1.0 && top("yat_el") < 0.7);
    // It does not die into the crate.
    assert!(x("siper_yüz") < 0.55, "{}", x("siper_yüz"));
}

#[test]
fn through_a_door_and_up_the_stairs_with_a_gun() {
    let scene = include_bytes!("../examples/baskin.glb");
    let script = include_str!("../examples/baskin.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 240;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    // The rifle lies along X at rest, from its stock to its muzzle.
    let on = |m: &[M4], x: f64| m_point(&m[k("tufek")], [x - 0.9, 0.045, 0.9]);
    let up = |m: &[M4]| {
        let d = sub(on(m, 0.52), on(m, -0.4));
        (d[1] / len(d)).asin().to_degrees()
    };
    let raid = clip("baskın");
    let frame = |t: f64| &raid[(t / 8.0 * n as f64).round() as usize];
    let door = k("kapi");
    for (f, m) in raid.iter().enumerate() {
        let back = m_inverse(&m[door]).unwrap();
        for i in 0..=20 {
            let p = m_point(&back, on(m, -0.4 + 0.92 * f64::from(i) / 20.0));
            let inside = (p[0] - 0.45).abs() < 0.025 && p[1] < 2.0 && (-0.7..0.2).contains(&p[2]);
            assert!(!inside, "#{f}: in the door at {p:?}");
        }
    }
    // The left hand opens it while the right one keeps the rifle low.
    // (Both forearms are the same shape.)
    let hand = |m: &[M4], p: &str| m_point(&m[k(p)], [0.0, 0.88, 0.28]);
    let m = frame(0.6);
    let knob = m_point(&m[door], [0.42, 0.95, 0.13]);
    let left = len(sub(hand(m, "sol_on_kol"), knob));
    let right = len(sub(hand(m, "sag_on_kol"), knob));
    assert!(left < 0.05 && right > 0.15, "{left} {right}");
    assert!(up(m) < -20.0, "{}", up(m));
    // Level again past the door, along the stairs, and level at the top.
    assert!(up(frame(2.4)).abs() < 6.0, "{}", up(frame(2.4)));
    assert!((12.0..32.0).contains(&up(frame(4.5))), "{}", up(frame(4.5)));
    assert!(up(frame(6.6)).abs() < 6.0, "{}", up(frame(6.6)));
    let down = up(&clip("merdivenden_in")[n / 2]);
    assert!((-32.0..-12.0).contains(&down), "{down}");
}

#[test]
fn throws_and_strikes_with_a_weapon_in_hand() {
    let scene = include_bytes!("../examples/bomba.glb");
    let script = include_str!("../examples/bomba.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 400;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| all.iter().find(|c| c.0 == name).unwrap();
    let (bomb, knife, rifle) = (k("bomba"), k("bicak"), k("tufek"));
    let hip = |m: &[M4]| m_point(&m[k("govde")], [0.0, 0.95, 0.0]);
    let ball = |m: &[M4]| m_point(&m[bomb], [0.2, 0.05, -1.4]);
    // On the belt till it is taken, over the crate, and down where it was told to.
    let (_, info, _, frames) = clip("siperden_bomba");
    let at = |t: f64| (t / 4.2 * n as f64).round() as usize;
    for m in &frames[..at(2.2)] {
        let d = len(sub(ball(m), hip(m)));
        assert!(d < 0.45, "{d}");
    }
    let throw = &info["throws"][0];
    assert_eq!(throw["thing"], "bomba");
    let leaves = throw["time"].as_f64().unwrap();
    assert!((2.9..3.4).contains(&leaves), "{leaves}");
    for m in &frames[at(leaves)..] {
        let p = ball(m);
        let inside = (p[0] + 2.85).abs() < 0.25 && p[2].abs() < 0.6 && p[1] < 0.95;
        assert!(!inside, "in the crate: {p:?}");
    }
    let end = ball(&frames[n]);
    assert!(
        (end[0] + 5.6).abs() < 0.15 && (end[1] - 0.05).abs() < 0.02,
        "{end:?}"
    );
    // The rifle stays with the figure all along.
    let far = |m: &[M4]| len(sub(m_point(&m[rifle], [-1.0, 0.04, 0.9]), hip(m)));
    assert!(frames.iter().all(|m| far(m) < 0.9));
    // The stock lands on the other one's head or neck, when the file says.
    let (_, info, _, frames) = clip("dipçik_bıçak");
    let seconds = info["hits"][1]["time"].as_f64().unwrap();
    assert_eq!(info["hits"][0]["move"], "butt");
    let hit = info["hits"][0]["time"].as_f64().unwrap();
    let whole = 3.995;
    let m = &frames[(hit / whole * n as f64).round() as usize];
    let stock = m_point(&m[rifle], [-1.31, 0.02, 0.9]);
    let head = m_point(&m[k("kafa2")], [0.0, 1.74, 0.0]); // one shape for both
    assert!(len(sub(stock, head)) < 0.36, "{stock:?} {head:?}");
    // The knife gets to its body, and back to the belt.
    let point = |m: &[M4]| m_point(&m[knife], [-0.12, 0.015, -1.4]);
    let m = &frames[(seconds / whole * n as f64).round() as usize];
    let chest = m_point(&m[k("govde2")], [0.82, 1.2, 0.0]);
    assert!(len(sub(point(m), chest)) < 0.25, "{:?} {chest:?}", point(m));
    let (a, b) = (&frames[0], &frames[n]);
    let rest = |m: &[M4]| sub(point(m), hip(m));
    assert!(len(sub(rest(a), rest(b))) < 0.02);
}

#[test]
fn a_thing_from_the_belt_needs_a_free_hand() {
    let scene = include_bytes!("../examples/bomba.glb");
    let script = include_str!("../examples/bomba.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
    let head = head.join("\n");
    let error = |lines: &str| {
        let src = format!("{head}\nklip a\n{lines}");
        animate(scene, &src, &Options::default()).err().unwrap()
    };
    let e = error("govde: duruş tüfek tufek, sol\ngovde: fırlat bomba, kemerden, sol");
    assert!(e.contains("line 5") && e.contains("left hand"), "{e}");
    let e = error("govde: duruş kılıç-kalkan bicak sandik\ngovde: bıçakla bomba");
    assert!(e.contains("both its hands"), "{e}");
    assert!(error("govde: bıçakla").contains("name of a thing"));
    // In English, and the same.
    let one = |lines: &str| {
        let src = format!("{head}\nklip a\n{lines}");
        animate(scene, &src, &Options::default()).unwrap().glb
    };
    let tr = "govde: duruş tüfek tufek\ngovde: fırlat bomba (2,0,0), kemerden, 0..1.4";
    let en = "govde: stance rifle tufek\ngovde: throw bomba (2,0,0), from-belt, 0..1.4";
    assert_eq!(one(tr), one(en));
}

#[test]
fn the_wounded_limp_and_are_helped() {
    let scene = include_bytes!("../examples/yarali.glb");
    let script = include_str!("../examples/yarali.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let figures: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
    let figures = figures.join("\n");
    let n = 300;
    let all = clips(
        scene,
        &format!("{script}\nklip solla, döngü\ngovde: topalla, sol\n"),
        n,
    );
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0.starts_with(name)).unwrap().3;
    // Off the leg that hurts sooner than off the other, whichever it is.
    let sole = |m: &[M4], p: &str| m_point(&m[k(p)], [0.0, 0.0, 0.12])[1];
    let stands = |name: &str, p: &str| {
        let c = clip(name);
        c.iter().filter(|m| sole(m, p) < 0.012).count() as f64 / c.len() as f64
    };
    let (r, l) = (
        stands("topalla", "sag_baldir"),
        stands("topalla", "sol_baldir"),
    );
    assert!(r < 0.5 && l > r + 0.15, "{r} {l}");
    let (r, l) = (stands("solla", "sag_baldir"), stands("solla", "sol_baldir"));
    assert!(l < 0.5 && r > l + 0.15, "{r} {l}");
    // Dragged by the shoulders: hands stay on it, and both go as far.
    let drag = clip("sürükle");
    let at = |t: f64| (t / (1.6 + 1.1 + 1.5 / 0.55 + 1.0) * n as f64).round() as usize;
    let hand = |m: &[M4], p: &str| m_point(&m[k(p)], [0.0, 0.88, 0.28]);
    let body = |m: &[M4], p: V3| m_point(&m[k("govde2")], add(p, [1.62, 0.0, 0.0]));
    for m in &drag[at(2.2)..at(5.8)] {
        for (p, z) in [("sol_on_kol", -0.2), ("sag_on_kol", 0.2)] {
            let d = len(sub(hand(m, p), body(m, [0.0, 1.4, z])));
            assert!(d < 0.12, "{p} {d}");
        }
    }
    let (a, b) = (&drag[at(1.5)], &drag[n]);
    let gone = sub(body(b, [0.0, 1.2, 0.0]), body(a, [0.0, 1.2, 0.0]));
    assert!(len(sub(gone, [-1.5, 0.0, 0.0])) < 0.02, "{gone:?}");
    // Dressed where it lies, on the belly.
    let help = clip("yardım");
    for m in &help[n * 45 / 66..n * 58 / 66] {
        let belly = body(m, [0.13, 1.1, 0.0]);
        for p in ["sol_on_kol", "sag_on_kol"] {
            let h = hand(m, p);
            assert!(
                len(sub(h, belly)) < 0.3 && h[1] > 0.15,
                "{p} {h:?} {belly:?}"
            );
        }
    }
    let run = |lines: &str| {
        let src = format!("{figures}\nklip a\n{lines}");
        animate(scene, &src, &Options::default())
    };
    // With nothing told before, it lies there from the beginning.
    let src = format!("{figures}\nklip a\ngovde: sürükle govde2 1, 2..");
    let lies = clips(scene, &src, n);
    let lies = &lies.iter().find(|c| c.0 == "a").unwrap().3;
    for m in &lies[..n / 5] {
        let p = body(m, [0.0, 1.2, 0.0]);
        assert!(p[1] < 0.3 && p[0] < 1.2, "{p:?}");
    }
    let error = |lines: &str| run(lines).err().unwrap();
    assert!(error("govde2: öl, arkadan\ngovde: sürükle govde2, 2..").contains("on its back"));
    assert!(error("govde2: bekle, 0..1\ngovde: sürükle govde2, 2..").contains("on its back"));
    assert!(error("govde: sürükle govde").contains("two figures"));
    assert!(error("govde: sürükle").contains("name of a thing"));
    assert!(error("govde: sar govde2, bacak").contains("own wound"));
    let far = run("govde2: öl, 0..1.4\ngovde: gerile 1, 0..1.4\ngovde: sürükle govde2, 2.., devam");
    let far = far.unwrap().report.warnings;
    assert!(far.iter().any(|w| w.contains("too far")), "{far:?}");
    for (tr, en) in [
        ("topalla 2, karın", "limp 2, belly"),
        ("yaralı, kol", "wounded, arm"),
        ("sar, bacak, 0..3", "bandage, leg, 0..3"),
        ("sürükle govde2 1", "drag govde2 1"),
    ] {
        let glb = |l: &str| run(&format!("govde: {l}")).unwrap().glb;
        assert_eq!(glb(tr), glb(en), "{tr}");
    }
}

#[test]
fn a_gun_does_not_go_through_walls() {
    let scene = include_bytes!("../examples/siper.glb");
    let script = include_str!("../examples/siper.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head = script.lines().find(|l| l.starts_with("figür")).unwrap();
    let src = format!(
        "{head}\nklip dene_yürü\ngovde: duruş tüfek tufek\ngovde: yürü (-2.4,0,0), 0..2\n\
         govde: yürü (0,-1.6,0), 2.6..4, devam\n\
         klip dene_sabit\ngovde: duruş tüfek tufek, sabit\ngovde: yürü (-2.4,0,0), 0..2\n\
         klip dene_boş\ngovde: duruş tüfek tufek\ngovde: yürü (0,-2,0), 0..2\n\
         klip dene_öl\ngovde: duruş tüfek tufek\ngovde: siper sandik, 0..0.8\ngovde: öl, 1..2.4\n\
         klip dene_ateş\ngovde: duruş tüfek tufek\ngovde: siper sandik, 0..0.8\n\
         govde: siperden-ateş sandik 2, 1..3\n"
    );
    let n = 200;
    let all = clips(scene, &src, n);
    let k = all[0].2.iter().position(|x| x == "tufek").unwrap();
    // The rifle lies along X at rest, from its stock to its muzzle.
    let points: Vec<V3> = (0..=20)
        .map(|i| [-0.41 + 0.93 * f64::from(i) / 20.0, 0.215, 0.9])
        .collect();
    let deep = |m: &[M4], lo: V3, hi: V3| {
        let each = points.iter().map(|p| {
            let p = m_point(&m[k], *p);
            (0..3)
                .map(|c| (p[c] - lo[c]).min(hi[c] - p[c]))
                .fold(f64::MAX, f64::min)
        });
        each.fold(f64::MIN, f64::max)
    };
    let wall = ([-3.225, 0.0, -0.55], [-2.975, 2.2, 0.55]);
    let crate_ = ([0.6, 0.0, -0.45], [1.1, 1.0, 0.45]);
    let most = |name: &str, b: (V3, V3)| {
        let c = all.iter().find(|c| c.0 == name).unwrap();
        c.3.iter()
            .map(|m| deep(m, b.0, b.1))
            .fold(f64::MIN, f64::max)
    };
    assert!(
        most("dene_yürü", wall) < 0.01,
        "{}",
        most("dene_yürü", wall)
    );
    assert!(
        most("dene_sabit", wall) > 0.05,
        "{}",
        most("dene_sabit", wall)
    );
    for name in ["dene_öl", "dene_ateş"] {
        assert!(most(name, crate_) < 0.03, "{name} {}", most(name, crate_));
    }
    // How level it is: aimed on the way there and past the wall, not in front of it.
    let level = |name: &str, f: usize| {
        let m = &all.iter().find(|c| c.0 == name).unwrap().3[f][k];
        norm(m_dir(m, [1.0, 0.0, 0.0]))
    };
    assert!(level("dene_yürü", 40)[0] < -0.95);
    assert!(level("dene_yürü", 115)[0] > -0.75);
    assert!(level("dene_yürü", n)[2] > 0.95);
    assert!((0..=n).all(|f| level("dene_boş", f)[1].abs() < 0.1));
    let src = format!("{head}\nklip a\ngovde: duruş kılıç, sabit");
    let e = animate(scene, &src, &Options::default()).err().unwrap();
    assert!(e.contains("for guns"), "{e}");
}

#[test]
fn clips_come_out_of_fbx_files() {
    // The wave of iskelet.glb, written as .fbx twice: packed, Y up; and as text, Z up. Every bone
    // is turned in its own way at rest.
    let model = include_bytes!("../examples/iskelet.glb");
    let packed = include_bytes!("data/selam.fbx");
    let text = include_bytes!("data/selam_yazi.fbx");
    let opts = Options {
        files: vec![
            ("a.glb".into(), model.to_vec()),
            ("b.fbx".into(), packed.to_vec()),
            ("c.fbx".into(), text.to_vec()),
        ],
        ..Options::default()
    };
    // What its last animation turns and moves, number by number.
    let play = |what: &str| -> Vec<Vec<f64>> {
        let out = animate(model, &format!("figür k: otomatik\nk: oyna {what}"), &opts).unwrap();
        let g = Glb::parse(&out.glb).unwrap();
        let all = g.json["animations"].as_array().unwrap();
        let a = &all[all.len() - 1];
        let mut sums = Vec::new();
        for c in a["channels"].as_array().unwrap() {
            let s = &a["samplers"][c["sampler"].as_u64().unwrap() as usize];
            let wide = if c["target"]["path"] == "rotation" {
                4
            } else {
                3
            };
            let all = g.accessor_f32(s["output"].as_u64().unwrap() as usize, wide);
            sums.extend(all.unwrap().chunks_exact(wide).map(<[f64]>::to_vec));
        }
        sums
    };
    let want = play("\"a.glb\" selamla");
    for file in ["b.fbx", "c.fbx"] {
        let got = play(&format!("\"{file}\""));
        assert_eq!(got.len(), want.len());
        let off = got.iter().zip(&want).map(|(a, b)| {
            // A turn and its negative are the same.
            let far = |s: f64| a.iter().zip(b).map(|(a, b)| (a - s * b).abs()).sum::<f64>();
            far(1.0).min(far(if a.len() == 4 { -1.0 } else { 1.0 }))
        });
        let off = off.fold(0.0, f64::max);
        // Every third moment is written: between them it is near enough.
        assert!(off < 0.06, "{file}: {off}");
    }
    for file in [&packed[..], &text[..]] {
        let clips = kimilti::clips(file);
        assert_eq!(clips.len(), 1);
        assert!(
            clips[0].0 == "selam" && (clips[0].1 - 1.8).abs() < 1e-3,
            "{clips:?}"
        );
        assert!(kimilti::node_names(file)
            .unwrap()
            .contains(&"sol_ayak".to_string()));
        // With only a skeleton in it, it cannot be the model itself.
        assert!(animate(file, "süre 1", &opts).err().is_some());
        assert!(kimilti::fbx::model(file, &[])
            .err()
            .unwrap()
            .contains("oyna"));
        // Broken anywhere, it is refused or comes out wrong, but never stops the program.
        for k in (0..file.len()).step_by(211) {
            let _ = kimilti::fbx::read(&file[..k]);
            let mut bad = file.to_vec();
            bad[k] ^= 0xFF;
            let _ = kimilti::fbx::read(&bad);
        }
    }
    let mut old = packed.to_vec();
    old[23..27].copy_from_slice(&6100u32.to_le_bytes());
    assert!(kimilti::fbx::read(&old).err().unwrap().contains("old"));
}

#[test]
fn models_come_out_of_fbx_files() {
    // A post two metres high on two bones, written in centimetres with Z up, with a picture
    // inside and a shape that draws two of its corners up by half a metre.
    let file = include_bytes!("data/kol.fbx");
    let (g, missing) = kimilti::fbx::model(file, &[]).unwrap();
    assert!(missing.is_empty(), "{missing:?}");
    let nodes = g.nodes().unwrap();
    let post = nodes.iter().find(|n| n.name == "kol").unwrap();
    let prims = g.mesh_prims(post.mesh.unwrap()).unwrap();
    assert_eq!(prims.iter().map(|p| p.idx.len()).sum::<usize>(), 20);
    let (lo, hi) = g.mesh_bounds(post.mesh.unwrap()).unwrap();
    assert!(
        close(lo, [-0.1, 0.0, -0.1]) && close_to(hi, [0.1, 2.0, 0.1], 1e-6),
        "{lo:?} {hi:?}"
    );
    let mesh = &g.json["meshes"][post.mesh.unwrap()];
    assert_eq!(mesh["extras"]["targetNames"][0], "sis");
    // Readers refuse numbers that are nowhere, even where all are zero.
    let numbers = g.json["accessors"].as_array().unwrap();
    assert!(numbers
        .iter()
        .all(|a| a["bufferView"].is_u64() || a["sparse"].is_object()));
    let moved = g.morph(post.mesh.unwrap(), 0).unwrap();
    let most = moved[0].iter().map(|v| v[1]).fold(0.0, f64::max);
    assert!((most - 0.5).abs() < 1e-6);
    assert_eq!(g.json["images"][0]["mimeType"], "image/png");
    assert!(g.json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"].is_object());
    // Its triangles face outwards.
    for p in &prims {
        for t in &p.idx {
            let [a, b, c] = t.map(|i| p.pos[i as usize]);
            let mid = scale(add(add(a, b), c), 1.0 / 3.0);
            let out = cross(sub(b, a), sub(c, a));
            assert!(
                dot(out, sub(mid, [0.0, 1.0, 0.0])) > 0.0,
                "{a:?} {b:?} {c:?}"
            );
        }
    }
    // It is animated like any other model: the upper bone turns, the post bends at its middle.
    let opts = Options {
        frames: 0,
        gif: Some((5.0, 96)),
        ..Options::default()
    };
    let out = animate(file, "süre 1\nust_kemik: döndür z 0 90, 0..1", &opts).unwrap();
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
    let made = Glb::parse(&out.glb).unwrap();
    assert_eq!(made.json["animations"].as_array().unwrap().len(), 1);
    // In the colour of its picture.
    let gif = out.gif.as_ref().unwrap();
    let (_, _, frames, _) = decode_gif(gif);
    let like = frames[0].iter().filter(|&&p| {
        let c = &gif[13 + 3 * p as usize..][..3];
        let part = |k: usize| c[k] as f64 / c[0] as f64;
        (part(1) - 0.70).abs() < 0.04 && (part(2) - 0.50).abs() < 0.04
    });
    assert!(like.count() > 100);
    // The picture kept beside the file instead, then nowhere.
    let text = String::from_utf8(file.to_vec()).unwrap();
    let from = text.find("Content:").unwrap();
    let to = from + text[from..].find("\"\n}").unwrap() + 2;
    let bare = format!("{}{}", &text[..from], &text[to..]);
    let names = kimilti::fbx::pictures(bare.as_bytes());
    assert_eq!(names, ["resimler\\boya.png"]);
    assert_eq!(kimilti::fbx::file_name(&names[0]), "boya.png");
    let beside = [(names[0].clone(), kimilti::render::png(1, 1, &[1, 2, 3]))];
    assert!(kimilti::fbx::model(bare.as_bytes(), &beside)
        .unwrap()
        .1
        .is_empty());
    let (g, missing) = kimilti::fbx::model(bare.as_bytes(), &[]).unwrap();
    assert!(missing.len() == 1 && missing[0].contains("boya.png"));
    assert!(g.json["images"].is_null());
    // Broken anywhere, it never stops the program.
    for k in (0..file.len()).step_by(7) {
        let mut bad = file.to_vec();
        bad[k] = b"0919-,:{}\" "[k % 11];
        let _ = kimilti::fbx::model(&bad, &[]);
    }
}

#[test]
fn fbx_files_say_things_in_more_than_one_place() {
    let file = include_str!("data/kol.fbx");
    // The shape is half on at rest, told beside the properties, and a clip opens it; the upper
    // bone does not grow with the lower one. What is usual is told once, for all objects.
    let shape = r#"Deformer: 36, "SubDeformer::sis", "BlendShapeChannel" {"#;
    let upper = r#"Model: 22, "Model::ust_kemik", "LimbNode" {
Properties70:  {"#;
    let more = r#"Model: 23, "Model::bakan", "Null" {
Properties70:  {
P: "PreRotation", "Vector3D", "Vector", "",90,0,0
}
}
AnimationStack: 50, "AnimStack::ac", "" {
}
AnimationLayer: 51, "AnimLayer::Base", "" {
}
AnimationCurveNode: 52, "AnimCurveNode::DeformPercent", "" {
}
AnimationCurve: 53, "AnimCurve::", "" {
KeyTime: *2 {
a: 0,46186158000
}
KeyValueFloat: *2 {
a: 0,100
}
KeyAttrFlags: *1 {
a: 4
}
KeyAttrRefCount: *1 {
a: 2
}
}
AnimationCurveNode: 54, "AnimCurveNode::S", "" {
Properties70:  {
P: "d|X", "Number", "", "A",2
P: "d|Y", "Number", "", "A",2
P: "d|Z", "Number", "", "A",2
}
}
AnimationCurve: 55, "AnimCurve::", "" {
KeyTime: *2 {
a: 0,46186158000
}
KeyValueFloat: *2 {
a: 2,2
}
}
Material: 40,"#;
    let links = r#"C: "OO",23,0
C: "OP",20,23, "LookAtProperty"
C: "OO",51,50
C: "OO",52,51
C: "OO",54,51
C: "OP",52,36, "DeformPercent"
C: "OP",53,52, "d|DeformPercent"
C: "OP",54,21, "Lcl Scaling"
C: "OP",55,54, "d|X"
C: "OO",10,20
"#;
    let usual = r#"Definitions:  {
ObjectType: "Model" {
PropertyTemplate: "FbxNode" {
Properties70:  {
P: "RotationActive", "bool", "", "",0
}
}
}
ObjectType: "Material" {
PropertyTemplate: "FbxSurfacePhong" {
Properties70:  {
P: "DiffuseColor", "Color", "", "A",0,0,0
P: "EmissiveColor", "Color", "", "A",1,1,1
}
}
}
}
Objects:  {"#;
    let text = file
        .replace("\nObjects:  {", &format!("\n{usual}"))
        .replace(shape, &format!("{shape}\nDeformPercent: 50"))
        .replace(
            upper,
            &format!("{upper}\nP: \"InheritType\", \"enum\", \"\", \"\",2"),
        )
        .replace("Material: 40,", more)
        .replace("C: \"OO\",10,20\n", links);
    let (glb, warnings) = kimilti::convert(text.as_bytes(), &[]).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let g = Glb::parse(&glb).unwrap();
    let nodes = g.nodes().unwrap();
    let at = |name: &str| nodes.iter().position(|n| n.name == name).unwrap();
    // What looks at the post does not hold it, and is not turned where turns do not count.
    let looks = &g.json["nodes"][at("bakan")];
    assert!(looks["children"].is_null());
    let turned: Vec<f64> = looks["rotation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    // Only from Z up to Y up.
    assert!((turned[0] + 0.5f64.sqrt()).abs() < 1e-6, "{turned:?}");
    let post = at("kol");
    assert_eq!(
        g.json["meshes"][nodes[post].mesh.unwrap()]["weights"],
        json!([0.5])
    );
    // Its own colour, and the usual light.
    let boya = &g.json["materials"][0];
    assert_eq!(boya["emissiveFactor"], json!([1.0, 1.0, 1.0]));
    let clip = &g.json["animations"][0];
    assert_eq!(clip["name"], "ac");
    let of = |node: usize, path: &str| {
        let all = clip["channels"].as_array().unwrap().iter();
        let mut all = all.filter(|c| c["target"] == json!({"node": node, "path": path}));
        let k = all.next()?["sampler"].as_u64()? as usize;
        g.accessor_f32(
            clip["samplers"][k]["output"].as_u64()? as usize,
            if path == "weights" { 1 } else { 3 },
        )
        .ok()
    };
    let open = of(post, "weights").unwrap();
    assert!(open[0] == 0.0 && (open[open.len() - 1] - 1.0).abs() < 1e-6);
    assert!((open[open.len() / 2] - 0.5).abs() < 0.05);
    assert_eq!(of(at("alt_kemik"), "scale").unwrap()[..3], [2.0; 3]);
    assert_eq!(of(at("ust_kemik"), "scale").unwrap()[..3], [0.5; 3]);
    // Nothing but the file itself is in it, the same each time; a `.glb` goes through as well.
    assert_eq!(g.json["animations"].as_array().unwrap().len(), 1);
    assert_eq!(kimilti::convert(text.as_bytes(), &[]).unwrap().0, glb);
    let again = Glb::parse(&kimilti::convert(&glb, &[]).unwrap().0).unwrap();
    assert!(again.bin == g.bin && again.json["nodes"] == g.json["nodes"]);
    assert!(kimilti::convert(b"nothing", &[]).is_err());
}

#[test]
fn cars_are_driven_ridden_in_and_shot_from() {
    let scene = include_bytes!("../examples/araba.glb");
    let script = include_str!("../examples/araba.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head: Vec<&str> = script
        .lines()
        .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
        .collect();
    let head = head.join("\n");
    // Every forearm is the same shape: its lower end is the hand.
    const HAND: V3 = [0.2, 0.88, -1.07];
    let n = 120;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let at = |m: &[M4], p: &str, v: V3| m_point(&m[k(p)], v);
    // The hands stay on the wheel, and it turns as the car does.
    let wheel = |m: &[M4]| at(m, "direksiyon", [0.62, 1.12, -0.4]);
    let turned = |m: &[M4]| {
        let a = m_dir(&m[k("direksiyon")], [0.0, 1.0, 0.0]);
        let b = m_dir(&m[k("araba")], [0.0, 1.0, 0.0]);
        dot(norm(a), norm(b)).clamp(-1.0, 1.0).acos().to_degrees()
    };
    let drive = clip("sür");
    let mut most: f64 = 0.0;
    for m in drive {
        for p in ["sol_on_kol", "sag_on_kol"] {
            let d = len(sub(at(m, p, HAND), wheel(m)));
            assert!(d < 0.25, "{p} {d}");
        }
        // The one beside it sits still in its seat.
        let seat = m_inverse(&m[k("araba")]).unwrap();
        let hips = m_point(&seat, at(m, "govde2", [0.2, 0.87, 1.35]));
        let first = m_point(
            &m_inverse(&drive[0][k("araba")]).unwrap(),
            at(&drive[0], "govde2", [0.2, 0.87, 1.35]),
        );
        assert!(len(sub(hips, first)) < 0.02, "{hips:?} {first:?}");
        most = most.max(turned(m));
    }
    assert!(most > 20.0, "{most}");
    // Out of its own window: the passenger sits on the right, and aims out to that side.
    let shoot = clip("camdan_ateş");
    let m = &shoot[n * 2 / 3];
    let car = m_inverse(&m[k("araba")]).unwrap();
    let hand = m_point(&car, at(m, "sag_on_kol2", HAND));
    let body = m_point(&car, at(m, "govde2", [0.2, 1.2, 1.35]));
    assert!(hand[2] > body[2] + 0.25, "{hand:?} {body:?}");
    // On a motorbike it sits astride, the hands on the bars.
    let bike = clip("motora_bin");
    let m = &bike[n];
    let bars = at(m, "motor", [0.65, 1.1, -2.1]);
    for p in ["sol_on_kol", "sag_on_kol"] {
        let d = len(sub(at(m, p, HAND), bars));
        assert!(d < 0.45, "{p} {d}");
    }
    let hips = at(m, "govde", [0.2, 0.87, -1.35]);
    assert!((hips[2] + 2.1).abs() < 0.1 && hips[1] > 0.75, "{hips:?}");
    let run = |lines: &str| {
        let src = format!("{head}\nklip a\n{lines}");
        animate(scene, &src, &Options::default())
    };
    let error = |lines: &str| run(lines).err().unwrap();
    assert!(error("govde: ateş, camdan").contains("camdan"));
    assert!(error("govde: bin araba, koltuk=yolcu").contains("other side"));
    assert!(error("govde: bin araba, koltuk=ön").contains("koltuk/seat"));
    // Its own door, wherever the car has gone first.
    let moved =
        "araba: git (0,3,0), 0..1\ngovde: git (0,3,0), 0..1\ngovde: bin araba, 1.2..3.6, devam";
    assert!(run(moved).is_ok(), "{:?}", run(moved).err());
    for (tr, en) in [
        ("bin araba, koltuk=yolcu", "get-on araba, seat=passenger"),
        ("bin araba, içinde", "get-on araba, inside"),
        (
            "bin araba, içinde, koltuk=arka-sağ",
            "get-on araba, inside, seat=back-right",
        ),
        (
            "bin araba, içinde, koltuk=sürücü",
            "get-on araba, inside, seat=driver",
        ),
    ] {
        let glb = |l: &str| run(&format!("govde2: {l}")).unwrap().glb;
        assert_eq!(glb(tr), glb(en), "{tr}");
    }
}

#[test]
fn in_a_car_it_dies_falls_out_and_hides_behind_it() {
    let scene = include_bytes!("../examples/pusu.glb");
    let script = include_str!("../examples/pusu.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head: Vec<&str> = script
        .lines()
        .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
        .collect();
    let head = head.join("\n");
    let n = 120;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    // Points of a body where it was made.
    let on = |m: &[M4], p: &str, y: f64| {
        let z = if p == "govde2" { 1.35 } else { -1.35 };
        m_point(&m[k(p)], [0.2, y, z])
    };
    let head_at = |m: &[M4], p: &str| on(m, p, 1.74);
    let hips_at = |m: &[M4], p: &str| on(m, p, 0.87);
    let in_car = |m: &[M4], v: V3| m_point(&m_inverse(&m[k("araba")]).unwrap(), v);
    // Shot at the wheel: it stays in its seat as the car goes on, slumped over it.
    let shot = clip("sürücü_vuruldu");
    let (a, b) = (&shot[0], &shot[n]);
    let sat = len(sub(
        in_car(a, hips_at(a, "govde")),
        in_car(b, hips_at(b, "govde")),
    ));
    assert!(sat < 0.1, "{sat}");
    let (h0, h1) = (
        in_car(a, head_at(a, "govde")),
        in_car(b, head_at(b, "govde")),
    );
    assert!(h1[1] < h0[1] - 0.2 && h1[0] > h0[0] + 0.3, "{h0:?} {h1:?}");
    // Out of its own door, onto the ground beside it.
    let out = clip("kapıdan_düştü");
    let lies = hips_at(&out[n], "govde2");
    assert!(lies[1] < 0.35 && lies[2] > 1.0, "{lies:?}");
    // Off a motorbike onto the ground.
    let off = clip("motordan_düştü");
    let lies = hips_at(&off[n], "govde");
    assert!(lies[1] < 0.35, "{lies:?}");
    // Down behind the car.
    let hides = clip("arabayı_siper_al");
    let low = head_at(&hides[n], "govde2");
    assert!(low[1] < 1.25 && low[2] > 0.9, "{low:?}");
    let run = |lines: &str| {
        let src = format!("{head}\nklip a\n{lines}");
        animate(scene, &src, &Options::default())
    };
    // A passenger gets out on its own side.
    let src = format!(
        "{head}\nklip a\ngovde2: bin araba, içinde, koltuk=yolcu\ngovde2: in araba, 0.2..2.2"
    );
    let gets_out = clips(scene, &src, n);
    let stands = hips_at(
        &gets_out.iter().find(|c| c.0 == "a").unwrap().3[n],
        "govde2",
    );
    assert!(stands[2] > 1.0, "{stands:?}");
    let error = |lines: &str| run(lines).err().unwrap();
    assert!(error("govde: bin motor, içinde\ngovde: öl, dışarı, 0.5..2").contains("dışarı"));
    let glb = |l: &str| run(l).unwrap().glb;
    assert_eq!(
        glb("govde2: bin araba, içinde, koltuk=yolcu\ngovde2: öl, dışarı, 0.3..1.8"),
        glb("govde2: get-on araba, inside, seat=passenger\ngovde2: die, fall-out, 0.3..1.8")
    );
}

#[test]
fn from_a_car_seat_it_takes_things_and_shoves_others_out() {
    let scene = include_bytes!("../examples/yolculuk.glb");
    let script = include_str!("../examples/yolculuk.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head: Vec<&str> = script
        .lines()
        .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
        .collect();
    let head = head.join("\n");
    let n = 120;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let on = |m: &[M4], p: &str, y: f64| {
        let z = if p == "govde2" { 1.35 } else { -1.35 };
        m_point(&m[k(p)], [0.2, y, z])
    };
    // From the back seat onto the one beside it.
    let take = clip("arkadan_al");
    let bag = |m: &[M4]| m_point(&m[k("canta")], [-0.42, 0.9, -0.28]);
    let (from, to) = (bag(&take[0]), bag(&take[n]));
    assert!(from[0] < -0.3 && to[0] > 0.0, "{from:?} {to:?}");
    assert!(to[2] > 0.15 && (0.6..1.1).contains(&to[1]), "{to:?}");
    // Out of its own door, then up again.
    let shove = clip("dışarı_itti");
    let lies = on(&shove[n * 24 / 42], "govde2", 0.87);
    assert!(lies[1] < 0.35 && lies[2] > 1.0, "{lies:?}");
    let up = on(&shove[n], "govde2", 0.87);
    assert!(up[1] > 0.75, "{up:?}");
    // Out of the car and onto the motorbike.
    let switch = clip("arabadan_motora");
    let hips = on(&switch[n], "govde", 0.87);
    assert!((hips[2] + 2.1).abs() < 0.12 && hips[1] > 0.75, "{hips:?}");
    let run = |lines: &str| {
        let src = format!("{head}\nklip a\n{lines}");
        animate(scene, &src, &Options::default())
    };
    let error = |lines: &str| run(lines).err().unwrap();
    assert!(
        error("govde: bin araba, içinde\ngovde: ittir govde2, dışarı, 0.4..1.2").contains("no car")
    );
    let glb = |l: &str| run(l).unwrap().glb;
    let both = "govde: bin araba, içinde\ngovde2: bin araba, içinde, koltuk=yolcu\n";
    assert_eq!(
        glb(&format!("{both}govde: ittir govde2, dışarı, 0.4..1.2")),
        glb(&format!("{both}govde: shove govde2, out-of-car, 0.4..1.2"))
    );
    assert_eq!(
        glb("govde: bin araba, içinde\ngovde: tut canta, 0.3..1.8"),
        glb("govde: get-on araba, inside\ngovde: hold canta, 0.3..1.8")
    );
}

#[test]
fn the_one_beside_takes_the_wheel_and_friends_are_pulled_in() {
    let scene = include_bytes!("../examples/kacis.glb");
    let script = include_str!("../examples/kacis.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head: Vec<&str> = script
        .lines()
        .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
        .collect();
    let head = head.join("\n");
    let n = 90;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let in_car = |m: &[M4], v: V3| m_point(&m_inverse(&m[k("araba")]).unwrap(), v);
    // Its inner hand on the wheel, which turns once it holds it.
    let near = clip("yakından");
    let wheel = |m: &[M4]| m_point(&m[k("direksiyon")], [0.62, 1.12, -0.4]);
    let turned = |m: &[M4]| {
        let a = m_dir(&m[k("direksiyon")], [0.0, 1.0, 0.0]);
        let b = m_dir(&m[k("araba")], [0.0, 1.0, 0.0]);
        dot(norm(a), norm(b)).clamp(-1.0, 1.0).acos().to_degrees()
    };
    let mut most: f64 = 0.0;
    for m in &near[n * 25 / 45..] {
        let hand = m_point(&m[k("sol_on_kol2")], [0.2, 0.88, -1.07]);
        let d = len(sub(hand, wheel(m)));
        assert!(d < 0.3, "{d}");
        most = most.max(turned(m));
    }
    assert!(most > 10.0, "{most}");
    assert!(turned(&near[n * 13 / 45]) < 1.0);
    // Pulled into the seat behind the driver.
    let pulled = clip("içeri_çekti");
    let hips = in_car(
        &pulled[n],
        m_point(&pulled[n][k("govde")], [0.2, 0.87, -1.35]),
    );
    assert!(
        hips[0] < -0.4 && hips[2] < -0.1 && hips[1] < 1.05,
        "{hips:?}"
    );
    let run = |lines: &str| {
        let src = format!("{head}\nklip a\n{lines}");
        animate(scene, &src, &Options::default())
    };
    let error = |lines: &str| run(lines).err().unwrap();
    assert!(
        error("govde: bin araba, içinde\ngovde: direksiyonu-kap, 1..").contains("wheel already")
    );
    assert!(error("govde2: içeri-çek govde, koltuk=arka-sol, 1..2").contains("car seat"));
    let back = "govde2: bin araba, içinde, koltuk=arka-sağ\ngovde2: direksiyonu-kap, 1..";
    assert!(error(back).contains("beside the driver"));
    let glb = |l: &str| run(l).unwrap().glb;
    let seated = "govde: bin araba, içinde\ngovde2: bin araba, içinde, koltuk=yolcu\n";
    assert_eq!(
        glb(&format!(
            "{seated}govde: öl, 0.5..2\ngovde2: direksiyonu-kap, 1.."
        )),
        glb(&format!(
            "{seated}govde: die, 0.5..2\ngovde2: grab-wheel, 1.."
        ))
    );
    let pull = "govde2: bin araba, içinde, koltuk=sürücü\ngovde: gerile 0.6, 0..1\n";
    assert_eq!(
        glb(&format!(
            "{pull}govde2: içeri-çek govde, koltuk=arka-sol, 1.1..2.3"
        )),
        glb(&format!(
            "{pull}govde2: pull-in govde, seat=back-left, 1.1..2.3"
        ))
    );
}

#[test]
fn godot_is_told_not_to_thin_out_the_keys() {
    let text = kimilti::GODOT_IMPORT;
    assert!(text.contains("importer=\"scene\"") && text.contains("[params]"));
    assert!(text.contains("\"PATH:AnimationPlayer\": {\"optimizer/enabled\": false}"));
    // Nor to read a kick or a shot at 30 moments a second.
    assert!(text.contains("\nanimation/fps=120\n"));
}

#[test]
fn a_mistyped_word_is_answered_with_the_one_that_was_meant() {
    let scene = include_bytes!("../examples/pas.glb");
    let says = |words: &str| {
        let head = "figür govde: bacaklar=sol_uyluk sag_uyluk, dizler=sol_baldir sag_baldir";
        animate(
            scene,
            &format!("{head}\nklip a\n{words}"),
            &Options::default(),
        )
        .err()
        .unwrap_or_default()
    };
    for (words, meant) in [
        ("govde: yuur (1,0,0), 0..1", "did you mean 'yürü'?"),
        ("govde: tekmee, 0..1", "did you mean 'tekme'?"),
        ("govdr: yürü (1,0,0), 0..1", "did you mean 'govde'?"),
        (
            "govde: yürü (1,0,0), 0..1, yumusk",
            "did you mean 'yumuşak'?",
        ),
        ("tpo: döndür z 90, 0..1", "did you mean 'top'?"),
    ] {
        assert!(says(words).contains(meant), "{words}: {}", says(words));
    }
    // Nothing near: no guess.
    assert!(!says("govde: qqqqqqqq, 0..1").contains("did you mean"));
}

#[test]
fn numbers_past_any_scene_are_refused_not_written_as_no_number() {
    let scene = include_bytes!("../examples/pas.glb");
    for words in [
        "top: git (1e308,0,0), 0..1",
        "top: döndür z 1e9, 0..1",
        "top: git (1,0,0), 0..1e300",
    ] {
        let e = animate(scene, &format!("klip a\n{words}"), &Options::default()).err();
        assert!(
            e.is_some_and(|e| e.contains("too large a number")),
            "{words}"
        );
    }
    let brief = "klip a\nsüre 0.0000001\ntop: git (1,0,0), 0..1";
    let brief = animate(scene, brief, &Options::default()).err();
    assert!(brief.is_some_and(|e| e.contains("between 0.01 and 3600")));
    let late = animate(
        scene,
        "klip a\ntop: git (1,0,0), 0..9000",
        &Options::default(),
    )
    .err();
    assert!(late.is_some_and(|e| e.contains("within 3600 seconds")));
    assert!(animate(
        scene,
        "klip a\ntop: git (100000,0,0), 0..1",
        &Options::default()
    )
    .is_ok());
}

#[test]
fn two_jobs_for_both_hands_at_once_are_refused() {
    let scene = include_bytes!("../examples/ciftlik.glb");
    let script = include_str!("../examples/ciftlik.kimilti");
    let figure = script.lines().find(|l| l.starts_with("figür")).unwrap();
    let run = |second: &str| {
        let words = format!("{figure}\nklip a\ngovde: odun-kes balta 3, 0..5\ngovde: {second}");
        animate(scene, &words, &Options::default())
    };
    // Each held on to the other's hands without end, and the program fell over.
    let e = run("tırmıkla tirmik 3, 0..5").err();
    assert!(e.is_some_and(|e| e.contains("both take both hands")));
    assert!(run("tırmıkla tirmik 3, 5..10").is_ok());
}

#[test]
fn godot_import_is_written_beside_the_output_and_never_over_one() {
    let dir = std::env::temp_dir().join(format!("kimilti_godot_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join("a.kpr");
    std::fs::write(&script, "klip a\naraba: git (1,0,0), 0..1\n").unwrap();
    let out = dir.join("out.glb");
    let import = dir.join("out.glb.import");
    let run = || {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_kimilti"))
            .args(["anim", "examples/araba.glb"])
            .arg(&script)
            .arg("-o")
            .arg(&out)
            .args(["--godot", "-q"])
            .env("KIMILTI_NO_CREDIT", "1")
            .output()
            .unwrap();
        assert!(o.status.success(), "{o:?}");
        String::from_utf8_lossy(&o.stderr).to_string()
    };
    let _ = std::fs::remove_file(&import);
    assert!(run().is_empty());
    assert_eq!(
        std::fs::read_to_string(&import).unwrap(),
        kimilti::GODOT_IMPORT
    );
    // Its own one again: nothing to say.
    assert!(run().is_empty());
    // Someone else's is left as it is, with a word about it.
    std::fs::write(&import, "[params]\n").unwrap();
    assert!(run().contains("left as it is"));
    assert_eq!(std::fs::read_to_string(&import).unwrap(), "[params]\n");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn it_leaps_from_one_car_into_another_or_onto_a_motorbike() {
    let scene = include_bytes!("../examples/atlama.glb");
    let script = include_str!("../examples/atlama.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let head: Vec<&str> = script
        .lines()
        .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
        .collect();
    let head = head.join("\n");
    let n = 80;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let hips = |m: &[M4], p: &str| {
        let z = if p == "govde2" { 1.35 } else { -1.35 };
        m_point(&m[k(p)], [0.2, 0.87, z])
    };
    // Up over the gap as both go, into the other's driving seat.
    let across = clip("arabadan_arabaya");
    let lands = m_point(
        &m_inverse(&across[n][k("araba2")]).unwrap(),
        hips(&across[n], "govde2"),
    );
    assert!(lands[2] < 2.6 - 0.15 && lands[2] > 2.6 - 0.7, "{lands:?}");
    assert!(
        (lands[0] - 0.25).abs() < 0.3 && lands[1] < 1.05,
        "{lands:?}"
    );
    let (sat, up) = (
        hips(&across[n * 9 / 40], "govde2"),
        hips(&across[n * 16 / 40], "govde2"),
    );
    assert!(up[1] > sat[1] + 0.2, "{sat:?} {up:?}");
    // Onto the motorbike beside the car.
    let bike = clip("motora_atla");
    let on = hips(&bike[n], "govde");
    assert!((on[2] + 2.1).abs() < 0.15 && on[1] > 0.75, "{on:?}");
    // Astride: one foot either side of it.
    let foot = |p: &str| m_point(&bike[n][k(p)], [0.2, 0.05, -1.22])[2] + 2.1;
    assert!(
        foot("sol_baldir") * foot("sag_baldir") < 0.0,
        "{} {}",
        foot("sol_baldir"),
        foot("sag_baldir")
    );
    let run = |lines: &str| {
        let src = format!("{head}\nklip a\n{lines}");
        animate(scene, &src, &Options::default())
    };
    let error = |lines: &str| run(lines).err().unwrap();
    assert!(error("govde: bin motor, atla, 0.4..1.6").contains("sit in the first"));
    let far = "govde2: bin araba, içinde, koltuk=yolcu\ngovde2: bin motor, atla, 0.4..1.6";
    assert!(error(far).contains("too far"));
    let glb = |l: &str| run(l).unwrap().glb;
    let sits = "govde2: bin araba, içinde, koltuk=yolcu\n";
    assert_eq!(
        glb(&format!(
            "{sits}govde2: bin araba2, atla, koltuk=sürücü, 0.4..1.6"
        )),
        glb(&format!(
            "{sits}govde2: get-on araba2, leap, seat=driver, 0.4..1.6"
        ))
    );
}

#[test]
fn at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other() {
    let scene = include_bytes!("../examples/surus.glb");
    let script = include_str!("../examples/surus.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 80;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let near = &all.iter().find(|c| c.0 == "yakından").unwrap().3;
    const HAND: V3 = [0.2, 0.88, -1.07];
    let mut turned: f64 = 0.0;
    for m in &near[n * 10 / 40..n * 30 / 40] {
        let car = m_inverse(&m[k("araba")]).unwrap();
        let wheel = m_point(&m[k("direksiyon")], [0.62, 1.12, -0.4]);
        let steers = len(sub(m_point(&m[k("sag_on_kol")], HAND), wheel));
        assert!(steers < 0.3, "{steers}");
        // Out of its own window, on the left.
        let shoots = m_point(&car, m_point(&m[k("sol_on_kol")], HAND));
        assert!(shoots[2] < -0.55, "{shoots:?}");
        let a = m_dir(&m[k("direksiyon")], [0.0, 1.0, 0.0]);
        let b = m_dir(&m[k("araba")], [0.0, 1.0, 0.0]);
        turned = turned.max(dot(norm(a), norm(b)).clamp(-1.0, 1.0).acos().to_degrees());
    }
    assert!(turned > 10.0, "{turned}");
}

#[test]
fn it_dives_in_swims_treads_water_and_climbs_out() {
    let scene = include_bytes!("../examples/yuzme.glb");
    let script = include_str!("../examples/yuzme.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 64;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let hips = |m: &[M4]| m_point(&m[k("govde")], [0.2, 0.87, 0.0]);
    let head = |m: &[M4]| m_point(&m[k("kafa")], [0.2, 1.74, 0.0]);
    // Through the air and flat on the water, two metres out (the water's top is 0.3 down).
    let swim = clip("dal_kulaç_çık");
    let at = |t: f64| &swim[(t / 6.4 * n as f64).round() as usize];
    let up = hips(at(0.75));
    let lands = hips(at(1.5));
    assert!(up[1] > 0.6 && up[0] > 0.8, "{up:?}");
    assert!((lands[1] + 0.3).abs() < 0.2 && lands[0] > 1.6, "{lands:?}");
    // Swims across, then up onto the far edge on its feet.
    let ashore = hips(at(6.4));
    let feet = m_point(&at(6.4)[k("sol_baldir")], [0.2, 0.0, 0.0]);
    assert!(ashore[0] > 5.05 && ashore[1] > 0.7, "{ashore:?}");
    assert!(feet[1].abs() < 0.1, "{feet:?}");
    // Treading water: the head stays out of it all along.
    let tread = clip("su_bekle");
    for m in &tread[n / 3..] {
        let h = head(m);
        assert!(h[1] > -0.2 && h[1] < 0.6, "{h:?}");
    }
    let head_lines: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
    let run = |lines: &str| {
        let src = format!("{}\nklip a\n{lines}", head_lines.join("\n"));
        animate(scene, &src, &Options::default()).unwrap().glb
    };
    assert_eq!(
        run("govde: dal (2,0,-1.15), 0..1.5\ngovde: kulaç 2, 1.5..3.5, devam\ngovde: su-bekle, 3.5..5, devam"),
        run("govde: dive (2,0,-1.15), 0..1.5\ngovde: freestyle 2, 1.5..3.5, then\ngovde: tread, 3.5..5, then")
    );
}

#[test]
fn it_swims_under_water_holds_the_edge_and_tows_a_drowning_one_out() {
    let scene = include_bytes!("../examples/kurtarma.glb");
    let script = include_str!("../examples/kurtarma.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 64;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let head = |m: &[M4], p: &str, at: V3| m_point(&m[k(p)], at);
    let at = |c: &[Vec<M4>], long: f64, t: f64| c[(t / long * n as f64).round() as usize].clone();
    // Under the water (its top is 0.3 down) all the way, then up again.
    let under = clip("su_altı");
    for t in [2.4, 3.0, 3.6] {
        let h = head(&at(under, 5.2, t), "kafa", [0.2, 1.74, 0.0]);
        assert!(h[1] < -0.4 && h[1] > -1.4, "{t} {h:?}");
    }
    let up = head(&at(under, 5.2, 5.2), "kafa", [0.2, 1.74, 0.0]);
    assert!(up[1] > -0.4 && up[0] > 5.5, "{up:?}");
    // At the edge, its forearms up out of the water.
    let edge = clip("kenara_tutun");
    let m = at(edge, 8.4, 5.0);
    let hand = head(&m, "sag_on_kol", [0.2, 0.88, 0.28]);
    let face = head(&m, "kafa", [0.2, 1.74, 0.0]);
    assert!(hand[1] > -0.1 && face[1] > -0.2, "{hand:?} {face:?}");
    // Towed on its back towards the edge, the hands under its arms all the way.
    let tow = clip("kurtarma");
    let shoulder = [3.0, 0.3, 1.6];
    let mut was = f64::MAX;
    for t in [3.5, 5.0, 6.5] {
        let m = at(tow, 7.5, t);
        let s = head(&m, "govde2", shoulder);
        let h = head(&m, "sag_on_kol", [0.2, 0.88, 0.28]);
        assert!(
            len(sub(s, h)) < 0.4 && (s[1] + 0.25).abs() < 0.1,
            "{t} {s:?} {h:?}"
        );
        assert!(s[0] < was - 0.3, "{t} {s:?}");
        was = s[0];
    }
    let end = at(tow, 7.5, 7.5);
    let (top, hips) = (
        head(&end, "govde2", [3.0, 0.38, 1.6]),
        head(&end, "govde2", [3.0, -0.28, 1.6]),
    );
    // Still afloat on its back: flat, head towards the edge.
    assert!(
        (top[1] - hips[1]).abs() < 0.2 && hips[0] - top[0] > 0.5,
        "{top:?} {hips:?}"
    );
    let src = |words: &str| {
        let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let glb = |words: &str| animate(scene, &src(words), &Options::default());
    let tr = "govde2: boğul\ngovde: su-altı 1, 0..2\ngovde: kenara-tutun, 2..4, devam\ngovde: kurtar govde2 1.0, 4..8, devam";
    let en = "govde2: drown\ngovde: underwater 1, 0..2\ngovde: hold-edge, 2..4, then\ngovde: rescue govde2 1.0, 4..8, then";
    assert_eq!(glb(tr).unwrap().glb, glb(en).unwrap().glb);
    let calm = glb("govde2: su-bekle\ngovde: kurtar govde2 1.0, 1..5");
    assert!(calm.err().unwrap().contains("drowning"));
}

#[test]
fn it_gets_into_a_boat_paddles_falls_overboard_and_gets_out() {
    let scene = include_bytes!("../examples/tekne.glb");
    let script = include_str!("../examples/tekne.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 100;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let long = |name: &str| if name == "binip_kürek" { 10.0 } else { 7.0 };
    let at = |name: &str, t: f64| clip(name)[(t / long(name) * n as f64).round() as usize].clone();
    let hips = |m: &[M4]| m_point(&m[k("govde")], [0.2, 0.87, 0.0]);
    let paddle = |m: &[M4], y: f64| m_point(&m[k("kurek")], [3.15, -0.45, 1.35 + y]);
    // In its seat, inside the boat (its middle is 1.35 out from the jetty, its sides 0.65 off that).
    let sits = hips(&at("binip_kürek", 4.6));
    assert!((sits[2] - 1.35).abs() < 0.5 && sits[1] < -0.4, "{sits:?}");
    // The paddle across both hands, one end down in the water then the other, as the boat goes.
    let mut dips = [false; 2];
    for i in 0..=40 {
        let m = at("binip_kürek", 6.0 + 0.1 * f64::from(i));
        let (a, b) = (paddle(&m, -1.1), paddle(&m, 1.1));
        let h = (hips(&m)[0] - paddle(&m, 0.0)[0]).abs();
        assert!(h < 1.0, "{i} {h}");
        dips[0] |= a[1] < -0.65 && b[1] > -0.2;
        dips[1] |= b[1] < -0.65 && a[1] > -0.2;
    }
    assert!(dips[0] && dips[1], "{dips:?}");
    // Laid back in the boat, two metres on.
    let left = paddle(&at("binip_kürek", 10.0), 0.0);
    assert!(close(left, [5.15, -0.45, 1.35]), "{left:?}");
    // Shot, over the side away from the jetty and into the water.
    let gone = hips(&at("suya_düş", 7.0));
    assert!(gone[2] > 1.9 && (gone[1] + 0.65).abs() < 0.2, "{gone:?}");
    // Out onto the jetty again, standing.
    let out = at("iskeleye_in", 7.0);
    let (up, foot) = (hips(&out), m_point(&out[k("sol_baldir")], [0.2, 0.0, 0.0]));
    assert!(up[2].abs() < 0.6 && foot[1].abs() < 0.05, "{up:?} {foot:?}");
    let src = |words: &str| {
        let head: Vec<&str> = script
            .lines()
            .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
            .collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    assert_eq!(
        glb("govde: yürü (2.6,0,0), 0..2.4\ngovde: bin tekne, 2.4..4.4, devam\ngovde: kürek kurek 2, 5..9\ngovde: in tekne, 9..11, devam"),
        glb("govde: walk (2.6,0,0), 0..2.4\ngovde: get-on tekne, 2.4..4.4, then\ngovde: paddle kurek 2, 5..9\ngovde: get-off tekne, 9..11, then")
    );
    // Without a paddle the arms do it alone.
    glb("govde: yürü (2.6,0,0), 0..2.4\ngovde: bin tekne, 2.4..4.4, devam\ngovde: kürek 2, 5..9");
}

#[test]
fn a_horse_draws_a_cart_that_trails_and_turns_after_it() {
    let scene = include_bytes!("../examples/atarabasi.glb");
    let script = include_str!("../examples/atarabasi.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 100;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let cart = |m: &[M4]| m_point(&m[k("araba")], [-2.2, 0.75, 0.62]);
    let ahead = |m: &[M4]| m_dir(&m[k("araba")], [1.0, 0.0, 0.0]);
    let horse = |m: &[M4]| m_point(&m[k("at_govde")], [0.0, 1.25, 0.62]);
    let go = clip("bin_ve_sür");
    for m in go {
        // Its front kept behind the animal all the way, round the bend too.
        let d = sub(horse(m), cart(m));
        assert!((len([d[0], 0.0, d[2]]) - 2.2).abs() < 0.05, "{d:?}");
        assert!((cart(m)[1] - 0.75).abs() < 1e-6, "{:?}", cart(m));
    }
    // Turned as the road does by the end: 45 degrees to its left.
    let way = ahead(&go[n]);
    assert!(
        (way[0] - 0.707).abs() < 0.05 && (way[2] + 0.707).abs() < 0.05,
        "{way:?}"
    );
    // Its wheels roll as it goes.
    let wheel = |m: &[M4]| m_dir(&m[k("tekerler")], [1.0, 0.0, 0.0]);
    let (a, b) = (wheel(&go[40]), wheel(&go[45]));
    assert!(dot(a, b) < 0.99, "{a:?} {b:?}");
    let hips = |m: &[M4]| m_point(&m[k("govde")], [-1.75, 0.87, -0.45]);
    let hand = |m: &[M4]| m_point(&m[k("sag_on_kol")], [-1.75, 0.88, -0.17]);
    for m in &go[50..] {
        // The reins out in front, the hands over its knees.
        let reach = dot(sub(hand(m), hips(m)), ahead(m));
        assert!(reach > 0.3 && reach < 0.6, "{reach}");
    }
    // Down off it onto its feet, by the front of it.
    let off = &clip("in")[n];
    let foot = m_point(&off[k("sol_baldir")], [-1.75, 0.0, -0.57]);
    assert!(foot[1].abs() < 0.05 && hips(off)[1] > 0.8, "{foot:?}");
    // Shot, it falls off and lies there as the cart goes on.
    let fell = &clip("düş")[n];
    assert!(
        hips(fell)[1] < 0.3 && cart(fell)[0] > 2.0,
        "{:?}",
        hips(fell)
    );
    let src = |words: &str| {
        let head: Vec<&str> = script
            .lines()
            .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
            .collect();
        format!("{}\n{words}", head.join("\n"))
    };
    let glb = |words: &str| animate(scene, &src(words), &Options::default());
    assert_eq!(
        glb("koşum araba -> at_govde\ngovde: bin araba, içinde\nat_govde: yürü (3,0,0), 0..3")
            .unwrap()
            .glb,
        glb("hitch araba -> at_govde\ngovde: get-on araba, inside\nat_govde: walk (3,0,0), 0..3")
            .unwrap()
            .glb
    );
    let wrong = glb("koşum araba\nat_govde: yürü (3,0,0), 0..3")
        .err()
        .unwrap();
    assert!(wrong.contains("koşum"), "{wrong}");
    let itself = glb("koşum araba -> araba\nat_govde: yürü (3,0,0), 0..3")
        .err()
        .unwrap();
    assert!(itself.contains("itself"), "{itself}");
}

#[test]
fn the_driver_shakes_the_reins_to_go_pulls_them_to_stop_and_two_horses_draw_together() {
    let scene = include_bytes!("../examples/arabaci.glb");
    let script = include_str!("../examples/arabaci.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 80;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let at = |name: &str, long: f64, t: f64| &clip(name)[(t / long * n as f64).round() as usize];
    let cart = |m: &[M4]| m_point(&m[k("araba")], [-2.2, 0.75, 0.62]);
    let hand = |m: &[M4]| m_point(&m[k("sag_on_kol")], [-1.75, 0.88, -0.17]);
    let head = |m: &[M4]| m_point(&m[k("kafa")], [-1.75, 1.74, -0.45]);
    let hips = |m: &[M4]| m_point(&m[k("govde")], [-1.75, 0.87, -0.45]);
    // The reins go up and down before the horses set off; the cart waits for them.
    let ups: Vec<f64> = (0..=12)
        .map(|i| hand(at("hayda", 4.0, 0.3 + 0.1 * f64::from(i)))[1])
        .collect();
    let (lo, hi) = ups
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), &y| (a.min(y), b.max(y)));
    assert!(hi - lo > 0.15, "{lo} {hi}");
    let still = sub(cart(at("hayda", 4.0, 1.2)), cart(at("hayda", 4.0, 0.0)));
    let gone = sub(cart(at("hayda", 4.0, 4.0)), cart(at("hayda", 4.0, 1.2)));
    assert!(
        len(still) < 0.01 && (gone[0] - 3.0).abs() < 0.05,
        "{still:?} {gone:?}"
    );
    // Drawn in, it leans back; the cart comes to a stop.
    let lean = |t: f64| head(at("dur", 4.0, t))[0] - hips(at("dur", 4.0, t))[0];
    assert!(lean(2.3) < lean(1.2) - 0.15, "{} {}", lean(1.2), lean(2.3));
    let stop = sub(cart(at("dur", 4.0, 4.0)), cart(at("dur", 4.0, 3.0)));
    assert!(len(stop) < 0.01, "{stop:?}");
    // Two horses: the cart's front between them, its middle as far behind as ever.
    for t in [0.0, 1.5, 3.0, 4.5, 5.0] {
        let m = at("iki_atla_dönemeç", 5.0, t);
        let a = m_point(&m[k("at_govde")], [0.0, 1.25, 0.26]);
        let b = m_point(&m[k("at2_govde")], [0.0, 1.25, 0.98]);
        let mid = scale(add(a, b), 0.5);
        let d = sub(mid, cart(m));
        assert!((len([d[0], 0.0, d[2]]) - 2.2).abs() < 0.15, "{t} {d:?}");
    }
    let src = |words: &str| {
        let head: Vec<&str> = script
            .lines()
            .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
            .collect();
        format!("{}\n{words}", head.join("\n"))
    };
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    let go = "\nat_govde: yürü (3,0,0), 1..4\nat2_govde: yürü (3,0,0), 1..4";
    assert_eq!(
        glb(&format!("koşum araba -> at_govde at2_govde\ngovde: bin araba, içinde\ngovde: dizgin-salla, 0..1\ngovde: dizgin-çek, 3..4.5{go}")),
        glb(&format!("hitch araba -> at_govde, at2_govde\ngovde: get-on araba, inside\ngovde: shake-reins, 0..1\ngovde: pull-reins, 3..4.5{go}"))
    );
}

#[test]
fn wolves_draw_a_sled_its_driver_standing_on_the_back() {
    let scene = include_bytes!("../examples/kizak.glb");
    let script = include_str!("../examples/kizak.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 60;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let at = |name: &str, long: f64, t: f64| &clip(name)[(t / long * n as f64).round() as usize];
    let hips = |m: &[M4]| m_point(&m[k("govde")], [-2.5, 0.87, -0.7]);
    let foot = |m: &[M4]| m_point(&m[k("sol_baldir")], [-2.5, 0.0, -0.82]);
    let hand = |m: &[M4]| m_point(&m[k("sag_on_kol")], [-2.5, 0.88, -0.42]);
    let bar = |m: &[M4]| m_point(&m[k("kizak")], [-2.02, 0.97, 0.0]);
    for t in [2.2, 3.5, 5.0] {
        let m = at("bin_ve_kos", 5.0, t);
        // Upright on the back of it, a foot on each runner, the hands on the handlebar.
        let (h, f, b) = (hips(m), foot(m), bar(m));
        assert!(
            (h[1] - 0.95).abs() < 0.05 && (f[1] - 0.08).abs() < 0.04,
            "{h:?} {f:?}"
        );
        assert!((f[2].abs() - 0.3).abs() < 0.05, "{f:?}");
        assert!(
            len(sub(hand(m), add(b, [0.0, 0.0, 0.2]))) < 0.2,
            "{:?} {b:?}",
            hand(m)
        );
        assert!((b[0] - h[0] - 0.38).abs() < 0.1, "{h:?} {b:?}");
    }
    // Got down while it goes, it stays there as the sled goes on.
    let (a, b) = (hips(at("in", 3.0, 2.2)), hips(at("in", 3.0, 3.0)));
    assert!(len(sub(a, b)) < 1e-6, "{a:?} {b:?}");
    assert!(bar(at("in", 3.0, 3.0))[0] - b[0] > 1.5, "{b:?}");
    let src = |words: &str| {
        let head: Vec<&str> = script
            .lines()
            .filter(|l| l.starts_with("figür") || l.starts_with("koşum"))
            .collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    assert_eq!(
        glb("govde: bin kizak, koltuk=ayakta, 0..2\nk_govde: koş (4,0,0), 2..4\nk2_govde: koş (4,0,0), 2..4"),
        glb("govde: get-on kizak, seat=standing, 0..2\nk_govde: run (4,0,0), 2..4\nk2_govde: run (4,0,0), 2..4")
    );
    // Standing is for what an animal draws, not for a car.
    let free = format!(
        "{}\nklip a\ngovde: bin kizak, koltuk=ayakta, 0..2",
        script
            .lines()
            .filter(|l| l.starts_with("figür"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let wrong = animate(scene, &free, &Options::default()).err().unwrap();
    assert!(wrong.contains("ayakta"), "{wrong}");
}

#[test]
fn it_grooms_feeds_and_leads_a_horse() {
    let scene = include_bytes!("../examples/bakim.glb");
    let script = include_str!("../examples/bakim.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 60;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let at = |name: &str, long: f64, t: f64| &clip(name)[(t / long * n as f64).round() as usize];
    let hand = |m: &[M4], s: &str, z: f64| m_point(&m[k(s)], [0.0, 0.88, z]);
    let hands = |m: &[M4]| [hand(m, "sag_on_kol", 0.28), hand(m, "sol_on_kol", -0.28)];
    let near = |m: &[M4], p: V3| {
        hands(m)
            .iter()
            .map(|h| len(sub(*h, p)))
            .fold(f64::MAX, f64::min)
    };
    // On the flank, stroke after stroke along it.
    let flank: Vec<V3> = (0..=20)
        .map(|i| {
            let h = hands(at("timar", 6.0, 1.0 + 0.2 * f64::from(i)));
            if h[0][2] > h[1][2] {
                h[0]
            } else {
                h[1]
            }
        })
        .collect();
    let (lo, hi) = flank
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), h| (a.min(h[0]), b.max(h[0])));
    assert!(hi - lo > 0.35, "{lo} {hi}");
    for h in &flank {
        // The horse's side is 0.37 from the figure, at the height of its belly.
        assert!(
            (h[2] - 0.33).abs() < 0.06 && h[1] > 1.1 && h[1] < 1.5,
            "{h:?}"
        );
    }
    // A palm under its muzzle, which is at the front of its head and lower than its middle.
    let head = |m: &[M4]| m_point(&m[k("at_kafa")], [1.42, 2.02, 0.62]);
    let m = at("yemle", 5.0, 3.4);
    let palm = hands(m)
        .into_iter()
        .min_by(|a, b| len(sub(*a, head(m))).total_cmp(&len(sub(*b, head(m)))))
        .unwrap();
    let d = sub(palm, head(m));
    assert!(len(d) < 0.4 && d[1] < -0.1 && d[0] > 0.0, "{d:?}");
    // By the halter all the way as the two walk on.
    let mut was = f64::NAN;
    for t in [2.0, 3.0, 4.0, 5.0] {
        let m = at("yedek", 6.0, t);
        let gap = near(m, head(m));
        if !was.is_nan() {
            assert!((gap - was).abs() < 0.03, "{t} {gap} {was}");
        }
        assert!(gap < 0.35, "{t} {gap}");
        was = gap;
    }
    assert!(head(at("yedek", 6.0, 5.0))[0] - head(at("yedek", 6.0, 1.5))[0] > 2.9);
    let src = |words: &str| {
        let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
        format!(
            "{}\nklip a\nat_govde: bekle, 0..4\n{words}",
            head.join("\n")
        )
    };
    let glb = |words: &str| animate(scene, &src(words), &Options::default());
    assert_eq!(
        glb("govde: tımar at_govde, 0..2\ngovde: yemle at_govde, 2..3, devam\ngovde: yedek at_govde, 3..4, devam").unwrap().glb,
        glb("govde: groom at_govde, 0..2\ngovde: feed at_govde, 2..3, then\ngovde: lead at_govde, 3..4, then").unwrap().glb
    );
    // It looks after an animal, not a thing or another person.
    let wrong = glb("govde: tımar kafa, 0..2").err().unwrap();
    assert!(wrong.contains("four-legged"), "{wrong}");
    // Too far off, it is told so.
    let far = glb("govde: yürü (-2,0,0), 0..1\ngovde: tımar at_govde, 1..3, devam").unwrap();
    assert!(
        far.report
            .warnings
            .iter()
            .any(|w| w.contains("out of reach")),
        "{:?}",
        far.report.warnings
    );
}

#[test]
fn farm_work_chops_digs_rakes_and_carries_a_bucket() {
    let scene = include_bytes!("../examples/ciftlik.glb");
    let script = include_str!("../examples/ciftlik.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 100;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let each = |name: &str| clip(name).iter();
    // A point of a thing as it lies at rest, where it is then.
    let on = |name: &str, m: &[M4], thing: &str, p: V3| {
        let rest = m_inverse(&clip(name)[0][k(thing)]).unwrap();
        m_point(&m_mul(&m[k(thing)], &rest), p)
    };
    let axe = |m: &[M4]| on("odun_kes", m, "balta", [0.47, 0.80, -0.45]);
    let block = [0.75, 0.4, 0.0];
    let head = |m: &[M4]| m_point(&m[k("kafa")], [0.0, 1.74, 0.0]);
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for m in each("odun_kes") {
        let a = axe(m);
        low = low.min(len(sub(a, block)));
        high = high.max(a[1] - head(m)[1]);
    }
    // Its head comes down on the block, and goes up well over the figure's head.
    assert!(low < 0.3 && high > 0.6, "{low} {high}");
    let blade = |m: &[M4]| on("kaz", m, "kurek", [0.4, 0.12, 0.5]);
    // Into the ground a little way, no further.
    let deepest = each("kaz").map(|m| blade(m)[1]).fold(f64::MAX, f64::min);
    assert!((deepest + 0.14).abs() < 0.02, "{deepest}");
    let tines = |m: &[M4]| on("tirmikla", m, "tirmik", [0.4, -0.005, -0.7]);
    // On the ground, drawn back over it: never under it, once in both hands.
    let rakes: Vec<V3> = each("tirmikla")
        .skip(10)
        .take(80)
        .map(|m| tines(m))
        .collect();
    let lowest = rakes.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
    let on_it = rakes.iter().filter(|p| p[1] < 0.03).count();
    assert!(lowest > -0.01 && on_it > 40, "{lowest} {on_it}");
    // Carried by its handle, it hangs upright as the arm swings.
    for m in each("kova_tasi").skip(50) {
        let up = norm(m_dir(&m[k("kova")], [0.0, 1.0, 0.0]));
        assert!(up[1] > 0.99, "{up:?}");
    }
    let src = |words: &str| {
        let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    assert_eq!(
        glb("govde: odun-kes balta 2, 0..3\ngovde: kaz kurek 2, 3..6\ngovde: tırmıkla tirmik 2, 6..9\ngovde: tut kova, sapından, 9..10"),
        glb("govde: chop balta 2, 0..3\ngovde: dig kurek 2, 3..6\ngovde: rake tirmik 2, 6..9\ngovde: take kova, by-handle, 9..10")
    );
}

#[test]
fn loads_go_on_the_shoulder_pour_out_and_stack_up() {
    let scene = include_bytes!("../examples/yuk.glb");
    let script = include_str!("../examples/yuk.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let n = 110;
    let all = clips(scene, script, n);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let on = |name: &str, m: &[M4], thing: &str, p: V3| {
        let rest = m_inverse(&clip(name)[0][k(thing)]).unwrap();
        m_point(&m_mul(&m[k(thing)], &rest), p)
    };
    // On the shoulder as it walks: up by the head, over the body.
    let walks = clip("cuval_tasi");
    for m in &walks[45..70] {
        let sack = on("cuval_tasi", m, "cuval", [0.4, 0.13, 0.0]);
        let hips = on("cuval_tasi", m, "govde", [0.0, 0.9, 0.0]);
        assert!(sack[1] > 1.5, "{sack:?}");
        assert!(len(sub([sack[0], 0.0, sack[2]], [hips[0], 0.0, hips[2]])) < 0.4);
    }
    // Put down again on the ground.
    let last = walks.last().unwrap();
    let sack = on("cuval_tasi", last, "cuval", [0.4, 0.13, 0.0]);
    assert!((sack[1] - 0.13).abs() < 0.02, "{sack:?}");
    // Tipped over mouth forward, the other hand under it; hanging again at the end.
    let pours = clip("su_dok");
    let up = |m: &[M4]| norm(m_dir(&m[k("kova")], [0.0, 1.0, 0.0]));
    let most = pours.iter().map(|m| up(m)[0]).fold(f64::MIN, f64::max);
    let lowest = pours.iter().map(|m| up(m)[1]).fold(f64::MAX, f64::min);
    assert!(most > 0.7 && lowest < -0.3, "{most} {lowest}");
    assert!(up(pours.last().unwrap())[1] > 0.99);
    let tipped = pours
        .iter()
        .max_by(|a, b| up(a)[0].total_cmp(&up(b)[0]))
        .unwrap();
    let bottom = on("su_dok", tipped, "kova", [0.35, 0.0, 0.3]);
    let hand = on("su_dok", tipped, "sol_on_kol", [0.0, 0.88, -0.28]);
    assert!(len(sub(bottom, hand)) < 0.12, "{bottom:?} {hand:?}");
    // One on the block, the other on that one.
    let end = clip("odun_yig").last().unwrap();
    let first = on("odun_yig", end, "odun2", [0.0, 0.18, -2.05]);
    let second = on("odun_yig", end, "odun1", [0.0, 0.06, -2.05]);
    assert!((first[1] - 0.36).abs() < 0.01 && (second[1] - 0.48).abs() < 0.01);
    assert!(
        first[0].abs() < 0.02 && (first[2] + 3.1).abs() < 0.02,
        "{first:?}"
    );
    assert!((second[0] - first[0]).abs() < 0.01 && (second[2] - first[2]).abs() < 0.01);
    // A move cut short by the next one fades into it.
    let src = |words: &str| {
        let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let out = animate(
        scene,
        &src("govde: tut kova\ngovde: yürü (1.4,0,0), 0.8..2.6, devam"),
        &Options::default(),
    )
    .unwrap();
    let (names, frames) = replay(&out.glb, 79);
    let thigh = names.iter().position(|x| x == "sag_uyluk").unwrap();
    for w in frames.windows(2) {
        let (a, b) = (&w[0][thigh], &w[1][thigh]);
        let turn = |m: &M4| norm(m_dir(m, [0.0, -1.0, 0.0]));
        let angle = dot(turn(a), turn(b)).clamp(-1.0, 1.0).acos().to_degrees();
        assert!(angle < 20.0, "{angle}");
    }
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    assert_eq!(
        glb("govde: tut cuval, omzunda, 0..1.6\ngovde: bırak cuval, üstüne=kova, 1.6..3\ngovde: tut kova, sapından, 3..4\ngovde: dök kova, 4..6"),
        glb("govde: take cuval, on-shoulder, 0..1.6\ngovde: put-down cuval, onto=kova, 1.6..3\ngovde: take kova, by-handle, 3..4\ngovde: pour kova, 4..6")
    );
}

#[test]
fn a_barrow_rolls_ahead_and_two_carry_a_stretcher() {
    let scene = include_bytes!("../examples/elarabasi.glb");
    let script = include_str!("../examples/elarabasi.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 109);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all[0].3;
    let at = |m: &[M4], part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&m[k(part)], &rest), p)
    };
    let turn = |a: &M4, b: &M4| {
        let (u, v) = (
            norm(m_dir(a, [1.0, 0.0, 0.0])),
            norm(m_dir(b, [1.0, 0.0, 0.0])),
        );
        dot(u, v).clamp(-1.0, 1.0).acos().to_degrees()
    };
    // The wheel stays on the ground; the handles are in the hands as it goes.
    for (i, m) in frames.iter().enumerate() {
        let wheel = at(m, "teker", [2.45, 0.18, 0.0]);
        assert!((wheel[1] - 0.18).abs() < 0.01, "{i} {wheel:?}");
        if (32..72).contains(&i) {
            let handle = at(m, "elarabasi", [1.05, 0.36, 0.24]);
            let hand = at(m, "sag_on_kol", [1.0, 0.88, 0.28]);
            assert!(len(sub(handle, hand)) < 0.12, "{i} {handle:?} {hand:?}");
            assert!(handle[1] > 0.7);
        }
    }
    // It went on, the stone in it; its wheel turned against it; and it is down again.
    let (first, last) = (&frames[0], frames.last().unwrap());
    let stone = sub(
        at(last, "tas", [2.0, 0.62, 0.0]),
        at(first, "tas", [2.0, 0.62, 0.0]),
    );
    assert!(stone[0] > 2.0, "{stone:?}");
    let mid = &frames[50];
    let rolled = turn(
        &m_mul(&m_inverse(&mid[k("elarabasi")]).unwrap(), &mid[k("teker")]),
        &m_mul(
            &m_inverse(&frames[60][k("elarabasi")]).unwrap(),
            &frames[60][k("teker")],
        ),
    );
    assert!(rolled > 20.0, "{rolled}");
    assert!((at(last, "elarabasi", [1.05, 0.36, 0.24])[1] - 0.36).abs() < 0.01);

    let scene = include_bytes!("../examples/sedye.glb");
    let script = include_str!("../examples/sedye.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 113);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all[0].3;
    let at = |m: &[M4], part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&m[k(part)], &rest), p)
    };
    for m in &frames[35..80] {
        // Level, up between them, each with a hand on each pole.
        let (front, back) = (
            at(m, "sedye", [1.15, 0.25, -0.28]),
            at(m, "sedye", [-1.15, 0.25, -0.28]),
        );
        assert!(
            (front[1] - back[1]).abs() < 0.02 && front[1] > 0.7,
            "{front:?} {back:?}"
        );
        for (arm, x, z) in [
            ("sag_on_kol", 1.0, 0.28),
            ("sol_on_kol", 1.0, -0.28),
            ("sag_on_kol2", -1.0, 0.28),
            ("sol_on_kol2", -1.0, -0.28),
        ] {
            let hand = at(m, arm, [x, 0.88, z]);
            let pole = at(m, "sedye", [x, 0.25, if z > 0.0 { 0.28 } else { -0.28 }]);
            assert!(len(sub(hand, pole)) < 0.15, "{arm} {hand:?} {pole:?}");
        }
    }
    let last = frames.last().unwrap();
    let end = at(last, "sedye", [1.15, 0.25, -0.28]);
    assert!(
        (end[0] - 3.65).abs() < 0.1 && (end[1] - 0.25).abs() < 0.01,
        "{end:?}"
    );
    // Only one of them: the other has to take it too.
    let first = script.split("klip kose").next().unwrap();
    let one = first.replace("govde2: tut sedye, birlikte, 0..1.4\n", "");
    let one = one.replace("govde2: bırak sedye, 4.2..5.6, devam\n", "");
    let out = animate(scene, &one, &Options::default()).unwrap();
    assert!(out.report.warnings.iter().any(|w| w.contains("birlikte")));
    let src = |words: &str| {
        let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    assert_eq!(
        glb("govde: tut sedye, birlikte, 0..1.4\ngovde2: tut sedye, birlikte, 0..1.4\ngovde: bırak sedye, 2..3\ngovde2: bırak sedye, 2..3"),
        glb("govde: take sedye, together, 0..1.4\ngovde2: take sedye, together, 0..1.4\ngovde: put-down sedye, 2..3\ngovde2: put-down sedye, 2..3")
    );
    let scene = include_bytes!("../examples/elarabasi.glb");
    let script = include_str!("../examples/elarabasi.kimilti")
        .split("--- hareket ---")
        .nth(1)
        .unwrap();
    let src = |words: &str| {
        let head: Vec<&str> = script
            .lines()
            .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
            .collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    // Set down, it is taken up again and goes on from there.
    let twice = "govde: tut elarabasi, kollarından, 0..1.4\ngovde: yürü (1,0,0), 1.4..2.6, devam\n\
                 govde: bırak elarabasi, 2.6..4, devam\ngovde: tut elarabasi, kollarından, 4..5.4, devam\n\
                 govde: yürü (1,0,0), 5.4..6.6, devam\ngovde: bırak elarabasi, 6.6..8, devam";
    let again = clips(scene, &src(twice), 81);
    let k = |p: &str| again[0].2.iter().position(|x| x == p).unwrap();
    let frames = &again[0].3;
    let moved = |p: V3| {
        let rest = m_inverse(&frames[0][k("tas")]).unwrap();
        m_point(&m_mul(&frames[80][k("tas")], &rest), p)
    };
    let stone = moved([2.0, 0.62, 0.0]);
    assert!(
        (stone[0] - 4.0).abs() < 0.25 && (stone[1] - 0.62).abs() < 0.02,
        "{stone:?}"
    );
    assert_eq!(
        glb("govde: tut elarabasi, kollarından, 0..1.4\ngovde: bırak elarabasi, 2..3.4"),
        glb("govde: take elarabasi, by-handles, 0..1.4\ngovde: put-down elarabasi, 2..3.4")
    );
}

#[test]
fn turns_round_where_it_stands_and_into_a_new_way() {
    let scene = include_bytes!("../examples/don.glb");
    let script = include_str!("../examples/don.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 433);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let ahead = |m: &[M4]| {
        let f = m_dir(&m[k("govde")], [1.0, 0.0, 0.0]);
        norm([f[0], 0.0, f[2]])
    };
    let most_turn = |frames: &[Vec<M4>]| {
        frames
            .windows(2)
            .map(|w| {
                dot(ahead(&w[0]), ahead(&w[1]))
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees()
            })
            .fold(0.0, f64::max)
    };
    // Round where it stands: half way round, never at a jump, and on the same spot.
    let back = clip("geri_don");
    let at = |i: usize| m_point(&back[i][k("govde")], [0.0, 0.0, 0.0]);
    let (before, after) = (180, 252);
    assert!(dot(ahead(&back[before]), ahead(&back[after])) < -0.99);
    assert!(
        len(sub(at(before), at(after))) < 0.05,
        "{:?} {:?}",
        at(before),
        at(after)
    );
    assert!(most_turn(back) < 8.0, "{}", most_turn(back));
    // It steps round: each foot comes up in turn, and the one it stands on stays put.
    for (shin, side) in [("sol_baldir", -0.12), ("sag_baldir", 0.12)] {
        let rest = m_inverse(&back[0][k(shin)]).unwrap();
        let foot = |i: usize| m_point(&m_mul(&back[i][k(shin)], &rest), [0.0, 0.0, side]);
        let high = (before..after).map(|i| foot(i)[1]).fold(0.0, f64::max);
        assert!(high > 0.08, "{shin} {high}");
        for i in before + 1..after - 1 {
            let (a, b) = (foot(i), foot(i + 1));
            if a[1] < 0.003 && b[1] < 0.003 {
                assert!(len(sub(a, b)) < 0.012, "{shin} {i} {a:?} {b:?}");
            }
        }
    }
    // Walking another way, it turns over its first steps; then a quarter round to its left.
    // Walking up to the turn and away from it, it goes at its own pace to the end.
    let step = |i: usize| len(sub(at(i + 12), at(i)));
    let (into, out) = (step(168), step(252));
    let pace = step(120);
    assert!(into > 0.9 * pace && out > 0.9 * pace, "{into} {out} {pace}");
    let corner = clip("kose");
    assert!(most_turn(corner) < 10.0, "{}", most_turn(corner));
    let end = ahead(corner.last().unwrap());
    assert!(end[2] > 0.99, "{end:?}");
    let src = |words: &str| {
        let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    assert_eq!(
        glb("govde: dön 180, 0..1\ngovde: dön sağ 90, 1..2, devam\ngovde: dön geri, 2..3, devam"),
        glb("govde: turn-round 180, 0..1\ngovde: turn-round right 90, 1..2, devam\ngovde: turn-round back, 2..3, devam")
    );
    assert!(animate(scene, &src("govde: dön çok"), &Options::default()).is_err());
    // A skeleton turns round too.
    let bones = "figür adam: otomatik\nklip a\nadam: yürü (0,0,2), 0..2\nadam: dön 180, 2..3.2, devam\nadam: yürü (0,0,-2), 3.2..5.2, devam";
    let out = animate(&skeleton("mixamorig:"), bones, &Options::default()).unwrap();
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
}

#[test]
fn the_one_behind_follows_the_front_one_round_a_corner() {
    let scene = include_bytes!("../examples/sedye.glb");
    let script = include_str!("../examples/sedye.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 445);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all.iter().find(|c| c.0 == "kose").unwrap().3;
    let at = |m: &[M4], part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&m[k(part)], &rest), p)
    };
    let across = |a: V3, b: V3| len([a[0] - b[0], 0.0, a[2] - b[2]]);
    for m in &frames[90..355] {
        // Still the length of the stretcher apart, near enough, and both hands on it.
        let (front, back) = (
            at(m, "govde", [1.0, 1.2, 0.0]),
            at(m, "govde2", [-1.0, 1.2, 0.0]),
        );
        let apart = across(front, back);
        assert!((1.8..2.05).contains(&apart), "{apart}");
        let hand = at(m, "sag_on_kol2", [-1.0, 0.88, 0.28]);
        let pole = at(m, "sedye", [-1.0, 0.25, 0.28]);
        assert!(len(sub(hand, pole)) < 0.05, "{hand:?} {pole:?}");
    }
    // Round the corner: the stretcher lies along the new way, the front one at the path's end.
    let last = frames.last().unwrap();
    let front = at(last, "govde", [1.0, 1.2, 0.0]);
    assert!(across(front, [4.0, 0.0, -2.0]) < 0.1, "{front:?}");
    let long = sub(
        at(last, "sedye", [1.15, 0.25, -0.28]),
        at(last, "sedye", [-1.15, 0.25, -0.28]),
    );
    let long = norm([long[0], 0.0, long[2]]);
    assert!(long[2] < -0.8, "{long:?}");
    let src = |words: &str| {
        let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let run = |words: &str| animate(scene, &src(words), &Options::default());
    assert_eq!(
        run("govde: yürü yol (0,0,0) (1,0,0) (1,1,0), 0..2\ngovde2: takip govde, 0..2")
            .unwrap()
            .glb,
        run("govde: walk path (0,0,0) (1,0,0) (1,1,0), 0..2\ngovde2: go-after govde, 0..2")
            .unwrap()
            .glb
    );
    // It ends behind the leader, on its track, not on its spot: the walk is cut as long as the
    // leader's.
    let walk = clips(
        scene,
        &src("govde: yürü yol (0,0,0) (1,0,0) (1,1,0), 0..2\ngovde2: takip govde, 0..2"),
        61,
    );
    let ends = walk[0].3.last().unwrap();
    let rest = |p: &str| m_inverse(&walk[0].3[0][k(p)]).unwrap();
    let lead = m_point(&m_mul(&ends[k("govde")], &rest("govde")), [1.0, 1.2, 0.0]);
    let back = m_point(
        &m_mul(&ends[k("govde2")], &rest("govde2")),
        [-1.0, 1.2, 0.0],
    );
    assert!(across(lead, back) > 1.5, "{lead:?} {back:?}");
    assert!(run("govde: yürü (1,0,0), 0..2\ngovde2: takip govde, 1..3").is_err());
    assert!(run("govde: takip govde, 0..2").is_err());
}

#[test]
fn loads_go_up_the_stairs_and_a_stretcher_tips_with_them() {
    let scene = include_bytes!("../examples/merdiven_yuk.glb");
    let script = include_str!("../examples/merdiven_yuk.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 265);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    // How high the stairs are under a point (they start at x = 2.6, 0.3 deep, 0.18 high).
    let stair = |x: f64| {
        if x < 2.6 {
            0.0
        } else {
            (((x - 2.6) / 0.3).floor() + 1.0).min(6.0) * 0.18
        }
    };
    let at = |frames: &[Vec<M4>], m: &[M4], part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&m[k(part)], &rest), p)
    };
    // The bucket and the box clear every step; the box is put down up on the landing.
    for (name, thing, under) in [
        ("kova", "kova", [0.35, 0.0, 0.3]),
        ("kutu", "kutu", [0.7, 0.0, 0.25]),
    ] {
        let frames = clip(name);
        for m in &frames[60..200] {
            let p = at(frames, m, thing, under);
            assert!(p[1] - stair(p[0]) > 0.1, "{name} {p:?}");
        }
    }
    let boxed = clip("kutu");
    let down = at(boxed, boxed.last().unwrap(), "kutu", [0.5, 0.0, 0.05]);
    assert!((down[1] - 1.08).abs() < 0.01, "{down:?}");
    // Up between the two, over the steps, the front end higher as they climb.
    let frames = clip("sedye");
    let mut tipped: f64 = 0.0;
    for m in &frames[60..220] {
        let front = at(frames, m, "sedye", [1.15, 0.25, -3.48]);
        let back = at(frames, m, "sedye", [-1.15, 0.25, -3.48]);
        assert!(
            front[1] - stair(front[0]) > 0.5 && back[1] - stair(back[0]) > 0.5,
            "{front:?} {back:?}"
        );
        tipped = tipped.max(front[1] - back[1]);
    }
    assert!(tipped > 0.5, "{tipped}");
    // Set down just over the step under each end, not on the ground below.
    let last = frames.last().unwrap();
    for x in [1.15, -1.15] {
        let end = at(frames, last, "sedye", [x, 0.25, -3.48]);
        let over = end[1] - stair(end[0]);
        assert!((0.15..0.45).contains(&over), "{end:?} {over}");
    }
}

#[test]
fn a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground() {
    let scene = include_bytes!("../examples/yokus.glb");
    let script = include_str!("../examples/yokus.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 229);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all[0].3;
    let at = |m: &[M4], part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&m[k(part)], &rest), p)
    };
    // The hill: up from x = 2.4 to 4.4 by 0.6, flat to 5.6, down again to 7.6.
    let hill = |x: f64| match x {
        x if x < 2.4 => 0.0,
        x if x < 4.4 => (x - 2.4) * 0.3,
        x if x < 5.6 => 0.6,
        x if x < 7.6 => 0.6 - (x - 5.6) * 0.3,
        _ => 0.0,
    };
    let mut tipped: (f64, f64) = (0.0, 0.0);
    for m in &frames[30..200] {
        let axle = at(m, "teker", [2.45, 0.18, 0.0]);
        let over = axle[1] - 0.18 - hill(axle[0]);
        assert!(over.abs() < 0.05, "{axle:?} {over}");
        let handle = at(m, "elarabasi", [1.05, 0.36, 0.24]);
        let hand = at(m, "sag_on_kol", [1.0, 0.88, 0.28]);
        assert!(len(sub(handle, hand)) < 0.05, "{handle:?} {hand:?}");
        // How much higher the wheel is than the handles, up the hill and down it.
        let lift = axle[1] - handle[1];
        tipped = (tipped.0.max(lift), tipped.1.min(lift));
    }
    assert!(tipped.0 > -0.35 && tipped.1 < -0.9, "{tipped:?}");
    let last = frames.last().unwrap();
    let stone = at(last, "tas", [2.0, 0.62, 0.0]);
    assert!(
        stone[0] > 9.0 && (stone[1] - 0.62).abs() < 0.03,
        "{stone:?}"
    );
}

#[test]
fn a_four_legged_one_turns_round_where_it_stands_and_into_a_new_way() {
    let scene = include_bytes!("../examples/at_don.glb");
    let script = include_str!("../examples/at_don.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 457);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let ahead = |m: &[M4]| {
        let f = m_dir(&m[k("at_govde")], [1.0, 0.0, 0.0]);
        norm([f[0], 0.0, f[2]])
    };
    let most_turn = |frames: &[Vec<M4>]| {
        frames
            .windows(2)
            .map(|w| {
                dot(ahead(&w[0]), ahead(&w[1]))
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees()
            })
            .fold(0.0, f64::max)
    };
    let round = clip("don");
    let rest = m_inverse(&round[0][k("at_govde")]).unwrap();
    let at = |i: usize| m_point(&m_mul(&round[i][k("at_govde")], &rest), [0.0, 1.25, 0.62]);
    // From 2.4 s to 4 s: half way round, on the same spot.
    let (before, after) = (144, 240);
    assert!(dot(ahead(&round[before]), ahead(&round[after])) < -0.99);
    assert!(
        len(sub(at(before), at(after))) < 0.05,
        "{:?} {:?}",
        at(before),
        at(after)
    );
    assert!(most_turn(round) < 8.0, "{}", most_turn(round));
    // It steps round: a hoof comes up and goes down again, and while it is down it stays put,
    // and the legs go on into the next walk without a jump.
    let hoof = |i: usize| {
        let rest = m_inverse(&round[0][k("at_sag_arka_alt")]).unwrap();
        m_point(
            &m_mul(&round[i][k("at_sag_arka_alt")], &rest),
            [-0.6, 0.0, 0.85],
        )
    };
    let high = (before..after).map(|i| hoof(i)[1]).fold(0.0, f64::max);
    assert!(high > 0.08, "{high}");
    for i in before..after {
        let (a, b) = (hoof(i), hoof(i + 1));
        if a[1] < 0.005 && b[1] < 0.005 {
            assert!(len(sub(a, b)) < 0.01, "{i} {a:?} {b:?}");
        }
    }
    for leg in [
        "at_sag_arka_ust",
        "at_sag_arka_alt",
        "at_sol_on_ust",
        "at_sol_on_alt",
    ] {
        for w in round[before - 12..after + 12].windows(2) {
            let (a, b) = (w[0][k(leg)], w[1][k(leg)]);
            let turn = |m: &M4| norm(m_dir(m, [0.0, -1.0, 0.0]));
            let angle = dot(turn(&a), turn(&b)).clamp(-1.0, 1.0).acos().to_degrees();
            assert!(angle < 12.0, "{leg} {angle}");
        }
    }
    // A quarter round to the right at the end: facing +y in the scene, -z here.
    assert!(
        ahead(round.last().unwrap())[2] < -0.99,
        "{:?}",
        ahead(round.last().unwrap())
    );
    let corner = clip("kose");
    assert!(most_turn(corner) < 10.0, "{}", most_turn(corner));
    let src = |words: &str| {
        let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
        format!("{}\nklip a\n{words}", head.join("\n"))
    };
    let glb = |words: &str| {
        animate(scene, &src(words), &Options::default())
            .unwrap()
            .glb
    };
    assert_eq!(
        glb("at_govde: dön 180, 0..1.4\nat_govde: dön sağ 90, 1.4..2.6, devam"),
        glb("at_govde: turn-round 180, 0..1.4\nat_govde: turn-round right 90, 1.4..2.6, devam")
    );
}

#[test]
fn what_is_carried_turns_round_with_the_one_turning() {
    let scene = include_bytes!("../examples/donus_yuk.glb");
    let script = include_str!("../examples/donus_yuk.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 253);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let clip = |name: &str| &all.iter().find(|c| c.0 == name).unwrap().3;
    let at = |frames: &[Vec<M4>], i: usize, part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&frames[i][k(part)], &rest), p)
    };
    // The bucket and the sack were on the right; turned round, they are still on its right, the
    // other side of the scene now, off the ground.
    for (name, thing, p) in [
        ("kova", "kova", [0.35, 0.15, 0.3]),
        ("cuval", "cuval", [0.4, 0.13, 0.0]),
    ] {
        let frames = clip(name);
        let last = frames.len() - 1;
        let body = &frames[last][k("govde")];
        let ahead = norm(m_dir(body, [1.0, 0.0, 0.0]));
        let right = norm(m_dir(body, [0.0, 0.0, 1.0]));
        assert!(ahead[0] < -0.99, "{name} {ahead:?}");
        let hips = at(frames, last, "govde", [0.0, 1.0, 0.0]);
        let item = at(frames, last, thing, p);
        assert!(
            dot(sub(item, hips), right) > 0.05 && item[1] > 0.3,
            "{name} {item:?} {hips:?}"
        );
    }
    // The box goes down on the ground in front of it, the way it faces now.
    let boxed = clip("kutu");
    let down = at(boxed, boxed.len() - 1, "kutu", [0.5, 0.15, 0.05]);
    assert!(down[0] < -0.2 && (down[1] - 0.15).abs() < 0.02, "{down:?}");
    // A barrow or a stretcher is not turned on the spot: it says so.
    let barrow = include_str!("../examples/elarabasi.kimilti")
        .split("--- hareket ---")
        .nth(1)
        .unwrap();
    let head: Vec<&str> = barrow
        .lines()
        .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
        .collect();
    let turned = format!(
        "{}\nklip a\ngovde: tut elarabasi, kollarından, 0..1.4\ngovde: dön 180, 1.4..3, devam",
        head.join("\n")
    );
    let out = animate(
        include_bytes!("../examples/elarabasi.glb"),
        &turned,
        &Options::default(),
    )
    .unwrap();
    // Pushed round a bend of its own: nothing to warn of.
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
    // Walked round a bend it goes with its hands on the handles and its wheel on the ground.
    let round = format!(
        "{}\nklip a\ngovde: tut elarabasi, kollarından, 0..1.4\ngovde: yürü yol (0,0,0) (1.6,0,0) (2.6,0.9,0) (1.6,1.8,0) (0,1.8,0), 1.4..7, devam",
        head.join("\n")
    );
    let bend = clips(include_bytes!("../examples/elarabasi.glb"), &round, 211);
    let kb = |p: &str| bend[0].2.iter().position(|x| x == p).unwrap();
    let frames = &bend.iter().find(|c| c.0 == "a").unwrap().3;
    let mut worst: f64 = 0.0;
    for i in 60..200 {
        let rest = |p: &str| m_inverse(&frames[0][kb(p)]).unwrap();
        let w = |p: &str, q: V3| m_point(&m_mul(&frames[i][kb(p)], &rest(p)), q);
        let axle = w("teker", [2.45, 0.18, 0.0]);
        assert!((axle[1] - 0.18).abs() < 0.015, "{i} {axle:?}");
        let gap = len(sub(
            w("elarabasi", [1.05, 0.36, 0.24]),
            w("sag_on_kol", [1.0, 0.88, 0.28]),
        ));
        worst = worst.max(gap);
    }
    // (The hand is measured at the end of the forearm as it was made; it twists a little.)
    assert!(worst < 0.05, "{worst}");
    let stretcher = include_str!("../examples/sedye.kimilti")
        .split("--- hareket ---")
        .nth(1)
        .unwrap();
    let head: Vec<&str> = stretcher
        .lines()
        .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
        .collect();
    let turned = format!(
        "{}\nklip a\ngovde: tut sedye, birlikte, 0..1.4\ngovde2: tut sedye, birlikte, 0..1.4\ngovde: dön 180, 1.4..3, devam",
        head.join("\n")
    );
    let out = animate(
        include_bytes!("../examples/sedye.glb"),
        &turned,
        &Options::default(),
    )
    .unwrap();
    assert!(
        out.report
            .warnings
            .iter()
            .any(|w| w.contains("turn round only when both")),
        "{:?}",
        out.report.warnings
    );
}

#[test]
fn two_with_a_stretcher_turn_it_round_a_bend() {
    let scene = include_bytes!("../examples/sedye.glb");
    let script = include_str!("../examples/sedye.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 529);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all.iter().find(|c| c.0 == "geri_don").unwrap().3;
    let at = |m: &[M4], part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&m[k(part)], &rest), p)
    };
    let across = |a: V3, b: V3| len([a[0] - b[0], 0.0, a[2] - b[2]]);
    let long = |m: &[M4]| {
        let d = sub(
            at(m, "sedye", [1.15, 0.25, -0.28]),
            at(m, "sedye", [-1.15, 0.25, -0.28]),
        );
        norm([d[0], 0.0, d[2]])
    };
    let mut was = long(&frames[90]);
    for m in &frames[90..440] {
        // Never closer than a stretcher allows, the hands on its poles, and it turns smoothly
        // round: it does not flip end for end as it goes past square.
        let apart = across(
            at(m, "govde", [1.0, 1.2, 0.0]),
            at(m, "govde2", [-1.0, 1.2, 0.0]),
        );
        assert!((1.75..2.05).contains(&apart), "{apart}");
        let hand = at(m, "sag_on_kol2", [-1.0, 0.88, 0.28]);
        let pole = at(m, "sedye", [-1.0, 0.25, 0.28]);
        assert!(len(sub(hand, pole)) < 0.05, "{hand:?} {pole:?}");
        let now = long(m);
        assert!(dot(now, was) > 0.99, "{was:?} {now:?}");
        was = now;
    }
    // The other way about at the end, the front one still in front, and round to the left.
    let end = &frames[440];
    assert!(long(end)[0] < -0.99, "{:?}", long(end));
    let (front, back) = (
        at(end, "govde", [1.0, 1.2, 0.0]),
        at(end, "govde2", [-1.0, 1.2, 0.0]),
    );
    assert!(front[0] < back[0] - 1.7, "{front:?} {back:?}");
    assert!(front[2] < -2.0, "{front:?}");
    // In English too.
    let head: Vec<&str> = script
        .lines()
        .filter(|l| l.starts_with("figür") || l.starts_with("bağla"))
        .collect();
    let run = |words: &str| {
        animate(
            scene,
            &format!("{}\nklip a\n{words}", head.join("\n")),
            &Options::default(),
        )
        .unwrap()
    };
    let turkish = run("govde: tut sedye, birlikte, 0..1.4\ngovde2: tut sedye, birlikte, 0..1.4\ngovde: dön 180, 1.4..4.4, devam\ngovde2: dön 180, 1.4..4.4, devam");
    assert!(
        turkish.report.warnings.is_empty(),
        "{:?}",
        turkish.report.warnings
    );
    let english = run("govde: hold sedye, together, 0..1.4\ngovde2: hold sedye, together, 0..1.4\ngovde: turn-round 180, 1.4..4.4, then\ngovde2: turn-round 180, 1.4..4.4, then");
    assert_eq!(turkish.glb, english.glb);
    // Not at the same time: still a warning.
    let apart = run("govde: tut sedye, birlikte, 0..1.4\ngovde2: tut sedye, birlikte, 0..1.4\ngovde: dön 180, 1.4..4.4, devam\ngovde2: dön 180, 1.6..4.6, devam");
    assert!(!apart.report.warnings.is_empty());
}

#[test]
fn a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back() {
    let scene = include_bytes!("../examples/pas.glb");
    let script = include_str!("../examples/pas.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 300);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all.iter().find(|c| c.0 == "pas").unwrap().3;
    let at = |i: usize, part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&frames[i][k(part)], &rest), p)
    };
    // As the scene was made (z up there): the ball's middle and its top.
    let file = |p: V3| [p[0], p[2], -p[1]];
    let ball = |i: usize| at(i, "top", file([0.32, -0.12, 0.11]));
    let top = |i: usize| at(i, "top", file([0.32, -0.12, 0.22]));
    // On the ground all the way, rolling: its top goes round, not along with it.
    for i in 0..300 {
        assert!((ball(i)[1] - 0.11).abs() < 0.005, "{i} {:?}", ball(i));
    }
    let (a, b) = (ball(60), top(60));
    assert!(a[0] > 1.0 && a[0] < 2.8, "{a:?}");
    assert!(len(sub(sub(b, a), [0.0, 0.11, 0.0])) > 0.02, "{a:?} {b:?}");
    // It stops at the other's right foot just as the foot comes onto it; it does not go on.
    let stop = ball(100);
    assert!((stop[0] - 3.0).abs() < 0.08, "{stop:?}");
    assert!(len(sub(ball(130), stop)) < 1e-6);
    let sole = at(100, "sag_baldir2", file([3.2, -0.12, 0.0]));
    assert!(
        len([sole[0] - stop[0], 0.0, sole[2] - stop[2]]) < 0.12,
        "{sole:?}"
    );
    assert!(sole[1] > 0.2, "{sole:?}");
    // Then back to the first one's foot.
    assert!(ball(300)[0] < 0.4, "{:?}", ball(300));
    let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
    let run = |words: &str| {
        animate(
            scene,
            &format!("{}\nklip a\n{words}", head.join("\n")),
            &Options::default(),
        )
    };
    assert_eq!(
        run("govde: tekme top govde2, 0.4..1.2").unwrap().glb,
        run("govde: kick top govde2, 0.4..1.2").unwrap().glb
    );
    let own = run("govde: tekme top govde, 0.4..1.2");
    assert!(own.is_err_and(|e| e.contains("to itself")));
    let alone = run("govde2: durdur, 0..1");
    assert!(alone.is_err_and(|e| e.contains("not written on its own")));
    let held = run("govde: tut top, 0..1.2\ngovde: tekme top govde2, 1.4..2.2");
    assert!(held.is_err_and(|e| e.contains("in someone's hands")));
    // A kick at another figure is still a blow.
    assert!(run("govde: tekme govde2, 0.4..1.2").is_ok());
}

#[test]
fn a_ball_thrown_to_another_is_caught_and_thrown_back() {
    let scene = include_bytes!("../examples/yakala.glb");
    let script = include_str!("../examples/yakala.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 372);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all.iter().find(|c| c.0 == "at_yakala").unwrap().3;
    let at = |m: &[M4], part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&m[k(part)], &rest), p)
    };
    // As the scene was made (z up there): the ball, and the right hand of each.
    let file = |p: V3| [p[0], p[2], -p[1]];
    let ball = |i: usize| at(&frames[i], "top", file([0.35, -0.32, 0.11]));
    let hand = |i: usize, part: &str, x: f64| at(&frames[i], part, file([x, -0.28, 0.88]));
    // Up in the air between them on the way, then in the other's hand, and back again.
    let mid = ball(120);
    assert!((0.6..2.6).contains(&mid[0]) && mid[1] > 1.3, "{mid:?}");
    let caught = ball(156);
    assert!(caught[0] > 2.6, "{caught:?}");
    assert!(
        len(sub(caught, hand(156, "sag_on_kol2", 3.2))) < 0.15,
        "{caught:?}"
    );
    let back = ball(330);
    assert!(back[0] < 0.6, "{back:?}");
    assert!(
        len(sub(back, hand(330, "sag_on_kol", 0.0))) < 0.2,
        "{back:?}"
    );
    // No jump in the other's hands from the catch on.
    for i in 160..228 {
        assert!(
            len(sub(ball(i), ball(i + 1))) < 0.06,
            "{i} {:?} {:?}",
            ball(i),
            ball(i + 1)
        );
    }
    let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
    let run = |words: &str| {
        animate(
            scene,
            &format!("{}\nklip a\n{words}", head.join("\n")),
            &Options::default(),
        )
    };
    assert_eq!(
        run("govde: tut top, 0..1.2\ngovde: fırlat top govde2, 1.4..2.3")
            .unwrap()
            .glb,
        run("govde: hold top, 0..1.2\ngovde: throw top govde2, 1.4..2.3")
            .unwrap()
            .glb
    );
    let own = run("govde: tut top, 0..1.2\ngovde: fırlat top govde, 1.4..2.3");
    assert!(own.is_err_and(|e| e.contains("to itself")));
    let alone = run("govde2: yakala top, 0..1");
    assert!(alone.is_err_and(|e| e.contains("not written on its own")));
    let far = run(
        "govde2: yürü (14,0,0), 0..1.2\ngovde: tut top, 0..1.2\ngovde: fırlat top govde2, 1.4..2.3",
    )
    .unwrap();
    assert!(
        far.report
            .warnings
            .iter()
            .any(|w| w.contains("too far to throw")),
        "{:?}",
        far.report.warnings
    );
}

#[test]
fn one_hands_a_thing_over_and_the_other_takes_it_out_of_its_hands() {
    let scene = include_bytes!("../examples/ver.glb");
    let script = include_str!("../examples/ver.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 300);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all.iter().find(|c| c.0 == "kutu_ver").unwrap().3;
    let at = |m: &[M4], part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&m[k(part)], &rest), p)
    };
    // Its middle and where each figure's hands are, as the scene was made (z up there).
    let file = |p: V3| [p[0], p[2], -p[1]];
    let box_at = |m: &[M4]| at(m, "kutu", file([-0.45, 0.0, 0.13]));
    let hand = |m: &[M4], part: &str, x: f64, y: f64| at(m, part, file([x, y, 0.88]));
    // Half way between the two as it changes hands, all four hands on it.
    let over = &frames[144];
    let b = box_at(over);
    assert!((b[0] - 0.45).abs() < 0.05 && b[1] > 1.0, "{b:?}");
    for (part, x, y) in [
        ("sag_on_kol", 0.0, -0.28),
        ("sol_on_kol", 0.0, 0.28),
        ("sag_on_kol2", 0.9, -0.28),
        ("sol_on_kol2", 0.9, 0.28),
    ] {
        let h = hand(over, part, x, y);
        let gap = len([h[0] - b[0], h[1] - b[1], 0.0]);
        assert!(gap < 0.15, "{part} {h:?} {b:?}");
    }
    // Then it goes with the other one, the giver's hands down again; no jump on the way.
    let later = &frames[200];
    let r = hand(later, "sag_on_kol2", 0.9, -0.28);
    assert!(len(sub(r, box_at(later))) < 0.25, "{r:?}");
    let g = hand(later, "sag_on_kol", 0.0, -0.28);
    assert!(g[1] < 0.95, "{g:?}");
    for w in frames[96..216].windows(2) {
        let step = len(sub(box_at(&w[0]), box_at(&w[1])));
        assert!(step < 0.05, "{step} {:?}", box_at(&w[1]));
    }
    // In English too; and none to take it, itself to take it, or too far apart: it says so.
    let head: Vec<&str> = script.lines().filter(|l| l.starts_with("figür")).collect();
    let run = |words: &str| {
        animate(
            scene,
            &format!("{}\nklip a\n{words}", head.join("\n")),
            &Options::default(),
        )
    };
    assert_eq!(
        run("govde: tut kutu, 0..1.4\ngovde: ver kutu govde2, 1.6..3.2")
            .unwrap()
            .glb,
        run("govde: hold kutu, 0..1.4\ngovde: give kutu govde2, 1.6..3.2")
            .unwrap()
            .glb
    );
    assert!(run("govde: tut kutu, 0..1.4\ngovde: ver kutu, 1.6..3.2").is_err());
    let own = run("govde: tut kutu, 0..1.4\ngovde: ver kutu govde, 1.6..3.2");
    assert!(own.is_err_and(|e| e.contains("to itself")));
    let far = run(
        "govde2: yürü (2,0,0), 0..1.4\ngovde: tut kutu, 0..1.4\ngovde: ver kutu govde2, 1.6..3.2",
    )
    .unwrap();
    assert!(
        far.report.warnings.iter().any(|w| w.contains("too far")),
        "{:?}",
        far.report.warnings
    );
}

#[test]
fn a_barrow_turned_round_is_pushed_round_a_tight_bend() {
    let scene = include_bytes!("../examples/elarabasi.glb");
    let script = include_str!("../examples/elarabasi.kimilti");
    let script = script.split("--- hareket ---").nth(1).unwrap();
    let all = clips(scene, script, 247);
    let k = |p: &str| all[0].2.iter().position(|x| x == p).unwrap();
    let frames = &all.iter().find(|c| c.0 == "geri_don").unwrap().3;
    let at = |i: usize, part: &str, p: V3| {
        let rest = m_inverse(&frames[0][k(part)]).unwrap();
        m_point(&m_mul(&frames[i][k(part)], &rest), p)
    };
    let n = frames.len() - 1;
    let i = |t: f64| (t / 8.2 * n as f64).round() as usize;
    for f in i(1.6)..i(6.6) {
        let axle = at(f, "teker", [2.45, 0.18, 0.0]);
        assert!((axle[1] - 0.18).abs() < 0.015, "{f} {axle:?}");
        let gap = len(sub(
            at(f, "elarabasi", [1.05, 0.36, 0.24]),
            at(f, "sag_on_kol", [1.0, 0.88, 0.28]),
        ));
        assert!(gap < 0.06, "{f} {gap}");
        // Never a jump of the barrow from one moment to the next.
        let turn = |m: &M4| norm(m_dir(m, [1.0, 0.0, 0.0]));
        let (a, b) = (
            turn(&frames[f][k("elarabasi")]),
            turn(&frames[f + 1][k("elarabasi")]),
        );
        assert!(dot(a, b) > 0.99, "{f} {a:?} {b:?}");
    }
    // Round the bend it faces back the way it came, and goes on that way; the bend is to the
    // left (+y in the scene, -z here).
    let hips = |f: usize| at(f, "govde", [1.0, 1.2, 0.0]);
    let front = |f: usize| sub(at(f, "teker", [2.45, 0.18, 0.0]), hips(f));
    assert!(
        front(i(3.2))[0] > 0.8 && front(i(5.2))[0] < -0.8,
        "{:?} {:?}",
        front(i(3.2)),
        front(i(5.2))
    );
    assert!(sub(hips(i(6.8)), hips(i(5.2)))[0] < -1.0);
    assert!(hips(i(5.2))[2] < -0.8, "{:?}", hips(i(5.2)));
}
