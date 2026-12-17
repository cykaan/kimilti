// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Reads the skeleton and the clips of an `.fbx` file (what Mixamo gives), to play them on another
//! model: it comes out as a `.glb` with nodes and animations and nothing to see. The format has no
//! public description; this follows what is known of it (versions 7.1 and later, binary and text).

use crate::glb::{Glb, MAX_BYTES};
use crate::math::*;
use serde_json::{json, Value};
use std::collections::HashMap;

/// FBX counts time in these.
const SECOND: f64 = 46_186_158_000.0;
/// Keys farther apart than this are filled in between: turns here are not mixed as glTF mixes them.
const STEP: f64 = 1.0 / 30.0;
/// Deeper than any real file goes.
const DEPTH: usize = 64;

const OLD: &str = "this .fbx was saved by a very old program; save it again as FBX 2013 or later";
const BROKEN: &str = "this .fbx is broken or cut short";

#[derive(Debug, Clone, PartialEq)]
enum Prop {
    Int(i64),
    Num(f64),
    Text(String),
    List(Vec<f64>),
    /// Times and names of things, which do not fit in the others.
    Long(Vec<i64>),
}

#[derive(Debug, Default)]
struct Node {
    name: String,
    props: Vec<Prop>,
    kids: Vec<Node>,
}

impl Prop {
    fn int(&self) -> Option<i64> {
        match self {
            Prop::Int(v) => Some(*v),
            Prop::Num(v) => Some(*v as i64),
            _ => None,
        }
    }

    fn num(&self) -> Option<f64> {
        match self {
            Prop::Int(v) => Some(*v as f64),
            Prop::Num(v) => Some(*v),
            _ => None,
        }
    }

    fn text(&self) -> &str {
        match self {
            Prop::Text(s) => s,
            _ => "",
        }
    }
}

impl Node {
    fn kid(&self, name: &str) -> Option<&Node> {
        self.kids.iter().find(|k| k.name == name)
    }

    fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> {
        self.kids.iter().filter(move |k| k.name == name)
    }

    fn text(&self, i: usize) -> &str {
        self.props.get(i).map_or("", Prop::text)
    }

    fn int(&self, i: usize) -> Option<i64> {
        self.props.get(i)?.int()
    }

    /// The numbers of a child that is a list.
    fn list(&self, name: &str) -> Vec<f64> {
        let Some(k) = self.kid(name) else {
            return Vec::new();
        };
        match k.props.first() {
            Some(Prop::List(v)) => v.clone(),
            Some(Prop::Long(v)) => v.iter().map(|v| *v as f64).collect(),
            _ => {
                // As text its numbers are in a child of its own.
                let from = k.kid("a").unwrap_or(k);
                from.props.iter().filter_map(Prop::num).collect()
            }
        }
    }

    /// One of its `Properties70`: the values after the name and three words about it.
    fn property(&self, name: &str) -> Option<&[Prop]> {
        let p = self.kid("Properties70")?;
        let p = p.all("P").find(|p| p.text(0) == name)?;
        p.props.get(4..)
    }

    fn number(&self, name: &str) -> Option<f64> {
        self.property(name)?.first()?.num()
    }

    fn vector(&self, name: &str) -> Option<V3> {
        let p = self.property(name)?;
        Some([p.first()?.num()?, p.get(1)?.num()?, p.get(2)?.num()?])
    }

    /// `name` of an object, without the kind of thing it is.
    fn called(&self) -> &str {
        let s = self.text(1);
        let s = s.split('\0').next().unwrap_or(s);
        // As text: `Model::mixamorig:Hips`.
        s.split_once("::").map_or(s, |x| x.1)
    }
}

// ---- The two ways it is written.

