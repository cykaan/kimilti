// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! What a mistyped word was probably meant to be.

use crate::lang::fold;

/// The nearest of `known` to `word`, as the end of an error message: ` (did you mean 'koş'?)`, or
/// nothing when none is near.
pub(crate) fn hint<'a>(word: &str, known: impl IntoIterator<Item = &'a str>) -> String {
    let w: Vec<char> = fold(word).chars().collect();
    // In a short word one letter is a lot.
    let most = match w.len() {
        0..=1 => return String::new(),
        2..=4 => 1,
        _ => 2,
    };
    let far = |k: &&str| slips(&w, &fold(k).chars().collect::<Vec<_>>());
    let best = known.into_iter().map(|k| (far(&k), k)).min_by_key(|b| b.0);
    match best {
        Some((d, k)) if d <= most => format!(" (did you mean '{k}'?)"),
        _ => String::new(),
    }
}

/// How many slips of the finger lie between two words: a letter too many, missing, wrong, or two
/// the wrong way round.
fn slips(a: &[char], b: &[char]) -> usize {
    let mut rows = vec![(0..=b.len()).collect::<Vec<_>>()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let up = &rows[i - 1];
            let mut d = (up[j] + 1).min(row[j - 1] + 1);
            d = d.min(up[j - 1] + usize::from(a[i - 1] != b[j - 1]));
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(rows[i - 2][j - 2] + 1);
            }
            row.push(d);
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_word_is_named_and_a_far_one_is_not() {
        let known = ["yürü", "koş", "döndür", "devam"];
        assert_eq!(hint("yuur", known), " (did you mean 'yürü'?)");
        assert_eq!(hint("dondr", known), " (did you mean 'döndür'?)");
        assert_eq!(hint("deavm", known), " (did you mean 'devam'?)");
        assert_eq!(hint("kutu", known), "");
        assert_eq!(hint("k", known), "");
    }
}
