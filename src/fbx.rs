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

mod skin;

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
    /// A picture.
    Raw(Vec<u8>),
}

#[derive(Debug, Clone, Default)]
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
    /// The number it is known by.
    fn id(&self) -> i64 {
        self.int(0).unwrap_or(0)
    }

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
                    _ => Prop::Raw(s.to_vec()),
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
    let mut file = Node {
        kids,
        ..Node::default()
    };
    file.fill();
    Ok(file)
}

impl Node {
    /// Objects leave out what is as usual for their kind, which is told once for all of them:
    /// gives them what is asked for here.
    fn fill(&mut self) {
        // Each with an older name: who says that says this.
        const MODEL: [(&str, &str); 5] = [
            ("RotationActive", ""),
            ("RotationSpaceForLimitOnly", ""),
            ("RotationOrder", ""),
            ("InheritType", ""),
            ("Lcl Scaling", ""),
        ];
        const MATERIAL: [(&str, &str); 6] = [
            ("DiffuseColor", "Diffuse"),
            ("EmissiveColor", "Emissive"),
            ("EmissiveFactor", ""),
            ("TransparentColor", "Opacity"),
            ("TransparencyFactor", "Opacity"),
            ("ShininessExponent", "Shininess"),
        ];
        for (kind, names) in [("Model", &MODEL[..]), ("Material", &MATERIAL[..])] {
            let usual: Vec<(String, Vec<(&str, Node)>)> = {
                let all = self.kid("Definitions").unwrap_or(&NONE).all("ObjectType");
                let all = all.filter(|o| o.text(0) == kind);
                let all = all.flat_map(|o| o.all("PropertyTemplate"));
                all.map(|t| {
                    let found = names.iter().filter_map(|(name, old)| {
                        let p = t.kid("Properties70")?;
                        let p = p.all("P").find(|p| p.text(0) == *name)?;
                        Some((*old, p.clone()))
                    });
                    (t.text(0).to_lowercase(), found.collect())
                })
                .collect()
            };
            let objects = self.kids.iter_mut().find(|k| k.name == "Objects");
            let objects = objects.into_iter().flat_map(|o| o.kids.iter_mut());
            for o in objects.filter(|o| o.name == kind) {
                // Materials are of several kinds: `phong` is an `FbxSurfacePhong`.
                let way = o.kid("ShadingModel").map_or("", |s| s.text(0));
                let way = way.to_lowercase();
                let mine = usual.iter().find(|u| u.0.ends_with(&way));
                let Some((_, usual)) = mine else { continue };
                let lacks = |n: &str| n.is_empty() || o.property(n).is_none();
                let more = usual.iter().filter(|u| lacks(u.1.text(0)) && lacks(u.0));
                let more: Vec<Node> = more.map(|u| u.1.clone()).collect();
                match o.kids.iter_mut().find(|k| k.name == "Properties70") {
                    Some(p) => p.kids.extend(more),
                    None => o.kids.push(Node {
                        name: "Properties70".into(),
                        kids: more,
                        ..Node::default()
                    }),
                }
            }
        }
    }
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
    /// Its parent's size is not its own (Maya's bones).
    apart: bool,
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
            apart: n.number("InheritType") == Some(2.0),
        }
    }

    /// `m`, in a parent stretched by `size`, without that.
    fn freed(&self, mut m: M4, size: V3) -> M4 {
        if self.apart && size.iter().all(|s| s.abs() > 1e-6) {
            for c in 0..3 {
                for k in 0..3 {
                    m[4 * c + k] /= size[k];
                }
            }
        }
        m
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

/// When a clip begins and ends, where the file says so.
type Span = (Option<f64>, Option<f64>);

/// Curves by axis, with the values where there is no curve.
type Values<'a> = (V3, [Option<&'a Curve>; 3]);

/// What moves one object in one clip: its place, turn and size.
#[derive(Default)]
struct Moves<'a> {
    of: [Option<Values<'a>>; 3],
}

