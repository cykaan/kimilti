# Graph Report - kimilti  (2026-12-16)

## Corpus Check
- 35 files · ~51,573 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 36 file(s) not represented in the graph (top: .glb 12, .kimilti 8, .kpr 7)
- WARNING: 36 of 115 files seen (31%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 546 nodes · 1515 edges · 23 communities (17 shown, 6 thin omitted)
- Extraction: 88% EXTRACTED · 12% INFERRED · 0% AMBIGUOUS · INFERRED: 178 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ec45f887`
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
- act.rs
- lib.rs
- build.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- src/anim.rs
- Ease

## God Nodes (most connected - your core abstractions)
1. `V3` - 82 edges
2. `plan()` - 46 edges
3. `Glb` - 37 edges
4. `cubes()` - 32 edges
5. `parse_motion()` - 30 edges
6. `animate()` - 29 edges
7. `sub()` - 29 edges
8. `Kind` - 27 edges
9. `close()` - 25 edges
10. `m_point()` - 24 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `climb_errors_and_warnings()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `figure_line_names_the_parts_once()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `footsteps()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `local_at()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`

## Communities (23 total, 6 thin omitted)

### Community 0 - "V3"
Cohesion: 0.09
Nodes (48): Arm, Leg, Performer, Pose, about(), active(), Aim, catmull_rom() (+40 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.09
Nodes (57): animate(), m_point(), mul(), q_rot(), sub(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default() (+49 more)

### Community 2 - "Glb"
Cohesion: 0.22
Nodes (11): animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage<'a>, Tri (+3 more)

### Community 3 - "lang.rs"
Cohesion: 0.08
Nodes (50): Tempo, act_option(), axis(), beats(), Bend, Bone, fold(), is_vec() (+42 more)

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
Cohesion: 0.14
Nodes (6): generator(), made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "act.rs"
Cohesion: 0.06
Nodes (28): Action, ACTIONS, DROP, ELBOW, FWD, Key, L_ARM, L_FOOT (+20 more)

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
Cohesion: 0.10
Nodes (38): act_front(), add_gaits(), add_performers(), AimTarget, Node, Point, box_through(), climb_curve() (+30 more)

### Community 23 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

## Knowledge Gaps
- **33 isolated node(s):** `Node`, `Linear`, `Smooth`, `In`, `Out` (+28 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 163 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `tests/anim.rs`, `Glb`, `lang.rs`, `lib.rs`, `src/anim.rs`?**
  _High betweenness centrality (0.132) - this node is a cross-community bridge._
- **Are the 50 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 50 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Node`, `Linear`, `Smooth` to the rest of the system?**
  _33 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.08962679988245666 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `V3`, `credit.rs`, `Glb`, `tests/anim.rs`?**
  _High betweenness centrality (0.069) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `plan()` (e.g. with `.joint()` and `.at()`) actually correct?**
  _`plan()` has 10 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08911325724319578 - nodes in this community are weakly interconnected._