struct Bytes<'a> {
    all: &'a [u8],
    at: usize,
    /// Offsets of eight bytes, from version 7.5 on.
    wide: bool,
    /// How much may still be unpacked.
    left: usize,
}

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let got = self.all.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(got)
    }

    fn fixed<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    fn word(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.fixed()?) as usize)
    }

    fn offset(&mut self) -> Option<usize> {
        match self.wide {
            true => usize::try_from(u64::from_le_bytes(self.fixed()?)).ok(),
            false => self.word(),
        }
    }

    /// The next node; an empty name ends a list of them.
    fn node(&mut self, depth: usize) -> Option<Node> {
        let end = self.offset()?;
        let count = self.offset()?;
        self.offset()?;
        let n = self.take(1)?[0] as usize;
        let name = String::from_utf8_lossy(self.take(n)?).into_owned();
        if end == 0 {
            return Some(Node::default());
        }
        if end > self.all.len() || end < self.at || depth > DEPTH {
            return None;
        }
        let mut node = Node {
            name,
            ..Node::default()
        };
        for _ in 0..count {
            let p = self.prop()?;
            node.props.push(p);
        }
        while self.at < end {
            let kid = self.node(depth + 1)?;
            if kid.name.is_empty() {
                break;
            }
            node.kids.push(kid);
        }
        if self.at > end {
            return None;
        }
        self.at = end;
        Some(node)
    }

    fn prop(&mut self) -> Option<Prop> {
        let kind = self.take(1)?[0];
        Some(match kind {
            b'C' | b'B' | b'Z' => Prop::Int(self.take(1)?[0] as i64),
            b'Y' => Prop::Int(i16::from_le_bytes(self.fixed()?) as i64),
            b'I' => Prop::Int(i32::from_le_bytes(self.fixed()?) as i64),
            b'L' => Prop::Int(i64::from_le_bytes(self.fixed()?)),
            b'F' => Prop::Num(f32::from_le_bytes(self.fixed()?) as f64),
            b'D' => Prop::Num(f64::from_le_bytes(self.fixed()?)),
            b'S' | b'R' => {
                let n = self.word()?;
                let s = self.take(n)?;
                match kind {
                    b'S' => Prop::Text(String::from_utf8_lossy(s).into_owned()),
                    _ => Prop::Int(0), // pictures and the like: not needed
                }
            }
            b'f' | b'd' | b'i' | b'l' | b'b' | b'c' => self.list(kind)?,
            _ => return None,
        })
    }

    fn list(&mut self, kind: u8) -> Option<Prop> {
        let (count, packed, size) = (self.word()?, self.word()?, self.word()?);
        let each = match kind {
            b'd' | b'l' => 8,
            b'b' | b'c' => 1,
            _ => 4,
        };
        let whole = count.checked_mul(each)?;
        let held;
        let data = if packed == 1 {
            self.left = self.left.checked_sub(whole)?;
            let data = self.take(size)?;
            held = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(data, whole).ok()?;
            &held[..]
        } else {
            self.take(whole)?
        };
        if data.len() != whole {
            return None;
        }
        Some(match kind {
            b'l' => Prop::Long(
                (data.as_chunks().0.iter())
                    .map(|b| i64::from_le_bytes(*b))
                    .collect(),
            ),
            b'd' => Prop::List(
                (data.as_chunks().0.iter())
                    .map(|b| f64::from_le_bytes(*b))
                    .collect(),
            ),
            b'f' => Prop::List(
                (data.as_chunks().0.iter())
                    .map(|b| f32::from_le_bytes(*b) as f64)
                    .collect(),
            ),
            b'i' => Prop::List(
                (data.as_chunks().0.iter())
                    .map(|b| i32::from_le_bytes(*b) as f64)
                    .collect(),
            ),
            _ => Prop::List(data.iter().map(|b| *b as f64).collect()),
        })
    }
}

/// `Name: 1, "two", *3 { a: 1,2,3 }` and so on.
struct Words<'a> {
    all: &'a [u8],
    at: usize,
}

