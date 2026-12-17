# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 47 files · ~120,550 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 70 file(s) not represented in the graph (top: .glb 29, .kimilti 25, .kpr 7)
- WARNING: 70 of 179 files seen (39%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1088 nodes · 3827 edges · 46 communities (38 shown, 8 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 793 edges (avg confidence: 0.72)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `edbd9c69`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- hold.rs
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
- .at
- Phase
- through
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
- Joint
- Follow
- Doing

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
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs

## Import Cycles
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
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (46 total, 8 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.06
Nodes (29): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, tips(), Doing (+21 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (122): plan(), animate(), m_point(), q_angle(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks() (+114 more)

### Community 2 - "src/anim.rs"
Cohesion: 0.07
Nodes (64): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), beast_legs() (+56 more)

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
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "lang.rs"
Cohesion: 0.05
Nodes (72): Tempo, nanos(), run_forma(), split_combined(), act_option(), answer_blows(), ANSWERS, as_beast() (+64 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "M4"
Cohesion: 0.07
Nodes (56): Arm, Aside, Leg, part(), Performer, Pose, about(), Hand (+48 more)

### Community 22 - ".at"
Cohesion: 0.09
Nodes (19): active(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve (+11 more)

### Community 23 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 24 - "through"
Cohesion: 0.60
Nodes (4): through(), along(), at(), Keys

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "render.rs"
Cohesion: 0.14
Nodes (16): Foot, Plan, Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb (+8 more)

### Community 29 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 30 - "rig.rs"
Cohesion: 0.18
Nodes (25): is_jaw(), skeleton(), animal_leg(), end_of(), FEET, find(), Fingers, FINGERS (+17 more)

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
Cohesion: 0.19
Nodes (13): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+5 more)

### Community 36 - "anim/face.rs"
Cohesion: 0.15
Nodes (10): FaceNode, Faces, Head, Morphs, Now, Said, script_name(), thin() (+2 more)

### Community 37 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 38 - "Chan"
Cohesion: 0.14
Nodes (17): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+9 more)

### Community 39 - ".head"
Cohesion: 0.19
Nodes (13): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+5 more)

### Community 40 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 41 - ".add_faces"
Cohesion: 0.29
Nodes (3): Plan, Span, blinks()

### Community 42 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 43 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 44 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 45 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

## Knowledge Gaps
- **82 isolated node(s):** `Beast`, `Node`, `Eye`, `Brow`, `Mouth` (+77 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 264 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `M4` to `hold.rs`, `tests/anim.rs`, `src/anim.rs`, `Curve`, `anim/face.rs`, `Build`, `src/beat.rs`, `.head`, `beast.rs`, `lang.rs`, `.at`, `through`, `src/face.rs`, `render.rs`, `rig.rs`?**
  _High betweenness centrality (0.189) - this node is a cross-community bridge._
- **Are the 119 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 119 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Eye` to the rest of the system?**
  _82 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hold.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0595959595959596 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `tests/anim.rs`, `.head`, `.add_faces`, `M4`, `render.rs`, `rig.rs`?**
  _High betweenness centrality (0.048) - this node is a cross-community bridge._
- **Are the 20 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 20 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05291970802919708 - nodes in this community are weakly interconnected._