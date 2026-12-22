// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! The motion script. One line per motion, Turkish or English keywords:
//!
//! ```text
//! süre 4                      # duration in seconds (default: end of the last motion)
//! fps 24                      # sample rate of the baked animation (default 30)
//! kapi: döndür z 0 90, 0..1.5, yumuşak, menteşe=(1,0,0)
//! araba: git (0,0,0) (10,0,0), 0..4
//! pervane: döndür z 360, 0..1, tekrar
//! lamba: ölçekle 1 1.3, 0..0.5, git-gel, tekrar=4
//! ```

pub use crate::beat::Tempo;
use crate::math::{len, V3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ease {
    Linear,
    Smooth,
    In,
    Out,
    Bounce,
    Step,
    /// Up and back down in one play (a hop): 4s(1-s), peaking halfway.
    Hop,
    /// One full swing each way: sin(2πs).
    Wave,
    /// A beat: up fast right at the start, then easing back down (a heartbeat, a speaker cone).
    Pulse,
}

impl Ease {
    pub fn apply(self, s: f64) -> f64 {
        let s = s.clamp(0.0, 1.0);
        match self {
            Ease::Linear => s,
            Ease::Smooth => s * s * (3.0 - 2.0 * s),
            Ease::In => s * s,
            Ease::Out => 1.0 - (1.0 - s) * (1.0 - s),
            Ease::Step => {
                if s < 1.0 {
                    0.0
                } else {
                    1.0
                }
            }
            Ease::Hop => 4.0 * s * (1.0 - s),
            Ease::Wave => (std::f64::consts::TAU * s).sin(),
            Ease::Pulse => {
                const ATTACK: f64 = 0.08;
                if s < ATTACK {
                    s / ATTACK
                } else {
                    ((1.0 - s) / (1.0 - ATTACK)).powi(2)
                }
            }
            Ease::Bounce => {
                // Standard "bounce out".
                let (n, d) = (7.5625, 2.75);
                if s < 1.0 / d {
                    n * s * s
                } else if s < 2.0 / d {
                    let s = s - 1.5 / d;
                    n * s * s + 0.75
                } else if s < 2.5 / d {
                    let s = s - 2.25 / d;
                    n * s * s + 0.9375
                } else {
                    let s = s - 2.625 / d;
                    n * s * s + 0.984375
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// Offset from the rest position, from -> to.
    Move(V3, V3),
    /// Rotation about an axis, angle from -> to in degrees.
    Rotate(V3, f64, f64),
    /// Scale factor (per axis), from -> to.
    Scale(V3, V3),
    /// Offset along a smooth curve through these points (at constant speed).
    Path(Path),
    /// Keep turning to face a point or another node (cameras, heads, turrets).
    Look(Look),
    /// Hop straight up by this height and land again (up is the scene's up axis).
    Hop(f64),
    /// Tremble around the rest position with this amplitude.
    Shake(f64),
    /// A walk cycle: the node travels and bobs, its legs (and arms) swing in turn.
    Walk(Box<Walk>),
    /// Knee or elbow bend of a walk (made by `yürü`, not written directly).
    Bend(Bend),
    /// Hip or knee of a walk over uneven ground (made by `yürü`, not written directly).
    Step(Step),
    /// A game character's move: punch, roll, idle...
    Act(Box<Act>),
    /// A four-legged figure's walk or move (made from `yürü`, `saldır`... when the body is one).
    Beast(Box<Beast>),
    /// A limb of such a move (made by it, not written directly).
    Limb(Joint),
    /// What a figure's face or hands do meanwhile: blink, talk, smile, make a fist.
    Face(Box<crate::face::Face>),
    /// A clip of another model, played by a figure.
    Play(Box<Play>),
}

/// A part of a figure that turns. 0 is the left one, 1 the right one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Joint {
    Head,
    Arm(usize),
    Forearm(usize),
    Thigh(usize),
    Shin(usize),
    Neck,
    Tail,
}

/// What a four-legged figure does. Its fore legs are the `arms` of its parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Beast {
    pub limbs: Limbs,
    pub doing: BeastDoing,
    /// The figure's own front; `None` = +X.
    pub dir: Option<V3>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BeastDoing {
    Go(crate::beast::Pace, Box<Walk>),
    Act(Box<Act>),
}

/// The parts of a figure, each pair left then right; empty when not given.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Limbs {
    pub legs: Vec<String>,
    pub knees: Vec<String>,
    pub arms: Vec<String>,
    pub elbows: Vec<String>,
    pub head: Option<String>,
    pub neck: Option<String>,
    pub tail: Option<String>,
    /// Of a face made of parts: eyes and brows, left then right, the mouth and the jaw.
    pub eyes: Vec<String>,
    pub brows: Vec<String>,
    pub mouth: Option<String>,
    pub jaw: Option<String>,
    /// Which way it is made to face, told once for all its moves.
    pub front: Option<V3>,
    /// On four legs: `arms` and `elbows` are the fore legs.
    pub four: bool,
    /// `otomatik`: find the parts by the names of the bones.
    pub auto: bool,
    /// What the script calls a figure whose parts were found that way.
    pub called: Option<String>,
}

impl Limbs {
    /// Every part with the one it hangs from; `body` holds the upper ones.
    pub fn holders(&self, body: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (upper, lower) in [(&self.legs, &self.knees), (&self.arms, &self.elbows)] {
            out.extend(upper.iter().map(|p| (p.clone(), body.to_string())));
            out.extend(lower.iter().cloned().zip(upper.iter().cloned()));
        }
        let holds_head = self.neck.as_deref().unwrap_or(body);
        out.extend(self.neck.iter().map(|n| (n.clone(), body.to_string())));
        out.extend(
            self.head
                .iter()
                .map(|h| (h.clone(), holds_head.to_string())),
        );
        out.extend(self.tail.iter().map(|t| (t.clone(), body.to_string())));
        let holds_face = self.head.as_deref().unwrap_or(body);
        let face = self.eyes.iter().chain(&self.brows);
        let face = face.chain(&self.mouth).chain(&self.jaw);
        out.extend(face.map(|p| (p.clone(), holds_face.to_string())));
        out
    }

    /// Takes one `bacaklar=sol sag` style option; false for keys it does not know.
    fn option(&mut self, key: &str, v: &str) -> Result<bool, String> {
        match key {
            "bacaklar" | "bacak" | "legs" => self.legs = pair("bacaklar", v)?,
            "kollar" | "kol" | "arms" => self.arms = pair("kollar", v)?,
            "dizler" | "diz" | "alt-bacaklar" | "knees" | "shins" => {
                self.knees = pair("dizler", v)?
            }
            "dirsekler" | "dirsek" | "on-kollar" | "elbows" | "forearms" => {
                self.elbows = pair("dirsekler", v)?
            }
            "on-bacaklar" | "front-legs" | "forelegs" => {
                self.arms = pair("ön-bacaklar", v)?;
                self.four = true;
            }
            "on-dizler" | "front-knees" => self.elbows = pair("ön-dizler", v)?,
            "arka-bacaklar" | "hind-legs" | "back-legs" => self.legs = pair("arka-bacaklar", v)?,
            "arka-dizler" | "hind-knees" | "back-knees" => self.knees = pair("arka-dizler", v)?,
            "boyun" | "neck" => self.neck = Some(v.trim_matches('"').to_string()),
            "kuyruk" | "tail" => self.tail = Some(v.trim_matches('"').to_string()),
            "kafa" | "bas" | "head" => self.head = Some(v.trim_matches('"').to_string()),
            "gozler" | "goz" | "eyes" => self.eyes = pair("gözler", v)?,
            "kaslar" | "kas" | "brows" => self.brows = pair("kaşlar", v)?,
            "agiz" | "mouth" => self.mouth = Some(v.trim_matches('"').to_string()),
            "cene" | "jaw" => self.jaw = Some(v.trim_matches('"').to_string()),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Fills in what is missing from the figure's own parts. Parts given here keep to
    /// themselves: own legs do not get the figure's knees.
    pub fn fill(&mut self, from: &Limbs) {
        for (upper, lower, u, l) in [
            (&mut self.legs, &mut self.knees, &from.legs, &from.knees),
            (&mut self.arms, &mut self.elbows, &from.arms, &from.elbows),
        ] {
            if upper.is_empty() {
                upper.clone_from(u);
                if lower.is_empty() {
                    lower.clone_from(l);
                }
            }
        }
        if self.head.is_none() {
            self.head.clone_from(&from.head);
        }
        self.neck.clone_from(&from.neck);
        self.tail.clone_from(&from.tail);
        self.eyes.clone_from(&from.eyes);
        self.brows.clone_from(&from.brows);
        self.mouth.clone_from(&from.mouth);
        self.jaw.clone_from(&from.jaw);
        self.front = from.front;
        self.four = from.four;
    }
}

/// Two part names, left then right.
fn pair(what: &str, v: &str) -> Result<Vec<String>, String> {
    let names: Vec<String> = v
        .trim_start_matches(['(', '['])
        .trim_end_matches([')', ']'])
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .map(|w| w.trim_matches('"').to_string())
        .collect();
    if names.len() != 2 || names[0] == names[1] {
        return Err(format!(
            "{what} takes two parts, left then right: {what}=sol sag"
        ));
    }
    Ok(names)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Act {
    /// Which one, in `act::ACTIONS` (in `beast::ACTIONS` for a four-legged figure).
    pub action: usize,
    /// The word it was asked for with (folded), and that it is a move of beasts only.
    pub verb: String,
    pub beasts_only: bool,
    pub limbs: Limbs,
    /// Where it goes (a leap or a roll).
    pub to: Option<V3>,
    /// How far a move that goes step by step goes (`gerile 2`), and its number of strides
    /// (worked out when planning).
    pub distance: Option<f64>,
    /// Turns to where it goes (`sinsi (2,0,0)`) rather than go as it faces.
    pub heads: bool,
    pub strides: f64,
    /// How many times it does its thing (`ateş 3`: three shots).
    pub times: u32,
    /// Height of a leap (`None` = half a leg), or of the seat (`None` = 0.45).
    pub height: Option<f64>,
    /// What it is put down on top of (`bırak odun, üstüne=kutuk`).
    pub onto: Option<String>,
    /// Which seat of a car it gets into: 0 the driver's, 1 beside it, 2 and 3 behind.
    pub seat: Option<usize>,
    /// Its steering wheel, if it is not called so.
    pub wheel: Option<String>,
    /// Shoots out of the window of the car it sits in; how far it turns there, in degrees.
    pub window: Option<f64>,
    /// Falls out of the car it sits in (`öl, dışarı`).
    pub out: bool,
    /// Leaps across into it, from what it sits in (`bin araba2, atla`).
    pub leap: bool,
    /// The figure's own front; `None` = +X.
    pub dir: Option<V3>,
    /// Done with the left hand or foot.
    pub left: bool,
    /// Does not travel: the game moves the figure (`yuvarlan, yerinde`).
    pub in_place: bool,
    /// Played by the upper body only, over a walk or another move that is still going on
    /// (worked out when planning).
    pub over: bool,
    /// The thing it is done with (`tut kutu`, `fırlat top`).
    pub object: Option<String>,
    /// Where a thrown thing lands, from where the figure stands.
    pub toss: Option<V3>,
    /// In one hand or both (`None` = by its size), and where, for one hand.
    pub both: Option<bool>,
    pub grip: Option<V3>,
    /// How far a door, lid or lever opens, in degrees, and whether the door's hinge is on the
    /// figure's left.
    pub angle: Option<f64>,
    pub hinge: Option<bool>,
    /// Told to pull it (or to push it), and that it slides rather than turns.
    pub pull: Option<bool>,
    pub drawer: bool,
    /// Over a wall without stopping.
    pub running: bool,
    /// What the one it lands on does about it (`vur eda, savun`); `Some(None)`: it misses.
    pub answer: Option<Option<usize>>,
    /// Who an arrow is for (`ok-at ok eda`).
    pub at: Option<String>,
    /// Held as it stands, whatever the arm does (a bow, a torch), and held to hide behind.
    pub upright: bool,
    /// Held by its handle on top, hanging from the hand (`tut kova, sapından`).
    pub hangs: bool,
    /// Carried on the shoulder, one hand steadying it (`tut cuval, omzunda`).
    pub shoulder: bool,
    /// A wheelbarrow, by the handles at its back (`tut elarabasi, kollarından`).
    pub barrow: bool,
    /// Carried by two, one at each end (`tut sedye, birlikte`).
    pub together: bool,
    pub shield: bool,
    /// The two halves of a bow's string.
    pub string: Option<Vec<String>>,
    /// The two of them as the script calls them, and when it lands.
    pub(crate) names: Option<(String, String, f64)>,
    /// Hangs from the edge already.
    pub hung: bool,
    pub(crate) pole: Option<crate::wall::Pole>,
    /// What it gets over, measured when its place is known.
    pub(crate) wall: Option<crate::wall::Wall>,
    /// Behind what it hides, as measured; and past which side of it it looks (`true`: the left).
    pub(crate) cover: Option<crate::act::Cover>,
    pub(crate) past: Option<bool>,
    /// Has it in hand from the beginning of the clip (`tut kutu, elde`): no move of its own.
    pub held: bool,
    /// Hangs on its belt before (`tut`, `fırlat`) or after (`bırak`).
    pub belt: bool,
    /// Where a blow comes from and what it strikes, and how hard (1: as usual).
    pub blow: (Option<From>, Option<Part>),
    pub much: f64,
}

/// Where a blow comes from, as the struck one sees it; or how one lies that gets up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum From {
    Front,
    Back,
    Left,
    Right,
}

/// What a blow strikes, or how one falls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    Head,
    Belly,
    Leg,
    Arm,
    Knees,
    Blast,
}

impl Act {
    /// Picks the move for where a blow comes from and what it strikes.
    fn struck(&mut self) -> Result<(), String> {
        use crate::act::{find, ACTIONS};
        let (from, part) = self.blow;
        let verb = ACTIONS[self.action].names[0];
        let aside = matches!(from, Some(From::Left | From::Right));
        let back = from == Some(From::Back);
        let name = match (verb, part) {
            ("sarsil", None) if back => "sarsil-arka",
            ("sarsil", None) if aside => "sarsil-yan",
            ("sarsil", Some(Part::Head)) if back => "sarsil-kafa-arka",
            ("sarsil", Some(Part::Head)) if aside => "sarsil-kafa-yan",
            ("sarsil", Some(Part::Head)) => "sarsil-kafa",
            ("sarsil", Some(Part::Belly)) => "sarsil-karin",
            ("sarsil", Some(Part::Leg)) => "sarsil-bacak",
            ("sarsil", Some(Part::Arm)) if back => "sarsil-kol-arka",
            ("sarsil", Some(Part::Arm)) => "sarsil-kol",
            ("ol", Some(Part::Head)) if !back && !aside => "ol-kafa",
            ("ol", Some(Part::Belly)) => "ol-karin",
            ("ol", Some(Part::Knees | Part::Leg)) => "ol-diz",
            ("ol", Some(Part::Blast)) if from.is_none_or(|f| f == From::Front) => "ol-savrul",
            ("ol", Some(Part::Blast)) => {
                return Err("savrularak/blown goes back only, from a blast in front".into())
            }
            ("ol", _) if back => "ol-arka",
            ("ol", _) if aside => "ol-yan",
            ("dogrul", None) if back => "dogrul-yuz",
            ("dogrul", None) if aside => "dogrul-yan",
            _ => return Ok(()),
        };
        self.action = find(name).expect("in the table");
        // Tables are for one struck on its left, or on its right arm and leg.
        match (name, from) {
            ("sarsil-bacak" | "sarsil-kol" | "sarsil-kol-arka", Some(From::Left)) => {
                self.left = true
            }
            ("sarsil-bacak" | "sarsil-kol" | "sarsil-kol-arka", _) => {}
            (_, Some(From::Right)) => self.left = true,
            (_, Some(From::Left)) => self.left = false,
            _ => {}
        }
        Ok(())
    }

    /// Something is said of the blow that a four-legged figure cannot show.
    pub(crate) fn lost_on_a_beast(&self, dies: bool) -> bool {
        let side = match self.blow.0 {
            None | Some(From::Front) => false,
            Some(From::Back) => true,
            Some(From::Left | From::Right) => !dies,
        };
        side || self.blow.1.is_some() || self.much != 1.0
    }

    /// Who or what it is aimed at.
    pub(crate) fn target(&self) -> Option<&String> {
        match crate::act::ACTIONS[self.action].names[0] {
            "ok-at" | "bicakla" => self.at.as_ref(),
            _ => self.object.as_ref(),
        }
    }

    pub(crate) fn repeats(&self, m: &Motion) -> bool {
        m.repeat.is_some() || m.pingpong
    }
}

/// A leg part reaching for its footholds on uneven ground.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub axis: V3,
    /// Which leg: 0 or 1.
    pub leg: usize,
    /// The lower leg (turning at the knee) rather than the upper one.
    pub lower: bool,
}

/// How a knee or elbow bends over a walk: `u` runs 0..1 over the whole walk.
#[derive(Debug, Clone, PartialEq)]
pub struct Bend {
    pub axis: V3,
    /// Largest bend in degrees (sign = direction).
    pub angle: f64,
    pub cycles: u32,
    /// 0 for the first leg's side, 0.5 for the other.
    pub phase: f64,
    pub elbow: bool,
    /// Goes round and round: it neither starts from standing nor comes to a stop.
    pub round: bool,
    /// For an upper leg: how far it swings, in degrees; its knee bends by `angle`.
    pub hip: Option<f64>,
}

impl Bend {
    /// Bend angle at `u`. A knee bends while its leg swings forward (most as it passes under
    /// the body) and is straight while it carries the body; an elbow stays bent, a little more
    /// as its arm swings forward. Both ease in over the first quarter step and out over the last,
    /// unless the walk is a loop.
    pub fn at(&self, u: f64) -> f64 {
        let n = self.cycles as f64;
        let ramp = 0.25 / n;
        let env = if self.round {
            1.0
        } else {
            (u / ramp).min((1.0 - u) / ramp).clamp(0.0, 1.0)
        };
        let c = (std::f64::consts::TAU * (n * u - self.phase)).cos();
        let shape = if self.elbow {
            // The arm on the first leg's side swings forward while that leg goes back.
            let fwd = (-(std::f64::consts::TAU * (n * u - self.phase)).sin()).max(0.0);
            (2.0 + fwd) / 3.0
        } else {
            c.max(0.0).powi(2)
        };
        let bend = self.angle * env * shape;
        let Some(swing) = self.hip else {
            return bend;
        };
        // Coming forward with its knee still straightening, the foot would dip under the ground
        // the other one stands on; the thigh lifts just enough to keep it level with that.
        let swing = swing * (std::f64::consts::TAU * (n * u - self.phase)).sin();
        let (thigh, half) = (swing.to_radians(), 0.5 * bend.abs().to_radians());
        if swing <= 0.0 || half >= thigh {
            return swing;
        }
        (half + (thigh.cos() / half.cos()).min(1.0).acos()).to_degrees()
    }
}

/// `yürü`: a two-legged walk. The node is the figure's body; legs and arms are its parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    /// Two legs (left, right) or none.
    pub legs: Vec<String>,
    /// Two arms (left, right) or none; each swings against the leg on its side.
    pub arms: Vec<String>,
    /// Lower legs (left, right) attached below `legs`, bending at the knee; or none.
    pub knees: Vec<String>,
    /// Forearms (left, right) attached below `arms`, bending at the elbow; or none.
    pub elbows: Vec<String>,
    /// Largest knee and elbow bend in degrees.
    pub knee_angle: f64,
    pub elbow_angle: f64,
    /// How far the body travels over the walk.
    pub to: V3,
    /// Seconds per full stride (one step with each leg).
    pub stride: f64,
    /// The script gave the stride; otherwise uneven ground picks its own.
    pub stride_set: bool,
    /// `basamak`: the climbing parts of the path are stairs with steps about this high.
    pub rise: Option<f64>,
    /// Leg swing each way, in degrees.
    pub angle: f64,
    /// Arm swing each way; `None` = same as the legs.
    pub arm_angle: Option<f64>,
    /// How far the body dips at each step; `None` = just enough to keep the feet on the ground.
    pub bob: Option<f64>,
    /// Facing for walking on the spot; `None` = the travel direction, or +X.
    pub dir: Option<V3>,
    /// Follow this curve instead of a straight line, turning to face along it.
    pub path: Option<Path>,
    /// A run: longer, quicker strides, deep knees, bent arms, and a moment in the air.
    pub run: bool,
    /// Feet stay where they land on the flat too (a skeleton's walk; set when planning).
    pub planted: bool,
    /// `tırıs`: a trot, for four-legged figures.
    pub trot: bool,
    /// Filled in when planning: body dip (file coordinates; up for a run) and the number of strides.
    pub sink: V3,
    pub cycles: u32,
    /// `dön`: how far it turns round where it stands, in degrees (left +).
    pub spin: f64,
    /// `takip govde`: goes in the steps of that figure's walk, a little behind it.
    pub follow: Option<String>,
    /// Where the two feet stand at rest (file coordinates, as the body's parent sees them), for
    /// turning round on them in turn; filled in when the walk is laid out.
    pub feet: Vec<V3>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LookAt {
    Point(V3),
    Node(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub at: LookAt,
    /// The node's front; `None` = -Z for cameras (glTF convention), +X otherwise.
    pub front: Option<V3>,
}

/// A curve the node's offset follows.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub points: Vec<V3>,
    /// Join the last point back to the first.
    pub closed: bool,
    /// Turn the node to face the way it moves; the value is its forward axis.
    pub face: Option<V3>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pivot {
    /// Default: the joint with the parent for attached parts, else the centre of the geometry.
    Auto,
    /// Centre of the node's own geometry.
    Center,
    Bottom,
    Top,
    /// The node's own origin.
    Origin,
    Point(V3),
}

/// `oyna "dans.glb" "Dans", kes=1..4, hız=1.2, yerinde`.
#[derive(Debug, Clone, PartialEq)]
pub struct Play {
    pub file: String,
    pub clip: Option<String>,
    /// Its place among the file's clips, once that is read.
    pub which: usize,
    pub speed: f64,
    /// Only this much of it, in its own seconds.
    pub cut: Option<(f64, f64)>,
    /// On the spot, for a game that moves the figure itself.
    pub place: bool,
}

/// `"dans.glb" "Dans"` or `dans.glb Dans`.
fn parse_play(rest: &str) -> Result<Play, String> {
    let mut names = Vec::new();
    let mut rest = rest.trim();
    while !rest.is_empty() {
        let (name, more) = match rest.strip_prefix('"') {
            Some(r) => r.split_once('"').ok_or("a \" is not closed")?,
            None => rest.split_once(char::is_whitespace).unwrap_or((rest, "")),
        };
        names.push(name.to_string());
        rest = more.trim_start();
    }
    let mut names = names.into_iter();
    let (Some(file), clip, None) = (names.next(), names.next(), names.next()) else {
        return Err(
            "oyna/play takes a .glb file and the name of a clip in it: oyna \"dans.glb\" \"Dans\""
                .into(),
        );
    };
    Ok(Play {
        file,
        clip,
        which: 0,
        speed: 1.0,
        cut: None,
        place: false,
    })
}

#[derive(Debug, Clone)]
pub struct Motion {
    pub line: usize,
    pub node: String,
    pub kind: Kind,
    pub start: f64,
    pub end: Option<f64>,
    pub ease: Ease,
    pub pivot: Pivot,
    /// `None`: play once; `Some(None)`: repeat until the end; `Some(Some(n))`: play n times.
    pub repeat: Option<Option<u32>>,
    pub pingpong: bool,
    /// `devam`: start from where the node's previous movement left it, not from its rest place.
    pub chain: bool,
    /// `davula`: play once on every drum hit of the song (in its time range).
    pub on_hits: bool,
    /// `coşku`: bigger in the song's loud parts, smaller in its quiet ones.
    pub energy: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Script {
    pub duration: Option<f64>,
    pub fps: Option<f64>,
    pub motions: Vec<Motion>,
    /// `bağla child -> parent` lines: (line, child, parent). The child then moves with the parent.
    pub attach: Vec<(usize, String, String)>,
    /// `koşum araba -> at` lines: (line, cart, the animal that draws it).
    pub hitches: Vec<(usize, String, Vec<String>)>,
    /// `kemik name (head) (tail) [-> parent]` lines.
    pub bones: Vec<Bone>,
    /// `figür body: bacaklar=..., kollar=...` lines: (line, body, parts).
    pub figures: Vec<(usize, String, Limbs)>,
    /// `deri mesh_node bone bone ...` lines: (line, node, bones).
    pub skins: Vec<(usize, String, Vec<String>)>,
    /// The beat that times written in beats (`4v`) count from: a `tempo` line, or the song's.
    pub tempo: Option<Tempo>,
    /// Named clips (`klip yürü`): each has its own süre, fps and motions. Lines before the
    /// first `klip` line form the default, unnamed clip.
    pub clips: Vec<(String, Script)>,
    /// `yön a b, sol sağ geri` lines: clips that go another way.
    pub headings: Vec<Heading>,
    /// `dönüş a b, sol sağ` lines: clips that go round.
    pub turns: Vec<Around>,
    /// `geçiş a -> b, 0.5` lines: clips that lead from one clip to another.
    pub changes: Vec<Change>,
    /// `sarkan a b c -> parent` lines: parts that swing by themselves.
    pub dangles: Vec<Dangle>,
    /// A clip meant to go round and round (`klip yürü, döngü`).
    pub looped: bool,
}

/// A clip going another way than ahead, by its name.
#[derive(Debug, Clone, PartialEq)]
pub struct Heading {
    pub line: usize,
    pub clip: String,
    /// What the name of the new clip ends with: `yan_sol`, `geri`, `sağ_ön`.
    pub word: String,
    /// In degrees from its front, to the left.
    pub angle: f64,
}

impl Heading {
    pub fn name(&self) -> String {
        format!("{}_{}", self.clip, self.word)
    }
}

/// A clip going round, by its name.
#[derive(Debug, Clone, PartialEq)]
pub struct Around {
    pub line: usize,
    pub clip: String,
    pub left: bool,
    /// The word for the side as it is written; it goes into the name.
    pub side: String,
    /// In degrees, or for one that walks degrees in a second.
    pub angle: Option<f64>,
    /// The engine turns the figure, evenly.
    pub place: bool,
}

impl Around {
    /// What its clip is called: `yürü_sol`, `bekle_sağ_180`.
    pub fn name(&self) -> String {
        match self.angle {
            Some(a) => format!("{}_{}_{a}", self.clip, self.side),
            None => format!("{}_{}", self.clip, self.side),
        }
    }
}

/// A clip between two others, by their names.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub line: usize,
    pub from: String,
    pub to: String,
    pub seconds: Option<f64>,
}

impl Change {
    /// What its clip is called: `yürü_koş`.
    pub fn name(&self) -> String {
        format!("{}_{}", self.from, self.to)
    }
}

/// Parts that hang and swing, each from the one before; none named: whatever bones of a skeleton
/// are called hair, cape, tail...
#[derive(Debug, Clone, PartialEq)]
pub struct Dangle {
    pub line: usize,
    pub parts: Vec<String>,
    pub parent: Option<String>,
    /// From a loose cloth (0) to a rod (1).
    pub stiff: Option<f64>,
    /// How fast the air goes, and where to.
    pub wind: Option<V3>,
}

#[derive(Debug, Clone)]
pub struct Bone {
    pub line: usize,
    pub name: String,
    pub head: V3,
    pub tail: V3,
    pub parent: Option<String>,
}

/// Lower-case and fold Turkish letters so `Döndür`, `dondur` and `DÖNDÜR` all match.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ç' => 'c',
            'ğ' => 'g',
            'ı' | 'i' | '\u{307}' => 'i',
            'ö' => 'o',
            'ş' => 's',
            'ü' => 'u',
            c => c,
        })
        .filter(|&c| c != '\u{307}')
        .collect()
}

/// A node's name and what follows its colon. A name in quotes may have colons of its own:
/// `"mixamorig:Hips": yürü`.
fn split_name(s: &str) -> Option<(&str, &str)> {
    let quoted = s.trim_start().strip_prefix('"').and_then(|r| {
        let (name, rest) = r.split_once('"')?;
        Some((name, rest.trim_start().strip_prefix(':')?))
    });
    quoted.or_else(|| s.split_once(':'))
}

/// Split at top-level commas (not inside parentheses or quotes).
fn split_top(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    let pairs = s.matches('"').count().is_multiple_of(2);
    let mut quoted = false;
    for (i, c) in s.char_indices() {
        match c {
            '"' if pairs => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}

/// Split a motion head into words, keeping `( ... )` groups whole.
fn words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0;
    for c in s.chars() {
        match c {
            '(' | '[' => {
                if depth == 0 && !cur.trim().is_empty() {
                    out.push(cur.trim().to_string());
                    cur.clear();
                }
                depth += 1;
                cur.push(c);
            }
            ')' | ']' => {
                depth -= 1;
                cur.push(c);
                if depth == 0 {
                    out.push(cur.trim().to_string());
                    cur.clear();
                }
            }
            c if depth == 0 && (c.is_whitespace() || c == '→') => {
                if !cur.trim().is_empty() {
                    out.push(cur.trim().to_string());
                }
                cur.clear();
            }
            c => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out.retain(|w| w != "->" && w != "=>");
    out
}

fn num(w: &str) -> Result<f64, String> {
    let t = w.trim().trim_end_matches(['s', 'S', '°']);
    let v = t.parse::<f64>().ok().filter(|v| v.is_finite());
    let v = v.ok_or_else(|| format!("'{w}' is not a number"))?;
    sane(v).ok_or_else(|| format!("'{w}' is too large a number (at most {MOST})"))
}

/// The largest number a script may have, either way. Far beyond any scene; past it the sums that
/// place a body run out of digits, and the file would hold what is no number at all.
const MOST: f64 = 1e6;

fn sane(v: f64) -> Option<f64> {
    (v.abs() <= MOST).then_some(v)
}

/// A count of beats written like `4v`, `4vuruş` or `4beat`.
fn beats(w: &str) -> Option<f64> {
    let f = fold(w.trim());
    let n = ["vuruslar", "vurus", "beats", "beat", "v", "b"]
        .iter()
        .find_map(|s| f.strip_suffix(s))?;
    n.trim().parse::<f64>().ok().and_then(sane)
}

fn need_tempo(w: &str, tempo: Option<Tempo>) -> Result<Tempo, String> {
    tempo.ok_or_else(|| format!("'{w}' counts beats; add a line like  tempo 120  first, or give a song with --muzik song.wav"))
}

/// A moment: seconds, or a beat number (`8v` = the 8th beat after the first one).
fn time_at(w: &str, tempo: Option<Tempo>) -> Result<f64, String> {
    match beats(w) {
        Some(n) => {
            let t = need_tempo(w, tempo)?;
            Ok(t.first + n * t.spb())
        }
        None => num(w),
    }
}

/// A length of time: seconds, or a number of beats.
fn time_len(w: &str, tempo: Option<Tempo>) -> Result<f64, String> {
    match beats(w) {
        Some(n) => Ok(n * need_tempo(w, tempo)?.spb()),
        None => num(w),
    }
}

pub(crate) fn vec3(w: &str) -> Result<V3, String> {
    let inner = w
        .trim()
        .trim_start_matches(['(', '['])
        .trim_end_matches([')', ']']);
    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    if parts.len() != 3 {
        return Err(format!("'{w}' should be a point like (x, y, z)"));
    }
    Ok([num(parts[0])?, num(parts[1])?, num(parts[2])?])
}

fn is_vec(w: &str) -> bool {
    w.starts_with('(') || w.starts_with('[')
}

fn axis(w: &str) -> Result<V3, String> {
    if is_vec(w) {
        let a = vec3(w)?;
        if crate::math::len(a) < 1e-12 {
            return Err("rotation axis cannot be (0, 0, 0)".into());
        }
        return Ok(a);
    }
    if let Some(rest) = w.strip_prefix('-') {
        return axis(rest).map(|a| [-a[0], -a[1], -a[2]]);
    }
    match fold(w).as_str() {
        "x" => Ok([1.0, 0.0, 0.0]),
        "y" => Ok([0.0, 1.0, 0.0]),
        "z" => Ok([0.0, 0.0, 1.0]),
        _ => Err(format!("'{w}' is not an axis (use x, y, z or (x, y, z))")),
    }
}

fn scale_value(w: &str) -> Result<V3, String> {
    if is_vec(w) {
        vec3(w)
    } else {
        let s = num(w)?;
        Ok([s, s, s])
    }
}

/// The moves `parse_motion` knows by itself; those of `act`, `beast` and `face` have tables.
const VERBS: [&str; 26] = [
    "git",
    "move",
    "döndür",
    "çevir",
    "rotate",
    "turn",
    "yol",
    "path",
    "bak",
    "look",
    "zıpla",
    "jump",
    "salla",
    "wobble",
    "titre",
    "shake",
    "nabız",
    "pulse",
    "ölçekle",
    "scale",
    "yürü",
    "walk",
    "koş",
    "run",
    "takip",
    "dön",
];

fn verbs() -> impl Iterator<Item = &'static str> {
    let act = crate::act::ACTIONS.iter().flat_map(|a| a.names);
    let beast = crate::beast::ACTIONS.iter().flat_map(|a| a.names);
    VERBS.into_iter().chain(act.chain(beast).copied())
}

/// What may follow a move after a comma, for naming the one a mistyped word was meant to be.
const OPTIONS: [&str; 74] = [
    "devam",
    "then",
    "tekrar",
    "repeat",
    "döngü",
    "loop",
    "git-gel",
    "pingpong",
    "yumuşak",
    "menteşe",
    "pivot",
    "yön",
    "direction",
    "kapalı",
    "closed",
    "yerinde",
    "in-place",
    "sol",
    "left",
    "sağ",
    "right",
    "sabit",
    "fixed",
    "bacaklar",
    "legs",
    "dizler",
    "knees",
    "kollar",
    "arms",
    "dirsekler",
    "elbows",
    "adım",
    "stride",
    "açı",
    "angle",
    "basamak",
    "stairs",
    "yükseklik",
    "height",
    "üstüne",
    "onto",
    "elde",
    "in-hand",
    "tek-el",
    "one-hand",
    "iki-el",
    "two-hands",
    "çekerek",
    "pulling",
    "iterek",
    "pushing",
    "kemerden",
    "from-belt",
    "kemere",
    "to-belt",
    "dik",
    "upright",
    "sapından",
    "by-handle",
    "omzunda",
    "on-shoulder",
    "kollarından",
    "birlikte",
    "together",
    "üstünde",
    "mounted",
    "içinde",
    "inside",
    "camdan",
    "out-window",
    "koltuk",
    "seat",
    "çekmece",
    "drawer",
];

/// The parts a `figür` line may name.
const PARTS: [&str; 22] = [
    "bacaklar",
    "legs",
    "kollar",
    "arms",
    "dizler",
    "knees",
    "dirsekler",
    "elbows",
    "ön-bacaklar",
    "front-legs",
    "ön-dizler",
    "arka-bacaklar",
    "hind-legs",
    "arka-dizler",
    "boyun",
    "neck",
    "kuyruk",
    "tail",
    "kafa",
    "head",
    "gözler",
    "ağız",
];

fn parse_motion(
    line_no: usize,
    node: &str,
    body: &str,
    tempo: Option<Tempo>,
) -> Result<Motion, String> {
    let parts = split_top(body);
    let head = words(parts[0]);
    let Some(verb) = head.first() else {
        return Err("missing motion after ':' (git/move, döndür/rotate, ölçekle/scale)".into());
    };
    let args = &head[1..];
    let kind = match fold(verb).as_str() {
        "git" | "tasi" | "move" => match args {
            [to] => Kind::Move([0.0; 3], vec3(to)?),
            [from, to] => Kind::Move(vec3(from)?, vec3(to)?),
            _ => {
                return Err(
                    "git/move takes (x,y,z) or (from) (to); for more points use yol/path".into(),
                )
            }
        },
        "dondur" | "cevir" | "rotate" | "turn" => match args {
            [ax, to] => Kind::Rotate(axis(ax)?, 0.0, num(to)?),
            [ax, from, to] => Kind::Rotate(axis(ax)?, num(from)?, num(to)?),
            _ => {
                return Err(
                    "döndür/rotate takes an axis and an angle: döndür z 90  or  döndür z 0 90"
                        .into(),
                )
            }
        },
        "yol" | "rota" | "path" | "follow" => {
            if args.len() < 2 {
                return Err("yol/path needs at least 2 points: yol (0,0,0) (5,0,0) (5,5,0)".into());
            }
            if args.len() > 256 {
                return Err("yol/path takes at most 256 points".into());
            }
            let points = args
                .iter()
                .map(|a| vec3(a))
                .collect::<Result<Vec<_>, _>>()?;
            Kind::Path(Path {
                points,
                closed: false,
                face: None,
            })
        }
        "bak" | "nisan" | "look" | "aim" => match args {
            [t] if is_vec(t) => Kind::Look(Look {
                at: LookAt::Point(vec3(t)?),
                front: None,
            }),
            [name] => Kind::Look(Look {
                at: LookAt::Node(name.trim_matches('"').to_string()),
                front: None,
            }),
            _ => {
                return Err(
                    "bak/look takes a point or a node name: bak (0,0,1)  or  bak araba".into(),
                )
            }
        },
        // Ready-made motions: one word, sensible defaults.
        "zipla" | "hopla" | "jump" | "hop" => match args {
            [] => Kind::Hop(1.0),
            [h] => Kind::Hop(num(h)?),
            _ => return Err("zıpla/jump takes an optional height: zıpla 1.5".into()),
        },
        "salla" | "sallan" | "wobble" | "sway" => match args {
            [] => Kind::Rotate([0.0, 0.0, 1.0], 0.0, 15.0),
            [a] if is_vec(a) || a.chars().all(char::is_alphabetic) => {
                Kind::Rotate(axis(a)?, 0.0, 15.0)
            }
            [a] => Kind::Rotate([0.0, 0.0, 1.0], 0.0, num(a)?),
            [ax, a] => Kind::Rotate(axis(ax)?, 0.0, num(a)?),
            _ => {
                return Err(
                    "salla/wobble takes an optional axis and angle: salla 20  or  salla x 20"
                        .into(),
                )
            }
        },
        "titre" | "sars" | "shake" | "tremble" => match args {
            [] => Kind::Shake(0.05),
            [a] => Kind::Shake(num(a)?.abs()),
            _ => return Err("titre/shake takes an optional amplitude: titre 0.05".into()),
        },
        "nabiz" | "atis" | "pulse" | "beat" => {
            let k = match args {
                [] => 0.15,
                [k] => num(k)?,
                _ => {
                    return Err(
                        "nabız/pulse takes an optional growth: nabız 0.2 (20% bigger)".into(),
                    )
                }
            };
            Kind::Scale([1.0; 3], [1.0 + k; 3])
        }
        "olcekle" | "buyut" | "scale" => match args {
            [to] => Kind::Scale([1.0; 3], scale_value(to)?),
            [from, to] => Kind::Scale(scale_value(from)?, scale_value(to)?),
            _ => return Err("ölçekle/scale takes a factor: ölçekle 2  or  ölçekle 1 2".into()),
        },
        "yuru" | "walk" => Kind::Walk(Box::new(Walk::default_to([0.0; 3]).along(args, "yürü")?)),
        "takip" | "ardindan" | "go-after" | "walk-after" => match args {
            [who] if !is_vec(who) => Kind::Walk(Box::new(Walk {
                follow: Some(who.trim_matches('"').to_string()),
                ..Walk::default_to([0.0; 3])
            })),
            _ => return Err("takip/go-after takes the figure to go after: takip govde".into()),
        },
        "don" | "turn-round" | "turn-around" | "about-turn" => {
            // Steps round where it stands: `dön 180`, `dön sağ 90`; left unless told.
            let mut spin = None;
            let mut right = false;
            for a in args {
                match fold(a).as_str() {
                    "sol" | "sola" | "left" => right = false,
                    "sag" | "saga" | "right" => right = true,
                    "geri" | "arkaya" | "back" => spin = Some(180.0),
                    x => match num(x) {
                        Ok(d) if d.abs() <= 720.0 => spin = Some(d),
                        _ => {
                            return Err(format!(
                                "dön takes how far, in degrees, and which way: dön 180  or  dön sağ 90 (not '{a}')"
                            ))
                        }
                    },
                }
            }
            let spin = spin.unwrap_or(90.0);
            Kind::Walk(Box::new(Walk {
                spin: if right { -spin } else { spin },
                ..Walk::default_to([0.0; 3])
            }))
        }
        "kos" | "run" => Kind::Walk(Box::new(Walk::run_to([0.0; 3]).along(args, "koş")?)),
        "tiris" | "trot" => Kind::Walk(Box::new(Walk {
            trot: true,
            ..Walk::run_to([0.0; 3]).along(args, "tırıs")?
        })),
        name if crate::act::find(name)
            .or(crate::beast::find(name))
            .is_some() =>
        {
            // Which figure it is, and so which table the move is from, is known at the end.
            let beasts_only = crate::act::find(name).is_none();
            let action = crate::act::find(name).unwrap_or(0);
            let travels = !beasts_only && crate::act::ACTIONS[action].travel.is_some();
            let steps = !beasts_only && crate::act::ACTIONS[action].steps.is_some();
            let shoots = !beasts_only && crate::act::ACTIONS[action].again.is_some();
            let covers = !beasts_only && crate::act::ACTIONS[action].covers;
            // `kürek kurek 3`: with the paddle it is told, three times.
            let paddles = !beasts_only
                && matches!(
                    crate::act::ACTIONS[action].names[0],
                    "kurek" | "odun-kes" | "kaz" | "tirmikla"
                );
            let times = match args {
                [.., n] if paddles => match num(n) {
                    Ok(n) if (1.0..=1000.0).contains(&n) && n.fract() == 0.0 => n as u32,
                    Ok(_) => {
                        return Err(format!(
                            "{verb} takes an optional number of times (1 to 1000): {verb} 3"
                        ))
                    }
                    Err(_) => 1,
                },
                [n] | [_, n] if shoots && (args.len() == 1) != covers => match num(n) {
                    Ok(n) if (1.0..=1000.0).contains(&n) && n.fract() == 0.0 => n as u32,
                    _ => {
                        return Err(format!(
                            "{verb} takes an optional number of times (1 to 1000): {verb} 3"
                        ))
                    }
                },
                _ => 1,
            };
            let hits = !beasts_only && crate::act::ACTIONS[action].hits.is_some();
            // A thing to do it with: `tut kutu`, `fırlat top (3,0,0)`.
            let takes = match crate::act::ACTIONS[action].names[0] {
                "tut" | "birak" | "ac" | "kapat" | "as" | "cik" if !beasts_only => Some(false),
                "asil" | "asili" | "in" | "el-sik" | "cak" | "kaldir" | "bin" | "attan-in"
                    if !beasts_only =>
                {
                    Some(false)
                }
                _ if covers => Some(false),
                "surukle" | "kurtar" if !beasts_only => Some(false),
                "timar" | "yemle" | "yedek" if !beasts_only => Some(false),
                "sar" | "kurek" | "odun-kes" | "kaz" | "tirmikla" | "dok" if !beasts_only => {
                    Some(true)
                }
                "firlat" | "tirman" | "yanla" | "asili-yanla" if !beasts_only => Some(true),
                "ok-at" | "bicakla" | "ver" if !beasts_only => Some(false),
                _ if hits => Some(true),
                _ => None,
            };
            let (object, args) = match (takes, args) {
                (Some(needs), [name, rest @ ..])
                    if !is_vec(name) && !(needs && num(name).is_ok()) =>
                {
                    (Some(name.trim_matches('"').to_string()), rest)
                }
                (Some(false), _) => {
                    return Err(format!("{verb} needs the name of a thing: {verb} kutu"))
                }
                _ => (None, args),
            };
            let args = if (covers || paddles) && shoots {
                &[][..]
            } else {
                args
            };
            let arrow = !beasts_only && crate::act::ACTIONS[action].names[0] == "ok-at";
            let knife = !beasts_only && crate::act::ACTIONS[action].names[0] == "bicakla";
            let gives = !beasts_only && crate::act::ACTIONS[action].names[0] == "ver";
            let throws =
                !beasts_only && ["firlat", "tekme"].contains(&crate::act::ACTIONS[action].names[0]);
            let (at, args) = match args {
                [name]
                    if (arrow || knife || gives || throws)
                        && !is_vec(name)
                        && num(name).is_err() =>
                {
                    (Some(name.trim_matches('"').to_string()), &args[1..])
                }
                _ if gives => return Err(format!("{verb} needs who takes it: {verb} kova govde2")),
                _ => (None, args),
            };
            // `tekme top govde2`: a pass along the ground, no blow.
            let passes =
                !beasts_only && crate::act::ACTIONS[action].names[0] == "tekme" && at.is_some();
            let hits = hits && !arrow && !passes;
            // `yanla duvar`: along its edge, hanging from it.
            let action = match crate::act::ACTIONS[action].names[0] {
                "tekme" if passes => crate::act::find("pas").expect("in the table"),
                "yanla" if !beasts_only && object.is_some() => {
                    crate::act::find("asili-yanla").expect("in the table")
                }
                "sar" if !beasts_only && object.is_some() => {
                    crate::act::find("sar-baska").expect("in the table")
                }
                "asili-yanla" if object.is_none() => {
                    return Err(format!("{verb} needs the name of a wall: {verb} duvar 2"))
                }
                _ => action,
            };
            let turns = !beasts_only && crate::act::ACTIONS[action].names[0] == "ac";
            let (angle, args) = match args {
                [d] if turns => match num(d) {
                    Ok(d) if d > 0.0 && d <= 180.0 => (Some(d), &args[1..]),
                    _ => {
                        return Err(format!(
                            "{verb} takes an optional angle (1 to 180): {verb} kapi 70"
                        ))
                    }
                },
                _ => (None, args),
            };
            let travels = travels
                || arrow && at.is_none()
                || takes == Some(true) && object.is_some() && !steps && !hits && !paddles;
            // Ahead it can also be told where to, as a walk is.
            let ahead = steps
                && matches!(crate::act::ACTIONS[action].steps, Some(s) if s.way == crate::act::Way::Ahead);
            let heads = ahead && matches!(args, [to] if is_vec(to));
            let distance = match args {
                [to] if heads => {
                    let long = len(vec3(to)?);
                    if long < 1e-6 {
                        return Err(format!("{verb}: the distance must be more than 0"));
                    }
                    Some(long)
                }
                [d] if steps => {
                    let d = num(d).map_err(|_| {
                        format!("{verb} takes an optional distance, as a number: {verb} 2")
                    })?;
                    if d <= 0.0 {
                        return Err(format!("{verb}: the distance must be more than 0"));
                    }
                    Some(d)
                }
                _ => None,
            };
            let to = match args {
                [] => None,
                [to] if travels || heads => Some(vec3(to)?),
                [_] if steps || shoots => None,
                _ if steps => {
                    return Err(format!(
                        "{verb} takes an optional distance, as a number: {verb} 2"
                    ))
                }
                _ if travels => {
                    return Err(format!("{verb} takes an optional distance: {verb} (2,0,0)"))
                }
                _ => {
                    return Err(format!(
                        "{verb} is done on the spot; it takes no distance or angle"
                    ))
                }
            };
            Kind::Act(Box::new(Act {
                action,
                verb: if beasts_only {
                    name.to_string()
                } else {
                    crate::act::ACTIONS[action].names[0].to_string()
                },
                beasts_only,
                limbs: Limbs::default(),
                to: to.filter(|_| object.is_none()),
                toss: to.filter(|_| object.is_some()),
                distance,
                heads,
                strides: 1.0,
                times,
                height: None,
                onto: None,
                seat: None,
                wheel: None,
                window: None,
                out: false,
                leap: false,
                dir: None,
                left: false,
                in_place: false,
                over: false,
                object,
                both: None,
                grip: None,
                angle,
                hinge: None,
                pull: None,
                drawer: false,
                running: false,
                answer: None,
                at,
                upright: false,
                hangs: false,
                shoulder: false,
                barrow: false,
                together: false,
                shield: false,
                string: None,
                names: None,
                hung: false,
                pole: None,
                wall: None,
                cover: None,
                past: None,
                held: false,
                belt: false,
                blow: (None, None),
                much: 1.0,
            }))
        }
        "oyna" | "oynat" | "play" => {
            let rest = parts[0].trim_start();
            let rest = &rest[rest.find(char::is_whitespace).unwrap_or(rest.len())..];
            Kind::Play(Box::new(parse_play(rest)?))
        }
        name if crate::face::parse(name, args, parts[0]).is_some() => Kind::Face(Box::new(
            crate::face::parse(name, args, parts[0]).expect("just checked")?,
        )),
        other => {
            return Err(format!(
                "unknown motion '{verb}'{}; git/move, döndür/rotate, ölçekle/scale, yürü/walk and the rest are listed by  kimilti spec",
                crate::near::hint(other, verbs())
            ))
        }
    };
    let mut m = Motion {
        line: line_no,
        node: node.to_string(),
        kind,
        start: 0.0,
        end: None,
        ease: Ease::Linear,
        pivot: Pivot::Auto,
        repeat: None,
        pingpong: false,
        chain: false,
        on_hits: false,
        energy: false,
    };
    // Presets carry their own shape of motion; a time range and tekrar still apply.
    match fold(verb).as_str() {
        "zipla" | "hopla" | "jump" | "hop" => m.ease = Ease::Hop,
        "nabiz" | "atis" | "pulse" | "beat" => m.ease = Ease::Pulse,
        "salla" | "sallan" | "wobble" | "sway" => m.ease = Ease::Wave,
        _ => {}
    }
    let walk = matches!(m.kind, Kind::Walk(_));
    let act = matches!(m.kind, Kind::Act(_));
    let face = matches!(m.kind, Kind::Face(_));
    let preset = m.ease != Ease::Linear || walk || act || face;
    for opt in &parts[1..] {
        if opt.is_empty() {
            continue;
        }
        if let Kind::Play(p) = &mut m.kind {
            let (key, val) = opt.split_once('=').unwrap_or((opt, ""));
            match (fold(key.trim()).as_str(), val.trim()) {
                ("hiz" | "speed", v) if !v.is_empty() => {
                    p.speed = num(v)?;
                    if !(0.05..=20.0).contains(&p.speed) {
                        return Err(
                            "hız/speed goes from 0.05 to 20; 1 is as it was recorded".into()
                        );
                    }
                    continue;
                }
                ("kes" | "cut", v) if !v.is_empty() => {
                    let (a, b) = v
                        .split_once("..")
                        .ok_or("kes/cut takes a part of the clip in its own seconds: kes=1..4")?;
                    let (a, b) = (
                        num(a)?,
                        if b.trim().is_empty() {
                            f64::MAX
                        } else {
                            num(b)?
                        },
                    );
                    if a < 0.0 || b <= a {
                        return Err(format!("'{opt}' must end after it starts"));
                    }
                    p.cut = Some((a, b));
                    continue;
                }
                ("yerinde" | "in-place" | "on-the-spot", "") => {
                    p.place = true;
                    continue;
                }
                ("tekrar" | "repeat", _) => {}
                _ if !opt.contains("..") && num(opt).is_err() => {
                    return Err(format!("'{opt}' does not apply to {verb}; it takes hız=1.2, kes=1..4, yerinde, tekrar and a time (0..3)"));
                }
                _ => {}
            }
        }
        if let Some((a, b)) = opt.split_once("..") {
            // No later than a clip can last (`süre`).
            let when = |w: &str| {
                let t = time_at(w, tempo)?;
                let late = || format!("'{opt}': a move must be over within 3600 seconds");
                (t <= 3600.0).then_some(t).ok_or_else(late)
            };
            m.start = when(a)?;
            if b.trim().is_empty() {
                continue; // `1..`: from there on, for as long as it takes
            }
            let e = when(b)?;
            if e <= m.start {
                return Err(format!("time range '{opt}' must end after it starts"));
            }
            m.end = Some(e);
            continue;
        }
        if opt.parse::<f64>().is_ok()
            || num(opt).is_ok() && opt.ends_with('s')
            || beats(opt).is_some()
        {
            let e = time_at(opt, tempo)?;
            if e <= 0.0 {
                return Err(format!("length '{opt}' must be positive"));
            }
            m.end = Some(e);
            continue;
        }
        let (key, val) = match opt.split_once('=') {
            Some((k, v)) => (fold(k.trim()), Some(v.trim())),
            None => (fold(opt), None),
        };
        match (key.as_str(), val) {
            ("dogrusal" | "linear" | "yumusak" | "smooth" | "ease" | "hizlan" | "ease-in" | "in" | "yavasla" | "ease-out" | "out"
            | "sek" | "sekme" | "bounce" | "aniden" | "step", None)
                if preset =>
            {
                return Err(format!("'{opt}' cannot change the shape of {verb}; it has its own"));
            }
            ("dogrusal" | "linear", None) => m.ease = Ease::Linear,
            ("yumusak" | "smooth" | "ease", None) => m.ease = Ease::Smooth,
            ("hizlan" | "ease-in" | "in", None) => m.ease = Ease::In,
            ("yavasla" | "ease-out" | "out", None) => m.ease = Ease::Out,
            ("sek" | "sekme" | "bounce", None) => m.ease = Ease::Bounce,
            ("aniden" | "step", None) => m.ease = Ease::Step,
            ("git-gel" | "gitgel" | "pingpong" | "yoyo" | "tekrar" | "repeat" | "loop" | "dongu", _) if walk => {
                return Err(format!("'{opt}' does not apply to yürü/walk; it repeats its steps by itself over its time range"));
            }
            ("git-gel" | "gitgel" | "pingpong" | "yoyo", _) if act => {
                return Err(format!("'{opt}' does not apply to {verb}; it comes back by itself"));
            }
            (k, v) if act && act_option(&mut m.kind, k, v)? => {}
            ("on" | "yon" | "dir" | "direction" | "front" | "facing", Some(v)) if face => {
                if let Kind::Face(f) = &mut m.kind {
                    f.dir = Some(axis(v.trim_start_matches('+'))?);
                }
            }
            ("elleriyle" | "ellerle" | "with-hands", None)
                if matches!(&m.kind, Kind::Face(f) if matches!(f.doing, crate::face::FaceDoing::Talk(_))) =>
            {
                if let Kind::Face(f) = &mut m.kind {
                    f.hands = true;
                }
            }
            ("sabit" | "fixed", None) if stance(&mut m.kind).is_some() => {
                let s = stance(&mut m.kind).expect("just asked");
                if s.kind > 1 {
                    return Err("sabit/fixed is for guns, which are drawn in where there is no room".into());
                }
                s.through = true;
            }
            ("hazir" | "ready", None) if stance(&mut m.kind).is_some() => {
                stance(&mut m.kind).expect("just seen").ready = true;
            }
            ("kabza" | "grip", Some(v)) if stance(&mut m.kind).is_some() => {
                stance(&mut m.kind).expect("just seen").grip = Some(vec3(v)?);
            }
            ("sol" | "left", None) if face => face_side(&mut m.kind, 0),
            ("sag" | "right", None) if face => face_side(&mut m.kind, 1),
            (_, _) if face => {
                return Err(format!("'{opt}' does not apply to {verb}; it takes a time (1..3), and sol or sağ"));
            }
            (k, v) if walk && walk_option(&mut m.kind, k, v, tempo)? => {}
            ("davula" | "davul" | "drums" | "hits", None) => match m.kind {
                Kind::Walk(_) | Kind::Path(_) | Kind::Look(_) | Kind::Act(_) => {
                    return Err(format!("'{opt}' plays a motion on each drum hit; use it with zıpla, nabız, salla, titre, git, döndür or ölçekle"))
                }
                _ => m.on_hits = true,
            },
            ("cosku" | "coskuyla" | "energy", None) => m.energy = true,
            ("devam" | "ardindan" | "sonra" | "then" | "continue", None) => match m.kind {
                Kind::Move(..) | Kind::Path(_) | Kind::Walk(_) | Kind::Hop(_) | Kind::Act(_) => m.chain = true,
                _ => return Err(format!("'{opt}' carries on from where the last movement ended; it applies to git, yol, yürü, koş and zıpla")),
            },
            ("git-gel" | "gitgel" | "pingpong" | "yoyo", None) => m.pingpong = true,
            ("kapali" | "closed", None) => match &mut m.kind {
                Kind::Path(p) => p.closed = true,
                Kind::Walk(w) if w.path.is_some() => w.path.as_mut().expect("checked").closed = true,
                _ => return Err("kapalı/closed only applies to yol/path".into()),
            },
            ("don" | "yonel" | "face" | "orient" | "on" | "front", v) => {
                let front = match v {
                    None => None,
                    Some(v) => Some(axis(v.trim_start_matches('+')).map_err(|_| {
                        format!("dön/face takes the node's forward axis, like dön=y or dön=(0,1,0); got '{v}'")
                    })?),
                };
                match &mut m.kind {
                    Kind::Path(p) => p.face = Some(front.unwrap_or([1.0, 0.0, 0.0])),
                    Kind::Look(l) if front.is_some() => l.front = front,
                    Kind::Look(_) => {}
                    _ => return Err("dön/face only applies to yol/path and bak/look".into()),
                }
            }
            ("tekrar" | "repeat" | "loop" | "dongu", None) => m.repeat = Some(None),
            ("tekrar" | "repeat", Some(v)) => {
                let n = num(v)?;
                if n < 1.0 || n.fract() != 0.0 || n > 10_000.0 {
                    return Err(format!("tekrar/repeat must be a whole number from 1 to 10000, got '{v}'"));
                }
                m.repeat = Some(Some(n as u32));
            }
            ("mentese" | "pivot" | "eksen", Some(v)) => {
                m.pivot = if is_vec(v) {
                    Pivot::Point(vec3(v)?)
                } else {
                    match fold(v).as_str() {
                        "merkez" | "orta" | "center" => Pivot::Center,
                        "alt" | "taban" | "bottom" => Pivot::Bottom,
                        "ust" | "tepe" | "top" => Pivot::Top,
                        "koken" | "origin" => Pivot::Origin,
                        _ => return Err(format!("menteşe/pivot '{v}' should be (x,y,z), merkez/center, alt/bottom, üst/top or köken/origin")),
                    }
                };
            }
            _ => {
                let word = opt.split('=').next().unwrap_or_default().trim();
                return Err(format!(
                    "unknown option '{opt}'{}",
                    crate::near::hint(word, OPTIONS)
                ));
            }
        }
    }
    // Plays of different sizes only join up when each one ends where it began.
    let returns = matches!(m.kind, Kind::Hop(_) | Kind::Shake(_))
        || matches!(m.ease, Ease::Hop | Ease::Wave | Ease::Pulse)
        || m.pingpong && matches!(m.kind, Kind::Move(..) | Kind::Rotate(..) | Kind::Scale(..));
    if m.energy && (!returns || m.chain) {
        return Err("coşku/energy changes the size of every play, so each must come back to where it began: use it with zıpla, nabız, salla, titre, or with git-gel".into());
    }
    if let Kind::Act(a) = &mut m.kind {
        a.struck()?;
    }
    Ok(m)
}

impl Walk {
    pub fn limbs(&self) -> Limbs {
        Limbs {
            legs: self.legs.clone(),
            knees: self.knees.clone(),
            arms: self.arms.clone(),
            elbows: self.elbows.clone(),
            ..Limbs::default()
        }
    }

    fn default_to(to: V3) -> Walk {
        Walk {
            legs: Vec::new(),
            arms: Vec::new(),
            knees: Vec::new(),
            elbows: Vec::new(),
            knee_angle: 45.0,
            elbow_angle: 25.0,
            to,
            stride: 1.0,
            stride_set: false,
            rise: None,
            angle: 25.0,
            arm_angle: None,
            bob: None,
            dir: None,
            path: None,
            run: false,
            planted: false,
            trot: false,
            sink: [0.0; 3],
            cycles: 1,
            spin: 0.0,
            follow: None,
            feet: Vec::new(),
        }
    }

    fn run_to(to: V3) -> Walk {
        Walk {
            stride: 0.7,
            angle: 40.0,
            knee_angle: 90.0,
            elbow_angle: 80.0,
            run: true,
            ..Walk::default_to(to)
        }
    }

    fn along(mut self, args: &[String], verb: &str) -> Result<Walk, String> {
        match args {
            [] => {}
            [to] => self.to = vec3(to)?,
            [kw, pts @ ..] if matches!(fold(kw).as_str(), "yol" | "rota" | "path") => {
                if pts.len() < 2 || pts.len() > 256 {
                    return Err(format!("{verb} yol/path takes 2 to 256 points: {verb} yol (0,0,0) (4,0,0) (4,4,0)"));
                }
                let points = pts.iter().map(|a| vec3(a)).collect::<Result<Vec<_>, _>>()?;
                self.path = Some(Path { points, closed: false, face: None });
            }
            _ => {
                return Err(format!(
                    "{verb} takes an optional distance or a path: {verb} (6,0,0)  or  {verb} yol (0,0,0) (4,0,0) (4,4,0); then bacaklar=sol_bacak sag_bacak"
                ))
            }
        }
        Ok(self)
    }
}

/// A walk or move as a four-legged figure does it; `None` for other motions.
fn as_beast(kind: &Kind, parts: &Limbs) -> Result<Option<Kind>, String> {
    use crate::beast::{find, Pace, ACTIONS};
    let (doing, dir) = match kind {
        Kind::Walk(w) => {
            let pace = match (w.trot, w.run) {
                (true, _) => Pace::Trot,
                (_, true) => Pace::Gallop,
                _ => Pace::Walk,
            };
            (BeastDoing::Go(pace, w.clone()), w.dir)
        }
        Kind::Act(a) => {
            let Some(action) = find(&a.verb) else {
                let can: Vec<&str> = ACTIONS.iter().map(|a| a.names[0]).collect();
                return Err(format!(
                    "a four-legged figure cannot do '{}' (it can: yürü, tırıs, koş, {})",
                    a.verb,
                    can.join(", ")
                ));
            };
            if a.to.is_some() && !ACTIONS[action].travel {
                return Err(format!(
                    "'{}' is done on the spot; it takes no distance",
                    a.verb
                ));
            }
            let act = Act {
                action,
                ..(**a).clone()
            };
            (BeastDoing::Act(Box::new(act)), a.dir)
        }
        _ => return Ok(None),
    };
    Ok(Some(Kind::Beast(Box::new(Beast {
        limbs: parts.clone(),
        doing,
        dir,
    }))))
}

fn stance(kind: &mut Kind) -> Option<&mut crate::face::Stance> {
    match kind {
        Kind::Face(f) => match &mut f.doing {
            crate::face::FaceDoing::Stance(s) => Some(s),
            _ => None,
        },
        _ => None,
    }
}

fn face_side(kind: &mut Kind, side: usize) {
    if let Kind::Face(f) = kind {
        f.side = Some(side);
    }
}

/// `topalla, karın`, `sar, bacak`: where it hurts; false for other words.
fn wound(a: &mut Act, word: &str, verb: &str) -> Result<bool, String> {
    let part = match word {
        "bacak" | "leg" => "bacak",
        "kol" | "omuz" | "arm" | "shoulder" => "kol",
        "karin" | "belly" | "gut" => "karin",
        _ => return Ok(false),
    };
    if a.object.is_some() {
        return Err(format!("'{word}' is for its own wound; leave it out"));
    }
    // What the bare word means is the first of its kind.
    let own = crate::act::find(&format!("{verb}-{part}"));
    a.action = own.or(crate::act::find(verb)).expect("in the table");
    Ok(true)
}

/// `arkadan`, `kafa`: where a blow comes from and what it strikes; false for other words.
fn blow(a: &mut Act, word: &str, verb: &str) -> Result<bool, String> {
    match word {
        "sert" | "hard" if verb == "sarsil" => a.much = 1.5,
        "hafif" | "light" if verb == "sarsil" => a.much = 0.55,
        _ => return part_struck(a, word, verb),
    }
    Ok(true)
}

fn part_struck(a: &mut Act, word: &str, verb: &str) -> Result<bool, String> {
    let from = match word {
        "onden" | "from-front" => Some(From::Front),
        "arkadan" | "from-behind" | "from-back" => Some(From::Back),
        "soldan" | "from-left" => Some(From::Left),
        "sagdan" | "from-right" => Some(From::Right),
        // How one lies that gets up.
        "sirtustu" | "on-back" if verb == "dogrul" => Some(From::Front),
        "yuzustu" | "face-down" if verb == "dogrul" => Some(From::Back),
        _ => None,
    };
    let part = match word {
        "kafa" | "bas" | "head" => Some(Part::Head),
        "karin" | "belly" | "gut" => Some(Part::Belly),
        "bacak" | "leg" if verb == "sarsil" => Some(Part::Leg),
        "kol" | "omuz" | "arm" | "shoulder" if verb == "sarsil" => Some(Part::Arm),
        "dizustu" | "diz-ustu" | "on-knees" | "bacak" | "leg" if verb == "ol" => Some(Part::Knees),
        "savrularak" | "savrul" | "blown" if verb == "ol" => Some(Part::Blast),
        _ => None,
    };
    if verb == "dogrul" && part.is_some() || from.is_none() && part.is_none() {
        return Ok(false);
    }
    if from.is_some() && a.blow.0.is_some() || part.is_some() && a.blow.1.is_some() {
        return Err(format!(
            "'{word}': a blow comes from one side and strikes one part"
        ));
    }
    a.blow = (a.blow.0.or(from), a.blow.1.or(part));
    Ok(true)
}

/// Options of a character move; returns false for keys it does not know.
fn act_option(kind: &mut Kind, key: &str, val: Option<&str>) -> Result<bool, String> {
    let Kind::Act(a) = kind else {
        return Ok(false);
    };
    let verb = match a.beasts_only {
        true => "",
        false => crate::act::ACTIONS[a.action].names[0],
    };
    match (key, val) {
        (k, None) if ["gozetle", "siperden-ates"].contains(&verb) => match k {
            "sol" | "soldan" | "left" => a.past = Some(true),
            "sag" | "sagdan" | "right" => a.past = Some(false),
            _ => return Ok(false),
        },
        (k, None) if ["topalla", "yarali", "sar"].contains(&verb) && wound(a, k, verb)? => {}
        ("sol" | "solak" | "left", None) => a.left = true,
        ("yerinde" | "in-place" | "inplace", None) => {
            if a.to.is_some() || a.distance.is_some() {
                return Err("yerinde/in-place goes nowhere; leave out the distance".into());
            }
            a.in_place = true;
        }
        ("yon" | "dir" | "direction" | "front" | "facing", Some(v)) => a.dir = Some(axis(v)?),
        ("dongu" | "loop", None) if ["siper", "yat", "comel"].contains(&verb) => {
            let waits = match verb {
                "siper" => "siperde",
                "yat" => "yatik",
                _ => "comelik",
            };
            a.action = crate::act::find(waits).expect("in the table");
        }
        ("alcak" | "low", None) if verb == "sinsi" => {
            a.action = crate::act::find("sinsi-alcak").expect("in the table");
        }
        ("yatan" | "yatarken" | "from-prone", None) if verb == "dogrul" => {
            a.action = crate::act::find("dogrul-yat").expect("in the table");
        }
        ("dongu" | "loop", None) if !a.beasts_only && crate::act::ACTIONS[a.action].sits => {
            let seated = crate::act::find("oturmus").expect("in the table");
            if !["otur", "oturmus"].contains(&crate::act::ACTIONS[a.action].names[0]) {
                return Err("only otur/sit has döngü/loop".into());
            }
            a.action = seated;
        }
        ("yukseklik" | "height", Some(v))
            if ["atla", "birak"].contains(&verb) || crate::act::ACTIONS[a.action].sits =>
        {
            let h = num(v)?;
            if h < 0.0 {
                return Err("yükseklik/height cannot be negative".into());
            }
            a.height = Some(h);
        }
        ("ustune" | "uzerine" | "onto", Some(v)) if verb == "birak" && a.object.is_some() => {
            a.onto = Some(v.trim_matches('"').to_string());
        }
        ("elde" | "in-hand" | "held", None) if verb == "tut" => a.held = true,
        ("tek-el" | "tekel" | "one-hand" | "onehand", None) if a.object.is_some() => {
            a.both = Some(false);
        }
        ("iki-el" | "ikiel" | "two-hands" | "twohands", None) if a.object.is_some() => {
            a.both = Some(true);
        }
        ("mentese" | "hinge", Some(v)) if ["ac", "kapat"].contains(&verb) => {
            a.hinge = Some(match fold(v).as_str() {
                "sol" | "left" => true,
                "sag" | "right" => false,
                _ => return Err(format!("menteşe/hinge is sol/left or sağ/right, not '{v}'")),
            });
        }
        ("cekerek" | "pull" | "pulling", None) if ["ac", "kapat"].contains(&verb) => {
            a.pull = Some(true);
        }
        ("iterek" | "push" | "pushing", None) if ["ac", "kapat"].contains(&verb) => {
            a.pull = Some(false);
        }
        ("kemerden" | "belinden" | "from-belt", None) if ["tut", "firlat"].contains(&verb) => {
            if a.object.is_none() {
                return Err(
                    "kemerden/from-belt needs the thing: fırlat bomba (6,0,0), kemerden".into(),
                );
            }
            (a.belt, a.both) = (true, Some(false));
            if verb == "tut" {
                a.action = crate::act::find("tut-kemer").expect("in the table");
            }
        }
        ("kemere" | "beline" | "to-belt", None) if verb == "birak" => {
            a.belt = true;
            a.action = crate::act::find("birak-kemer").expect("in the table");
        }
        ("dik" | "upright", None) if verb == "tut" => a.upright = true,
        // A bucket or a lantern: in one hand by its handle, hanging.
        ("sapindan" | "by-handle" | "kulpundan", None) if verb == "tut" => {
            (a.upright, a.hangs, a.both) = (true, true, Some(false));
        }
        // A sack or a log: up on the shoulder, one hand on it.
        ("omzunda" | "omuzda" | "omuza" | "on-shoulder" | "shoulder", None) if verb == "tut" => {
            (a.shoulder, a.both) = (true, Some(false));
        }
        ("kollarindan" | "kollarından" | "by-handles" | "barrow", None) if verb == "tut" => {
            (a.barrow, a.both) = (true, Some(true));
        }
        ("birlikte" | "together" | "ikimiz", None) if verb == "tut" => {
            (a.together, a.both) = (true, Some(true));
        }
        ("kalkan" | "shield", None) if verb == "tut" => {
            (a.upright, a.shield, a.left, a.both) = (true, true, true, Some(false));
        }
        ("yay" | "bow", None) if verb == "tut" => {
            (a.upright, a.left, a.both) = (true, true, Some(false));
        }
        ("kiris" | "string", Some(v)) if verb == "tut" => {
            (a.upright, a.left, a.both) = (true, true, Some(false));
            a.string = Some(pair("kiriş", v)?);
        }
        (k, None) if ["sarsil", "ol", "dogrul"].contains(&verb) && blow(a, k, verb)? => {}
        // Shoved out of the car it sits in.
        ("disari" | "out-of-car" | "fall-out", None) if verb == "ittir" => a.out = true,
        ("iska" | "miss", None)
            if a.target().is_some() && crate::act::ACTIONS[a.action].hits.is_some() =>
        {
            a.answer = Some(None);
        }
        (k, None) if a.target().is_some() && crate::act::ACTIONS[a.action].hits.is_some() => {
            // How the other one takes it: `vur eda, kafa`, `vur eda, öl, arkadan`.
            let told = match a.answer {
                None => usual_answer(verb),
                Some(Some(i)) => crate::act::ACTIONS[i].names[0],
                Some(None) => "",
            };
            if ["sarsil", "ol"].contains(&told) && blow(a, k, told)? {
                return Ok(true);
            }
            let k = if k == "dodge" { "siyril" } else { k };
            let does =
                crate::act::find(k).filter(|&i| ANSWERS.contains(&crate::act::ACTIONS[i].names[0]));
            let Some(i) = does else { return Ok(false) };
            a.answer = Some(Some(i));
        }
        ("ustunde" | "mounted" | "riding" | "icinde" | "inside", None) if verb == "bin" => {
            a.action = crate::act::find("binili").expect("in the table");
        }
        ("disari" | "fall-out" | "out-of-car", None) if verb == "ol" => a.out = true,
        ("atla" | "atlayarak" | "leap", None) if verb == "bin" => a.leap = true,
        ("camdan" | "out-window", None) if ["ates", "nisan-al"].contains(&verb) => {
            a.window = Some(0.0);
        }
        ("direksiyon" | "wheel", Some(v)) if ["bin", "binili"].contains(&verb) => {
            a.wheel = Some(v.to_string());
        }
        ("koltuk" | "seat", Some(v)) if ["bin", "binili", "iceri-cek"].contains(&verb) => {
            a.seat = Some(match fold(v).as_str() {
                "surucu" | "driver" => 0,
                "yolcu" | "on-yolcu" | "passenger" => 1,
                "arka" | "arka-sol" | "back" | "back-left" => 2,
                "arka-sag" | "back-right" => 3,
                "ayakta" | "standing" => STANDS,
                _ => return Err(format!("koltuk/seat is sürücü, yolcu, arka-sol, arka-sağ or ayakta (driver, passenger, back-left, back-right, standing); got '{v}'")),
            });
        }
        ("asili" | "hanging", None) if verb == "cik" => a.hung = true,
        ("dongu" | "loop", None) if verb == "asil" => {
            a.action = crate::act::find("asili").expect("in the table");
        }
        ("kosarak" | "running", None) if verb == "as" => a.running = true,
        ("cekmece" | "drawer", None) if ["ac", "kapat"].contains(&verb) => a.drawer = true,
        ("kabza" | "grip", Some(v)) if a.object.is_some() => {
            a.grip = Some(vec3(v)?);
            a.both = Some(false);
        }
        (k, Some(v)) => return a.limbs.option(k, v),
        _ => return Ok(false),
    }
    Ok(true)
}

/// Options of `yürü`; returns false for keys it does not know.
fn walk_option(
    kind: &mut Kind,
    key: &str,
    val: Option<&str>,
    tempo: Option<Tempo>,
) -> Result<bool, String> {
    let Kind::Walk(w) = kind else {
        return Ok(false);
    };
    let Some(v) = val else { return Ok(false) };
    let angle = |v: &str| -> Result<f64, String> {
        let a = num(v)?;
        if !(0.0..=80.0).contains(&a.abs()) {
            return Err(format!(
                "swing angle '{v}' should be between 0 and 80 degrees"
            ));
        }
        Ok(a)
    };
    match key {
        "bacaklar" | "bacak" | "legs" => w.legs = pair("bacaklar", v)?,
        "kollar" | "kol" | "arms" => w.arms = pair("kollar", v)?,
        "dizler" | "diz" | "alt-bacaklar" | "knees" | "shins" => w.knees = pair("dizler", v)?,
        "dirsekler" | "dirsek" | "on-kollar" | "elbows" | "forearms" => {
            w.elbows = pair("dirsekler", v)?
        }
        "diz-aci" | "knee-angle" | "dirsek-aci" | "elbow-angle" => {
            let a = num(v)?;
            if !(0.0..=150.0).contains(&a) {
                return Err(format!(
                    "bend angle '{v}' should be between 0 and 150 degrees"
                ));
            }
            if matches!(key, "diz-aci" | "knee-angle") {
                w.knee_angle = a;
            } else {
                w.elbow_angle = a;
            }
        }
        "adim" | "stride" => {
            let s = time_len(v, tempo)?;
            if !(0.05..=60.0).contains(&s) {
                return Err(format!(
                    "adım/stride is seconds per stride, between 0.05 and 60; got '{v}'"
                ));
            }
            w.stride = s;
            w.stride_set = true;
        }
        "aci" | "angle" | "swing" => w.angle = angle(v)?,
        "kol-aci" | "kolaci" | "arm-angle" => w.arm_angle = Some(angle(v)?),
        "yaylan" | "bob" => {
            let b = num(v)?;
            if b < 0.0 {
                return Err("yaylan/bob is how far the body dips; it cannot be negative".into());
            }
            w.bob = Some(b);
        }
        "basamak" | "basamaklar" | "merdiven" | "stairs" | "riser" => {
            let r = num(v)?;
            if r <= 0.0 {
                return Err(format!(
                    "basamak/stairs is the height of one step, like basamak=0.18; got '{v}'"
                ));
            }
            w.rise = Some(r);
        }
        "yon" | "dir" | "direction" | "front" | "facing" => w.dir = Some(axis(v)?),
        _ => return Ok(false),
    }
    Ok(true)
}

pub fn parse(src: &str) -> Result<Script, String> {
    parse_with(src, None)
}

/// Parses a script; `song` is the beat found in a song (`--muzik`), which a `tempo` line overrides.
pub fn parse_with(src: &str, song: Option<Tempo>) -> Result<Script, String> {
    let mut sc = Script::default();
    let mut tempo = song;
    for (i, raw) in src.lines().enumerate() {
        let n = i + 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let err = |e: String| format!("line {n}: {e}");
        let first = fold(line.split_whitespace().next().unwrap_or(""));
        if matches!(first.as_str(), "klip" | "clip") && !line.contains(':') {
            let name = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            let (name, looped) = match name.rsplit_once(',') {
                Some((name, o)) if matches!(fold(o.trim()).as_str(), "dongu" | "loop") => {
                    (name.trim_end(), true)
                }
                _ => (name, false),
            };
            let name = name.trim_matches('"');
            if name.is_empty() {
                return Err(err("klip/clip needs a name: klip yürü".into()));
            }
            if sc.clips.iter().any(|(c, _)| c == name) {
                return Err(err(format!("clip '{name}' is defined twice")));
            }
            let clip = Script {
                looped,
                ..Script::default()
            };
            sc.clips.push((name.to_string(), clip));
            continue;
        }
        if matches!(first.as_str(), "yon" | "direction") && !line.contains(':') {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            sc.headings.extend(parse_heading(n, rest).map_err(err)?);
            continue;
        }
        if matches!(first.as_str(), "donus" | "turn") && !line.contains(':') {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            sc.turns.extend(parse_around(n, rest).map_err(err)?);
            continue;
        }
        if matches!(first.as_str(), "gecis" | "transition") && !line.contains(':') {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            sc.changes.extend(parse_change(n, rest).map_err(err)?);
            continue;
        }
        // Timed lines go to the clip being written, if any.
        let target: &mut Script = match sc.clips.last_mut() {
            Some((_, c)) => c,
            None => &mut sc,
        };
        let _ = &target;
        if matches!(first.as_str(), "kemik" | "bone") {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            let (body, parent) = match rest.split_once("->").or_else(|| rest.split_once('→')) {
                Some((b, p)) => (b.trim(), Some(p.trim().trim_matches('"').to_string())),
                None => (rest, None),
            };
            let w = words(body);
            let [name, head, tail] = w.as_slice() else {
                return Err(err("kemik/bone takes a name, a head and a tail point: kemik on_kol (1.5,0,1) (2.7,0,1) -> ust_kol".into()));
            };
            let (head, tail) = (vec3(head).map_err(err)?, vec3(tail).map_err(err)?);
            if crate::math::len(crate::math::sub(tail, head)) < 1e-9 {
                return Err(err("a bone's head and tail must differ".into()));
            }
            if parent.as_deref() == Some("") {
                return Err(err("missing parent bone after ->".into()));
            }
            sc.bones.push(Bone {
                line: n,
                name: name.trim_matches('"').to_string(),
                head,
                tail,
                parent,
            });
            continue;
        }
        if matches!(first.as_str(), "deri" | "skin") {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            let w: Vec<&str> = rest
                .split(|c: char| c.is_whitespace() || c == ',' || c == ':')
                .filter(|w| !w.is_empty() && *w != "->")
                .collect();
            let Some((node, bones)) = w.split_first().filter(|(_, b)| !b.is_empty()) else {
                return Err(err(
                    "deri/skin takes a part and its bones: deri kol: ust_kol on_kol".into(),
                ));
            };
            sc.skins.push((
                n,
                node.trim_matches('"').to_string(),
                bones
                    .iter()
                    .map(|b| b.trim_matches('"').to_string())
                    .collect(),
            ));
            continue;
        }
        if matches!(
            first.as_str(),
            "figur" | "figure" | "karakter" | "character"
        ) {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            let usage = "figür/figure takes a body and its parts: figür govde: bacaklar=sol sag, dizler=.. .., kollar=.. .., dirsekler=.. .., kafa=kafa";
            let (body, parts) = split_name(rest).ok_or_else(|| err(usage.into()))?;
            let body = body.trim().trim_matches('"');
            let mut limbs = Limbs::default();
            if matches!(fold(parts.trim()).as_str(), "otomatik" | "oto" | "auto") {
                limbs.auto = true;
            }
            let named = split_top(parts).into_iter().filter(|p| !p.is_empty());
            let auto = limbs.auto;
            for part in named.filter(|_| !auto) {
                let (k, v) = part.split_once('=').ok_or_else(|| err(usage.into()))?;
                if matches!(
                    fold(k.trim()).as_str(),
                    "yon" | "dir" | "direction" | "front" | "facing"
                ) {
                    limbs.front = Some(axis(v.trim()).map_err(err)?);
                    continue;
                }
                if !limbs.option(&fold(k.trim()), v.trim()).map_err(err)? {
                    let near = crate::near::hint(k.trim(), PARTS);
                    return Err(err(format!("unknown part '{}'{near}; {usage}", k.trim())));
                }
            }
            if body.is_empty() || limbs == Limbs::default() {
                return Err(err(usage.into()));
            }
            if sc.figures.iter().any(|(_, b, _)| b == body) {
                return Err(err(format!("figure '{body}' is defined twice")));
            }
            if limbs.legs.is_empty() && !limbs.knees.is_empty()
                || limbs.arms.is_empty() && !limbs.elbows.is_empty()
            {
                return Err(err(
                    "dizler/knees need bacaklar=, and dirsekler/elbows need kollar=".into(),
                ));
            }
            if limbs.four && limbs.legs.is_empty() {
                return Err(err(
                    "ön-bacaklar/front-legs need arka-bacaklar=/hind-legs= too".into(),
                ));
            }
            sc.figures.push((n, body.to_string(), limbs));
            continue;
        }
        if matches!(first.as_str(), "kosum" | "hitch") {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            let parts: Vec<&str> = rest
                .split(|c: char| c.is_whitespace() || c == '→')
                .filter(|w| !w.is_empty() && !matches!(*w, "->" | "to" | "=>"))
                .collect();
            let [cart, animals @ ..] = parts.as_slice() else {
                return Err(err(
                    "koşum/hitch takes a cart and the animal that draws it: koşum araba -> at"
                        .into(),
                ));
            };
            let animals: Vec<String> = animals
                .iter()
                .map(|a| a.trim_matches(|c| c == '"' || c == ',').to_string())
                .filter(|a| !a.is_empty())
                .collect();
            if animals.is_empty() {
                return Err(err(
                    "koşum/hitch takes a cart and the animal that draws it: koşum araba -> at"
                        .into(),
                ));
            }
            sc.hitches
                .push((n, cart.trim_matches('"').to_string(), animals));
            continue;
        }
        if matches!(first.as_str(), "bagla" | "attach" | "parent") {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            let parts: Vec<&str> = rest
                .split(|c: char| c.is_whitespace() || c == '→')
                .filter(|w| !w.is_empty() && !matches!(*w, "->" | "to" | "=>"))
                .collect();
            let [child, parent] = parts.as_slice() else {
                return Err(err("bağla/attach takes two nodes: bağla ön_kol -> üst_kol (ön_kol moves with üst_kol)".into()));
            };
            sc.attach.push((
                n,
                child.trim_matches('"').to_string(),
                parent.trim_matches('"').to_string(),
            ));
            continue;
        }
        if matches!(first.as_str(), "sarkan" | "dangle") {
            let rest = line[line.find(char::is_whitespace).unwrap_or(line.len())..].trim();
            sc.dangles.push(parse_dangle(n, rest).map_err(err)?);
            continue;
        }
        if !line.contains(':') {
            let val = line
                .split_whitespace()
                .nth(1)
                .ok_or_else(|| err(format!("'{line}' needs a value")))?;
            match first.as_str() {
                "tempo" | "bpm" => {
                    // Twice or half the song's tempo, when the song was read at the wrong speed.
                    let scale = match fold(val).as_str() {
                        "iki-kat" | "ikikat" | "x2" | "double" => Some(2.0),
                        "yarim" | "yari" | "/2" | "half" => Some(0.5),
                        _ => None,
                    };
                    let bpm = match scale {
                        Some(k) => song.map(|s| s.bpm * k).ok_or_else(|| {
                            err(format!(
                                "'tempo {val}' changes a song's tempo; give the song with --muzik"
                            ))
                        })?,
                        None => num(val).map_err(err)?,
                    };
                    if !(20.0..=400.0).contains(&bpm) {
                        return Err(err("tempo is beats per minute, between 20 and 400".into()));
                    }
                    let first = match line.split_whitespace().nth(2) {
                        Some(f) => {
                            let f = num(f).map_err(err)?;
                            if !(0.0..=60.0).contains(&f) {
                                return Err(err(
                                    "the first beat's time must be between 0 and 60 seconds".into(),
                                ));
                            }
                            f
                        }
                        // Keep the song's first beat, if there is a song.
                        None => song.map(|s| s.first % (60.0 / bpm)).unwrap_or(0.0),
                    };
                    tempo = Some(Tempo { bpm, first });
                }
                "sure" | "duration" => {
                    let d = time_at(val, tempo).map_err(err)?;
                    if !(0.01..=3600.0).contains(&d) {
                        return Err(err(
                            "süre/duration must be between 0.01 and 3600 seconds".into()
                        ));
                    }
                    target.duration = Some(d);
                }
                "fps" | "kare" => {
                    let f = num(val).map_err(err)?;
                    if !(1.0..=240.0).contains(&f) {
                        return Err(err("fps must be between 1 and 240".into()));
                    }
                    target.fps = Some(f);
                }
                _ => {
                    return Err(err(format!(
                        "expected 'node: motion' or süre/fps/tempo, got '{line}'"
                    )))
                }
            }
            continue;
        }
        let (node, body) =
            split_name(line).ok_or_else(|| err("missing ':' after the node's name".into()))?;
        let node = node.trim().trim_matches('"');
        if node.is_empty() {
            return Err(err("missing node name before ':'".into()));
        }
        target
            .motions
            .push(parse_motion(n, node, body, tempo).map_err(err)?);
    }
    sc.tempo = tempo;
    join_figures(&mut sc)?;
    if let Some((name, _)) = sc.clips.iter().find(|(_, c)| c.motions.is_empty()) {
        return Err(format!("clip '{name}' has no motions"));
    }
    for c in &sc.headings {
        let name = c.name();
        if !sc.clips.iter().any(|(n, _)| *n == c.clip) {
            return Err(format!(
                "line {}: there is no klip '{}' to go another way",
                c.line, c.clip
            ));
        }
        if sc.clips.iter().any(|(n, _)| *n == name) {
            return Err(format!("line {}: there is a klip '{name}' already", c.line));
        }
        if let Some(t) = sc.turns.iter().find(|t| t.name() == name) {
            return Err(format!(
                "line {}: line {} makes a clip '{name}' already",
                c.line, t.line
            ));
        }
    }
    for (k, c) in sc.turns.iter().enumerate() {
        let name = c.name();
        if !sc.clips.iter().any(|(n, _)| *n == c.clip) {
            return Err(format!(
                "line {}: there is no klip '{}' to turn in",
                c.line, c.clip
            ));
        }
        if sc.clips.iter().any(|(n, _)| *n == name) {
            return Err(format!("line {}: there is a klip '{name}' already", c.line));
        }
        // The same again is no harm, but not another under the same name.
        let mut before = sc.turns[..k].iter().filter(|o| o.name() == name);
        if let Some(o) = before.find(|o| (o.left, o.place) != (c.left, c.place)) {
            return Err(format!(
                "line {}: line {} makes a clip '{name}' already",
                c.line, o.line
            ));
        }
    }
    for (k, c) in sc.changes.iter().enumerate() {
        // The same again is no harm, but not another under the same name.
        let same = |o: &&Change| (&o.from, &o.to, o.seconds) == (&c.from, &c.to, c.seconds);
        let mut before = sc.changes[..k].iter().filter(|o| o.name() == c.name());
        if let Some(o) = before.find(|o| !same(o)) {
            return Err(format!(
                "line {}: line {} makes a clip '{}' already",
                c.line,
                o.line,
                c.name()
            ));
        }
        for name in [&c.from, &c.to] {
            if !sc.clips.iter().any(|(n, _)| n == name) {
                return Err(format!(
                    "line {}: there is no klip '{name}' to change between",
                    c.line
                ));
            }
        }
        let name = c.name();
        if sc.clips.iter().any(|(n, _)| *n == name) {
            return Err(format!("line {}: there is a klip '{name}' already", c.line));
        }
    }
    // Hitched for good: in every clip.
    for (_, c) in &mut sc.clips {
        c.hitches.clone_from(&sc.hitches);
    }
    if sc.motions.is_empty()
        && sc.attach.is_empty()
        && sc.hitches.is_empty()
        && sc.bones.is_empty()
        && sc.clips.is_empty()
        && sc.dangles.is_empty()
    {
        return Err("script has no motions (write lines like  kapi: döndür z 90, 0..1)".into());
    }
    Ok(sc)
}

/// `yürü koş, sol sağ geri`: every clip every way.
fn parse_heading(line: usize, rest: &str) -> Result<Vec<Heading>, String> {
    // To the left is +; in both languages, and as the name of the clip has it.
    const WAYS: [(&str, &str, &str, f64); 7] = [
        ("sol", "left", "yan_sol side_left", 90.0),
        ("sağ", "right", "yan_sağ side_right", -90.0),
        ("geri", "back", "geri back", 180.0),
        ("sol-ön", "front-left", "sol_ön front_left", 45.0),
        ("sağ-ön", "front-right", "sağ_ön front_right", -45.0),
        ("sol-geri", "back-left", "sol_geri back_left", 135.0),
        ("sağ-geri", "back-right", "sağ_geri back_right", -135.0),
    ];
    let usage = "yön/direction takes clips of this script and ways: yön yürü koş, sol sağ geri sol-ön sağ-ön sol-geri sağ-geri (or: yön yürü, hepsi)";
    let all = split_top(rest);
    let mut ways: Vec<(String, f64)> = Vec::new();
    let mut take = |k: usize, english: bool| {
        let word = WAYS[k].2.split(' ').nth(usize::from(english));
        let way = (word.unwrap_or_default().to_string(), WAYS[k].3);
        if !ways.contains(&way) {
            ways.push(way);
        }
    };
    for w in all[1..].iter().flat_map(|o| o.split_whitespace()) {
        let w = fold(w);
        if matches!(w.as_str(), "hepsi" | "all") {
            (0..WAYS.len()).for_each(|k| take(k, w == "all"));
            continue;
        }
        let k = WAYS.iter().position(|x| fold(x.0) == w || x.1 == w);
        let k = k.ok_or(usage)?;
        take(k, WAYS[k].1 == w);
    }
    let clips = words(all[0]);
    if clips.is_empty() || ways.is_empty() {
        return Err(usage.into());
    }
    let each = clips.iter().flat_map(|c| ways.iter().map(move |w| (c, w)));
    let each = each.map(|(clip, (word, angle))| Heading {
        line,
        clip: clip.trim_matches('"').to_string(),
        word: word.clone(),
        angle: *angle,
    });
    Ok(each.collect())
}

/// `bekle yürü, sol sağ 120, yerinde`: every clip to every side.
fn parse_around(line: usize, rest: &str) -> Result<Vec<Around>, String> {
    let usage = "dönüş/turn takes clips of this script and a side: dönüş bekle yürü koş, sol sağ (or: dönüş bekle, sol 180, yerinde)";
    let all = split_top(rest);
    let clips: Vec<String> = words(all[0])
        .iter()
        .map(|w| w.trim_matches('"').to_string())
        .collect();
    let mut sides: Vec<(bool, String)> = Vec::new();
    let (mut angle, mut place) = (None, false);
    for w in all[1..].iter().flat_map(|o| o.split_whitespace()) {
        match fold(w).as_str() {
            "sol" | "sola" | "left" => sides.push((true, w.to_string())),
            "sag" | "saga" | "right" => sides.push((false, w.to_string())),
            "yerinde" | "in-place" => place = true,
            n => {
                let a = num(n.trim_end_matches('°')).map_err(|_| usage)?;
                if !(1.0..=360.0).contains(&a) || angle.is_some() {
                    return Err("dönüş/turn takes one angle, from 1 to 360 degrees; the side says which way".into());
                }
                angle = Some(a);
            }
        }
    }
    if clips.is_empty() || sides.is_empty() {
        return Err(usage.into());
    }
    let each = clips.iter().flat_map(|c| sides.iter().map(move |s| (c, s)));
    let each = each.map(|(clip, (left, side))| Around {
        line,
        clip: clip.clone(),
        left: *left,
        side: side.clone(),
        angle,
        place,
    });
    Ok(each.collect())
}

/// `yürü -> koş -> yürü, 0.6`: each to the next, in so many seconds.
fn parse_change(line: usize, rest: &str) -> Result<Vec<Change>, String> {
    let usage = "geçiş/transition takes clips of this script and how long it may last: geçiş yürü -> koş, 0.6";
    let all = split_top(rest);
    let chain = all[0].replace('→', "->");
    let names: Vec<String> = chain
        .split("->")
        .map(|n| n.trim().trim_matches('"').to_string())
        .collect();
    if names.len() < 2 || names.iter().any(String::is_empty) || all.len() > 2 {
        return Err(usage.into());
    }
    let seconds = match all.get(1) {
        Some(s) => {
            let s = s.split_once('=').map_or(*s, |x| x.1).trim();
            let s = num(s).map_err(|_| usage)?;
            if !(0.05..=10.0).contains(&s) {
                return Err("geçiş/transition lasts from 0.05 to 10 seconds".into());
            }
            Some(s)
        }
        None => None,
    };
    let pairs = names.windows(2).map(|p| Change {
        line,
        from: p[0].clone(),
        to: p[1].clone(),
        seconds,
    });
    Ok(pairs.collect())
}

fn parse_dangle(line: usize, rest: &str) -> Result<Dangle, String> {
    let usage = "sarkan/dangle takes parts from the top down and what they hang from: sarkan pelerin1 pelerin2 -> govde, sertlik=0.1 (or sarkan otomatik for a skeleton's hair, cape, tail, ears)";
    let all = split_top(rest);
    let (parts, parent) = match all[0].split_once("->").or_else(|| all[0].split_once('→')) {
        Some((p, up)) => (p, Some(up.trim().trim_matches('"').to_string())),
        None => (all[0], None),
    };
    let mut d = Dangle {
        line,
        parts: parts
            .split_whitespace()
            .map(|w| w.trim_matches('"').to_string())
            .collect(),
        parent,
        stiff: None,
        wind: None,
    };
    if d.parts.is_empty() || d.parent.as_deref() == Some("") {
        return Err(usage.into());
    }
    if let [one] = d.parts.as_slice() {
        if matches!(fold(one).as_str(), "otomatik" | "oto" | "auto") {
            if d.parent.is_some() {
                return Err(usage.into());
            }
            d.parts.clear();
        }
    }
    for o in &all[1..] {
        let (k, v) = o.split_once('=').ok_or(usage)?;
        match fold(k.trim()).as_str() {
            "sertlik" | "sert" | "stiff" | "stiffness" => {
                let s = num(v)?;
                if !(0.0..=1.0).contains(&s) {
                    return Err("sertlik/stiff goes from 0 (a loose cloth) to 1 (a rod)".into());
                }
                d.stiff = Some(s);
            }
            "ruzgar" | "wind" => d.wind = Some(vec3(v.trim())?),
            _ => return Err(format!("unknown option '{}'; {usage}", k.trim())),
        }
    }
    Ok(d)
}

/// Added to the line of a move for what the other figure does in it.
pub(crate) const PARTNER: usize = 1 << 28;

/// A figure of the script: its line, its body and its parts.
type Figure = (usize, String, Limbs);

fn is_four(figures: &[Figure], body: &str) -> bool {
    figures.iter().any(|f| f.1 == body && f.2.four)
}

/// What the script calls a body.
fn called<'a>(figures: &'a [Figure], body: &'a str) -> &'a str {
    let own = figures.iter().find(|f| f.1 == body);
    own.and_then(|f| f.2.called.as_deref()).unwrap_or(body)
}

/// The line that put a figure in a saddle, if it still sits there.
pub(crate) fn riding<'a>(motions: &'a [Motion], node: &str, t: f64) -> Option<&'a Motion> {
    use crate::act::ACTIONS;
    let name = |m: &Motion| match &m.kind {
        Kind::Act(a) if !a.beasts_only => ACTIONS[a.action].names[0],
        _ => "",
    };
    let all = motions
        .iter()
        .filter(|m| m.node == node && m.start <= t + 1e-9);
    let all = all.filter(|m| ["bin", "binili", "attan-in", "ol"].contains(&name(m)));
    let last = all.max_by(|a, b| a.start.total_cmp(&b.start))?;
    // Shoved out of it since.
    let shoved = motions.iter().any(|m| {
        matches!(&m.kind, Kind::Act(a) if a.out && a.target().is_some_and(|o| o == node))
            && m.start >= last.start
            && m.start <= t + 1e-9
    });
    (["bin", "binili"].contains(&name(last)) && !shoved).then_some(last)
}

/// `in at` gets off it, and what is done in the saddle can be done there.
fn mind_the_saddle(motions: &mut [Motion], figures: &[Figure]) -> Result<(), String> {
    use crate::act::{find, ACTIONS};
    // Over to the wheel of the car it sits in.
    let wheels: Vec<Option<String>> = motions
        .iter()
        .map(|m| match &m.kind {
            Kind::Act(a)
                if ACTIONS[a.action].names[1] == "direksiyonu-kap" && a.object.is_none() =>
            {
                riding(motions, &m.node, m.start - 1e-6).and_then(|o| match &o.kind {
                    Kind::Act(b) => b.object.clone(),
                    _ => None,
                })
            }
            _ => None,
        })
        .collect();
    for (m, car) in motions.iter_mut().zip(wheels) {
        if let (Kind::Act(a), Some(car)) = (&mut m.kind, car) {
            a.object = Some(car);
        }
    }
    // Sitting on in a seat ends where it goes over to the wheel.
    let grab = |m: &Motion| matches!(&m.kind, Kind::Act(a) if ACTIONS[a.action].names[1] == "direksiyonu-kap");
    let sits =
        |m: &Motion| matches!(&m.kind, Kind::Act(a) if ACTIONS[a.action].names[0] == "binili");
    let ends: Vec<Option<f64>> = motions
        .iter()
        .map(|m| {
            let next = motions
                .iter()
                .filter(|o| o.node == m.node && grab(o) && o.start > m.start);
            let next = next.map(|o| o.start).fold(f64::INFINITY, f64::min);
            (sits(m) && m.end.is_none() && next.is_finite()).then_some(next)
        })
        .collect();
    for (m, end) in motions.iter_mut().zip(ends) {
        if end.is_some() {
            m.end = end;
        }
    }
    // Out of a car or off a motorbike it is in, as off an animal.
    let inside: Vec<bool> = motions
        .iter()
        .map(|m| match (&m.kind, riding(motions, &m.node, m.start)) {
            (Kind::Act(a), Some(on)) => match &on.kind {
                Kind::Act(b) => a.object.is_some() && a.object == b.object,
                _ => false,
            },
            _ => false,
        })
        .collect();
    let seated: Vec<bool> = motions
        .iter()
        .map(|m| riding(motions, &m.node, m.start).is_some_and(|on| !std::ptr::eq(on, m)))
        .collect();
    for ((m, inside), seated) in motions.iter_mut().zip(inside).zip(seated) {
        if let Kind::Act(a) = &mut m.kind {
            // Taken or left from where it sits, with the upper body only.
            let own = match ACTIONS[a.action].names[1] {
                "hold" => Some("tut-koltuk"),
                "put-down" => Some("birak-koltuk"),
                _ => None,
            };
            if let Some(own) = own.filter(|_| seated && !a.held && !a.beasts_only) {
                a.action = find(own).expect("in the table");
            }
            let animal = a.object.as_ref().is_some_and(|o| is_four(figures, o)) || inside;
            if animal && !a.beasts_only && ACTIONS[a.action].names[0] == "in" {
                a.action = find("attan-in").expect("in the table");
                a.verb = "attan-in".into();
            }
        }
    }
    // Out of the window on its own side: the left one from the left seats.
    let sides: Vec<Option<f64>> = motions
        .iter()
        .map(
            |m| match (&m.kind, riding(motions, &m.node, m.start).map(|o| &o.kind)) {
                (Kind::Act(a), Some(Kind::Act(on))) if a.window.is_some() => {
                    let car = on.object.as_ref().is_some_and(|o| !is_four(figures, o));
                    car.then_some(if matches!(on.seat, Some(1 | 3)) {
                        -80.0
                    } else {
                        80.0
                    })
                }
                _ => None,
            },
        )
        .collect();
    for (m, side) in motions.iter_mut().zip(sides) {
        if let Kind::Act(a) = &mut m.kind {
            if a.window.is_some() {
                a.window = Some(side.ok_or_else(|| {
                    format!(
                        "line {}: camdan/out-window is for one sitting in a car: bin araba, içinde",
                        m.line
                    )
                })?);
            }
        }
    }
    for m in motions.iter() {
        let Some(on) = riding(motions, &m.node, m.start) else {
            continue;
        };
        let what = match &m.kind {
            _ if std::ptr::eq(on, m) => continue,
            Kind::Walk(_) => "yürü/koş",
            Kind::Act(a) if a.held || ACTIONS[a.action].from_a_saddle() => continue,
            Kind::Act(a) if ACTIONS[a.action].rides() => continue,
            Kind::Act(a) => ACTIONS[a.action].names[0],
            _ => continue,
        };
        let Kind::Act(on) = &on.kind else { continue };
        let on = called(figures, on.object.as_deref().unwrap_or("at"));
        return Err(format!(
            "line {}: '{}' sits on '{on}' and cannot {what} there; write what '{on}' does, or have it get off first: in {on}",
            m.line,
            called(figures, &m.node)
        ));
    }
    Ok(())
}

/// What can be done about a blow.
const ANSWERS: [&str; 6] = ["sarsil", "sendele", "ol", "savun", "siyril", "comel"];

/// What it makes the other one do when the line does not say.
fn usual_answer(verb: &str) -> &'static str {
    match verb {
        "ittir" => "sendele",
        "yere-ser" => "ol",
        "iceri-cek" => "bin",
        _ => "sarsil",
    }
}

