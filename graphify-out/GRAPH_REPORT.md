# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 42 files · ~97,299 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 60 file(s) not represented in the graph (top: .glb 24, .kimilti 20, .kpr 7)
- WARNING: 60 of 159 files seen (38%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 869 nodes · 2962 edges · 39 communities (31 shown, 8 thin omitted)
- Extraction: 81% EXTRACTED · 19% INFERRED · 0% AMBIGUOUS · INFERRED: 553 edges (avg confidence: 0.71)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `eab05586`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- tests/anim.rs
- Plan
- Kind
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
- src/anim.rs
- V3
- Act
- Ease
- make_songs.py
- build.rs
- check_secrets.py
- Action
- rig.rs
- .joint
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- Pace
- Joint
- Pivot
- Bend

## God Nodes (most connected - your core abstractions)
1. `V3` - 130 edges
2. `sub()` - 81 edges
3. `m_point()` - 65 edges
4. `Glb` - 61 edges
5. `M4` - 54 edges
6. `plan_all()` - 50 edges
7. `scale()` - 50 edges
8. `animate()` - 49 edges
9. `m_mul()` - 44 edges
10. `add()` - 43 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (39 total, 8 thin omitted)

### Community 0 - "V3"
Cohesion: 0.06
Nodes (64): Arm, Aside, Leg, part(), Performer, Pose, about(), around() (+56 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (105): plan(), animate(), m_point(), mul(), sub(), a_person_slides_under_a_bar(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_walk_on_the_spot_has_no_seam() (+97 more)

### Community 2 - "Plan"
Cohesion: 0.19
Nodes (13): Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage (+5 more)

### Community 3 - "Kind"
Cohesion: 0.12
Nodes (22): Kind, Act, Beast, Bend, Hop, Limb, Look, Move (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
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
Cohesion: 0.07
Nodes (30): Action, ACTIONS, DROP, ELBOW, FWD, GRIP, Key, l() (+22 more)

### Community 12 - "beast.rs"
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "lang.rs"
Cohesion: 0.22
Nodes (22): Tempo, act_option(), ANSWERS, axis(), beats(), Bone, fold(), is_vec() (+14 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.09
Nodes (52): add_gaits(), add_performers(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve(), expand_act() (+44 more)

### Community 22 - "V3"
Cohesion: 0.08
Nodes (33): active(), Aim, AimTarget, Node, Point, Curve, face_rotation(), Seg (+25 more)

### Community 23 - "Act"
Cohesion: 0.18
Nodes (15): find(), Plan, drawer(), Act, answer_blows(), as_beast(), Beast, BeastDoing (+7 more)

### Community 24 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Action"
Cohesion: 0.25
Nodes (5): through(), Action, ACTIONS, Key, STILL

### Community 29 - "rig.rs"
Cohesion: 0.15
Nodes (21): find(), flesh(), Follow, Body, Foot, Turn, HELPERS, joints() (+13 more)

### Community 30 - ".joint"
Cohesion: 0.32
Nodes (5): Beast, Doing, Act, Going, leg_of()

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 36 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 37 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

## Knowledge Gaps
- **63 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Leg` (+58 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 234 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `V3`, `tests/anim.rs`, `Plan`, `Kind`, `src/beat.rs`, `Pivot`, `Bend`, `beast.rs`, `lang.rs`, `src/anim.rs`, `Act`, `rig.rs`?**
  _High betweenness centrality (0.152) - this node is a cross-community bridge._
- **Are the 97 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 97 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _63 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.05693736889421636 - nodes in this community are weakly interconnected._
- **Why does `sub()` connect `tests/anim.rs` to `V3`, `Plan`, `src/anim.rs`, `V3`, `rig.rs`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.061857163552078806 - nodes in this community are weakly interconnected._