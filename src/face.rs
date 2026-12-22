// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! What faces and hands can do, apart from any scene: when eyes blink, how a mouth goes through
//! a sentence, how far fingers curl. `anim::face` puts it on a figure.

use crate::lang::{fold, Limbs};
use crate::math::V3;

/// A line for a figure's face or hands: `göz-kırp`, `konuş "merhaba"`, `ifade mutlu`, `el yumruk`.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub doing: FaceDoing,
    /// Only the left (0) or right (1) eye or hand.
    pub side: Option<usize>,
    /// Talks with its hands as well.
    pub hands: bool,
    pub limbs: Limbs,
    /// The figure's own front; `None` = +X.
    pub dir: Option<V3>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FaceDoing {
    Blink,
    /// What it says; nothing in particular when empty.
    Talk(String),
    Mood(usize),
    Hand(&'static Shape),
    Watch(Watch),
    /// How it carries its weapon (`duruş`).
    Stance(Stance),
}

/// What a line has a weapon do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doing {
    /// Stays in the hands.
    Keep,
    /// Stays on the body.
    Wear,
    Draw,
    Stow,
    Reload,
}

/// A weapon kept in hand while the rest of the figure does what it does.
#[derive(Debug, Clone, PartialEq)]
pub struct Stance {
    pub doing: Doing,
    /// Which one, in `STANCES`.
    pub kind: usize,
    /// Lowered, not yet aimed or raised.
    pub ready: bool,
    /// Stays aimed whatever stands in its way.
    pub through: bool,
    /// The weapon, and for `kılıç-kalkan` the shield.
    pub things: Vec<String>,
    /// Where the weapon is held, as it stands in the scene (file axes).
    pub grip: Option<V3>,
}

impl Stance {
    /// How long it takes, for one that comes to an end.
    pub fn seconds(&self) -> Option<f64> {
        match self.doing {
            Doing::Keep | Doing::Wear => None,
            Doing::Draw | Doing::Stow => Some([0.6, 1.0, 0.8, 1.0, 1.0][self.kind]),
            Doing::Reload => Some(1.9),
        }
    }
}

pub const STANCES: [&[&str]; 5] = [
    &["tabanca", "pistol"],
    &["tufek", "rifle"],
    &["kilic", "sword"],
    &["kilic-kalkan", "sword-shield"],
    &["yumruk", "fists"],
];

/// What eyes and head turn to.
#[derive(Debug, Clone, PartialEq)]
pub enum Watch {
    /// A part of the scene, or another figure (its head).
    Thing(String),
    Point(V3),
    /// To its left and up, in degrees.
    Way(f64, f64),
    /// One side, then the other.
    Around,
}

/// The faces it can make, by their (folded) names.
pub const MOODS: [&[&str]; 6] = [
    &["mutlu", "happy", "gulumse", "smile", "sevincli"],
    &["kizgin", "angry", "ofkeli"],
    &["uzgun", "sad"],
    &["saskin", "surprised", "sasir"],
    &["aci", "pain", "hurt"],
    &["uyku", "asleep", "uyuyor"],
];
pub const PAIN: usize = 4;
pub const ASLEEP: usize = 5;

/// What a move of `act::ACTIONS` does to the face by itself: which mood, from when to when of
/// the move, and how much.
pub fn felt_in(action: &str) -> &'static [(usize, f64, f64, f64)] {
    match action {
        "sarsil" => &[(PAIN, 0.0, 0.85, 1.0)],
        "sendele" => &[(PAIN, 0.0, 0.55, 1.0)],
        "topalla" | "yarali" => &[(PAIN, 0.0, 1.0, 0.7)],
        "suruklen" | "kurtaril" => &[(ASLEEP, 0.0, 1.0, 1.0)],
        // Its eyes stay shut where it lies.
        "ol" => &[(PAIN, 0.0, 0.45, 1.0), (ASLEEP, 0.35, 9.0, 1.0)],
        "vur" | "tekme" | "savur" | "sapla" | "ittir" | "iceri-cek" | "yere-ser" | "firlat"
        | "dipcik" => &[(1, 0.05, 0.8, 0.8)],
        "savun" | "kalkanla-savun" | "kilicla-savun" => &[(1, 0.05, 0.95, 0.5)],
        "siyril" => &[(3, 0.0, 0.7, 0.7)],
        "kutla" => &[(0, 0.02, 0.98, 1.0)],
        "selamla" | "el-sik" | "cak" => &[(0, 0.05, 0.95, 0.8)],
        _ => &[],
    }
}