/// The place at the back of a sled or cart where its driver stands (`koltuk=ayakta`).
pub const STANDS: usize = 4;

/// How fast someone is dragged along the ground, in metres a second.
const DRAGS: f64 = 0.55;

/// How fast someone is towed through the water (`kurtar eda 3`), in metres a second.
const SWIMS: f64 = 0.45;

/// `sürükle eda 3`: bends down to it, drags it, lets go; and what the other one does meanwhile.
fn drag_along(motions: &mut Vec<Motion>, figures: &[Figure]) -> Result<(), String> {
    use crate::act::{find, ACTIONS};
    for i in 0..motions.len() {
        let m = motions[i].clone();
        let Kind::Act(a) = &m.kind else { continue };
        let Some(other) = a.object.clone().filter(|_| !a.beasts_only) else {
            continue;
        };
        let names = (called(figures, &m.node), called(figures, &other));
        let names = Some((names.0.to_string(), names.1.to_string(), 0.0));
        // Turned to the animal it looks after (the halter is held walking beside it instead).
        if ACTIONS[a.action].names[1] == "sar-baska"
            || ["timar", "yemle"].contains(&ACTIONS[a.action].names[0])
        {
            if let Kind::Act(a) = &mut motions[i].kind {
                a.names = names;
            }
            continue;
        }
        let water = ACTIONS[a.action].names[1] == "rescue";
        if m.line >= BELT || ACTIONS[a.action].names[1] != "drag" && !water {
            continue;
        }
        let at = |e: String| Err(format!("line {}: {e}", m.line));
        if other == m.node {
            return at("it takes two figures".into());
        }
        if a.repeats(&m) {
            return at(format!("{} cannot repeat", a.verb));
        }
        let before = motions
            .iter()
            .filter(|o| o.node == other && o.start < m.start)
            .filter(|o| matches!(o.kind, Kind::Act(_) | Kind::Walk(_)))
            .max_by(|a, b| a.start.total_cmp(&b.start));
        let lay = before.is_some();
        // It struggles until it is taken hold of.
        let cut = before
            .filter(|o| water && o.end.is_none_or(|e| e > m.start))
            .map(|o| o.line);

        let mut fell = (false, None);
        if let Some(o) = before {
            let names = match &o.kind {
                Kind::Act(o) if !o.beasts_only => {
                    fell = (o.left, o.dir);
                    ACTIONS[o.action].names
                }
                _ => &["", ""],
            };
            let front = ["ol-karin", "ol-arka", "ol-yatan", "ol-oturan"].contains(&names[1]);
            if water {
                if names[0] != "bogul" {
                    return at(format!(
                        "'{}' has to be drowning to be rescued (boğul)",
                        called(figures, &other)
                    ));
                }
            } else if names[0] != "ol" || front {
                return at(format!(
                    "'{}' has to lie on its back to be dragged (öl)",
                    called(figures, &other)
                ));
            }
        }
        if let Some(line) = cut {
            for o in motions
                .iter_mut()
                .filter(|o| o.node == other && o.line == line)
            {
                o.end = Some(m.start);
            }
        }
        let far = a.distance.unwrap_or(2.0);
        let seconds = [1.1, far / if water { SWIMS } else { DRAGS }, 1.0];
        let whole: f64 = seconds.iter().sum();
        let pace = m.end.map_or(1.0, |e| (e - m.start) / whole);
        let mut from = m.start;
        for (n, long) in seconds.into_iter().enumerate() {
            let to = from + pace * long;
            let (mine, its) = if water {
                (
                    ["kurtar-tut", "kurtar", "kurtar-birak"][n],
                    ["kurtaril-tut", "kurtaril", "kurtaril-birak"][n],
                )
            } else {
                (
                    ["surukle-tut", "surukle", "surukle-birak"][n],
                    ["suruklen-tut", "suruklen", "ol-birak"][n],
                )
            };
            for (who, what) in [(&m.node, mine), (&other, its)] {
                let first = who == &m.node;
                let mut b = a.clone();
                b.action = find(what).expect("in the table");
                b.verb = ACTIONS[b.action].names[0].into();
                b.distance = (n == 1).then_some(far);
                b.names.clone_from(&names);
                if n > 0 || !first {
                    b.object = None;
                }
                if !first {
                    (b.limbs, b.left, b.dir) = (Limbs::default(), fell.0, fell.1);
                }
                let one = Motion {
                    line: m.line + n * BELT + if first { 0 } else { PARTNER },
                    node: who.clone(),
                    kind: Kind::Act(b),
                    start: from,
                    end: Some(to),
                    chain: n > 0 || if first { m.chain } else { lay },
                    ..m.clone()
                };
                if n == 0 && first {
                    motions[i] = one;
                } else {
                    motions.push(one);
                }
            }
            from = to;
        }
    }
    Ok(())
}

