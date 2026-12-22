// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
use std::io::Read;
use std::process::ExitCode;

const HELP: &str = "\
kımıltı (kimilti) — add motion to .glb scenes from a short script (companion to Sculta-TR)

USAGE:
  kimilti demo [folder]                  start here: a model, a script and what comes out of them
  kimilti anim <scene.glb> <script.kpr|-> -o <out.glb> [-p preview.png] [--frames 8] [--cell 256]
             [--gif preview.gif] [--gif-fps 15] [--gif-size 320] [--camera <node>] [--clip <name>] [--muzik song.mp3|wav]
             [--zup|--yup] [--name kimilti] [--html page.html] [--godot] [--json] [--quiet]
  kimilti build <model.sculta|.forma> <motion.kpr> -o <out.glb> [same options as anim] [--sculta <path>]
  kimilti build <model+motion.kimilti> -o <out.glb> ...   one file: Sculta model, then a line
                                       '--- hareket ---', then the motion script
  kimilti convert <model.fbx> -o <out.glb> [--json] [--quiet]
                                       the model as a .glb, with its own clips and nothing added
  kimilti nodes <scene.glb> [--json]     list the node names a script can move
  kimilti tempo <song.mp3|wav> [--json]  find a song's tempo, first beat and quiet/loud parts
  kimilti spec [--en]                    print the script language (--en: the English words only)
  kimilti --version

--html also writes the result as one web page: any browser opens it, without a
network. Turn it with a finger or the mouse, pick a clip, and hear the song given with --muzik.
--godot also writes <out.glb>.import, so that Godot takes the clips in at 120 moments a second and
does not thin their keys (else a curved path or a kicked ball is up to 20 cm off); one that is
there is left alone.
--quiet (-q) prints only warnings and errors. After a successful output a one-line credit note
is shown once per terminal session; --quiet, --json or KIMILTI_NO_CREDIT=1 turn it off.
Output files carry a small 'made with kımıltı' signature in their metadata (not in the picture).

Exit codes: 0 ok, 1 script/file error, 2 bad command line.";

/// Writes `out.import` for Godot; says so when one is there already.
fn godot_import(out: &str) -> Result<Option<String>, String> {
    let path = format!("{out}.import");
    if std::path::Path::new(&path).exists() {
        let had = std::fs::read_to_string(&path).unwrap_or_default();
        let even = had.contains("\"optimizer/enabled\": false");
        if even && had.contains("animation/fps=120") {
            return Ok(None);
        }
        return Ok(Some(format!(
            "{path} is there already and was left as it is; in Godot's import settings set Animation FPS to 120 and turn off Optimizer for the AnimationPlayer, or fast moves are cut short and a curved path bends"
        )));
    }
    std::fs::write(&path, kimilti::GODOT_IMPORT)
        .map_err(|e| format!("cannot write {path}: {e}"))?;
    Ok(None)
}

/// Writes the demo into `dir`. What is there already may have been worked on, so it is not touched.
fn demo(dir: &str) -> Result<[&'static str; 5], String> {
    let files = [
        "hero.glb",
        "hero.kpr",
        "hero_moving.glb",
        "hero.gif",
        "hero.html",
    ];
    let dir = std::path::Path::new(dir);
    if let Some(f) = files.iter().map(|f| dir.join(f)).find(|p| p.exists()) {
        return Err(format!(
            "{} is there already; name another folder: kimilti demo other-folder",
            f.display()
        ));
    }
    let (model, script) = kimilti::DEMO;
    let options = kimilti::Options {
        frames: 0,
        gif: Some((15.0, 320)),
        ..Default::default()
    };
    let made = kimilti::animate(model, script, &options)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    let gif = made.gif.unwrap_or_default();
    let page = kimilti::page::page(&made.glb, None, "kımıltı demo");
    let contents = [model, script.as_bytes(), &made.glb, &gif, page.as_bytes()];
    for (file, bytes) in files.iter().zip(contents) {
        let path = dir.join(file);
        std::fs::write(&path, bytes)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    Ok(files)
}

pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, msg, json)) => {
            if json {
                println!("{}", serde_json::json!({"ok": false, "error": msg}));
            } else {
                eprintln!("ERR: {msg}");
            }
            ExitCode::from(code)
        }
    }
}

