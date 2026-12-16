// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
use kimilti::beat::{analyze, read_wav};

/// A 16-bit mono WAV.
fn wav(rate: u32, x: &[f32]) -> Vec<u8> {
    let mut b = Vec::new();
    let data = (x.len() * 2) as u32;
    b.extend(b"RIFF");
    b.extend((36 + data).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(rate.to_le_bytes());
    b.extend((rate * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(data.to_le_bytes());
    for v in x {
        b.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    b
}

/// A little song: kick drum on every beat, softer hi-hats between, over a held chord and hiss.
fn song(bpm: f64, first: f64, seconds: f64, hats: bool) -> Vec<u8> {
    let rate = 22050;
    let n = (seconds * rate as f64) as usize;
    let mut seed = 12345u32;
    let mut noise = || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 9) as f32 / 4_194_304.0 - 1.0
    };
    let spb = 60.0 / bpm;
    let mut x = vec![0.0f32; n];
    for (i, v) in x.iter_mut().enumerate() {
        let t = i as f64 / rate as f64;
        let chord: f64 = [220.0, 277.2, 329.6]
            .iter()
            .map(|f| (std::f64::consts::TAU * f * t).sin())
            .sum();
        *v = 0.08 * chord as f32 + 0.01 * noise();
        if t >= first {
            let beat = (t - first) / spb;
            let since = (beat - beat.floor()) * spb;
            *v +=
                0.6 * ((-since * 30.0).exp() * (std::f64::consts::TAU * 60.0 * since).sin()) as f32;
            if hats {
                let half = ((beat + 0.5) - (beat + 0.5).floor()) * spb;
                *v += 0.15 * (-half * 80.0).exp() as f32 * noise();
            }
        }
    }
    wav(rate, &x)
}

#[test]
fn finds_tempo_and_first_beat() {
    for (bpm, first, hats) in [
        (90.0, 0.2, false),
        (100.0, 0.45, true),
        (128.0, 0.3, true),
        (140.0, 0.1, false),
        (120.0, 0.0, true),
    ] {
        let s = analyze(&read_wav(&song(bpm, first, 20.0, hats)).unwrap()).unwrap();
        assert!((s.tempo.bpm - bpm).abs() < 0.5, "{bpm}: got {:?}", s.tempo);
        assert!(
            (s.tempo.first - first).abs() < 0.02,
            "{bpm} first {first}: got {:?}",
            s.tempo
        );
        assert!((s.length - 20.0).abs() < 0.01);
    }
}

#[test]
fn wav_errors() {
    assert!(read_wav(b"ID3 not a wav")
        .unwrap_err()
        .contains("not a WAV"));
    let mut b = song(120.0, 0.0, 1.0, false);
    b[34] = 12; // 12-bit samples
    assert!(read_wav(&b).unwrap_err().contains("not supported"));
    let quiet = wav(22050, &vec![0.0; 22050 * 4]);
    assert!(analyze(&read_wav(&quiet).unwrap())
        .unwrap_err()
        .contains("too short or too quiet"));
    // Cut short mid-file: still reads what is there.
    let b = song(120.0, 0.0, 3.0, false);
    assert!(read_wav(&b[..b.len() / 2]).is_ok());
}

#[test]
#[ignore]
fn sweep() {
    let mut bad = 0;
    for i in 0..40 {
        let bpm = 70.0 + i as f64 * 2.9;
        let first = (i as f64 * 0.137) % (60.0 / bpm);
        let s = analyze(&read_wav(&song(bpm, first, 30.0, i % 2 == 0)).unwrap()).unwrap();
        let spb = 60.0 / bpm;
        let d = ((s.tempo.first - first) / spb).rem_euclid(1.0);
        let ok = (s.tempo.bpm - bpm).abs() < 0.5 && d.min(1.0 - d) * spb < 0.02;
        if !ok {
            bad += 1;
            eprintln!("{bpm:.1} {first:.3} -> {:?}", s.tempo);
        }
    }
    eprintln!("bad {bad}/40");
}

#[test]
fn hops_land_on_the_songs_beats() {
    use kimilti::glb::Glb;
    use serde_json::json;
    let mut g = Glb {
        json: json!({"asset": {"version": "2.0", "generator": "test"}}),
        bin: Vec::new(),
    };
    let tri: Vec<f32> = vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let a = g.push_floats(&tri, "VEC3", true);
    g.json["meshes"] = json!([{"primitives": [{"attributes": {"POSITION": a}}]}]);
    g.json["nodes"] = json!([{"name": "top", "mesh": 0}]);
    g.json["scenes"] = json!([{"nodes": [0]}]);
    let glb = g.to_bytes();
    let song = analyze(&read_wav(&song(128.0, 0.3, 12.0, true)).unwrap()).unwrap();
    let opts = kimilti::Options {
        frames: 0,
        song: Some(song),
        ..kimilti::Options::default()
    };
    let out = kimilti::animate(&glb, "top: zıpla 1, 0v..1v, tekrar", &opts).unwrap();
    let t = out.report.tempo.unwrap();
    assert!(
        (t.bpm - 128.0).abs() < 0.5 && (t.first - 0.3).abs() < 0.02,
        "{t:?}"
    );
    assert!(
        (out.report.duration - 12.0).abs() < 0.01,
        "lasts as long as the song"
    );
    let s = kimilti::lang::parse_with("top: zıpla 1, 0v..1v, tekrar", Some(t)).unwrap();
    let s = kimilti::lang::Script {
        duration: Some(12.0),
        ..s
    };
    let g = Glb::parse(&glb).unwrap();
    let (p, _) = kimilti::anim::plan(&g, &s, false).unwrap();
    let spb = 60.0 / t.bpm;
    for k in [0.0, 5.0, 20.0] {
        let on = p.local_at(0, t.first + k * spb).0[1];
        let mid = p.local_at(0, t.first + (k + 0.5) * spb).0[1];
        assert!(
            on.abs() < 1e-6 && (mid - 1.0).abs() < 1e-6,
            "beat {k}: {on} {mid}"
        );
    }
}

#[test]
fn reads_mp3_and_finds_its_beat() {
    // 12 s of a stereo rock beat at 96 bpm, first beat at 0.35 s, encoded at 64 kbps.
    let mp3 = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/rock_96bpm.mp3"
    ))
    .unwrap();
    let a = kimilti::beat::read_audio(&mp3).unwrap();
    assert!((a.samples.len() as f64 / a.rate as f64 - 12.0).abs() < 0.05);
    let s = analyze(&a).unwrap();
    assert!(
        (s.tempo.bpm - 96.0).abs() < 0.6 && (s.tempo.first - 0.35).abs() < 0.03,
        "{:?}",
        s.tempo
    );
    // Damaged or foreign files fail with a message, never a crash.
    assert!(kimilti::beat::read_audio(b"OggS\0\0\0")
        .unwrap_err()
        .contains("not an MP3 or WAV"));
    let mut cut = mp3.clone();
    cut.truncate(mp3.len() / 3);
    for i in (2000..cut.len()).step_by(997) {
        cut[i] ^= 0x5a;
    }
    let _ = kimilti::beat::read_audio(&cut).map(|a| analyze(&a));
    // A tempo line can double or halve the song's tempo, keeping its first beat.
    let t = Some(s.tempo);
    let d = kimilti::lang::parse_with("tempo iki-kat\ntop: zıpla, 1v..2v", t).unwrap();
    assert!((d.tempo.unwrap().bpm - 2.0 * s.tempo.bpm).abs() < 1e-9);
    let h = kimilti::lang::parse_with("tempo yarım\ntop: zıpla, 1v..2v", t).unwrap();
    assert!((h.motions[0].start - (s.tempo.first + 120.0 / s.tempo.bpm)).abs() < 1e-9);
    assert!(kimilti::lang::parse("tempo yarım\ntop: zıpla")
        .unwrap_err()
        .contains("--muzik"));
}

