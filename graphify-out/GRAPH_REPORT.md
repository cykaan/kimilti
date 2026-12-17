# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 50 files · ~135,504 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 74 file(s) not represented in the graph (top: .glb 31, .kimilti 27, .kpr 7)
- WARNING: 74 of 188 files seen (39%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1202 nodes · 4202 edges · 53 communities (44 shown, 9 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 941 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d9676cab`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- src/anim.rs
- tests/anim.rs
- render.rs
- Link
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- Build
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- Ease
- anim/face.rs
- V3
- make_songs.py
- src/face.rs
- check_secrets.py
- loose.rs
- gif.rs
- rig.rs
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- Curve
- .total
- Chan
- LookAt
- .moved_at
- .add_faces
- Curve
- Kind
- Motion
- build.rs
- parse
- Pivot
- Ride
- Action
- Way
- Phase
- through

## God Nodes (most connected - your core abstractions)
1. `V3` - 175 edges
2. `sub()` - 103 edges
3. `m_point()` - 93 edges
4. `Glb` - 83 edges
5. `M4` - 72 edges
6. `scale()` - 65 edges
7. `m_mul()` - 62 edges
8. `animate()` - 61 edges
9. `m_inverse()` - 56 edges
10. `add()` - 56 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `Played` --references--> `M4`  [INFERRED]
  tests/anim.rs → src/math.rs
- `replay()` --references--> `M4`  [INFERRED]
  tests/anim.rs → src/math.rs
- `world_after()` --references--> `M4`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (53 total, 9 thin omitted)

### Community 0 - "src/anim.rs"
Cohesion: 0.07
Nodes (75): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), climb_curve(), expand_act() (+67 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (121): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+113 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (40): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+32 more)

### Community 3 - "Link"
Cohesion: 0.25
Nodes (5): Follow, Body, Foot, Turn, Link

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (42): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+34 more)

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

### Community 11 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 12 - "beast.rs"
Cohesion: 0.08
Nodes (24): Action, ACTIONS, Doing, Act, Going, FEET, FORE, FWD (+16 more)

### Community 13 - "lang.rs"
Cohesion: 0.20
Nodes (22): Tempo, act_option(), axis(), beats(), Dangle, fold(), is_vec(), need_tempo() (+14 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.12
Nodes (14): around(), EYES, Faces, Gaze, Hand, Head, Morphs, NECK (+6 more)

### Community 24 - "V3"
Cohesion: 0.06
Nodes (48): Arm, Aside, Leg, part(), Performer, Pose, about(), FaceNode (+40 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (33): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+25 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "loose.rs"
Cohesion: 0.18
Nodes (9): DRAWN, DT, Loose, named_end(), Side, Solid, SUB, Swung (+1 more)

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - "rig.rs"
Cohesion: 0.17
Nodes (27): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), Fingers, FINGERS (+19 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (31): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing, Close (+23 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "Curve"
Cohesion: 0.32
Nodes (9): catmull_rom(), Curve, straight(), FINE, Level, natural_cycles(), stairs(), steepest() (+1 more)

### Community 38 - "Chan"
Cohesion: 0.20
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 39 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

### Community 40 - ".moved_at"
Cohesion: 0.17
Nodes (15): active(), Aim, AimTarget, Node, Point, Seg, shake(), walk_offset() (+7 more)

### Community 41 - ".add_faces"
Cohesion: 0.12
Nodes (18): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+10 more)

### Community 42 - "Curve"
Cohesion: 0.20
Nodes (7): Gait, Hold, Leg, place(), ride(), Stride, swing()

### Community 43 - "Kind"
Cohesion: 0.12
Nodes (17): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+9 more)

### Community 46 - "Motion"
Cohesion: 0.16
Nodes (19): answer_blows(), ANSWERS, as_beast(), Beast, BeastDoing, Act, Go, Bend (+11 more)

### Community 47 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 48 - "parse"
Cohesion: 0.22
Nodes (13): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+5 more)

### Community 49 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 57 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 58 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 59 - "through"
Cohesion: 0.60
Nodes (4): through(), along(), at(), Keys

## Knowledge Gaps
- **89 isolated node(s):** `Repeat`, `Clamp`, `Mirror`, `Plan`, `Gallop` (+84 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 296 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `.moved_at` to `src/anim.rs`, `tests/anim.rs`, `render.rs`, `Link`, `src/beat.rs`, `Build`, `lang.rs`, `V3`, `src/face.rs`, `loose.rs`, `rig.rs`, `hold.rs`, `Curve`, `LookAt`, `.add_faces`, `Curve`, `Kind`, `Motion`, `build.rs`, `parse`, `Pivot`, `through`?**
  _High betweenness centrality (0.257) - this node is a cross-community bridge._
- **Are the 133 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 133 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Repeat`, `Clamp`, `Mirror` to the rest of the system?**
  _89 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `src/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07317574511819117 - nodes in this community are weakly interconnected._
- **Why does `Ease` connect `Ease` to `src/anim.rs`, `.moved_at`, `Motion`?**
  _High betweenness centrality (0.042) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05516860143725815 - nodes in this community are weakly interconnected._