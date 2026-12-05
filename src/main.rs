use std::io::Read;
use std::process::ExitCode;

const HELP: &str = "\
kipir — add motion to .glb scenes from a short script (companion to Forma-TR)

USAGE:
  kipir anim <scene.glb> <script.kpr|-> -o <out.glb> [-p preview.png] [--frames 8] [--cell 256]
             [--gif preview.gif] [--gif-fps 15] [--gif-size 320] [--camera <node>] [--clip <name>]
             [--zup|--yup] [--name kipir] [--json]
  kipir nodes <scene.glb> [--json]     list the node names a script can move
  kipir spec                           print the script language
  kipir --version

Exit codes: 0 ok, 1 script/file error, 2 bad command line.";

fn main() -> ExitCode {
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
        std::io::stdin().read_to_end(&mut b).map_err(|e| format!("cannot read stdin: {e}"))?;
        Ok(b)
    } else {
        std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))
    }
}

fn run(args: &[String]) -> Result<(), Fail> {
    let json = args.iter().any(|a| a == "--json");
    let usage = |m: String| (2u8, m, json);
    let fail = |m: String| (1u8, m, json);
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            Ok(())
        }
        Some("-V" | "--version" | "version") => {
            println!("kipir {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("spec") => {
            println!("{}", kipir::SPEC);
            Ok(())
        }
        Some("nodes") => {
            let path = args.iter().skip(1).find(|a| !a.starts_with("--")).ok_or_else(|| usage("nodes needs a .glb file".into()))?;
            let names = kipir::node_names(&read_input(path).map_err(fail)?).map_err(fail)?;
            if json {
                println!("{}", serde_json::json!({"ok": true, "nodes": names}));
            } else {
                println!("{}", names.join("\n"));
            }
            Ok(())
        }
        Some("anim") => {
            let mut opts = kipir::Options::default();
            let (mut out, mut preview, mut gif_path) = (None, None, None);
            let (mut gif_fps, mut gif_size) = (15.0, 320usize);
            let mut pos = Vec::new();
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let mut val = |f: &str| it.next().cloned().ok_or_else(|| usage(format!("{f} needs a value")));
                match a.as_str() {
                    "-o" | "--out" => out = Some(val(a)?),
                    "-p" | "--preview" => preview = Some(val(a)?),
                    "--frames" => opts.frames = val(a)?.parse().map_err(|_| usage("--frames needs a whole number".into()))?,
                    "--cell" => opts.cell = val(a)?.parse().map_err(|_| usage("--cell needs a whole number".into()))?,
                    "--name" => opts.name = val(a)?,
                    "-g" | "--gif" => gif_path = Some(val(a)?),
                    "-c" | "--camera" | "--kamera" => opts.camera = Some(val(a)?),
                    "--clip" | "--klip" => opts.clip = Some(val(a)?),
                    "--gif-fps" => gif_fps = val(a)?.parse().map_err(|_| usage("--gif-fps needs a number".into()))?,
                    "--gif-size" => gif_size = val(a)?.parse().map_err(|_| usage("--gif-size needs a whole number".into()))?,
                    "--zup" => opts.zup = Some(true),
                    "--yup" => opts.zup = Some(false),
                    "--json" => {}
                    s if s.starts_with('-') && s != "-" => return Err(usage(format!("unknown option '{s}'"))),
                    s => pos.push(s.to_string()),
                }
            }
            let [scene, script] = pos.as_slice() else {
                return Err(usage("anim needs <scene.glb> <script> (use - to read the script from stdin)".into()));
            };
            let out = out.ok_or_else(|| usage("anim needs -o <out.glb>".into()))?;
            if preview.is_none() {
                opts.frames = 0;
            }
            if gif_path.is_some() {
                opts.gif = Some((gif_fps, gif_size));
            }
            let t0 = std::time::Instant::now();
            let glb = read_input(scene).map_err(fail)?;
            let src = String::from_utf8(read_input(script).map_err(fail)?).map_err(|_| fail("script is not UTF-8 text".into()))?;
            let res = kipir::animate(&glb, &src, &opts).map_err(fail)?;
            std::fs::write(&out, &res.glb).map_err(|e| fail(format!("cannot write {out}: {e}")))?;
            for (path, bytes) in [(&preview, &res.preview), (&gif_path, &res.gif)] {
                if let (Some(p), Some(b)) = (path, bytes) {
                    if let Err(e) = std::fs::write(p, b) {
                        return Err(fail(format!("cannot write {p}: {e}")));
                    }
                }
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            let r = &res.report;
            if json {
                let nodes: Vec<_> = r.nodes.iter().map(|(n, m, p)| serde_json::json!({"node": n, "motions": m, "plays": p})).collect();
                println!(
                    "{}",
                    serde_json::json!({"ok": true, "ms": ms, "duration": r.duration, "fps": r.fps, "keyframes": r.keys,
                        "nodes": nodes, "warnings": r.warnings, "out": out, "preview": preview, "gif": gif_path,
                        "clips": r.clips.iter().map(|(n, d, k)| serde_json::json!({"name": n, "duration": d, "keyframes": k})).collect::<Vec<_>>()})
                );
            } else {
                println!(
                    "OK [{ms:.1} ms] duration={}s fps={} nodes={} keyframes={}",
                    r.duration,
                    r.fps,
                    r.nodes.len(),
                    r.keys
                );
                if r.clips.len() > 1 {
                    let list: Vec<String> = r.clips.iter().map(|(n, d, _)| format!("{n} ({d}s)")).collect();
                    println!("clips: {}", list.join(", "));
                }
                for (n, m, p) in &r.nodes {
                    println!("- {n}: {m} motion(s), {p} play(s)");
                }
                for w in &r.warnings {
                    println!("WARN: {w}");
                }
            }
            Ok(())
        }
        Some(other) => Err(usage(format!("unknown command '{other}' (try --help)"))),
    }
}
