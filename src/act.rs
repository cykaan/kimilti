// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Moves of a game character: idle, punch, slash, kick, block, hit, die, crouch, leap, roll,
//! wave, pick up. Each is a short table of key poses; curves run smoothly through them.
//!
//! A pose says what the body does and where the feet are. Hips and knees are worked out from
//! that, so feet that are on the ground stay put while the body moves over them.
//! Everything here is in the frame of the body's parent (file axes, +Y up), around the figure's
//! place at rest.

mod cover;

pub use cover::Cover;

use crate::anim::about;
use crate::climb::Leg;
use crate::lang::Joint;
use crate::math::*;
use crate::ride::Phase;

// What a key pose can set. Lengths are in leg lengths, angles in degrees; whatever a key does
// not mention stays as it was in the key before. Written for a right-handed figure.
/// Body: down, forward, leaning forward, turned (right shoulder forward).
const DROP: usize = 0;
const FWD: usize = 1;
const LEAN: usize = 2;
const TURN: usize = 3;
/// 0: the feet are where the pose puts them on the ground. 1: they go with the body, which
/// rests on whatever part of it is lowest.
const LOOSE: usize = 4;
/// Knees drawn up towards the body, while loose.
const TUCK: usize = 5;
/// Arms: swung forward, lifted sideways, swung outward (once raised), elbow bent.
const R_ARM: usize = 6;
const L_ARM: usize = 10;
const SWING: usize = 0;
const SIDE: usize = 1;
const OUT: usize = 2;
const ELBOW: usize = 3;
/// Feet off their place: forward, up.
const R_FOOT: usize = 14;
const L_FOOT: usize = 16;
/// Head: nodding down, turned like the body.
const NOD: usize = 18;
const LOOK: usize = 19;
/// How much the hands rest on the knees (only for a move that sits).
const GRIP: usize = 20;
/// Body leaning over to its right, and moved there; feet put further out to the right.
const ROLL: usize = 21;
const ASIDE: usize = 22;
const R_OUT: usize = 23;
const L_OUT: usize = 24;
/// Off the ground, while loose.
const HOVER: usize = 25;
/// Behind cover (0..1), and out of it to look or shoot (0..1), see `cover`.
const IN: usize = 26;
const PEEK: usize = 27;
/// Crawling: the knee drawn up beside the body, and the legs bent back from it in degrees.
const R_UP: usize = 28;
const L_UP: usize = 29;
const BACK: usize = 30;
const N: usize = 31;

/// How long an arrow is in the air, however far it goes, in seconds.
pub const ARROW: f64 = 0.3;

type Key = (f64, &'static [(usize, f64)]);

pub struct Action {
    /// Names without Turkish letters, the first one Turkish, the second English.
    pub names: &'static [&'static str],
    /// Natural length in seconds.
    pub seconds: f64,
    /// Plays over and over for as long as it is given.
    pub loops: bool,
    /// Can go somewhere; how far it goes (in leg lengths) when the script does not say.
    pub travel: Option<f64>,
    /// From when to when it is in the air.
    air: Option<(f64, f64)>,
    /// The part in the middle that is held for longer when the move is given more time; getting
    /// there and back takes as long as ever.
    held: Option<(f64, f64)>,
    /// The part done over again when told to do it several times (`ateş 3`).
    pub again: Option<(f64, f64)>,
    /// Goes along step by step (or in place, as on a treadmill, when given no distance).
    pub steps: Option<Steps>,
    /// Stays up by itself, as in water.
    pub floats: bool,
    /// Sits: DROP runs from 0 (standing) to 1 (on the seat, whatever its height).
    pub sits: bool,
    /// Goes down as deep as the thing it is for (`tut kutu`).
    pub reaches: bool,
    /// Gets over a wall, or up onto it.
    pub walls: bool,
    /// Hides behind something.
    pub covers: bool,
    /// When it lands on whoever it is for (`vur eda`).
    pub hits: Option<f64>,
    /// Starts at full speed and slows down.
    slides: bool,
    keys: &'static [Key],
}