/// Moves two figures do together: the other one gets its own part of it.
fn bring_partners(
    motions: &mut Vec<Motion>,
    whole: Option<f64>,
    figures: &[Figure],
) -> Result<(), String> {
    answer_blows(motions, whole, figures)?;
    drag_along(motions, figures)?;
    let mut more = Vec::new();
    for m in motions.iter() {
        let Kind::Act(a) = &m.kind else { continue };
        let name = crate::act::ACTIONS[a.action].names[0];
        // Catching and taking out of a hand come of the other one's fırlat and ver.
        let own = crate::act::ACTIONS[a.action].names[1];
        if ["yakala", "tut-elden", "trap"].contains(&own) && !a.beasts_only && m.line < PARTNER {
            let own = if own == "trap" { "durdur" } else { own };
            let n = &m.node;
            return Err(format!(
                "line {}: {own} is not written on its own; the other one writes fırlat THING {n}, ver THING {n} or tekme THING {n}",
                m.line % BELT,
            ));
        }
        let other = match (&a.object, name) {
            (Some(o), "el-sik" | "cak" | "kaldir") if !a.beasts_only && m.line < PARTNER => o,
            (Some(_), "ver" | "firlat" | "pas") if !a.beasts_only && m.line < PARTNER => {
                match &a.at {
                    Some(o) => o,
                    None => continue,
                }
            }
            _ => continue,
        };
        if motions.iter().any(|o| o.line == m.line + PARTNER) {
            continue;
        }
        // What it did last, to go on from.
        let before = motions
            .iter()
            .filter(|o| o.node == *other && o.start < m.start)
            .filter(|o| matches!(o.kind, Kind::Act(_) | Kind::Walk(_)))
            .max_by(|a, b| a.start.total_cmp(&b.start));
        let mut b = a.clone();
        (b.object, b.limbs, b.dir) = (None, Limbs::default(), None);
        if name == "ver" {
            // It takes the thing out of the other's hand, the way that one had taken it.
            let took = motions
                .iter()
                .filter(|o| o.node == m.node && o.start < m.start)
                .filter_map(|o| match &o.kind {
                    Kind::Act(t) if t.verb == "tut" && t.object == a.object => Some((o.start, t)),
                    _ => None,
                })
                .max_by(|x, y| x.0.total_cmp(&y.0))
                .map(|(_, t)| t);
            b.object = a.object.clone();
            b.at = Some(m.node.clone());
            b.action = crate::act::find("tut-elden").expect("in the table");
            b.verb = "tut".into();
            if let Some(t) = took {
                (b.upright, b.hangs, b.both, b.grip) = (t.upright, t.hangs, t.both, t.grip);
            }
        }
        if let Some(Kind::Act(o)) = before.map(|o| &o.kind) {
            b.dir = o.dir;
        }
        if name == "kaldir" {
            // From where it lies, or from where it sits.
            let sat = match before.map(|o| &o.kind) {
                Some(Kind::Act(o)) if crate::act::ACTIONS[o.action].sits => Some(o.height),
                _ => None,
            };
            let up = if sat.is_some() { "kalk" } else { "dogrul" };
            b.height = sat.flatten();
            b.action = crate::act::find(up).expect("in the table");
            b.verb = up.into();
        }
        if name == "pas" {
            // It stops it under its foot as it comes.
            b.object = None;
            b.at = Some(m.node.clone());
            b.action = crate::act::find("durdur").expect("in the table");
            b.verb = "durdur".into();
        }
        if name == "firlat" {
            // It catches it where it comes to: in both hands if it is big, else in one.
            b.object = a.object.clone();
            b.at = Some(m.node.clone());
            b.action = crate::act::find("yakala").expect("in the table");
            (b.verb, b.both, b.toss, b.belt, b.left) = ("tut".into(), None, None, false, false);
        }
        let natural = crate::act::ACTIONS[a.action].lasts(1);
        // Long enough to see it come and to have it.
        let flies = if name == "firlat" { 1.2 } else { 0.0 };
        let done = m.end.unwrap_or(m.start + natural);
        // Stopping the ball begins as it leaves the foot.
        let start = if name == "pas" { done - 0.2 } else { m.start };
        more.push(Motion {
            line: m.line + PARTNER,
            node: other.clone(),
            kind: Kind::Act(b),
            start,
            end: Some(if name == "pas" {
                start + 1.2
            } else {
                done + flies
            }),
            chain: before.is_some(),
            ..m.clone()
        });
    }
    // What a blow made the other one do is cut short by it.
    for m in &more {
        let late = |o: &&mut Motion| {
            o.line >= PARTNER && o.node == m.node && o.start < m.start && o.end > Some(m.start)
        };
        for o in motions.iter_mut().filter(late) {
            o.end = Some(m.start);
        }
    }
    motions.extend(more);
    Ok(())
}