/// How far each joint of the index to the little finger is bent, in degrees, and which way the
/// three bones of the thumb point: along the hand, to the palm, to the index finger's side.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub names: &'static [&'static str],
    pub curl: [[f64; 3]; 4],
    pub thumb: [V3; 3],
}

const THUMB_OUT: [V3; 3] = [[0.6, 0.25, 0.75], [0.8, 0.2, 0.55], [0.85, 0.2, 0.5]];
const THUMB_OVER: [V3; 3] = [[0.85, 0.45, 0.25], [0.7, 0.5, -0.5], [0.2, 0.15, -0.95]];
const THUMB_ROUND: [V3; 3] = [[0.55, 0.7, 0.45], [0.65, 0.75, 0.1], [0.55, 0.7, -0.45]];

pub const LOOSE: Shape = Shape {
    names: &["gevsek", "relaxed", "loose"],
    curl: [
        [10.0, 18.0, 10.0],
        [15.0, 22.0, 12.0],
        [19.0, 25.0, 14.0],
        [22.0, 28.0, 15.0],
    ],
    thumb: THUMB_OUT,
};
pub const FIST: Shape = Shape {
    names: &["yumruk", "fist", "fists"],
    curl: [[78.0, 100.0, 62.0]; 4],
    thumb: THUMB_OVER,
};
pub const FLAT: Shape = Shape {
    names: &["acik", "open", "flat"],
    curl: [[0.0, 2.0, 0.0]; 4],
    thumb: [[0.5, 0.1, 0.85], [0.7, 0.1, 0.7], [0.75, 0.1, 0.65]],
};
pub const POINT: Shape = Shape {
    names: &["isaret", "point"],
    curl: [
        [2.0, 3.0, 0.0],
        [78.0, 100.0, 62.0],
        [78.0, 100.0, 62.0],
        [78.0, 100.0, 62.0],
    ],
    thumb: THUMB_OVER,
};
/// Round something as thick as the hand is deep.
pub const ROUND: Shape = Shape {
    names: &["kavra", "grip"],
    curl: [[42.0, 48.0, 32.0]; 4],
    thumb: THUMB_ROUND,
};
/// Round a handle.
pub const GRIP: Shape = Shape {
    names: &[],
    curl: [[68.0, 84.0, 50.0]; 4],
    thumb: [[0.75, 0.6, 0.3], [0.65, 0.65, -0.35], [0.3, 0.3, -0.9]],
};
/// On an edge, or on a string.
pub const HOOK: Shape = Shape {
    names: &[],
    curl: [[35.0, 75.0, 45.0]; 4],
    thumb: THUMB_OUT,
};
/// As in a run.
pub const HALF: Shape = Shape {
    names: &[],
    curl: [[38.0, 58.0, 32.0]; 4],
    thumb: THUMB_ROUND,
};
pub const TRIGGER: Shape = Shape {
    names: &[],
    curl: [
        [12.0, 40.0, 22.0],
        [68.0, 84.0, 50.0],
        [68.0, 84.0, 50.0],
        [68.0, 84.0, 50.0],
    ],
    thumb: THUMB_ROUND,
};
const THUMB_UP: Shape = Shape {
    names: &["basparmak", "thumbs-up"],
    curl: FIST.curl,
    thumb: [[0.35, 0.2, 0.9], [0.1, 0.05, 1.0], [0.0, 0.0, 1.0]],
};
static NAMED: [Shape; 6] = [FIST, FLAT, POINT, ROUND, LOOSE, THUMB_UP];