/// Hip-hop with triplet hi-hats: kick on 1 and 3, snare on 2 and 4, hats three to a beat.
fn triplet_song(bpm: f64, first: f64, seconds: f64) -> Vec<u8> {
    let rate = 22050;
    let n = (seconds * rate as f64) as usize;
    let mut seed = 777u32;
    let mut noise = || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 9) as f32 / 4_194_304.0 - 1.0
    };
    let spb = 60.0 / bpm;
    let mut x = vec![0.0f32; n];
    for (i, v) in x.iter_mut().enumerate() {
        let t = i as f64 / rate as f64;
        *v = 0.005 * noise();
        if t < first {
            continue;
        }
        let beat = (t - first) / spb;
        let k = beat.floor() as i64;
        let since = (beat - beat.floor()) * spb;
        if k % 2 == 0 {
            *v +=
                0.7 * ((-since * 20.0).exp() * (std::f64::consts::TAU * 55.0 * since).sin()) as f32;
        } else {
            *v += 0.4 * (-since * 25.0).exp() as f32 * noise();
        }
        let third = ((beat * 3.0) - (beat * 3.0).floor()) * spb / 3.0;
        *v += 0.12 * (-third * 90.0).exp() as f32 * noise();
    }
    wav(rate, &x)
}

#[test]
fn triplet_hats_keep_the_kick_tempo() {
    // Hats three to a beat could pass for straight eighths at 1.5x the tempo; the kick and
    // snare say otherwise.
    for (bpm, first) in [(100.0, 0.3), (90.0, 0.1), (110.0, 0.45)] {
        let s = analyze(&read_wav(&triplet_song(bpm, first, 20.0)).unwrap()).unwrap();
        let spb = 60.0 / bpm;
        let d = ((s.tempo.first - first) / spb).rem_euclid(1.0);
        assert!(
            (s.tempo.bpm - bpm).abs() < 0.6 && d.min(1.0 - d) * spb < 0.03,
            "{bpm}: {:?}",
            s.tempo
        );
    }
}