/// The one who is struck (`vur eda`) flinches, falls or blocks, just when the blow lands.
fn answer_blows(
    motions: &mut Vec<Motion>,
    whole: Option<f64>,
    figures: &[Figure],
) -> Result<(), String> {
    use crate::act::{find, ACTIONS};
    let blow = |m: &Motion| match &m.kind {
        Kind::Act(a) if a.target().is_some() && !a.beasts_only => ACTIONS[a.action].hits,
        _ => None,
    };
    let mut all: Vec<usize> = (0..motions.len())
        .filter(|&i| blow(&motions[i]).is_some())
        .collect();
    all.sort_by(|&a, &b| motions[a].start.total_cmp(&motions[b].start));
    for i in all {
        let m = motions[i].clone();
        let (Kind::Act(a), Some(hit)) = (&m.kind, blow(&m)) else {
            continue;
        };
        if a.names.is_some() {
            continue; // seen to already
        }
        let at = |e: String| format!("line {}: {e}", m.line);
        let other = a.target().cloned().expect("checked");
        if other == m.node {
            return Err(at("it takes two figures".into()));
        }
        if a.repeats(&m) {
            return Err(at(format!(
                "{} cannot repeat when it is for someone; write a line for each",
                a.verb
            )));
        }
        let end = m.end.or(whole);
        // A beast's bite has its own time.
        let (seconds, hit) = match crate::beast::find(&a.verb) {
            Some(k) if is_four(figures, &m.node) => (crate::beast::ACTIONS[k].seconds, 0.52),
            _ => (ACTIONS[a.action].seconds, hit),
        };
        let end = end.unwrap_or(m.start + seconds);
        let mut lands = m.start + (end - m.start) * hit;
        if a.at.is_some() {
            lands += crate::act::ARROW;
        }
        // Sitting in a seat goes on till the figure does something else.
        if m.end.is_some() || ACTIONS[a.action].names[0] != "binili" {
            motions[i].end = Some(end);
        }
        if let Kind::Act(a) = &mut motions[i].kind {
            let name = |n: &str| called(figures, n).to_string();
            a.names = Some((name(&m.node), name(&other), lands));
            // How hard it strikes is for the other one to show.
            a.much = 1.0;
        }
        let usual = match a.out {
            true => "ol",
            false => usual_answer(ACTIONS[a.action].names[0]),
        };
        let Some(mut does) = a.answer.unwrap_or(find(usual)) else {
            continue;
        };
        if a.out && riding(motions, &other, m.start - 1e-6).is_none() {
            return Err(at(format!(
                "'{}' sits in no car to be shoved out of",
                called(figures, &other)
            )));
        }
        if riding(motions, &other, m.start).is_some() {
            // As much of it as can be done sitting there.
            does = match ACTIONS[does].names[0] {
                "sendele" => find("sarsil").expect("in the table"),
                "comel" => find("siyril").expect("in the table"),
                _ => does,
            };
        }
        // Whoever sees it coming is ready by then.
        let early = match ACTIONS[does].names[0] {
            "savun" => 0.26,
            "siyril" | "comel" => 0.3,
            _ => 0.0,
        };
        let mut start = (lands - early).max(0.0);
        // What it did last, to go on from.
        let before = (0..motions.len())
            .filter(|&k| motions[k].node == other && motions[k].start < lands)
            .filter(|&k| matches!(motions[k].kind, Kind::Act(_) | Kind::Walk(_)))
            .filter(|&k| !matches!(&motions[k].kind, Kind::Act(a) if a.held))
            .max_by(|&a, &b| motions[a].start.total_cmp(&motions[b].start));
        let mut dir = None;
        if let Some(k) = before {
            if let Kind::Act(o) = &motions[k].kind {
                if ACTIONS[o.action].stays()
                    && !ACTIONS[o.action].rides()
                    && !ACTIONS[o.action].ends_low()
                {
                    return Err(at(format!(
                        "'{other}' is not on its feet any more; have it stand up first (doğrul, kalk, or kaldır {other})",
                        other = called(figures, &other)
                    )));
                }
                dir = o.dir;
            }
            // Cuts short what it was doing.
            if motions[k].line >= PARTNER && motions[k].end.is_some_and(|e| e > start) {
                start = start.max((motions[k].start + 0.1).min(lands));
                motions[k].end = Some(start);
            }
        }
        let mut b = a.clone();
        (b.object, b.limbs, b.dir, b.answer) = (None, Limbs::default(), dir, None);
        if ACTIONS[a.action].names[0] == "iceri-cek" {
            // Into the car the one pulling sits in.
            let car = riding(motions, &m.node, m.start).and_then(|o| match &o.kind {
                Kind::Act(c) => c.object.clone(),
                _ => None,
            });
            b.object = Some(car.ok_or_else(|| {
                at("içeri-çek/pull-in is done from a car seat: bin araba, içinde".into())
            })?);
        } else {
            b.seat = None;
        }
        (b.at, b.toss) = (None, None);
        (b.left, b.action, b.verb) = (false, does, ACTIONS[does].names[0].into());
        b.struck().map_err(at)?;
        let natural = match ACTIONS[does].names[0] {
            "comel" => 0.9,
            // Two steps of it.
            "sendele" => 1.0,
            _ => ACTIONS[b.action].seconds,
        };
        motions.push(Motion {
            line: m.line + PARTNER,
            node: other,
            kind: Kind::Act(b),
            start,
            end: Some(start + natural),
            chain: before.is_some(),
            ..m.clone()
        });
    }
    Ok(())
}

