# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 60 files · ~188,734 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 95 file(s) not represented in the graph (top: .glb 41, .kimilti 35, .kpr 7)
- WARNING: 95 of 227 files seen (42%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1648 nodes · 6143 edges · 73 communities (64 shown, 9 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1341 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4eeaf2b3`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- unpack.rs
- render.rs
- borrow.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- ease
- src/beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- glb.rs
- anim/face.rs
- Going
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- loose.rs
- skin.rs
- borrow/beast.rs
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- Ease
- Kind
- rig.rs
- around.rs
- .at
- .add_faces
- Node
- between.rs
- Doing
- Hang
- Prop
- stance.rs
- parse
- build.rs
- Ride
- fbx.rs
- Curve
- Plan
- Pivot
- Performer
- Joint
- Plan
- Glb
- Motion
- Chan
- Part
- .value
- BeastDoing
- .now
- From
- gif.rs
- .head
- Facing
- Limbs
- act_option
- Follow
- Action

## God Nodes (most connected - your core abstractions)
1. `V3` - 253 edges
2. `sub()` - 150 edges
3. `Glb` - 140 edges
4. `m_point()` - 130 edges
5. `M4` - 109 edges
6. `scale()` - 106 edges
7. `m_mul()` - 86 edges
8. `dot()` - 82 edges
9. `add()` - 81 edges
10. `Q` - 80 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (73 total, 9 thin omitted)

### Community 0 - "V3"
Cohesion: 0.06
Nodes (86): Arm, Leg, Pose, about(), blend(), Feet, heads(), plant() (+78 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "borrow.rs"
Cohesion: 0.15
Nodes (22): along(), Body, Clip, clip_names(), clips(), corners(), Drive, far_end() (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

### Community 5 - "Wall"
Cohesion: 0.17
Nodes (9): along(), EDGE, FOREVER, HIGH, Key, LOW, Pole, Wall (+1 more)

### Community 6 - "README.md"
Cohesion: 0.09
Nodes (20): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes, Kredi / Credit, kımıltı — rehber / full guide (+12 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "ease"
Cohesion: 0.14
Nodes (13): ease(), Carried, Dies, CHANGE, GRAB, IN, OUT, out() (+5 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.14
Nodes (31): Tempo, split_combined(), ANSWERS, Around, axis(), beats(), Bone, Change (+23 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "glb.rs"
Cohesion: 0.16
Nodes (8): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (18): around(), EYES, Faces, Gaze, Head, is_eye(), is_jaw(), Morphs (+10 more)

### Community 24 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.05
Nodes (144): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+136 more)

### Community 29 - "loose.rs"
Cohesion: 0.21
Nodes (8): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, what_swings_is_told_by_whole_words()

### Community 30 - "skin.rs"
Cohesion: 0.11
Nodes (14): file_name(), By, All, Corner, Face, Point, Corner, last() (+6 more)

### Community 31 - "borrow/beast.rs"
Cohesion: 0.15
Nodes (4): Beast, Drive, furthest(), Leg

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.05
Nodes (29): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing (+21 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.07
Nodes (27): ASIDE, DROP, ELBOW, FWD, GRIP, HOVER, Key, l() (+19 more)

### Community 36 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (29): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+21 more)

### Community 39 - "around.rs"
Cohesion: 0.34
Nodes (13): around(), below(), curve(), Local, look(), Made, put(), spot() (+5 more)

### Community 40 - ".at"
Cohesion: 0.25
Nodes (3): Carried, Plan, State

### Community 41 - ".add_faces"
Cohesion: 0.23
Nodes (5): Hand, Span, thin(), blinks(), shut()

### Community 42 - "Node"
Cohesion: 0.17
Nodes (8): by_id(), model(), Node, parse(), pictures(), read(), Scene, Scene<'a>

### Community 43 - "between.rs"
Cohesion: 0.17
Nodes (16): between(), carry(), Gait, Goals, LOOK, moment(), moves(), set() (+8 more)

### Community 44 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 45 - "Hang"
Cohesion: 0.40
Nodes (5): Hang, Along, Drop, Jump, Stay

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - "stance.rs"
Cohesion: 0.12
Nodes (16): Aim, Busy, By, Body, Gun, Hand, EASE, Hand (+8 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "Ride"
Cohesion: 0.16
Nodes (10): through(), at(), Keys, part(), Phase, Down, Fall, On (+2 more)

### Community 51 - "fbx.rs"
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+9 more)

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 53 - "Plan"
Cohesion: 0.22
Nodes (3): Plan, Foot, Plan

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Performer"
Cohesion: 0.22
Nodes (3): Aside, part(), Performer

### Community 56 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - "Plan"
Cohesion: 0.31
Nodes (3): Moves, Plan, Played

### Community 58 - "Glb"
Cohesion: 0.05
Nodes (69): active(), add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards() (+61 more)

### Community 59 - "Motion"
Cohesion: 0.27
Nodes (13): find(), answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), join_figures() (+5 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 64 - ".now"
Cohesion: 0.60
Nodes (5): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".head"
Cohesion: 0.16
Nodes (13): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+5 more)

### Community 68 - "Facing"
Cohesion: 0.50
Nodes (4): Facing, Ahead, Body, Turning

### Community 70 - "act_option"
Cohesion: 0.33
Nodes (5): act_option(), blow(), pair(), part_struck(), usual_answer()

### Community 71 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 72 - "Action"
Cohesion: 0.17
Nodes (9): Action, ACTIONS, Steps, STILL, Way, Ahead, Back, Side (+1 more)

## Knowledge Gaps
- **119 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Leg` (+114 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 353 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `render.rs`, `borrow.rs`, `src/beat.rs`, `ease`, `src/beast.rs`, `lang.rs`, `glb.rs`, `anim/face.rs`, `Going`, `src/face.rs`, `tests/anim.rs`, `loose.rs`, `skin.rs`, `borrow/beast.rs`, `hold.rs`, `Kind`, `rig.rs`, `around.rs`, `Node`, `between.rs`, `stance.rs`, `parse`, `build.rs`, `Curve`, `Plan`, `Pivot`, `Performer`, `Glb`, `Motion`, `BeastDoing`, `.head`, `Limbs`?**
  _High betweenness centrality (0.205) - this node is a cross-community bridge._
- **Are the 210 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 210 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _119 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.06375192604006163 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `V3`, `unpack.rs`, `render.rs`, `borrow.rs`, `src/beat.rs`, `ease`, `glb.rs`, `anim/face.rs`, `tests/anim.rs`, `skin.rs`, `borrow/beast.rs`, `rig.rs`, `around.rs`, `.add_faces`, `Node`, `between.rs`, `stance.rs`, `fbx.rs`, `.head`?**
  _High betweenness centrality (0.115) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07676767676767676 - nodes in this community are weakly interconnected._