impl Words<'_> {
    /// Past spaces and remarks; whether a line ended on the way.
    fn skip(&mut self) -> bool {
        let mut ended = false;
        while let Some(&c) = self.all.get(self.at) {
            match c {
                b';' => {
                    while self.all.get(self.at).is_some_and(|c| *c != b'\n') {
                        self.at += 1;
                    }
                    continue;
                }
                b'\n' => ended = true,
                _ if c.is_ascii_whitespace() => {}
                _ => break,
            }
            self.at += 1;
        }
        ended
    }

    fn peek(&self) -> Option<u8> {
        self.all.get(self.at).copied()
    }

    /// Letters and digits up to the next mark.
    fn word(&mut self) -> &str {
        let from = self.at;
        while let Some(c) = self.peek() {
            if c.is_ascii_whitespace() || matches!(c, b',' | b':' | b'{' | b'}' | b'"' | b';') {
                break;
            }
            self.at += 1;
        }
        std::str::from_utf8(&self.all[from..self.at]).unwrap_or("")
    }

    fn nodes(&mut self, depth: usize) -> Option<Vec<Node>> {
        let mut out = Vec::new();
        loop {
            self.skip();
            match self.peek() {
                None => return (depth == 0).then_some(out),
                Some(b'}') => {
                    self.at += 1;
                    return (depth > 0).then_some(out);
                }
                _ => {}
            }
            let name = self.word().to_string();
            self.skip();
            if name.is_empty() || self.peek() != Some(b':') || depth > DEPTH {
                return None;
            }
            self.at += 1;
            let mut node = Node {
                name,
                ..Node::default()
            };
            // Values go on over a line's end only after a comma.
            let mut more = false;
            loop {
                let ended = self.skip();
                match self.peek() {
                    Some(b',') => {
                        self.at += 1;
                        more = true;
                        continue;
                    }
                    Some(b'{') => {
                        self.at += 1;
                        node.kids = self.nodes(depth + 1)?;
                        break;
                    }
                    None | Some(b'}') => break,
                    _ if ended && !more => break,
                    _ => {}
                }
                more = false;
                let p = self.value()?;
                node.props.push(p);
            }
            out.push(node);
        }
    }

    fn value(&mut self) -> Option<Prop> {
        if self.peek() == Some(b'"') {
            let from = self.at + 1;
            let n = self.all[from..].iter().position(|c| *c == b'"')?;
            self.at = from + n + 1;
            let s = String::from_utf8_lossy(&self.all[from..from + n]);
            return Some(Prop::Text(s.replace("&quot;", "\"")));
        }
        let w = self.word();
        if w.is_empty() {
            return None;
        }
        // How long a list is (`*12`) is seen from the list.
        let w = w.strip_prefix('*').unwrap_or(w);
        Some(match (w.parse::<i64>(), w.parse::<f64>()) {
            (Ok(v), _) => Prop::Int(v),
            (_, Ok(v)) => Prop::Num(if v.is_finite() { v } else { 0.0 }),
            _ => Prop::Text(w.to_string()),
        })
    }
}

const BINARY: &[u8] = b"Kaydara FBX Binary  \0";

/// Whether these bytes are an `.fbx` file.
pub fn is(bytes: &[u8]) -> bool {
    let text = || {
        let start = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).into_owned();
        start.contains("FBXHeaderExtension") || start.trim_start().starts_with("; FBX")
    };
    bytes.starts_with(BINARY) || text()
}

fn parse(bytes: &[u8]) -> Result<Node, String> {
    if bytes.len() > MAX_BYTES {
        return Err(format!("file is larger than {} MiB", MAX_BYTES >> 20));
    }
    let (kids, version) = if bytes.starts_with(BINARY) {
        let version = bytes.get(23..27).ok_or(BROKEN)?;
        let version = u32::from_le_bytes([version[0], version[1], version[2], version[3]]) as i64;
        if version < 7000 {
            return Err(OLD.into());
        }
        let mut b = Bytes {
            all: bytes,
            at: 27,
            wide: version >= 7500,
            left: MAX_BYTES,
        };
        let mut kids = Vec::new();
        loop {
            let n = b.node(0).ok_or(BROKEN)?;
            if n.name.is_empty() {
                break;
            }
            kids.push(n);
        }
        (kids, version)
    } else {
        let mut w = Words { all: bytes, at: 0 };
        let kids = w.nodes(0).ok_or(BROKEN)?;
        let head = kids.iter().find(|k| k.name == "FBXHeaderExtension");
        let version = head.and_then(|h| h.kid("FBXVersion")?.int(0));
        (kids, version.unwrap_or(0))
    };
    if version < 7000 {
        return Err(OLD.into());
    }
    Ok(Node {
        kids,
        ..Node::default()
    })
}

