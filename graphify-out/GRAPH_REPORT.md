# Graph Report - kimilti  (2026-12-16)

## Corpus Check
- 38 files · ~80,793 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 48 file(s) not represented in the graph (top: .glb 18, .kimilti 14, .kpr 7)
- WARNING: 48 of 137 files seen (35%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 780 nodes · 2517 edges · 31 communities (24 shown, 7 thin omitted)
- Extraction: 83% EXTRACTED · 17% INFERRED · 0% AMBIGUOUS · INFERRED: 418 edges (avg confidence: 0.71)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4395bf7f`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- tests/anim.rs
- Plan
- lang.rs
- src/beat.rs
- Build
- README.md
- with
- with
- credit.rs
- bug.yml
- act.rs
- beast.rs
- Joint
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- src/anim.rs
- Curve
- V3
- make_songs.py
- check_secrets.py
- rig.rs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası

## God Nodes (most connected - your core abstractions)
1. `V3` - 118 edges
2. `sub()` - 62 edges
3. `plan()` - 56 edges
4. `Glb` - 56 edges
5. `M4` - 49 edges
6. `m_point()` - 49 edges
7. `animate()` - 40 edges
8. `m_mul()` - 39 edges
9. `scale()` - 39 edges
10. `Q` - 36 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `climb_errors_and_warnings()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (31 total, 7 thin omitted)

### Community 0 - "V3"
Cohesion: 0.09
Nodes (54): Arm, Leg, Performer, Pose, about(), face_rotation(), around(), bend() (+46 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (95): catmull_rom(), animate(), m_point(), mul(), sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_walk_on_the_spot_has_no_seam(), aims_for_as_long_as_told_and_on_the_move() (+87 more)

### Community 2 - "Plan"
Cohesion: 0.19
Nodes (13): Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage (+5 more)

### Community 3 - "lang.rs"
Cohesion: 0.06
Nodes (61): Tempo, nanos(), run_forma(), split_combined(), act_option(), as_beast(), axis(), Beast (+53 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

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
Cohesion: 0.06
Nodes (31): Action, ACTIONS, DROP, ELBOW, FWD, GRIP, Key, l() (+23 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.08
Nodes (57): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, beast_legs(), beast_show() (+49 more)

### Community 22 - "Curve"
Cohesion: 0.18
Nodes (13): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+5 more)

### Community 24 - "V3"
Cohesion: 0.09
Nodes (18): active(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve (+10 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 29 - "rig.rs"
Cohesion: 0.18
Nodes (17): find(), Follow, Body, Foot, Turn, HELPERS, joints(), Limb (+9 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

## Knowledge Gaps
- **54 isolated node(s):** `Beast`, `Node`, `Linear`, `Smooth`, `In` (+49 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 216 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `tests/anim.rs`, `Plan`, `lang.rs`, `src/beat.rs`, `Build`, `beast.rs`, `src/anim.rs`, `Curve`, `V3`, `rig.rs`?**
  _High betweenness centrality (0.140) - this node is a cross-community bridge._
- **Are the 85 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 85 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Linear` to the rest of the system?**
  _54 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.09306930693069307 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `V3`, `tests/anim.rs`, `Plan`, `rig.rs`?**
  _High betweenness centrality (0.056) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05683865683865684 - nodes in this community are weakly interconnected._