type Fail = (u8, String, bool);

fn read_input(path: &str) -> Result<Vec<u8>, String> {
    if path == "-" {
        let mut b = Vec::new();
        std::io::stdin()
            .read_to_end(&mut b)
            .map_err(|e| format!("cannot read stdin: {e}"))?;
        Ok(b)
    } else {
        std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))
    }
}

/// A picture that a model in `scene` names, from where such pictures are kept.
fn picture(scene: &std::path::Path, name: &str) -> Option<Vec<u8>> {
    let dir = scene.parent()?;
    let file = kimilti::fbx::file_name(name);
    let own = scene.with_extension("fbm").join(file);
    let usual = ["", "textures", "Textures"].map(|d| dir.join(d).join(file));
    // The path is the file's word, not the user's: only what is below the model is looked at.
    let told = name.replace('\\', "/");
    let below = |c| matches!(c, std::path::Component::Normal(_));
    let safe = std::path::Path::new(&told).components().all(below);
    let told = safe.then(|| dir.join(&told));
    let mut all = told.into_iter().chain([own]).chain(usual);
    all.find(|p| p.is_file())
        .and_then(|p| std::fs::read(p).ok())
}

/// The pictures that the model at `scene` wears from outside its file, as many as can be found.
fn pictures(scene: &str, model: &[u8]) -> Vec<(String, Vec<u8>)> {
    let all = kimilti::fbx::pictures(model).into_iter();
    all.filter_map(|name| picture(scene.as_ref(), &name).map(|bytes| (name, bytes)))
        .collect()
}