impl Shape {
    pub fn mix(&self, to: &Shape, x: f64) -> Shape {
        let m = |a: f64, b: f64| a + (b - a) * x;
        Shape {
            names: &[],
            curl: std::array::from_fn(|f| {
                std::array::from_fn(|j| m(self.curl[f][j], to.curl[f][j]))
            }),
            thumb: std::array::from_fn(|j| {
                std::array::from_fn(|c| m(self.thumb[j][c], to.thumb[j][c]))
            }),
        }
    }
}

/// What the left and the right hand do in a move of `act::ACTIONS`, by its first name, done by a
/// right-handed figure.
pub fn hands_in(action: &str) -> Option<[&'static Shape; 2]> {
    Some(match action {
        "vur" | "sapla" | "savun" | "kalkanla-savun" | "kilicla-savun" | "kutla" => [&FIST, &FIST],
        "savur" => [&HALF, &FIST],
        "tekme" | "sarsil" | "siyril" | "yere-ser" | "yuvarlan" | "sinsi" | "siper" | "siperde"
        | "gozetle" => [&HALF, &HALF],
        "it" | "ittir" | "as" | "cik" | "yuz" | "kucakla" | "cak" => [&FLAT, &FLAT],
        "bin" | "binili" | "attan-in" | "tirman" | "kaldir" | "cek" | "surukle" | "kurtar"
        | "iceri-cek" => [&GRIP, &GRIP],
        "asil" | "asili" | "asili-yanla" => [&HOOK, &HOOK],
        "ok-at" => [&GRIP, &HOOK],
        "el-sik" => [&LOOSE, &ROUND],
        "selamla" => [&LOOSE, &FLAT],
        "ates" | "nisan-al" | "siperden-ates" => [&GRIP, &TRIGGER],
        "ic" => [&LOOSE, &ROUND],
        "topalla" | "yarali" | "sar" => [&ROUND, &ROUND],
        _ => return None,
    })
}

fn side(w: &str) -> Option<usize> {
    match fold(w).as_str() {
        "sol" | "left" => Some(0),
        "sag" | "right" => Some(1),
        _ => None,
    }
}