/// Struck behind cover, lying or seated, it goes down from there, the way there is room to.
fn struck_down_low(motions: &mut [Motion]) {
    use crate::act::{find, ACTIONS};
    for i in 0..motions.len() {
        let m = &motions[i];
        let Kind::Act(a) = &m.kind else { continue };
        let action = &ACTIONS[a.action];
        if a.beasts_only || !["ol", "sarsil"].contains(&action.names[0]) {
            continue;
        }
        let acts = motions
            .iter()
            .filter(|o| o.node == m.node && o.start < m.start);
        let before = acts
            .filter(|o| match &o.kind {
                Kind::Act(b) => !b.beasts_only && !b.held && !ACTIONS[b.action].upper_body(),
                Kind::Walk(_) => true,
                _ => false,
            })
            .max_by(|a, b| a.start.total_cmp(&b.start));
        let Some(Kind::Act(was)) = before.map(|o| &o.kind) else {
            continue;
        };
        let (low, height) = (&ACTIONS[was.action], was.height);
        if !low.ends_low() {
            continue;
        }
        let (side, back) = (
            matches!(a.blow.0, Some(From::Left | From::Right)),
            a.blow.0 == Some(From::Back),
        );
        let name = match (action.names[0], low.names[0]) {
            // Its legs stay where they are.
            ("sarsil", _) if action.upper_body() => continue,
            ("sarsil", _) if back => "sarsil-arka",
            ("sarsil", _) => "sarsil",
            (_, "yat" | "yatik" | "surun") => "ol-yatan",
            (_, "otur" | "oturmus") if height != Some(0.0) && side => "ol-oturan-yan",
            (_, "otur" | "oturmus") if height != Some(0.0) => "ol-oturan",
            // Cross-legged it can only go back, or over to a side.
            (_, "otur" | "oturmus")
                if ["ol-arka", "ol-diz", "ol-karin", "ol-savrul"].contains(&action.names[1]) =>
            {
                "ol-yan"
            }
            // Not into what it hides behind.
            _ if low.hides() && ["ol-arka", "ol-diz"].contains(&action.names[1]) => "ol-karin",
            _ => continue,
        };
        if let Kind::Act(a) = &mut motions[i].kind {
            a.action = find(name).expect("in the table");
            if name.starts_with("ol-oturan") {
                a.height = height;
            }
        }
    }
}

