// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! The moving scene as one web page (`--html`): the `.glb`, the song and a small WebGL viewer in a single
//! file that any browser opens, without a network and without anything else beside it.

const PAGE: &str = include_str!("page.html");

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let all = three
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for k in 0..4 {
            out.push(if k <= three.len() {
                LETTERS[(all >> (18 - 6 * k)) as usize & 63] as char
            } else {
                '='
            });
        }
    }
    out
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The page that shows `glb`, with `song` (an .mp3 or .wav file) to hear along with it.
pub fn page(glb: &[u8], song: Option<&[u8]>, title: &str) -> String {
    let kind = match song {
        Some(s) if s.starts_with(b"RIFF") => "audio/wav",
        _ => "audio/mpeg",
    };
    let mut out =
        String::with_capacity(PAGE.len() + (glb.len() + song.map_or(0, <[u8]>::len)) * 3 / 2);
    // Each place is filled once, from the top down, so that nothing in a title or a file is taken for one.
    let mut rest = PAGE;
    for (place, with) in [
        ("{{title}}", escaped(title)),
        ("{{glb}}", base64(glb)),
        ("{{song-type}}", kind.to_string()),
        ("{{song}}", song.map(base64).unwrap_or_default()),
    ] {
        let (before, after) = rest.split_once(place).expect("in the page");
        out.push_str(before);
        out.push_str(&with);
        rest = after;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_pads_as_it_should() {
        let want = ["", "TQ==", "TWE=", "TWFu", "TWFuTQ=="];
        for (text, want) in ["", "M", "Ma", "Man", "ManM"].iter().zip(want) {
            assert_eq!(base64(text.as_bytes()), want);
        }
        assert_eq!(base64(&[0xfb, 0xff, 0xfe]), "+//+");
    }

    #[test]
    fn a_title_stays_text() {
        let page = page(b"glTF", None, "</title><script>{{glb}}");
        assert!(page.contains("<title>&lt;/title&gt;&lt;script&gt;{{glb}}</title>"));
        assert!(page.contains(">Z2xURg==<"));
    }
}