// ---- What it means.

struct Curve {
    times: Vec<f64>,
    values: Vec<f64>,
    ways: Vec<Way>,
}

/// How a curve goes from one key to the next.
#[derive(Clone, Copy)]
enum Way {
    Stay,
    Jump,
    Line,
    /// Slopes there and at the next key, and how far their handles reach.
    Bend(f64, f64, f64, f64),
}

impl Curve {
    fn read(node: &Node) -> Option<Curve> {
        let times: Vec<f64> = node.list("KeyTime").iter().map(|t| t / SECOND).collect();
        let values = node.list("KeyValueFloat");
        if times.is_empty() || times.len() != values.len() {
            return None;
        }
        let flags = node.list("KeyAttrFlags");
        let data = node.list("KeyAttrDataFloat");
        // Whole numbers where the text has the bits of a number, not the number.
        let bits = matches!(
            node.kid("KeyAttrDataFloat")
                .and_then(|k| k.kid("a")?.props.first()),
            Some(Prop::Int(_))
        );
        let part = |i: usize| -> f32 {
            let v = data.get(i).copied().unwrap_or(0.0);
            if bits {
                f32::from_bits(v as i64 as u32)
            } else {
                v as f32
            }
        };
        // What each key says of itself: runs of them share it.
        let n = times.len();
        let mut own: Vec<(i64, [f32; 3])> = Vec::with_capacity(n);
        for (k, count) in node.list("KeyAttrRefCount").iter().enumerate() {
            let f = flags.get(k).copied().unwrap_or(4.0) as i64;
            let one = (f, [0, 1, 2].map(|c| part(4 * k + c)));
            own.extend(std::iter::repeat_n(
                one,
                (*count as usize).min(n - own.len()),
            ));
        }
        own.resize(n, (4, [0.0; 3]));
        // How steep the curve is at a key, coming or going.
        let steep = |k: usize, going: bool| -> f64 {
            let f = own[k].0;
            if f & 8 == 0 {
                let a = if going { k } else { k - 1 };
                return (values[a + 1] - values[a]) / (times[a + 1] - times[a]).max(1e-9);
            }
            if f & 0x400 != 0 {
                return f64::from(if going { own[k].1[0] } else { own[k - 1].1[1] });
            }
            let (a, b) = (k.saturating_sub(1), (k + 1).min(n - 1));
            let rise =
                |a: usize, b: usize| (values[b] - values[a]) / (times[b] - times[a]).max(1e-9);
            let flat = |x: usize| (values[x] - values[k]).abs() <= 1e-3;
            if f & 0x1000 != 0 && (a < k && flat(a) || b > k && flat(b)) {
                return 0.0;
            }
            if a == k || b == k {
                return if f & 0x4000 != 0 { 0.0 } else { rise(a, b) };
            }
            let mut s = rise(a, b);
            if f & 0x2000 == 0 {
                let part = (times[k] - times[a]) / (times[b] - times[a]).max(1e-9);
                s = 0.5 * s + 0.5 * (rise(a, k) * (1.0 - part) + rise(k, b) * part);
            }
            if f & 0x4000 != 0 {
                // Never past the keys beside it.
                let most = (3.0 * rise(a, k) * s.signum()).min(3.0 * rise(k, b) * s.signum());
                s = s.signum() * s.abs().min(most.max(0.0));
            }
            s
        };
        let ways = (0..n).map(|k| {
            let (f, data) = own[k];
            if f & 2 != 0 {
                return if f & 0x100 != 0 { Way::Jump } else { Way::Stay };
            }
            if f & 8 == 0 || k + 1 == n {
                return Way::Line;
            }
            let reach = data[2].to_bits();
            let of = |on: bool, v: u32| if on { f64::from(v) * 1e-4 } else { 1.0 / 3.0 };
            Way::Bend(
                steep(k, true),
                steep(k + 1, false),
                of(f & 0x0100_0000 != 0, reach & 0xFFFF),
                of(f & 0x0200_0000 != 0, reach >> 16),
            )
        });
        let ways = ways.collect();
        Some(Curve {
            times,
            values,
            ways,
        })
    }

