# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 51 files · ~138,667 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 76 file(s) not represented in the graph (top: .glb 33, .kimilti 27, .kpr 7)
- WARNING: 76 of 191 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1236 nodes · 4293 edges · 59 communities (51 shown, 8 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 948 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e06eb42b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- src/anim.rs
- tests/anim.rs
- render.rs
- unpack.rs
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
- M4
- anim/face.rs
- scale
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- gif.rs
- rig.rs
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- Q
- Kind
- Chan
- Joint
- V3
- .add_faces
- Curve
- .held_at
- Plan
- wall.rs
- Motion
- Ease
- parse
- build.rs
- Ride
- Limbs
- Action
- bow.rs
- Pivot
- Way
- Phase
- .total
- Follow

## God Nodes (most connected - your core abstractions)
1. `V3` - 175 edges
2. `sub()` - 104 edges
3. `m_point()` - 94 edges
4. `Glb` - 91 edges
5. `M4` - 72 edges
6. `scale()` - 66 edges
7. `m_mul()` - 62 edges
8. `animate()` - 61 edges
9. `add()` - 56 edges
10. `dot()` - 56 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `previews_show_the_colours_a_model_wears()` --calls--> `part()`  [INFERRED]
  tests/anim.rs → src/unpack.rs
- `aims_for_as_long_as_told_and_on_the_move()` --calls--> `plain()`  [INFERRED]
  tests/anim.rs → src/unpack.rs
- `carries_while_walking_and_drinks_while_sitting()` --calls--> `plain()`  [INFERRED]
  tests/anim.rs → src/unpack.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (59 total, 8 thin omitted)

### Community 0 - "src/anim.rs"
Cohesion: 0.08
Nodes (66): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), beast_legs() (+58 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (127): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+119 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (38): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+30 more)

### Community 3 - "unpack.rs"
Cohesion: 0.15
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (42): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+34 more)

### Community 5 - "Wall"
Cohesion: 0.28
Nodes (3): along(), Wall, wave()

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
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.19
Nodes (25): Tempo, side(), act_option(), ANSWERS, axis(), beats(), Bone, Dangle (+17 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "M4"
Cohesion: 0.20
Nodes (11): about(), Mounted, Plan, smooth(), Swing, Pose, place(), M4 (+3 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): EYES, Gaze, Hand, Head, NECK, Now, Said, Sight (+8 more)

### Community 24 - "scale"
Cohesion: 0.19
Nodes (15): Dodge, drawer(), handle(), Hinge, OPEN, bone_weights(), add(), cross() (+7 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (32): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.20
Nodes (7): Arm, Aside, Leg, part(), Performer, Pose, q_mul()

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - "rig.rs"
Cohesion: 0.18
Nodes (26): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), Fingers, FINGERS (+18 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.05
Nodes (29): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+21 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "Q"
Cohesion: 0.16
Nodes (12): active(), face_rotation(), back(), Rod, len(), m_decompose(), M_ID, Q (+4 more)

### Community 37 - "Kind"
Cohesion: 0.11
Nodes (22): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+14 more)

### Community 38 - "Chan"
Cohesion: 0.14
Nodes (14): FaceNode, Faces, Morphs, Chan, Blink, Jaw, Mood, Open (+6 more)

### Community 39 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 40 - "V3"
Cohesion: 0.17
Nodes (12): Seg, shake(), Show, Beast, Person, walk_offset(), Leg, lerp() (+4 more)

### Community 41 - ".add_faces"
Cohesion: 0.15
Nodes (15): around(), Part, Brow, Eye, EyeBone, Finger, Head, Jaw (+7 more)

### Community 42 - "Curve"
Cohesion: 0.19
Nodes (12): Curve, FINE, Gait, Hold, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 43 - ".held_at"
Cohesion: 0.24
Nodes (8): around(), laid(), Plan, Shot, mix(), turn_to(), mul(), q_rot()

### Community 44 - "Plan"
Cohesion: 0.20
Nodes (5): Foot, Cord, Plan, uneven(), Link

### Community 45 - "wall.rs"
Cohesion: 0.17
Nodes (11): EDGE, FOREVER, Hang, Along, Drop, Jump, Stay, HIGH (+3 more)

### Community 46 - "Motion"
Cohesion: 0.36
Nodes (9): answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), mind_the_saddle(), Motion (+1 more)

### Community 47 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 48 - "parse"
Cohesion: 0.24
Nodes (12): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), Watch (+4 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.25
Nodes (5): through(), at(), Keys, part(), Ride

### Community 51 - "Limbs"
Cohesion: 0.27
Nodes (7): as_beast(), Beast, Go, join_figures(), Limbs, talk_with_hands(), up_from_the_ground()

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

### Community 56 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 58 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

## Knowledge Gaps
- **89 isolated node(s):** `Beast`, `Node`, `Gallop`, `Trot`, `Walk` (+84 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 300 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `src/anim.rs`, `tests/anim.rs`, `render.rs`, `src/beat.rs`, `Build`, `beast.rs`, `lang.rs`, `M4`, `anim/face.rs`, `scale`, `src/face.rs`, `Performer`, `rig.rs`, `hold.rs`, `Q`, `Kind`, `Chan`, `.add_faces`, `Curve`, `.held_at`, `Plan`, `Motion`, `parse`, `build.rs`, `Limbs`, `bow.rs`, `Pivot`?**
  _High betweenness centrality (0.191) - this node is a cross-community bridge._
- **Are the 133 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 133 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Gallop` to the rest of the system?**
  _89 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `src/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07957559681697612 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `tests/anim.rs`, `render.rs`, `unpack.rs`, `Q`, `V3`, `.add_faces`, `Plan`, `scale`, `rig.rs`?**
  _High betweenness centrality (0.088) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05229981286319314 - nodes in this community are weakly interconnected._