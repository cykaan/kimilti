// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! kımıltı (kimilti): adds keyframe motion to `.glb` scenes from a short text script, headless and fast.
//! Made as a companion to Sculta-TR (github.com/cykaan/sculta-tr): it reads the `.glb` files Forma
//! exports and talks to Forma only through those files.

pub mod act;
pub mod anim;
pub mod beast;
pub mod beat;
pub mod build;
mod climb;
pub mod credit;
pub mod face;
pub mod fbx;
pub mod gif;
pub mod glb;
pub mod image;
pub mod lang;
pub mod math;
mod near;
pub mod page;
pub mod render;
pub mod ride;
mod rig;
mod settle;
pub mod unpack;
pub mod wall;

pub use anim::Report;

/// Default camera direction for previews (Forma's iso view, in glTF's Y-up axes).
pub const ISO_VIEW: math::V3 = [-1.0, -0.78, -1.0];

/// Everything one run produces.
pub struct Output {
    pub glb: Vec<u8>,
    pub preview: Option<Vec<u8>>,
    /// Looping animated GIF of the motion, when asked for.
    pub gif: Option<Vec<u8>>,
    pub report: Report,
}

pub struct Options {
    /// Script coordinates are Z-up like Forma (default for Forma files) instead of the file's Y-up.
    pub zup: Option<bool>,
    /// Frames in the preview grid; 0 skips the preview.
    pub frames: usize,
    pub cell: usize,
    pub name: String,
    /// Animated GIF preview: frames per second and size in pixels (`None` skips it).
    pub gif: Option<(f64, usize)>,
    /// Preview through this camera node instead of the fixed iso view.
    pub camera: Option<String>,
    /// Which clip the previews show (default: the first).
    pub clip: Option<String>,
    /// A song's beat and length (`--muzik`): times can count its beats (`8v`), and clips with
    /// no süre last as long as the song.
    pub song: Option<beat::Song>,
    /// Other models whose clips the script plays (`oyna`), by the names it gives them (see `files`),
    /// and the pictures of a model in `.fbx`, by their file names (see `fbx::pictures`).
    pub files: Vec<(String, Vec<u8>)>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            zup: None,
            frames: 8,
            cell: 256,
            name: "kimilti".into(),
            gif: None,
            camera: None,
            clip: None,
            song: None,
            files: Vec::new(),
        }
    }
}

/// A model from a `.glb` or `.fbx`, whether it came packed, and which of its pictures are missing.
fn opened(
    bytes: &[u8],
    files: &[(String, Vec<u8>)],
) -> Result<(glb::Glb, bool, Vec<String>), String> {
    Ok(match fbx::is(bytes) {
        true => {
            let (glb, missing) = fbx::model(bytes, files)?;
            (glb, false, missing)
        }
        false => {
            let (glb, packed) = glb::Glb::opened(bytes)?;
            (glb, packed, Vec::new())
        }
    })
}

/// What Godot needs to play the clips as they are, beside `out.glb` as `out.glb.import`: its
/// importer thins out keys, and a path at an even speed loses its curve (keys whose speeds
/// match go, whichever way they point), so that is turned off. It also takes the clips down at 30
/// moments a second, and a kick, a throw or a shot falls between two of them (a kicked ball is up
/// to 19 cm off); 120 is the most it goes to. Godot fills in the rest.
pub const GODOT_IMPORT: &str = "[remap]\n\nimporter=\"scene\"\n\n[params]\n\nanimation/fps=120\n_subresources={\"nodes\": {\"PATH:AnimationPlayer\": {\"optimizer/enabled\": false}}}\n";

/// The model as a plain `.glb`, with the clips it has and nothing added; `files` are its pictures
/// (see `Options::files`). Also what there is to warn of.
pub fn convert(
    bytes: &[u8],
    files: &[(String, Vec<u8>)],
) -> Result<(Vec<u8>, Vec<String>), String> {
    let (mut glb, _, missing) = opened(bytes, files)?;
    glb.sign();
    Ok((glb.to_bytes(), lost(&missing).into_iter().collect()))
}

fn lost(pictures: &[String]) -> Option<String> {
    let all = pictures.join(", ");
    (!pictures.is_empty()).then(|| format!("pictures of the model that could not be had: {all}"))
}

