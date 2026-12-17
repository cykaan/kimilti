# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 55 files · ~161,185 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 83 file(s) not represented in the graph (top: .glb 35, .kimilti 29, .kpr 7)
- WARNING: 83 of 204 files seen (41%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1459 nodes · 5195 edges · 69 communities (57 shown, 12 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1082 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4bffcf40`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Glb
- Act
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- scale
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
- tests/anim.rs
- m_inverse
- Joint
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- loose.rs
- Kind
- dot
- rest_world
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
- M4
- Action
- through
- Pivot
- Way
- By
- Show
- Plan
- BeastDoing
- Chan
- rig.rs
- .swept
- Phase
- .value
- .total
- Doing
- .arrow_at

## God Nodes (most connected - your core abstractions)
1. `V3` - 208 edges
2. `Glb` - 123 edges
3. `sub()` - 123 edges
4. `m_point()` - 105 edges
5. `M4` - 90 edges
6. `scale()` - 83 edges
7. `m_mul()` - 70 edges
8. `m_inverse()` - 65 edges
9. `dot()` - 65 edges
10. `animate()` - 65 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `draws_a_bow_and_shoots()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs
- `rides_gets_on_and_off_and_falls()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/rig.rs
- `eyes_then_head_turn_to_what_is_watched()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/rig.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (69 total, 12 thin omitted)

### Community 0 - "Glb"
Cohesion: 0.06
Nodes (58): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), corners(), climb_curve(), expand_act() (+50 more)

### Community 1 - "Act"
Cohesion: 0.25
Nodes (8): bend(), doing(), is_blade(), Plan, Plan, thing(), Node, Act

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (35): halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges(), Pixels (+27 more)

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

### Community 11 - "scale"
Cohesion: 0.21
Nodes (10): Dodge, drawer(), handle(), Hinge, OPEN, Plan, Plan, m_dir() (+2 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.20
Nodes (25): Tempo, side(), act_option(), ANSWERS, axis(), beats(), Bone, Dangle (+17 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Curve"
Cohesion: 0.22
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.08
Nodes (21): around(), EYES, FaceNode, Faces, Gaze, Head, is_jaw(), Morphs (+13 more)

### Community 24 - "Build"
Cohesion: 0.22
Nodes (8): Build, Gait, Going, Hold, Pace, Gallop, Trot, Walk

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
Nodes (132): plan(), animate(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar(), a_stick_swings_with_the_hand_and_a_ball_flies() (+124 more)

### Community 29 - "m_inverse"
Cohesion: 0.35
Nodes (3): Plan, Size, m_inverse()

### Community 30 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.11
Nodes (11): Hand, Hold, Meet, PUT, smooth(), Blade, DODGES, Swing (+3 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "loose.rs"
Cohesion: 0.16
Nodes (11): back(), DRAWN, DT, Loose, most_of(), named_end(), Side, SUB (+3 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (24): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+16 more)

### Community 38 - "dot"
Cohesion: 0.05
Nodes (59): Arm, Aside, Leg, part(), Performer, Pose, along(), back() (+51 more)

### Community 39 - "rest_world"
Cohesion: 0.33
Nodes (9): box_through(), thin(), face_wall(), size(), local_matrix(), Rod, Solid, own_bounds() (+1 more)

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
Cohesion: 0.21
Nodes (12): answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), join_figures(), mind_the_saddle() (+4 more)

### Community 47 - "V3"
Cohesion: 0.15
Nodes (16): active(), Aim, AimTarget, Node, Point, catmull_rom(), Seg, shake() (+8 more)

### Community 48 - "parse"
Cohesion: 0.24
Nodes (12): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), Watch (+4 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 51 - "M4"
Cohesion: 0.16
Nodes (16): about(), worlds(), around(), laid(), End, Flight, mix(), Pose (+8 more)

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 53 - "through"
Cohesion: 0.60
Nodes (4): through(), along(), at(), Keys

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 56 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 57 - "Show"
Cohesion: 0.29
Nodes (3): Show, Beast, Person

### Community 59 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 60 - "Chan"
Cohesion: 0.24
Nodes (10): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+2 more)

### Community 61 - "rig.rs"
Cohesion: 0.15
Nodes (34): far_end(), pivot(), way_to(), is_eye(), Limbs, animal_leg(), end_of(), FEET (+26 more)

### Community 62 - ".swept"
Cohesion: 0.29
Nodes (4): heading(), Mounted, Plan, m_point()

### Community 64 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 69 - "Doing"
Cohesion: 0.22
Nodes (9): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+1 more)

### Community 70 - ".arrow_at"
Cohesion: 0.12
Nodes (9): ARROW, Cord, DRAWN, LOOSES, NOCKS, Plan, REACHES, Shot (+1 more)

## Knowledge Gaps
- **98 isolated node(s):** `Body`, `Turn`, `Foot`, `Leg`, `Arm` (+93 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 321 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Glb`, `Act`, `render.rs`, `src/beat.rs`, `scale`, `lang.rs`, `Curve`, `anim/face.rs`, `Build`, `src/face.rs`, `tests/anim.rs`, `m_inverse`, `hold.rs`, `loose.rs`, `Kind`, `dot`, `rest_world`, `.add_faces`, `Node`, `fbx.rs`, `skin.rs`, `Motion`, `parse`, `M4`, `through`, `Pivot`, `BeastDoing`, `rig.rs`, `.swept`, `.arrow_at`?**
  _High betweenness centrality (0.194) - this node is a cross-community bridge._
- **Are the 166 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 166 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Body`, `Turn`, `Foot` to the rest of the system?**
  _98 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Glb` be split into smaller, more focused modules?**
  _Cohesion score 0.055385660890248045 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `Act`, `render.rs`, `unpack.rs`, `src/beat.rs`, `dot`, `rest_world`, `.arrow_at`, `.add_faces`, `Node`, `scale`, `fbx.rs`, `skin.rs`, `V3`, `m_inverse`, `M4`, `tests/anim.rs`, `rig.rs`, `.swept`?**
  _High betweenness centrality (0.145) - this node is a cross-community bridge._
- **Are the 28 inferred relationships involving `Glb` (e.g. with `.add_faces()` and `.can()`) actually correct?**
  _`Glb` has 28 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08313725490196078 - nodes in this community are weakly interconnected._