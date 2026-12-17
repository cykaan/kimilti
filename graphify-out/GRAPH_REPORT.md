# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 47 files · ~124,354 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 72 file(s) not represented in the graph (top: .glb 30, .kimilti 26, .kpr 7)
- WARNING: 72 of 182 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1123 nodes · 3969 edges · 48 communities (41 shown, 7 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 862 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cb1a68ee`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- M4
- tests/anim.rs
- src/anim.rs
- Ride
- src/beat.rs
- Wall
- README.md
- with
- with
- credit.rs
- bug.yml
- act.rs
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- Performer
- Ease
- anim/face.rs
- hold.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- act_option
- Action
- rig.rs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- V3
- anim/face.rs
- LookAt
- Chan
- .head
- Follow
- .add_faces
- Kind
- Limbs
- Motion
- build.rs
- parse
- Pivot

## God Nodes (most connected - your core abstractions)
1. `V3` - 163 edges
2. `sub()` - 99 edges
3. `m_point()` - 88 edges
4. `Glb` - 79 edges
5. `M4` - 69 edges
6. `scale()` - 60 edges
7. `animate()` - 59 edges
8. `m_mul()` - 59 edges
9. `add()` - 53 edges
10. `dot()` - 52 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `eyes_then_head_turn_to_what_is_watched()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (48 total, 7 thin omitted)

### Community 0 - "M4"
Cohesion: 0.07
Nodes (57): Leg, about(), face_rotation(), around(), laid(), Shot, heading(), Plan (+49 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (121): plan(), animate(), m_point(), q_angle(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks() (+113 more)

### Community 2 - "src/anim.rs"
Cohesion: 0.07
Nodes (60): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), climb_curve(), expand_act() (+52 more)

### Community 3 - "Ride"
Cohesion: 0.16
Nodes (11): through(), along(), at(), Keys, part(), Phase, Down, Fall (+3 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.09
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 6 - "README.md"
Cohesion: 0.15
Nodes (12): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, A real run, Commands, Install, License, Made in Türkiye (+4 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 9 - "credit.rs"
Cohesion: 0.15
Nodes (5): made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 12 - "beast.rs"
Cohesion: 0.05
Nodes (42): Action, ACTIONS, Beast, Build, Doing, Act, Going, FEET (+34 more)

### Community 13 - "lang.rs"
Cohesion: 0.24
Nodes (17): Tempo, axis(), beats(), is_vec(), need_tempo(), num(), parse(), parse_motion() (+9 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "Performer"
Cohesion: 0.21
Nodes (5): Arm, Aside, part(), Performer, Pose

### Community 22 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (16): around(), EYES, Gaze, Head, NECK, Now, Said, Sight (+8 more)

### Community 24 - "hold.rs"
Cohesion: 0.06
Nodes (32): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, tips(), Doing (+24 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (32): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "act_option"
Cohesion: 0.40
Nodes (4): find(), act_option(), pair(), up_from_the_ground()

### Community 29 - "Action"
Cohesion: 0.17
Nodes (9): Action, ACTIONS, Steps, STILL, Way, Ahead, Back, Side (+1 more)

### Community 30 - "rig.rs"
Cohesion: 0.16
Nodes (27): is_eye(), is_jaw(), skeleton(), animal_leg(), end_of(), FEET, find(), Fingers (+19 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "V3"
Cohesion: 0.08
Nodes (33): active(), Aim, AimTarget, Node, Point, catmull_rom(), Curve, Seg (+25 more)

### Community 36 - "anim/face.rs"
Cohesion: 0.25
Nodes (4): FaceNode, Faces, Morphs, faces_are_known_by_the_names_tools_give_them()

### Community 37 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

### Community 38 - "Chan"
Cohesion: 0.24
Nodes (10): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+2 more)

### Community 39 - ".head"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 40 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 41 - ".add_faces"
Cohesion: 0.17
Nodes (9): Hand, Jaw, JawBone, Plan, script_name(), Span, thin(), blinks() (+1 more)

### Community 43 - "Kind"
Cohesion: 0.12
Nodes (17): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+9 more)

### Community 44 - "Limbs"
Cohesion: 0.23
Nodes (9): Face, as_beast(), Beast, BeastDoing, Act, Go, join_figures(), Limbs (+1 more)

### Community 46 - "Motion"
Cohesion: 0.32
Nodes (11): answer_blows(), ANSWERS, Bend, Bone, bring_partners(), called(), Figure, is_four() (+3 more)

### Community 47 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 48 - "parse"
Cohesion: 0.21
Nodes (14): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+6 more)

### Community 49 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

## Knowledge Gaps
- **86 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Leg` (+81 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 271 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `M4`, `tests/anim.rs`, `src/anim.rs`, `Ride`, `src/beat.rs`, `beast.rs`, `lang.rs`, `Performer`, `anim/face.rs`, `hold.rs`, `src/face.rs`, `rig.rs`, `anim/face.rs`, `LookAt`, `Kind`, `Limbs`, `Motion`, `build.rs`, `parse`, `Pivot`?**
  _High betweenness centrality (0.232) - this node is a cross-community bridge._
- **Are the 122 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 122 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _86 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `M4` be split into smaller, more focused modules?**
  _Cohesion score 0.07167561121049493 - nodes in this community are weakly interconnected._
- **Why does `sub()` connect `tests/anim.rs` to `M4`, `src/anim.rs`, `V3`, `beast.rs`, `Performer`, `hold.rs`, `rig.rs`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 21 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 21 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05472636815920398 - nodes in this community are weakly interconnected._