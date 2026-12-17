# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 40 files · ~89,436 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 54 file(s) not represented in the graph (top: .glb 21, .kimilti 17, .kpr 7)
- WARNING: 54 of 148 files seen (36%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 829 nodes · 2787 edges · 33 communities (26 shown, 7 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 499 edges (avg confidence: 0.7)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `fd63901b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- tests/anim.rs
- Plan
- Kind
- src/beat.rs
- lang.rs
- README.md
- with
- with
- credit.rs
- bug.yml
- act.rs
- beast.rs
- Act
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- src/anim.rs
- V3
- Ease
- build.rs
- make_songs.py
- Motion
- check_secrets.py
- rig.rs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası

## God Nodes (most connected - your core abstractions)
1. `V3` - 127 edges
2. `sub()` - 74 edges
3. `plan()` - 58 edges
4. `m_point()` - 58 edges
5. `Glb` - 57 edges
6. `M4` - 54 edges
7. `scale()` - 47 edges
8. `animate()` - 45 edges
9. `m_mul()` - 44 edges
10. `add()` - 40 edges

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

## Communities (33 total, 7 thin omitted)

### Community 0 - "V3"
Cohesion: 0.07
Nodes (59): Arm, Aside, Leg, part(), Performer, Pose, face_rotation(), around() (+51 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.06
Nodes (99): animate(), m_point(), mul(), sub(), a_person_slides_under_a_bar(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_walk_on_the_spot_has_no_seam(), aims_for_as_long_as_told_and_on_the_move() (+91 more)

### Community 2 - "Plan"
Cohesion: 0.19
Nodes (13): Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb, png(), Stage (+5 more)

### Community 3 - "Kind"
Cohesion: 0.10
Nodes (21): Bend, Kind, Act, Beast, Bend, Hop, Limb, Look (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "lang.rs"
Cohesion: 0.27
Nodes (19): Tempo, act_option(), axis(), beats(), fold(), is_vec(), need_tempo(), num() (+11 more)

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
Cohesion: 0.05
Nodes (36): Action, ACTIONS, DROP, ELBOW, FWD, GRIP, Key, l() (+28 more)

### Community 12 - "beast.rs"
Cohesion: 0.05
Nodes (45): about(), Action, ACTIONS, Beast, Build, Doing, Act, Going (+37 more)

### Community 13 - "Act"
Cohesion: 0.22
Nodes (11): find(), drawer(), Act, as_beast(), Beast, BeastDoing, Act, Go (+3 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "src/anim.rs"
Cohesion: 0.08
Nodes (52): add_gaits(), add_performers(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve(), expand_act() (+44 more)

### Community 22 - "V3"
Cohesion: 0.08
Nodes (31): active(), Aim, AimTarget, Node, Point, Curve, Seg, shake() (+23 more)

### Community 23 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 24 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "Motion"
Cohesion: 0.22
Nodes (8): Motion, Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 29 - "rig.rs"
Cohesion: 0.17
Nodes (18): find(), Follow, Body, Foot, Turn, HELPERS, joints(), Limb (+10 more)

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
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `V3`, `tests/anim.rs`, `Plan`, `Kind`, `src/beat.rs`, `lang.rs`, `beast.rs`, `Act`, `src/anim.rs`, `build.rs`, `Motion`, `rig.rs`?**
  _High betweenness centrality (0.151) - this node is a cross-community bridge._
- **Are the 94 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 94 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _57 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.07011019283746557 - nodes in this community are weakly interconnected._
- **Why does `sub()` connect `tests/anim.rs` to `V3`, `Plan`, `beast.rs`, `src/anim.rs`, `V3`, `rig.rs`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 9 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06177606177606178 - nodes in this community are weakly interconnected._