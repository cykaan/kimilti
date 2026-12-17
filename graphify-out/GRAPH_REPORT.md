# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 53 files · ~149,710 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 80 file(s) not represented in the graph (top: .glb 34, .kimilti 28, .kpr 7)
- WARNING: 80 of 198 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1351 nodes · 4755 edges · 60 communities (50 shown, 10 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 981 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1c5787cc`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Glb
- tests/anim.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- rig.rs
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- Curve
- anim/face.rs
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- V3
- gif.rs
- .act
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- loose.rs
- Kind
- Chan
- borrow.rs
- fbx.rs
- .add_faces
- m_inverse
- M4
- add
- .arrow_at
- Motion
- Ease
- parse
- build.rs
- Ride
- BeastDoing
- Action
- bow.rs
- Pivot
- Way
- .saddle
- Joint
- Aside
- Follow

## God Nodes (most connected - your core abstractions)
1. `V3` - 190 edges
2. `sub()` - 115 edges
3. `Glb` - 104 edges
4. `m_point()` - 98 edges
5. `M4` - 79 edges
6. `scale()` - 74 edges
7. `m_mul()` - 67 edges
8. `animate()` - 62 edges
9. `m_inverse()` - 59 edges
10. `dot()` - 59 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `draws_a_bow_and_shoots()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (60 total, 10 thin omitted)

### Community 0 - "Glb"
Cohesion: 0.07
Nodes (64): active(), add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards() (+56 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (135): plan(), animate(), m_point(), q_angle(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks() (+127 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (41): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+33 more)

### Community 3 - "unpack.rs"
Cohesion: 0.15
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (46): files(), Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend() (+38 more)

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

### Community 11 - "rig.rs"
Cohesion: 0.17
Nodes (28): is_eye(), is_jaw(), Limbs, animal_leg(), end_of(), FEET, find(), find_among() (+20 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.15
Nodes (23): Tempo, split_combined(), act_option(), axis(), beats(), Dangle, fold(), is_vec() (+15 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Curve"
Cohesion: 0.19
Nodes (12): Curve, FINE, Gait, Hold, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (17): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+9 more)

### Community 24 - "Build"
Cohesion: 0.23
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (32): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "V3"
Cohesion: 0.16
Nodes (30): frame_turn(), knee(), face_rotation(), around(), laid(), mix(), Dodge, handle() (+22 more)

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - ".act"
Cohesion: 0.23
Nodes (6): Beast, Doing, Act, Going, leg_of(), Pose

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (26): Cord, Doing, Close, doing(), Meet, Open, Put, Shoot (+18 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.08
Nodes (23): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+15 more)

### Community 36 - "loose.rs"
Cohesion: 0.21
Nodes (9): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, usual() (+1 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (24): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+16 more)

### Community 38 - "Chan"
Cohesion: 0.13
Nodes (14): FaceNode, Faces, Morphs, Chan, Blink, Jaw, Mood, Open (+6 more)

### Community 39 - "borrow.rs"
Cohesion: 0.12
Nodes (21): along(), back(), Body, Clip, clip_names(), clips(), Drive, ease() (+13 more)

### Community 40 - "fbx.rs"
Cohesion: 0.08
Nodes (27): BINARY, BROKEN, Bytes, Bytes<'a>, Curve, DEPTH, Moves, Node (+19 more)

### Community 41 - ".add_faces"
Cohesion: 0.17
Nodes (12): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+4 more)

### Community 42 - "m_inverse"
Cohesion: 0.18
Nodes (10): tips(), heading(), Plan, Plan, Size, Plan, Plan, Act (+2 more)

### Community 43 - "M4"
Cohesion: 0.16
Nodes (16): about(), back(), most_of(), Plan, Rod, Solid, place(), Placing (+8 more)

### Community 44 - "add"
Cohesion: 0.25
Nodes (5): Arm, Leg, Performer, Pose, add()

### Community 46 - "Motion"
Cohesion: 0.23
Nodes (15): answer_blows(), ANSWERS, Bend, Bone, bring_partners(), called(), Figure, is_four() (+7 more)

### Community 47 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 48 - "parse"
Cohesion: 0.21
Nodes (14): Face, FaceDoing, Blink, Hand, Mood, Talk, Watch, parse() (+6 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "Ride"
Cohesion: 0.17
Nodes (10): through(), at(), Keys, part(), Phase, Down, Fall, On (+2 more)

### Community 51 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 53 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 57 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 59 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

## Knowledge Gaps
- **94 isolated node(s):** `Int`, `Stay`, `Jump`, `Line`, `Plan` (+89 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 310 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Glb`, `tests/anim.rs`, `render.rs`, `src/beat.rs`, `rig.rs`, `beast.rs`, `lang.rs`, `Curve`, `anim/face.rs`, `Build`, `src/face.rs`, `.act`, `hold.rs`, `act.rs`, `loose.rs`, `Kind`, `Chan`, `borrow.rs`, `fbx.rs`, `.add_faces`, `m_inverse`, `M4`, `add`, `.arrow_at`, `Motion`, `parse`, `build.rs`, `BeastDoing`, `bow.rs`, `Pivot`, `.saddle`, `Aside`?**
  _High betweenness centrality (0.164) - this node is a cross-community bridge._
- **Are the 148 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 148 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Int`, `Stay`, `Jump` to the rest of the system?**
  _94 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Glb` be split into smaller, more focused modules?**
  _Cohesion score 0.06628056628056628 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `tests/anim.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `borrow.rs`, `fbx.rs`, `.add_faces`, `m_inverse`, `M4`, `rig.rs`, `V3`?**
  _High betweenness centrality (0.116) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0512045347189419 - nodes in this community are weakly interconnected._