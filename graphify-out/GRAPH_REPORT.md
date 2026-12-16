# Graph Report - kimilti  (2026-12-16)

## Corpus Check
- 37 files · ~69,139 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 44 file(s) not represented in the graph (top: .glb 16, .kimilti 12, .kpr 7)
- WARNING: 44 of 130 files seen (34%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 703 nodes · 2113 edges · 36 communities (28 shown, 8 thin omitted)
- Extraction: 88% EXTRACTED · 12% INFERRED · 0% AMBIGUOUS · INFERRED: 257 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `34d788be`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- tests/anim.rs
- Plan
- lang.rs
- src/beat.rs
- rig.rs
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
- glb.rs
- Ease
- Leg
- make_songs.py
- Build
- check_secrets.py
- .total
- Curve
- Action
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- Doing

## God Nodes (most connected - your core abstractions)
1. `V3` - 103 edges
2. `plan()` - 55 edges
3. `Glb` - 49 edges
4. `sub()` - 44 edges
5. `M4` - 38 edges
6. `animate()` - 34 edges
7. `m_point()` - 34 edges
8. `Node` - 33 edges
9. `cubes()` - 32 edges
10. `scale()` - 32 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `climb_errors_and_warnings()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `figure_line_names_the_parts_once()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (36 total, 8 thin omitted)

### Community 0 - "V3"
Cohesion: 0.09
Nodes (45): Arm, Leg, Performer, Pose, about(), active(), face_rotation(), Seg (+37 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.07
Nodes (74): animate(), m_point(), mul(), q_rot(), sub(), aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), attach_errors_and_validity() (+66 more)

### Community 2 - "Plan"
Cohesion: 0.22
Nodes (11): animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage<'a>, Tri (+3 more)

### Community 3 - "lang.rs"
Cohesion: 0.06
Nodes (61): find(), Tempo, nanos(), run_forma(), split_combined(), act_option(), as_beast(), axis() (+53 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "rig.rs"
Cohesion: 0.18
Nodes (17): find(), Follow, Body, Foot, Turn, HELPERS, joints(), Limb (+9 more)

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
Cohesion: 0.06
Nodes (28): Action, ACTIONS, DROP, ELBOW, FWD, Key, L_ARM, L_FOOT (+20 more)

### Community 12 - "beast.rs"
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.13
Nodes (46): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, beast_legs(), beast_show() (+38 more)

### Community 22 - "glb.rs"
Cohesion: 0.17
Nodes (7): BIN_CHUNK, JSON_CHUNK, MAGIC, MAX_BYTES, Prim, SkinData, u32_at()

### Community 23 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 24 - "Leg"
Cohesion: 0.23
Nodes (6): Gait, Hold, Leg, ride(), Stride, swing()

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 29 - "Curve"
Cohesion: 0.54
Nodes (7): Curve, FINE, Level, natural_cycles(), stairs(), steepest(), tread()

### Community 30 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

## Knowledge Gaps
- **51 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Leg` (+46 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 207 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `tests/anim.rs`, `Plan`, `lang.rs`, `src/beat.rs`, `rig.rs`, `beast.rs`, `src/anim.rs`, `glb.rs`, `Leg`, `Build`, `Curve`?**
  _High betweenness centrality (0.137) - this node is a cross-community bridge._
- **Are the 70 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 70 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _51 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.09193054136874361 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `V3`, `tests/anim.rs`, `Plan`, `rig.rs`, `glb.rs`?**
  _High betweenness centrality (0.056) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `plan()` (e.g. with `.at()` and `.joint()`) actually correct?**
  _`plan()` has 10 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.067926455566905 - nodes in this community are weakly interconnected._