    fn at(&self, t: f64) -> f64 {
        let k = self.times.partition_point(|x| *x <= t + 1e-9);
        if k == 0 {
            return self.values[0];
        }
        if k == self.times.len() {
            return self.values[k - 1];
        }
        let (a, b) = (self.values[k - 1], self.values[k]);
        let long = self.times[k] - self.times[k - 1];
        let u = ((t - self.times[k - 1]) / long).clamp(0.0, 1.0);
        match self.ways[k - 1] {
            Way::Stay => a,
            Way::Jump => b,
            Way::Line => a + (b - a) * u,
            Way::Bend(s0, s1, w0, w1) => {
                let mix = |p: [f64; 4], x: f64| {
                    let y = 1.0 - x;
                    y * y * y * p[0] + 3.0 * y * x * (y * p[1] + x * p[2]) + x * x * x * p[3]
                };
                // Where along the bend that moment is.
                let (mut lo, mut hi) = (0.0, 1.0);
                let mut x = u;
                if (w0 - 1.0 / 3.0).abs() + (w1 - 1.0 / 3.0).abs() > 1e-6 {
                    for _ in 0..40 {
                        x = 0.5 * (lo + hi);
                        if mix([0.0, w0, 1.0 - w1, 1.0], x) < u {
                            lo = x;
                        } else {
                            hi = x;
                        }
                    }
                }
                mix([a, a + s0 * w0 * long, b - s1 * w1 * long, b], x)
            }
        }
    }
}

/// The fixed parts of how an object is placed.
struct Placing {
    place: V3,
    turn: V3,
    size: V3,
    order: usize,
    before: Q,
    after: Q,
    turn_off: V3,
    turn_about: V3,
    size_off: V3,
    size_about: V3,
}

/// Three turns about the axes, the first of `order` first.
fn euler(v: V3, order: usize) -> Q {
    const ORDERS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 2, 0],
        [1, 0, 2],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut q = QI;
    for k in ORDERS[if order < 6 { order } else { 0 }] {
        let mut axis = [0.0; 3];
        axis[k] = 1.0;
        q = q_mul(q_axis_angle(axis, v[k]), q);
    }
    q
}

impl Placing {
    fn read(n: &Node) -> Placing {
        let v = |name: &str| n.vector(name).unwrap_or([0.0; 3]);
        // Turned off, the turns before and after do not count.
        let on = n.number("RotationActive").unwrap_or(1.0) != 0.0
            && n.number("RotationSpaceForLimitOnly").unwrap_or(0.0) == 0.0;
        let fixed = |name: &str| if on { euler(v(name), 0) } else { QI };
        let order = n.number("RotationOrder").filter(|_| on).unwrap_or(0.0);
        Placing {
            place: v("Lcl Translation"),
            turn: v("Lcl Rotation"),
            size: n.vector("Lcl Scaling").unwrap_or([1.0; 3]),
            order: order as usize,
            before: fixed("PreRotation"),
            after: fixed("PostRotation"),
            turn_off: v("RotationOffset"),
            turn_about: v("RotationPivot"),
            size_off: v("ScalingOffset"),
            size_about: v("ScalingPivot"),
        }
    }

    fn matrix(&self, place: V3, turn: V3, size: V3) -> M4 {
        let after = [
            -self.after[0],
            -self.after[1],
            -self.after[2],
            self.after[3],
        ];
        let q = q_mul(q_mul(self.before, euler(turn, self.order)), after);
        let at = |p: V3| m_trs(p, QI, [1.0; 3]);
        let mut m = at(add(add(place, self.turn_off), self.turn_about));
        m = m_mul(&m, &m_trs([0.0; 3], q, [1.0; 3]));
        let back = sub(add(self.size_off, self.size_about), self.turn_about);
        m = m_mul(&m, &at(back));
        m = m_mul(&m, &m_trs([0.0; 3], QI, size));
        m_mul(&m, &at(scale(self.size_about, -1.0)))
    }
}

