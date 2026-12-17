# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 52 files · ~145,322 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 78 file(s) not represented in the graph (top: .glb 34, .kimilti 28, .kpr 7)
- WARNING: 78 of 195 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1288 nodes · 4572 edges · 57 communities (49 shown, 8 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 956 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5623101c`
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
- m_point
- gif.rs
- Joint
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- loose.rs
- Kind
- Chan
- borrow.rs
- V3
- .add_faces
- FaceNode
- Mouth
- lib.rs
- LookAt
- Motion
- Ease
- parse
- build.rs
- Ride
- Limbs
- Action
- through
- Pivot
- Way
- Phase

## God Nodes (most connected - your core abstractions)
1. `V3` - 185 edges
2. `sub()` - 113 edges
3. `Glb` - 99 edges
4. `m_point()` - 98 edges
5. `M4` - 78 edges
6. `scale()` - 72 edges
7. `animate()` - 65 edges
8. `m_mul()` - 65 edges
9. `dot()` - 58 edges
10. `m_inverse()` - 58 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `draws_a_bow_and_shoots()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs
- `rides_gets_on_and_off_and_falls()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs
- `cubes()` --references--> `V3`  [INFERRED]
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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (57 total, 8 thin omitted)

### Community 0 - "Glb"
Cohesion: 0.07
Nodes (62): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), climb_curve(), expand_act() (+54 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (126): plan(), animate(), q_angle(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+118 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (38): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+30 more)

### Community 3 - "unpack.rs"
Cohesion: 0.15
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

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
Cohesion: 0.12
Nodes (37): is_eye(), is_jaw(), skeleton(), animal_leg(), end_of(), FEET, find(), find_among() (+29 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "lang.rs"
Cohesion: 0.22
Nodes (25): Tempo, act_option(), ANSWERS, axis(), beats(), Dangle, fold(), is_vec() (+17 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Curve"
Cohesion: 0.19
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (17): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+9 more)

### Community 24 - "Build"
Cohesion: 0.19
Nodes (8): Build, Gait, Going, Hold, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "m_point"
Cohesion: 0.06
Nodes (60): Arm, Aside, Leg, part(), Performer, Pose, about(), along() (+52 more)

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.05
Nodes (32): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Shot, Doing (+24 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "loose.rs"
Cohesion: 0.12
Nodes (13): Plan, DRAWN, DT, Loose, most_of(), named_end(), Plan, Rod (+5 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (19): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+11 more)

### Community 38 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 39 - "borrow.rs"
Cohesion: 0.24
Nodes (12): Clip, clip_names(), clips(), files(), Keys, lend(), Lent, Moves (+4 more)

### Community 40 - "V3"
Cohesion: 0.12
Nodes (17): active(), Aim, AimTarget, Node, Point, catmull_rom(), Seg, shake() (+9 more)

### Community 41 - ".add_faces"
Cohesion: 0.28
Nodes (5): Jaw, JawBone, Plan, script_name(), thin()

### Community 42 - "FaceNode"
Cohesion: 0.15
Nodes (10): FaceNode, Faces, Morphs, Part, Brow, Eye, EyeBone, Finger (+2 more)

### Community 43 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 44 - "lib.rs"
Cohesion: 0.21
Nodes (11): Report, Song, clips(), follow_energy(), follow_hits(), grown(), ISO_VIEW, liveliness() (+3 more)

### Community 45 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

### Community 46 - "Motion"
Cohesion: 0.36
Nodes (11): answer_blows(), bring_partners(), called(), Figure, is_four(), join_figures(), mind_the_saddle(), Motion (+3 more)

### Community 47 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 48 - "parse"
Cohesion: 0.22
Nodes (13): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+5 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 51 - "Limbs"
Cohesion: 0.21
Nodes (8): Face, as_beast(), Beast, BeastDoing, Act, Go, Limbs, Walk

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

### Community 56 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

## Knowledge Gaps
- **90 isolated node(s):** `Body`, `Foot`, `Turn`, `Arm`, `Leg` (+85 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 298 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Glb`, `tests/anim.rs`, `render.rs`, `rig.rs`, `lang.rs`, `Curve`, `anim/face.rs`, `Build`, `src/face.rs`, `m_point`, `hold.rs`, `loose.rs`, `Kind`, `FaceNode`, `lib.rs`, `LookAt`, `parse`, `build.rs`, `Limbs`, `through`, `Pivot`?**
  _High betweenness centrality (0.179) - this node is a cross-community bridge._
- **Are the 143 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 143 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Body`, `Foot`, `Turn` to the rest of the system?**
  _90 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Glb` be split into smaller, more focused modules?**
  _Cohesion score 0.0708998380754106 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `tests/anim.rs`, `render.rs`, `unpack.rs`, `borrow.rs`, `V3`, `.add_faces`, `rig.rs`, `m_point`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.050359712230215826 - nodes in this community are weakly interconnected._