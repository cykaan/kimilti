# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 57 files · ~170,122 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 87 file(s) not represented in the graph (top: .glb 37, .kimilti 31, .kpr 7)
- WARNING: 87 of 212 files seen (41%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1514 nodes · 5526 edges · 72 communities (64 shown, 8 thin omitted)
- Extraction: 80% EXTRACTED · 20% INFERRED · 0% AMBIGUOUS · INFERRED: 1130 edges (avg confidence: 0.72)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `63bc246d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Q
- unpack.rs
- render.rs
- skin.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- scale
- src/beast.rs
- parse_motion
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- m_mul
- anim/face.rs
- m_dir
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- .held_at
- Act
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- .watch
- Kind
- rig.rs
- plan_all
- loose.rs
- Part
- Node
- about
- Ease
- .play_beast
- Prop
- .at
- parse
- build.rs
- Ride
- fbx.rs
- M4
- parse_with
- Pivot
- Performer
- Joint
- Glb
- src/anim.rs
- Motion
- Chan
- .value
- Doing
- q_axis_angle
- LookAt
- borrow.rs
- gif.rs
- Plan
- .clips
- Action
- AimTarget
- Follow

## God Nodes (most connected - your core abstractions)
1. `V3` - 222 edges
2. `sub()` - 132 edges
3. `Glb` - 128 edges
4. `m_point()` - 115 edges
5. `M4` - 97 edges
6. `scale()` - 89 edges
7. `m_mul()` - 79 edges
8. `animate()` - 74 edges
9. `Q` - 72 edges
10. `dot()` - 71 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `beast_show()` --calls--> `middle()`  [INFERRED]
  src/anim.rs → tests/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (72 total, 8 thin omitted)

### Community 0 - "Q"
Cohesion: 0.13
Nodes (27): blend(), back(), FaceNode, around(), laid(), mix(), Dodge, turn_to() (+19 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (35): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+27 more)

### Community 3 - "skin.rs"
Cohesion: 0.11
Nodes (14): file_name(), By, All, Corner, Face, Point, Corner, last() (+6 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (47): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+39 more)

### Community 5 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 6 - "README.md"
Cohesion: 0.12
Nodes (14): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, Checklist, What this changes, A real run, Commands, Install (+6 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "scale"
Cohesion: 0.21
Nodes (16): Leg, reach(), frame_turn(), knee(), face_rotation(), Hinge, cut(), bone_weights() (+8 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.05
Nodes (47): Curve, Action, ACTIONS, Beast, Build, Doing, Act, Going (+39 more)

### Community 13 - "parse_motion"
Cohesion: 0.17
Nodes (19): Tempo, act_option(), axis(), beats(), is_vec(), Hop, Move, Rotate (+11 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_mul"
Cohesion: 0.35
Nodes (5): Plan, Plan, rest_world(), m_inverse(), m_mul()

### Community 23 - "anim/face.rs"
Cohesion: 0.12
Nodes (15): around(), EYES, Faces, Gaze, Hand, Head, Morphs, NECK (+7 more)

### Community 24 - "m_dir"
Cohesion: 0.25
Nodes (5): heading(), Plan, size(), Plan, m_dir()

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (32): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.05
Nodes (139): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+131 more)

### Community 29 - ".held_at"
Cohesion: 0.12
Nodes (10): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, Plan, REACHES (+2 more)

### Community 30 - "Act"
Cohesion: 0.27
Nodes (9): bend(), doing(), is_blade(), Size, drawer(), handle(), OPEN, thing() (+1 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.09
Nodes (13): End, Flight, Hand, Hold, Meet, PUT, smooth(), Blade (+5 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.07
Nodes (28): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+20 more)

### Community 36 - ".watch"
Cohesion: 0.28
Nodes (7): is_eye(), is_jaw(), Sight, Around, Node, Point, Way

### Community 37 - "Kind"
Cohesion: 0.11
Nodes (20): as_beast(), Beast, BeastDoing, Act, Go, face_side(), Kind, Act (+12 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (31): Limbs, skeleton(), animal_leg(), end_of(), FEET, find(), find_among(), find_lender() (+23 more)

### Community 39 - "plan_all"
Cohesion: 0.27
Nodes (21): arm_guards(), climb_curve(), expand_act(), expand_beast(), expand_walk(), face_partners(), find_node(), front_of() (+13 more)

### Community 40 - "loose.rs"
Cohesion: 0.16
Nodes (11): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+3 more)

### Community 41 - "Part"
Cohesion: 0.15
Nodes (13): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+5 more)

### Community 42 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 43 - "about"
Cohesion: 0.16
Nodes (28): about(), around(), below(), curve(), Local, look(), Made, put() (+20 more)

### Community 44 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 45 - ".play_beast"
Cohesion: 0.14
Nodes (7): Beast, Drive, flat(), furthest(), Leg, mean(), Source

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - ".at"
Cohesion: 0.15
Nodes (8): active(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve

### Community 48 - "parse"
Cohesion: 0.22
Nodes (13): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+5 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.17
Nodes (10): through(), at(), Keys, part(), Phase, Down, Fall, On (+2 more)

### Community 51 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 52 - "M4"
Cohesion: 0.22
Nodes (6): Plan, Mounted, Plan, Skin, M4, M_ID

### Community 53 - "parse_with"
Cohesion: 0.18
Nodes (13): files(), Around, Change, Dangle, parse(), parse_around(), parse_change(), parse_dangle() (+5 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Performer"
Cohesion: 0.23
Nodes (5): Arm, Aside, part(), Performer, Pose

### Community 56 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 57 - "Glb"
Cohesion: 0.11
Nodes (9): is(), BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData (+1 more)

### Community 58 - "src/anim.rs"
Cohesion: 0.15
Nodes (20): add_performers(), beast_legs(), beast_show(), corners(), box_through(), catmull_rom(), face_wall(), floor_of() (+12 more)

### Community 59 - "Motion"
Cohesion: 0.23
Nodes (15): answer_blows(), ANSWERS, Bend, Bone, bring_partners(), called(), Figure, is_four() (+7 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 62 - "Doing"
Cohesion: 0.22
Nodes (9): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+1 more)

### Community 63 - "q_axis_angle"
Cohesion: 0.47
Nodes (3): leg_of(), Pose, q_axis_angle()

### Community 64 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

### Community 65 - "borrow.rs"
Cohesion: 0.11
Nodes (26): along(), Body, Clip, clip_names(), clips(), Drive, far_end(), Keys (+18 more)

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 69 - "Plan"
Cohesion: 0.18
Nodes (5): add_gaits(), Plan, Plan, Track, uneven()

### Community 71 - ".clips"
Cohesion: 0.31
Nodes (3): model(), read(), Scene<'a>

### Community 72 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 80 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 81 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

## Knowledge Gaps
- **99 isolated node(s):** `Beast`, `Node`, `Plan`, `Take`, `Put` (+94 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 323 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `Q` to `render.rs`, `skin.rs`, `src/beat.rs`, `scale`, `src/beast.rs`, `parse_motion`, `m_mul`, `anim/face.rs`, `m_dir`, `src/face.rs`, `tests/anim.rs`, `.held_at`, `Act`, `hold.rs`, `.watch`, `Kind`, `rig.rs`, `plan_all`, `loose.rs`, `Part`, `Node`, `about`, `.play_beast`, `.at`, `parse`, `fbx.rs`, `M4`, `parse_with`, `Pivot`, `Performer`, `Glb`, `src/anim.rs`, `Motion`, `q_axis_angle`, `LookAt`, `borrow.rs`, `.clips`, `AimTarget`?**
  _High betweenness centrality (0.204) - this node is a cross-community bridge._
- **Are the 180 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 180 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Plan` to the rest of the system?**
  _99 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Q` be split into smaller, more focused modules?**
  _Cohesion score 0.12979591836734694 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `Q`, `unpack.rs`, `render.rs`, `skin.rs`, `src/beat.rs`, `scale`, `m_mul`, `m_dir`, `tests/anim.rs`, `.held_at`, `Act`, `.watch`, `rig.rs`, `plan_all`, `Part`, `about`, `.play_beast`, `fbx.rs`, `M4`, `src/anim.rs`, `borrow.rs`, `Plan`, `.clips`?**
  _High betweenness centrality (0.086) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08163265306122448 - nodes in this community are weakly interconnected._