#[test]
fn finds_drum_hits_on_time() {
    // triplet_song: bass drum on beats 1 and 3, snare on 2 and 4 (its body reaches the bass
    // range too), soft triplet hi-hats between.
    let s = analyze(&read_wav(&triplet_song(120.0, 0.25, 12.0)).unwrap()).unwrap();
    let beats: Vec<f64> = (0..22).map(|k| 0.25 + k as f64 * 0.5).collect();
    let found = |b: f64| s.hits.iter().any(|h| (h.0 - b).abs() < 0.025);
    assert!(
        beats.iter().step_by(2).all(|&b| found(b)),
        "every bass drum found within 25 ms: {:?}",
        s.hits
    );
    assert!(
        beats.iter().filter(|&&b| found(b)).count() >= 18,
        "most snares too: {:?}",
        s.hits
    );
    // The soft triplet hi-hats between are not hits.
    let extra = s
        .hits
        .iter()
        .filter(|h| beats.iter().all(|b| (h.0 - b).abs() > 0.05))
        .count();
    assert!(extra <= 3, "{} extra hits: {:?}", extra, s.hits); // a loud hi-hat now and then
    assert!(s.hits.iter().all(|h| h.1 > 0.0 && h.1 <= 1.0));
}

/// Kick and snare with parts of different loudness: (beats, gain), beats not always whole bars.
fn parts_song(bpm: f64, first: f64, parts: &[(usize, f64)]) -> Vec<u8> {
    let rate = 22050;
    let spb = 60.0 / bpm;
    let total: usize = parts.iter().map(|p| p.0).sum();
    let n = ((first + total as f64 * spb) * rate as f64) as usize;
    let mut seed = 99u32;
    let mut x = vec![0.0f32; n];
    for (i, v) in x.iter_mut().enumerate() {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let noise = (seed >> 9) as f64 / 4_194_304.0 - 1.0;
        let t = i as f64 / rate as f64 - first;
        if t < 0.0 {
            continue;
        }
        let (k, since) = ((t / spb) as usize, t % spb);
        let mut left = k;
        let gain = parts
            .iter()
            .find(|p| {
                let hit = left < p.0;
                left = left.saturating_sub(p.0);
                hit
            })
            .map_or(0.0, |p| p.1);
        let hit = if k % 2 == 0 {
            (-since * 25.0).exp() * (std::f64::consts::TAU * 60.0 * since).sin()
        } else {
            0.5 * (-since * 20.0).exp() * noise
        };
        let chord = (std::f64::consts::TAU * 220.0 * t).sin() * 0.15;
        *v = (gain * (0.7 * hit + chord)) as f32;
    }
    wav(rate, &x)
}

#[test]
fn finds_quiet_and_loud_parts() {
    // Gains 4 dB apart (0.5 and 0.8), as in a modestly mixed song; the last part starts off the bar.
    let b = parts_song(120.0, 0.2, &[(16, 0.5), (16, 0.8), (18, 0.5), (16, 0.8)]);
    let s = analyze(&read_wav(&b).unwrap()).unwrap();
    let got: Vec<(f64, f64)> = s.sections.iter().map(|p| (p.start, p.energy)).collect();
    assert_eq!(got.len(), 4, "{got:?}");
    for ((start, energy), (want, loud)) in
        got.iter()
            .zip([(0.0, false), (8.2, true), (16.2, false), (25.2, true)])
    {
        assert!((start - want).abs() < 0.1, "{got:?}");
        assert!(if loud { *energy > 0.9 } else { *energy < 0.1 }, "{got:?}");
    }
    assert!((s.sections.last().unwrap().end - s.length).abs() < 1e-9);
    // A song that stays the same is one part at full size.
    for flat in [song(128.0, 0.3, 30.0, true), song(90.0, 0.1, 8.0, false)] {
        let s = analyze(&read_wav(&flat).unwrap()).unwrap();
        assert!(
            s.sections.len() == 1 && s.sections[0].energy == 1.0,
            "{:?}",
            s.sections
        );
    }
}

