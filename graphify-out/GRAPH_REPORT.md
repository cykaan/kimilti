# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 43 files · ~103,283 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 64 file(s) not represented in the graph (top: .glb 26, .kimilti 22, .kpr 7)
- WARNING: 64 of 166 files seen (39%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 906 nodes · 3173 edges · 43 communities (35 shown, 8 thin omitted)
- Extraction: 80% EXTRACTED · 20% INFERRED · 0% AMBIGUOUS · INFERRED: 641 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2a3dc7de`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- tests/anim.rs
- src/anim.rs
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
- V3
- Curve
- Limbs
- Ease
- make_songs.py
- build.rs
- check_secrets.py
- render.rs
- Action
- m_trs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- Going
- Joint
- Motion
- lang.rs
- wall.rs
- Way
- .total
- Action

## God Nodes (most connected - your core abstractions)
1. `V3` - 139 edges
2. `sub()` - 88 edges
3. `m_point()` - 73 edges
4. `Glb` - 67 edges
5. `M4` - 60 edges
6. `animate()` - 54 edges
7. `scale()` - 52 edges
8. `plan_all()` - 51 edges
9. `m_mul()` - 48 edges
10. `add()` - 46 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (43 total, 8 thin omitted)

### Community 0 - "V3"
Cohesion: 0.06
Nodes (54): ARROW, part(), bend(), along(), Cord, DRAWN, LOOSES, NOCKS (+46 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (110): plan(), animate(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_person_slides_under_a_bar(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_walk_on_the_spot_has_no_seam(), aims_for_as_long_as_told_and_on_the_move() (+102 more)

### Community 2 - "src/anim.rs"
Cohesion: 0.06
Nodes (76): add_gaits(), add_performers(), AimTarget, Node, Point, arm_guards(), beast_legs(), beast_show() (+68 more)

### Community 3 - "Kind"
Cohesion: 0.12
Nodes (16): Bend, Kind, Act, Beast, Bend, Hop, Limb, Look (+8 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (42): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+34 more)

### Community 5 - "Wall"
Cohesion: 0.28
Nodes (3): along(), Wall, wave()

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
Cohesion: 0.10
Nodes (20): DROP, ELBOW, FWD, GRIP, l(), L_ARM, L_FOOT, LEAN (+12 more)

### Community 12 - "beast.rs"
Cohesion: 0.10
Nodes (17): FEET, FORE, FWD, HIND, L_PAW, LOOSE, N, NECK (+9 more)

### Community 13 - "lang.rs"
Cohesion: 0.22
Nodes (17): Tempo, split_combined(), act_option(), axis(), beats(), fold(), is_vec(), need_tempo() (+9 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "V3"
Cohesion: 0.09
Nodes (47): Arm, Aside, Leg, Performer, Pose, about(), active(), Aim (+39 more)

### Community 22 - "Curve"
Cohesion: 0.22
Nodes (12): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+4 more)

### Community 23 - "Limbs"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 24 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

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
Cohesion: 0.21
Nodes (10): Bounds, contact_sheet(), crc32(), Fb, png(), Stage<'a>, Tri, View (+2 more)

### Community 29 - "Action"
Cohesion: 0.22
Nodes (5): Action, ACTIONS, Key, STILL, through()

### Community 30 - "m_trs"
Cohesion: 0.34
Nodes (4): Build, Going, Hold, Pose

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "Going"
Cohesion: 0.31
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 36 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 37 - "Motion"
Cohesion: 0.17
Nodes (13): find(), answer_blows(), bring_partners(), join_figures(), Motion, Pivot, Auto, Bottom (+5 more)

### Community 38 - "lang.rs"
Cohesion: 0.22
Nodes (12): ANSWERS, Bone, Look, LookAt, Node, Point, parse(), parse_with() (+4 more)

### Community 39 - "wall.rs"
Cohesion: 0.17
Nodes (11): EDGE, FOREVER, Hang, Along, Drop, Jump, Stay, HIGH (+3 more)

### Community 40 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 42 - "Action"
Cohesion: 0.25
Nodes (4): Action, ACTIONS, Key, STILL

## Knowledge Gaps
- **64 isolated node(s):** `Close`, `Meet`, `Open`, `Put`, `Shoot` (+59 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 237 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `V3`, `tests/anim.rs`, `src/anim.rs`, `Going`, `Kind`, `Motion`, `lang.rs`, `src/beat.rs`, `lang.rs`, `Curve`, `Limbs`, `build.rs`, `render.rs`, `m_trs`?**
  _High betweenness centrality (0.158) - this node is a cross-community bridge._
- **Are the 106 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 106 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Close`, `Meet`, `Open` to the rest of the system?**
  _64 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.06451033243486073 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `V3`, `tests/anim.rs`, `render.rs`, `V3`?**
  _High betweenness centrality (0.056) - this node is a cross-community bridge._
- **Are the 17 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 17 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.054838709677419356 - nodes in this community are weakly interconnected._