/// Curves by axis, with the values where there is no curve.
type Values<'a> = (V3, [Option<&'a Curve>; 3]);

/// What moves one object in one clip: its place, turn and size.
#[derive(Default)]
struct Moves<'a> {
    of: [Option<Values<'a>>; 3],
}

/// The file as nodes and animations. Where it does not say how the figure stands at rest there are
/// two, as it is saved and with no turns at all; whoever asks sees which of them stands.
pub fn read(bytes: &[u8]) -> Result<Vec<Glb>, String> {
    let file = parse(bytes)?;
    let none = Node::default();
    let objects = file.kid("Objects").unwrap_or(&none);
    let models: Vec<&Node> = objects
        .all("Model")
        .filter(|m| m.int(0).is_some())
        .collect();
    if models.is_empty() {
        return Err("this .fbx has nothing in it that could move".into());
    }
    let id = |n: &Node| n.int(0).unwrap_or(0);
    let index: HashMap<i64, usize> = models.iter().enumerate().map(|(i, m)| (id(m), i)).collect();
    let mut under: HashMap<i64, Vec<(i64, &str)>> = HashMap::new();
    let mut parent: Vec<Option<usize>> = vec![None; models.len()];
    let links = file.kid("Connections").unwrap_or(&none);
    for c in links.all("C").chain(links.all("Connect")) {
        let (Some(a), Some(b)) = (c.int(1), c.int(2)) else {
            continue;
        };
        under.entry(b).or_default().push((a, c.text(3)));
        if let (Some(&a), Some(&b)) = (index.get(&a), index.get(&b)) {
            parent[a] = parent[a].or(Some(b));
        }
    }
    let below = |of: i64| under.get(&of).map_or(&[][..], Vec::as_slice);
    // Parents first; what hangs from itself is broken.
    let deep = |mut i: usize| {
        let mut n = 0;
        while let Some(p) = parent[i] {
            (i, n) = (p, n + 1);
            if n > models.len() {
                return None;
            }
        }
        Some(n)
    };
    let mut order: Vec<(usize, usize)> = Vec::new();
    for i in 0..models.len() {
        order.push((deep(i).ok_or(BROKEN)?, i));
    }
    order.sort_unstable();

    let placing: Vec<Placing> = models.iter().map(|m| Placing::read(m)).collect();
    let saved = |i: usize| {
        let p = &placing[i];
        p.matrix(p.place, p.turn, p.size)
    };
    // Where the bones were when the skin was put on them.
    let mut bound: HashMap<usize, M4> = HashMap::new();
    let matrix = |v: Vec<f64>| <M4>::try_from(v).ok().filter(|m| m_inverse(m).is_some());
    for p in objects.all("Pose").filter(|p| p.text(2) == "BindPose") {
        for n in p.all("PoseNode") {
            let of = n.kid("Node").and_then(|k| index.get(&k.int(0)?));
            if let (Some(&i), Some(m)) = (of, matrix(n.list("Matrix"))) {
                bound.insert(i, m);
            }
        }
    }
    for d in objects.all("Deformer") {
        if let Some(m) = matrix(d.list("TransformLink")) {
            for (a, _) in below(id(d)) {
                if let Some(&i) = index.get(a) {
                    bound.insert(i, m);
                }
            }
        }
    }
    let bones = |i: usize| matches!(models[i].text(2), "LimbNode" | "Limb" | "Root");
    let told = (0..models.len()).filter(|&i| bones(i) && bound.contains_key(&i));
    let told = told.count() > 5;

    let curves: HashMap<i64, Curve> = objects
        .all("AnimationCurve")
        .filter_map(|n| Some((n.int(0)?, Curve::read(n)?)))
        .collect();
    let by_id = |kind: &'static str| -> HashMap<i64, &Node> {
        objects
            .all(kind)
            .filter_map(|n| Some((n.int(0)?, n)))
            .collect()
    };
    let (layers, groups) = (by_id("AnimationLayer"), by_id("AnimationCurveNode"));
    // Which object, and what of it, each group of curves moves.
    let mut moved: HashMap<i64, (usize, usize)> = HashMap::new();
    for (i, m) in models.iter().enumerate() {
        for (a, what) in below(id(m)) {
            let what = ["Lcl Translation", "Lcl Rotation", "Lcl Scaling"]
                .iter()
                .position(|w| w == what);
            if let Some(w) = what.filter(|_| groups.contains_key(a)) {
                moved.insert(*a, (i, w));
            }
        }
    }

    let mut out = Vec::new();
    for zeroed in [false, true] {
        let rest = |i: usize| match zeroed {
            true => placing[i].matrix(placing[i].place, [0.0; 3], placing[i].size),
            false => saved(i),
        };
        let mut still: Vec<M4> = vec![M_ID; models.len()];
        let mut place: Vec<(V3, Q, V3)> = vec![([0.0; 3], QI, [1.0; 3]); models.len()];
        for &(_, i) in &order {
            let up = parent[i].map_or(M_ID, |p| still[p]);
            let local = match bound.get(&i).filter(|_| told) {
                Some(m) => m_mul(&m_inverse(&up).unwrap_or(M_ID), m),
                None => rest(i),
            };
            place[i] = m_decompose(&local);
            still[i] = m_mul(&up, &m_trs(place[i].0, place[i].1, place[i].2));
        }
        let mut glb = skeleton(&file, &models, &parent, &place, &bones);
        for stack in objects.all("AnimationStack") {
            let mut moves: HashMap<usize, Moves> = HashMap::new();
            for (layer, _) in below(id(stack))
                .iter()
                .filter(|l| layers.contains_key(&l.0))
            {
                for (group, _) in below(*layer) {
                    let Some(&(i, what)) = moved.get(group) else {
                        continue;
                    };
                    let to = &mut moves.entry(i).or_default().of[what];
                    if to.is_some() {
                        continue; // a layer over another: the first says the most
                    }
                    let p = &placing[i];
                    let mut value = [p.place, p.turn, p.size][what];
                    let mut own = [None; 3];
                    for (k, axis) in ["d|X", "d|Y", "d|Z"].iter().enumerate() {
                        value[k] = groups[group].number(axis).unwrap_or(value[k]);
                        let mine = below(*group).iter().find(|c| c.1 == *axis);
                        own[k] = mine.and_then(|c| curves.get(&c.0));
                    }
                    *to = Some((value, own));
                }
            }
            let time = |k: &str| Some(stack.property(k)?.first()?.int()? as f64 / SECOND);
            let span = (time("LocalStart"), time("LocalStop"));
            write(&mut glb, stack.called(), &placing, &moves, span);
        }
        out.push(glb);
        if told {
            break;
        }
    }
    Ok(out)
}