/// Reads such a line's first part: the verb and what follows it. `None` when it is no such verb.
pub fn parse(verb: &str, args: &[String], whole: &str) -> Option<Result<Face, String>> {
    let face = |doing, side| {
        Ok(Face {
            doing,
            side,
            hands: false,
            limbs: Limbs::default(),
            dir: None,
        })
    };
    let name = fold(verb);
    Some(match name.as_str() {
        "goz-kirp" | "gozkirp" | "blink" | "wink" => match args {
            [] => face(FaceDoing::Blink, None),
            [s] if side(s).is_some() => face(FaceDoing::Blink, side(s)),
            _ => Err(format!("{verb} takes nothing, or the one eye: {verb} sol")),
        },
        "konus" | "talk" | "say" | "speak" => {
            let said = whole
                .split_once('"')
                .and_then(|(_, r)| r.rsplit_once('"'))
                .map(|(s, _)| s.trim());
            match said {
                Some(s) if s.chars().any(char::is_alphabetic) => {
                    face(FaceDoing::Talk(s.to_string()), None)
                }
                None if args.is_empty() => face(FaceDoing::Talk(String::new()), None),
                _ => Err(format!(
                    "{verb} takes what is said in quotes: {verb} \"merhaba\""
                )),
            }
        }
        "gulumse" | "smile" => match args {
            [] => face(FaceDoing::Mood(0), None),
            _ => Err(format!("{verb} takes no value")),
        },
        "ifade" | "face" | "expression" | "mood" => {
            let mood = match args {
                [m] => MOODS.iter().position(|n| n.contains(&fold(m).as_str())),
                _ => None,
            };
            match mood {
                Some(m) => face(FaceDoing::Mood(m), None),
                None => Err(format!(
                    "{verb} takes one of mutlu/happy, kızgın/angry, üzgün/sad, şaşkın/surprised, acı/pain, uyku/asleep"
                )),
            }
        }
        "izle" | "watch" | "gozle" => {
            let way = |w: &str| {
                Some(match fold(w).as_str() {
                    "sol" | "left" => (55.0, 0.0),
                    "sag" | "right" => (-55.0, 0.0),
                    "yukari" | "up" => (0.0, 32.0),
                    "asagi" | "down" => (0.0, -32.0),
                    _ => return None,
                })
            };
            let at = match args {
                [w] if matches!(fold(w).as_str(), "etraf" | "around" | "cevre") => Watch::Around,
                [w] if way(w).is_some() => {
                    let (a, b) = way(w).expect("just checked");
                    Watch::Way(a, b)
                }
                [w] if w.starts_with(['(', '[']) => match crate::lang::vec3(w) {
                    Ok(p) => Watch::Point(p),
                    Err(e) => return Some(Err(e)),
                },
                [w] => Watch::Thing(w.trim_matches('"').to_string()),
                _ => {
                    return Some(Err(format!(
                        "{verb} takes what to look at: a part or a figure, a point, sol/left, sağ/right, yukarı/up, aşağı/down or etraf/around"
                    )))
                }
            };
            face(FaceDoing::Watch(at), None)
        }
        "doldur" | "reload" => match args {
            [] | [_] => face(
                FaceDoing::Stance(Stance {
                    doing: Doing::Reload,
                    kind: 0,
                    ready: false,
                    through: false,
                    things: args.iter().map(|a| a.trim_matches('"').into()).collect(),
                    grip: None,
                }),
                None,
            ),
            _ => Err(format!(
                "{verb} takes nothing, or the magazine: {verb} sarjor"
            )),
        },
        "durus" | "stance" | "kusan" | "wear" | "silah-cek" | "draw" | "kilifla" | "holster" => {
            let doing = match name.as_str() {
                "durus" | "stance" => Doing::Keep,
                "kusan" | "wear" => Doing::Wear,
                "silah-cek" | "draw" => Doing::Draw,
                _ => Doing::Stow,
            };
            let kind = args.first().map(|a| fold(a));
            let kind = STANCES
                .iter()
                .position(|s| kind.as_ref().is_some_and(|k| s.contains(&k.as_str())));
            let things: Vec<String> = args
                .iter()
                .skip(1)
                .map(|a| a.trim_matches('"').into())
                .collect();
            let most = [2, 2, 1, 2, 0];
            match kind {
                Some(_) if doing != Doing::Keep && things.is_empty() => Err(format!("{verb} needs the name of the weapon: {verb} tabanca silah")),
                Some(k) if things.len() <= most[k] => face(
                    FaceDoing::Stance(Stance {
                        doing,
                        kind: k,
                        ready: false,
                        through: false,
                        things,
                        grip: None,
                    }),
                    None,
                ),
                _ => Err(format!("{verb} takes tabanca/pistol, tüfek/rifle, kılıç/sword, kılıç-kalkan/sword-shield or yumruk/fists, and what is in its hands: {verb} tabanca silah, {verb} kılıç-kalkan kilic kalkan")),
            }
        }
        "el" | "hand" => {
            let mut hand = None;
            let mut which = None;
            for a in args {
                if side(a).is_some() {
                    which = side(a);
                } else {
                    hand = NAMED.iter().find(|s| s.names.contains(&fold(a).as_str()));
                    if hand.is_none() {
                        return Some(Err(format!("{verb} does not know '{a}'; it takes yumruk/fist, açık/open, işaret/point, kavra/grip, başparmak/thumbs-up or gevşek/relaxed, and sol or sağ for one hand")));
                    }
                }
            }
            match hand {
                Some(h) => face(FaceDoing::Hand(h), which),
                None => Err(format!("{verb} takes a shape: {verb} yumruk")),
            }
        }
        _ => return None,
    })
}

