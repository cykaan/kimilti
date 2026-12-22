// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! What a newcomer meets first: `kimilti demo` and the English words of the language.

use kimilti::{animate, Options, DEMO, SPEC, SPEC_EN};
use std::process::Command;

#[test]
fn the_demo_runs_without_a_warning() {
    let made = animate(DEMO.0, DEMO.1, &Options::default()).unwrap();
    assert!(
        made.report.warnings.is_empty(),
        "{:?}",
        made.report.warnings
    );
    let clips: Vec<&str> = made.report.clips.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(clips, ["pass", "run_loop", "fight"]);
}

#[test]
fn the_demo_leaves_what_is_there_alone() {
    let dir = std::env::temp_dir().join(format!("kimilti-demo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let demo = || {
        let mut c = Command::new(env!("CARGO_BIN_EXE_kimilti"));
        c.arg("demo").arg(&dir).output().unwrap()
    };
    assert!(demo().status.success());
    for f in [
        "hero.glb",
        "hero.kpr",
        "hero_moving.glb",
        "hero.gif",
        "hero.html",
    ] {
        assert!(dir.join(f).metadata().unwrap().len() > 0, "{f}");
    }
    std::fs::write(dir.join("hero.kpr"), "my own work").unwrap();
    assert_eq!(demo().status.code(), Some(1));
    let kept = std::fs::read_to_string(dir.join("hero.kpr")).unwrap();
    assert_eq!(kept, "my own work");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `yürü|walk` in the full language: `walk` has to be in the English one, and `yürü` must not be.
#[test]
fn the_english_language_has_every_word_and_no_turkish() {
    let word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let english: Vec<&str> = SPEC_EN.split(|c| !word(c)).collect();
    let turkish = |w: &str| w.chars().any(|c| "çğıöşüÇĞİÖŞÜ".contains(c));
    let mut pairs = 0;
    for (at, _) in SPEC.match_indices('|') {
        let before = SPEC[..at].rsplit(|c| !word(c)).next().unwrap();
        let after = SPEC[at + 1..].split(|c| !word(c)).next().unwrap();
        if turkish(before) && !turkish(after) && after.len() > 1 && after != "kayik" {
            pairs += 1;
            assert!(english.contains(&after), "'{after}' ({before}) is missing");
        }
    }
    assert!(pairs > 150, "{pairs}");
    let left: Vec<_> = english
        .iter()
        .filter(|w| turkish(w) && **w != "kımıltı")
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_move_over_standing_about_is_no_mistake() {
    let head = DEMO.1.split("clip pass").next().unwrap();
    let warned = |lines: &str| {
        let script = format!("{head}\nclip a\n{lines}");
        let made = animate(DEMO.0, &script, &Options::default()).unwrap();
        !made.report.warnings.is_empty()
    };
    assert!(!warned("ana: idle, 0..4\nana: kick, 1..1.8"));
    assert!(warned("ana: roll, 0..1\nana: kick, 0.5..1.3"));
}

#[test]
fn the_page_holds_everything_itself() {
    let made = animate(DEMO.0, DEMO.1, &Options::default()).unwrap();
    let page = kimilti::page::page(&made.glb, Some(b"RIFF...."), "demo");
    // Whoever opens it gets nothing from elsewhere, and nothing is left to fill in.
    for not in ["http://", "https://", "{{"] {
        assert!(!page.contains(not), "{not}");
    }
    assert!(page.contains("Z2xURg") && page.contains("audio/wav"));
    assert_eq!(page.matches("</script>").count(), 3);
}
