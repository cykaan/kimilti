# Graph Report - kimilti  (2026-12-16)

## Corpus Check
- 34 files · ~44,992 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 34 file(s) not represented in the graph (top: .glb 11, .kimilti 7, .kpr 7)
- WARNING: 34 of 110 files seen (31%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 472 nodes · 1273 edges · 22 communities (16 shown, 6 thin omitted)
- Extraction: 89% EXTRACTED · 11% INFERRED · 0% AMBIGUOUS · INFERRED: 144 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7014d2a2`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- tests/anim.rs
- Glb
- lang.rs
- src/beat.rs
- make_songs.py
- README.md
- with
- with
- credit.rs
- bug.yml
- Ease
- lib.rs
- build.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- src/anim.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 72 edges
2. `plan()` - 39 edges
3. `Glb` - 34 edges
4. `cubes()` - 31 edges
5. `parse_motion()` - 28 edges
6. `animate()` - 28 edges
7. `sub()` - 23 edges
8. `Kind` - 22 edges
9. `close()` - 22 edges
10. `analyze()` - 21 edges

## Surprising Connections (you probably didn't know these)
- `climb_errors_and_warnings()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `footsteps()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `local_at()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `skinned_strip_bends_at_the_elbow()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `slopes_keep_the_body_upright_and_the_feet_down()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`

## Communities (22 total, 6 thin omitted)

### Community 0 - "V3"
Cohesion: 0.11
Nodes (40): about(), active(), Aim, Curve, face_rotation(), Seg, shake(), walk_offset() (+32 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.11
Nodes (47): animate(), m_point(), mul(), q_rot(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear() (+39 more)

### Community 2 - "Glb"
Cohesion: 0.14
Nodes (16): Plan, Track, Prim, cross(), animated_gif(), Bounds, contact_sheet(), crc32() (+8 more)

### Community 3 - "lang.rs"
Cohesion: 0.09
Nodes (45): Tempo, axis(), beats(), Bend, Bone, fold(), is_vec(), Kind (+37 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

### Community 5 - "make_songs.py"
Cohesion: 0.11
Nodes (17): name, on, pull_request, push, branches, findings(), git(), scan_history() (+9 more)

### Community 6 - "README.md"
Cohesion: 0.08
Nodes (23): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes, Kredi / Credit, kımıltı — rehber / full guide (+15 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 9 - "credit.rs"
Cohesion: 0.15
Nodes (6): generator(), made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 12 - "lib.rs"
Cohesion: 0.21
Nodes (10): Report, Song, follow_energy(), follow_hits(), grown(), ISO_VIEW, liveliness(), Options (+2 more)

### Community 13 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.11
Nodes (32): add_gaits(), AimTarget, Node, Point, box_through(), catmull_rom(), climb_curve(), expand_walk() (+24 more)

## Knowledge Gaps
- **25 isolated node(s):** `Node`, `Linear`, `Smooth`, `In`, `Out` (+20 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 131 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `tests/anim.rs`, `Glb`, `lang.rs`, `lib.rs`, `src/anim.rs`?**
  _High betweenness centrality (0.130) - this node is a cross-community bridge._
- **Are the 41 inferred relationships involving `V3` (e.g. with `about()` and `Aim`) actually correct?**
  _`V3` has 41 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Node`, `Linear`, `Smooth` to the rest of the system?**
  _25 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.11002331002331002 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `V3`, `credit.rs`, `Glb`, `tests/anim.rs`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `plan()` (e.g. with `.at()` and `climb_errors_and_warnings()`) actually correct?**
  _`plan()` has 7 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10714285714285714 - nodes in this community are weakly interconnected._