pub fn animate(glb_bytes: &[u8], script_src: &str, opts: &Options) -> Result<Output, String> {
    let mut script = lang::parse_with(script_src, opts.song.as_ref().map(|s| s.tempo))?;
    let (mut glb, packed, missing) = opened(glb_bytes, &opts.files)?;
    let held = glb.bin.len();
    let whole: Vec<&str> = script.skins.iter().map(|s| s.1.as_str()).collect();
    settle::settle(&mut glb, script_src, &whole)?;
    let zup = opts.zup.unwrap_or_else(|| glb.from_forma());
    // Bones first (so bağla and motions can name them), then attachments, then skins.
    let to_file = |v: math::V3| if zup { [v[0], v[2], -v[1]] } else { v };
    let mut bone_ix: std::collections::HashMap<String, (usize, math::V3, math::V3)> =
        std::collections::HashMap::new();
    for b in &script.bones {
        let at = |e: String| format!("line {}: {e}", b.line);
        let nodes = glb.nodes()?;
        if bone_ix.contains_key(&b.name) || nodes.iter().any(|n| n.name == b.name) {
            return Err(at(format!(
                "there is already a node or bone named '{}'",
                b.name
            )));
        }
        let parent = match &b.parent {
            Some(p) => Some(
                bone_ix
                    .get(p)
                    .map(|&(i, h, _)| (i, h))
                    .ok_or_else(|| at(format!("parent bone '{p}' must be defined above")))?,
            ),
            None => None,
        };
        let (head, tail) = (to_file(b.head), to_file(b.tail));
        let i = glb.add_bone(&b.name, head, parent);
        bone_ix.insert(b.name.clone(), (i, head, tail));
    }
    for (line, child, parent) in &script.attach {
        let nodes = glb.nodes()?;
        let at = |e: String| format!("line {line}: {e}");
        let ci = anim::find_node(&nodes, child).map_err(at)?;
        let pi = anim::find_node(&nodes, parent).map_err(at)?;
        glb.reparent(ci, pi).map_err(at)?;
    }
    // Each hanging part from the one before it, the first from what the line says.
    for d in &script.dangles {
        let at = |e: String| format!("line {}: {e}", d.line);
        let mut up = d.parent.clone();
        for part in &d.parts {
            let nodes = glb.nodes()?;
            let ci = anim::find_node(&nodes, part).map_err(at)?;
            if let Some(up) = &up {
                let pi = anim::find_node(&nodes, up).map_err(at)?;
                if nodes[ci].parent != Some(pi) {
                    glb.reparent(ci, pi).map_err(at)?;
                }
            }
            up = Some(part.clone());
        }
    }
    rig::resolve(&glb, &mut script)?;
    // A figure's body carries its legs, arms and head: loose parts are attached (as with bağla),
    // lower legs and forearms to the upper ones.
    let motions = script
        .motions
        .iter()
        .chain(script.clips.iter().flat_map(|(_, c)| c.motions.iter()));
    let figures = motions.filter_map(|m| match &m.kind {
        lang::Kind::Walk(w) => Some((m.line, &m.node, w.limbs())),
        lang::Kind::Act(a) => Some((m.line, &m.node, a.limbs.clone())),
        _ => None,
    });
    let named = script.figures.iter().map(|(n, b, l)| (*n, b, l.clone()));
    for (line, node, limbs) in named.chain(figures) {
        let at = |e: String| format!("line {line}: {e}");
        for (part, holder) in limbs.holders(node) {
            let nodes = glb.nodes()?;
            let body = anim::find_node(&nodes, &holder).map_err(at)?;
            let pi = anim::find_node(&nodes, &part).map_err(at)?;
            if pi != body
                && nodes[pi].parent.is_none()
                && !script.attach.iter().any(|(_, c, _)| *c == part)
            {
                glb.reparent(pi, body).map_err(at)?;
            }
        }
    }
    for (line, node, bones) in &script.skins {
        let at = |e: String| format!("line {line}: {e}");
        let nodes = glb.nodes()?;
        let ni = anim::find_node(&nodes, node).map_err(at)?;
        if glb.json["nodes"][ni].get("skin").is_some() {
            return Err(at(format!("'{node}' already has a skin")));
        }
        let list = bones
            .iter()
            .map(|b| {
                bone_ix
                    .get(b)
                    .copied()
                    .ok_or_else(|| at(format!("no bone named '{b}' (define it with a kemik line)")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        glb.skin_node(ni, &list).map_err(at)?;
    }
    // Figures that are skeletons play their moves through a stand-in (in a copy to plan with).
    let mut stage = glb.clone();
    let lent = anim::borrow::lend(&mut script, &opts.files)?;
    let links = rig::stand_in(&mut stage, &mut script, zup)?;
    let script = script;
    // Clips: the default one (lines before any `klip`) unless it is empty and named clips exist.
    let mut clips: Vec<(String, &lang::Script)> = Vec::new();
    if !script.motions.is_empty() || script.clips.is_empty() {
        clips.push((opts.name.clone(), &script));
    }
    clips.extend(script.clips.iter().map(|(n, c)| {
        // glTF cannot say that a clip loops. Godot goes by this ending (and takes it off).
        let name = match c.looped && !n.to_lowercase().ends_with("loop") {
            true => format!("{n}_loop"),
            false => n.clone(),
        };
        (name, c)
    }));
    let own = clips.len();
    let empty = lang::Script::default();
    for c in &script.headings {
        // Written twice, it is made once.
        if !clips.iter().any(|(n, _)| *n == c.name()) {
            clips.push((c.name(), &empty));
        }
    }
    for c in &script.turns {
        // Written twice, it is made once.
        if !clips.iter().any(|(n, _)| *n == c.name()) {
            clips.push((c.name(), &empty));
        }
    }
    for c in &script.changes {
        // Written twice, it is made once.
        if !clips.iter().any(|(n, _)| *n == c.name()) {
            clips.push((c.name(), &empty));
        }
    }
    let shown = match &opts.clip {
        Some(want) => clips
            .iter()
            .position(|(n, _)| {
                n == want
                    || n.strip_suffix("_loop") == Some(want)
                    || want.strip_suffix("_loop") == Some(n)
            })
            .ok_or_else(|| {
                format!(
                    "no clip named '{want}'{} (clips: {})",
                    near::hint(want, clips.iter().map(|c| c.0.as_str())),
                    clips
                        .iter()
                        .map(|c| c.0.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?,
        None => 0,
    };
    let mut plans = Vec::with_capacity(clips.len());
    for (name, clip) in &clips[..own] {
        // With a song, a clip with no süre lasts as long as the song.
        // Motions that follow the drums become one play per drum hit.
        let with_song;
        let clip: &lang::Script = if clip.motions.iter().any(|m| m.on_hits || m.energy)
            || (opts.song.is_some() && clip.duration.is_none())
        {
            let mut c = (*clip).clone();
            if let Some(s) = &opts.song {
                c.duration = c.duration.or(Some(s.length.min(3600.0)));
            }
            c.motions = follow_hits(&c.motions, opts.song.as_ref())?;
            c.motions = follow_energy(&c.motions, opts.song.as_ref(), c.duration)?;
            with_song = c;
            &with_song
        } else {
            clip
        };
        let (mut plan, warnings) = anim::plan(&stage, clip, zup).map_err(|e| {
            if clips.len() > 1 {
                format!("clip '{name}': {e}")
            } else {
                e
            }
        })?;
        plan.follow(links.clone());
        plan.add_borrowed(&glb, clip, &script.figures, &lent)?;
        let in_clip = |e: String| match clips.len() {
            1 => e,
            _ => format!("clip '{name}': {e}"),
        };
        plan.rise_to_go(&glb, &script.figures);
        plan.add_faces(&glb, clip, zup).map_err(in_clip)?;
        plan.strike_stances(&glb).map_err(in_clip)?;
        plan.add_loose(&stage, clip, &script, zup)
            .map_err(in_clip)?;
        plans.push((plan, warnings));
    }
    for (name, _) in &clips[own..] {
        let of = |want: &str| {
            let k = script.clips.iter().position(|(n, _)| n == want);
            // The unnamed clip, if there is one, comes first.
            &plans[k.expect("checked") + own - script.clips.len()].0
        };
        if let Some(c) = script.headings.iter().find(|c| c.name() == *name) {
            let mut plan = anim::heading::heading(&glb, of(&c.clip), &script.figures, c)
                .map_err(|e| format!("line {}: {e}", c.line))?;
            plan.carry_on(&glb, of(&c.clip), None)?;
            plans.push((plan, Vec::new()));
            continue;
        }
        if let Some(c) = script.turns.iter().find(|c| c.name() == *name) {
            let mut plan = anim::around::around(&glb, of(&c.clip), &script.figures, c)
                .map_err(|e| format!("line {}: {e}", c.line))?;
            plan.carry_on(&glb, of(&c.clip), None)?;
            plans.push((plan, Vec::new()));
            continue;
        }
        let c = script.changes.iter().find(|c| c.name() == *name);
        let c = c.expect("made from one");
        let mut plan =
            anim::between::between(&glb, (of(&c.from), of(&c.to)), &script.figures, c.seconds)
                .map_err(|e| format!("line {}: {e}", c.line))?;
        plan.carry_on(&glb, of(&c.from), Some(of(&c.to)))?;
        plans.push((plan, Vec::new()));
    }
    let mut written = Vec::new();
    for (k, ((name, _), (plan, _))) in clips.iter().zip(&plans).enumerate() {
        // Only now is it known which of those going round go on and on.
        let name = match k >= own && plan.info["loop"] == true {
            true => format!("{name}_loop"),
            false => name.clone(),
        };
        let keys = plan.bake(&mut glb, &name);
        written.push((name, plan.duration, keys));
    }
    let (plan, warnings) = plans.swap_remove(shown);
    let view = match &opts.camera {
        Some(c) => render::View::Camera(c.clone()),
        None => render::View::Iso(ISO_VIEW),
    };
    let stage = if opts.frames > 0 || opts.gif.is_some() {
        Some(render::Stage::new(&glb, &plan, &view)?)
    } else {
        None
    };
    let preview = match &stage {
        Some(s) if opts.frames > 0 => Some(render::contact_sheet(s, opts.frames, opts.cell)),
        _ => None,
    };
    let gif = match (&stage, opts.gif) {
        (Some(s), Some((fps, size))) => Some(render::animated_gif(s, fps, size)),
        _ => None,
    };
    let mut warnings = warnings;
    warnings.extend(lost(&missing));
    if packed {
        warnings.push(format!(
            "the model came packed; the .glb holds it unpacked, so any engine reads it ({} KB of data; the file was {} KB)",
            held / 1024,
            glb_bytes.len() / 1024
        ));
    }
    if let Some(s) = &stage {
        let mut kinds = s.unread.clone();
        kinds.sort_unstable();
        kinds.dedup();
        if !kinds.is_empty() {
            warnings.push(format!(
                "the preview leaves out {} of the model's pictures ({}); they are still in the .glb",
                s.unread.len(),
                kinds.join(", ")
            ));
        }
    }
    drop(stage);
    let mut report = plan.report(written[shown].2, warnings, clips[shown].1);
    report.clips = written;
    report.tempo = script.tempo;
    Ok(Output {
        glb: {
            glb.sign();
            glb.to_bytes()
        },
        preview,
        gif,
        report,
    })
}

/// Replaces each `davula` motion with one play per drum hit in its time range: as long as the
/// gap to the next hit (at most half a second), as big as the hit is loud.
fn follow_hits(
    motions: &[lang::Motion],
    song: Option<&beat::Song>,
) -> Result<Vec<lang::Motion>, String> {
    let mut out = Vec::new();
    for m in motions {
        if !m.on_hits {
            out.push(m.clone());
            continue;
        }
        let song = song.ok_or_else(|| {
            format!(
                "line {}: davula/drums follows a song's drum hits; give the song with --muzik",
                m.line
            )
        })?;
        let (from, to) = (m.start, m.end.unwrap_or(f64::INFINITY));
        let hits: Vec<(f64, f64)> = song
            .hits
            .iter()
            .copied()
            .filter(|&(t, _)| t >= from && t < to)
            .collect();
        for (k, &(t, strength)) in hits.iter().enumerate() {
            let next = hits
                .get(k + 1)
                .map(|h| h.0)
                .unwrap_or(f64::INFINITY)
                .min(to);
            let len = (next - t).min(0.5);
            if len < 0.03 {
                continue;
            }
            let mut g = 0.3 + 0.7 * strength;
            if m.energy {
                g *= liveliness(song, t, t + len);
            }
            let kind = grown(&m.kind, g);
            out.push(lang::Motion {
                kind,
                start: t,
                // There and back (git-gel) both fit in the hit's time.
                end: Some(t + if m.pingpong { 0.5 * len } else { len }),
                repeat: None,
                on_hits: false,
                energy: false,
                ..m.clone()
            });
        }
    }
    Ok(out)
}

/// A motion made `g` times as big: it starts where it did and goes `g` times as far.
fn grown(kind: &lang::Kind, g: f64) -> lang::Kind {
    let far = |a: math::V3, b: math::V3| math::add(a, math::scale(math::sub(b, a), g));
    match kind {
        lang::Kind::Move(a, b) => lang::Kind::Move(*a, far(*a, *b)),
        lang::Kind::Rotate(ax, a, b) => lang::Kind::Rotate(*ax, *a, a + (b - a) * g),
        lang::Kind::Scale(a, b) => lang::Kind::Scale(*a, far(*a, *b)),
        lang::Kind::Hop(h) => lang::Kind::Hop(h * g),
        lang::Kind::Shake(a) => lang::Kind::Shake(a * g),
        other => other.clone(),
    }
}

/// How big a `coşku` motion is from `a` to `b`: full size in the song's loudest part, about a
/// third in its quietest.
fn liveliness(song: &beat::Song, a: f64, b: f64) -> f64 {
    0.35 + 0.65 * song.energy(a, b)
}

/// Writes out each play of a `coşku` motion with the size its moment in the song asks for.
fn follow_energy(
    motions: &[lang::Motion],
    song: Option<&beat::Song>,
    duration: Option<f64>,
) -> Result<Vec<lang::Motion>, String> {
    let mut out = Vec::new();
    for m in motions {
        if !m.energy {
            out.push(m.clone());
            continue;
        }
        let at = |e: &str| format!("line {}: {e}", m.line);
        let song = song.ok_or_else(|| {
            at("coşku/energy follows a song's quiet and loud parts; give the song with --muzik")
        })?;
        let length = duration.unwrap_or(song.length);
        let end = m.end.unwrap_or(length);
        let mut push = |a: f64, b: f64, pingpong: bool, size: (f64, f64)| {
            out.push(lang::Motion {
                kind: grown(&m.kind, liveliness(song, size.0, size.1)),
                start: a,
                end: Some(b),
                repeat: None,
                pingpong,
                energy: false,
                ..m.clone()
            })
        };
        if m.repeat.is_none() && !m.pingpong && matches!(m.kind, lang::Kind::Shake(_)) {
            // One long tremble: changes size where the song does.
            for s in &song.sections {
                let (a, b) = (m.start.max(s.start), end.min(s.end));
                if b - a > 1e-3 {
                    push(a, b, false, (a, b));
                }
            }
            continue;
        }
        let span = end - m.start;
        if span <= 0.0 {
            return Err(at("motion starts after the animation ends"));
        }
        // There and back count as one play, so both ways are the same size.
        let plays = match m.repeat {
            Some(Some(n)) => n as usize,
            Some(None) => ((length - m.start) / span).ceil().clamp(1.0, 100_000.0) as usize,
            None if m.pingpong => 2,
            None => 1,
        };
        let ways = if m.pingpong { 2 } else { 1 };
        for k in (0..plays).step_by(ways) {
            let a = m.start + span * k as f64;
            let both = m.pingpong && k + 1 < plays;
            let played = if both { 2.0 * span } else { span };
            push(a, a + span, both, (a, a + played));
        }
    }
    Ok(out)
}

/// The files a script plays clips from (`oyna "dans.glb"`); whoever runs it reads them.
pub fn files(script: &str, song: Option<beat::Tempo>) -> Vec<String> {
    let script = lang::parse_with(script, song);
    script.map_or(Vec::new(), |s| anim::borrow::files(&s))
}

/// A file to look into or borrow from: `.glb` or `.fbx`.
fn lender(bytes: &[u8]) -> Result<glb::Glb, String> {
    match fbx::is(bytes) {
        true => Ok(fbx::read(bytes)?.swap_remove(0)),
        false => glb::Glb::parse(bytes),
    }
}

/// The clips in a `.glb` or `.fbx`, each with its length in seconds.
pub fn clips(glb_bytes: &[u8]) -> Vec<(String, f64)> {
    lender(glb_bytes).map_or(Vec::new(), |g| anim::borrow::clip_names(&g))
}

/// Node names of a `.glb`, the names a script can move.
pub fn node_names(glb_bytes: &[u8]) -> Result<Vec<String>, String> {
    Ok(lender(glb_bytes)?
        .nodes()?
        .into_iter()
        .map(|n| n.name)
        .collect())
}

/// For a file with a skeleton whose bones can be told by their names: the line that makes it a
/// figure, and the parts it finds.
pub fn skeleton(glb_bytes: &[u8]) -> Option<String> {
    let glb = match fbx::is(glb_bytes) {
        true => fbx::model(glb_bytes, &[]).ok()?.0,
        false => glb::Glb::parse(glb_bytes).ok()?,
    };
    let nodes = glb.nodes().ok()?;
    let (body, l) = rig::find(&glb, &nodes, (0, 1)).ok()?;
    let (kind, name) = if l.four {
        ("four-legged", "at")
    } else {
        ("two-legged", "adam")
    };
    let parts: Vec<String> = l.holders(&body).into_iter().map(|(p, _)| p).collect();
    // What its hands and face can do.
    let mut more = Vec::new();
    let at = anim::find_node(&nodes, &body).ok()?;
    if !rig::fingers(&nodes, &rig::world(&nodes), at).is_empty() {
        more.push("fingers (el/hand)");
    }
    let shapes = nodes.iter().enumerate();
    let shapes = shapes.filter_map(|(i, n)| Some(glb.morphs(i, n.mesh?).0));
    let uses: Vec<face::Chan> = shapes
        .flat_map(|n| face::targets(&n))
        .map(|t| t.1)
        .collect();
    for (what, is) in [
        (
            "eyes that shut (göz-kırp/blink)",
            (|c| matches!(c, face::Chan::Blink(_))) as fn(&face::Chan) -> bool,
        ),
        ("a mouth that opens (konuş/talk)", |c| {
            matches!(c, face::Chan::Open | face::Chan::Jaw)
        }),
        ("expressions (ifade/face)", |c| {
            matches!(c, face::Chan::Mood(_))
        }),
    ] {
        if uses.iter().any(is) {
            more.push(what);
        }
    }
    let more = match more.len() {
        0 => String::new(),
        _ => format!("; it has {}", more.join(", ")),
    };
    Some(format!(
        "a {kind} skeleton; to use it:  figür {name}: otomatik   (body {body}; {}{more})",
        parts.join(", ")
    ))
}

/// The same, with the English words only (`kimilti spec --en`).
pub const SPEC_EN: &str = include_str!("spec_en.txt");

/// What `kimilti demo` starts from: a model and a script to change.
pub const DEMO: (&[u8], &str) = (
    include_bytes!("demo/hero.glb"),
    include_str!("demo/hero.kpr"),
);

/// The script language, short enough for an agent's context.
pub const SPEC: &str = "\
kımıltı (kimilti) script: one motion per line, Turkish or English keywords. Coordinates are Sculta's (Z-up, metres)
for Sculta (and older Forma) files, else the file's own. Every motion is relative to the node's rest pose.
  süre|duration <s>            length of the animation (default: end of the last motion)
  klip|clip <name> [, döngü|loop]   start a separate animation (walk, run, idle...); süre, fps and
                               motions below it belong to it. Preview one with --clip <name>. döngü: it goes
                               round and round; written as <name>_loop, which Godot loops
  geçiş|transition a -> b [-> c] [, seconds]   a clip that leads from klip a to klip b, named a_b: steps go on,
                               standing feet do not slide, speed changes evenly (extras.kimilti.speeds;
                               ways if one of them does not go ahead).
                               Both must stay in place (gaits without a distance, or yerinde)
  <figure>: duruş|stance tabanca|pistol, tüfek|rifle, kılıç|sword, kılıç-kalkan|sword-shield or yumruk|fists [THING [SHIELD]]
                               [, hazır|ready] [, sol] [, kabza=(x,y,z)] [, 0..1]   the arms keep the weapon aimed (or
                               lowered) over whatever else the clip does: bekle, yürü, koş, oyna. THING is in hand all
                               through the clip. ateş kicks it back; savur, vur... borrow the arms for their time.
                               yön, dönüş and geçiş of such a clip keep it. A gun is drawn in to the chest before it
                               would go into a wall or a crate; with , sabit|fixed it stays aimed
                               aç|open with a weapon in hand takes the free hand; on stairs it aims along them
  <figure>: silah-çek|draw <as duruş>, 0.2..0.8   takes it from the body (pistol: hip, rifle: back, sword: other side,
                               shield: back) into that stance, where it stays; on the body until then. kılıfla|holster
                               the other way round; kuşan|wear: on the body all the time. One may follow the other
  <figure>: doldur|reload [MAGAZINE] [, 1..3]   changes the magazine of the gun in hand. MAGAZINE may also follow the
                               gun's name in duruş, silah-çek...: duruş tüfek tufek sarjor; it goes with the gun
  yön|direction <clip> [clip...], sol|left sağ|right geri|back sol-ön|front-left sağ-ön|front-right
                               sol-geri|back-left sağ-geri|back-right, or hepsi|all   the steps of a looping walk or run
                               (in place, going ahead) the other way, chest and head still facing ahead: clip_yan_sol
                               (clip_side_left), clip_geri, clip_sol_ön... (_loop). extras.kimilti: way and speed
  dönüş|turn <clip> [clip...], sol|left sağ|right [, degrees] [, yerinde|in-place]   clips that go round, named
                               clip_sol, clip_sağ_180. One that stands steps about by 90 (or so many) degrees,
                               head first: extras.kimilti.turn; with yerinde the engine turns it, at turn_speed.
                               One that walks or runs in place leans into a curve: degrees is how much it turns
                               in a second (turn_speed, left is +), on a circle of radius metres; it goes round and
                               round (clip_sol_loop). Feet do not slide
  bağla|attach <child> -> <parent>   bone chain: the child moves and turns with the parent
  koşum|hitch <cart> -> <animal> [<animal2> ...]   the cart's front stays behind the animal (between
       them, for two or more side by side); it trails after it
       and turns as a trailer. Its wheels roll: parts named teker, tekerlek(ler), tekerler or
       wheel(s), maybe with a number or _ after. Got into over either side, the driver holding the reins
  kemik|bone <name> (head) (tail) [-> <parent bone>]   a bone; it turns about its head
  deri|skin <part>: <bone> <bone> ...  bend one-piece <part> with these bones (weights automatic)
  fps <n>                      keyframes per second when baking (default 30)
  tempo|bpm <bpm> [first-beat-s]  count time in beats: 4v (or 4vuruş, 4beat) = the 4th beat
                               after the first; works in a..b, lengths, süre and adım=.
                               With --muzik song.mp3 (or .wav) the tempo and first beat are found
                               in the song (a tempo line overrides the tempo; tempo iki-kat|x2 or
                               tempo yarım|half doubles or halves the song's), and clips with no
                               süre last as long as the song
  <node>: git|move [(from)] (to)          offset, default from (0,0,0)
  <node>: yol|path (p1) (p2) (p3) ...      smooth curve through the points, constant speed
  <node>: döndür|rotate <x|y|z|(ax)> [from] <deg>
  <node>: bak|look (x,y,z) | <other node>      keep facing a point or a (moving) node; cameras
          use their -Z front, other nodes +X, override with dön=axis
  <node>: ölçekle|scale [from] <k|(kx,ky,kz)>
ready-made (one word, own shape; time range and tekrar still apply):
  zıpla|jump [h=1]   salla|wobble [axis=z] [deg=15]   titre|shake [amp=0.05]   nabız|pulse [k=0.15]
  yürü|walk [(dx,dy,dz) | yol (p1) (p2) ... [, kapalı]], bacaklar=sol sag [, kollar=sol sag] [, adım=1s] [, açı=25] [, kol-açı=..]
       [, yaylan=auto] [, yön=x] [, dizler=sol sag] [, dirsekler=sol sag] [, diz-açı=45]
       [, dirsek-açı=25]   body travels and dips each step; legs alternate, arms swing
       against them; knees bend in the forward swing, elbows stay a little bent; loose parts
       are attached automatically (legs/arms to the body, lower legs/forearms to them).
       The body turns to face where it goes (along a straight line or, with yol/path, along
       the curve; points are offsets, like yol). yön= is the figure's own front (default +X);
       walking on the spot steps that way.
       Heights in the path are the ground: on a slope the body stays upright and every foot
       is planted where it lands. basamak|stairs=0.18 turns the climbing parts into steps
       about that high (the path runs along their front edges, up or down) and the feet land
       on the treads. Give dizler= for this; without adım= the stride fits the steps.
  koş|run ...  same options as yürü: quicker, longer strides (adım=0.7, açı=40), deep knees
       (90), bent arms (80), and a moment in the air (body lifts a tenth of the leg)
game character (one word each; each has its own length, a..b or a length changes it):
  figür|figure <body>: bacaklar=sol sag, dizler=.. .., kollar=.. .., dirsekler=.. .., kafa=kafa
       names a figure's parts once; every yürü, koş and move below on that body then knows them
       yön|front=-x in it: which way the figure is made to face, when that is not +x
  bekle|idle (breathes, loops)   vur|punch   savur|slash (a weapon attached to the forearm)
  tekme|kick   savun|block   sarsıl|hit (is hit)   öl|die (falls and stays down)
       sarsıl, öl: where the blow comes from  , önden|from-front (as usual)  , arkadan|from-behind  , soldan|from-left
       , sağdan|from-right   and what it strikes  , kafa|head  , karın|belly   sarsıl also  , bacak|leg  , omuz|shoulder
       and  , hafif|light  , sert|hard   öl also  , dizüstü|on-knees (bacak|leg does the same)  , savrularak|blown (by a blast)
       With a duruş the weapon drops. doğrul gets up from the way it fell; in a klip of its own say it:
       , yüzüstü|face-down  , soldan  , sağdan (as it was struck)
       The same after a blow at someone: vur eda, kafa   vur eda, öl, arkadan
  çömel|crouch   selamla|wave   al|pickup (from the ground)
  atla|leap [(dx,dy,dz)] [, yükseklik=..]   yuvarlan|roll [(dx,dy,dz)]   turn to where they go
  nişan-al|take-aim (both hands out in front)   ateş|shoot [shots] (aims, shoots)
       given more time (a..b) these two, savun, çömel, otur, kucakla and iç hold the pose for longer
  evet|yes (nods)   hayır|no   omuz-silk|shrug   anlat|explain [times] (hands of one who talks)
  kullan|use (a door, a switch)   fırlat|throw   iç|drink   kutla|cheer   kucakla|carry
  topalla|limp [metres] [, sol] [, karın|belly] [, kol|arm]   yaralı|wounded [, bacak|leg] [, kol] (stands, holds it)
  sar|bandage [, bacak] [, karın] (its own wound: the arm)   sar OTHER (kneels beside it where it lies)
  sürükle|drag OTHER [metres]   behind the head of OTHER, who lies on its back (öl), facing its feet
  fırlat|throw THING (dx,dy,dz), kemerden|from-belt   the hand without the weapon gets it from the belt and
       throws it, over a walk or from behind cover; extras.kimilti.throws says when it leaves the hand
  dipçik|butt [OTHER]   with the stock of the rifle (or the pistol) in hand by a duruş line
  bıçakla|knife KNIFE [OTHER]   from the belt, a stab, and back. tut THING, kemerden   bırak THING, kemere|to-belt
  otur|sit [, yükseklik=0.45] (down onto a seat that high behind it, and stays; 0: cross-legged
       on the ground)   otur, döngü|loop (sits and breathes)   kalk|stand-up [, yükseklik=0.45]
       otur ends as the seated loop and kalk begin, kalk ends as bekle begins
  doğrul|get-up (from where öl ends)
  tut|hold THING (bends, takes it, comes up with it)   bırak|put-down THING [, yükseklik=..]
       (in front of it, on something that high)   fırlat|throw THING [(dx,dy,dz)] (lands there,
       from where the figure stands). The figure stands right in front of THING. In between it
       walks, sits, swings... and keeps it. A big thing takes both hands and goes with the body;
       a small or long one goes with one hand: tek-el|one-hand, iki-el|two-hands, sol|left,
       kabza|grip=(x,y,z) (a point of it, where it lies). tut THING, elde|in-hand: has it from
       the beginning, for a clip of its own (klip taşı, döngü)
  aç|open THING [degrees]   kapat|close THING   a hand takes the handle and THING turns on its
       hinge: a thin upright one is a door (opens away from the figure, hinge on its left;
       menteşe|hinge=sağ|right or sol|left turns that round), a rod is a lever (comes towards
       the figure), anything else a lid (the near edge comes up). kabza|grip=(x,y,z): the handle
       çekerek|pull: the door comes towards the figure, hinge on the side it does not stand at;
       it steps out of its way and back
       (iterek|push: closes one that came that way, or pushes a lever away)
       çekmece|drawer, or a name with that in it: slides out towards the figure, by metres
  aş|vault THING   over a wall right in front of it, hands on top, and stands behind it;
       after koş (devam), from a run-up of about a metre, without stopping (koşarak|running)
  çık|climb-onto THING   up onto it, and stands there; go on with ..., devam. One higher than
       its chest it jumps for, hangs from and pulls itself up (give it 2.6 s)
  asıl|hang THING   jumps for the edge of a high wall and hangs there; , döngü|loop: just hangs
  yanla|strafe THING [2] [, sol]   along the edge, hand over hand, from hanging
  in|let-go THING   lets go and lands; down a pole: slides. çık THING goes up from hanging too
       (by itself in a clip: çık THING, asılı|hanging)
  tırman|climb THING [2]   up a pole or a rope right in front of it, and stays on it
  el-sık|shake-hands OTHER   çak|high-five OTHER   kaldır|help-up OTHER   with another figure
       facing it, about a leg's length away; one line moves both. OTHER lies (öl) or sits before
       kaldır. Two skeletons in a file: a figür NAME: otomatik line for each, in their order
  vur|punch OTHER   tekme|kick OTHER   savur|slash OTHER   ittir|shove OTHER   yere-ser|takedown OTHER
       strikes another figure facing it, 0.9-1 leg lengths away; OTHER reacts as it lands. What it
       does can be said: , sarsıl|hit (as usual)   , sendele|stagger (ittir)   , öl|fall (yere-ser)   , savun|block   , sıyrıl|dodge
       , çömel|duck   , ıska|miss (nothing). extras.kimilti.hits tells the engine when each one lands
  sapla|stab [OTHER]   a thrust with the blade in its hand, level and straight ahead
       A blade (tut kilic, elde) reaches OTHER itself: 1.3-1.7 m for a person and a 0.8 m sword.
       It stops at savun: against a shield, another blade, or bare arms
  ok-at|shoot-arrow ARROW [OTHER | (dx,dy,dz)] [, savun...]   from the quiver onto the string, drawn and
       shot; ARROW is made on its back, tail up by the shoulder; one for each shot. It needs a bow:
       tut|hold BOW, yay|bow[, kiriş|string=UPPER LOWER], elde   on the left arm, with its string in two halves
  tut|hold SHIELD, kalkan|shield[, elde]   on the left arm; savun goes behind it
  tut|hold THING, dik|upright   stays as it stands whatever the arm does (a torch, a flag)
  bin|mount-up HORSE   up onto a four-legged figure, from right beside the middle of its back
       , üstünde|mounted: sits there from the beginning. It goes where HORSE goes; write that one's
       moves on its own lines. From the saddle: savur, sapla, ok-at, vur, savun, upper body moves;
       öl falls off. in|let-go HORSE   gets off; go on with , devam
  bin|get-on CAR [, koltuk|seat=sürücü|driver yolcu|passenger arka-sol|back-left arka-sağ|back-right
       ayakta|standing (upright on the back of a sled, hands on its handlebar)]
       in by the door on its own side, CAR's front along +x, the driver on the left; , içinde|inside
       sits there from the beginning, till its next move. A part named direksiyon|steering (or
       , direksiyon|wheel=PART) turns with the car, the driver's hands on it.
       ateş|shoot ..., camdan|out-window   out of the window on its side; at the wheel with the outer
       hand, the other steering. in|get-off CAR gets out.
       öl|die slumps in its seat (, soldan|sağdan: against its door) and goes where CAR goes;
       öl, dışarı|fall-out drops out of its door onto the ground. siper|cover CAR hides behind it
       Seated: tut|hold THING turns round to it; bırak|put-down THING leaves it on the seat beside;
       ittir|shove OTHER, dışarı|out-of-car pushes the one beside it out of its door
       direksiyonu-kap|grab-wheel: from beside the driver, over to the wheel, steering till its next move
       içeri-çek|pull-in OTHER, koltuk|seat=SEAT: reaches out to OTHER by that seat's door, who gets in
       bin|get-on CAR2, atla|leap: from the seat it is in, across into CAR2 or onto a motorbike alongside
       odun-kes|chop [AXE] [times]   kaz|dig [SPADE] [times]   tırmıkla|rake [RAKE] [times]: the tool
       in both hands, head the wider end; it never goes into the ground (a spade's blade a little)
       tut THING, sapından|by-handle: in one hand by its top, hanging upright (a bucket, a lantern)
       tut THING, omzunda|on-shoulder: up on the shoulder, one hand on it (a sack, a log)
       dök|pour THING: tips out what it has by the handle, the other hand under it
       bırak|put-down THING, üstüne|onto=OTHER: right on top of OTHER, wherever it is by then
       tut BARROW, kollarından|by-handles: up by the two handles at its back, the wheel on the ground;
       it goes on in front as the figure walks, its `teker` parts rolling, till bırak BARROW
       tut THING, birlikte|together (said by two): up between them, level, as long as both carry it
       dön|turn-round [sol|sağ|left|right] [DEGREES|geri|back]: steps round where it stands (90, left);
       two legs or four; with a barrow in hand it pushes it round a tight bend instead,
       and two carrying together who both turn take it round a bend, the one behind following
       takip|go-after LEADER: walks in the steps of LEADER's walk that starts at the same time, behind it
       ver|give THING OTHER: holds it out half way; OTHER takes it out of its hands (face each other)
       fırlat|throw THING OTHER: throws it to OTHER, who catches it in front of its chest
       tekme|kick BALL OTHER: kicks it along the ground; it stops at OTHER's right foot, under it
       tımar|groom ANIMAL (brushes its flank)   yemle|feed ANIMAL (a palm under its muzzle)
       yedek|lead ANIMAL (by the halter, also as both walk): with a four-legged figure in the clip
       dizgin-salla|shake-reins   dizgin-çek|pull-reins (held for longer when given longer): from
       the driving seat of a cart, to go and to stop
       a BOAT (named tekne, kayık|kayik, sandal, kano, bot, boat, canoe, maybe with a number or _ after):
       no doors, stepped into from a jetty; in BOAT steps
       back out. kürek|paddle [PADDLE] [times]: from the seat, the paddle (bağla PADDLE -> BOAT) in both
       hands, dipped right then left
       Narrower than a leg is long: a motorbike, got on astride, hands on the bars
  sendele|stagger [0.8]   a few steps back, off balance   sıyrıl|evade   leans back out of the way
  kay|slide [(dx,dy,dz)]   down on one hip, feet first, and up again; best after koş
  siper|cover THING   down behind it, out of sight, and stays (, döngü|loop: waits there)
  gözetle|peek THING   out for a look and back   siperden-ateş|cover-fire THING [times]   the same, shooting
       over it, or past its edge with , sol|left  , sağ|right (or where it is too high to see over);
       both begin and end hidden   siperden-çık|leave-cover THING, or kalk in the same klip: up again
       stand about 0.6 from it, facing it; how deep it goes is measured
  yat|prone   flat on its belly, and stays (, döngü|loop)   sürün|crawl [distance]   doğrul gets up from
       it (in a klip of its own: doğrul, yatarken|from-prone)   çömel, döngü   waits crouched
  it|push [distance]   çek|pull [distance]   sinsi|sneak [distance] (, alçak|low: crouched deep)
       sinsi and sürün also take a place to go to, and turn to it: sinsi (-3,0,0), alçak
       from siper, yat and otur the next line may be yürü, koş, öl... at once: no kalk needed
  gerile|back-up [distance]   yanla|strafe [distance] (to its right; sol: left)
  tırman|climb [distance] (up a ladder)   yüz|swim [distance] (breaststroke)
  kulaç|freestyle [distance]   su-bekle|tread (afloat, upright)   dal|dive (x,0,-drop): in from the
       edge, ending flat in the water; then yüz, kulaç or su-bekle with devam; çık THING, devam gets out
  su-altı|underwater [distance]   kenara-tutun|hold-edge   boğul|drown   kurtar|rescue FIGURE [distance]
       tows one that is drowning on its back; stand it right behind the other's head
       go without turning, as the figure faces; with no distance they step on the spot, for a
       game that moves the character itself. These loop; tırman ends standing at that height.
       options: sol|left (other hand or foot), yön=x (the figure's front), tekrar, devam,
       yerinde|in-place (yuvarlan stays where it is, for a game that moves the figure), and
       the parts as in yürü. Feet on the ground stay put. All but öl and otur end standing, so the
       clips join up; write each in its own klip for a game engine.
       vur, savur, savun, sarsıl, selamla, kullan, fırlat, iç, kutla, kucakla, nişan-al and
       ateş started during any other move (yürü, koş, atla, bekle, otur, sinsi...) of the same body are played over it: arms, head and body do the move, the legs carry on.
ready-made characters (one piece with a skeleton, Mixamo and the like):
  figür|figure adam: otomatik|auto     finds the bones by their names; then  adam: yürü  and all
       moves above work (and those below, if it stands on four legs). It faces the way it is
       modelled, its arms come down from any pose, its feet stay level and still.
       If the names do not tell: figür <body bone>: bacaklar=.. .., dizler=.. .. as for parts.
       `kimilti nodes x.glb` says whether a skeleton is recognised. Names with a colon go in
       quotes: \"mixamorig:Head\": döndür y 20
things that hang and swing by themselves (a cape, hair, a tail, ears, a flag), in every clip:
  sarkan|dangle PART PART ... -> PARENT [, sertlik|stiff=0..1] [, rüzgar|wind=(x,y,z)]
       from the top down, each from the one before. They trail behind a run, swing on after a stop
       and stay out of the figure's body; as made is how they hang at rest. 0 is loose cloth, 1 a
       rod; by default it goes by the name (cape, hair, tail, ear). wind: metres a second, in gusts
  sarkan|dangle otomatik|auto   finds a skeleton's bones named for hair, cape, skirt, tail, ears
faces and hands (beside whatever else the figure does; each on its own line, a..b says when):
  göz-kırp|blink [sol|sağ]   every few seconds; over a short a..b once, with one eye a wink
  konuş|talk \"Merhaba, nasılsın?\"   the mouth says it, vowel by vowel, and shuts at commas and
       stops; as long as it takes, or fitted into a..b. Without words it goes on until the end
       , elleriyle|with-hands: the arms go along (anlat|explain does that by itself)
  ifade|face mutlu|happy, kızgın|angry, üzgün|sad, şaşkın|surprised, acı|pain, uyku|asleep
       gülümse|smile. A face also goes along by itself: pain when struck, effort in a blow, eyes shut after öl
  izle|watch THING | FIGURE | (x,y,z)   eyes first, then the head, turn to it and follow it, as far as a
       neck goes; not to what is behind. Over a walk or any other move.
       izle sol|left, sağ|right, yukarı|up, aşağı|down; etraf|around looks one way and the other
  el|hand yumruk|fist, açık|open, işaret|point, kavra|grip, başparmak|thumbs-up, gevşek|relaxed
       [, sol|sağ]   for skeletons with finger bones. Fingers close by themselves round what a hand
       holds, into fists to punch, and hang loose the rest of the time
       A face is made of parts named in the figür line: gözler|eyes=sol sag, kaşlar|brows=sol sag,
       ağız|mouth=agiz (a thin line when shut), çene|jaw=cene; or of the model's own shapes
       (blend shapes: ARKit, VRM, Oculus visemes, or plain names like blink, smile); or has a jaw bone
four-legged figures (horses, wolves...): fore and hind legs in the figür line make one
  figür|figure <body>: ön-bacaklar|front-legs=sol sag, ön-dizler|front-knees=.. ..,
       arka-bacaklar|hind-legs=.. .., arka-dizler|hind-knees=.. .., boyun|neck=.., kafa|head=..,
       kuyruk|tail=..
  yürü|walk, tırıs|trot, koş|run (a gallop): as above, with (dx,dy,dz), yol, basamak=, adım=;
       every foot is planted on the ground under it and the back follows slopes and stairs.
       With no distance: one stride in place that loops, for a game engine.
  bekle|idle  saldır|bite  şahlan|rear  ye|eat  ulu|howl  sarsıl|hit  öl|die  atla|leap [(dx,dy,dz)]
options after commas:  a..b (seconds; or just b = 0..b; a.. = from a on, as long as it takes;
                    default whole length)
  ease: doğrusal|linear  yumuşak|smooth  hızlan|ease-in  yavaşla|ease-out  sek|bounce  aniden|step
  tekrar|repeat (until the end) or tekrar=N    git-gel|pingpong (there and back)
  davula|drums      with --muzik: play the motion once on every drum hit of the song (bass
                    drum, set onto the beat grid), as big as the hit is loud
  coşku|energy      with --muzik: bigger in the song's loud parts (the chorus), about a third
                    of the size in its quiet ones; for zıpla, nabız, salla, titre or git-gel
  devam|sonra|then  start from where the node's previous movement ended (git, yol, yürü,
                    koş, zıpla), instead of from its rest place; it keeps the facing the
                    last movement turned it to, and walks/runs that follow on without a
                    gap change speed smoothly (meeting at their average speed)
  menteşe|pivot=(x,y,z) | merkez|center | (default: the joint with the parent for attached
  parts, else the centre) | alt|bottom | üst|top | köken|origin
  yol/path only: kapalı|closed (loop back to the first point)   dön|face[=axis] (turn to face
  the way it moves; the axis is the node's front, default x, e.g. dön=y or dön=-x)
Points (pivots, look targets) and offsets are written in scene coordinates even for attached
parts; kımıltı converts them into the parent's frame.
Preview through a camera node of the file with --camera <name> (PNG and GIF).
Later motions of the same kind on a node take over from earlier ones; # starts a comment.
Example:
  süre 3
  kapi: döndür z 0 90, 0..1.5, yumuşak, menteşe=(1,0,0)
  pervane: döndür y 360, 0..0.5, tekrar
  top: git (0,0,2), 0..0.6, yavaşla, git-gel, tekrar
  araba: yol (0,0,0) (5,-4,0) (9,0,0) (5,4,0), 0..6, kapalı, dön
  kam: yol (0,0,0) (6,-2,-2) (16,4,-3), 0..6, yumuşak
  kam: bak araba, 0..6";