/// A mouth at one moment: how open, how round, how wide, and lips pressed together.
pub type Mouth = [f64; 4];

/// When the mouth has what shape while saying this, in seconds. Turkish is written as it is
/// spoken, so every vowel opens it its own way; other languages come out near enough.
pub fn speech(text: &str) -> Vec<(f64, Mouth)> {
    const SHUT: Mouth = [0.0; 4];
    let mut keys: Vec<(f64, Mouth)> = vec![(0.0, SHUT)];
    let mut t = 0.0f64;
    let mut last = 0.0f64;
    // Through the consonants before a vowel the mouth half closes; b, p and m shut it.
    let mut lips: Option<Mouth> = None;
    for c in text.chars().flat_map(char::to_lowercase) {
        let vowel: Option<Mouth> = match c {
            'a' | 'â' | 'á' | 'à' => Some([1.0, 0.0, 0.0, 0.0]),
            'e' | 'é' | 'è' => Some([0.65, 0.0, 0.5, 0.0]),
            'ı' => Some([0.4, 0.0, 0.2, 0.0]),
            'i' | 'î' | 'í' => Some([0.35, 0.0, 0.8, 0.0]),
            'o' | 'ó' => Some([0.7, 0.8, 0.0, 0.0]),
            'ö' => Some([0.55, 0.8, 0.0, 0.0]),
            'u' | 'û' | 'ú' => Some([0.35, 1.0, 0.0, 0.0]),
            'ü' => Some([0.3, 1.0, 0.0, 0.0]),
            _ => None,
        };
        if let Some(v) = vowel {
            let half = lips
                .take()
                .unwrap_or([0.3 * v[0].min(last), v[1] * 0.5, v[2] * 0.5, 0.0]);
            keys.push((t + 0.07, half));
            t += 0.17;
            keys.push((t, v));
            last = v[0];
            continue;
        }
        match c {
            'b' | 'p' | 'm' => lips = Some([0.0, 0.0, 0.0, 1.0]),
            'f' | 'v' => lips = Some([0.08, 0.0, 0.2, 0.4]),
            ',' | ';' | ':' | '-' | '.' | '!' | '?' | '…' => {
                // Shut for the pause; several marks are one.
                if last > 0.0 {
                    keys.push((t + 0.12, SHUT));
                    t += if matches!(c, '.' | '!' | '?' | '…') {
                        0.45
                    } else {
                        0.28
                    };
                    keys.push((t, SHUT));
                }
                (last, lips) = (0.0, None);
            }
            _ if c.is_whitespace() => {}
            _ => t += 0.015,
        }
    }
    if last > 0.0 {
        if let Some(l) = lips {
            keys.push((t + 0.08, l));
            t += 0.06;
        }
        t += 0.14;
        keys.push((t, SHUT));
    }
    // Keys crowded by a pause or an ending come one after the other all the same.
    for i in 1..keys.len() {
        keys[i].0 = keys[i].0.max(keys[i - 1].0 + 0.02);
    }
    keys
}

/// Says nothing in particular for as long as this, never twice quite the same way.
pub fn babble(seconds: f64) -> Vec<(f64, Mouth)> {
    const SAID: [&str; 5] = [
        "ama bunu bilmiyordum",
        "peki öyleyse gidelim",
        "bir dakika, olur mu hiç",
        "sonra ne oldu",
        "evet tamam, sabah erkenden",
    ];
    let mut out = vec![(0.0, [0.0; 4])];
    for k in 0.. {
        let one = speech(SAID[k * 3 % SAID.len()]);
        let from = out.last().expect("has one").0 + if k == 0 { 0.0 } else { 0.35 };
        let long = one.last().expect("has one").0;
        if k > 0 && from + long > seconds {
            break;
        }
        if k > 0 {
            out.push((from, [0.0; 4]));
        }
        out.extend(one.iter().skip(1).map(|(t, m)| (from + t, *m)));
    }
    let long = out.last().expect("has one").0;
    // All of it, a little faster or slower.
    out.iter_mut().for_each(|k| k.0 *= seconds / long);
    out
}

