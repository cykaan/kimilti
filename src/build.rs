// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! `kimilti build`: model with Sculta-TR and animate with kımıltı in one step. Sculta runs as a separate
//! program (`sculta eval`); kımıltı only reads the `.glb` it writes, so the two stay independent.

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

/// Where the Sculta-TR program is: `--sculta` (or the old `--forma`), then `SCULTA` (or the old
/// `FORMA`) in the environment, then `sculta` (or an older `forma`) on `PATH`.
pub fn find_forma(explicit: Option<&str>) -> Result<PathBuf, String> {
    if let Some(p) = explicit
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("SCULTA").map(PathBuf::from))
        .or_else(|| std::env::var_os("FORMA").map(PathBuf::from))
    {
        return if p.is_file() {
            Ok(p)
        } else {
            Err(format!("sculta program not found at {}", p.display()))
        };
    }
    let dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .collect();
    ["sculta", "forma"]
        .iter()
        .map(|n| {
            if cfg!(windows) {
                format!("{n}.exe")
            } else {
                n.to_string()
            }
        })
        .find_map(|exe| dirs.iter().map(|d| d.join(&exe)).find(|p| p.is_file()))
        .ok_or_else(|| {
            "sculta (Sculta-TR) is not installed or not on PATH; pass --sculta <path> or set SCULTA"
                .into()
        })
}

/// Run `sculta eval --scene` on `model` and return the `.glb` bytes. `dir` is where relative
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
        .map_err(|e| format!("cannot start sculta: {e}"))?;
    {
        use std::io::Write;
        let mut stdin = child.stdin.take().ok_or("cannot write to sculta")?;
        stdin
            .write_all(model.as_bytes())
            .map_err(|e| format!("cannot send the model to sculta: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("sculta did not finish: {e}"))?;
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
        return Err(format!("model (sculta): {why}"));
    }
    bytes.map_err(|e| format!("sculta wrote no .glb: {e}"))
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}
