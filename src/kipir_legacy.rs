// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! The old `kipir` command: kept for one release so scripts keep working, with a rename notice.

#[path = "main.rs"]
mod cli;

fn main() -> std::process::ExitCode {
    if kimilti::credit::turkish() {
        eprintln!("uyarı: kipir'in adı artık kımıltı (kimilti). Lütfen `kimilti` komutunu kullanın; `kipir` komutu bir sonraki sürümde kaldırılacak.");
    } else {
        eprintln!("warning: kipir is now called kımıltı (kimilti). Please use the `kimilti` command; `kipir` will be removed in the next release.");
    }
    cli::main()
}
