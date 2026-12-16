# Graph Report - kimilti  (2026-12-16)

## Corpus Check
- 38 files · ~80,116 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 48 file(s) not represented in the graph (top: .glb 18, .kimilti 14, .kpr 7)
- WARNING: 48 of 137 files seen (35%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 778 nodes · 2508 edges · 32 communities (25 shown, 7 thin omitted)
- Extraction: 83% EXTRACTED · 17% INFERRED · 0% AMBIGUOUS · INFERRED: 418 edges (avg confidence: 0.71)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e815322b`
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
- Doing
- Ease
- V3
- make_songs.py
- Action
- check_secrets.py
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası

## God Nodes (most connected - your core abstractions)
1. `V3` - 118 edges
2. `sub()` - 61 edges
3. `plan()` - 56 edges
4. `Glb` - 55 edges
5. `M4` - 49 edges
6. `m_point()` - 48 edges
7. `m_mul()` - 39 edges
8. `scale()` - 39 edges
9. `animate()` - 39 edges
10. `Q` - 36 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `Played` --references--> `M4`  [INFERRED]
  tests/anim.rs → src/math.rs
- `replay()` --references--> `M4`  [INFERRED]
  tests/anim.rs → src/math.rs
- `world_after()` --references--> `M4`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (32 total, 7 thin omitted)

### Community 0 - "V3"
Cohesion: 0.09
Nodes (52): Leg, Performer, Pose, about(), active(), face_rotation(), around(), bend() (+44 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (88): animate(), m_point(), mul(), sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), attach_errors_and_validity() (+80 more)

### Community 2 - "Plan"
Cohesion: 0.19
Nodes (13): Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage (+5 more)

### Community 3 - "lang.rs"
Cohesion: 0.06
Nodes (61): find(), Tempo, nanos(), run_forma(), split_combined(), act_option(), as_beast(), axis() (+53 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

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
Cohesion: 0.07
Nodes (27): Arm, DROP, ELBOW, FWD, GRIP, l(), L_ARM, L_FOOT (+19 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "Joint"
Cohesion: 0.16
Nodes (10): Beast, leg_of(), Joint, Arm, Forearm, Head, Neck, Shin (+2 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.06
Nodes (68): add_gaits(), add_performers(), beast_legs(), beast_show(), box_through(), climb_curve(), expand_act(), expand_beast() (+60 more)

### Community 22 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 23 - "Ease"
Cohesion: 0.10
Nodes (21): Report, Song, Ease, Bounce, Hop, In, Linear, Out (+13 more)

### Community 24 - "V3"
Cohesion: 0.08
Nodes (32): Aim, AimTarget, Node, Point, catmull_rom(), Curve, Seg, shake() (+24 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "Action"
Cohesion: 0.18
Nodes (5): Action, ACTIONS, Key, STILL, through()

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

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
- **54 isolated node(s):** `Take`, `Put`, `Throw`, `Leg`, `Ahead` (+49 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 216 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `V3`, `tests/anim.rs`, `Plan`, `lang.rs`, `Build`, `act.rs`, `beast.rs`, `src/anim.rs`, `Ease`?**
  _High betweenness centrality (0.149) - this node is a cross-community bridge._
- **Are the 85 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 85 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Take`, `Put`, `Throw` to the rest of the system?**
  _54 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.08505050505050506 - nodes in this community are weakly interconnected._
- **Why does `Tempo` connect `lang.rs` to `src/beat.rs`, `src/anim.rs`, `Ease`?**
  _High betweenness centrality (0.046) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06142643764002987 - nodes in this community are weakly interconnected._