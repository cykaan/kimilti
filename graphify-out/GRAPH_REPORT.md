# Graph Report - kimilti  (2026-12-16)

## Corpus Check
- 36 files · ~60,086 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 40 file(s) not represented in the graph (top: .glb 14, .kimilti 10, .kpr 7)
- WARNING: 40 of 122 files seen (33%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 648 nodes · 1874 edges · 32 communities (24 shown, 8 thin omitted)
- Extraction: 88% EXTRACTED · 12% INFERRED · 0% AMBIGUOUS · INFERRED: 224 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `60ce4668`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- tests/anim.rs
- Plan
- lang.rs
- src/beat.rs
- make_songs.py
- README.md
- with
- with
- credit.rs
- bug.yml
- act.rs
- beast.rs
- dot
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- src/anim.rs
- check_secrets.py
- Ease
- Leg
- Curve
- Pace
- Contributing to kımıltı
- .total
- on
- pull_request_template.md
- kımıltı yol haritası

## God Nodes (most connected - your core abstractions)
1. `V3` - 94 edges
2. `plan()` - 53 edges
3. `Glb` - 40 edges
4. `sub()` - 37 edges
5. `parse_motion()` - 32 edges
6. `cubes()` - 32 edges
7. `animate()` - 31 edges
8. `Kind` - 30 edges
9. `M4` - 30 edges
10. `m_point()` - 29 edges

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
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (32 total, 8 thin omitted)

### Community 0 - "V3"
Cohesion: 0.09
Nodes (47): Arm, Leg, Performer, Pose, about(), active(), Aim, face_rotation() (+39 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.08
Nodes (65): animate(), m_point(), mul(), q_rot(), sub(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default() (+57 more)

### Community 2 - "Plan"
Cohesion: 0.17
Nodes (14): Plan, Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png() (+6 more)

### Community 3 - "lang.rs"
Cohesion: 0.06
Nodes (58): Tempo, nanos(), run_forma(), split_combined(), act_option(), as_beast(), axis(), Beast (+50 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.09
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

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
Nodes (6): generator(), made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "act.rs"
Cohesion: 0.07
Nodes (23): Action, ACTIONS, DROP, ELBOW, find(), FWD, Key, L_ARM (+15 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, find(), FORE, FWD, HIND, Key (+14 more)

### Community 13 - "dot"
Cohesion: 0.19
Nodes (7): Doing, Act, Going, Going, Hold, dot(), len()

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.10
Nodes (47): add_gaits(), add_performers(), AimTarget, Node, Point, beast_legs(), beast_show(), box_through() (+39 more)

### Community 22 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 23 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 24 - "Leg"
Cohesion: 0.26
Nodes (5): Gait, Hold, Leg, ride(), Stride

### Community 25 - "Curve"
Cohesion: 0.33
Nodes (9): catmull_rom(), Curve, straight(), FINE, Level, natural_cycles(), stairs(), steepest() (+1 more)

### Community 26 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 27 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 29 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 31 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

## Knowledge Gaps
- **42 isolated node(s):** `Leg`, `Beast`, `Node`, `Walk`, `Trot` (+37 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 190 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `tests/anim.rs`, `Plan`, `lang.rs`, `src/beat.rs`, `dot`, `src/anim.rs`, `Leg`, `Curve`?**
  _High betweenness centrality (0.133) - this node is a cross-community bridge._
- **Are the 61 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 61 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Leg`, `Beast`, `Node` to the rest of the system?**
  _42 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.08755129958960328 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `V3`, `credit.rs`, `Plan`, `tests/anim.rs`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `plan()` (e.g. with `.at()` and `.joint()`) actually correct?**
  _`plan()` has 10 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08031442241968557 - nodes in this community are weakly interconnected._