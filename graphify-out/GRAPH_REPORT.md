# Graph Report - kimilti  (2026-12-16)

## Corpus Check
- 37 files · ~65,989 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 42 file(s) not represented in the graph (top: .glb 15, .kimilti 11, .kpr 7)
- WARNING: 42 of 126 files seen (33%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 685 nodes · 2051 edges · 26 communities (20 shown, 6 thin omitted)
- Extraction: 88% EXTRACTED · 12% INFERRED · 0% AMBIGUOUS · INFERRED: 248 edges (avg confidence: 0.67)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9e4e0974`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- tests/anim.rs
- Plan
- lang.rs
- src/beat.rs
- Follow
- make_songs.py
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
- Ease
- Leg
- Build
- .at

## God Nodes (most connected - your core abstractions)
1. `V3` - 101 edges
2. `plan()` - 54 edges
3. `Glb` - 47 edges
4. `sub()` - 40 edges
5. `M4` - 38 edges
6. `animate()` - 35 edges
7. `m_point()` - 33 edges
8. `Node` - 32 edges
9. `Kind` - 32 edges
10. `cubes()` - 32 edges

## Surprising Connections (you probably didn't know these)
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `climb_errors_and_warnings()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `figure_line_names_the_parts_once()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (26 total, 6 thin omitted)

### Community 0 - "V3"
Cohesion: 0.11
Nodes (50): Arm, Leg, Performer, Pose, about(), face_rotation(), Pose, place() (+42 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.07
Nodes (68): animate(), m_point(), mul(), sub(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear() (+60 more)

### Community 2 - "Plan"
Cohesion: 0.16
Nodes (12): Plan, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage<'a> (+4 more)

### Community 3 - "lang.rs"
Cohesion: 0.06
Nodes (60): Tempo, nanos(), run_forma(), split_combined(), act_option(), as_beast(), axis(), Beast (+52 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (42): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+34 more)

### Community 5 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 6 - "make_songs.py"
Cohesion: 0.07
Nodes (31): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes, Kredi / Credit, kımıltı — rehber / full guide (+23 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.08
Nodes (28): jobs, local-paths, test, with-sculta, runs-on, steps, name, on (+20 more)

### Community 9 - "credit.rs"
Cohesion: 0.16
Nodes (5): made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "act.rs"
Cohesion: 0.07
Nodes (22): Action, ACTIONS, DROP, ELBOW, FWD, Key, L_ARM, L_FOOT (+14 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (23): Action, ACTIONS, FEET, find(), FORE, FWD, HIND, Hold (+15 more)

### Community 13 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.10
Nodes (50): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, beast_legs(), beast_show() (+42 more)

### Community 23 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 24 - "Leg"
Cohesion: 0.18
Nodes (13): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+5 more)

### Community 26 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 28 - ".at"
Cohesion: 0.17
Nodes (9): active(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve (+1 more)

## Knowledge Gaps
- **47 isolated node(s):** `Beast`, `Node`, `Walk`, `Trot`, `Gallop` (+42 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 200 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `tests/anim.rs`, `Plan`, `lang.rs`, `src/beat.rs`, `beast.rs`, `src/anim.rs`, `Leg`, `Build`, `.at`?**
  _High betweenness centrality (0.129) - this node is a cross-community bridge._
- **Are the 68 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 68 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Walk` to the rest of the system?**
  _47 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.10799726589200273 - nodes in this community are weakly interconnected._
- **Why does `Tempo` connect `lang.rs` to `src/beat.rs`, `src/anim.rs`?**
  _High betweenness centrality (0.051) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `plan()` (e.g. with `.at()` and `.joint()`) actually correct?**
  _`plan()` has 10 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07438271604938272 - nodes in this community are weakly interconnected._