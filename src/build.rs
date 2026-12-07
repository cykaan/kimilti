// SPDX-License-Identifier: AGPL-3.0-or-later
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `kimilti build`: model with Forma-TR and animate with kımıltı in one step. Forma runs as a separate
//! program (`forma eval`); kımıltı only reads the `.glb` it writes, so the two stay independent.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Split a combined file at its `--- hareket ---` / `--- motion ---` line into (model, motion).
pub fn split_combined(src: &str) -> Option<(String, String)> {
    let mut model = String::new();
    let mut lines = src.lines();
    for line in lines.by_ref() {
        let t = crate::lang::fold(line.trim());
        let core = t.trim_matches('-').trim();
        if t.starts_with("---") && matches!(core, "hareket" | "motion" | "kimilti" | "kipir") {
            let motion: Vec<&str> = lines.collect();
            return Some((model, motion.join("\n")));
        }
        model.push_str(line);
        model.push('\n');
    }
    None
}

/// Where the `forma` program is: `--forma`, then `FORMA` in the environment, then `PATH`.
pub fn find_forma(explicit: Option<&str>) -> Result<PathBuf, String> {
    if let Some(p) = explicit
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("FORMA").map(PathBuf::from))
    {
        return if p.is_file() {
            Ok(p)
        } else {
            Err(format!("forma program not found at {}", p.display()))
        };
    }
    let exe = if cfg!(windows) { "forma.exe" } else { "forma" };
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .map(|d| d.join(exe))
        .find(|p| p.is_file())
        .ok_or_else(|| {
            "forma (Forma-TR) is not installed or not on PATH; pass --forma <path> or set FORMA"
                .into()
        })
}

/// Run `forma eval --scene` on `model` and return the `.glb` bytes. `dir` is where relative
/// paths in the model (textures, loads) are resolved.
pub fn run_forma(forma: &Path, model: &str, dir: &Path) -> Result<Vec<u8>, String> {
    let tmp = std::env::temp_dir().join(format!("kimilti-{}-{}.glb", std::process::id(), nanos()));
    let mut child = Command::new(forma)
        .args(["eval", "--scene", "--json", "-o"])
        .arg(&tmp)
        .arg("-")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start forma: {e}"))?;
    {
        use std::io::Write;
        let mut stdin = child.stdin.take().ok_or("cannot write to forma")?;
        stdin
            .write_all(model.as_bytes())
            .map_err(|e| format!("cannot send the model to forma: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("forma did not finish: {e}"))?;
    let bytes = std::fs::read(&tmp);
    let _ = std::fs::remove_file(&tmp);
    if !out.status.success() {
        let text = String::from_utf8_lossy(&out.stdout);
        let why = serde_json::from_str::<serde_json::Value>(text.trim())
            .ok()
            .and_then(|v| v["error"].as_str().map(String::from))
            .unwrap_or_else(|| {
                format!(
                    "{}{}",
                    text.trim(),
                    String::from_utf8_lossy(&out.stderr).trim()
                )
            });
        return Err(format!("model (forma): {why}"));
    }
    bytes.map_err(|e| format!("forma wrote no .glb: {e}"))
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}