/// `kalk` right after `öl` gets up from where that left the figure, not from a seat; and who gets
/// up does so from the way it fell.
fn up_from_the_ground(motions: &mut [Motion]) -> Result<(), String> {
    use crate::act::{find, ACTIONS};
    let named = |m: &Motion, name: &str| matches!(&m.kind, Kind::Act(a) if !a.beasts_only && ACTIONS[a.action].names[0] == name);
    for i in 0..motions.len() {
        let m = &motions[i];
        let rises = named(m, "dogrul") && !matches!(&m.kind, Kind::Act(a) if a.blow.0.is_some());
        let stands = named(m, "kalk") && !matches!(&m.kind, Kind::Act(a) if a.height.is_some());
        if !rises && !stands {
            continue;
        }
        // The last thing the same figure did.
        let before = motions
            .iter()
            .filter(|o| o.node == m.node && o.start < m.start)
            .filter(|o| matches!(o.kind, Kind::Act(_) | Kind::Walk(_)));
        // What its arms did meanwhile does not count when it lies low or hides.
        let arms = |o: &&Motion| matches!(&o.kind, Kind::Act(a) if !a.beasts_only && ACTIONS[a.action].upper_body());
        let last = |a: &&Motion, b: &&Motion| a.start.total_cmp(&b.start);
        let base = before.clone().filter(|o| !arms(o)).max_by(last);
        let before = match base.map(|o| &o.kind) {
            Some(Kind::Act(a)) if !a.beasts_only && ACTIONS[a.action].stays_low() => base,
            _ => before.max_by(last),
        };
        let Some(Kind::Act(fell)) = before.map(|o| &o.kind) else {
            continue;
        };
        if fell.beasts_only {
            continue;
        }
        // Up from behind cover, or from lying low.
        let was = &ACTIONS[fell.action];
        let low = !was.hides();
        if was.stays_low() {
            let (behind, up) = (
                fell.object.clone(),
                if low { "dogrul-yat" } else { "siperden-cik" },
            );
            if let Kind::Act(a) = &mut motions[i].kind {
                a.action = find(up).expect("in the table");
                a.verb = ACTIONS[a.action].names[0].into();
                a.object = behind;
            }
            continue;
        }
        if was.names[0] != "ol" {
            continue;
        }
        let how = ACTIONS[fell.action].names.get(1).copied();
        let up = match how {
            Some("ol-arka" | "ol-yatan") => "dogrul-yuz",
            Some("ol-oturan" | "ol-oturan-yan") => "kalk",
            Some("ol-diz") => "dogrul-diz",
            Some("ol-yan") => "dogrul-yan",
            Some("ol-karin") => "dogrul-karin",
            Some("ol-kafa") => "dogrul-kafa",
            Some("ol-savrul") => {
                return Err(format!(
                "line {}: savrularak/blown ends a good way off; write doğrul in a klip of its own",
                m.line
            ))
            }
            _ => "dogrul",
        };
        let (left, height) = (fell.left, fell.height);
        if let Kind::Act(a) = &mut motions[i].kind {
            a.action = find(up).expect("in the table");
            a.verb = ACTIONS[a.action].names[0].into();
            if up == "kalk" {
                a.height = height;
            }
            if up != "dogrul" {
                a.left = left;
            }
        }
    }
    Ok(())
}

