// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! The quiet signature kımıltı leaves inside the files it writes, and the optional, polite credit
//! note on the command line. Neither changes what a file looks like; credit is never required.

/// What goes into `asset.generator` of a `.glb`.
pub fn generator() -> String {
    format!("kimilti {}", env!("CARGO_PKG_VERSION"))
}

/// The line written into `.gif` (comment block) and `.mp4` (comment) files.
pub fn made_with() -> String {
    format!("Made with kımıltı (kimilti {})", env!("CARGO_PKG_VERSION"))
}

/// Whether messages should be Turkish: `KIMILTI_LANG`, else the usual locale variables.
pub fn turkish() -> bool {
    ["KIMILTI_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| !v.is_empty())
        .is_some_and(|v| v.to_ascii_lowercase().starts_with("tr"))
}

/// The one-line credit request shown after a successful output.
pub fn note(turkish: bool) -> &'static str {
    if turkish {
        "kımıltı ile yaptıysan 'Made with kımıltı' yazarsan seviniriz 🙂"
    } else {
        "Made something with kımıltı? A 'Made with kımıltı' credit is appreciated."
    }
}

/// `KIMILTI_NO_CREDIT` set to anything but empty or `0` turns the note off.
pub fn disabled_by_env() -> bool {
    std::env::var("KIMILTI_NO_CREDIT").is_ok_and(|v| !v.is_empty() && v != "0")
}

/// True the first time in a terminal session (same parent shell), false after that, so the note
/// is not repeated. Where the session cannot be told apart, once a day.
pub fn first_time_this_session() -> bool {
    #[cfg(unix)]
    let key = std::os::unix::process::parent_id().to_string();
    #[cfg(not(unix))]
    let key = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400).to_string())
        .unwrap_or_default();
    let marker = std::env::temp_dir().join(format!("kimilti-credit-{key}"));
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(marker)
    {
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::AlreadyExists,
    }
}