/// A way of getting along that is not walking ahead.
#[derive(Debug, Clone, Copy)]
pub struct Steps {
    pub way: Way,
    /// Length of one stride (a step with each foot) in leg lengths.
    pub stride: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Way {
    Ahead,
    Back,
    /// To the right (with `sol` to the left).
    Side,
    Up,
}

const fn r(c: usize) -> usize {
    R_ARM + c
}
const fn l(c: usize) -> usize {
    L_ARM + c
}

const STILL: Action = Action {
    names: &[],
    seconds: 1.0,
    loops: false,
    travel: None,
    air: None,
    held: None,
    again: None,
    steps: None,
    floats: false,
    sits: false,
    reaches: false,
    walls: false,
    covers: false,
    hits: None,
    slides: false,
    keys: &[],
};

/// Hands at the reins.
const RIDES: &[Key] = &[(
    1.0,
    &[
        (LEAN, 3.0),
        (r(SWING), 26.0),
        (r(OUT), -14.0),
        (r(ELBOW), 58.0),
        (l(SWING), 26.0),
        (l(OUT), -14.0),
        (l(ELBOW), 58.0),
    ],
)];

pub const ACTIONS: &[Action] = &[
    Action {
        names: &["bekle", "idle", "nefes"],
        seconds: 3.0,
        loops: true,
        keys: &[
            (
                0.5,
                &[
                    (DROP, 0.025),
                    (LEAN, 2.0),
                    (NOD, 3.0),
                    (r(SWING), 4.0),
                    (r(SIDE), 6.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 4.0),
                    (l(SIDE), 6.0),
                    (l(ELBOW), 10.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["vur", "punch", "yumruk", "attack", "saldir"],
        seconds: 0.6,
        hits: Some(0.45),
        keys: &[
            (
                0.25,
                &[
                    (DROP, 0.07),
                    (TURN, -28.0),
                    (LOOK, 25.0),
                    (r(SWING), -30.0),
                    (r(ELBOW), 115.0),
                    (l(SWING), 50.0),
                    (l(ELBOW), 95.0),
                ],
            ),
            (
                0.45,
                &[
                    (FWD, 0.12),
                    (LEAN, 8.0),
                    (TURN, 32.0),
                    (LOOK, -28.0),
                    (r(SWING), 90.0),
                    (r(OUT), -25.0),
                    (r(ELBOW), 3.0),
                    (l(SWING), 25.0),
                    (l(ELBOW), 115.0),
                ],
            ),
            (0.55, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["savur", "slash", "kilic", "swing"],
        seconds: 0.8,
        hits: Some(0.5),
        keys: &[
            (
                0.32,
                &[
                    (DROP, 0.05),
                    (FWD, -0.05),
                    (LEAN, -8.0),
                    (TURN, -32.0),
                    (LOOK, 28.0),
                    (r(SWING), 150.0),
                    (r(OUT), 25.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 35.0),
                    (l(SIDE), 15.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (
                0.52,
                &[
                    (DROP, 0.16),
                    (FWD, 0.12),
                    (LEAN, 18.0),
                    (TURN, 30.0),
                    (LOOK, -22.0),
                    (r(SWING), 55.0),
                    (r(OUT), -40.0),
                    (r(ELBOW), 8.0),
                    (l(SWING), -25.0),
                ],
            ),
            (0.66, &[(r(SWING), 30.0), (r(OUT), -60.0), (TURN, 36.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["tekme", "kick", "tekmele"],
        seconds: 0.8,
        hits: Some(0.45),
        keys: &[
            (
                0.28,
                &[
                    (DROP, 0.05),
                    (LEAN, 4.0),
                    (R_FOOT, 0.12),
                    (R_FOOT + 1, 0.42),
                    (r(SWING), 20.0),
                    (r(SIDE), 15.0),
                    (r(ELBOW), 60.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 15.0),
                    (l(ELBOW), 70.0),
                ],
            ),
            (
                0.45,
                &[
                    (LEAN, -18.0),
                    (NOD, 12.0),
                    (R_FOOT, 0.98),
                    (R_FOOT + 1, 0.95),
                    (r(SWING), -30.0),
                    (l(SWING), 45.0),
                ],
            ),
            (0.55, &[]),
            (
                0.75,
                &[(LEAN, 0.0), (NOD, 0.0), (R_FOOT, 0.12), (R_FOOT + 1, 0.3)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["savun", "block", "blok", "guard"],
        seconds: 1.0,
        held: Some((0.18, 0.75)),
        keys: &[
            (
                0.18,
                &[
                    (DROP, 0.12),
                    (LEAN, 8.0),
                    (NOD, 8.0),
                    (r(SWING), 70.0),
                    (r(OUT), -18.0),
                    (r(ELBOW), 85.0),
                    (l(SWING), 70.0),
                    (l(OUT), -18.0),
                    (l(ELBOW), 85.0),
                ],
            ),
            (0.75, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // What `savun` is with a shield on the left arm.
        names: &["kalkanla-savun", "shield-block"],
        seconds: 1.0,
        held: Some((0.18, 0.75)),
        keys: &[
            (
                0.18,
                &[
                    (DROP, 0.16),
                    (LEAN, 10.0),
                    (NOD, 4.0),
                    (TURN, -22.0),
                    (LOOK, 18.0),
                    (l(SWING), 42.0),
                    (l(OUT), -14.0),
                    (l(ELBOW), 82.0),
                    (r(SWING), -18.0),
                    (r(SIDE), 14.0),
                    (r(ELBOW), 62.0),
                ],
            ),
            (0.75, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // What `savun` is with a blade in the hand: held up across.
        names: &["kilicla-savun", "parry"],
        seconds: 1.0,
        held: Some((0.18, 0.75)),
        keys: &[
            (
                0.18,
                &[
                    (DROP, 0.1),
                    (LEAN, -4.0),
                    (TURN, 14.0),
                    (LOOK, -12.0),
                    (r(SWING), 70.0),
                    (r(OUT), -22.0),
                    (r(ELBOW), 52.0),
                    (l(SWING), -15.0),
                    (l(SIDE), 22.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (0.75, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Up onto the back of a four-legged figure (see `crate::ride`).
        names: &["bin", "mount-up", "get-on"],
        seconds: 2.4,
        keys: RIDES,
        ..STILL
    },
    Action {
        // Sits there.
        names: &["binili", "riding", "sur", "drive"],
        seconds: 0.05,
        keys: &[(0.0, RIDES[0].1), (1.0, &[])],
        ..STILL
    },
    Action {
        // From the seat beside the driver, over to the wheel (`anim::hold::ride`).
        names: &["binili", "direksiyonu-kap", "grab-wheel", "direksiyon-kap"],
        seconds: 0.05,
        keys: &[(0.0, RIDES[0].1), (1.0, &[])],
        ..STILL
    },
    Action {
        names: &["attan-in", "get-off", "dismount"],
        seconds: 2.0,
        keys: &[
            (0.0, RIDES[0].1),
            (0.3, &[(r(ELBOW), 20.0), (l(ELBOW), 20.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // A thrust with whatever is in the hand.
        names: &["sapla", "stab", "thrust"],
        seconds: 0.8,
        hits: Some(0.46),
        keys: &[
            (
                0.26,
                &[
                    (DROP, 0.08),
                    (FWD, -0.05),
                    (TURN, -28.0),
                    (LOOK, 25.0),
                    (r(SWING), -18.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), 45.0),
                    (l(ELBOW), 45.0),
                ],
            ),
            (0.36, &[(R_FOOT, 0.2), (R_FOOT + 1, 0.1)]),
            (
                0.46,
                &[
                    (DROP, 0.16),
                    (FWD, 0.22),
                    (LEAN, 12.0),
                    (TURN, 28.0),
                    (LOOK, -25.0),
                    (R_FOOT, 0.42),
                    (R_FOOT + 1, 0.0),
                    (r(SWING), 82.0),
                    (r(ELBOW), 6.0),
                    (l(SWING), -20.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.58, &[]),
            (
                0.8,
                &[
                    (DROP, 0.06),
                    (FWD, 0.05),
                    (LEAN, 3.0),
                    (TURN, 0.0),
                    (LOOK, 0.0),
                    (R_FOOT, 0.16),
                    (R_FOOT + 1, 0.08),
                    (r(SWING), 10.0),
                    (r(ELBOW), 60.0),
                    (l(SWING), 0.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // An arrow out of the quiver, on the string and away (hands: see `anim::hold::bow`).
        names: &["ok-at", "shoot-arrow", "loose"],
        seconds: 2.4,
        hits: Some(0.7),
        keys: &[
            (0.12, &[(NOD, 2.0), (TURN, 8.0), (LOOK, -6.0)]),
            (0.24, &[(L_FOOT, 0.14), (L_FOOT + 1, 0.08)]),
            (
                0.36,
                &[
                    (DROP, 0.05),
                    (TURN, -40.0),
                    (LOOK, 36.0),
                    (L_FOOT, 0.26),
                    (L_FOOT + 1, 0.0),
                ],
            ),
            (0.58, &[(TURN, -52.0), (LOOK, 47.0), (LEAN, -2.0)]),
            (0.7, &[]),
            (0.76, &[(LEAN, -4.0)]),
            (
                0.9,
                &[
                    (DROP, 0.03),
                    (TURN, -12.0),
                    (LOOK, 10.0),
                    (L_FOOT, 0.1),
                    (L_FOOT + 1, 0.07),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["sarsil", "hit", "hurt"],
        seconds: 0.5,
        keys: &[
            (
                0.2,
                &[
                    (DROP, 0.08),
                    (FWD, -0.14),
                    (LEAN, -20.0),
                    (TURN, 14.0),
                    (NOD, -22.0),
                    (r(SWING), 35.0),
                    (r(SIDE), 22.0),
                    (r(ELBOW), 35.0),
                    (l(SWING), 25.0),
                    (l(SIDE), 28.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.55, &[(LEAN, 6.0), (NOD, 8.0), (TURN, 4.0), (FWD, -0.04)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Struck from behind: the chest goes ahead, the head stays.
        names: &["sarsil", "sarsil-arka"],
        seconds: 0.5,
        keys: &[
            (
                0.2,
                &[
                    (DROP, 0.09),
                    (FWD, 0.15),
                    (LEAN, 19.0),
                    (TURN, -10.0),
                    (NOD, -30.0),
                    (r(SWING), -34.0),
                    (r(SIDE), 24.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), -26.0),
                    (l(SIDE), 30.0),
                    (l(ELBOW), 25.0),
                ],
            ),
            (0.55, &[(LEAN, -4.0), (NOD, 9.0), (TURN, -3.0), (FWD, 0.04)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Struck on the left: over to the right.
        names: &["sarsil", "sarsil-yan"],
        seconds: 0.55,
        keys: &[
            (
                0.2,
                &[
                    (DROP, 0.08),
                    (ASIDE, 0.13),
                    (ROLL, 15.0),
                    (TURN, -14.0),
                    (LOOK, -10.0),
                    (NOD, 8.0),
                    (LEAN, 3.0),
                    (r(SWING), 10.0),
                    (r(SIDE), 40.0),
                    (r(ELBOW), 25.0),
                    (l(SWING), 24.0),
                    (l(SIDE), 16.0),
                    (l(ELBOW), 48.0),
                    (R_OUT, 0.0),
                ],
            ),
            (
                0.55,
                &[(ROLL, -4.0), (ASIDE, 0.03), (TURN, -3.0), (LOOK, 0.0)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // In the face.
        names: &["sarsil", "sarsil-kafa"],
        seconds: 0.65,
        keys: &[
            (
                0.14,
                &[
                    (DROP, 0.05),
                    (FWD, -0.1),
                    (LEAN, -13.0),
                    (NOD, -42.0),
                    (TURN, 9.0),
                    (LOOK, 12.0),
                    (r(SWING), 20.0),
                    (r(SIDE), 20.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 16.0),
                    (l(SIDE), 24.0),
                    (l(ELBOW), 26.0),
                ],
            ),
            (
                0.42,
                &[
                    (LEAN, 5.0),
                    (NOD, 16.0),
                    (LOOK, 4.0),
                    (TURN, 3.0),
                    (FWD, -0.04),
                    (r(SWING), 58.0),
                    (r(OUT), -22.0),
                    (r(ELBOW), 112.0),
                    (r(SIDE), 0.0),
                ],
            ),
            (0.7, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // On the back of the head.
        names: &["sarsil", "sarsil-kafa-arka"],
        seconds: 0.65,
        keys: &[
            (
                0.14,
                &[
                    (DROP, 0.06),
                    (FWD, 0.12),
                    (LEAN, 20.0),
                    (NOD, 38.0),
                    (TURN, -6.0),
                    (r(SWING), -18.0),
                    (r(SIDE), 22.0),
                    (r(ELBOW), 24.0),
                    (l(SWING), -14.0),
                    (l(SIDE), 26.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (
                0.45,
                &[
                    (LEAN, 12.0),
                    (NOD, 22.0),
                    (FWD, 0.06),
                    (r(SWING), 20.0),
                    (l(SWING), 16.0),
                    (r(ELBOW), 35.0),
                    (l(ELBOW), 35.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // On the side of the head, from the left.
        names: &["sarsil", "sarsil-kafa-yan"],
        seconds: 0.65,
        keys: &[
            (
                0.14,
                &[
                    (DROP, 0.05),
                    (ASIDE, 0.09),
                    (ROLL, 12.0),
                    (TURN, -20.0),
                    (LOOK, -38.0),
                    (NOD, 10.0),
                    (r(SWING), 6.0),
                    (r(SIDE), 36.0),
                    (r(ELBOW), 22.0),
                    (l(SWING), 18.0),
                    (l(SIDE), 14.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (
                0.45,
                &[
                    (ROLL, 3.0),
                    (ASIDE, 0.03),
                    (TURN, -6.0),
                    (LOOK, -12.0),
                    (NOD, 14.0),
                    (l(SWING), 56.0),
                    (l(OUT), -20.0),
                    (l(ELBOW), 112.0),
                    (l(SIDE), 0.0),
                ],
            ),
            (0.72, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // In the belly: doubles over, arms across it.
        names: &["sarsil", "sarsil-karin"],
        seconds: 1.0,
        held: Some((0.3, 0.66)),
        keys: &[
            (
                0.18,
                &[
                    (DROP, 0.16),
                    (FWD, -0.14),
                    (LEAN, 34.0),
                    (NOD, -16.0),
                    (r(SWING), 30.0),
                    (r(OUT), -34.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), 26.0),
                    (l(OUT), -34.0),
                    (l(ELBOW), 98.0),
                ],
            ),
            (0.4, &[(DROP, 0.2), (LEAN, 44.0), (NOD, 8.0)]),
            (0.66, &[(DROP, 0.15), (LEAN, 32.0), (NOD, 2.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // In the right leg: it gives way.
        names: &["sarsil", "sarsil-bacak"],
        seconds: 0.8,
        keys: &[
            (
                0.22,
                &[
                    (DROP, 0.24),
                    (FWD, 0.02),
                    (ROLL, 13.0),
                    (ASIDE, 0.06),
                    (LEAN, 22.0),
                    (TURN, -12.0),
                    (NOD, -8.0),
                    (r(SWING), 34.0),
                    (r(SIDE), 6.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), -12.0),
                    (l(SIDE), 52.0),
                    (l(ELBOW), 25.0),
                ],
            ),
            (
                0.5,
                &[(DROP, 0.18), (ROLL, 8.0), (LEAN, 16.0), (l(SIDE), 35.0)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // In the right shoulder: it is thrown back.
        names: &["sarsil", "sarsil-kol"],
        seconds: 0.6,
        keys: &[
            (
                0.17,
                &[
                    (DROP, 0.06),
                    (FWD, -0.07),
                    (LEAN, -9.0),
                    (TURN, -36.0),
                    (LOOK, 26.0),
                    (ROLL, 5.0),
                    (NOD, -6.0),
                    (r(SWING), -34.0),
                    (r(SIDE), 30.0),
                    (r(ELBOW), 32.0),
                    (l(SWING), 26.0),
                    (l(SIDE), 14.0),
                    (l(ELBOW), 42.0),
                ],
            ),
            (
                0.48,
                &[
                    (TURN, -12.0),
                    (LOOK, 8.0),
                    (LEAN, 8.0),
                    (NOD, 8.0),
                    (r(SWING), 14.0),
                    (r(SIDE), 4.0),
                    (r(ELBOW), 58.0),
                    (l(SWING), 40.0),
                    (l(OUT), -40.0),
                    (l(ELBOW), 92.0),
                    (l(SIDE), 0.0),
                ],
            ),
            (0.7, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // In the right shoulder from behind.
        names: &["sarsil", "sarsil-kol-arka"],
        seconds: 0.6,
        keys: &[
            (
                0.17,
                &[
                    (DROP, 0.06),
                    (FWD, 0.08),
                    (LEAN, 12.0),
                    (TURN, 34.0),
                    (LOOK, -24.0),
                    (NOD, -10.0),
                    (r(SWING), 30.0),
                    (r(SIDE), 24.0),
                    (r(ELBOW), 25.0),
                    (l(SWING), -24.0),
                    (l(SIDE), 18.0),
                    (l(ELBOW), 26.0),
                ],
            ),
            (
                0.5,
                &[
                    (TURN, 9.0),
                    (LOOK, -5.0),
                    (LEAN, 5.0),
                    (r(SWING), 10.0),
                    (r(SIDE), 6.0),
                    (l(SWING), 0.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // From its seat it reaches out to someone by the door and pulls them in (`anim::hold`).
        names: &["iceri-cek", "pull-in"],
        seconds: 1.2,
        hits: Some(0.36),
        keys: &[
            (0.0, &[]),
            (
                0.3,
                &[
                    (LEAN, 6.0),
                    (r(SWING), 78.0),
                    (r(ELBOW), 18.0),
                    (l(SWING), 78.0),
                    (l(ELBOW), 18.0),
                ],
            ),
            (
                0.75,
                &[
                    (LEAN, -6.0),
                    (r(SWING), 46.0),
                    (r(ELBOW), 95.0),
                    (l(SWING), 46.0),
                    (l(ELBOW), 95.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Both hands against someone's chest.
        names: &["ittir", "shove"],
        seconds: 0.8,
        hits: Some(0.42),
        keys: &[
            (
                0.26,
                &[
                    (DROP, 0.08),
                    (LEAN, -3.0),
                    (r(SWING), 35.0),
                    (r(ELBOW), 110.0),
                    (l(SWING), 35.0),
                    (l(ELBOW), 110.0),
                ],
            ),
            (
                0.5,
                &[
                    (FWD, 0.18),
                    (LEAN, 18.0),
                    (NOD, -8.0),
                    (r(SWING), 105.0),
                    (r(ELBOW), 6.0),
                    (l(SWING), 105.0),
                    (l(ELBOW), 6.0),
                ],
            ),
            (0.6, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Takes someone by the shoulders, steps in and throws them on their back.
        names: &["yere-ser", "takedown"],
        seconds: 1.5,
        hits: Some(0.36),
        keys: &[
            (
                0.22,
                &[
                    (DROP, 0.08),
                    (FWD, 0.06),
                    (LEAN, 8.0),
                    (r(SWING), 75.0),
                    (r(ELBOW), 35.0),
                    (l(SWING), 75.0),
                    (l(ELBOW), 35.0),
                ],
            ),
            (0.34, &[(R_FOOT, 0.22), (R_FOOT + 1, 0.16), (FWD, 0.12)]),
            (
                0.46,
                &[
                    (DROP, 0.2),
                    (FWD, 0.24),
                    (LEAN, 24.0),
                    (TURN, 8.0),
                    (R_FOOT, 0.42),
                    (R_FOOT + 1, 0.0),
                ],
            ),
            (
                0.58,
                &[
                    (DROP, 0.36),
                    (LEAN, 36.0),
                    (NOD, -10.0),
                    (r(SWING), 70.0),
                    (r(ELBOW), 8.0),
                    (l(SWING), 70.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (0.68, &[]),
            (
                0.86,
                &[
                    (DROP, 0.08),
                    (FWD, 0.1),
                    (LEAN, 8.0),
                    (R_FOOT, 0.2),
                    (R_FOOT + 1, 0.14),
                    (r(SWING), 15.0),
                    (l(SWING), 15.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Out of the way of a blow, leaning back.
        names: &["siyril", "evade", "sway"],
        seconds: 0.8,
        held: Some((0.32, 0.55)),
        keys: &[
            (
                0.32,
                &[
                    (DROP, 0.14),
                    (FWD, -0.2),
                    (LEAN, -26.0),
                    (TURN, 16.0),
                    (LOOK, -14.0),
                    (NOD, 8.0),
                    (r(SWING), 45.0),
                    (r(SIDE), 12.0),
                    (r(ELBOW), 85.0),
                    (l(SWING), 45.0),
                    (l(SIDE), 12.0),
                    (l(ELBOW), 85.0),
                ],
            ),
            (0.55, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Thrown off balance: a few quick steps back, arms out.
        names: &["sendele", "stagger", "stumble"],
        seconds: 0.5,
        loops: true,
        steps: Some(Steps {
            way: Way::Back,
            stride: 0.5,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.1),
                    (LEAN, -14.0),
                    (NOD, 12.0),
                    (r(SWING), 55.0),
                    (r(SIDE), 38.0),
                    (r(ELBOW), 35.0),
                    (l(SWING), 35.0),
                    (l(SIDE), 45.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.5, &[(LEAN, -10.0), (r(SWING), 35.0), (l(SWING), 55.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["ol", "die", "dus", "death", "fall"],
        seconds: 1.4,
        keys: &[
            (
                0.16,
                &[
                    (DROP, 0.1),
                    (LEAN, -12.0),
                    (NOD, -15.0),
                    (r(SWING), 30.0),
                    (r(SIDE), 20.0),
                    (r(ELBOW), 35.0),
                    (l(SWING), 40.0),
                    (l(SIDE), 25.0),
                    (l(ELBOW), 25.0),
                ],
            ),
            (
                0.4,
                &[
                    (DROP, 0.5),
                    (FWD, -0.2),
                    (LEAN, -38.0),
                    (NOD, 15.0),
                    (LOOSE, 0.0),
                ],
            ),
            (
                0.62,
                &[
                    (LEAN, -88.0),
                    (FWD, -0.45),
                    (LOOSE, 1.0),
                    (TUCK, 0.12),
                    (r(SWING), 10.0),
                    (r(SIDE), 60.0),
                    (l(SWING), 15.0),
                    (l(SIDE), 50.0),
                ],
            ),
            (0.7, &[(LEAN, -84.0), (NOD, 5.0)]),
            (
                0.82,
                &[
                    (LEAN, -90.0),
                    (NOD, 0.0),
                    (TUCK, 0.0),
                    (r(SWING), 0.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 0.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (1.0, &[(TURN, 14.0)]),
        ],
        ..STILL
    },
    Action {
        // Struck from behind: arches, its knees give, and it falls on its face.
        names: &["ol", "ol-arka"],
        seconds: 1.5,
        keys: &[
            (
                0.13,
                &[
                    (DROP, 0.06),
                    (FWD, 0.12),
                    (LEAN, -14.0),
                    (NOD, -26.0),
                    (TURN, -8.0),
                    (r(SWING), -30.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), -24.0),
                    (l(SIDE), 40.0),
                    (l(ELBOW), 45.0),
                ],
            ),
            (
                0.36,
                &[
                    (DROP, 0.42),
                    (FWD, 0.22),
                    (LEAN, 24.0),
                    (NOD, -4.0),
                    (r(SWING), 20.0),
                    (r(SIDE), 30.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 32.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (
                0.46,
                &[
                    (DROP, 0.55),
                    (FWD, 0.32),
                    (LEAN, 52.0),
                    (LOOSE, 0.5),
                    (r(SWING), 75.0),
                    (l(SWING), 85.0),
                ],
            ),
            (
                0.62,
                &[
                    (LEAN, 90.0),
                    (FWD, 0.5),
                    (LOOSE, 1.0),
                    (TUCK, 0.1),
                    (NOD, -14.0),
                    (TURN, 0.0),
                    (r(SWING), 118.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 128.0),
                    (l(SIDE), 26.0),
                    (l(ELBOW), 55.0),
                ],
            ),
            (
                0.7,
                &[
                    (LEAN, 86.0),
                    (NOD, -6.0),
                    (r(SWING), 140.0),
                    (l(SWING), 146.0),
                ],
            ),
            (
                0.84,
                &[
                    (LEAN, 90.0),
                    (NOD, 0.0),
                    (TUCK, 0.0),
                    (LOOK, 48.0),
                    (r(SWING), 168.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 158.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Struck on the left: down on its right side.
        names: &["ol", "ol-yan"],
        seconds: 1.5,
        keys: &[
            (
                0.14,
                &[
                    (DROP, 0.1),
                    (ASIDE, 0.12),
                    (ROLL, 14.0),
                    (TURN, -10.0),
                    (NOD, 6.0),
                    (r(SWING), 14.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 24.0),
                    (l(SIDE), 20.0),
                    (l(ELBOW), 50.0),
                    (R_OUT, 0.12),
                ],
            ),
            (
                0.38,
                &[
                    (DROP, 0.48),
                    (ASIDE, 0.34),
                    (ROLL, 36.0),
                    (LEAN, 12.0),
                    (NOD, 14.0),
                    (LOOSE, 0.0),
                    (R_OUT, 0.14),
                    (r(SWING), 40.0),
                    (r(SIDE), 30.0),
                    (r(ELBOW), 50.0),
                    (l(SWING), 34.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 60.0),
                ],
            ),
            (
                0.6,
                &[
                    (ROLL, 90.0),
                    (ASIDE, 0.6),
                    (LEAN, 8.0),
                    (LOOSE, 1.0),
                    (TUCK, 0.18),
                    (TURN, 0.0),
                    (NOD, 10.0),
                    (r(SWING), 88.0),
                    (r(SIDE), -4.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 38.0),
                    (l(SIDE), -6.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (0.69, &[(ROLL, 86.0)]),
            (
                0.82,
                &[(ROLL, 90.0), (TUCK, 0.14), (NOD, 14.0), (R_OUT, 0.0)],
            ),
            (1.0, &[(TURN, 8.0)]),
        ],
        ..STILL
    },
    Action {
        // In the head: gone at once, straight back like a plank, then limp.
        names: &["ol", "ol-kafa"],
        seconds: 1.2,
        keys: &[
            (
                0.1,
                &[
                    (NOD, -40.0),
                    (LEAN, -8.0),
                    (FWD, -0.06),
                    (r(SWING), 8.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), 8.0),
                    (l(SIDE), 12.0),
                    (l(ELBOW), 12.0),
                ],
            ),
            (
                0.3,
                &[
                    (LEAN, -30.0),
                    (FWD, -0.36),
                    (DROP, 0.12),
                    (LOOSE, 1.0),
                    (NOD, -20.0),
                    (r(SWING), -6.0),
                    (r(SIDE), 16.0),
                    (l(SWING), -8.0),
                    (l(SIDE), 18.0),
                ],
            ),
            (
                0.56,
                &[
                    (LEAN, -90.0),
                    (FWD, -0.62),
                    (DROP, 0.5),
                    (NOD, 8.0),
                    (r(SWING), 4.0),
                    (r(SIDE), 44.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 6.0),
                    (l(SIDE), 38.0),
                    (l(ELBOW), 26.0),
                ],
            ),
            (0.64, &[(LEAN, -85.0), (NOD, -6.0), (r(SIDE), 50.0)]),
            (
                0.76,
                &[
                    (LEAN, -90.0),
                    (NOD, 0.0),
                    (LOOK, 12.0),
                    (r(SWING), 0.0),
                    (r(SIDE), 56.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 0.0),
                    (l(SIDE), 48.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (1.0, &[(TURN, 6.0)]),
        ],
        ..STILL
    },
    Action {
        // In the belly: holds it, down on its knees, over onto its side.
        names: &["ol", "ol-karin"],
        seconds: 2.6,
        keys: &[
            (
                0.1,
                &[
                    (DROP, 0.16),
                    (FWD, -0.1),
                    (LEAN, 34.0),
                    (NOD, -10.0),
                    (r(SWING), 30.0),
                    (r(OUT), -34.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), 26.0),
                    (l(OUT), -34.0),
                    (l(ELBOW), 98.0),
                ],
            ),
            (
                0.28,
                &[
                    (DROP, 0.46),
                    (FWD, -0.04),
                    (LEAN, 40.0),
                    (NOD, 4.0),
                    (R_FOOT, -0.5),
                    (L_FOOT, -0.42),
                    (R_FOOT + 1, 0.06),
                    (L_FOOT + 1, 0.06),
                ],
            ),
            (0.36, &[(DROP, 0.5), (LEAN, 34.0)]),
            (0.5, &[(LEAN, 26.0), (NOD, 16.0), (ROLL, 3.0)]),
            (
                0.62,
                &[(ROLL, 34.0), (ASIDE, 0.2), (LEAN, 34.0), (LOOSE, 0.5)],
            ),
            (
                0.76,
                &[
                    (ROLL, 90.0),
                    (ASIDE, 0.5),
                    (LEAN, 22.0),
                    (LOOSE, 1.0),
                    (TUCK, 0.4),
                    (FWD, 0.05),
                    (NOD, 22.0),
                    (r(SWING), 38.0),
                    (l(SWING), 34.0),
                ],
            ),
            (0.82, &[(ROLL, 86.0)]),
            (
                0.9,
                &[
                    (ROLL, 90.0),
                    (TUCK, 0.34),
                    (R_FOOT, 0.0),
                    (L_FOOT, 0.0),
                    (R_FOOT + 1, 0.0),
                    (L_FOOT + 1, 0.0),
                ],
            ),
            (1.0, &[(TURN, 8.0)]),
        ],
        ..STILL
    },
    Action {
        // Down on its knees, sways there, then falls on its face.
        names: &["ol", "ol-diz"],
        seconds: 2.6,
        keys: &[
            (
                0.1,
                &[
                    (DROP, 0.12),
                    (LEAN, -8.0),
                    (NOD, -12.0),
                    (r(SWING), 14.0),
                    (r(SIDE), 16.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 16.0),
                    (l(SIDE), 18.0),
                    (l(ELBOW), 18.0),
                ],
            ),
            (
                0.3,
                &[
                    (DROP, 0.5),
                    (FWD, 0.04),
                    (LEAN, 8.0),
                    (NOD, 10.0),
                    (R_FOOT, -0.46),
                    (L_FOOT, -0.46),
                    (R_FOOT + 1, 0.06),
                    (L_FOOT + 1, 0.06),
                    (r(SWING), 10.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 10.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 12.0),
                ],
            ),
            (0.36, &[(DROP, 0.47), (LEAN, 12.0)]),
            (0.52, &[(LEAN, 3.0), (NOD, 22.0), (ROLL, -3.0)]),
            (0.62, &[(LEAN, 18.0), (NOD, 18.0), (ROLL, 0.0)]),
            (
                0.78,
                &[
                    (LEAN, 90.0),
                    (FWD, 0.5),
                    (LOOSE, 1.0),
                    (NOD, -10.0),
                    (r(SWING), 4.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 8.0),
                    (l(SWING), 2.0),
                    (l(SIDE), 30.0),
                    (l(ELBOW), 10.0),
                    (TUCK, 0.06),
                ],
            ),
            (0.83, &[(LEAN, 86.0)]),
            (
                0.92,
                &[
                    (LEAN, 90.0),
                    (TUCK, 0.0),
                    (NOD, 0.0),
                    (LOOK, -44.0),
                    (R_FOOT, 0.0),
                    (L_FOOT, 0.0),
                    (R_FOOT + 1, 0.0),
                    (L_FOOT + 1, 0.0),
                    (r(SWING), -6.0),
                    (l(SWING), -6.0),
                    (r(ELBOW), 4.0),
                    (l(ELBOW), 4.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Thrown off its feet, as by a blast: through the air, onto its back, and slides.
        names: &["ol", "ol-savrul"],
        seconds: 1.6,
        keys: &[
            (
                0.08,
                &[
                    (DROP, 0.1),
                    (FWD, -0.12),
                    (LEAN, -14.0),
                    (NOD, 18.0),
                    (r(SWING), 60.0),
                    (r(SIDE), 36.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 66.0),
                    (l(SIDE), 32.0),
                    (l(ELBOW), 25.0),
                ],
            ),
            (
                0.2,
                &[
                    (FWD, -0.7),
                    (LEAN, -36.0),
                    (HOVER, 0.42),
                    (LOOSE, 1.0),
                    (TUCK, 0.2),
                    (DROP, 0.0),
                    (NOD, 26.0),
                    (r(SWING), 86.0),
                    (r(SIDE), 44.0),
                    (l(SWING), 94.0),
                    (l(SIDE), 40.0),
                ],
            ),
            (
                0.36,
                &[
                    (FWD, -1.45),
                    (LEAN, -72.0),
                    (HOVER, 0.34),
                    (TUCK, 0.26),
                    (r(SWING), 70.0),
                    (l(SWING), 80.0),
                ],
            ),
            (
                0.48,
                &[
                    (FWD, -1.9),
                    (LEAN, -92.0),
                    (HOVER, 0.0),
                    (TUCK, 0.14),
                    (NOD, 4.0),
                    (r(SWING), 30.0),
                    (r(SIDE), 70.0),
                    (l(SWING), 34.0),
                    (l(SIDE), 64.0),
                ],
            ),
            (
                0.56,
                &[(FWD, -2.1), (LEAN, -86.0), (HOVER, 0.03), (NOD, -8.0)],
            ),
            (
                0.66,
                &[
                    (FWD, -2.25),
                    (LEAN, -90.0),
                    (HOVER, 0.0),
                    (TUCK, 0.05),
                    (NOD, 0.0),
                    (r(SWING), 6.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), 8.0),
                    (l(ELBOW), 18.0),
                ],
            ),
            (0.84, &[(FWD, -2.35), (TUCK, 0.0), (TURN, 12.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Lying low already: a jolt, then it goes limp on its face.
        names: &["ol", "ol-yatan"],
        seconds: 0.9,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.6),
                    (FWD, 0.42),
                    (LEAN, 76.0),
                    (LOOSE, 1.0),
                    (NOD, -60.0),
                    (BACK, 9.0),
                    (r(SWING), 110.0),
                    (r(ELBOW), 54.0),
                    (l(SWING), 110.0),
                    (l(ELBOW), 54.0),
                    (r(SIDE), 18.0),
                    (l(SIDE), 18.0),
                ],
            ),
            (0.22, &[(LEAN, 72.0), (NOD, -72.0), (TURN, -6.0)]),
            (
                0.7,
                &[
                    (DROP, 0.5),
                    (FWD, 0.5),
                    (LEAN, 90.0),
                    (NOD, 0.0),
                    (LOOK, 40.0),
                    (TURN, 0.0),
                    (BACK, 0.0),
                    (r(SWING), 168.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 158.0),
                    (l(ELBOW), 50.0),
                    (r(SIDE), 34.0),
                    (l(SIDE), 26.0),
                ],
            ),
            (1.0, &[(LOOK, 48.0)]),
        ],
        ..STILL
    },
    Action {
        // Dies on its seat: jerks, then slumps forward over its knees.
        names: &["ol", "ol-oturan"],
        seconds: 1.4,
        sits: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 1.0),
                    (LEAN, 3.0),
                    (GRIP, 1.0),
                    (r(SWING), 45.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 45.0),
                    (l(ELBOW), 40.0),
                    (r(SIDE), 0.0),
                    (l(SIDE), 0.0),
                ],
            ),
            (
                0.16,
                &[
                    (LEAN, -9.0),
                    (NOD, -22.0),
                    (GRIP, 0.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 34.0),
                    (l(ELBOW), 34.0),
                    (r(SIDE), 14.0),
                    (l(SIDE), 14.0),
                ],
            ),
            (
                0.62,
                &[
                    (LEAN, 47.0),
                    (NOD, 34.0),
                    (r(SWING), 52.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 46.0),
                    (l(ELBOW), 16.0),
                    (r(SIDE), 6.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (0.78, &[(LEAN, 42.0)]),
            (1.0, &[(LEAN, 45.0), (LOOK, 10.0)]),
        ],
        ..STILL
    },
    Action {
        // The same, over to its right side.
        names: &["ol", "ol-oturan-yan"],
        seconds: 1.4,
        sits: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 1.0),
                    (LEAN, 3.0),
                    (GRIP, 1.0),
                    (r(SWING), 45.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 45.0),
                    (l(ELBOW), 40.0),
                    (r(SIDE), 0.0),
                    (l(SIDE), 0.0),
                ],
            ),
            (
                0.14,
                &[
                    (LEAN, 2.0),
                    (ROLL, 9.0),
                    (NOD, -8.0),
                    (GRIP, 0.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 34.0),
                    (l(ELBOW), 34.0),
                    (r(SIDE), 14.0),
                    (l(SIDE), 14.0),
                ],
            ),
            (
                0.62,
                &[
                    (LEAN, 26.0),
                    (ROLL, 34.0),
                    (NOD, 30.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 30.0),
                    (l(ELBOW), 14.0),
                    (r(SIDE), 4.0),
                    (l(SIDE), 2.0),
                ],
            ),
            (0.78, &[(ROLL, 30.0)]),
            (1.0, &[(ROLL, 32.0), (LOOK, 12.0)]),
        ],
        ..STILL
    },
    Action {
        names: &["comel", "crouch", "duck", "egil"],
        seconds: 1.5,
        held: Some((0.22, 0.75)),
        keys: &[
            (
                0.22,
                &[
                    (DROP, 0.45),
                    (FWD, -0.08),
                    (LEAN, 24.0),
                    (NOD, -14.0),
                    (r(SWING), 35.0),
                    (r(ELBOW), 55.0),
                    (l(SWING), 35.0),
                    (l(ELBOW), 55.0),
                ],
            ),
            (0.75, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["atla", "leap", "sicra"],
        seconds: 1.0,
        travel: Some(0.0),
        air: Some((0.34, 0.7)),
        keys: &[
            (
                0.2,
                &[
                    (DROP, 0.32),
                    (LEAN, 24.0),
                    (NOD, -12.0),
                    (r(SWING), -45.0),
                    (r(ELBOW), 15.0),
                    (l(SWING), -45.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (
                0.34,
                &[
                    (DROP, 0.0),
                    (LEAN, 6.0),
                    (NOD, 0.0),
                    (r(SWING), 120.0),
                    (l(SWING), 120.0),
                ],
            ),
            (
                0.52,
                &[
                    (R_FOOT, 0.18),
                    (R_FOOT + 1, 0.34),
                    (L_FOOT, 0.05),
                    (L_FOOT + 1, 0.28),
                    (LEAN, 10.0),
                    (r(SWING), 80.0),
                    (r(SIDE), 25.0),
                    (l(SWING), 80.0),
                    (l(SIDE), 25.0),
                ],
            ),
            (
                0.7,
                &[
                    (R_FOOT, 0.0),
                    (R_FOOT + 1, 0.0),
                    (L_FOOT, 0.0),
                    (L_FOOT + 1, 0.0),
                    (DROP, 0.06),
                ],
            ),
            (
                0.8,
                &[
                    (DROP, 0.34),
                    (LEAN, 26.0),
                    (NOD, -12.0),
                    (r(SWING), 25.0),
                    (l(SWING), 25.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Over a wall, hands on top of it (its hips and feet: see `wall`).
        names: &["as", "vault"],
        seconds: 1.4,
        walls: true,
        keys: &[
            (
                0.16,
                &[
                    (LEAN, 34.0),
                    (NOD, -14.0),
                    (r(SWING), 60.0),
                    (l(SWING), 60.0),
                    (r(ELBOW), 30.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.45, &[(LEAN, 68.0), (NOD, -34.0)]),
            (
                0.6,
                &[
                    (LEAN, 34.0),
                    (NOD, -14.0),
                    (r(SWING), 55.0),
                    (r(SIDE), 40.0),
                    (l(SWING), 55.0),
                    (l(SIDE), 40.0),
                ],
            ),
            (0.74, &[(LEAN, 14.0), (NOD, 0.0)]),
            (
                0.84,
                &[
                    (LEAN, 28.0),
                    (NOD, -10.0),
                    (r(SWING), 30.0),
                    (r(SIDE), 18.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 18.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Up onto it, and stands there.
        names: &["cik", "climb-onto", "climb-up", "mount"],
        seconds: 1.8,
        walls: true,
        keys: &[
            (
                0.15,
                &[
                    (LEAN, 32.0),
                    (NOD, -20.0),
                    (r(SWING), 60.0),
                    (l(SWING), 60.0),
                    (r(ELBOW), 30.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.47, &[(LEAN, 56.0), (NOD, -28.0)]),
            (0.64, &[(LEAN, 50.0), (NOD, -18.0)]),
            (
                0.86,
                &[
                    (LEAN, 10.0),
                    (NOD, 0.0),
                    (r(SWING), 12.0),
                    (l(SWING), 12.0),
                    (r(ELBOW), 14.0),
                    (l(ELBOW), 14.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Jumps for the edge of a high wall and hangs from it (see `wall`).
        names: &["asil", "hang"],
        seconds: 1.2,
        walls: true,
        keys: &[(1.0, &[])],
        ..STILL
    },
    Action {
        // Hangs there.
        names: &["asili", "hanging"],
        seconds: 3.0,
        loops: true,
        walls: true,
        keys: &[(1.0, &[])],
        ..STILL
    },
    Action {
        // Along the edge, hand over hand (`yanla duvar 2`).
        names: &["asili-yanla", "shimmy"],
        seconds: 1.2,
        loops: true,
        steps: Some(Steps {
            way: Way::Side,
            stride: 0.55,
        }),
        walls: true,
        keys: &[(1.0, &[])],
        ..STILL
    },
    Action {
        // Lets go and lands.
        names: &["in", "let-go", "drop-off"],
        seconds: 1.0,
        walls: true,
        keys: &[
            (0.2, &[(r(SWING), 120.0), (l(SWING), 120.0)]),
            (
                0.56,
                &[
                    (r(SWING), 30.0),
                    (r(SIDE), 20.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 20.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Shakes hands with another figure (see `anim::hold::meet`).
        names: &["el-sik", "shake-hands", "handshake"],
        seconds: 2.0,
        keys: &[(0.3, &[(LEAN, 7.0), (NOD, 4.0)]), (0.7, &[]), (1.0, &[])],
        ..STILL
    },
    Action {
        // High five.
        names: &["cak", "high-five"],
        seconds: 1.0,
        keys: &[
            (0.25, &[(DROP, 0.05), (LEAN, -6.0), (TURN, -14.0)]),
            (0.45, &[(DROP, 0.0), (LEAN, 8.0), (TURN, 12.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Helps another figure up from the ground.
        names: &["kaldir", "help-up"],
        seconds: 2.4,
        keys: &[
            (
                0.28,
                &[
                    (DROP, 0.5),
                    (LEAN, 38.0),
                    (NOD, -8.0),
                    (r(SWING), 62.0),
                    (r(ELBOW), 8.0),
                ],
            ),
            (0.5, &[]),
            (
                0.8,
                &[
                    (DROP, 0.08),
                    (FWD, -0.04),
                    (LEAN, 4.0),
                    (NOD, 6.0),
                    (r(SWING), 45.0),
                    (r(ELBOW), 30.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Down on one hip, feet first, and up again.
        names: &["kay", "slide"],
        seconds: 1.1,
        travel: Some(3.2),
        slides: true,
        keys: &[
            (
                0.22,
                &[
                    (DROP, 0.8),
                    (FWD, -0.12),
                    (LEAN, -60.0),
                    (NOD, 46.0),
                    (R_FOOT, 0.8),
                    (R_FOOT + 1, 0.04),
                    (L_FOOT, 0.2),
                    (L_FOOT + 1, 0.04),
                    (r(SWING), 35.0),
                    (r(SIDE), 28.0),
                    (r(ELBOW), 45.0),
                    (l(SWING), -20.0),
                    (l(SIDE), 26.0),
                    (l(ELBOW), 18.0),
                ],
            ),
            (0.66, &[]),
            (
                0.84,
                &[
                    (DROP, 0.42),
                    (FWD, 0.1),
                    (LEAN, 30.0),
                    (NOD, -8.0),
                    (R_FOOT, 0.35),
                    (R_FOOT + 1, 0.0),
                    (L_FOOT, -0.15),
                    (L_FOOT + 1, 0.0),
                    (r(SIDE), 8.0),
                    (l(SWING), 20.0),
                    (l(SIDE), 8.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["yuvarlan", "roll", "dodge"],
        seconds: 0.9,
        travel: Some(2.2),
        keys: &[
            (
                0.16,
                &[
                    (DROP, 0.5),
                    (FWD, 0.1),
                    (LEAN, 50.0),
                    (NOD, 35.0),
                    (r(SWING), 80.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 80.0),
                    (l(ELBOW), 70.0),
                ],
            ),
            (
                0.32,
                &[(LEAN, 115.0), (LOOSE, 1.0), (TUCK, 0.55), (NOD, 45.0)],
            ),
            (0.66, &[(LEAN, 290.0), (TUCK, 0.55)]),
            (
                0.82,
                &[
                    (LEAN, 378.0),
                    (DROP, 0.45),
                    (FWD, -0.05),
                    (LOOSE, 0.0),
                    (NOD, 0.0),
                    (r(SWING), 40.0),
                    (l(SWING), 40.0),
                ],
            ),
            (1.0, &[(LEAN, 360.0)]),
        ],
        ..STILL
    },
    Action {
        names: &["selamla", "wave", "greet", "el-salla"],
        seconds: 1.8,
        keys: &[
            (
                0.2,
                &[
                    (r(SWING), 85.0),
                    (r(OUT), 45.0),
                    (r(ELBOW), 100.0),
                    (LOOK, 8.0),
                    (DROP, 0.015),
                ],
            ),
            (0.32, &[(r(SIDE), 24.0)]),
            (0.44, &[(r(SIDE), -20.0)]),
            (0.56, &[(r(SIDE), 24.0)]),
            (0.68, &[(r(SIDE), -20.0)]),
            (0.8, &[(r(SIDE), 0.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Hands that go along with what is said.
        names: &["anlat", "explain", "gesture"],
        seconds: 3.2,
        again: Some((0.2, 0.8)),
        keys: &[
            (
                0.2,
                &[
                    (LEAN, 3.0),
                    (r(SWING), 24.0),
                    (r(SIDE), 8.0),
                    (r(OUT), -8.0),
                    (r(ELBOW), 82.0),
                    (l(SWING), 8.0),
                    (l(ELBOW), 28.0),
                ],
            ),
            (0.29, &[(r(ELBOW), 60.0), (NOD, 6.0)]),
            (0.37, &[(r(ELBOW), 84.0), (NOD, 0.0), (r(OUT), 4.0)]),
            (
                0.5,
                &[
                    (TURN, 5.0),
                    (r(OUT), 36.0),
                    (r(ELBOW), 74.0),
                    (l(SWING), 24.0),
                    (l(SIDE), 8.0),
                    (l(OUT), 30.0),
                    (l(ELBOW), 78.0),
                ],
            ),
            (0.59, &[(r(ELBOW), 58.0), (l(ELBOW), 62.0), (NOD, 7.0)]),
            (
                0.67,
                &[
                    (TURN, -3.0),
                    (r(ELBOW), 80.0),
                    (r(OUT), 12.0),
                    (l(ELBOW), 80.0),
                    (l(OUT), 6.0),
                    (NOD, 0.0),
                ],
            ),
            (
                0.8,
                &[
                    (TURN, 0.0),
                    (r(OUT), -8.0),
                    (r(ELBOW), 82.0),
                    (l(SWING), 8.0),
                    (l(SIDE), 0.0),
                    (l(OUT), 0.0),
                    (l(ELBOW), 28.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["evet", "yes", "nod"],
        seconds: 1.0,
        keys: &[
            (0.2, &[(NOD, 15.0)]),
            (0.42, &[(NOD, -3.0)]),
            (0.62, &[(NOD, 13.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["hayir", "no", "shake-head"],
        seconds: 1.2,
        keys: &[
            (0.17, &[(LOOK, 28.0)]),
            (0.4, &[(LOOK, -28.0)]),
            (0.63, &[(LOOK, 23.0)]),
            (0.83, &[(LOOK, -8.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Who knows?
        names: &["omuz-silk", "shrug"],
        seconds: 1.4,
        held: Some((0.4, 0.6)),
        keys: &[
            (
                0.3,
                &[
                    (LEAN, -3.0),
                    (NOD, -5.0),
                    (LOOK, 6.0),
                    (r(SWING), 16.0),
                    (r(SIDE), 20.0),
                    (r(OUT), 42.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), 16.0),
                    (l(SIDE), 20.0),
                    (l(OUT), 42.0),
                    (l(ELBOW), 92.0),
                ],
            ),
            (0.62, &[(r(ELBOW), 86.0), (l(ELBOW), 86.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["al", "pickup", "pick-up", "grab"],
        seconds: 1.5,
        keys: &[
            (
                0.35,
                &[
                    (DROP, 0.5),
                    (FWD, -0.1),
                    (LEAN, 55.0),
                    (NOD, -10.0),
                    (r(SWING), 70.0),
                    (r(ELBOW), 5.0),
                    (l(SWING), 25.0),
                    (l(ELBOW), 60.0),
                ],
            ),
            (0.48, &[]),
            (
                0.74,
                &[
                    (DROP, 0.03),
                    (FWD, 0.0),
                    (LEAN, 4.0),
                    (NOD, 14.0),
                    (r(SWING), 45.0),
                    (r(ELBOW), 85.0),
                    (l(SWING), 0.0),
                    (l(ELBOW), 5.0),
                ],
            ),
            (0.84, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Both hands on something that shoots, held out in front.
        names: &["nisan-al", "take-aim", "nisanal"],
        seconds: 1.5,
        held: Some((0.2, 0.8)),
        keys: &[
            (
                0.2,
                &[
                    (DROP, 0.05),
                    (LEAN, 4.0),
                    (NOD, 3.0),
                    (r(SWING), 88.0),
                    (r(OUT), -14.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), 80.0),
                    (l(OUT), -36.0),
                    (l(ELBOW), 22.0),
                ],
            ),
            (0.8, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        names: &["ates", "shoot", "fire"],
        seconds: 0.9,
        // With more time it aims for longer, then shoots.
        held: Some((0.25, 0.29)),
        again: Some((0.3, 0.6)),
        keys: &[
            (
                0.24,
                &[
                    (DROP, 0.05),
                    (LEAN, 4.0),
                    (NOD, 3.0),
                    (r(SWING), 88.0),
                    (r(OUT), -14.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), 80.0),
                    (l(OUT), -36.0),
                    (l(ELBOW), 22.0),
                ],
            ),
            (0.3, &[]),
            (
                0.36,
                &[
                    (LEAN, -5.0),
                    (TURN, -5.0),
                    (r(SWING), 97.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 88.0),
                    (l(ELBOW), 31.0),
                ],
            ),
            (
                0.56,
                &[
                    (LEAN, 4.0),
                    (TURN, 0.0),
                    (r(SWING), 88.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), 80.0),
                    (l(ELBOW), 22.0),
                ],
            ),
            (0.7, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Walks backwards, hands ready.
        names: &["gerile", "back-up", "backpedal"],
        seconds: 0.9,
        loops: true,
        steps: Some(Steps {
            way: Way::Back,
            stride: 0.85,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.03),
                    (LEAN, 4.0),
                    (r(SWING), -8.0),
                    (r(ELBOW), 28.0),
                    (l(SWING), 14.0),
                    (l(ELBOW), 28.0),
                ],
            ),
            (0.5, &[(r(SWING), 14.0), (l(SWING), -8.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Side steps, facing ahead.
        names: &["yanla", "strafe", "sidestep"],
        seconds: 0.8,
        loops: true,
        steps: Some(Steps {
            way: Way::Side,
            stride: 0.7,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.06),
                    (LEAN, 6.0),
                    (r(SWING), 18.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 45.0),
                    (l(SWING), 18.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 45.0),
                ],
            ),
            (0.5, &[(DROP, 0.075)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Up a ladder or a wall: hands and feet take turns.
        names: &["tirman", "climb"],
        seconds: 1.1,
        loops: true,
        steps: Some(Steps {
            way: Way::Up,
            stride: 0.75,
        }),
        keys: &[
            (0.0, &[(LEAN, 5.0), (NOD, -18.0), (TURN, 5.0)]),
            (0.5, &[(TURN, -5.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Breaststroke.
        names: &["yuz", "swim"],
        seconds: 1.6,
        loops: true,
        floats: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 1.6,
        }),
        keys: &[
            (
                0.0,
                &[
                    (LEAN, 82.0),
                    (NOD, -30.0),
                    (LOOSE, 1.0),
                    (r(SWING), 172.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), 172.0),
                    (l(ELBOW), 4.0),
                ],
            ),
            (0.12, &[]),
            (
                0.36,
                &[
                    (LEAN, 74.0),
                    (NOD, -42.0),
                    (r(SWING), 120.0),
                    (r(SIDE), 55.0),
                    (r(ELBOW), 25.0),
                    (l(SWING), 120.0),
                    (l(SIDE), 55.0),
                    (l(ELBOW), 25.0),
                ],
            ),
            (
                0.54,
                &[
                    (LEAN, 70.0),
                    (TUCK, 0.22),
                    (r(SWING), 70.0),
                    (r(SIDE), 15.0),
                    (r(ELBOW), 110.0),
                    (l(SWING), 70.0),
                    (l(SIDE), 15.0),
                    (l(ELBOW), 110.0),
                ],
            ),
            (
                0.72,
                &[
                    (LEAN, 76.0),
                    (TUCK, 0.42),
                    (r(SWING), 140.0),
                    (r(SIDE), 4.0),
                    (r(ELBOW), 55.0),
                    (l(SWING), 140.0),
                    (l(SIDE), 4.0),
                    (l(ELBOW), 55.0),
                ],
            ),
            (
                0.86,
                &[
                    (LEAN, 82.0),
                    (NOD, -32.0),
                    (TUCK, 0.04),
                    (r(SWING), 170.0),
                    (r(ELBOW), 8.0),
                    (l(SWING), 170.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Front crawl: one arm over the water as the other pulls, the body rolling with them.
        names: &["kulac", "front-crawl", "serbest", "freestyle"],
        seconds: 1.6,
        loops: true,
        floats: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 2.0,
        }),
        // Both hands meet ahead between strokes, so it comes out of a dive or a breaststroke.
        keys: &[
            (
                0.0,
                &[
                    (LEAN, 84.0),
                    (NOD, -24.0),
                    (LOOSE, 1.0),
                    (TUCK, 0.04),
                    (ROLL, 0.0),
                    (r(SWING), 174.0),
                    (r(SIDE), 0.0),
                    (r(ELBOW), 6.0),
                    (l(SWING), 174.0),
                    (l(SIDE), 0.0),
                    (l(ELBOW), 6.0),
                ],
            ),
            (
                0.14,
                &[
                    (ROLL, 14.0),
                    (TUCK, 0.1),
                    (r(SWING), 92.0),
                    (r(ELBOW), 35.0),
                ],
            ),
            (
                0.28,
                &[
                    (ROLL, 22.0),
                    (TUCK, 0.04),
                    (r(SWING), 4.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 20.0),
                ],
            ),
            (
                0.4,
                &[
                    (ROLL, 8.0),
                    (TUCK, 0.1),
                    (r(SWING), 105.0),
                    (r(SIDE), 45.0),
                    (r(ELBOW), 75.0),
                ],
            ),
            (
                0.5,
                &[
                    (ROLL, 0.0),
                    (TUCK, 0.04),
                    (r(SWING), 174.0),
                    (r(SIDE), 0.0),
                    (r(ELBOW), 6.0),
                ],
            ),
            (
                0.64,
                &[
                    (ROLL, -14.0),
                    (TUCK, 0.1),
                    (l(SWING), 92.0),
                    (l(ELBOW), 35.0),
                ],
            ),
            (
                0.78,
                &[
                    (ROLL, -22.0),
                    (TUCK, 0.04),
                    (l(SWING), 4.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (
                0.9,
                &[
                    (ROLL, -8.0),
                    (TUCK, 0.1),
                    (l(SWING), 105.0),
                    (l(SIDE), 45.0),
                    (l(ELBOW), 75.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Treads water upright, head out: the legs pedal, the hands scull.
        names: &["su-bekle", "tread", "tread-water", "suda-bekle"],
        seconds: 1.6,
        loops: true,
        floats: true,
        // Stroke after stroke on the spot, as the swims do (so it comes out of one only once).
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.0,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.62),
                    (LOOSE, 1.0),
                    (LEAN, 8.0),
                    (NOD, -6.0),
                    (TUCK, 0.18),
                    (r(SWING), 30.0),
                    (r(SIDE), 42.0),
                    (r(OUT), 25.0),
                    (r(ELBOW), 60.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 42.0),
                    (l(OUT), 25.0),
                    (l(ELBOW), 60.0),
                ],
            ),
            (
                0.5,
                &[
                    (DROP, 0.58),
                    (TUCK, 0.28),
                    (r(OUT), -15.0),
                    (r(SIDE), 50.0),
                    (l(OUT), -15.0),
                    (l(SIDE), 50.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Head first into the water from the edge: crouches, springs out and down, and comes
        // flat at the end as it starts to swim (`dal (2,0,-0.7)`, then `yüz, devam`).
        names: &["dal", "dive"],
        seconds: 1.5,
        travel: Some(2.2),
        air: Some((0.3, 0.8)),
        floats: true,
        keys: &[
            (
                0.22,
                &[
                    (DROP, 0.26),
                    (LEAN, 38.0),
                    (NOD, 10.0),
                    (r(SWING), 150.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 150.0),
                    (l(ELBOW), 10.0),
                ],
            ),
            (
                0.34,
                &[
                    (DROP, 0.0),
                    (LEAN, 55.0),
                    (NOD, -10.0),
                    (LOOSE, 1.0),
                    (r(SWING), 178.0),
                    (r(ELBOW), 2.0),
                    (l(SWING), 178.0),
                    (l(ELBOW), 2.0),
                ],
            ),
            (0.62, &[(LEAN, 105.0), (NOD, -20.0)]),
            (
                1.0,
                &[
                    (LEAN, 82.0),
                    (NOD, -30.0),
                    (r(SWING), 172.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), 172.0),
                    (l(ELBOW), 4.0),
                ],
            ),
        ],
        ..STILL
    },
    Action {
        // Swims under the water: pulls both arms right down to its thighs, glides, kicks.
        names: &["su-alti", "underwater", "sualti", "su-altinda"],
        seconds: 2.0,
        loops: true,
        floats: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 1.5,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.72),
                    (LEAN, 84.0),
                    (NOD, -12.0),
                    (LOOSE, 1.0),
                    (TUCK, 0.06),
                    (r(SWING), 174.0),
                    (r(SIDE), 0.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), 174.0),
                    (l(SIDE), 0.0),
                    (l(ELBOW), 4.0),
                ],
            ),
            (
                0.22,
                &[
                    (r(SWING), 130.0),
                    (r(SIDE), 50.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 130.0),
                    (l(SIDE), 50.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (
                0.42,
                &[
                    (DROP, 0.76),
                    (r(SWING), 2.0),
                    (r(SIDE), 12.0),
                    (r(ELBOW), 8.0),
                    (l(SWING), 2.0),
                    (l(SIDE), 12.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (0.62, &[(TUCK, 0.06)]),
            (
                0.78,
                &[
                    (DROP, 0.72),
                    (TUCK, 0.34),
                    (r(SWING), 70.0),
                    (r(SIDE), 6.0),
                    (r(ELBOW), 130.0),
                    (l(SWING), 70.0),
                    (l(SIDE), 6.0),
                    (l(ELBOW), 130.0),
                ],
            ),
            (
                0.92,
                &[
                    (TUCK, 0.04),
                    (r(SWING), 160.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 160.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // In the water at the edge, forearms up on it, legs hanging.
        names: &["kenara-tutun", "hold-edge", "kenarda-bekle", "cling"],
        seconds: 2.4,
        loops: true,
        floats: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.0,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.6),
                    (LOOSE, 1.0),
                    (LEAN, 14.0),
                    (NOD, -4.0),
                    (TUCK, 0.08),
                    (r(SWING), 96.0),
                    (r(SIDE), 8.0),
                    (r(ELBOW), 88.0),
                    (l(SWING), 96.0),
                    (l(SIDE), 8.0),
                    (l(ELBOW), 88.0),
                ],
            ),
            (0.5, &[(DROP, 0.63), (TUCK, 0.16), (LEAN, 12.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Can't swim: bobs up and under, head back, arms slapping at the water.
        names: &["bogul", "drown", "bogulmak", "cirpin"],
        seconds: 1.2,
        loops: true,
        floats: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.0,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.66),
                    (LOOSE, 1.0),
                    (LEAN, -12.0),
                    (NOD, -34.0),
                    (TUCK, 0.3),
                    (r(SWING), 150.0),
                    (r(SIDE), 40.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 70.0),
                    (l(SIDE), 62.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (
                0.5,
                &[
                    (DROP, 0.8),
                    (TUCK, 0.12),
                    (NOD, -40.0),
                    (r(SWING), 70.0),
                    (r(SIDE), 62.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 150.0),
                    (l(SIDE), 40.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Tows someone through the water on its back, kicking, hands under the other's arms;
        // told as three moves (`lang::drag_along`).
        names: &["kurtar", "rescue"],
        seconds: 1.4,
        loops: true,
        floats: true,
        steps: Some(Steps {
            way: Way::Back,
            stride: 0.6,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (LOOSE, 1.0),
                    (LEAN, -42.0),
                    (NOD, 26.0),
                    (TUCK, 0.12),
                    (r(SWING), 46.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 46.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.5, &[(DROP, 0.53), (TUCK, 0.3), (LEAN, -38.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Leans back in the water behind the other's head and takes it under the arms.
        names: &["kurtar", "kurtar-tut"],
        seconds: 1.1,
        floats: true,
        keys: &[
            (
                0.5,
                &[
                    (DROP, 0.56),
                    (LOOSE, 1.0),
                    (LEAN, -14.0),
                    (NOD, 20.0),
                    (TUCK, 0.2),
                    (r(SWING), 70.0),
                    (r(SIDE), 14.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 70.0),
                    (l(SIDE), 14.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (
                1.0,
                &[
                    (DROP, 0.5),
                    (LEAN, -42.0),
                    (NOD, 26.0),
                    (TUCK, 0.12),
                    (r(SWING), 46.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 46.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 30.0),
                ],
            ),
        ],
        ..STILL
    },
    Action {
        // Lets go and treads water.
        names: &["kurtar", "kurtar-birak"],
        seconds: 1.0,
        floats: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (LOOSE, 1.0),
                    (LEAN, -42.0),
                    (NOD, 26.0),
                    (TUCK, 0.12),
                    (r(SWING), 46.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 46.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.45, &[(LEAN, -30.0), (r(SWING), 60.0), (l(SWING), 60.0)]),
            (
                1.0,
                &[
                    (DROP, 0.62),
                    (LEAN, 8.0),
                    (NOD, -6.0),
                    (TUCK, 0.18),
                    (r(SWING), 30.0),
                    (r(SIDE), 42.0),
                    (r(OUT), 25.0),
                    (r(ELBOW), 60.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 42.0),
                    (l(OUT), 25.0),
                    (l(ELBOW), 60.0),
                ],
            ),
        ],
        ..STILL
    },
    Action {
        // Towed on its back, face out of the water, arms and legs trailing.
        names: &["kurtaril", "rescued"],
        seconds: 1.4,
        loops: true,
        floats: true,
        steps: Some(Steps {
            way: Way::Back,
            stride: 0.6,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.08),
                    (LOOSE, 1.0),
                    (LEAN, -78.0),
                    (NOD, 8.0),
                    (TUCK, 0.04),
                    (r(SWING), 10.0),
                    (r(SIDE), 46.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 10.0),
                    (l(SIDE), 46.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (0.5, &[(ROLL, 3.0), (r(SIDE), 40.0), (l(SIDE), 52.0)]),
            (1.0, &[(ROLL, 0.0), (r(SIDE), 46.0), (l(SIDE), 46.0)]),
        ],
        ..STILL
    },
    Action {
        // Gives up the struggle as it is taken hold of, and tips back onto its back.
        names: &["kurtaril", "kurtaril-tut"],
        seconds: 1.1,
        floats: true,
        keys: &[
            (
                0.4,
                &[
                    (DROP, 0.6),
                    (LOOSE, 1.0),
                    (LEAN, -30.0),
                    (NOD, -20.0),
                    (TUCK, 0.2),
                    (r(SWING), 40.0),
                    (r(SIDE), 50.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 40.0),
                    (l(SIDE), 50.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (
                1.0,
                &[
                    (DROP, 0.08),
                    (LEAN, -78.0),
                    (NOD, 8.0),
                    (TUCK, 0.04),
                    (r(SWING), 10.0),
                    (r(SIDE), 46.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 10.0),
                    (l(SIDE), 46.0),
                    (l(ELBOW), 20.0),
                ],
            ),
        ],
        ..STILL
    },
    Action {
        // Let go, it floats there on its back.
        names: &["kurtaril", "kurtaril-birak"],
        seconds: 1.0,
        floats: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.08),
                    (LOOSE, 1.0),
                    (LEAN, -78.0),
                    (NOD, 8.0),
                    (TUCK, 0.04),
                    (r(SWING), 10.0),
                    (r(SIDE), 46.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 10.0),
                    (l(SIDE), 46.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (1.0, &[(LEAN, -82.0), (r(SIDE), 56.0), (l(SIDE), 56.0)]),
        ],
        ..STILL
    },
    Action {
        // Paddles a boat from its seat, a stroke on the right and one on the left; `kürek 3`
        // does that three times. The paddle is the user's own, fixed to its right forearm.
        names: &["kurek", "paddle", "kurek-cek", "row"],
        seconds: 2.2,
        again: Some((0.14, 0.92)),
        keys: &[
            (
                0.14,
                &[
                    (LEAN, 16.0),
                    (TURN, 22.0),
                    (NOD, -4.0),
                    (r(SWING), 56.0),
                    (r(SIDE), 24.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), 90.0),
                    (l(SIDE), 18.0),
                    (l(ELBOW), 72.0),
                ],
            ),
            (
                0.36,
                &[
                    (LEAN, 6.0),
                    (TURN, -10.0),
                    (r(SWING), 8.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 74.0),
                    (l(SWING), 84.0),
                    (l(SIDE), 12.0),
                    (l(ELBOW), 26.0),
                ],
            ),
            (
                0.53,
                &[
                    (LEAN, 16.0),
                    (TURN, -22.0),
                    (r(SWING), 90.0),
                    (r(SIDE), 18.0),
                    (r(ELBOW), 72.0),
                    (l(SWING), 56.0),
                    (l(SIDE), 24.0),
                    (l(ELBOW), 14.0),
                ],
            ),
            (
                0.75,
                &[
                    (LEAN, 6.0),
                    (TURN, 10.0),
                    (r(SWING), 84.0),
                    (r(SIDE), 12.0),
                    (r(ELBOW), 26.0),
                    (l(SWING), 8.0),
                    (l(SIDE), 34.0),
                    (l(ELBOW), 74.0),
                ],
            ),
            (
                0.92,
                &[
                    (LEAN, 16.0),
                    (TURN, 22.0),
                    (r(SWING), 56.0),
                    (r(SIDE), 24.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), 90.0),
                    (l(SIDE), 18.0),
                    (l(ELBOW), 72.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // From the driving seat: the reins flicked up and down on the animal's back, to go.
        names: &["dizgin-salla", "shake-reins", "dizgin-sallamak", "hayda"],
        seconds: 1.2,
        keys: &[
            (
                0.15,
                &[
                    (LEAN, 8.0),
                    (r(SWING), 38.0),
                    (r(ELBOW), 72.0),
                    (l(SWING), 38.0),
                    (l(ELBOW), 72.0),
                ],
            ),
            (
                0.3,
                &[
                    (LEAN, 4.0),
                    (NOD, -6.0),
                    (r(SWING), 64.0),
                    (r(ELBOW), 52.0),
                    (l(SWING), 64.0),
                    (l(ELBOW), 52.0),
                ],
            ),
            (
                0.45,
                &[
                    (LEAN, 12.0),
                    (NOD, 4.0),
                    (r(SWING), 34.0),
                    (r(ELBOW), 64.0),
                    (l(SWING), 34.0),
                    (l(ELBOW), 64.0),
                ],
            ),
            (
                0.6,
                &[
                    (LEAN, 4.0),
                    (NOD, -6.0),
                    (r(SWING), 64.0),
                    (r(ELBOW), 52.0),
                    (l(SWING), 64.0),
                    (l(ELBOW), 52.0),
                ],
            ),
            (
                0.75,
                &[
                    (LEAN, 12.0),
                    (NOD, 4.0),
                    (r(SWING), 34.0),
                    (r(ELBOW), 64.0),
                    (l(SWING), 34.0),
                    (l(ELBOW), 64.0),
                ],
            ),
            (
                0.9,
                &[
                    (LEAN, 6.0),
                    (NOD, 0.0),
                    (r(SWING), 38.0),
                    (r(ELBOW), 72.0),
                    (l(SWING), 38.0),
                    (l(ELBOW), 72.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // From the driving seat: leans back and draws the reins in to its chest, to stop.
        names: &["dizgin-cek", "pull-reins", "dizgin-cekmek", "hoo"],
        seconds: 1.4,
        held: Some((0.4, 0.7)),
        keys: &[
            (
                0.15,
                &[
                    (LEAN, 6.0),
                    (r(SWING), 38.0),
                    (r(ELBOW), 72.0),
                    (l(SWING), 38.0),
                    (l(ELBOW), 72.0),
                ],
            ),
            (
                0.4,
                &[
                    (LEAN, -16.0),
                    (NOD, 8.0),
                    (r(SWING), 6.0),
                    (r(SIDE), 12.0),
                    (r(ELBOW), 118.0),
                    (l(SWING), 6.0),
                    (l(SIDE), 12.0),
                    (l(ELBOW), 118.0),
                ],
            ),
            (0.7, &[(LEAN, -18.0)]),
            (
                0.9,
                &[
                    (LEAN, 6.0),
                    (NOD, 0.0),
                    (r(SWING), 38.0),
                    (r(SIDE), 0.0),
                    (r(ELBOW), 72.0),
                    (l(SWING), 38.0),
                    (l(SIDE), 0.0),
                    (l(ELBOW), 72.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Brushes an animal's flank, stroke after stroke along it (`tımar at`).
        names: &["timar", "groom", "fircala", "brush"],
        seconds: 3.0,
        held: Some((0.15, 0.85)),
        keys: &[
            (0.15, &[(LEAN, 8.0), (NOD, -6.0), (TURN, 4.0)]),
            (0.5, &[(LEAN, 10.0), (TURN, -4.0)]),
            (0.85, &[(LEAN, 8.0), (TURN, 4.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Holds out its hand under an animal's muzzle, to feed it from the palm (`yemle at`).
        names: &["yemle", "feed", "yem-ver", "besle"],
        seconds: 2.4,
        held: Some((0.25, 0.75)),
        keys: &[
            (0.25, &[(LEAN, 12.0), (NOD, 14.0), (DROP, 0.04)]),
            (0.75, &[(LEAN, 12.0), (NOD, 14.0), (DROP, 0.04)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Has an animal by its halter, beside its head, while it walks or stands (`yedek at`).
        names: &["yedek", "lead", "yedekle", "yulardan-tut"],
        seconds: 2.0,
        held: Some((0.1, 0.9)),
        keys: &[(0.1, &[(NOD, -4.0)]), (0.9, &[(NOD, -4.0)]), (1.0, &[])],
        ..STILL
    },
    Action {
        // Splits wood with an axe in both hands: up over the head and down onto the block in
        // front; `odun-kes balta 3` three times. The left hand is at the end of the haft.
        names: &["odun-kes", "chop", "balta-vur", "odun-yar"],
        seconds: 1.6,
        again: Some((0.12, 0.88)),
        keys: &[
            (
                0.12,
                &[
                    (LEAN, 22.0),
                    (DROP, 0.05),
                    (r(SWING), 52.0),
                    (r(SIDE), 0.0),
                    (r(OUT), -40.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 0.0),
                    (l(OUT), -40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (
                0.42,
                &[
                    (LEAN, -6.0),
                    (DROP, 0.0),
                    (NOD, -12.0),
                    (r(SWING), 172.0),
                    (r(SIDE), 0.0),
                    (r(OUT), -40.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 162.0),
                    (l(SIDE), 0.0),
                    (l(OUT), -40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (
                0.6,
                &[
                    (LEAN, 36.0),
                    (DROP, 0.12),
                    (NOD, 6.0),
                    (r(SWING), 62.0),
                    (r(SIDE), 0.0),
                    (r(OUT), -40.0),
                    (r(ELBOW), 0.0),
                    (l(SWING), 44.0),
                    (l(SIDE), 0.0),
                    (l(OUT), -40.0),
                    (l(ELBOW), 16.0),
                ],
            ),
            (
                0.88,
                &[
                    (LEAN, 22.0),
                    (DROP, 0.05),
                    (NOD, 0.0),
                    (r(SWING), 52.0),
                    (r(SIDE), 0.0),
                    (r(OUT), -40.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 30.0),
                    (l(SIDE), 0.0),
                    (l(OUT), -40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Digs with a spade: the blade into the ground, a lift, and the earth thrown aside;
        // `kaz kurek 3` three times.
        names: &["kaz", "dig", "kazmak", "toprak-kaz"],
        seconds: 2.0,
        again: Some((0.12, 0.88)),
        keys: &[
            (
                0.12,
                &[
                    (LEAN, 18.0),
                    (DROP, 0.04),
                    (r(SWING), 30.0),
                    (r(SIDE), -10.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 40.0),
                    (l(SIDE), -16.0),
                    (l(ELBOW), 10.0),
                ],
            ),
            (
                0.35,
                &[
                    (LEAN, 34.0),
                    (DROP, 0.16),
                    (r(SWING), 18.0),
                    (r(ELBOW), 64.0),
                    (l(SWING), 28.0),
                    (l(ELBOW), 6.0),
                ],
            ),
            (
                0.55,
                &[
                    (LEAN, 16.0),
                    (DROP, 0.06),
                    (TURN, 10.0),
                    (r(SWING), 24.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 52.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (
                0.72,
                &[
                    (LEAN, 12.0),
                    (TURN, 38.0),
                    (r(SWING), 40.0),
                    (r(ELBOW), 54.0),
                    (l(SWING), 64.0),
                    (l(ELBOW), 26.0),
                ],
            ),
            (
                0.88,
                &[
                    (LEAN, 18.0),
                    (DROP, 0.04),
                    (TURN, 0.0),
                    (r(SWING), 30.0),
                    (r(SIDE), -10.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 40.0),
                    (l(SIDE), -16.0),
                    (l(ELBOW), 10.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Rakes: reaches out with the rake and draws it back over the ground; `tırmıkla tirmik 3`.
        names: &["tirmikla", "rake", "tirmik-cek", "tirmiklamak"],
        seconds: 1.6,
        again: Some((0.12, 0.88)),
        keys: &[
            (
                0.12,
                &[
                    (LEAN, 14.0),
                    (r(SWING), 26.0),
                    (r(SIDE), -8.0),
                    (r(ELBOW), 60.0),
                    (l(SWING), 34.0),
                    (l(SIDE), -14.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (
                0.45,
                &[
                    (LEAN, 30.0),
                    (DROP, 0.05),
                    (r(SWING), 62.0),
                    (r(ELBOW), 26.0),
                    (l(SWING), 72.0),
                    (l(ELBOW), 6.0),
                ],
            ),
            (
                0.88,
                &[
                    (LEAN, 14.0),
                    (DROP, 0.0),
                    (r(SWING), 26.0),
                    (r(SIDE), -8.0),
                    (r(ELBOW), 60.0),
                    (l(SWING), 34.0),
                    (l(SIDE), -14.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Pours out what it has by the handle: lifts it in front, the other hand takes it by the
        // bottom and tips it over, mouth forward; `dök kova`.
        names: &["dok", "pour", "bosalt", "dokmek"],
        seconds: 2.6,
        keys: &[
            (
                0.22,
                &[
                    (LEAN, 8.0),
                    (r(SWING), 62.0),
                    (r(SIDE), 0.0),
                    (r(ELBOW), 24.0),
                    (l(SWING), 36.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (
                0.45,
                &[
                    (LEAN, 14.0),
                    (NOD, 10.0),
                    (r(SWING), 70.0),
                    (r(SIDE), 0.0),
                    (r(ELBOW), 16.0),
                    (l(SWING), 40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (
                0.72,
                &[
                    (LEAN, 14.0),
                    (NOD, 10.0),
                    (r(SWING), 70.0),
                    (r(SIDE), 0.0),
                    (r(ELBOW), 16.0),
                    (l(SWING), 40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Down onto a seat behind it, or cross-legged onto the ground, and stays there.
        names: &["otur", "sit"],
        seconds: 1.3,
        held: Some((0.9999, 1.0)),
        sits: true,
        keys: &[
            (
                0.3,
                &[
                    (DROP, 0.3),
                    (LEAN, 32.0),
                    (NOD, -12.0),
                    (r(SWING), 28.0),
                    (l(SWING), 28.0),
                    (r(ELBOW), 28.0),
                    (l(ELBOW), 28.0),
                ],
            ),
            (
                0.72,
                &[
                    (DROP, 1.0),
                    (LEAN, 12.0),
                    (NOD, -4.0),
                    (GRIP, 0.6),
                    (r(SWING), 45.0),
                    (l(SWING), 45.0),
                    (r(ELBOW), 40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (
                1.0,
                &[
                    (DROP, 1.0),
                    (LEAN, 3.0),
                    (NOD, 0.0),
                    (GRIP, 1.0),
                    (r(SWING), 45.0),
                    (l(SWING), 45.0),
                    (r(ELBOW), 40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
        ],
        ..STILL
    },
    Action {
        // Sits and breathes (`otur, döngü`).
        names: &["oturmus", "seated", "sitting"],
        seconds: 3.0,
        loops: true,
        sits: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 1.0),
                    (LEAN, 3.0),
                    (NOD, 0.0),
                    (GRIP, 1.0),
                    (r(SWING), 45.0),
                    (l(SWING), 45.0),
                    (r(ELBOW), 40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (0.5, &[(LEAN, 0.5), (NOD, 2.5)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Up from the seat (or the ground) `otur` left it on.
        names: &["kalk", "stand-up", "standup"],
        seconds: 1.3,
        held: Some((0.0, 0.0001)),
        sits: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 1.0),
                    (LEAN, 3.0),
                    (NOD, 0.0),
                    (GRIP, 1.0),
                    (r(SWING), 45.0),
                    (l(SWING), 45.0),
                    (r(ELBOW), 40.0),
                    (l(ELBOW), 40.0),
                ],
            ),
            (
                0.28,
                &[
                    (DROP, 0.98),
                    (LEAN, 36.0),
                    (NOD, -14.0),
                    (GRIP, 0.0),
                    (r(SWING), 30.0),
                    (l(SWING), 30.0),
                    (r(ELBOW), 30.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (
                0.62,
                &[
                    (DROP, 0.3),
                    (LEAN, 26.0),
                    (NOD, -10.0),
                    (r(SWING), 14.0),
                    (l(SWING), 14.0),
                    (r(ELBOW), 22.0),
                    (l(ELBOW), 22.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Up from where `öl` leaves it.
        names: &["dogrul", "get-up", "getup"],
        seconds: 2.0,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (FWD, -0.45),
                    (LEAN, -90.0),
                    (TURN, 14.0),
                    (LOOSE, 1.0),
                    (r(SIDE), 60.0),
                    (r(ELBOW), 10.0),
                    (l(SIDE), 50.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (0.1, &[]),
            (
                0.32,
                &[
                    (LEAN, -32.0),
                    (TURN, 4.0),
                    (NOD, 12.0),
                    (TUCK, 0.42),
                    (r(SWING), -78.0),
                    (r(SIDE), 18.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), -78.0),
                    (l(SIDE), 18.0),
                    (l(ELBOW), 12.0),
                ],
            ),
            (
                0.5,
                &[
                    (LEAN, 12.0),
                    (NOD, -6.0),
                    (DROP, 0.64),
                    (FWD, -0.36),
                    (LOOSE, 0.5),
                    (r(SWING), 45.0),
                    (r(SIDE), 20.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 45.0),
                    (l(SIDE), 20.0),
                    (l(ELBOW), 70.0),
                ],
            ),
            (
                0.64,
                &[
                    (DROP, 0.62),
                    (FWD, -0.3),
                    (LEAN, 34.0),
                    (TURN, 0.0),
                    (NOD, -12.0),
                    (LOOSE, 0.0),
                    (TUCK, 0.0),
                    (r(SWING), 48.0),
                    (l(SWING), 48.0),
                    (r(SIDE), 4.0),
                    (l(SIDE), 4.0),
                    (r(ELBOW), 30.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (
                0.83,
                &[
                    (DROP, 0.3),
                    (FWD, -0.1),
                    (LEAN, 30.0),
                    (NOD, -12.0),
                    (r(SWING), 24.0),
                    (l(SWING), 24.0),
                    (r(ELBOW), 25.0),
                    (l(ELBOW), 25.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Up from lying on its face: pushes itself up, a knee under it, and stands.
        names: &["dogrul", "dogrul-yuz"],
        seconds: 2.0,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (FWD, 0.5),
                    (LEAN, 90.0),
                    (LOOSE, 1.0),
                    (LOOK, 48.0),
                    (r(SWING), 168.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 158.0),
                    (l(SIDE), 26.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (
                0.14,
                &[
                    (r(SWING), 62.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 96.0),
                    (l(SWING), 62.0),
                    (l(SIDE), 34.0),
                    (l(ELBOW), 96.0),
                    (NOD, -10.0),
                    (LOOK, 0.0),
                ],
            ),
            (
                0.36,
                &[
                    (LEAN, 56.0),
                    (FWD, 0.36),
                    (DROP, 0.6),
                    (r(SWING), 84.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 6.0),
                    (l(SWING), 84.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 6.0),
                    (NOD, -14.0),
                    (TUCK, 0.1),
                ],
            ),
            (
                0.53,
                &[
                    (LEAN, 46.0),
                    (FWD, 0.14),
                    (DROP, 0.6),
                    (LOOSE, 0.4),
                    (r(SWING), 70.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 60.0),
                    (l(ELBOW), 20.0),
                    (L_FOOT, 0.16),
                    (R_FOOT, -0.3),
                    (R_FOOT + 1, 0.05),
                    (TUCK, 0.0),
                ],
            ),
            (
                0.68,
                &[
                    (LEAN, 30.0),
                    (FWD, 0.02),
                    (DROP, 0.46),
                    (LOOSE, 0.0),
                    (r(SWING), 34.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 42.0),
                    (l(ELBOW), 50.0),
                    (NOD, -8.0),
                    (r(SIDE), 8.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (
                0.85,
                &[
                    (DROP, 0.16),
                    (LEAN, 14.0),
                    (R_FOOT, -0.1),
                    (R_FOOT + 1, 0.06),
                    (L_FOOT, 0.08),
                    (r(SWING), 16.0),
                    (l(SWING), 16.0),
                    (r(ELBOW), 18.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // The same from where `yat` and `sürün` have it.
        names: &["dogrul", "dogrul-yat"],
        seconds: 2.0,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.6),
                    (FWD, 0.42),
                    (LEAN, 76.0),
                    (LOOSE, 1.0),
                    (NOD, -60.0),
                    (BACK, 9.0),
                    (r(SWING), 110.0),
                    (r(ELBOW), 54.0),
                    (l(SWING), 110.0),
                    (l(ELBOW), 54.0),
                    (r(SIDE), 18.0),
                    (l(SIDE), 18.0),
                ],
            ),
            (
                0.14,
                &[
                    (r(SWING), 62.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 96.0),
                    (l(SWING), 62.0),
                    (l(SIDE), 34.0),
                    (l(ELBOW), 96.0),
                    (NOD, -30.0),
                    (BACK, 0.0),
                ],
            ),
            (
                0.36,
                &[
                    (LEAN, 56.0),
                    (FWD, 0.36),
                    (DROP, 0.6),
                    (r(SWING), 84.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 6.0),
                    (l(SWING), 84.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 6.0),
                    (NOD, -14.0),
                    (TUCK, 0.1),
                ],
            ),
            (
                0.53,
                &[
                    (LEAN, 46.0),
                    (FWD, 0.14),
                    (DROP, 0.6),
                    (LOOSE, 0.4),
                    (r(SWING), 70.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 60.0),
                    (l(ELBOW), 20.0),
                    (L_FOOT, 0.16),
                    (R_FOOT, -0.3),
                    (R_FOOT + 1, 0.05),
                    (TUCK, 0.0),
                ],
            ),
            (
                0.68,
                &[
                    (LEAN, 30.0),
                    (FWD, 0.02),
                    (DROP, 0.46),
                    (LOOSE, 0.0),
                    (r(SWING), 34.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 42.0),
                    (l(ELBOW), 50.0),
                    (NOD, -8.0),
                    (r(SIDE), 8.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (
                0.85,
                &[
                    (DROP, 0.16),
                    (LEAN, 14.0),
                    (R_FOOT, -0.1),
                    (R_FOOT + 1, 0.06),
                    (L_FOOT, 0.08),
                    (r(SWING), 16.0),
                    (l(SWING), 16.0),
                    (r(ELBOW), 18.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // The same after falling from its knees.
        names: &["dogrul", "dogrul-diz"],
        seconds: 2.0,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (FWD, 0.5),
                    (LEAN, 90.0),
                    (LOOSE, 1.0),
                    (LOOK, -44.0),
                    (r(SWING), -6.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), -6.0),
                    (l(SIDE), 30.0),
                    (l(ELBOW), 4.0),
                ],
            ),
            (
                0.14,
                &[
                    (r(SWING), 62.0),
                    (r(SIDE), 34.0),
                    (r(ELBOW), 96.0),
                    (l(SWING), 62.0),
                    (l(SIDE), 34.0),
                    (l(ELBOW), 96.0),
                    (NOD, -10.0),
                    (LOOK, 0.0),
                ],
            ),
            (
                0.36,
                &[
                    (LEAN, 56.0),
                    (FWD, 0.36),
                    (DROP, 0.6),
                    (r(SWING), 84.0),
                    (r(SIDE), 10.0),
                    (r(ELBOW), 6.0),
                    (l(SWING), 84.0),
                    (l(SIDE), 10.0),
                    (l(ELBOW), 6.0),
                    (NOD, -14.0),
                    (TUCK, 0.1),
                ],
            ),
            (
                0.53,
                &[
                    (LEAN, 46.0),
                    (FWD, 0.14),
                    (DROP, 0.6),
                    (LOOSE, 0.4),
                    (r(SWING), 70.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 60.0),
                    (l(ELBOW), 20.0),
                    (L_FOOT, 0.16),
                    (R_FOOT, -0.3),
                    (R_FOOT + 1, 0.05),
                    (TUCK, 0.0),
                ],
            ),
            (
                0.68,
                &[
                    (LEAN, 30.0),
                    (FWD, 0.02),
                    (DROP, 0.46),
                    (LOOSE, 0.0),
                    (r(SWING), 34.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 42.0),
                    (l(ELBOW), 50.0),
                    (NOD, -8.0),
                    (r(SIDE), 8.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (
                0.85,
                &[
                    (DROP, 0.16),
                    (LEAN, 14.0),
                    (R_FOOT, -0.1),
                    (R_FOOT + 1, 0.06),
                    (L_FOOT, 0.08),
                    (r(SWING), 16.0),
                    (l(SWING), 16.0),
                    (r(ELBOW), 18.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Up from its right side, over its hand and knee.
        names: &["dogrul", "dogrul-yan"],
        seconds: 2.1,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (ROLL, 90.0),
                    (LOOSE, 1.0),
                    (TURN, 8.0),
                    (ASIDE, 0.6),
                    (LEAN, 8.0),
                    (TUCK, 0.14),
                    (NOD, 14.0),
                    (r(SWING), 88.0),
                    (r(SIDE), -4.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 38.0),
                    (l(SIDE), -6.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (
                0.14,
                &[
                    (l(SWING), 70.0),
                    (l(OUT), -20.0),
                    (l(SIDE), 0.0),
                    (l(ELBOW), 50.0),
                    (TUCK, 0.3),
                    (NOD, 0.0),
                    (FWD, 0.0),
                ],
            ),
            (
                0.36,
                &[
                    (ROLL, 34.0),
                    (ASIDE, 0.42),
                    (LEAN, 34.0),
                    (DROP, 0.62),
                    (TUCK, 0.34),
                    (TURN, 4.0),
                    (r(SWING), 60.0),
                    (r(OUT), 0.0),
                    (r(SIDE), 26.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 66.0),
                    (l(ELBOW), 20.0),
                    (l(OUT), 0.0),
                    (NOD, -8.0),
                ],
            ),
            (
                0.54,
                &[
                    (ROLL, 6.0),
                    (ASIDE, 0.16),
                    (LEAN, 44.0),
                    (DROP, 0.6),
                    (FWD, 0.04),
                    (LOOSE, 0.4),
                    (TUCK, 0.0),
                    (r(SWING), 66.0),
                    (r(SIDE), 8.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 56.0),
                    (l(ELBOW), 26.0),
                    (L_FOOT, 0.18),
                    (R_FOOT, -0.3),
                    (R_FOOT + 1, 0.05),
                    (TURN, 0.0),
                ],
            ),
            (
                0.7,
                &[
                    (ROLL, 0.0),
                    (ASIDE, 0.04),
                    (LEAN, 28.0),
                    (DROP, 0.44),
                    (LOOSE, 0.0),
                    (r(SWING), 34.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 42.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (
                0.86,
                &[
                    (DROP, 0.16),
                    (ASIDE, 0.0),
                    (LEAN, 14.0),
                    (R_FOOT, -0.1),
                    (R_FOOT + 1, 0.06),
                    (L_FOOT, 0.08),
                    (r(SWING), 16.0),
                    (l(SWING), 16.0),
                    (r(ELBOW), 18.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // The same after holding its belly.
        names: &["dogrul", "dogrul-karin"],
        seconds: 2.1,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (ROLL, 90.0),
                    (LOOSE, 1.0),
                    (TURN, 8.0),
                    (ASIDE, 0.5),
                    (LEAN, 22.0),
                    (FWD, 0.05),
                    (TUCK, 0.34),
                    (NOD, 22.0),
                    (r(SWING), 38.0),
                    (r(OUT), -34.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), 34.0),
                    (l(OUT), -34.0),
                    (l(ELBOW), 98.0),
                ],
            ),
            (
                0.14,
                &[
                    (l(SWING), 70.0),
                    (l(OUT), -20.0),
                    (l(SIDE), 0.0),
                    (l(ELBOW), 50.0),
                    (TUCK, 0.3),
                    (NOD, 0.0),
                    (FWD, 0.0),
                ],
            ),
            (
                0.36,
                &[
                    (ROLL, 34.0),
                    (ASIDE, 0.42),
                    (LEAN, 34.0),
                    (DROP, 0.62),
                    (TUCK, 0.34),
                    (TURN, 4.0),
                    (r(SWING), 60.0),
                    (r(OUT), 0.0),
                    (r(SIDE), 26.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 66.0),
                    (l(ELBOW), 20.0),
                    (l(OUT), 0.0),
                    (NOD, -8.0),
                ],
            ),
            (
                0.54,
                &[
                    (ROLL, 6.0),
                    (ASIDE, 0.16),
                    (LEAN, 44.0),
                    (DROP, 0.6),
                    (FWD, 0.04),
                    (LOOSE, 0.4),
                    (TUCK, 0.0),
                    (r(SWING), 66.0),
                    (r(SIDE), 8.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 56.0),
                    (l(ELBOW), 26.0),
                    (L_FOOT, 0.18),
                    (R_FOOT, -0.3),
                    (R_FOOT + 1, 0.05),
                    (TURN, 0.0),
                ],
            ),
            (
                0.7,
                &[
                    (ROLL, 0.0),
                    (ASIDE, 0.04),
                    (LEAN, 28.0),
                    (DROP, 0.44),
                    (LOOSE, 0.0),
                    (r(SWING), 34.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 42.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (
                0.86,
                &[
                    (DROP, 0.16),
                    (ASIDE, 0.0),
                    (LEAN, 14.0),
                    (R_FOOT, -0.1),
                    (R_FOOT + 1, 0.06),
                    (L_FOOT, 0.08),
                    (r(SWING), 16.0),
                    (l(SWING), 16.0),
                    (r(ELBOW), 18.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Up from where a shot in the head leaves it.
        names: &["dogrul", "dogrul-kafa"],
        seconds: 2.0,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (FWD, -0.62),
                    (LEAN, -90.0),
                    (TURN, 6.0),
                    (LOOK, 12.0),
                    (LOOSE, 1.0),
                    (r(SIDE), 56.0),
                    (r(ELBOW), 10.0),
                    (l(SIDE), 48.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (0.1, &[]),
            (
                0.32,
                &[
                    (LEAN, -32.0),
                    (TURN, 4.0),
                    (LOOK, 0.0),
                    (NOD, 12.0),
                    (TUCK, 0.42),
                    (FWD, -0.5),
                    (r(SWING), -78.0),
                    (r(SIDE), 18.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), -78.0),
                    (l(SIDE), 18.0),
                    (l(ELBOW), 12.0),
                ],
            ),
            (
                0.5,
                &[
                    (LEAN, 12.0),
                    (NOD, -6.0),
                    (DROP, 0.64),
                    (FWD, -0.36),
                    (LOOSE, 0.5),
                    (r(SWING), 45.0),
                    (r(SIDE), 20.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 45.0),
                    (l(SIDE), 20.0),
                    (l(ELBOW), 70.0),
                ],
            ),
            (
                0.64,
                &[
                    (DROP, 0.62),
                    (FWD, -0.3),
                    (LEAN, 34.0),
                    (TURN, 0.0),
                    (NOD, -12.0),
                    (LOOSE, 0.0),
                    (TUCK, 0.0),
                    (r(SWING), 48.0),
                    (l(SWING), 48.0),
                    (r(SIDE), 4.0),
                    (l(SIDE), 4.0),
                    (r(ELBOW), 30.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (
                0.83,
                &[
                    (DROP, 0.3),
                    (FWD, -0.1),
                    (LEAN, 30.0),
                    (r(SWING), 24.0),
                    (l(SWING), 24.0),
                    (r(ELBOW), 25.0),
                    (l(ELBOW), 25.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Takes hold of a thing and comes up with it (its arms: see `anim::hold`).
        names: &["tut", "hold", "take"],
        seconds: 1.5,
        reaches: true,
        keys: &[
            (
                0.4,
                &[
                    (DROP, 0.74),
                    (FWD, -0.12),
                    (LEAN, 64.0),
                    (NOD, -12.0),
                    (r(SWING), 62.0),
                    (l(SWING), 62.0),
                    (r(ELBOW), 8.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (0.5, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Puts it down again.
        names: &["birak", "put-down", "putdown", "drop"],
        seconds: 1.5,
        reaches: true,
        keys: &[
            (
                0.5,
                &[
                    (DROP, 0.74),
                    (FWD, -0.12),
                    (LEAN, 64.0),
                    (NOD, -12.0),
                    (r(SWING), 62.0),
                    (l(SWING), 62.0),
                    (r(ELBOW), 8.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (0.6, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // From where it sits, in a saddle or a seat: it leans over and turns to it (`anim::hold`).
        names: &["tut", "tut-koltuk"],
        seconds: 1.4,
        keys: &[
            (0.0, &[]),
            (0.44, &[(LEAN, 16.0), (NOD, 14.0)]),
            (0.95, &[]),
        ],
        ..STILL
    },
    Action {
        // Puts it down from there.
        names: &["birak", "birak-koltuk"],
        seconds: 1.4,
        keys: &[
            (0.0, &[]),
            (0.54, &[(LEAN, 16.0), (NOD, 14.0)]),
            (0.95, &[]),
        ],
        ..STILL
    },
    Action {
        // Off the belt, with the upper body only.
        names: &["tut", "tut-kemer"],
        seconds: 0.5,
        keys: &[
            (
                0.45,
                &[
                    (LEAN, 4.0),
                    (TURN, 8.0),
                    (r(SWING), -12.0),
                    (r(SIDE), 16.0),
                    (r(ELBOW), 42.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // And back onto it.
        names: &["birak", "birak-kemer"],
        seconds: 0.6,
        keys: &[
            (
                0.54,
                &[
                    (LEAN, 4.0),
                    (TURN, 8.0),
                    (r(SWING), -12.0),
                    (r(SIDE), 16.0),
                    (r(ELBOW), 42.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Holds a thing out to another figure, who takes it from the hand (`anim::hold`).
        names: &["ver", "give", "hand-over"],
        seconds: 1.6,
        keys: &[(0.54, &[(LEAN, 8.0), (NOD, 6.0)]), (1.0, &[])],
        ..STILL
    },
    Action {
        // Kicks a ball along the ground to another figure (`tekme top govde2`; `anim::hold`).
        names: &["pas", "pass"],
        seconds: 0.8,
        keys: &[
            (
                0.28,
                &[
                    (LEAN, 6.0),
                    (R_FOOT, -0.3),
                    (R_FOOT + 1, 0.16),
                    (r(SWING), 14.0),
                    (l(SWING), -14.0),
                ],
            ),
            (
                0.45,
                &[
                    (LEAN, -4.0),
                    (R_FOOT, 0.45),
                    (R_FOOT + 1, 0.1),
                    (r(SWING), -12.0),
                    (l(SWING), 16.0),
                ],
            ),
            (0.7, &[(R_FOOT, 0.2), (R_FOOT + 1, 0.04)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // And the other one stops it under its foot.
        names: &["durdur", "trap"],
        seconds: 1.2,
        keys: &[
            (
                0.3,
                &[(LEAN, 4.0), (NOD, 10.0), (R_FOOT, 0.2), (R_FOOT + 1, 0.3)],
            ),
            (
                0.5,
                &[(LEAN, 4.0), (NOD, 12.0), (R_FOOT, 0.3), (R_FOOT + 1, 0.27)],
            ),
            (0.75, &[(NOD, 8.0), (R_FOOT, 0.3), (R_FOOT + 1, 0.26)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Catches what another throws to it (`fırlat top govde2`).
        names: &["tut", "yakala"],
        seconds: 1.0,
        keys: &[(0.5, &[(LEAN, 6.0), (NOD, 8.0)]), (1.0, &[])],
        ..STILL
    },
    Action {
        // And the other one takes it out of that hand.
        names: &["tut", "tut-elden"],
        seconds: 1.6,
        keys: &[(0.54, &[(LEAN, 8.0), (NOD, 6.0)]), (1.0, &[])],
        ..STILL
    },
    Action {
        // With the stock of the rifle: round from the side, both hands on it.
        names: &["dipcik", "butt", "butt-strike", "gun-butt"],
        seconds: 0.75,
        hits: Some(0.45),
        keys: &[
            (
                0.25,
                &[
                    (DROP, 0.07),
                    (TURN, -26.0),
                    (LOOK, 22.0),
                    (r(SWING), 10.0),
                    (r(ELBOW), 100.0),
                    (l(SWING), 60.0),
                    (l(ELBOW), 70.0),
                ],
            ),
            (
                0.45,
                &[
                    (DROP, 0.1),
                    (FWD, 0.14),
                    (LEAN, 10.0),
                    (TURN, 34.0),
                    (LOOK, -28.0),
                    (r(SWING), 85.0),
                    (r(OUT), -20.0),
                    (r(ELBOW), 25.0),
                    (l(SWING), 60.0),
                    (l(ELBOW), 100.0),
                ],
            ),
            (0.58, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Off the belt, a thrust, and back: told as the three moves it is (`lang::from_the_belt`).
        names: &["bicakla", "knife"],
        seconds: 1.7,
        hits: Some(0.46),
        keys: &[(1.0, &[])],
        ..STILL
    },
    Action {
        // Opens a door, a lid or a lever (see `anim::hold::swing`).
        names: &["ac", "open"],
        seconds: 1.6,
        reaches: true,
        keys: &[
            (
                0.32,
                &[
                    (DROP, 0.74),
                    (FWD, -0.1),
                    (LEAN, 64.0),
                    (NOD, -12.0),
                    (r(SWING), 62.0),
                    (l(SWING), 62.0),
                    (r(ELBOW), 8.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (0.6, &[(DROP, 0.6), (LEAN, 70.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Closes it again.
        names: &["kapat", "close", "shut"],
        seconds: 1.6,
        reaches: true,
        keys: &[
            (
                0.32,
                &[
                    (DROP, 0.74),
                    (FWD, -0.1),
                    (LEAN, 64.0),
                    (NOD, -12.0),
                    (r(SWING), 62.0),
                    (l(SWING), 62.0),
                    (r(ELBOW), 8.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (0.6, &[(DROP, 0.6), (LEAN, 70.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Throws what it has in its hand.
        names: &["firlat", "throw"],
        seconds: 0.9,
        keys: &[
            (
                0.34,
                &[
                    (TURN, -32.0),
                    (LEAN, -9.0),
                    (NOD, -4.0),
                    (DROP, 0.08),
                    (r(SWING), 150.0),
                    (r(SIDE), -12.0),
                    (r(ELBOW), 85.0),
                    (l(SWING), 62.0),
                    (l(OUT), -8.0),
                    (l(ELBOW), 12.0),
                ],
            ),
            (
                0.5,
                &[
                    (TURN, 24.0),
                    (LEAN, 16.0),
                    (r(SWING), 112.0),
                    (r(SIDE), 0.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 12.0),
                    (l(ELBOW), 45.0),
                ],
            ),
            (
                0.64,
                &[
                    (TURN, 32.0),
                    (LEAN, 20.0),
                    (r(SWING), 42.0),
                    (r(OUT), -28.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), -12.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Both arms up, twice.
        names: &["kutla", "cheer"],
        seconds: 1.8,
        keys: &[
            (
                0.12,
                &[
                    (DROP, 0.14),
                    (LEAN, 8.0),
                    (r(SWING), 30.0),
                    (l(SWING), 30.0),
                    (r(ELBOW), 70.0),
                    (l(ELBOW), 70.0),
                ],
            ),
            (
                0.28,
                &[
                    (DROP, 0.0),
                    (LEAN, -6.0),
                    (NOD, -16.0),
                    (r(SWING), 168.0),
                    (l(SWING), 168.0),
                    (r(SIDE), -16.0),
                    (l(SIDE), -16.0),
                    (r(ELBOW), 8.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (
                0.42,
                &[
                    (DROP, 0.1),
                    (LEAN, 0.0),
                    (r(SWING), 128.0),
                    (l(SWING), 128.0),
                    (r(SIDE), -20.0),
                    (l(SIDE), -20.0),
                    (r(ELBOW), 62.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (
                0.56,
                &[
                    (DROP, 0.0),
                    (LEAN, -6.0),
                    (r(SWING), 168.0),
                    (l(SWING), 168.0),
                    (r(SIDE), -16.0),
                    (l(SIDE), -16.0),
                    (r(ELBOW), 8.0),
                    (l(ELBOW), 8.0),
                ],
            ),
            (
                0.7,
                &[
                    (r(SWING), 160.0),
                    (l(SWING), 160.0),
                    (r(SIDE), -20.0),
                    (l(SIDE), -20.0),
                    (r(ELBOW), 18.0),
                    (l(ELBOW), 18.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Reaches out to a door, a switch or a lever.
        names: &["kullan", "use", "interact"],
        seconds: 0.9,
        keys: &[
            (
                0.35,
                &[
                    (LEAN, 8.0),
                    (TURN, 10.0),
                    (NOD, 8.0),
                    (r(SWING), 84.0),
                    (r(OUT), -6.0),
                    (r(ELBOW), 16.0),
                ],
            ),
            (0.55, &[(LEAN, 10.0), (r(SWING), 88.0), (r(ELBOW), 8.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Hand to the mouth, head back.
        names: &["ic", "drink"],
        seconds: 1.8,
        held: Some((0.42, 0.68)),
        keys: &[
            (
                0.25,
                &[
                    (NOD, -4.0),
                    (r(SWING), 48.0),
                    (r(OUT), -30.0),
                    (r(ELBOW), 128.0),
                ],
            ),
            (
                0.4,
                &[
                    (NOD, -20.0),
                    (LEAN, -4.0),
                    (r(SWING), 66.0),
                    (r(ELBOW), 126.0),
                ],
            ),
            (0.7, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Something held in front with both arms.
        names: &["kucakla", "carry"],
        seconds: 1.5,
        held: Some((0.2, 0.8)),
        keys: &[
            (
                0.2,
                &[
                    (LEAN, -5.0),
                    (r(SWING), 32.0),
                    (l(SWING), 32.0),
                    (r(OUT), -10.0),
                    (l(OUT), -10.0),
                    (r(ELBOW), 72.0),
                    (l(ELBOW), 72.0),
                ],
            ),
            (0.8, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Leans into something heavy and walks it along.
        names: &["it", "push"],
        seconds: 1.1,
        loops: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.8,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.1),
                    (LEAN, 30.0),
                    (NOD, -22.0),
                    (r(SWING), 108.0),
                    (l(SWING), 108.0),
                    (r(OUT), -4.0),
                    (l(OUT), -4.0),
                    (r(ELBOW), 24.0),
                    (l(ELBOW), 24.0),
                ],
            ),
            (0.5, &[(DROP, 0.13)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Walks backwards with something heavy in its hands.
        names: &["cek", "pull"],
        seconds: 1.2,
        loops: true,
        steps: Some(Steps {
            way: Way::Back,
            stride: 0.7,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.16),
                    (LEAN, -14.0),
                    (NOD, 8.0),
                    (r(SWING), 66.0),
                    (l(SWING), 66.0),
                    (r(OUT), -4.0),
                    (l(OUT), -4.0),
                    (r(ELBOW), 12.0),
                    (l(ELBOW), 12.0),
                ],
            ),
            (
                0.5,
                &[
                    (DROP, 0.2),
                    (LEAN, -19.0),
                    (r(ELBOW), 22.0),
                    (l(ELBOW), 22.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Low and quiet, hands ready.
        names: &["sinsi", "sneak"],
        seconds: 1.4,
        loops: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.95,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.26),
                    (LEAN, 34.0),
                    (NOD, -26.0),
                    (TURN, 6.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 62.0),
                    (l(SWING), 48.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (
                0.5,
                &[
                    (TURN, -6.0),
                    (r(SWING), 48.0),
                    (r(ELBOW), 50.0),
                    (l(SWING), 30.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Lower still, behind things that are no higher than its belt.
        names: &["sinsi", "sinsi-alcak"],
        seconds: 1.3,
        loops: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.75,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.4),
                    (LEAN, 46.0),
                    (NOD, -38.0),
                    (TURN, 6.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 62.0),
                    (l(SWING), 48.0),
                    (l(ELBOW), 50.0),
                ],
            ),
            (
                0.5,
                &[
                    (TURN, -6.0),
                    (r(SWING), 48.0),
                    (r(ELBOW), 50.0),
                    (l(SWING), 30.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Stays down and breathes (`çömel, döngü`).
        names: &["comelik", "crouched"],
        seconds: 3.0,
        loops: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.45),
                    (FWD, -0.08),
                    (LEAN, 24.0),
                    (NOD, -14.0),
                    (r(SWING), 35.0),
                    (r(ELBOW), 55.0),
                    (l(SWING), 35.0),
                    (l(ELBOW), 55.0),
                    (r(SIDE), 0.0),
                    (l(SIDE), 0.0),
                ],
            ),
            (0.5, &[(DROP, 0.44), (LEAN, 22.5), (NOD, -12.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Down behind something, out of sight, and stays there.
        names: &["siper", "cover", "take-cover"],
        seconds: 0.8,
        covers: true,
        held: Some((0.9999, 1.0)),
        keys: &[
            (
                0.8,
                &[
                    (IN, 1.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 75.0),
                    (l(SWING), 36.0),
                    (l(ELBOW), 70.0),
                    (r(SIDE), 6.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Waits there and breathes (`siper sandık, döngü`).
        names: &["siperde", "in-cover"],
        seconds: 3.0,
        covers: true,
        loops: true,
        keys: &[
            (
                0.0,
                &[
                    (IN, 1.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 75.0),
                    (l(SWING), 36.0),
                    (l(ELBOW), 70.0),
                    (r(SIDE), 6.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (
                0.5,
                &[(IN, 0.97), (NOD, -3.0), (r(SWING), 32.0), (l(SWING), 38.0)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Out of cover for a look round, and back.
        names: &["gozetle", "peek"],
        seconds: 2.2,
        covers: true,
        held: Some((0.4, 0.62)),
        keys: &[
            (
                0.0,
                &[
                    (IN, 1.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 75.0),
                    (l(SWING), 36.0),
                    (l(ELBOW), 70.0),
                    (r(SIDE), 6.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (0.24, &[(PEEK, 1.0)]),
            (0.4, &[(LOOK, -24.0)]),
            (0.62, &[(LOOK, 24.0)]),
            (0.76, &[(PEEK, 1.0), (LOOK, 0.0)]),
            (1.0, &[(PEEK, 0.0)]),
        ],
        ..STILL
    },
    Action {
        // Out of cover to shoot, and back.
        names: &["siperden-ates", "cover-fire"],
        seconds: 1.7,
        covers: true,
        held: Some((0.3, 0.36)),
        again: Some((0.4, 0.6)),
        keys: &[
            (
                0.0,
                &[
                    (IN, 1.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 75.0),
                    (l(SWING), 36.0),
                    (l(ELBOW), 70.0),
                    (r(SIDE), 6.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (
                0.24,
                &[
                    (PEEK, 1.0),
                    (r(SWING), 88.0),
                    (r(OUT), -14.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), 80.0),
                    (l(OUT), -36.0),
                    (l(ELBOW), 22.0),
                    (r(SIDE), 0.0),
                    (l(SIDE), 0.0),
                ],
            ),
            (0.4, &[]),
            (
                0.44,
                &[
                    (TURN, -4.0),
                    (r(SWING), 96.0),
                    (r(ELBOW), 12.0),
                    (l(SWING), 88.0),
                ],
            ),
            (
                0.56,
                &[
                    (TURN, 0.0),
                    (r(SWING), 88.0),
                    (r(OUT), -14.0),
                    (r(ELBOW), 4.0),
                    (l(SWING), 80.0),
                    (l(OUT), -36.0),
                    (l(ELBOW), 22.0),
                    (r(SIDE), 0.0),
                    (l(SIDE), 0.0),
                ],
            ),
            (0.66, &[]),
            (
                1.0,
                &[
                    (PEEK, 0.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 75.0),
                    (l(SWING), 36.0),
                    (l(ELBOW), 70.0),
                    (r(SIDE), 6.0),
                    (l(SIDE), 6.0),
                    (r(OUT), 0.0),
                    (l(OUT), 0.0),
                ],
            ),
        ],
        ..STILL
    },
    Action {
        // Up again from behind it.
        names: &["siperden-cik", "leave-cover"],
        seconds: 0.8,
        covers: true,
        held: Some((0.0, 0.0001)),
        keys: &[
            (
                0.0,
                &[
                    (IN, 1.0),
                    (r(SWING), 30.0),
                    (r(ELBOW), 75.0),
                    (l(SWING), 36.0),
                    (l(ELBOW), 70.0),
                    (r(SIDE), 6.0),
                    (l(SIDE), 6.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Down on hands and knees, then flat on its belly, propped on its elbows; stays there.
        names: &["yat", "prone", "lie-down"],
        seconds: 1.6,
        held: Some((0.9999, 1.0)),
        keys: &[
            (
                0.24,
                &[
                    (DROP, 0.4),
                    (LEAN, 36.0),
                    (NOD, -16.0),
                    (L_FOOT, 0.14),
                    (R_FOOT, -0.14),
                    (r(SWING), 44.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 44.0),
                    (l(ELBOW), 30.0),
                    (r(SIDE), 0.0),
                    (l(SIDE), 0.0),
                ],
            ),
            (
                0.46,
                &[
                    (DROP, 0.6),
                    (FWD, 0.12),
                    (LEAN, 46.0),
                    (LOOSE, 0.4),
                    (NOD, -20.0),
                    (L_FOOT, 0.16),
                    (R_FOOT, -0.3),
                    (R_FOOT + 1, 0.05),
                    (r(SWING), 74.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 74.0),
                    (l(ELBOW), 10.0),
                    (r(SIDE), 8.0),
                    (l(SIDE), 8.0),
                ],
            ),
            (
                0.66,
                &[
                    (FWD, 0.34),
                    (LEAN, 60.0),
                    (LOOSE, 1.0),
                    (NOD, -34.0),
                    (TUCK, 0.1),
                    (r(SWING), 84.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 84.0),
                    (l(ELBOW), 10.0),
                    (r(SIDE), 10.0),
                    (l(SIDE), 10.0),
                ],
            ),
            (
                0.9,
                &[
                    (DROP, 0.6),
                    (FWD, 0.42),
                    (LEAN, 76.0),
                    (LOOSE, 1.0),
                    (NOD, -60.0),
                    (BACK, 9.0),
                    (r(SWING), 110.0),
                    (r(ELBOW), 54.0),
                    (l(SWING), 110.0),
                    (l(ELBOW), 54.0),
                    (r(SIDE), 18.0),
                    (l(SIDE), 18.0),
                    (TUCK, 0.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Lies there and breathes (`yat, döngü`).
        names: &["yatik", "lying-prone"],
        seconds: 3.0,
        loops: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.6),
                    (FWD, 0.42),
                    (LEAN, 76.0),
                    (LOOSE, 1.0),
                    (NOD, -60.0),
                    (BACK, 9.0),
                    (r(SWING), 110.0),
                    (r(ELBOW), 54.0),
                    (l(SWING), 110.0),
                    (l(ELBOW), 54.0),
                    (r(SIDE), 18.0),
                    (l(SIDE), 18.0),
                ],
            ),
            (0.5, &[(LEAN, 75.0), (NOD, -60.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Crawls on elbows and knees, flat on the ground.
        names: &["surun", "crawl"],
        seconds: 1.3,
        loops: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.5,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.6),
                    (FWD, 0.42),
                    (LEAN, 80.0),
                    (LOOSE, 1.0),
                    (NOD, -62.0),
                    (BACK, 5.0),
                    (r(SWING), 95.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 135.0),
                    (l(ELBOW), 32.0),
                    (r(SIDE), 14.0),
                    (l(SIDE), 20.0),
                    (LEAN, 80.0),
                    (NOD, -62.0),
                    (BACK, 5.0),
                    (TURN, 7.0),
                    (R_UP, 0.3),
                    (L_UP, 0.03),
                    (r(SWING), 95.0),
                    (r(ELBOW), 70.0),
                    (l(SWING), 135.0),
                    (l(ELBOW), 32.0),
                    (r(SIDE), 14.0),
                    (l(SIDE), 20.0),
                ],
            ),
            (
                0.5,
                &[
                    (TURN, -7.0),
                    (R_UP, 0.03),
                    (L_UP, 0.3),
                    (r(SWING), 135.0),
                    (r(ELBOW), 32.0),
                    (l(SWING), 95.0),
                    (l(ELBOW), 70.0),
                    (r(SIDE), 20.0),
                    (l(SIDE), 14.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // One leg hurts: quickly off it again, a hand on the thigh.
        names: &["topalla", "limp"],
        seconds: 1.25,
        loops: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.62,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.05),
                    (LEAN, 17.0),
                    (ROLL, 9.0),
                    (NOD, -9.0),
                    (TURN, 8.0),
                    (r(SWING), 24.0),
                    (r(SIDE), 4.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), 16.0),
                    (l(SIDE), 26.0),
                    (l(ELBOW), 34.0),
                ],
            ),
            (
                0.22,
                &[
                    (DROP, 0.1),
                    (LEAN, 21.0),
                    (ROLL, 2.0),
                    (NOD, -6.0),
                    (l(SWING), 4.0),
                    (l(SIDE), 18.0),
                ],
            ),
            (
                0.55,
                &[
                    (DROP, 0.02),
                    (LEAN, 13.0),
                    (ROLL, -5.0),
                    (NOD, -8.0),
                    (TURN, 4.0),
                    (r(SWING), 20.0),
                    (r(ELBOW), 16.0),
                    (l(SWING), -8.0),
                    (l(SIDE), 16.0),
                    (l(ELBOW), 26.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Bent over, its arms round its belly.
        names: &["topalla", "topalla-karin"],
        seconds: 1.5,
        loops: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.5,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.08),
                    (LEAN, 27.0),
                    (ROLL, 5.0),
                    (NOD, -10.0),
                    (TURN, 5.0),
                    (r(SWING), 12.0),
                    (r(OUT), -64.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), 6.0),
                    (l(OUT), -60.0),
                    (l(ELBOW), 84.0),
                ],
            ),
            (
                0.5,
                &[(DROP, 0.11), (LEAN, 31.0), (ROLL, -5.0), (TURN, -5.0)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Holds one arm with the other.
        names: &["topalla", "topalla-kol"],
        seconds: 1.35,
        loops: true,
        steps: Some(Steps {
            way: Way::Ahead,
            stride: 0.6,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.04),
                    (LEAN, 14.0),
                    (ROLL, 4.0),
                    (NOD, -4.0),
                    (TURN, 6.0),
                    (r(SWING), 14.0),
                    (r(SIDE), 0.0),
                    (r(OUT), -28.0),
                    (r(ELBOW), 88.0),
                    (l(SWING), 34.0),
                    (l(OUT), -46.0),
                    (l(ELBOW), 78.0),
                ],
            ),
            (
                0.5,
                &[(DROP, 0.06), (LEAN, 17.0), (ROLL, -2.0), (TURN, 0.0)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Stands bent over with its arms round its belly, breathing hard.
        names: &["yarali", "wounded", "hurt"],
        seconds: 2.4,
        loops: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.1),
                    (LEAN, 28.0),
                    (NOD, -4.0),
                    (ROLL, 3.0),
                    (TURN, 4.0),
                    (r(SWING), 12.0),
                    (r(OUT), -64.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), 6.0),
                    (l(OUT), -60.0),
                    (l(ELBOW), 84.0),
                ],
            ),
            (
                0.45,
                &[
                    (DROP, 0.13),
                    (LEAN, 33.0),
                    (NOD, 3.0),
                    (r(SWING), 9.0),
                    (l(SWING), 3.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // The weight on one leg, a hand on the other.
        names: &["yarali", "yarali-bacak"],
        seconds: 2.4,
        loops: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.07),
                    (LEAN, 22.0),
                    (NOD, -6.0),
                    (ROLL, -7.0),
                    (ASIDE, -0.07),
                    (R_OUT, 0.03),
                    (R_FOOT, 0.1),
                    (r(SWING), 24.0),
                    (r(SIDE), 3.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), 8.0),
                    (l(SIDE), 18.0),
                    (l(ELBOW), 24.0),
                ],
            ),
            (
                0.45,
                &[(DROP, 0.09), (LEAN, 26.0), (NOD, 0.0), (l(SIDE), 21.0)],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Holds one arm with the other.
        names: &["yarali", "yarali-kol"],
        seconds: 2.4,
        loops: true,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.03),
                    (LEAN, 11.0),
                    (NOD, 4.0),
                    (TURN, 6.0),
                    (r(SWING), 14.0),
                    (r(SIDE), 0.0),
                    (r(OUT), -28.0),
                    (r(ELBOW), 88.0),
                    (l(SWING), 34.0),
                    (l(OUT), -46.0),
                    (l(ELBOW), 78.0),
                ],
            ),
            (0.45, &[(DROP, 0.05), (LEAN, 15.0), (NOD, 9.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Winds a bandage round its other arm, with the upper body only.
        names: &["sar", "bandage", "wrap"],
        seconds: 3.2,
        keys: &[
            (
                0.14,
                &[
                    (LEAN, 8.0),
                    (NOD, 16.0),
                    (TURN, 6.0),
                    (l(SWING), 42.0),
                    (l(OUT), -34.0),
                    (l(ELBOW), 72.0),
                    (r(SWING), 30.0),
                    (r(OUT), -30.0),
                    (r(ELBOW), 78.0),
                ],
            ),
            (0.2, &[(r(SWING), 50.0), (r(OUT), -40.0), (r(ELBOW), 88.0)]),
            (
                0.275,
                &[(r(SWING), 24.0), (r(OUT), -24.0), (r(ELBOW), 62.0)],
            ),
            (0.35, &[(r(SWING), 50.0), (r(OUT), -40.0), (r(ELBOW), 88.0)]),
            (
                0.425,
                &[(r(SWING), 24.0), (r(OUT), -24.0), (r(ELBOW), 62.0)],
            ),
            (0.5, &[(r(SWING), 50.0), (r(OUT), -40.0), (r(ELBOW), 88.0)]),
            (
                0.575,
                &[(r(SWING), 24.0), (r(OUT), -24.0), (r(ELBOW), 62.0)],
            ),
            (0.65, &[(r(SWING), 50.0), (r(OUT), -40.0), (r(ELBOW), 88.0)]),
            (
                0.725,
                &[(r(SWING), 24.0), (r(OUT), -24.0), (r(ELBOW), 62.0)],
            ),
            (0.8, &[(r(SWING), 50.0), (r(OUT), -40.0), (r(ELBOW), 88.0)]),
            (0.88, &[(r(SWING), 40.0), (r(ELBOW), 95.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Down on one knee, round the leg that is up.
        names: &["sar", "sar-bacak"],
        seconds: 3.6,
        keys: &[
            (
                0.2,
                &[
                    (DROP, 0.56),
                    (FWD, -0.08),
                    (LEAN, 26.0),
                    (NOD, 10.0),
                    (R_FOOT, 0.24),
                    (L_FOOT, -0.34),
                    (r(SWING), 34.0),
                    (r(OUT), -8.0),
                    (r(ELBOW), 52.0),
                    (l(SWING), 44.0),
                    (l(OUT), -30.0),
                    (l(ELBOW), 38.0),
                ],
            ),
            (
                0.26,
                &[
                    (r(SWING), 52.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 30.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (
                0.325,
                &[
                    (r(SWING), 30.0),
                    (r(ELBOW), 66.0),
                    (l(SWING), 50.0),
                    (l(ELBOW), 34.0),
                ],
            ),
            (
                0.39,
                &[
                    (r(SWING), 52.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 30.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (
                0.455,
                &[
                    (r(SWING), 30.0),
                    (r(ELBOW), 66.0),
                    (l(SWING), 50.0),
                    (l(ELBOW), 34.0),
                ],
            ),
            (
                0.52,
                &[
                    (r(SWING), 52.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 30.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (
                0.585,
                &[
                    (r(SWING), 30.0),
                    (r(ELBOW), 66.0),
                    (l(SWING), 50.0),
                    (l(ELBOW), 34.0),
                ],
            ),
            (
                0.65,
                &[
                    (r(SWING), 52.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 30.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (
                0.715,
                &[
                    (r(SWING), 30.0),
                    (r(ELBOW), 66.0),
                    (l(SWING), 50.0),
                    (l(ELBOW), 34.0),
                ],
            ),
            (
                0.78,
                &[
                    (r(SWING), 52.0),
                    (r(ELBOW), 40.0),
                    (l(SWING), 30.0),
                    (l(ELBOW), 62.0),
                ],
            ),
            (0.84, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Round its own waist, with the upper body only.
        names: &["sar", "sar-karin"],
        seconds: 3.2,
        keys: &[
            (
                0.14,
                &[
                    (LEAN, 10.0),
                    (NOD, 18.0),
                    (r(SWING), 12.0),
                    (r(OUT), -64.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), -10.0),
                    (l(OUT), -60.0),
                    (l(ELBOW), 84.0),
                ],
            ),
            (
                0.2,
                &[
                    (TURN, -9.0),
                    (r(SWING), 12.0),
                    (r(OUT), -62.0),
                    (r(ELBOW), 90.0),
                    (l(SWING), -10.0),
                    (l(OUT), -24.0),
                    (l(ELBOW), 80.0),
                ],
            ),
            (
                0.3,
                &[
                    (TURN, 9.0),
                    (r(SWING), -10.0),
                    (r(OUT), -24.0),
                    (r(ELBOW), 80.0),
                    (l(SWING), 12.0),
                    (l(OUT), -62.0),
                    (l(ELBOW), 90.0),
                ],
            ),
            (
                0.4,
                &[
                    (TURN, -9.0),
                    (r(SWING), 12.0),
                    (r(OUT), -62.0),
                    (r(ELBOW), 90.0),
                    (l(SWING), -10.0),
                    (l(OUT), -24.0),
                    (l(ELBOW), 80.0),
                ],
            ),
            (
                0.5,
                &[
                    (TURN, 9.0),
                    (r(SWING), -10.0),
                    (r(OUT), -24.0),
                    (r(ELBOW), 80.0),
                    (l(SWING), 12.0),
                    (l(OUT), -62.0),
                    (l(ELBOW), 90.0),
                ],
            ),
            (
                0.6,
                &[
                    (TURN, -9.0),
                    (r(SWING), 12.0),
                    (r(OUT), -62.0),
                    (r(ELBOW), 90.0),
                    (l(SWING), -10.0),
                    (l(OUT), -24.0),
                    (l(ELBOW), 80.0),
                ],
            ),
            (
                0.7,
                &[
                    (TURN, 9.0),
                    (r(SWING), -10.0),
                    (r(OUT), -24.0),
                    (r(ELBOW), 80.0),
                    (l(SWING), 12.0),
                    (l(OUT), -62.0),
                    (l(ELBOW), 90.0),
                ],
            ),
            (
                0.8,
                &[
                    (TURN, -9.0),
                    (r(SWING), 12.0),
                    (r(OUT), -62.0),
                    (r(ELBOW), 90.0),
                    (l(SWING), -10.0),
                    (l(OUT), -24.0),
                    (l(ELBOW), 80.0),
                ],
            ),
            (
                0.88,
                &[
                    (r(SWING), 12.0),
                    (r(OUT), -64.0),
                    (r(ELBOW), 92.0),
                    (l(SWING), -10.0),
                    (l(OUT), -60.0),
                    (l(ELBOW), 84.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Kneels beside someone who lies there and dresses the wound.
        names: &["sar", "sar-baska"],
        seconds: 4.0,
        keys: &[
            (
                0.18,
                &[
                    (DROP, 0.66),
                    (FWD, -0.06),
                    (LEAN, 40.0),
                    (NOD, 6.0),
                    (L_FOOT, 0.22),
                    (R_FOOT, -0.34),
                    (r(SWING), 52.0),
                    (r(ELBOW), 30.0),
                    (l(SWING), 52.0),
                    (l(ELBOW), 30.0),
                ],
            ),
            (0.5, &[(LEAN, 44.0)]),
            (0.84, &[(LEAN, 40.0)]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Drags someone who lies there, backwards; told as three moves (`lang::drag_along`).
        names: &["surukle", "drag"],
        seconds: 1.3,
        loops: true,
        steps: Some(Steps {
            way: Way::Back,
            stride: 0.5,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.34),
                    (LEAN, 43.0),
                    (NOD, -14.0),
                    (r(SWING), 40.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 40.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (0.25, &[(DROP, 0.38), (LEAN, 39.0), (ROLL, 3.0)]),
            (0.5, &[(DROP, 0.34), (LEAN, 43.0), (ROLL, 0.0)]),
            (0.75, &[(DROP, 0.38), (LEAN, 39.0), (ROLL, -3.0)]),
            (1.0, &[(DROP, 0.34), (LEAN, 43.0), (ROLL, 0.0)]),
        ],
        ..STILL
    },
    Action {
        // Bends down and takes hold.
        names: &["surukle", "surukle-tut"],
        seconds: 1.1,
        keys: &[
            (
                0.5,
                &[
                    (DROP, 0.43),
                    (LEAN, 57.0),
                    (NOD, -22.0),
                    (r(SWING), 46.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), 46.0),
                    (l(ELBOW), 14.0),
                ],
            ),
            (0.62, &[]),
            (
                1.0,
                &[
                    (DROP, 0.366),
                    (LEAN, 43.0),
                    (NOD, -14.0),
                    (r(SWING), 40.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 40.0),
                    (l(ELBOW), 20.0),
                ],
            ),
        ],
        ..STILL
    },
    Action {
        // Lets go and comes up.
        names: &["surukle", "surukle-birak"],
        seconds: 1.0,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.366),
                    (LEAN, 43.0),
                    (NOD, -14.0),
                    (r(SWING), 40.0),
                    (r(ELBOW), 20.0),
                    (l(SWING), 40.0),
                    (l(ELBOW), 20.0),
                ],
            ),
            (
                0.4,
                &[
                    (DROP, 0.43),
                    (LEAN, 57.0),
                    (NOD, -22.0),
                    (r(SWING), 46.0),
                    (r(ELBOW), 14.0),
                    (l(SWING), 46.0),
                    (l(ELBOW), 14.0),
                ],
            ),
            (0.5, &[]),
            (1.0, &[]),
        ],
        ..STILL
    },
    Action {
        // Is dragged by someone, its heels on the ground.
        names: &["suruklen", "dragged"],
        seconds: 1.3,
        loops: true,
        steps: Some(Steps {
            way: Way::Back,
            stride: 0.5,
        }),
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (FWD, -0.45),
                    (LEAN, -90.0),
                    (NOD, 0.0),
                    (LOOSE, 1.0),
                    (TUCK, 0.0),
                    (TURN, 14.0),
                    (r(SWING), 0.0),
                    (r(SIDE), 60.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 0.0),
                    (l(SIDE), 50.0),
                    (l(ELBOW), 15.0),
                    (LEAN, -52.0),
                    (NOD, -24.0),
                    (TURN, 0.0),
                    (BACK, -38.0),
                    (r(SWING), 24.0),
                    (r(SIDE), 14.0),
                    (r(OUT), -20.0),
                    (r(ELBOW), 38.0),
                    (l(SWING), 28.0),
                    (l(SIDE), 14.0),
                    (l(OUT), -20.0),
                    (l(ELBOW), 34.0),
                ],
            ),
            (0.25, &[(ROLL, 3.0), (NOD, -30.0)]),
            (0.75, &[(ROLL, -3.0), (NOD, -24.0)]),
            (1.0, &[(ROLL, 0.0)]),
        ],
        ..STILL
    },
    Action {
        // Taken hold of where it lies.
        names: &["suruklen", "suruklen-tut"],
        seconds: 1.1,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (FWD, -0.45),
                    (LEAN, -90.0),
                    (NOD, 0.0),
                    (LOOSE, 1.0),
                    (TUCK, 0.0),
                    (TURN, 14.0),
                    (r(SWING), 0.0),
                    (r(SIDE), 60.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 0.0),
                    (l(SIDE), 50.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (0.55, &[]),
            (
                1.0,
                &[
                    (LEAN, -52.0),
                    (NOD, -24.0),
                    (TURN, 0.0),
                    (BACK, -38.0),
                    (r(SWING), 24.0),
                    (r(SIDE), 14.0),
                    (r(OUT), -20.0),
                    (r(ELBOW), 38.0),
                    (l(SWING), 28.0),
                    (l(SIDE), 14.0),
                    (l(OUT), -20.0),
                    (l(ELBOW), 34.0),
                ],
            ),
        ],
        ..STILL
    },
    Action {
        // Laid down again.
        names: &["ol", "ol-birak"],
        seconds: 1.0,
        keys: &[
            (
                0.0,
                &[
                    (DROP, 0.5),
                    (FWD, -0.45),
                    (LEAN, -90.0),
                    (NOD, 0.0),
                    (LOOSE, 1.0),
                    (TUCK, 0.0),
                    (TURN, 14.0),
                    (r(SWING), 0.0),
                    (r(SIDE), 60.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 0.0),
                    (l(SIDE), 50.0),
                    (l(ELBOW), 15.0),
                    (LEAN, -52.0),
                    (NOD, -24.0),
                    (TURN, 0.0),
                    (BACK, -38.0),
                    (r(SWING), 24.0),
                    (r(SIDE), 14.0),
                    (r(OUT), -20.0),
                    (r(ELBOW), 38.0),
                    (l(SWING), 28.0),
                    (l(SIDE), 14.0),
                    (l(OUT), -20.0),
                    (l(ELBOW), 34.0),
                ],
            ),
            (
                0.42,
                &[
                    (LEAN, -90.0),
                    (NOD, 0.0),
                    (TURN, 14.0),
                    (BACK, 0.0),
                    (r(SWING), 0.0),
                    (r(SIDE), 60.0),
                    (r(OUT), 0.0),
                    (r(ELBOW), 10.0),
                    (l(SWING), 0.0),
                    (l(SIDE), 50.0),
                    (l(OUT), 0.0),
                    (l(ELBOW), 15.0),
                ],
            ),
            (1.0, &[]),
        ],
        ..STILL
    },
];

/// The action with this (folded) name.
pub fn find(name: &str) -> Option<usize> {
    ACTIONS.iter().position(|a| a.names.contains(&name))
}

impl Action {
    /// Stays as it ended (lying on the ground) instead of coming back to standing.
    pub fn stays(&self) -> bool {
        let down = [
            "ol", "otur", "asil", "yat", "surun", "suruklen", "dal", "kurtaril",
        ]
        .contains(&self.names[0]);
        down || self.rides() || self.hides()
    }

    /// Drags someone or is dragged: in the middle of it from the first moment to the last.
    pub fn drags(&self) -> bool {
        ["surukle", "suruklen", "kurtar", "kurtaril"].contains(&self.names[0])
    }

    /// Is behind its cover when it is over.
    pub fn hides(&self) -> bool {
        self.covers && self.names[0] != "siperden-cik"
    }

    /// Down low (or seated) when it is over: what comes next comes up from there.
    pub fn ends_low(&self) -> bool {
        // In the water it is not standing either: the next move starts from how it is there.
        self.stays_low() || self.floats || ["otur", "oturmus", "comelik"].contains(&self.names[0])
    }

    /// Lies on its belly or is behind its cover, until it gets up.
    pub fn stays_low(&self) -> bool {
        self.hides() || ["yat", "yatik", "surun"].contains(&self.names[0])
    }

    /// Sits on an animal's back, or gets there.
    pub fn rides(&self) -> bool {
        matches!(self.names[0], "bin" | "binili")
    }

    /// Can be done from a saddle.
    pub fn from_a_saddle(&self) -> bool {
        self.upper_body() && !self.rides() || matches!(self.names[0], "sapla" | "ok-at")
    }

    /// How long it takes to do its thing `times` times, in seconds.
    pub fn lasts(&self, times: u32) -> f64 {
        let (from, to) = self.again.unwrap_or_default();
        self.seconds * (1.0 + f64::from(times - 1) * (to - from))
    }

    /// Leaves the legs alone, so it can be done while walking or jumping.
    pub fn upper_body(&self) -> bool {
        let legs = [LOOSE, R_FOOT, R_FOOT + 1, L_FOOT, L_FOOT + 1, R_OUT, L_OUT];
        let used = |&(c, v): &(usize, f64)| v != 0.0 && (legs.contains(&c) || c == DROP && v > 0.3);
        !self.loops
            && self.steps.is_none()
            && self.travel.is_none()
            && !self.walls
            && !self.covers
            && !self.keys.iter().flat_map(|k| k.1).any(used)
    }

    /// Goes down on its feet, steps aside or climbs, which only a figure with knees can do.
    pub fn needs_knees(&self) -> bool {
        let set = |c: usize, v: f64| {
            let mut all = self.keys.iter().flat_map(|k| k.1);
            all.any(|&(k, x)| k == c && x >= v)
        };
        let steps = matches!(&self.steps, Some(s) if matches!(s.way, Way::Side | Way::Up));
        steps || self.sits || self.walls || self.covers || set(DROP, 0.3) && !set(LOOSE, 1.0)
    }

    /// The pose `u` (0..1) of the way through, mirrored for a left-handed figure.
    fn pose(&self, u: f64, left: bool) -> [f64; N] {
        // Key poses in full: standing, the table, and standing again (unless it stays down).
        let mut times = vec![0.0];
        let mut poses = vec![[0.0; N]];
        for (t, set) in self.keys {
            let mut p = *poses.last().expect("starts standing");
            if *t >= 1.0 && (self.loops || !self.stays()) {
                // Standing again, or at the start of the next stride.
                p = if self.loops { poses[0] } else { [0.0; N] };
            }
            for &(c, v) in *set {
                p[c] = v;
            }
            if *t <= 0.0 {
                poses[0] = p;
                continue;
            }
            times.push(*t);
            poses.push(p);
        }
        let mut out: [f64; N] =
            std::array::from_fn(|c| through(&times, &|i| poses[i][c], u.clamp(0.0, 1.0)));
        if left {
            for c in 0..4 {
                out.swap(R_ARM + c, L_ARM + c);
            }
            for c in 0..2 {
                out.swap(R_FOOT + c, L_FOOT + c);
            }
            out[TURN] = -out[TURN];
            out[LOOK] = -out[LOOK];
            (out[ROLL], out[ASIDE]) = (-out[ROLL], -out[ASIDE]);
            (out[R_OUT], out[L_OUT]) = (-out[L_OUT], -out[R_OUT]);
            out.swap(R_UP, L_UP);
        }
        out
    }

    /// How far it has come (0..1) at `u`, and how high it is in its jump (0..1).
    fn flight(&self, u: f64) -> (f64, f64) {
        if self.steps.is_some() {
            return (u.clamp(0.0, 1.0), 0.0);
        }
        if self.slides {
            let x = (u / 0.84).clamp(0.0, 1.0);
            return (1.0 - (1.0 - x).powf(1.6), 0.0);
        }
        match self.air {
            Some((a, b)) => {
                let p = ((u - a) / (b - a)).clamp(0.0, 1.0);
                (p, 4.0 * p * (1.0 - p))
            }
            None => {
                let p = ((u - 0.08) / 0.8).clamp(0.0, 1.0);
                (p * p * (3.0 - 2.0 * p), 0.0)
            }
        }
    }
}

/// A smooth curve through the values `v(i)` at `times[i]` that never overshoots them (monotone
/// cubic): it rests at every turning point and flows through the keys in between.
pub(crate) fn through(times: &[f64], v: &dyn Fn(usize) -> f64, t: f64) -> f64 {
    let n = times.len();
    let i = times.partition_point(|&x| x <= t).clamp(1, n - 1) - 1;
    let d = |i: usize| (v(i + 1) - v(i)) / (times[i + 1] - times[i]);
    let slope = |i: usize| {
        if i == 0 || i + 1 == n {
            return 0.0;
        }
        let (a, b) = (d(i - 1), d(i));
        if a * b <= 0.0 {
            0.0
        } else {
            2.0 * a * b / (a + b)
        }
    };
    let h = times[i + 1] - times[i];
    let u = ((t - times[i]) / h).clamp(0.0, 1.0);
    let (u2, u3) = (u * u, u * u * u);
    v(i) * (2.0 * u3 - 3.0 * u2 + 1.0)
        + slope(i) * h * (u3 - 2.0 * u2 + u)
        + v(i + 1) * (3.0 * u2 - 2.0 * u3)
        + slope(i + 1) * h * (u3 - u2)
}

/// An arm at rest: its joints, and which way is outward (+1 to the figure's right).
#[derive(Debug, Clone)]
pub(crate) struct Arm {
    pub shoulder: V3,
    pub elbow: Option<V3>,
    pub hand: V3,
    pub out: f64,
}

/// A figure ready to play one action.
#[derive(Debug, Clone)]
pub(crate) struct Performer {
    pub action: usize,
    pub left: bool,
    pub front: V3,
    pub legs: Vec<Leg>,
    pub arms: Vec<Arm>,
    /// Middle of the hips: the body leans and turns about it.
    pub hips: V3,
    pub floor: f64,
    /// Length of a leg, the unit of the pose tables.
    pub leg: f64,
    /// Height of a jump.
    pub height: f64,
    /// Corners of the parts, each with the joint it moves with (`None`: the body itself).
    pub shape: Vec<(Option<Joint>, V3)>,
    /// Height of the seat over the ground for a move that sits; 0 is the ground itself.
    pub seat: f64,
    /// How deep it goes for what it takes or puts down (0..1).
    pub low: f64,
    /// How long it has, in seconds.
    pub span: f64,
    /// How many times it does its thing.
    pub times: u32,
    /// For a move that goes step by step: the strides it makes and how far it goes (in the
    /// scene's units); 0 when it stays in place.
    pub strides: f64,
    pub distance: f64,
    /// What it gets over, and when its hands leave it.
    pub wall: Option<(crate::wall::Wall, f64)>,
    /// The pose it begins from, when that is not standing.
    pub from: Option<Box<From>>,
    /// Goes along crouched and does not stand up at its end.
    pub stays_down: bool,
    /// What it hides behind.
    pub cover: Option<Box<Cover>>,
    /// What it climbs instead of rungs.
    pub pole: Option<crate::wall::Pole>,
    /// Steps it takes out of the way and back, for a door.
    pub aside: Option<Aside>,
    /// How much further and higher than made its kick goes.
    pub kick: (f64, f64),
    /// How much of its way ahead it goes.
    pub lunge: f64,
    /// How much of everything it does (a light or a hard hit).
    pub much: f64,
    /// How far its upper body turns to whoever it is for, done from a saddle.
    pub twist: f64,
    /// An arm this move leaves to the one under it (a hand on the wheel as it shoots).
    pub keeps: Option<usize>,
    /// How far it comes up for this out of a pose that leans over, in degrees.
    pub raise: f64,
    /// Getting on or off the back of an animal, or sitting there.
    pub ride: Option<Box<crate::ride::Ride>>,
}

/// Down low as the move before left it: its pose, all worked out.
#[derive(Debug, Clone)]
pub(crate) struct From {
    p: [f64; N],
    /// Legs folded under it; feet flat on the ground however low it is; out of sight.
    fold: f64,
    flat: f64,
    hidden: f64,
    /// How long it takes to leave it, in seconds.
    long: f64,
}

/// A step away from its spot and back to it: where to, and the parts of the move it takes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Aside {
    pub by: V3,
    pub out: (f64, f64),
    pub back: (f64, f64),
}

impl Aside {
    /// How much of the way the body has gone at `u`.
    fn body(&self, u: f64) -> f64 {
        part(u, self.out) - part(u, self.back)
    }

    /// The same for a foot, and how high it is lifted (0..1). One foot goes after the other.
    fn foot(&self, u: f64, first: bool) -> (f64, f64) {
        let half = |(a, b): (f64, f64), first: bool| {
            let mid = 0.5 * (a + b);
            if first {
                (a, mid)
            } else {
                (mid, b)
            }
        };
        let (out, back) = (half(self.out, first), half(self.back, first));
        let up = |w: (f64, f64)| {
            let x = ((u - w.0) / (w.1 - w.0)).clamp(0.0, 1.0);
            4.0 * x * (1.0 - x)
        };
        (part(u, out) - part(u, back), up(out) + up(back))
    }
}

/// From 0 to 1, smoothly, over a part of a move.
fn part(u: f64, (a, b): (f64, f64)) -> f64 {
    let x = ((u - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A moment of the tables, worked out for this figure.
struct Channels {
    p: [f64; N],
    /// Strides made by then, and how much it goes along as against standing.
    strides: f64,
    in_it: f64,
    way: Option<(Way, V3, f64)>,
    fold: f64,
}

/// Where everything is at one moment.
pub(crate) struct Pose {
    /// The body, relative to the spot on the ground the figure has travelled to.
    pub body: M4,
    p: [f64; N],
    legs: Vec<(Q, f64)>,
    /// Arms that reach for something, and how much they do (0..1).
    reach: Vec<(Q, f64)>,
    grip: f64,
}

impl Performer {
    pub(crate) fn side(&self) -> V3 {
        cross(self.front, [0.0, 1.0, 0.0])
    }

    /// How far along its way the figure is (0..1).
    pub fn travel(&self, u: f64) -> f64 {
        if let Some((w, _)) = &self.wall {
            use crate::wall::Hang;
            let (x, _) = w.end();
            return match w.hang {
                Some(Hang::Along(d)) if d != 0.0 => u.clamp(0.0, 1.0),
                Some(Hang::Stay | Hang::Along(_)) => 1.0,
                // Straight up, or down again.
                _ if x.abs() < 0.1 || w.hang == Some(Hang::Drop) => part(u, (0.1, 0.5)),
                _ => w.hips(u).0 / x,
            };
        }
        if self.pole.is_some_and(|p| p.down) {
            return part(u, (0.04, 0.86)).powf(1.2);
        }
        ACTIONS[self.action].flight(u).0
    }

    /// The body's lean and turn alone, for a move done over a walk: the hips stay where the
    /// walk has them.
    pub fn upper(&self, u: f64) -> M4 {
        about(self.hips, &m_trs([0.0; 3], self.upper_turn(u), [1.0; 3]))
    }

    /// How the upper body is turned at `u`.
    pub fn upper_turn(&self, u: f64) -> Q {
        let mut p = self.table(u);
        p[TURN] += self.twist * self.hold(u);
        p[LEAN] -= self.raise * self.hold(u);
        self.bend(&p)
    }

    fn table(&self, u: f64) -> [f64; N] {
        let p = ACTIONS[self.action].pose(self.held(u), self.left);
        match self.much == 1.0 {
            true => p,
            false => p.map(|v| v * self.much),
        }
    }

    /// Turn of the body in a pose.
    fn bend(&self, p: &[f64; N]) -> Q {
        let lean = q_axis_angle(self.side(), -p[LEAN]);
        let lean = match p[ROLL] == 0.0 {
            true => lean,
            false => q_mul(q_axis_angle(self.front, p[ROLL]), lean),
        };
        q_mul(q_axis_angle([0.0, 1.0, 0.0], p[TURN]), lean)
    }

    /// How far it leans over, in degrees.
    pub fn leans(&self, u: f64) -> f64 {
        self.channels(u).p[LEAN]
    }

    /// How much of the arms such a move has taken over (0..1): it eases in and out of whatever
    /// they were doing.
    pub fn hold(&self, u: f64) -> f64 {
        let u = self.held(u);
        let x = (u.min(1.0 - u) / 0.18).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }

    /// When it shoots, in seconds from its start (`ateş`).
    pub fn shots(&self) -> Vec<f64> {
        let action = &ACTIONS[self.action];
        let (Some((from, to)), "ates" | "siperden-ates") = (action.again, action.names[0]) else {
            return Vec::new();
        };
        let natural = action.lasts(self.times);
        let (more, pace) = match self.span >= natural {
            true => (self.span - natural, 1.0),
            false => (0.0, self.span / natural),
        };
        let one = |k: u32| more + pace * action.seconds * (from + f64::from(k) * (to - from));
        (0..self.times).map(one).collect()
    }

    /// The moment of the pose table at `u`: more time than the move needs goes to its middle.
    fn held(&self, u: f64) -> f64 {
        let action = &ACTIONS[self.action];
        let natural = action.lasts(self.times);
        let more = match action.held {
            Some(_) => (self.span - natural).max(0.0),
            None => 0.0,
        };
        if more < 1e-9 && self.times < 2 || u >= 1.0 {
            return u;
        }
        // From here on in lengths of the pose table.
        let more = more / action.seconds;
        let mut t = u * (natural / action.seconds + more);
        if let Some((a, b)) = action.held {
            if t > b + more {
                t -= more;
            } else if t > a {
                t = a + (b - a) * (t - a) / (b + more - a);
            }
        }
        if let Some((from, to)) = action.again.filter(|w| t > w.0 && self.times > 1) {
            let done = ((t - from) / (to - from)).floor();
            t -= (to - from) * done.min(f64::from(self.times - 1));
        }
        t
    }

    /// Foot (or hand) `k` of a move that goes step by step, after `c` strides: how far it is
    /// from under the body along the way, in strides, and how far through its swing (0..1..0).
    fn step(&self, k: usize, c: f64) -> (f64, f64) {
        // Off a leg that hurts at once, and long on the other.
        let half = |k: usize| match ACTIONS[self.action].names[1] {
            "limp" if (k == 0) == self.left => 0.17,
            "limp" => 0.38,
            _ => 0.3,
        };
        let half = half(k);
        let n = self.strides;
        let goes = self.distance > 0.0;
        let phase = if k == 0 { 0.5 } else { 0.0 };
        // Moments the foot is right below the body; at the ends it stands there.
        let mid = |j: f64| {
            if goes {
                (phase + j).clamp(0.0, n)
            } else {
                phase + j
            }
        };
        let j = (c - phase).floor();
        let (a, b) = (mid(j), mid(j + 1.0));
        let stand = |m: f64| {
            if goes && k == 0 && (m <= 0.0 || m >= n) {
                0.0
            } else {
                half
            }
        };
        let (lift, land) = (a + stand(a), b - stand(b));
        if c <= lift || land <= lift {
            (a - c, 0.0)
        } else if c >= land {
            (b - c, 0.0)
        } else {
            let v = (c - lift) / (land - lift);
            let s = v * v * (3.0 - 2.0 * v);
            (a + (b - a) * s - c, 4.0 * v * (1.0 - v))
        }
    }

    /// How far down and how far back the hips of a figure that sits go.
    fn seat(&self) -> (f64, f64) {
        let n = self.legs.len().max(1) as f64;
        let mean = |f: &dyn Fn(&Leg) -> f64| self.legs.iter().map(f).sum::<f64>() / n;
        let knee = |l: &Leg| l.knee.unwrap_or(l.foot);
        let (thigh, shin) = (
            mean(&|l| len(sub(knee(l), l.hip))),
            mean(&|l| len(sub(l.foot, knee(l)))),
        );
        // Of the hips over the ground, and of the ankles where a foot is not part of the shin.
        let high = mean(&|l| l.hip[1]) - self.floor;
        let ankle = mean(&|l| l.foot[1]) - self.floor;
        // Hip to sole with a square knee; on a high seat the knees open instead.
        let seat = self.seat.min(0.98 * high);
        let square = thigh.hypot(shin);
        let up = seat - ankle;
        let most = (0.99 * (thigh + shin)).powi(2) - up * up;
        let back = (square * square - up * up).max((0.2 * high).powi(2));
        let ahead = mean(&|l| dot(sub(l.foot, l.hip), self.front));
        (high - seat, back.min(most.max(0.0)).sqrt() - ahead)
    }

    /// How far the legs are folded under it (0..1), `sat` of the way down to the ground.
    fn crossed(&self, sat: f64) -> f64 {
        if !ACTIONS[self.action].sits || self.seat > 0.0 {
            return 0.0;
        }
        let x = ((sat - 0.5) / 0.5).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }

    /// How much a foot goes with the shin rather than flat on the ground, sitting cross-legged.
    pub(crate) fn tucked(&self, u: f64) -> Option<f64> {
        let action = &ACTIONS[self.action];
        let was = self.leaves(u).map(|(f, x)| f.fold * (1.0 - x));
        let was = was.filter(|f| *f > 0.0);
        let own = action.sits && self.seat <= 0.0;
        let own = own.then(|| self.crossed(action.pose(self.held(u), false)[DROP]));
        own.map(|o| o.max(was.unwrap_or(0.0))).or(was)
    }

    /// Hip turn and knee bend of leg `k` sitting cross-legged: thigh out and ahead, shin back
    /// across, one foot in front of the other.
    fn folded(&self, k: usize) -> (Q, f64) {
        let leg = &self.legs[k];
        let out = scale(
            self.side(),
            dot(sub(leg.hip, self.hips), self.side()).signum(),
        );
        let bend = [112.0f64, 136.0][k.min(1)];
        let level = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            add(scale(self.front, c), scale(out, s))
        };
        // Columns: where down, back and the third axis of a straight leg go.
        let thigh = norm(add(level(42.0), [0.0, 0.08, 0.0]));
        let across = level(42.0 - 90.0);
        let across = norm(sub(across, scale(thigh, dot(across, thigh))));
        let from = [[0.0, -1.0, 0.0], scale(self.front, -1.0)];
        let basis = |a: V3, b: V3| {
            let c = cross(a, b);
            [
                a[0], a[1], a[2], 0.0, b[0], b[1], b[2], 0.0, c[0], c[1], c[2], 0.0, 0.0, 0.0, 0.0,
                1.0,
            ]
        };
        let back = m_inverse(&basis(from[0], from[1])).unwrap_or(M_ID);
        let (_, q, _) = m_decompose(&m_mul(&basis(thigh, across), &back));
        (q, -bend)
    }

    /// Shoulder turn and elbow bend that bring a hand to a point (in the body's frame).
    pub(crate) fn arm_to(&self, arm: &Arm, hand: V3) -> (Q, f64) {
        let reaching = Leg {
            hip: arm.shoulder,
            knee: arm.elbow,
            foot: arm.hand,
            half_foot: 0.0,
            back: true,
        };
        // Overhead as well as below: swung there as seen from the side, then on aside to where the
        // point really is.
        let (v, side) = (sub(hand, arm.shoulder), self.side());
        let flat = sub(v, scale(side, dot(v, side)));
        let flat = scale(flat, len(v) / len(flat).max(1e-9));
        let (swing, bend) = reaching.angles(self.front, add(arm.shoulder, flat));
        let (axis, cos) = (cross(flat, v), dot(flat, v) / dot(v, v).max(1e-12));
        let mut q = q_axis_angle(side, swing);
        if len(axis) > 1e-9 {
            let aside = q_axis_angle(axis, cos.clamp(-1.0, 1.0).acos().to_degrees());
            q = q_mul(aside, q);
        }
        (q, bend)
    }

    /// What the tables say for `u`, with all that is measured worked in.
    fn channels(&self, u: f64) -> Channels {
        let action = &ACTIONS[self.action];
        let mut p = self.table(u);
        for foot in [R_FOOT, L_FOOT] {
            p[foot] *= self.kick.0;
            p[foot + 1] *= self.kick.1;
        }
        p[FWD] *= self.lunge;
        // Step by step: one table per stride, getting in and out of it from standing.
        let mut strides = u.clamp(0.0, 1.0) * self.strides;
        if self.pole.is_some_and(|p| p.down) {
            strides = 0.0;
        }
        let mut in_it = 1.0;
        if action.steps.is_some() {
            p = action.pose(
                if u >= 1.0 && self.distance <= 0.0 {
                    1.0
                } else if self.left && action.names[0] == "topalla" {
                    // The other foot comes half a stride later.
                    (strides + 0.5).fract()
                } else {
                    strides.fract()
                },
                self.left,
            );
            if self.distance > 0.0 && !action.floats && !action.drags() {
                let x = match self.pole {
                    // Up a pole it stays on it; off it only at the bottom.
                    Some(p) if p.down => ((1.0 - u) / 0.24).clamp(0.0, 1.0),
                    Some(p) if p.held => 1.0,
                    Some(_) => (strides / 0.4).clamp(0.0, 1.0),
                    None => {
                        let on = if self.from.is_some() { 1.0 } else { strides };
                        let off = if self.stays_down {
                            1.0
                        } else {
                            self.strides - strides
                        };
                        (on.min(off) / 0.4).clamp(0.0, 1.0)
                    }
                };
                in_it = x * x * (3.0 - 2.0 * x);
                // Out of standing and back to it, or for a crawl lying still.
                let still = match action.stays() {
                    true => find("yatik").map_or([0.0; N], |i| ACTIONS[i].pose(0.0, self.left)),
                    false => [0.0; N],
                };
                p = std::array::from_fn(|c| still[c] + (p[c] - still[c]) * in_it);
            }
        }
        if let Some(c) = &self.cover {
            self.covered(c, &mut p);
        }
        let way = action.steps.map(|s| {
            let long = if self.distance > 0.0 {
                self.distance / self.strides
            } else {
                s.stride * self.leg
            };
            let right = if self.left { -1.0 } else { 1.0 };
            let dir = match s.way {
                Way::Ahead => self.front,
                Way::Back => scale(self.front, -1.0),
                Way::Side => scale(self.side(), right),
                Way::Up => [0.0, 1.0, 0.0],
            };
            (s.way, dir, long)
        });
        let climbs = matches!(way, Some((Way::Up, ..)));
        let sat = p[DROP];
        if action.reaches {
            for c in [DROP, FWD, LEAN, NOD, r(SWING), l(SWING), r(ELBOW), l(ELBOW)] {
                p[c] *= self.low;
            }
        }
        if action.sits {
            // Feet stay where they are; the hips go down, and back until the knees are square.
            let (down, back) = self.seat();
            (p[DROP], p[FWD]) = (sat * down / self.leg, -sat * back / self.leg);
        }
        let fold = self.crossed(sat);
        if let Some((_, _, long)) = way.filter(|_| !climbs && !action.floats) {
            // Low enough for the legs to reach where the feet stand.
            let wide = (0.3 * long / self.leg).min(0.9);
            p[DROP] += (1.0 - (1.0 - wide * wide).sqrt() + 0.015) * in_it;
        }
        let mut fold = fold;
        if let Some((from, x)) = self.leaves(u) {
            let was = from.p;
            let falls = action.names[0] == "ol" && !action.sits;
            let (drop, loose) = (p[DROP], p[LOOSE]);
            p = std::array::from_fn(|c| was[c] + (p[c] - was[c]) * x);
            if falls && was[LOOSE] < 0.5 {
                // It does not get up to fall down.
                p[DROP] = p[DROP].max(was[DROP].max(drop) * (1.0 - loose) + p[DROP] * loose);
            }
            fold = fold.max(from.fold * (1.0 - x));
        }
        Channels {
            p,
            strides,
            in_it,
            way,
            fold,
        }
    }

    /// The pose it comes from, and how far it has left that (0..1).
    fn leaves(&self, u: f64) -> Option<(&From, f64)> {
        let from = self.from.as_deref()?;
        let x = part(u * self.span, (0.0, from.long));
        (x < 1.0).then_some((from, x))
    }

    /// Begins as `other` is at `u` of its own way, unless that is how it begins anyway.
    pub fn begin_from(&mut self, other: &Performer, u: f64) {
        let was = other.channels(u);
        let own = self.channels(0.0);
        let same = |c: usize| (was.p[c] - own.p[c]).abs() < if c == DROP { 0.01 } else { 1.0 };
        if (0..N).all(same) && (was.fold - own.fold).abs() < 0.01 {
            return;
        }
        let falls = ACTIONS[self.action].names[0] == "ol";
        self.from = Some(Box::new(From {
            p: was.p,
            fold: was.fold,
            flat: other.flat(u),
            hidden: other.hidden(u).unwrap_or(0.0),
            long: (if falls { 0.5 } else { 0.45 } * self.span).min(0.5),
        }));
    }

    /// How flat its feet stay however low its body is (0..1).
    pub(crate) fn flat(&self, u: f64) -> f64 {
        let kneels = matches!(ACTIONS[self.action].names[1], "sar-bacak" | "sar-baska");
        let own = if self.cover.is_some() || kneels {
            1.0
        } else {
            0.0
        };
        match self.leaves(u) {
            Some((from, x)) => from.flat + (own - from.flat) * x,
            None => own,
        }
    }

    pub fn pose(&self, u: f64) -> Pose {
        let action = &ACTIONS[self.action];
        let Channels {
            p,
            strides,
            in_it,
            way,
            fold,
        } = self.channels(u);
        let slumps = action.sits && action.names[0] == "ol";
        let climbs = matches!(way, Some((Way::Up, ..)));
        let kneels = matches!(action.names[1], "sar-bacak" | "sar-baska");
        if let Some((w, let_go)) = &self.wall {
            return self.over(w, *let_go, u, p);
        }
        if let Some(r) = self.ride.as_ref().filter(|r| r.phase != Phase::Fall) {
            return self.astride(r, u, p);
        }
        let turn = self.bend(&p);
        let lift = action.flight(u).1 * self.height;
        // Without knees a figure cannot go down.
        let bends = self.legs.iter().any(|l| l.knee.is_some());
        let drop = if bends { p[DROP] * self.leg } else { 0.0 };
        let lean = about(self.hips, &m_trs([0.0; 3], turn, [1.0; 3]));
        let at = |y: f64| {
            let mut t = add(scale(self.front, p[FWD] * self.leg), [0.0, y, 0.0]);
            if p[ASIDE] != 0.0 {
                t = add(t, scale(self.side(), p[ASIDE] * self.leg));
            }
            if let Some(a) = &self.aside {
                t = add(t, scale(a.by, a.body(u)));
            }
            m_mul(&m_trs(t, QI, [1.0; 3]), &lean)
        };
        let mut pose = Pose {
            body: at(0.0),
            p,
            legs: Vec::new(),
            reach: Vec::new(),
            grip: 0.0,
        };
        // Lowest point of the body, arms and head, or of the legs, with the hips at rest height.
        let lowest = |pose: &Pose, legs: bool| {
            self.shape
                .iter()
                .filter(|(j, _)| legs == matches!(j, Some(Joint::Thigh(_) | Joint::Shin(_))))
                .map(|(j, q)| m_point(&m_mul(&pose.body, &self.limb(pose, *j)), *q)[1])
                .fold(f64::INFINITY, f64::min)
        };
        // Long arms touch the floor before the body is all the way down: never go through it.
        let upper = if action.floats {
            f64::NEG_INFINITY
        } else {
            self.floor - lowest(&pose, false)
        };
        let y = (lift - drop).max(upper);
        let body = at(y);
        let inv = m_inverse(&body).unwrap_or(M_ID);
        pose.legs = self
            .legs
            .iter()
            .enumerate()
            .map(|(k, leg)| {
                let c = if k == 0 { L_FOOT } else { R_FOOT };
                let step = add(
                    scale(self.front, p[c] * self.leg),
                    [0.0, p[c + 1] * self.leg + lift, 0.0],
                );
                let mut foot = add(leg.foot, step);
                let out = p[if k == 0 { L_OUT } else { R_OUT }];
                if out != 0.0 {
                    foot = add(foot, scale(self.side(), out * self.leg));
                }
                if let Some(a) = &self.aside {
                    // The foot on the side it goes to goes first.
                    let right = dot(a.by, self.side()) > 0.0;
                    let (way, up) = a.foot(u, (k == 1) == right);
                    foot = add(foot, scale(a.by, way));
                    foot[1] += 0.1 * self.leg * up;
                }
                if let Some((_, dir, long)) = way.filter(|_| !action.floats) {
                    let (off, up) = self.step(k, strides);
                    foot = add(foot, scale(dir, off * long));
                    if climbs {
                        // Up on the rungs, stepping out a little to get past the next one.
                        let ahead = self.pole.map_or(0.3, |p| p.ahead - 0.1);
                        let on = add(scale(self.front, ahead - 0.12 * up), [0.0, 0.25, 0.0]);
                        foot = add(foot, scale(on, self.leg * in_it));
                        if let Some(p) = self.pole {
                            // Both soles against it.
                            let out = dot(sub(leg.foot, self.hips), self.side());
                            let to = (p.aside + 0.07 * out.signum()) * self.leg;
                            foot = add(foot, scale(self.side(), (to - out) * in_it));
                        }
                    } else {
                        foot[1] += 0.09 * self.leg * up;
                    }
                }
                let ground = m_point(&inv, foot);
                let tuck = p[TUCK] * self.leg;
                let mut with_body = add(
                    leg.foot,
                    add(scale(self.front, 0.3 * tuck), [0.0, tuck, 0.0]),
                );
                let drawn = p[if k == 0 { L_UP } else { R_UP }];
                if drawn != 0.0 || p[BACK] != 0.0 {
                    let back = -p[BACK].to_radians().sin() * self.leg;
                    with_body = add(with_body, scale(self.front, back));
                    with_body[1] += drawn * self.leg;
                }
                let to = lerp(ground, with_body, p[LOOSE].clamp(0.0, 1.0));
                let (mut hip, knee) =
                    match self.cover.is_some() || self.from.is_some() || slumps || kneels {
                        true => leg.reach_aside(self.front, to),
                        false => leg.reach(self.front, to),
                    };
                if drawn != 0.0 {
                    // The knee out to the side of the body, not under it.
                    let axis = norm(sub(with_body, leg.hip));
                    let x = (drawn / 0.03).clamp(0.0, 1.0);
                    let out = if k == 0 { -1.0 } else { 1.0 };
                    let turn = 78.0 * out * x * x * (3.0 - 2.0 * x);
                    hip = q_mul(q_axis_angle(axis, turn), hip);
                }
                if fold <= 0.0 {
                    return (hip, knee);
                }
                let (folded, bent) = self.folded(k);
                (q_lerp(hip, folded, fold), knee + (bent - knee) * fold)
            })
            .collect();
        if p[GRIP] > 0.0 && pose.legs.len() == self.arms.len() {
            // Hands on the knees, a little up the thigh.
            pose.grip = p[GRIP].min(1.0);
            pose.reach = (0..self.arms.len())
                .map(|k| {
                    let leg = &self.legs[k];
                    let knee = sub(leg.knee.unwrap_or(leg.foot), leg.hip);
                    let on = add(leg.hip, scale(q_rot(pose.legs[k].0, knee), 0.8));
                    let up = m_dir(&inv, [0.0, 0.12 * self.leg, 0.0]);
                    self.arm_to(&self.arms[k], add(on, up))
                })
                .collect();
        }
        if let Some((_, dir, long)) = way.filter(|_| climbs) {
            pose.grip = in_it;
            pose.reach = self
                .arms
                .iter()
                .enumerate()
                .map(|(k, arm)| {
                    // Each hand goes with the foot of the other side.
                    let (off, up) = self.step(1 - k.min(1), strides);
                    let length = len(sub(arm.hand, arm.shoulder));
                    let rung = add(
                        scale(self.front, 0.3 * self.leg + (0.1 - 0.12 * up) * length),
                        [0.0, 0.42 * length, 0.0],
                    );
                    let mut hand = add(add(arm.shoulder, rung), scale(dir, off * long));
                    if let Some(p) = self.pole {
                        // One above the other around it.
                        let from = sub(hand, self.hips);
                        let ahead = p.ahead * self.leg - 0.05 * up * length;
                        let aside = p.aside * self.leg + 0.03 * self.leg * arm.out;
                        let there = add(
                            scale(self.front, ahead - dot(from, self.front)),
                            scale(self.side(), aside - dot(from, self.side())),
                        );
                        hand = add(hand, there);
                    }
                    self.arm_to(arm, m_point(&inv, hand))
                })
                .collect();
        }
        let loose = p[LOOSE].clamp(0.0, 1.0);
        pose.body = body;
        if fold > 0.0 {
            // On the ground: as low as its folded legs let it.
            let up = self.floor - lowest(&pose, true);
            pose.body = at(y + up.max(0.0));
        }
        if loose > 0.0 && !action.floats {
            // Lying or rolling: whatever is lowest touches the ground.
            pose.body = at(0.0);
            let rest = upper.max(self.floor - lowest(&pose, true)) + p[HOVER] * self.leg;
            pose.body = at((y * (1.0 - loose) + rest * loose).max(upper));
        }
        if let Some(r) = &self.ride {
            // Out of the saddle, and down beside it.
            let sat = self.astride(r, 1.0, [0.0; N]);
            let w = r.astride(u);
            for (leg, (hip, knee)) in pose.legs.iter_mut().zip(sat.legs) {
                *leg = (q_lerp(leg.0, hip, w), leg.1 + (knee - leg.1) * w);
            }
            // The hands let go of the reins.
            for &(c, v) in RIDES[0].1.iter().filter(|k| k.0 >= R_ARM) {
                pose.p[c] += (v - pose.p[c]) * w;
            }
            let off = self.place(r.falls(u), r.side);
            pose.body = m_mul(&m_trs(off, QI, [1.0; 3]), &pose.body);
        }
        pose
    }

    /// A place told ahead, up and out to the side it gets on from, in leg lengths.
    pub(crate) fn place(&self, [x, y, z]: [f64; 3], left: f64) -> V3 {
        let side = scale(self.side(), -left * z * self.leg);
        let ahead = scale(self.front, x * self.leg);
        add(add(ahead, side), [0.0, y * self.leg, 0.0])
    }

    /// Getting onto a back and off it, the legs on either side of it in between.
    fn astride(&self, r: &crate::ride::Ride, u: f64, mut p: [f64; N]) -> Pose {
        p[LEAN] += r.lean(u);
        p[ROLL] += r.tilt(u);
        let up = [0.0, 1.0, 0.0];
        let turn = q_mul(q_axis_angle(up, r.turn(u)), self.bend(&p));
        let body = m_mul(
            &m_trs(self.place(r.hips(u), r.side), QI, [1.0; 3]),
            &about(self.hips, &m_trs([0.0; 3], turn, [1.0; 3])),
        );
        let inv = m_inverse(&body).unwrap_or(M_ID);
        let there = |at: [f64; 3]| m_point(&inv, add(self.hips, self.place(at, r.side)));
        let near = |k: usize| (k == 0) == (r.side > 0.0);
        let legs = self.legs.iter().enumerate();
        // A leg swung over a motorbike goes up behind it, past the hips' height out to the side;
        // one slumped forward in a seat has its feet as high as its hips, as the body sees it.
        let over = matches!(r.seat, crate::ride::Seat::Bike)
            || matches!(r.phase, Phase::Slump | Phase::Leap);
        let legs = legs.map(|(k, leg)| match there(r.foot(u, near(k))) {
            at if over => leg.reach_aside(self.front, at),
            at => leg.reach(self.front, at),
        });
        Pose {
            legs: legs.collect(),
            reach: (0..self.arms.len())
                .map(|k| self.arm_to(&self.arms[k], there(r.hands(near(k), u))))
                .collect(),
            grip: r.grip(u),
            body,
            p,
        }
    }

    /// Getting over a wall: the hips, feet and hands where `w` has them.
    fn over(&self, w: &crate::wall::Wall, let_go: f64, u: f64, mut p: [f64; N]) -> Pose {
        if let Some((lean, nod)) = w.lean(u) {
            (p[LEAN], p[NOD]) = (lean, nod);
        }
        let unit = self.leg;
        let place = |(x, y): (f64, f64)| add(scale(self.front, x * unit), [0.0, y * unit, 0.0]);
        // The body's track takes it along in a straight line; all else is from there.
        let along = match w.hang {
            Some(crate::wall::Hang::Along(d)) => scale(self.side(), d * unit),
            _ => [0.0; 3],
        };
        let there = scale(add(place(w.end()), along), self.travel(u));
        // Sideways, hand over hand: the body goes steadily, hands and feet take turns.
        let gone = scale(along, u.clamp(0.0, 1.0));
        let long = match ACTIONS[self.action].steps {
            Some(_) if self.distance > 0.0 => self.distance / self.strides,
            Some(s) => s.stride * self.leg,
            None => 0.0,
        };
        let right = if self.left { -1.0 } else { 1.0 };
        let shift = |k: usize, most: f64| {
            if long == 0.0 {
                return [0.0; 3];
            }
            let (off, up) = self.step(k, u.clamp(0.0, 1.0) * self.strides);
            let aside = scale(self.side(), right * off * long * most);
            add(add(gone, aside), [0.0, 0.07 * unit * up * most, 0.0])
        };
        let lean = about(self.hips, &m_trs([0.0; 3], self.bend(&p), [1.0; 3]));
        let at = add(sub(place(w.hips(u)), there), gone);
        let body = m_mul(&m_trs(at, QI, [1.0; 3]), &lean);
        let inv = m_inverse(&body).unwrap_or(M_ID);
        let first = usize::from(!self.left);
        let legs = self.legs.iter().enumerate().map(|(k, leg)| {
            let step = add(sub(place(w.foot(u, k == first)), there), shift(k, 0.7));
            leg.reach(self.front, m_point(&inv, add(leg.foot, step)))
        });
        let mut pose = Pose {
            body,
            p,
            legs: legs.collect(),
            reach: Vec::new(),
            grip: 0.0,
        };
        if let Some((from, on, _)) = w.hold() {
            let x = ((u - from) / (on - from)).clamp(0.0, 1.0);
            let y = ((u - let_go) / 0.14).clamp(0.0, 1.0);
            let s = |x: f64| x * x * (3.0 - 2.0 * x);
            pose.grip = s(x) * (1.0 - s(y));
            pose.reach = (0..self.arms.len())
                .map(|k| {
                    let at = add(sub(self.on_wall(w, k), there), shift(1 - k.min(1), 1.0));
                    self.arm_to(&self.arms[k], m_point(&inv, at))
                })
                .collect();
        }
        pose
    }

    /// Where a hand goes on a wall, from the spot the figure starts at.
    fn on_wall(&self, w: &crate::wall::Wall, k: usize) -> V3 {
        let (x, y) = w.hands();
        let side = self.side();
        let ahead = dot(self.hips, self.front) + x * self.leg;
        add(
            add(
                scale(self.front, ahead),
                scale(side, dot(self.arms[k].shoulder, side)),
            ),
            [0.0, self.floor + (y + 0.03) * self.leg, 0.0],
        )
    }

    /// When its hands come off the wall: as soon as they cannot reach it any more.
    pub fn leaves_wall(&self, w: &crate::wall::Wall) -> f64 {
        let Some((_, on, most)) = w.hold() else {
            return 0.0;
        };
        if w.hang.is_some() {
            return most;
        }
        let lean = |u: f64| {
            let p = ACTIONS[self.action].pose(u, self.left);
            self.over(w, 1.0, u, p).body
        };
        let reaches = |u: f64| {
            let (x, y) = w.end();
            let end = add(scale(self.front, x * self.leg), [0.0, y * self.leg, 0.0]);
            let there = scale(end, w.hips(u).0 / x);
            let body = lean(u);
            (0..self.arms.len()).all(|k| {
                let arm = &self.arms[k];
                let joint = arm.elbow.unwrap_or(arm.hand);
                let long = len(sub(joint, arm.shoulder)) + len(sub(arm.hand, joint));
                let to = sub(self.on_wall(w, k), there);
                len(sub(m_point(&body, arm.shoulder), to)) <= 1.03 * long
            })
        };
        (0..=60)
            .map(|i| on + (most - on) * f64::from(i) / 60.0)
            .skip_while(|&u| u < 0.5 * (on + most) && !reaches(u))
            .take_while(|&u| reaches(u))
            .last()
            .unwrap_or(on)
    }

    /// Rotation of a joint about itself, in the frame of the figure at rest.
    pub fn joint(&self, pose: &Pose, j: Joint) -> Q {
        let (p, side, up) = (&pose.p, self.side(), [0.0, 1.0, 0.0]);
        let arm = |k: usize| if k == 0 { L_ARM } else { R_ARM };
        match j {
            Joint::Neck | Joint::Tail => QI,
            Joint::Head => q_mul(q_axis_angle(up, p[LOOK]), q_axis_angle(side, -p[NOD])),
            Joint::Arm(k) => {
                let (c, out) = (arm(k), self.arms[k].out);
                let q = q_mul(
                    q_axis_angle(up, -out * p[c + OUT]),
                    q_mul(
                        q_axis_angle(self.front, -out * p[c + SIDE]),
                        q_axis_angle(side, p[c + SWING]),
                    ),
                );
                match pose.reach.get(k) {
                    Some((reach, _)) => q_lerp(q, *reach, pose.grip),
                    None => q,
                }
            }
            Joint::Forearm(k) => {
                let bend = p[arm(k) + ELBOW];
                let bend = match pose.reach.get(k) {
                    Some((_, reach)) => bend + (reach - bend) * pose.grip,
                    None => bend,
                };
                q_axis_angle(side, bend)
            }
            Joint::Thigh(k) => pose.legs[k].0,
            Joint::Shin(k) => q_axis_angle(side, pose.legs[k].1),
        }
    }

    /// How a part moves against the body (not counting the body's own movement).
    fn limb(&self, pose: &Pose, j: Option<Joint>) -> M4 {
        let turn = |at: V3, j: Joint| about(at, &m_trs([0.0; 3], self.joint(pose, j), [1.0; 3]));
        match j {
            Some(Joint::Arm(k)) => turn(self.arms[k].shoulder, Joint::Arm(k)),
            Some(Joint::Forearm(k)) => m_mul(
                &turn(self.arms[k].shoulder, Joint::Arm(k)),
                &turn(
                    self.arms[k].elbow.unwrap_or(self.arms[k].shoulder),
                    Joint::Forearm(k),
                ),
            ),
            Some(Joint::Thigh(k)) => turn(self.legs[k].hip, Joint::Thigh(k)),
            Some(Joint::Shin(k)) => m_mul(
                &turn(self.legs[k].hip, Joint::Thigh(k)),
                &turn(
                    self.legs[k].knee.unwrap_or(self.legs[k].hip),
                    Joint::Shin(k),
                ),
            ),
            Some(Joint::Head | Joint::Neck | Joint::Tail) | None => M_ID,
        }
    }
}

impl Leg {
    /// The same for a body bent down so far that the foot may be anywhere but below the hip: as seen
    /// from the side, then swung aside to where it really is.
    fn reach_aside(&self, front: V3, target: V3) -> (Q, f64) {
        let side = cross(front, [0.0, 1.0, 0.0]);
        let own = dot(sub(self.foot, self.hip), side);
        let v = sub(sub(target, self.hip), scale(side, own));
        let flat = sub(v, scale(side, dot(v, side)));
        let flat = scale(flat, len(v) / len(flat).max(1e-9));
        let (swing, knee) = self.angles(front, add(self.hip, flat));
        let hip = q_axis_angle(side, swing);
        let (axis, cos) = (cross(flat, v), dot(flat, v) / dot(v, v).max(1e-12));
        if len(axis) < 1e-9 {
            return (hip, knee);
        }
        let aside = q_axis_angle(axis, cos.clamp(-1.0, 1.0).acos().to_degrees());
        (q_mul(aside, hip), knee)
    }

    /// Hip rotation and knee angle that put the sole at `target` (in the body's frame at rest).
    pub(crate) fn reach(&self, front: V3, target: V3) -> (Q, f64) {
        let side = cross(front, [0.0, 1.0, 0.0]);
        let v = sub(target, self.hip);
        // Tilt the leg sideways to the target's plane, then solve it seen from the side.
        let across = dot(v, side) - dot(sub(self.foot, self.hip), side);
        let (tilt, down) = if v[1] < 0.0 {
            (-across.atan2(-v[1]).to_degrees(), across.hypot(v[1]))
        } else {
            (0.0, -v[1])
        };
        let flat = add(
            self.hip,
            add(scale(front, dot(v, front)), [0.0, -down, 0.0]),
        );
        let (hip, knee) = self.angles(front, flat);
        (
            q_mul(q_axis_angle(front, tilt), q_axis_angle(side, hip)),
            knee,
        )
    }
}