/// `konuş "...", elleriyle`: hands that go along for as long as it talks.
fn talk_with_hands(motions: &mut Vec<Motion>, whole: Option<f64>) {
    use crate::face::{speech, FaceDoing};
    let mut more = Vec::new();
    for m in motions.iter_mut() {
        let Kind::Face(f) = &mut m.kind else { continue };
        if !std::mem::take(&mut f.hands) {
            continue;
        }
        let said = match &f.doing {
            FaceDoing::Talk(s) if !s.is_empty() => speech(s).last().map(|k| m.start + k.0),
            _ => None,
        };
        let Ok(mut act) = parse_motion(m.line, &m.node, "anlat", None) else {
            continue;
        };
        (act.start, act.end) = (m.start, m.end.or(said).or(whole));
        if let (Kind::Act(a), Some(end)) = (&mut act.kind, act.end) {
            let action = &crate::act::ACTIONS[a.action];
            let (from, to) = action.again.unwrap_or((0.0, 1.0));
            let more = ((end - m.start) / action.seconds - 1.0) / (to - from);
            a.times = (more.round().max(0.0) as u32 + 1).min(1000);
            a.dir = f.dir;
        }
        more.push(act);
    }
    motions.extend(more);
}

/// The second and third part of a move written as one line have its number and this.
pub(crate) const BELT: usize = 1 << 26;