/// Moments eyes begin to shut in a stretch of time, every few seconds and once twice in a row.
pub fn blinks(from: f64, to: f64) -> Vec<f64> {
    if to - from < 1.5 {
        return vec![from + (0.5 * (to - from) - 0.5 * BLINK.2).max(0.0)];
    }
    const GAPS: [f64; 6] = [1.1, 2.9, 0.32, 3.6, 2.2, 4.1];
    let mut out = Vec::new();
    let mut t = from;
    for g in GAPS.iter().cycle() {
        t += g;
        if t + BLINK.2 > to - 0.1 {
            break;
        }
        out.push(t);
    }
    out
}

/// A blink: shut by, shut until, open again by.
pub const BLINK: (f64, f64, f64) = (0.07, 0.11, 0.24);

/// How shut an eye is this long into a blink.
pub fn shut(t: f64) -> f64 {
    let s = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    s(t / BLINK.0) * (1.0 - s((t - BLINK.1) / (BLINK.2 - BLINK.1)))
}

/// What a morph target (blend shape) of a face is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Chan {
    /// Shuts the left eye, the right one, or (2) both.
    Blink(usize),
    /// The mouth as for a, and (for shapes that are no more than that) the jaw dropped.
    Open,
    Jaw,
    /// Lips as for o, and as for u.
    Round,
    Purse,
    Wide,
    Press,
    Mood(usize),
}