/// The objects as nodes, in metres and with Y up.
fn skeleton(
    file: &Node,
    models: &[&Node],
    parent: &[Option<usize>],
    place: &[(V3, Q, V3)],
    bones: &dyn Fn(usize) -> bool,
) -> Glb {
    let n = models.len();
    let mut nodes: Vec<Value> = (0..n)
        .map(|i| {
            let (t, r, s) = place[i];
            let mut v =
                json!({"name": models[i].called(), "translation": t, "rotation": r, "scale": s});
            if bones(i) {
                v["extras"] = json!({"kimilti_bone": true});
            }
            v
        })
        .collect();
    let mut tops = Vec::new();
    for (i, p) in parent.iter().enumerate() {
        match p {
            Some(p) => match nodes[*p]["children"].as_array_mut() {
                Some(all) => all.push(json!(i)),
                None => nodes[*p]["children"] = json!([i]),
            },
            None => tops.push(i),
        }
    }
    let none = Node::default();
    let set = file.kid("GlobalSettings").unwrap_or(&none);
    let axis = |name: &str, usual: usize| {
        let k = set.number(name).map_or(usual, |v| v as usize).min(2);
        let mut v = [0.0; 3];
        v[k] = set.number(&format!("{name}Sign")).unwrap_or(1.0).signum();
        v
    };
    let (up, front) = (axis("UpAxis", 1), axis("FrontAxis", 2));
    let right = cross(up, front);
    // What lies along these goes to x, y and z.
    let mut m = M_ID;
    for k in 0..3 {
        (m[4 * k], m[4 * k + 1], m[4 * k + 2]) = (right[k], up[k], front[k]);
    }
    let turn = if len(right) > 0.5 {
        m_decompose(&m).1
    } else {
        QI
    };
    let unit = set.number("UnitScaleFactor").filter(|u| *u > 0.0);
    let size = 0.01 * unit.unwrap_or(1.0);
    nodes.push(
        json!({"name": "(fbx)", "children": tops, "rotation": turn, "scale": ([size, size, size])}),
    );
    Glb {
        json: json!({
            "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [n]}], "nodes": nodes,
        }),
        bin: Vec::new(),
    }
}

