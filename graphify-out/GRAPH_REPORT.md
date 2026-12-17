# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 48 files · ~129,497 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 74 file(s) not represented in the graph (top: .glb 31, .kimilti 27, .kpr 7)
- WARNING: 74 of 186 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1152 nodes · 4100 edges · 61 communities (51 shown, 10 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 912 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c0097fac`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- src/anim.rs
- tests/anim.rs
- render.rs
- Curve
- src/beat.rs
- Wall
- README.md
- with
- with
- credit.rs
- bug.yml
- Plan
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- V3
- Ease
- anim/face.rs
- hold.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- loose.rs
- .held_at
- rig.rs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- act.rs
- m_mul
- Mouth
- Chan
- Build
- Show
- .add_faces
- parse_motion
- Kind
- Limbs
- .total
- Motion
- build.rs
- parse
- Pivot
- Ride
- .saddle
- Action
- Doing
- Joint
- Beast
- bow.rs
- Way
- Phase
- through
- LookAt

## God Nodes (most connected - your core abstractions)
1. `V3` - 172 edges
2. `sub()` - 103 edges
3. `m_point()` - 93 edges
4. `Glb` - 83 edges
5. `M4` - 72 edges
6. `scale()` - 63 edges
7. `m_mul()` - 62 edges
8. `animate()` - 61 edges
9. `add()` - 56 edges
10. `m_inverse()` - 55 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (61 total, 10 thin omitted)

### Community 0 - "src/anim.rs"
Cohesion: 0.09
Nodes (58): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+50 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (123): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+115 more)

### Community 2 - "render.rs"
Cohesion: 0.09
Nodes (20): BIN_CHUNK, JSON_CHUNK, MAGIC, MAX_BYTES, Prim, SkinData, u32_at(), animated_gif() (+12 more)

### Community 3 - "Curve"
Cohesion: 0.20
Nodes (13): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+5 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (42): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+34 more)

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

### Community 11 - "Plan"
Cohesion: 0.12
Nodes (5): Foot, Cord, Plan, uneven(), Link

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.26
Nodes (16): Tempo, ANSWERS, beats(), Bone, Dangle, fold(), need_tempo(), parse() (+8 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "V3"
Cohesion: 0.08
Nodes (46): Arm, Aside, Leg, part(), Performer, Pose, active(), Aim (+38 more)

### Community 22 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): around(), EYES, Gaze, Head, NECK, Now, Said, Sight (+8 more)

### Community 24 - "hold.rs"
Cohesion: 0.09
Nodes (13): Hand, Hold, Meet, Plan, Plan, PUT, smooth(), Blade (+5 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "loose.rs"
Cohesion: 0.15
Nodes (11): DRAWN, DT, Loose, named_end(), Rod, Side, Solid, SUB (+3 more)

### Community 29 - ".held_at"
Cohesion: 0.33
Nodes (8): around(), laid(), Plan, Shot, mix(), mul(), q_lerp(), q_norm()

### Community 30 - "rig.rs"
Cohesion: 0.15
Nodes (29): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), Fingers, FINGERS (+21 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "m_mul"
Cohesion: 0.29
Nodes (6): about(), Pose, m_decompose(), m_mul(), m_trs(), world()

### Community 37 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 38 - "Chan"
Cohesion: 0.14
Nodes (13): Faces, Morphs, Chan, Blink, Jaw, Mood, Open, Press (+5 more)

### Community 39 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 40 - "Show"
Cohesion: 0.22
Nodes (7): End, Flight, Show, Beast, Person, M4, M_ID

### Community 41 - ".add_faces"
Cohesion: 0.16
Nodes (12): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+4 more)

### Community 42 - "parse_motion"
Cohesion: 0.35
Nodes (9): act_option(), axis(), is_vec(), num(), pair(), parse_motion(), scale_value(), vec3() (+1 more)

### Community 43 - "Kind"
Cohesion: 0.12
Nodes (17): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+9 more)

### Community 44 - "Limbs"
Cohesion: 0.21
Nodes (10): script_name(), as_beast(), Beast, BeastDoing, Act, Go, join_figures(), Limbs (+2 more)

### Community 46 - "Motion"
Cohesion: 0.33
Nodes (8): answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), mind_the_saddle(), riding()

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

### Community 53 - "Doing"
Cohesion: 0.22
Nodes (9): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+1 more)

### Community 54 - "Joint"
Cohesion: 0.22
Nodes (9): leg_of(), Joint, Arm, Forearm, Head, Neck, Shin, Tail (+1 more)

### Community 55 - "Beast"
Cohesion: 0.29
Nodes (4): Beast, Doing, Act, Going

### Community 56 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 57 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 58 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 59 - "through"
Cohesion: 0.83
Nodes (3): through(), at(), Keys

### Community 60 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

## Knowledge Gaps
- **86 isolated node(s):** `Take`, `Put`, `Throw`, `Open`, `Close` (+81 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 281 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `src/anim.rs`, `tests/anim.rs`, `render.rs`, `Curve`, `src/beat.rs`, `Plan`, `beast.rs`, `lang.rs`, `anim/face.rs`, `hold.rs`, `src/face.rs`, `loose.rs`, `.held_at`, `rig.rs`, `m_mul`, `Build`, `Show`, `.add_faces`, `parse_motion`, `Kind`, `Limbs`, `Motion`, `build.rs`, `parse`, `Pivot`, `.saddle`, `bow.rs`, `LookAt`?**
  _High betweenness centrality (0.244) - this node is a cross-community bridge._
- **Are the 130 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 130 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Take`, `Put`, `Throw` to the rest of the system?**
  _86 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `src/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09493302271403611 - nodes in this community are weakly interconnected._
- **Why does `m_point()` connect `tests/anim.rs` to `src/anim.rs`, `render.rs`, `Curve`, `m_mul`, `Build`, `Show`, `Plan`, `.saddle`, `V3`, `hold.rs`, `.held_at`, `rig.rs`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.054480059240452766 - nodes in this community are weakly interconnected._