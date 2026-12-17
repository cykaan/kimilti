# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 45 files · ~108,068 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 66 file(s) not represented in the graph (top: .glb 27, .kimilti 23, .kpr 7)
- WARNING: 66 of 171 files seen (39%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 953 nodes · 3392 edges · 41 communities (32 shown, 9 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 718 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `65da207a`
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
- V3
- Phase
- through
- make_songs.py
- build.rs
- check_secrets.py
- render.rs
- Action
- Kind
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- Motion
- Ease
- Limbs
- Pivot
- Aside
- Way

## God Nodes (most connected - your core abstractions)
1. `V3` - 143 edges
2. `sub()` - 92 edges
3. `m_point()` - 81 edges
4. `Glb` - 69 edges
5. `M4` - 65 edges
6. `m_mul()` - 55 edges
7. `scale()` - 55 edges
8. `animate()` - 53 edges
9. `plan_all()` - 51 edges
10. `add()` - 49 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `close()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (41 total, 9 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.06
Nodes (32): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Shot, Doing (+24 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (111): plan(), animate(), m_point(), q_angle(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_person_slides_under_a_bar(), a_stick_swings_with_the_hand_and_a_ball_flies() (+103 more)

### Community 2 - "src/anim.rs"
Cohesion: 0.06
Nodes (71): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+63 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "Wall"
Cohesion: 0.14
Nodes (13): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+5 more)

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
Cohesion: 0.17
Nodes (24): Tempo, split_combined(), act_option(), ANSWERS, axis(), beats(), Bone, fold() (+16 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "M4"
Cohesion: 0.08
Nodes (54): Arm, Leg, Performer, Pose, about(), face_rotation(), around(), bend() (+46 more)

### Community 22 - "V3"
Cohesion: 0.07
Nodes (31): active(), Aim, AimTarget, Node, Point, Curve, Seg, shake() (+23 more)

### Community 23 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 24 - "through"
Cohesion: 0.60
Nodes (4): through(), along(), at(), Keys

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "render.rs"
Cohesion: 0.19
Nodes (13): Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage (+5 more)

### Community 29 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 30 - "Kind"
Cohesion: 0.13
Nodes (20): Kind, Act, Beast, Bend, Hop, Limb, Look, Move (+12 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "Motion"
Cohesion: 0.35
Nodes (9): find(), answer_blows(), Bend, bring_partners(), join_figures(), mind_the_saddle(), Motion, riding() (+1 more)

### Community 36 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 37 - "Limbs"
Cohesion: 0.28
Nodes (6): as_beast(), Beast, BeastDoing, Act, Go, Limbs

### Community 38 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 40 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

## Knowledge Gaps
- **68 isolated node(s):** `Beast`, `Node`, `Close`, `Meet`, `Open` (+63 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 242 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `tests/anim.rs`, `src/anim.rs`, `Motion`, `src/beat.rs`, `Limbs`, `Pivot`, `Aside`, `beast.rs`, `lang.rs`, `M4`, `through`, `build.rs`, `render.rs`, `Kind`?**
  _High betweenness centrality (0.152) - this node is a cross-community bridge._
- **Are the 110 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 110 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Close` to the rest of the system?**
  _68 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hold.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0613107822410148 - nodes in this community are weakly interconnected._
- **Why does `sub()` connect `tests/anim.rs` to `src/anim.rs`, `beast.rs`, `M4`, `V3`, `render.rs`?**
  _High betweenness centrality (0.049) - this node is a cross-community bridge._
- **Are the 20 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 20 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06050912968146075 - nodes in this community are weakly interconnected._