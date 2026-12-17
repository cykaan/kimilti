# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 43 files · ~103,102 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 64 file(s) not represented in the graph (top: .glb 26, .kimilti 22, .kpr 7)
- WARNING: 64 of 166 files seen (39%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 905 nodes · 3175 edges · 42 communities (34 shown, 8 thin omitted)
- Extraction: 80% EXTRACTED · 20% INFERRED · 0% AMBIGUOUS · INFERRED: 643 edges (avg confidence: 0.71)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e964646c`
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
- V3
- Curve
- Limbs
- Ease
- make_songs.py
- build.rs
- check_secrets.py
- Performer
- rig.rs
- m_trs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- Going
- Joint
- Pivot
- lang.rs
- wall.rs
- Way
- .total

## God Nodes (most connected - your core abstractions)
1. `V3` - 139 edges
2. `sub()` - 88 edges
3. `m_point()` - 73 edges
4. `Glb` - 66 edges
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
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs

## Import Cycles
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (42 total, 8 thin omitted)

### Community 0 - "V3"
Cohesion: 0.05
Nodes (63): ARROW, part(), add_performers(), floor_of(), around(), bend(), along(), Cord (+55 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (111): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_person_slides_under_a_bar(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_walk_on_the_spot_has_no_seam() (+103 more)

### Community 2 - "Plan"
Cohesion: 0.08
Nodes (22): Foot, Plan, uneven(), BIN_CHUNK, JSON_CHUNK, MAGIC, MAX_BYTES, Prim (+14 more)

### Community 3 - "Kind"
Cohesion: 0.13
Nodes (19): Kind, Act, Beast, Bend, Hop, Limb, Look, Move (+11 more)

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
Cohesion: 0.15
Nodes (5): made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "act.rs"
Cohesion: 0.08
Nodes (23): Action, ACTIONS, DROP, ELBOW, FWD, GRIP, Key, L_ARM (+15 more)

### Community 12 - "beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.19
Nodes (16): Tempo, split_combined(), act_option(), axis(), beats(), fold(), is_vec(), need_tempo() (+8 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "V3"
Cohesion: 0.08
Nodes (71): Leg, active(), add_gaits(), Aim, AimTarget, Node, Point, beast_legs() (+63 more)

### Community 22 - "Curve"
Cohesion: 0.21
Nodes (12): Curve, Gait, Hold, Level, natural_cycles(), place(), ride(), stairs() (+4 more)

### Community 23 - "Limbs"
Cohesion: 0.28
Nodes (6): as_beast(), Beast, BeastDoing, Act, Go, Limbs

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

### Community 28 - "Performer"
Cohesion: 0.21
Nodes (6): Arm, Aside, l(), Performer, Pose, r()

### Community 29 - "rig.rs"
Cohesion: 0.15
Nodes (21): find(), flesh(), Follow, Body, Foot, Turn, HELPERS, joints() (+13 more)

### Community 30 - "m_trs"
Cohesion: 0.37
Nodes (4): about(), Build, Pose, m_trs()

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
Cohesion: 0.15
Nodes (10): Doing, Act, Going, Gait, Going, Hold, Pace, Gallop (+2 more)

### Community 36 - "Joint"
Cohesion: 0.19
Nodes (10): Beast, leg_of(), Joint, Arm, Forearm, Head, Neck, Shin (+2 more)

### Community 37 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 38 - "lang.rs"
Cohesion: 0.21
Nodes (17): find(), arm_guards(), answer_blows(), ANSWERS, Bend, Bone, bring_partners(), join_figures() (+9 more)

### Community 39 - "wall.rs"
Cohesion: 0.17
Nodes (11): EDGE, FOREVER, Hang, Along, Drop, Jump, Stay, HIGH (+3 more)

### Community 40 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

## Knowledge Gaps
- **64 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Leg` (+59 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 236 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `V3`, `tests/anim.rs`, `Plan`, `Going`, `Kind`, `Pivot`, `lang.rs`, `src/beat.rs`, `lang.rs`, `Curve`, `Limbs`, `build.rs`, `Performer`, `rig.rs`, `m_trs`?**
  _High betweenness centrality (0.152) - this node is a cross-community bridge._
- **Are the 106 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 106 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _64 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.0547780887644942 - nodes in this community are weakly interconnected._
- **Why does `sub()` connect `tests/anim.rs` to `V3`, `Plan`, `Going`, `V3`, `Curve`, `Performer`, `rig.rs`, `m_trs`?**
  _High betweenness centrality (0.049) - this node is a cross-community bridge._
- **Are the 17 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 17 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05887752425911356 - nodes in this community are weakly interconnected._