/// One clip, every object's place, turn and size at the moments its curves have keys.
fn write(
    glb: &mut Glb,
    name: &str,
    placing: &[Placing],
    moves: &HashMap<usize, Moves>,
    span: (Option<f64>, Option<f64>),
) {
    let keys = |m: &Moves| -> Vec<f64> {
        let curves = m.of.iter().flatten().flat_map(|w| w.1).flatten();
        curves.flat_map(|c| c.times.iter().copied()).collect()
    };
    let all: Vec<f64> = moves.values().flat_map(keys).collect();
    let first = all.iter().copied().reduce(f64::min);
    let (Some(first), Some(last)) = (first, all.iter().copied().reduce(f64::max)) else {
        return;
    };
    // The part that was meant, where the file says so.
    let from = span.0.filter(|t| *t < last).unwrap_or(first).max(first);
    let to = span.1.filter(|t| *t > from).unwrap_or(last).min(last);
    let (mut channels, mut samplers) = (Vec::new(), Vec::new());
    for (i, p) in placing.iter().enumerate() {
        let mine = moves.get(&i);
        let mut times = mine.map(keys).unwrap_or_default();
        times.extend([from, to]);
        times.retain(|t| (from..=to).contains(t));
        times.sort_by(f64::total_cmp);
        times.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        if mine.is_none() {
            times.truncate(1);
        }
        let mut full: Vec<f64> = Vec::with_capacity(times.len());
        for &t in &times {
            if let Some(&last) = full.last() {
                let n = ((t - last) / STEP - 1e-3).ceil().clamp(1.0, 1e5) as usize;
                full.extend((1..n).map(|k| last + (t - last) * k as f64 / n as f64));
            }
            full.push(t);
        }
        let now = |what: usize, t: f64| -> V3 {
            match mine.and_then(|m| m.of[what].as_ref()) {
                Some((v, own)) => std::array::from_fn(|k| own[k].map_or(v[k], |c| c.at(t))),
                None => [p.place, p.turn, p.size][what],
            }
        };
        let mut parts: [Vec<f32>; 3] = Default::default();
        let mut before = QI;
        for &t in &full {
            let (place, turn, size) = m_decompose(&p.matrix(now(0, t), now(1, t), now(2, t)));
            let near: f64 = (0..4).map(|k| turn[k] * before[k]).sum();
            before = if near < 0.0 { turn.map(|v| -v) } else { turn };
            parts[0].extend(place.map(|v| v as f32));
            parts[1].extend(before.map(|v| v as f32));
            parts[2].extend(size.map(|v| v as f32));
        }
        let input: Vec<f32> = full.iter().map(|t| (t - from) as f32).collect();
        let input = glb.push_floats(&input, "SCALAR", true);
        for (data, (path, kind)) in parts.iter().zip([
            ("translation", "VEC3"),
            ("rotation", "VEC4"),
            ("scale", "VEC3"),
        ]) {
            let output = glb.push_floats(data, kind, false);
            samplers.push(json!({"input": input, "output": output, "interpolation": "LINEAR"}));
            let k = samplers.len() - 1;
            channels.push(json!({"sampler": k, "target": {"node": i, "path": path}}));
        }
    }
    let clip = json!({"name": name, "channels": channels, "samplers": samplers});
    match glb.json["animations"].as_array_mut() {
        Some(all) => all.push(clip),
        None => glb.json["animations"] = json!([clip]),
    }
}