#[test]
fn energy_makes_motions_bigger_in_loud_parts() {
    use kimilti::beat::{Section, Song, Tempo};
    use kimilti::glb::Glb;
    use serde_json::json;
    let mut g = Glb {
        json: json!({"asset": {"version": "2.0", "generator": "test"}}),
        bin: Vec::new(),
    };
    let a = g.push_floats(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0], "VEC3", true);
    g.json["meshes"] = json!([{"primitives": [{"attributes": {"POSITION": a}}]}]);
    g.json["nodes"] = json!([{"name": "top", "mesh": 0}]);
    g.json["scenes"] = json!([{"nodes": [0]}]);
    let glb = g.to_bytes();
    let part = |start, end, energy| Section { start, end, energy };
    let song = Song {
        tempo: Tempo {
            bpm: 60.0,
            first: 0.0,
        },
        length: 8.0,
        hits: vec![(1.0, 1.0), (5.0, 1.0)],
        sections: vec![part(0.0, 4.0, 0.0), part(4.0, 8.0, 1.0)],
    };
    // Highest point in each half of the baked animation.
    let peaks = |script: &str, song: Option<Song>| -> Result<(f64, f64), String> {
        let opts = kimilti::Options {
            frames: 0,
            song,
            ..kimilti::Options::default()
        };
        let out = kimilti::animate(&glb, script, &opts)?;
        assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
        let g = Glb::parse(&out.glb)?;
        let s = &g.json["animations"][0]["samplers"][0];
        let read = |i: &serde_json::Value, n: usize| -> Vec<f32> {
            let acc = &g.json["accessors"][i.as_u64().unwrap() as usize];
            let view = &g.json["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize];
            let at =
                view["byteOffset"].as_u64().unwrap_or(0) + acc["byteOffset"].as_u64().unwrap_or(0);
            (0..acc["count"].as_u64().unwrap() as usize * n)
                .map(|k| {
                    let p = at as usize + 4 * k;
                    f32::from_le_bytes(g.bin[p..p + 4].try_into().unwrap())
                })
                .collect()
        };
        let (t, p) = (read(&s["input"], 1), read(&s["output"], 3));
        let top = |from: f32, to: f32| {
            t.iter()
                .zip(p.chunks(3))
                .filter(|(t, _)| **t >= from && **t <= to)
                .map(|(_, p)| p[1].abs() as f64)
                .fold(0.0, f64::max)
        };
        Ok((top(0.0, 4.0), top(4.0, 8.0)))
    };
    for script in [
        "top: zıpla 1, 0v..1v, tekrar, coşku",
        "top: jump 1, 0v..1v, repeat, energy",
        "top: git (0,1,0), 0v..1v, git-gel, tekrar, coşku",
        "top: zıpla 1, davula, coşku",
    ] {
        let (quiet, loud) = peaks(script, Some(song.clone())).unwrap();
        assert!(
            (quiet - 0.35).abs() < 0.02 && (loud - 1.0).abs() < 0.02,
            "{script}: {quiet} {loud}"
        );
    }
    // A motion that starts away from the rest place keeps its start; only its way gets shorter.
    for (script, quiet, loud) in [
        (
            "top: git (0,1,0) (0,3,0), 0v..1v, git-gel, tekrar, coşku",
            1.7,
            3.0,
        ),
        (
            "top: git (0,1,0) (0,3,0), 0v..1v, git-gel, davula, coşku",
            1.7,
            3.0,
        ),
    ] {
        let (q, l) = peaks(script, Some(song.clone())).unwrap();
        assert!(
            (q - quiet).abs() < 0.05 && (l - loud).abs() < 0.05,
            "{script}: {q} {l}"
        );
    }
    let (quiet, loud) = peaks("top: titre 1, coşku", Some(song.clone())).unwrap();
    assert!(quiet < 0.5 * loud, "{quiet} {loud}");
    let e = peaks("top: zıpla 1, coşku", None).unwrap_err();
    assert!(e.contains("--muzik"), "{e}");
    for bad in [
        "top: döndür y 360, 0v..1v, tekrar, coşku",
        "top: yürü (1,0,0), coşku",
    ] {
        let e = peaks(bad, Some(song.clone())).unwrap_err();
        assert!(e.contains("come back"), "{bad}: {e}");
    }
}