/// Names a target may have for each purpose, without marks and in lower case, the best first. All
/// those of a set are used together.
type Sets = &'static [&'static [&'static str]];
const BLINK_L: Sets = &[
    &["eyeblinkleft"],
    &["eyeblinkl"],
    &["fcleyeclosel"],
    &["blinkleft"],
    &["blinkl"],
    &["eyeclosel"],
    &["eyeclosedl"],
    &["gozkapasol"],
];
const BLINK_R: Sets = &[
    &["eyeblinkright"],
    &["eyeblinkr"],
    &["fcleyecloser"],
    &["blinkright"],
    &["blinkr"],
    &["eyecloser"],
    &["eyeclosedr"],
    &["gozkapasag"],
];
const BLINK_BOTH: Sets = &[
    &["eyesclosed"],
    &["fcleyeclose"],
    &["blink"],
    &["eyeblink"],
    &["eyesclose"],
    &["eyeclose"],
    &["gozkapa"],
    &["gozkirp"],
];
const OPEN: Sets = &[
    &["visemeaa"],
    &["fclmtha"],
    &["vrcvaa"],
    &["jawopen"],
    &["mouthopen"],
    &["openmouth"],
    &["agizac"],
    &["aa"],
    &["a"],
];
const ROUND_LIPS: Sets = &[
    &["visemeo"],
    &["fclmtho"],
    &["vrcvoh"],
    &["mouthfunnel"],
    &["oh"],
    &["o"],
];
const PURSE: Sets = &[
    &["visemeu"],
    &["fclmthu"],
    &["vrcvou"],
    &["mouthpucker"],
    &["ou"],
    &["u"],
];
const WIDE: Sets = &[
    &["visemee"],
    &["fclmthi"],
    &["vrcve"],
    &["mouthstretchleft", "mouthstretchright"],
    &["mouthstretchl", "mouthstretchr"],
    &["ee"],
    &["e"],
];
const PRESS: Sets = &[
    &["visemepp"],
    &["vrcvpp"],
    &["mouthpressleft", "mouthpressright"],
    &["mouthpressl", "mouthpressr"],
];
const FEEL: [Sets; 4] = [
    &[
        &["fclalljoy"],
        &["happy"],
        &["joy"],
        &["mutlu"],
        &[
            "mouthsmileleft",
            "mouthsmileright",
            "cheeksquintleft",
            "cheeksquintright",
        ],
        &["mouthsmilel", "mouthsmiler", "cheeksquintl", "cheeksquintr"],
        &["mouthsmile"],
        &["smile"],
        &["gulumse"],
    ],
    &[
        &["fclallangry"],
        &["angry"],
        &["anger"],
        &["kizgin"],
        &[
            "browdownleft",
            "browdownright",
            "eyesquintleft",
            "eyesquintright",
            "mouthfrownleft",
            "mouthfrownright",
        ],
        &[
            "browdownl",
            "browdownr",
            "eyesquintl",
            "eyesquintr",
            "mouthfrownl",
            "mouthfrownr",
        ],
        &["browdown"],
    ],
    &[
        &["fclallsorrow"],
        &["sad"],
        &["sorrow"],
        &["uzgun"],
        &["mouthfrownleft", "mouthfrownright", "browinnerup"],
        &["mouthfrownl", "mouthfrownr", "browinnerup"],
        &["mouthfrown"],
        &["frown"],
    ],
    &[
        &["fclallsurprised"],
        &["surprised"],
        &["surprise"],
        &["saskin"],
        &[
            "eyewideleft",
            "eyewideright",
            "browinnerup",
            "browouterupleft",
            "browouterupright",
            "jawopen",
        ],
        &[
            "eyewidel",
            "eyewider",
            "browinnerup",
            "browouterupl",
            "browouterupr",
            "jawopen",
        ],
        &["browup"],
    ],
];

/// The targets that are of use, out of a mesh's names: which, for what, and how much of it.
pub fn targets(names: &[String]) -> Vec<(usize, Chan, f64)> {
    let plain: Vec<String> = names
        .iter()
        .map(|n| fold(n).chars().filter(|c| c.is_alphanumeric()).collect())
        .collect();
    // Many tools write something of their own before a name.
    let is = |n: &str, want: &str| n == want || want.len() > 4 && n.ends_with(want);
    let find = |sets: Sets| -> Vec<usize> {
        let all = sets.iter().map(|set| {
            let of = |w: &&str| plain.iter().position(|n| is(n, w));
            set.iter().filter_map(of).collect::<Vec<_>>()
        });
        all.into_iter().find(|v| !v.is_empty()).unwrap_or_default()
    };
    let mut out = Vec::new();
    let (l, r) = (find(BLINK_L), find(BLINK_R));
    if l.is_empty() || r.is_empty() {
        out.extend(
            find(BLINK_BOTH)
                .into_iter()
                .map(|i| (i, Chan::Blink(2), 1.0)),
        );
    } else {
        out.extend(l.into_iter().map(|i| (i, Chan::Blink(0), 1.0)));
        out.extend(r.into_iter().map(|i| (i, Chan::Blink(1), 1.0)));
    }
    for i in find(OPEN) {
        let jaw = plain[i].contains("open") || plain[i].ends_with("agizac");
        out.push(if jaw {
            (i, Chan::Jaw, 0.75)
        } else {
            (i, Chan::Open, 0.9)
        });
    }
    // Shapes for speaking hardly part the lips on their own: the jaw helps.
    if !out.iter().any(|t| t.1 == Chan::Jaw) {
        let jaw = plain.iter().position(|n| is(n, "jawopen"));
        out.extend(jaw.map(|i| (i, Chan::Jaw, 0.45)));
    }
    for (sets, chan) in [
        (ROUND_LIPS, Chan::Round),
        (PURSE, Chan::Purse),
        (WIDE, Chan::Wide),
        (PRESS, Chan::Press),
    ] {
        out.extend(find(sets).into_iter().map(|i| (i, chan, 0.8)));
    }
    for (m, sets) in FEEL.iter().enumerate() {
        out.extend(find(sets).into_iter().map(|i| {
            let much = match plain[i].as_str() {
                n if n.contains("jawopen") => 0.3,
                n if n.contains("squint") => 0.5,
                n if n.contains("mouthsmile") => 0.75,
                _ => 1.0,
            };
            (i, Chan::Mood(m), much)
        }));
    }
    out
}

/// The hand (0: the left) that has no weapon in it, for a figure that holds one (`duruş tüfek`).
pub(crate) fn free_hand(
    motions: &[crate::lang::Motion],
    m: &crate::lang::Motion,
    a: &crate::lang::Act,
) -> Result<Option<usize>, String> {
    let same = |o: &crate::lang::Motion, called: &Option<String>| {
        let mine = a.limbs.called.as_ref();
        o.node == m.node || mine.is_some_and(|n| called.as_ref() == Some(n) || o.node == *n)
    };
    let mut all = motions.iter().filter_map(|o| {
        let crate::lang::Kind::Face(f) = &o.kind else {
            return None;
        };
        let FaceDoing::Stance(s) = &f.doing else {
            return None;
        };
        let held = matches!(s.doing, Doing::Keep | Doing::Draw) && !s.things.is_empty();
        // What is drawn stays in hand; a duruş line lasts as long as it says.
        let until = o.end.filter(|_| s.doing == Doing::Keep).unwrap_or(f64::MAX);
        let now = o.start <= m.start + 1e-6 && m.start < until;
        (held && now && same(o, &f.limbs.called)).then_some((s.kind, f.side == Some(0)))
    });
    match all.next_back() {
        Some((3, _)) => Err("both its hands are full; put sword and shield away first".into()),
        Some((0..=2, left)) => Ok(Some(usize::from(left))),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mouth_says_turkish_as_it_is_written() {
        let open = |s: &str| -> Vec<Mouth> {
            let all = speech(s).into_iter().map(|k| k.1);
            all.filter(|m| m[0] > 0.3).collect()
        };
        // One opening for each vowel, each its own way.
        assert_eq!(open("Merhaba, nasılsın?").len(), 6);
        let (a, u) = (open("a")[0], open("u")[0]);
        assert!(a[0] > 2.0 * u[0] && u[1] > 0.9 && a[1] == 0.0);
        // Lips meet for m and b, and all is shut at both ends.
        let keys = speech("mama");
        assert_eq!(keys.iter().filter(|k| k.1[3] == 1.0).count(), 2);
        assert_eq!((keys[0].1, keys.last().unwrap().1), ([0.0; 4], [0.0; 4]));
        assert!(keys.windows(2).all(|w| w[1].0 > w[0].0));
        let b = babble(7.0);
        assert!((b.last().unwrap().0 - 7.0).abs() < 1e-9);
        assert!(b.windows(2).all(|w| w[1].0 > w[0].0));
    }

    #[test]
    fn faces_are_known_by_the_names_tools_give_them() {
        let of = |n: &[&str]| targets(&n.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        fn has<'a>(n: &[&'a str], c: Chan) -> Option<&'a str> {
            let all: Vec<String> = n.iter().map(|s| s.to_string()).collect();
            targets(&all).iter().find(|t| t.1 == c).map(|t| n[t.0])
        }
        let arkit = [
            "browDown_L",
            "eyeBlink_L",
            "eyeBlink_R",
            "jawOpen",
            "mouthFunnel",
        ];
        assert_eq!(has(&arkit, Chan::Blink(1)), Some("eyeBlink_R"));
        assert_eq!(has(&arkit, Chan::Jaw), Some("jawOpen"));
        let vrm = [
            "Face_Blendshape.Fcl_EYE_Close",
            "Face_Blendshape.Fcl_ALL_Joy",
            "Face_Blendshape.Fcl_MTH_A",
        ];
        assert_eq!(has(&vrm, Chan::Blink(2)), Some(vrm[0]));
        assert_eq!(has(&vrm, Chan::Mood(0)), Some(vrm[1]));
        assert_eq!(has(&vrm, Chan::Open), Some(vrm[2]));
        assert!(of(&["Body", "Extra"]).is_empty());
    }
}
