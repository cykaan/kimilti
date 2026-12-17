# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 47 files · ~120,575 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 70 file(s) not represented in the graph (top: .glb 29, .kimilti 25, .kpr 7)
- WARNING: 70 of 179 files seen (39%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1090 nodes · 3812 edges · 52 communities (43 shown, 9 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 818 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `6ff6bab5`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- m_point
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
- M4
- Ease
- Phase
- bow.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- render.rs
- Action
- rig.rs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- Curve
- anim/face.rs
- Build
- Chan
- .head
- Way
- .add_faces
- Action
- Kind
- Limbs
- Doing
- Motion
- build.rs
- FaceDoing
- Pivot
- .total
- Mouth

## God Nodes (most connected - your core abstractions)
1. `V3` - 158 edges
2. `sub()` - 98 edges
3. `m_point()` - 85 edges
4. `Glb` - 76 edges
5. `M4` - 69 edges
6. `animate()` - 60 edges
7. `scale()` - 59 edges
8. `m_mul()` - 58 edges
9. `add()` - 52 edges
10. `plan_all()` - 51 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (52 total, 9 thin omitted)

### Community 0 - "m_point"
Cohesion: 0.06
Nodes (51): bend(), Cord, Plan, Shot, tips(), Doing, Close, doing() (+43 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (118): plan(), animate(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar(), a_stick_swings_with_the_hand_and_a_ball_flies() (+110 more)

### Community 2 - "src/anim.rs"
Cohesion: 0.06
Nodes (58): add_gaits(), add_performers(), AimTarget, Node, Point, arm_guards(), beast_legs(), beast_show() (+50 more)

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
Cohesion: 0.16
Nodes (5): made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 12 - "beast.rs"
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "lang.rs"
Cohesion: 0.21
Nodes (22): Tempo, act_option(), ANSWERS, axis(), beats(), Bone, fold(), is_vec() (+14 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "M4"
Cohesion: 0.07
Nodes (54): Arm, Aside, Leg, part(), Performer, Pose, about(), active() (+46 more)

### Community 22 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 23 - "Phase"
Cohesion: 0.28
Nodes (8): through(), at(), Keys, Phase, Down, Fall, On, Up

### Community 24 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "render.rs"
Cohesion: 0.18
Nodes (14): Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Shape (+6 more)

### Community 29 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 30 - "rig.rs"
Cohesion: 0.14
Nodes (29): skeleton(), animal_leg(), end_of(), FEET, find(), Fingers, FINGERS, fingers() (+21 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "Curve"
Cohesion: 0.20
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 36 - "anim/face.rs"
Cohesion: 0.16
Nodes (8): FaceNode, Faces, Hand, Head, Morphs, Now, Said, faces_are_known_by_the_names_tools_give_them()

### Community 37 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 38 - "Chan"
Cohesion: 0.24
Nodes (10): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+2 more)

### Community 39 - ".head"
Cohesion: 0.22
Nodes (9): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+1 more)

### Community 40 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 41 - ".add_faces"
Cohesion: 0.33
Nodes (3): Plan, Span, thin()

### Community 42 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 43 - "Kind"
Cohesion: 0.11
Nodes (22): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+14 more)

### Community 44 - "Limbs"
Cohesion: 0.23
Nodes (9): Face, as_beast(), Beast, BeastDoing, Act, Go, join_figures(), Limbs (+1 more)

### Community 45 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 46 - "Motion"
Cohesion: 0.36
Nodes (9): answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), mind_the_saddle(), Motion (+1 more)

### Community 47 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 48 - "FaceDoing"
Cohesion: 0.33
Nodes (7): FaceDoing, Blink, Hand, Mood, Talk, parse(), side()

### Community 49 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 51 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

## Knowledge Gaps
- **82 isolated node(s):** `Eye`, `Brow`, `Mouth`, `Head`, `Finger` (+77 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 267 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `M4` to `m_point`, `tests/anim.rs`, `src/anim.rs`, `Curve`, `anim/face.rs`, `Build`, `src/beat.rs`, `Kind`, `beast.rs`, `Limbs`, `lang.rs`, `Motion`, `build.rs`, `Pivot`, `bow.rs`, `src/face.rs`, `render.rs`, `rig.rs`?**
  _High betweenness centrality (0.243) - this node is a cross-community bridge._
- **Are the 119 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 119 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Eye`, `Brow`, `Mouth` to the rest of the system?**
  _82 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `m_point` be split into smaller, more focused modules?**
  _Cohesion score 0.06036745406824147 - nodes in this community are weakly interconnected._
- **Why does `Kind` connect `Kind` to `m_point`, `tests/anim.rs`, `src/anim.rs`, `src/beat.rs`, `Limbs`, `lang.rs`, `Motion`, `build.rs`, `M4`, `rig.rs`?**
  _High betweenness centrality (0.042) - this node is a cross-community bridge._
- **Are the 20 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 20 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.054740608228980324 - nodes in this community are weakly interconnected._