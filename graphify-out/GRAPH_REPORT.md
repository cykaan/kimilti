# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 39 files · ~83,470 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 50 file(s) not represented in the graph (top: .glb 19, .kimilti 15, .kpr 7)
- WARNING: 50 of 141 files seen (35%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 797 nodes · 2624 edges · 33 communities (26 shown, 7 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 484 edges (avg confidence: 0.71)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e58d235a`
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
- Doing
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- src/anim.rs
- Curve
- Curve
- V3
- make_songs.py
- Doing
- check_secrets.py
- Glb
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası

## God Nodes (most connected - your core abstractions)
1. `V3` - 123 edges
2. `sub()` - 65 edges
3. `Glb` - 56 edges
4. `plan()` - 56 edges
5. `M4` - 54 edges
6. `m_point()` - 54 edges
7. `m_mul()` - 42 edges
8. `scale()` - 41 edges
9. `animate()` - 40 edges
10. `Q` - 36 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (33 total, 7 thin omitted)

### Community 0 - "V3"
Cohesion: 0.07
Nodes (60): Arm, Leg, Performer, Pose, about(), active(), face_rotation(), around() (+52 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (92): animate(), m_point(), sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_walk_on_the_spot_has_no_seam(), aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), attach_errors_and_validity() (+84 more)

### Community 2 - "Plan"
Cohesion: 0.09
Nodes (22): Foot, Plan, Track, uneven(), Prim, animated_gif(), Bounds, contact_sheet() (+14 more)

### Community 3 - "lang.rs"
Cohesion: 0.06
Nodes (62): find(), Tempo, nanos(), run_forma(), split_combined(), act_option(), as_beast(), axis() (+54 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "Build"
Cohesion: 0.18
Nodes (7): Gait, Going, Hold, Pace, Gallop, Trot, Walk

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
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.12
Nodes (52): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, beast_legs(), beast_show() (+44 more)

### Community 22 - "Curve"
Cohesion: 0.23
Nodes (6): Gait, Hold, Leg, ride(), Stride, swing()

### Community 23 - "Curve"
Cohesion: 0.32
Nodes (9): catmull_rom(), Curve, straight(), FINE, Level, natural_cycles(), stairs(), steepest() (+1 more)

### Community 24 - "V3"
Cohesion: 0.09
Nodes (18): Seg, shake(), Show, Beast, Person, walk_offset(), Curve, Ease (+10 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Close, Open, Put, Take, Throw

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 29 - "Glb"
Cohesion: 0.09
Nodes (22): BIN_CHUNK, Glb, JSON_CHUNK, MAGIC, MAX_BYTES, SkinData, u32_at(), find() (+14 more)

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
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 218 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `tests/anim.rs`, `Plan`, `lang.rs`, `src/beat.rs`, `Build`, `src/anim.rs`, `Curve`, `Curve`, `V3`, `Glb`?**
  _High betweenness centrality (0.146) - this node is a cross-community bridge._
- **Are the 90 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 90 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _57 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.0688907422852377 - nodes in this community are weakly interconnected._
- **Why does `Tempo` connect `lang.rs` to `src/beat.rs`, `src/anim.rs`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06441374159820762 - nodes in this community are weakly interconnected._