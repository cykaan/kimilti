# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 55 files · ~161,781 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 83 file(s) not represented in the graph (top: .glb 35, .kimilti 29, .kpr 7)
- WARNING: 83 of 204 files seen (41%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1461 nodes · 5184 edges · 55 communities (46 shown, 9 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1081 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `8bca42d3`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Glb
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- M4
- src/beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- anim/face.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- Kind
- borrow.rs
- Prop
- .add_faces
- Node
- fbx.rs
- Ease
- skin.rs
- Motion
- V3
- parse
- build.rs
- Ride
- Action
- Pivot
- Performer
- By
- Limbs
- Chan
- rig.rs
- .value
- gif.rs
- Link

## God Nodes (most connected - your core abstractions)
1. `V3` - 208 edges
2. `sub()` - 124 edges
3. `Glb` - 123 edges
4. `m_point()` - 105 edges
5. `M4` - 90 edges
6. `scale()` - 83 edges
7. `m_mul()` - 70 edges
8. `dot()` - 66 edges
9. `animate()` - 65 edges
10. `m_inverse()` - 65 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `draws_a_bow_and_shoots()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs
- `rides_gets_on_and_off_and_falls()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs
- `beast_show()` --calls--> `middle()`  [INFERRED]
  src/anim.rs → tests/anim.rs
- `Played` --references--> `M4`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (55 total, 9 thin omitted)

### Community 0 - "Glb"
Cohesion: 0.07
Nodes (59): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+51 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "unpack.rs"
Cohesion: 0.16
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (50): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+42 more)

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

### Community 11 - "M4"
Cohesion: 0.06
Nodes (62): Leg, along(), back(), flat(), Source, Drive, ease(), frame_turn() (+54 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.05
Nodes (43): Action, ACTIONS, Beast, Build, Doing, Act, Going, FEET (+35 more)

### Community 13 - "lang.rs"
Cohesion: 0.18
Nodes (25): Tempo, side(), act_option(), ANSWERS, axis(), beats(), Bone, Dangle (+17 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 23 - "anim/face.rs"
Cohesion: 0.10
Nodes (18): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+10 more)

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
Nodes (133): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+125 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.05
Nodes (32): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, tips(), Doing (+24 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.07
Nodes (28): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+20 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (24): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+16 more)

### Community 38 - "borrow.rs"
Cohesion: 0.08
Nodes (27): Beast, Drive, furthest(), Leg, mean(), Body, Clip, clip_names() (+19 more)

### Community 40 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 41 - ".add_faces"
Cohesion: 0.16
Nodes (12): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+4 more)

### Community 42 - "Node"
Cohesion: 0.20
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 43 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 44 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 45 - "skin.rs"
Cohesion: 0.15
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 46 - "Motion"
Cohesion: 0.23
Nodes (12): answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), join_figures(), mind_the_saddle() (+4 more)

### Community 47 - "V3"
Cohesion: 0.05
Nodes (43): active(), Aim, AimTarget, Node, Point, Plan, Curve, DRAWN (+35 more)

### Community 48 - "parse"
Cohesion: 0.24
Nodes (12): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), Watch (+4 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.16
Nodes (11): through(), along(), at(), Keys, part(), Phase, Down, Fall (+3 more)

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Performer"
Cohesion: 0.22
Nodes (6): Arm, Aside, part(), Performer, Pose, about()

### Community 56 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 59 - "Limbs"
Cohesion: 0.33
Nodes (7): Act, as_beast(), Beast, BeastDoing, Act, Go, Limbs

### Community 60 - "Chan"
Cohesion: 0.13
Nodes (14): FaceNode, Faces, Morphs, Chan, Blink, Jaw, Mood, Open (+6 more)

### Community 61 - "rig.rs"
Cohesion: 0.16
Nodes (32): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), find_among(), find_lender() (+24 more)

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 68 - "Link"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

## Knowledge Gaps
- **98 isolated node(s):** `Beast`, `Node`, `Leg`, `Plan`, `Point` (+93 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 320 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Glb`, `render.rs`, `src/beat.rs`, `M4`, `src/beast.rs`, `lang.rs`, `anim/face.rs`, `src/face.rs`, `tests/anim.rs`, `hold.rs`, `Kind`, `borrow.rs`, `.add_faces`, `Node`, `fbx.rs`, `skin.rs`, `Motion`, `parse`, `Ride`, `Pivot`, `Performer`, `Limbs`, `Chan`, `rig.rs`?**
  _High betweenness centrality (0.231) - this node is a cross-community bridge._
- **Are the 166 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 166 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Leg` to the rest of the system?**
  _98 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Glb` be split into smaller, more focused modules?**
  _Cohesion score 0.06655546288573812 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `borrow.rs`, `.add_faces`, `Node`, `M4`, `fbx.rs`, `skin.rs`, `tests/anim.rs`, `rig.rs`?**
  _High betweenness centrality (0.094) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08081632653061224 - nodes in this community are weakly interconnected._