/// `fırlat bomba (6,0,0), kemerden` and `bıçakla bicak eda`: the hand gets it from the belt first,
/// and puts a knife back after. The hand is the one that has no weapon in it.
fn from_the_belt(motions: &mut Vec<Motion>) -> Result<(), String> {
    use crate::act::find;
    let verb = |m: &Motion| match &m.kind {
        Kind::Act(a) if !a.beasts_only => crate::act::ACTIONS[a.action].names[0],
        _ => "",
    };
    for i in 0..motions.len() {
        let name = verb(&motions[i]);
        let m = motions[i].clone();
        let Kind::Act(a) = &m.kind else { continue };
        if name != "bicakla" && !(a.belt && m.line < BELT) {
            continue;
        }
        let free =
            crate::face::free_hand(motions, &m, a).map_err(|e| format!("line {}: {e}", m.line))?;
        let left = a.left || free == Some(0);
        if a.left && free == Some(1) {
            return Err(format!("line {}: its left hand has the weapon", m.line));
        }
        if a.repeats(&m) {
            return Err(format!("line {}: {} cannot repeat", m.line, a.verb));
        }
        // How long each part of it takes of the whole.
        let parts: &[(&str, f64)] = match name {
            "firlat" => &[("tut-kemer", 0.65), ("firlat", 0.9)],
            "bicakla" => &[("tut-kemer", 0.65), ("sapla", 0.75), ("birak-kemer", 0.6)],
            _ => {
                if let Kind::Act(a) = &mut motions[i].kind {
                    a.left = left;
                }
                continue;
            }
        };
        let whole: f64 = parts.iter().map(|p| p.1).sum();
        let k = m.end.map_or(1.0, |e| (e - m.start) / whole);
        let mut at = m.start;
        for (n, &(part, seconds)) in parts.iter().enumerate() {
            let mut one = m.clone();
            let mut b = a.clone();
            b.action = find(part).expect("in the table");
            b.verb = crate::act::ACTIONS[b.action].names[0].into();
            (b.left, b.both) = (left, Some(false));
            b.belt = part != "firlat" && part != "sapla";
            if part != "firlat" {
                b.toss = None;
            }
            if part == "sapla" {
                (b.object, b.both) = (b.at.take(), None);
            } else {
                (b.answer, b.blow) = (None, (None, None));
                if part != "firlat" {
                    b.at = None;
                }
            }
            one.kind = Kind::Act(b);
            one.line = m.line + n * BELT;
            (one.start, one.end) = (at, Some(at + k * seconds));
            at += k * seconds;
            if n == 0 {
                motions[i] = one;
            } else {
                motions.push(one);
            }
        }
    }
    Ok(())
}

/// Walks and moves of a figure learn its parts, and what kind of figure it is.
pub(crate) fn join_figures(sc: &mut Script) -> Result<(), String> {
    let figures = std::mem::take(&mut sc.figures);
    // What they do together is seen to once it is known who has how many legs.
    if !figures.iter().any(|f| f.2.auto) {
        let clips = sc
            .clips
            .iter_mut()
            .map(|(_, c)| (&mut c.motions, c.duration));
        for (motions, whole) in clips.chain([(&mut sc.motions, sc.duration)]) {
            talk_with_hands(motions, whole);
            from_the_belt(motions)?;
            mind_the_saddle(motions, &figures)?;
            bring_partners(motions, whole, &figures)?;
            struck_down_low(motions);
            up_from_the_ground(motions)?;
        }
    }
    let clips = sc.clips.iter_mut().flat_map(|(_, c)| &mut c.motions);
    for m in sc.motions.iter_mut().chain(clips) {
        let figure = figures.iter().find(|(_, b, _)| *b == m.node);
        if figure.is_some_and(|f| f.2.auto) {
            continue; // its bones are found once the scene is read
        }
        if let Some((_, _, parts)) = figure.filter(|f| f.2.four) {
            if let Some(kind) =
                as_beast(&m.kind, parts).map_err(|e| format!("line {}: {e}", m.line))?
            {
                m.kind = kind;
            }
        } else if matches!(&m.kind, Kind::Act(a) if a.beasts_only)
            || matches!(&m.kind, Kind::Walk(w) if w.trot)
        {
            return Err(format!(
                "line {}: that is a move of four-legged figures; name the parts first: figür {}: ön-bacaklar=sol sag, arka-bacaklar=sol sag",
                m.line, m.node
            ));
        }
        // A move has its own length; waiting lasts as long as the clip.
        let natural = match &m.kind {
            Kind::Act(a) => {
                let action = &crate::act::ACTIONS[a.action];
                // A door that comes this way takes a step back as well.
                let more = if a.pull.is_some() { 1.5 } else { 1.0 };
                Some((action.loops, more * action.lasts(a.times)))
            }
            Kind::Beast(b) => match &b.doing {
                BeastDoing::Act(a) => {
                    Some(&crate::beast::ACTIONS[a.action]).map(|a| (a.loops, a.seconds))
                }
                BeastDoing::Go(..) => None,
            },
            Kind::Face(f) => match &f.doing {
                crate::face::FaceDoing::Talk(s) if !s.is_empty() => {
                    Some((false, crate::face::speech(s).last().map_or(0.0, |k| k.0)))
                }
                crate::face::FaceDoing::Stance(s) => s.seconds().map(|s| (false, s)),
                _ => None,
            },
            _ => None,
        };
        // Sitting in a seat goes on till the figure does something else.
        let sits =
            matches!(&m.kind, Kind::Act(a) if crate::act::ACTIONS[a.action].names[0] == "binili");
        if let (None, Some((false, seconds)), false) = (m.end, natural, sits) {
            m.end = Some(m.start + seconds);
        }
        let Some((_, _, parts)) = figure else {
            continue;
        };
        match &mut m.kind {
            Kind::Act(a) => {
                a.limbs.fill(parts);
                a.dir = a.dir.or(parts.front);
            }
            Kind::Beast(b) => b.dir = b.dir.or(parts.front),
            Kind::Face(f) => {
                f.limbs.fill(parts);
                f.dir = f.dir.or(parts.front);
                f.limbs.called.clone_from(&parts.called);
                // Another figure is looked in the eye.
                if let crate::face::FaceDoing::Watch(crate::face::Watch::Thing(n)) = &mut f.doing {
                    let other = figures.iter().find(|o| o.1 == *n);
                    if let Some(head) = other.and_then(|o| o.2.head.as_ref()) {
                        n.clone_from(head);
                    }
                }
            }
            Kind::Walk(w) => {
                let mut l = w.limbs();
                l.fill(parts);
                (w.legs, w.knees, w.arms, w.elbows) = (l.legs, l.knees, l.arms, l.elbows);
                w.dir = w.dir.or(parts.front);
            }
            _ => {}
        }
    }
    sc.figures = figures;
    Ok(())
}
