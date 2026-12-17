# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 40 files · ~86,717 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 52 file(s) not represented in the graph (top: .glb 20, .kimilti 16, .kpr 7)
- WARNING: 52 of 145 files seen (36%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 815 nodes · 2721 edges · 32 communities (24 shown, 8 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 480 edges (avg confidence: 0.7)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `edebd72d`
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
- .total
- make_songs.py
- Doing
- check_secrets.py
- rig.rs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası

## God Nodes (most connected - your core abstractions)
1. `V3` - 124 edges
2. `sub()` - 69 edges
3. `plan()` - 58 edges
4. `Glb` - 57 edges
5. `m_point()` - 57 edges
6. `M4` - 54 edges
7. `scale()` - 46 edges
8. `m_mul()` - 44 edges
9. `animate()` - 43 edges
10. `add()` - 39 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (32 total, 8 thin omitted)

### Community 0 - "V3"
Cohesion: 0.07
Nodes (68): Arm, Leg, Performer, Pose, about(), box_through(), face_rotation(), face_wall() (+60 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (95): animate(), m_point(), mul(), sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_walk_on_the_spot_has_no_seam(), aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves() (+87 more)

### Community 2 - "Plan"
Cohesion: 0.19
Nodes (13): Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage (+5 more)

### Community 3 - "lang.rs"
Cohesion: 0.06
Nodes (62): find(), Tempo, nanos(), run_forma(), split_combined(), act_option(), as_beast(), axis() (+54 more)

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
Cohesion: 0.16
Nodes (5): made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "act.rs"
Cohesion: 0.05
Nodes (35): Action, ACTIONS, DROP, ELBOW, FWD, GRIP, Key, l() (+27 more)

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
Cohesion: 0.05
Nodes (65): active(), add_gaits(), add_performers(), Aim, AimTarget, Node, Point, beast_legs() (+57 more)

### Community 22 - "Curve"
Cohesion: 0.20
Nodes (12): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+4 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Close, Open, Put, Take, Throw

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 29 - "rig.rs"
Cohesion: 0.15
Nodes (20): find(), flesh(), Follow, Body, Foot, Turn, HELPERS, joints() (+12 more)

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
- **57 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Leg` (+52 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 223 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `tests/anim.rs`, `Plan`, `lang.rs`, `src/beat.rs`, `Build`, `beast.rs`, `src/anim.rs`, `Curve`, `rig.rs`?**
  _High betweenness centrality (0.147) - this node is a cross-community bridge._
- **Are the 91 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 91 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _57 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.07309738607448531 - nodes in this community are weakly interconnected._
- **Why does `Tempo` connect `lang.rs` to `src/beat.rs`, `src/anim.rs`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06247836621668398 - nodes in this community are weakly interconnected._