/// What the file says, sorted out.
struct Scene<'a> {
    objects: &'a Node,
    models: Vec<&'a Node>,
    index: HashMap<i64, usize>,
    /// What is connected to each thing, and to what of it.
    under: HashMap<i64, Vec<(i64, &'a str)>>,
    parent: Vec<Option<usize>>,
    /// Meshes and their shapes; what bends them.
    lumps: HashMap<i64, &'a Node>,
    parts: HashMap<i64, &'a Node>,
    /// The models, parents first.
    order: Vec<usize>,
    placing: Vec<Placing>,
    /// To Y up, and to metres.
    turn: Q,
    size: f64,
}

static NONE: Node = Node {
    name: String::new(),
    props: Vec::new(),
    kids: Vec::new(),
};

fn by_id<'a>(objects: &'a Node, kind: &str) -> HashMap<i64, &'a Node> {
    let all = objects.kids.iter().filter(|n| n.name == kind);
    all.filter_map(|n| Some((n.int(0)?, n))).collect()
}

impl<'a> Scene<'a> {
    fn new(file: &'a Node) -> Result<Scene<'a>, String> {
        let objects = file.kid("Objects").unwrap_or(&NONE);
        let models = objects.all("Model").filter(|m| m.int(0).is_some());
        let models: Vec<&Node> = models.collect();
        if models.is_empty() {
            return Err("this .fbx has nothing in it that could move".into());
        }
        let index = models.iter().enumerate().map(|(i, m)| (m.id(), i));
        let index: HashMap<i64, usize> = index.collect();
        let mut under: HashMap<i64, Vec<(i64, &str)>> = HashMap::new();
        let mut parent: Vec<Option<usize>> = vec![None; models.len()];
        let links = file.kid("Connections").unwrap_or(&NONE);
        for c in links.all("C").chain(links.all("Connect")) {
            let (Some(a), Some(b)) = (c.int(1), c.int(2)) else {
                continue;
            };
            under.entry(b).or_default().push((a, c.text(3)));
            // One object to a property of another (what it looks at, say) does not hang from it.
            let hangs = c.text(0) != "OP";
            if let (Some(&a), Some(&b), true) = (index.get(&a), index.get(&b), hangs) {
                parent[a] = parent[a].or(Some(b));
            }
        }
        // What hangs from itself is broken.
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

        let set = file.kid("GlobalSettings").unwrap_or(&NONE);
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
        let turn = match len(right) > 0.5 {
            true => m_decompose(&m).1,
            false => QI,
        };
        let unit = set.number("UnitScaleFactor").filter(|u| *u > 0.0);
        Ok(Scene {
            lumps: by_id(objects, "Geometry"),
            parts: by_id(objects, "Deformer"),
            objects,
            placing: models.iter().map(|m| Placing::read(m)).collect(),
            models,
            index,
            under,
            parent,
            order: order.into_iter().map(|o| o.1).collect(),
            turn,
            size: 0.01 * unit.unwrap_or(1.0),
        })
    }

    fn below(&self, of: i64) -> &[(i64, &'a str)] {
        self.under.get(&of).map_or(&[][..], Vec::as_slice)
    }

    fn by_id(&self, kind: &str) -> HashMap<i64, &'a Node> {
        by_id(self.objects, kind)
    }

    fn bone(&self, i: usize) -> bool {
        matches!(self.models[i].text(2), "LimbNode" | "Limb" | "Root")
    }

    fn scene_turn(&self) -> M4 {
        m_trs([0.0; 3], self.turn, [1.0; 3])
    }

    /// The same in metres.
    fn converted(&self, m: &M4) -> M4 {
        let mut m = *m;
        m[12..15].iter_mut().for_each(|v| *v *= self.size);
        m
    }

    /// Where the bones were when the skin was put on them.
    fn bound(&self) -> HashMap<usize, M4> {
        let mut out: HashMap<usize, M4> = HashMap::new();
        let matrix = |v: Vec<f64>| <M4>::try_from(v).ok().filter(|m| m_inverse(m).is_some());
        let poses = self.objects.all("Pose");
        for p in poses.filter(|p| p.text(2) == "BindPose") {
            for n in p.all("PoseNode") {
                let of = n.kid("Node").and_then(|k| self.index.get(&k.int(0)?));
                if let (Some(&i), Some(m)) = (of, matrix(n.list("Matrix"))) {
                    out.insert(i, m);
                }
            }
        }
        for d in self.objects.all("Deformer") {
            if let Some(m) = matrix(d.list("TransformLink")) {
                for (a, _) in self.below(d.id()) {
                    if let Some(&i) = self.index.get(a) {
                        out.insert(i, m);
                    }
                }
            }
        }
        out.retain(|i, _| self.bone(*i));
        out
    }

    /// Every model's place in its parent at rest: where `bound` has it, or as it is saved, or so
    /// but with no turns.
    fn rest(&self, bound: &HashMap<usize, M4>, zeroed: bool) -> Vec<(V3, Q, V3)> {
        let mut still: Vec<M4> = vec![M_ID; self.models.len()];
        let mut place: Vec<(V3, Q, V3)> = vec![([0.0; 3], QI, [1.0; 3]); self.models.len()];
        for &i in &self.order {
            let up = self.parent[i].map_or(M_ID, |p| still[p]);
            let p = &self.placing[i];
            let local = match bound.get(&i) {
                Some(m) => m_mul(&m_inverse(&up).unwrap_or(M_ID), m),
                None => {
                    let turn = if zeroed { [0.0; 3] } else { p.turn };
                    let up = self.parent[i].map_or([1.0; 3], |p| self.placing[p].size);
                    p.freed(p.matrix(p.place, turn, p.size), up)
                }
            };
            place[i] = m_decompose(&local);
            still[i] = m_mul(&up, &m_trs(place[i].0, place[i].1, place[i].2));
        }
        place
    }

    /// A place in the parent as the `.glb` has it.
    fn out(&self, i: usize, (t, r, s): (V3, Q, V3)) -> (V3, Q, V3) {
        let t = scale(t, self.size);
        match self.parent[i] {
            Some(_) => (t, r, s),
            None => (q_rot(self.turn, t), q_mul(self.turn, r), s),
        }
    }

    /// The models as nodes.
    fn skeleton(&self, place: &[(V3, Q, V3)]) -> Glb {
        let n = self.models.len();
        let mut nodes: Vec<Value> = (0..n)
            .map(|i| {
                let (t, r, s) = self.out(i, place[i]);
                let name = self.models[i].called();
                let mut v = json!({"name": name, "translation": t, "rotation": r, "scale": s});
                if self.bone(i) {
                    v["extras"] = json!({"kimilti_bone": true});
                }
                v
            })
            .collect();
        let mut tops = Vec::new();
        for (i, p) in self.parent.iter().enumerate() {
            match p {
                Some(p) => match nodes[*p]["children"].as_array_mut() {
                    Some(all) => all.push(json!(i)),
                    None => nodes[*p]["children"] = json!([i]),
                },
                None => tops.push(i),
            }
        }
        Glb {
            json: json!({
                "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": tops}],
                "nodes": nodes,
            }),
            bin: Vec::new(),
        }
    }

    /// Adds the file's clips. `still`: what does not move in them, and is left out.
    fn clips(&self, glb: &mut Glb, place: &[(V3, Q, V3)], still: &[bool]) {
        let curves: HashMap<i64, Curve> = self
            .objects
            .all("AnimationCurve")
            .filter_map(|n| Some((n.int(0)?, Curve::read(n)?)))
            .collect();
        let layers = self.by_id("AnimationLayer");
        let groups = self.by_id("AnimationCurveNode");
        // Which object, and what of it, each group of curves moves.
        let mut moved: HashMap<i64, (usize, usize)> = HashMap::new();
        for (i, m) in self.models.iter().enumerate() {
            for (a, what) in self.below(m.id()) {
                let what = ["Lcl Translation", "Lcl Rotation", "Lcl Scaling"]
                    .iter()
                    .position(|w| w == what);
                if let Some(w) = what.filter(|_| groups.contains_key(a)) {
                    moved.insert(*a, (i, w));
                }
            }
        }
        // And which shape of a mesh.
        let mut shaped: HashMap<i64, i64> = HashMap::new();
        for d in self.objects.all("Deformer") {
            let mine = self.below(d.id()).iter().filter(|g| g.1 == "DeformPercent");
            shaped.extend(mine.map(|g| (g.0, d.id())));
        }
        for stack in self.objects.all("AnimationStack") {
            let mut moves: HashMap<usize, Moves> = HashMap::new();
            let mut shapes: HashMap<i64, &Curve> = HashMap::new();
            let mine = self.below(stack.id()).iter();
            for (layer, _) in mine.filter(|l| layers.contains_key(&l.0)) {
                for (group, _) in self.below(*layer) {
                    if let Some(&shape) = shaped.get(group) {
                        let curve = self.below(*group).iter().find_map(|c| curves.get(&c.0));
                        if let Some(c) = curve {
                            shapes.entry(shape).or_insert(c);
                        }
                        continue;
                    }
                    let Some(&(i, what)) = moved.get(group) else {
                        continue;
                    };
                    let to = &mut moves.entry(i).or_default().of[what];
                    if to.is_some() {
                        continue; // a layer over another: the first says the most
                    }
                    let p = &self.placing[i];
                    let mut value = [p.place, p.turn, p.size][what];
                    let mut own = [None; 3];
                    for (k, axis) in ["d|X", "d|Y", "d|Z"].iter().enumerate() {
                        value[k] = groups[group].number(axis).unwrap_or(value[k]);
                        let mine = self.below(*group).iter().find(|c| c.1 == *axis);
                        own[k] = mine.and_then(|c| curves.get(&c.0));
                    }
                    *to = Some((value, own));
                }
            }
            let time = |k: &str| Some(stack.property(k)?.first()?.int()? as f64 / SECOND);
            let span = (time("LocalStart"), time("LocalStop"));
            self.write(glb, stack.called(), (&moves, &shapes, span), place, still);
        }
    }
}