fn run(args: &[String]) -> Result<(), Fail> {
    let json = args.iter().any(|a| a == "--json");
    let quiet = args.iter().any(|a| a == "--quiet" || a == "-q");
    let usage = |m: String| (2u8, m, json);
    let fail = |m: String| (1u8, m, json);
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            Ok(())
        }
        Some("-V" | "--version" | "version") => {
            println!("kimilti {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("tempo") => {
            let path = args
                .iter()
                .skip(1)
                .find(|a| !a.starts_with("--"))
                .ok_or_else(|| usage("tempo needs a song (.mp3 or .wav)".into()))?;
            let audio = kimilti::beat::read_audio(&read_input(path).map_err(fail)?)
                .map_err(|e| fail(format!("{path}: {e}")))?;
            let s = kimilti::beat::analyze(&audio).map_err(|e| fail(format!("{path}: {e}")))?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok": true, "bpm": s.tempo.bpm, "first_beat": s.tempo.first, "length": s.length,
                        "sections": s.sections.iter().map(|p| serde_json::json!({"start": p.start, "end": p.end, "energy": p.energy})).collect::<Vec<_>>()})
                );
            } else {
                println!(
                    "tempo={:.1} bpm, first beat at {:.2}s, length {:.1}s",
                    s.tempo.bpm, s.tempo.first, s.length
                );
                if s.sections.len() > 1 {
                    for p in &s.sections {
                        let what = match p.energy {
                            e if e >= 0.67 => "loud",
                            e if e <= 0.33 => "quiet",
                            _ => "medium",
                        };
                        println!(
                            "  {:>6.1}s .. {:>6.1}s  {what} ({:.0}%)",
                            p.start,
                            p.end,
                            100.0 * p.energy
                        );
                    }
                }
            }
            Ok(())
        }
        Some("demo") => {
            if let Some(o) = args[1..]
                .iter()
                .find(|a| a.starts_with('-') && !["--json", "--quiet", "-q"].contains(&a.as_str()))
            {
                return Err(usage(format!("unknown option '{o}'")));
            }
            let mut folders = args[1..].iter().filter(|a| !a.starts_with('-'));
            let dir = folders.next().map_or("kimilti-demo", String::as_str);
            if let Some(more) = folders.next() {
                return Err(usage(format!("demo takes one folder, not also '{more}'")));
            }
            let files = demo(dir).map_err(fail)?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok": true, "folder": dir, "files": files})
                );
            } else if !quiet {
                println!(
                    "OK {dir}
  hero.glb         the model, standing still
  hero.kpr         the script: open it in any text editor
  hero_moving.glb  the model with the script's three clips: pass, run, fight
  hero.html        open this one: all the clips in 3D, in your browser
  hero.gif         a look at the first clip

Change a line in hero.kpr, then:
  cd {dir}
  kimilti anim hero.glb hero.kpr -o hero_moving.glb --html hero.html

All the moves: kimilti spec --en   (kimilti spec: Türkçe ve İngilizce)"
                );
            }
            Ok(())
        }
        Some("spec") => {
            let english = args.iter().any(|a| a == "--en" || a == "--english");
            let text = if english {
                kimilti::SPEC_EN.trim_end()
            } else {
                kimilti::SPEC
            };
            println!("{text}");
            Ok(())
        }
        Some("nodes") => {
            let path = args
                .iter()
                .skip(1)
                .find(|a| !a.starts_with("--"))
                .ok_or_else(|| usage("nodes needs a .glb file".into()))?;
            let bytes = read_input(path).map_err(fail)?;
            let names = kimilti::node_names(&bytes).map_err(fail)?;
            let skeleton = kimilti::skeleton(&bytes);
            let clips = kimilti::clips(&bytes);
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok": true, "nodes": names, "skeleton": skeleton,
                        "clips": clips.iter().map(|(n, d)| serde_json::json!({"name": n, "duration": d})).collect::<Vec<_>>()})
                );
            } else {
                println!("{}", names.join("\n"));
                if let Some(s) = skeleton {
                    eprintln!("# {s}");
                }
                for (n, d) in &clips {
                    eprintln!("# a clip of {d:.1} s: \"{n}\"");
                }
            }
            Ok(())
        }
        Some("convert") => {
            let (mut from, mut out) = (None, None);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "-o" | "--out" => {
                        let path = it.next();
                        out = Some(path.ok_or_else(|| usage(format!("{a} needs a value")))?);
                    }
                    "--json" | "--quiet" | "-q" => {}
                    s if s.starts_with('-') && s != "-" => {
                        return Err(usage(format!("unknown option '{s}'")))
                    }
                    _ if from.is_none() => from = Some(a),
                    s => return Err(usage(format!("convert takes one model, not also '{s}'"))),
                }
            }
            let from = from.ok_or_else(|| usage("convert needs a model (.fbx or .glb)".into()))?;
            let out = out.ok_or_else(|| usage("convert needs -o <out.glb>".into()))?;
            let model = read_input(from).map_err(fail)?;
            let (glb, warnings) =
                kimilti::convert(&model, &pictures(from, &model)).map_err(fail)?;
            std::fs::write(out, &glb).map_err(|e| fail(format!("cannot write {out}: {e}")))?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok": true, "out": out, "bytes": glb.len(), "warnings": warnings})
                );
            } else {
                if !quiet {
                    println!("OK {out} ({} KB)", glb.len().div_ceil(1024));
                }
                for w in &warnings {
                    eprintln!("WARN: {w}");
                }
            }
            Ok(())
        }
        Some(cmd @ ("anim" | "build")) => {
            let build = cmd == "build";
            let mut forma_path: Option<String> = None;
            let mut godot = false;
            let (mut html, mut song): (Option<String>, Option<Vec<u8>>) = (None, None);
            let mut opts = kimilti::Options::default();
            let (mut out, mut preview, mut gif_path) = (None, None, None);
            let (mut gif_fps, mut gif_size) = (15.0, 320usize);
            let mut pos = Vec::new();
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let mut val = |f: &str| {
                    it.next()
                        .cloned()
                        .ok_or_else(|| usage(format!("{f} needs a value")))
                };
                match a.as_str() {
                    "-o" | "--out" => out = Some(val(a)?),
                    "-p" | "--preview" => preview = Some(val(a)?),
                    "--frames" => {
                        opts.frames = val(a)?
                            .parse()
                            .map_err(|_| usage("--frames needs a whole number".into()))?
                    }
                    "--cell" => {
                        opts.cell = val(a)?
                            .parse()
                            .map_err(|_| usage("--cell needs a whole number".into()))?
                    }
                    "--name" => opts.name = val(a)?,
                    "-g" | "--gif" => gif_path = Some(val(a)?),
                    "-c" | "--camera" | "--kamera" => opts.camera = Some(val(a)?),
                    "--clip" | "--klip" => opts.clip = Some(val(a)?),
                    "--sculta" | "--forma" if build => forma_path = Some(val(a)?),
                    "--gif-fps" => {
                        gif_fps = val(a)?
                            .parse()
                            .map_err(|_| usage("--gif-fps needs a number".into()))?
                    }
                    "--gif-size" => {
                        gif_size = val(a)?
                            .parse()
                            .map_err(|_| usage("--gif-size needs a whole number".into()))?
                    }
                    "-m" | "--muzik" | "--müzik" | "--music" => {
                        let path = val(a)?;
                        let bytes = read_input(&path).map_err(fail)?;
                        let audio = kimilti::beat::read_audio(&bytes)
                            .map_err(|e| fail(format!("{path}: {e}")))?;
                        song = Some(bytes);
                        opts.song = Some(
                            kimilti::beat::analyze(&audio)
                                .map_err(|e| fail(format!("{path}: {e}")))?,
                        );
                    }
                    "--html" => html = Some(val(a)?),
                    "--godot" => godot = true,
                    "--zup" => opts.zup = Some(true),
                    "--yup" => opts.zup = Some(false),
                    "--json" | "--quiet" | "-q" => {}
                    s if s.starts_with('-') && s != "-" => {
                        return Err(usage(format!("unknown option '{s}'")))
                    }
                    s => pos.push(s.to_string()),
                }
            }
            // Where the script is: files it names are beside it.
            let home = pos.last().map(std::path::PathBuf::from);
            let (glb, src) = if build {
                let (model, motion, dir) = match pos.as_slice() {
                    [one] => {
                        let text = String::from_utf8(read_input(one).map_err(fail)?)
                            .map_err(|_| fail("file is not UTF-8 text".into()))?;
                        let (m, k) = kimilti::build::split_combined(&text).ok_or_else(|| {
                            fail(format!(
                                "{one}: no '--- hareket ---' line between the model and the motion"
                            ))
                        })?;
                        (
                            m,
                            k,
                            std::path::Path::new(one).parent().map(|p| p.to_path_buf()),
                        )
                    }
                    [m, k] => (
                        String::from_utf8(read_input(m).map_err(fail)?)
                            .map_err(|_| fail("model is not UTF-8 text".into()))?,
                        String::from_utf8(read_input(k).map_err(fail)?)
                            .map_err(|_| fail("motion script is not UTF-8 text".into()))?,
                        std::path::Path::new(m).parent().map(|p| p.to_path_buf()),
                    ),
                    _ => return Err(usage(
                        "build needs <model.sculta> (or .forma) <motion.kpr>, or one combined file"
                            .into(),
                    )),
                };
                let dir = dir
                    .filter(|d| !d.as_os_str().is_empty())
                    .unwrap_or_else(|| ".".into());
                let forma = kimilti::build::find_forma(forma_path.as_deref()).map_err(fail)?;
                (
                    kimilti::build::run_forma(&forma, &model, &dir).map_err(fail)?,
                    motion,
                )
            } else {
                let [scene, script] = pos.as_slice() else {
                    return Err(usage(
                        "anim needs <scene.glb> <script> (use - to read the script from stdin)"
                            .into(),
                    ));
                };
                let glb = read_input(scene).map_err(fail)?;
                let src = String::from_utf8(read_input(script).map_err(fail)?)
                    .map_err(|_| fail("script is not UTF-8 text".into()))?;
                (glb, src)
            };
            // An .fbx may have its pictures beside it.
            if let Some(scene) = pos.first().filter(|_| !build) {
                opts.files = pictures(scene, &glb);
            }
            let out = out.ok_or_else(|| usage("anim needs -o <out.glb>".into()))?;
            if preview.is_none() {
                opts.frames = 0;
            }
            if gif_path.is_some() {
                opts.gif = Some((gif_fps, gif_size));
            }
            for name in kimilti::files(&src, opts.song.as_ref().map(|s| s.tempo)) {
                let beside = home
                    .as_deref()
                    .and_then(|h| h.parent())
                    .map(|d| d.join(&name));
                let path = beside
                    .filter(|p| p.is_file())
                    .unwrap_or_else(|| name.clone().into());
                let bytes = read_input(&path.to_string_lossy()).map_err(fail)?;
                opts.files.push((name, bytes));
            }
            let t0 = std::time::Instant::now();
            let res = kimilti::animate(&glb, &src, &opts).map_err(fail)?;
            std::fs::write(&out, &res.glb).map_err(|e| fail(format!("cannot write {out}: {e}")))?;
            let mut res = res;
            if godot {
                if let Some(w) = godot_import(&out).map_err(fail)? {
                    res.report.warnings.push(w);
                }
            }
            for (path, bytes) in [(&preview, &res.preview), (&gif_path, &res.gif)] {
                if let (Some(p), Some(b)) = (path, bytes) {
                    if let Err(e) = std::fs::write(p, b) {
                        return Err(fail(format!("cannot write {p}: {e}")));
                    }
                }
            }
            if let Some(p) = &html {
                let title = std::path::Path::new(&out).file_stem();
                let title = title.map_or("kımıltı".into(), |t| t.to_string_lossy());
                let page = kimilti::page::page(&res.glb, song.as_deref(), &title);
                std::fs::write(p, page).map_err(|e| fail(format!("cannot write {p}: {e}")))?;
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            let r = &res.report;
            if json {
                let nodes: Vec<_> = r
                    .nodes
                    .iter()
                    .map(|(n, m, p)| serde_json::json!({"node": n, "motions": m, "plays": p}))
                    .collect();
                println!(
                    "{}",
                    serde_json::json!({"ok": true, "ms": ms, "duration": r.duration, "fps": r.fps, "keyframes": r.keys,
                        "nodes": nodes, "warnings": r.warnings,
                        "tempo": r.tempo.map(|t| serde_json::json!({"bpm": t.bpm, "first_beat": t.first})), "out": out, "preview": preview, "gif": gif_path, "html": html,
                        "clips": r.clips.iter().map(|(n, d, k)| serde_json::json!({"name": n, "duration": d, "keyframes": k})).collect::<Vec<_>>()})
                );
            } else if quiet {
                for w in &r.warnings {
                    eprintln!("WARN: {w}");
                }
            } else {
                println!(
                    "OK [{ms:.1} ms] duration={}s fps={} nodes={} keyframes={}",
                    r.duration,
                    r.fps,
                    r.nodes.len(),
                    r.keys
                );
                if let Some(t) = r.tempo {
                    println!("tempo={:.1} bpm, first beat at {:.2}s", t.bpm, t.first);
                }
                if r.clips.len() > 1 {
                    let list: Vec<String> = r
                        .clips
                        .iter()
                        .map(|(n, d, _)| format!("{n} ({d}s)"))
                        .collect();
                    println!("clips: {}", list.join(", "));
                }
                for (n, m, p) in &r.nodes {
                    println!("- {n}: {m} motion(s), {p} play(s)");
                }
                for w in &r.warnings {
                    println!("WARN: {w}");
                }
            }
            if !json
                && !quiet
                && !kimilti::credit::disabled_by_env()
                && kimilti::credit::first_time_this_session()
            {
                eprintln!("{}", kimilti::credit::note(kimilti::credit::turkish()));
            }
            Ok(())
        }
        Some(other) => Err(usage(format!("unknown command '{other}' (try --help)"))),
    }
}
