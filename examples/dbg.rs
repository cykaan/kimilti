// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
fn main() {
    let s = kimilti::lang::parse("masa: ölçekle 1 2, 0..1, menteşe=alt").unwrap();
    let m = &s.motions[0];
    println!(
        "{:?} ne={} matches={}",
        m.repeat,
        m.repeat != Some(None),
        matches!(m.repeat, Some(None))
    );
    let x: Option<Option<u32>> = std::hint::black_box(None);
    println!("plain {}", x != Some(None));
}