/// The skeleton and the clips as a `.glb` with nothing to see. Where the file does not say how the
/// figure stands at rest there are two, as it is saved and with no turns at all; whoever asks sees
/// which of them stands.
pub fn read(bytes: &[u8]) -> Result<Vec<Glb>, String> {
    let file = parse(bytes)?;
    let scene = Scene::new(&file)?;
    let mut bound = scene.bound();
    let told = bound.len() > 5;
    if !told {
        bound.clear();
    }
    let ways = if told { &[false][..] } else { &[false, true] };
    let one = |zeroed: &bool| {
        let place = scene.rest(&bound, *zeroed);
        let mut glb = scene.skeleton(&place);
        scene.clips(&mut glb, &place, &vec![false; place.len()]);
        glb
    };
    Ok(ways.iter().map(one).collect())
}

/// The whole model as a `.glb`: meshes on their bones, colours, pictures and clips. `files` are the
/// pictures beside it (see `pictures`). Also says which could not be had.
pub fn model(bytes: &[u8], files: &[(String, Vec<u8>)]) -> Result<(Glb, Vec<String>), String> {
    let file = parse(bytes)?;
    let scene = Scene::new(&file)?;
    let place = scene.rest(&scene.bound(), false);
    let mut glb = scene.skeleton(&place);
    let missing = scene.dress(&mut glb, files)?;
    let nodes = glb.json["nodes"].as_array_mut().ok_or(BROKEN)?;
    let mut still = vec![false; nodes.len()];
    let mut tops = Vec::new();
    for (i, n) in nodes.iter_mut().enumerate() {
        let o = n.as_object_mut().ok_or(BROKEN)?;
        o.remove("extras");
        // A skinned mesh is where its bones are, whatever its own node does.
        if o.contains_key("skin") && !o.contains_key("children") {
            for k in ["translation", "rotation", "scale"] {
                o.remove(k);
            }
            still[i] = true;
            tops.push(i);
        }
    }
    for n in nodes.iter_mut() {
        if let Some(kids) = n.get_mut("children").and_then(Value::as_array_mut) {
            kids.retain(|k| !k.as_u64().is_some_and(|k| still[k as usize]));
            if kids.is_empty() {
                n.as_object_mut().ok_or(BROKEN)?.remove("children");
            }
        }
    }
    let first = scene.parent.iter().enumerate();
    let first = first.filter(|p| p.1.is_none()).map(|p| p.0);
    let mut all: Vec<usize> = first.chain(tops).collect();
    all.sort_unstable();
    all.dedup();
    glb.json["scenes"][0]["nodes"] = json!(all);
    scene.clips(&mut glb, &place, &still);
    Ok((glb, missing))
}

/// The pictures a model wears that are not inside its file, by the paths it gives.
pub fn pictures(bytes: &[u8]) -> Vec<String> {
    let file = parse(bytes).unwrap_or_default();
    Scene::new(&file).map_or(Vec::new(), |s| s.outside())
}

/// The last part of a path, on whatever system it was written.
pub fn file_name(path: &str) -> &str {
    skin::last(path)
}

/// One clip, every object's place, turn and size at the moments its curves have keys.
impl Scene<'_> {
    fn write(
        &self,
        glb: &mut Glb,
        name: &str,
        (moves, shapes, span): (&HashMap<usize, Moves>, &HashMap<i64, &Curve>, Span),
        rest: &[(V3, Q, V3)],
        still: &[bool],
    ) {
        let keys = |m: &Moves| -> Vec<f64> {
            let curves = m.of.iter().flatten().flat_map(|w| w.1).flatten();
            curves.flat_map(|c| c.times.iter().copied()).collect()
        };
        // The meshes whose shapes change, with a curve for each shape that does.
        let faces: Vec<(usize, Vec<Option<&Curve>>)> = (0..self.models.len())
            .filter(|i| glb.json["nodes"][*i]["mesh"].is_u64())
            .filter_map(|i| {
                let all = self.channels(self.worn(i)?);
                let all = all.iter().map(|c| shapes.get(&c.0.id()).copied());
                let all: Vec<Option<&Curve>> = all.collect();
                all.iter().any(Option::is_some).then_some((i, all))
            })
            .collect();
        let mut all: Vec<f64> = moves.values().flat_map(keys).collect();
        let curves = faces.iter().flat_map(|f| f.1.iter().flatten());
        all.extend(curves.flat_map(|c| &c.times));
        let first = all.iter().copied().reduce(f64::min);
        let (Some(first), Some(last)) = (first, all.iter().copied().reduce(f64::max)) else {
            return;
        };
        // The part that was meant, where the file says so.
        let from = span.0.filter(|t| *t < last).unwrap_or(first).max(first);
        let to = span.1.filter(|t| *t > from).unwrap_or(last).min(last);
        let (mut channels, mut samplers) = (Vec::new(), Vec::new());
        // Those moments in the clip, its ends, and enough between them.
        let dense = |mut times: Vec<f64>| -> Vec<f64> {
            times.extend([from, to]);
            times.retain(|t| (from..=to).contains(t));
            times.sort_by(f64::total_cmp);
            times.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
            let mut full: Vec<f64> = Vec::with_capacity(times.len());
            for t in times {
                if let Some(&last) = full.last() {
                    let n = ((t - last) / STEP - 1e-3).ceil().clamp(1.0, 1e5) as usize;
                    full.extend((1..n).map(|k| last + (t - last) * k as f64 / n as f64));
                }
                full.push(t);
            }
            full
        };
        let now = |i: usize, what: usize, t: f64| -> V3 {
            let p = &self.placing[i];
            match moves.get(&i).and_then(|m| m.of[what].as_ref()) {
                Some((v, own)) => std::array::from_fn(|k| own[k].map_or(v[k], |c| c.at(t))),
                None => [p.place, p.turn, p.size][what],
            }
        };
        for (i, p) in self.placing.iter().enumerate() {
            if still[i] {
                continue;
            }
            let up = self.parent[i].filter(|_| p.apart);
            let who = [
                Some(i),
                up.filter(|u| moves.get(u).is_some_and(|m| m.of[2].is_some())),
            ];
            let who: Vec<&Moves> = who.iter().flatten().filter_map(|i| moves.get(i)).collect();
            let full = match who.is_empty() {
                true => vec![from],
                false => dense(who.into_iter().flat_map(keys).collect()),
            };
            let mut parts: [Vec<f32>; 3] = Default::default();
            let mut before = QI;
            for &t in &full {
                let at = p.matrix(now(i, 0, t), now(i, 1, t), now(i, 2, t));
                let at = m_decompose(&p.freed(at, up.map_or([1.0; 3], |u| now(u, 2, t))));
                let (place, turn, size) = self.out(i, at);
                let near: f64 = (0..4).map(|k| turn[k] * before[k]).sum();
                before = if near < 0.0 { turn.map(|v| -v) } else { turn };
                parts[0].extend(place.map(|v| v as f32));
                parts[1].extend(before.map(|v| v as f32));
                parts[2].extend(size.map(|v| v as f32));
            }
            // Only what is not as it is at rest; one key is enough for what does not change.
            let (place, turn, size) = self.out(i, rest[i]);
            let still: [Vec<f32>; 3] = [place.to_vec(), turn.to_vec(), size.to_vec()]
                .map(|v| v.into_iter().map(|v| v as f32).collect());
            let input: Vec<f32> = full.iter().map(|t| (t - from) as f32).collect();
            let mut times: Option<usize> = None;
            let names = [
                ("translation", "VEC3"),
                ("rotation", "VEC4"),
                ("scale", "VEC3"),
            ];
            for ((data, rest), (path, kind)) in parts.iter().zip(&still).zip(names) {
                let same = |a: &[f32], b: &[f32]| {
                    let most = b.iter().fold(1e-3f32, |m, v| m.max(v.abs()));
                    let near = |s: f32| {
                        a.iter()
                            .zip(b)
                            .all(|(a, b)| (a - s * b).abs() < 1e-5 * most)
                    };
                    near(1.0) || path == "rotation" && near(-1.0)
                };
                let wide = rest.len();
                let first = &data[..wide];
                let constant = data.chunks_exact(wide).all(|d| same(d, first));
                if constant && same(first, rest) {
                    continue;
                }
                let (input, output) = match constant {
                    true => (
                        glb.push_floats(&input[..1], "SCALAR", true),
                        glb.push_floats(first, kind, false),
                    ),
                    false => {
                        let t = times.unwrap_or_else(|| glb.push_floats(&input, "SCALAR", true));
                        times = Some(t);
                        (t, glb.push_floats(data, kind, false))
                    }
                };
                samplers.push(json!({"input": input, "output": output, "interpolation": "LINEAR"}));
                let k = samplers.len() - 1;
                channels.push(json!({"sampler": k, "target": {"node": i, "path": path}}));
            }
        }
        for (i, shapes) in faces {
            let mesh =
                &glb.json["meshes"][glb.json["nodes"][i]["mesh"].as_u64().unwrap_or(0) as usize];
            let rest = mesh["weights"].as_array().into_iter().flatten();
            let rest: Vec<f64> = rest.filter_map(Value::as_f64).collect();
            let times = shapes
                .iter()
                .flatten()
                .flat_map(|c| c.times.iter().copied());
            let times = dense(times.collect());
            let each = times.iter().flat_map(|&t| {
                let all = shapes.iter().zip(&rest);
                all.map(move |(c, r)| c.map_or(*r, |c| c.at(t) / 100.0) as f32)
            });
            let each: Vec<f32> = each.collect();
            if each.chunks_exact(rest.len()).all(|w| {
                w.iter()
                    .zip(&rest)
                    .all(|(a, b)| (f64::from(*a) - b).abs() < 1e-5)
            }) {
                continue;
            }
            let input: Vec<f32> = times.iter().map(|t| (t - from) as f32).collect();
            let input = glb.push_floats(&input, "SCALAR", true);
            let output = glb.push_floats(&each, "SCALAR", false);
            samplers.push(json!({"input": input, "output": output, "interpolation": "LINEAR"}));
            let k = samplers.len() - 1;
            channels.push(json!({"sampler": k, "target": {"node": i, "path": "weights"}}));
        }
        if channels.is_empty() {
            return;
        }
        let clip = json!({"name": name, "channels": channels, "samplers": samplers});
        match glb.json["animations"].as_array_mut() {
            Some(all) => all.push(clip),
            None => glb.json["animations"] = json!([clip]),
        }
    }
}
