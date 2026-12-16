# Graph Report - kimilti  (2026-12-16)

## Corpus Check
- 38 files · ~80,318 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 48 file(s) not represented in the graph (top: .glb 18, .kimilti 14, .kpr 7)
- WARNING: 48 of 137 files seen (35%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 780 nodes · 2511 edges · 39 communities (32 shown, 7 thin omitted)
- Extraction: 83% EXTRACTED · 17% INFERRED · 0% AMBIGUOUS · INFERRED: 418 edges (avg confidence: 0.72)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `8632f65b`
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
- sub
- rig.rs
- cubes
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- m_point
- Action
- Pace
- Way

## God Nodes (most connected - your core abstractions)
1. `V3` - 118 edges
2. `sub()` - 61 edges
3. `plan()` - 56 edges
4. `Glb` - 55 edges
5. `M4` - 49 edges
6. `m_point()` - 48 edges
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
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (39 total, 7 thin omitted)

### Community 0 - "V3"
Cohesion: 0.08
Nodes (48): Arm, Performer, Pose, about(), face_rotation(), around(), Doing, Put (+40 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.08
Nodes (36): animate(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), BEAST, beast_words_and_errors(), build_runs_forma_when_available(), camera_view_preview(), climb_errors_and_warnings() (+28 more)

### Community 2 - "Plan"
Cohesion: 0.14
Nodes (15): Plan, uneven(), Prim, animated_gif(), Bounds, contact_sheet(), crc32(), Fb (+7 more)

### Community 3 - "lang.rs"
Cohesion: 0.06
Nodes (61): Tempo, nanos(), run_forma(), split_combined(), act_option(), as_beast(), axis(), Beast (+53 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "Build"
Cohesion: 0.22
Nodes (6): Leg, Build, Going, Leg, ride(), dot()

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
Cohesion: 0.09
Nodes (20): DROP, ELBOW, FWD, GRIP, l(), L_ARM, L_FOOT, LEAN (+12 more)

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
Cohesion: 0.09
Nodes (52): add_gaits(), add_performers(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve(), expand_act() (+44 more)

### Community 22 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 23 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 24 - "V3"
Cohesion: 0.09
Nodes (28): active(), Aim, AimTarget, Node, Point, Curve, Seg, shake() (+20 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "Action"
Cohesion: 0.18
Nodes (5): Action, ACTIONS, Key, STILL, through()

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "sub"
Cohesion: 0.17
Nodes (26): sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+18 more)

### Community 29 - "rig.rs"
Cohesion: 0.16
Nodes (19): find(), flesh(), Follow, Body, Foot, Turn, HELPERS, joints() (+11 more)

### Community 30 - "cubes"
Cohesion: 0.22
Nodes (20): mul(), bottom_pivot_keeps_the_base_on_the_floor(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), feet_land_on_every_step_of_the_stairs_and_stay_there(), footsteps() (+12 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "m_point"
Cohesion: 0.29
Nodes (10): Foot, m_point(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), run_leaves_the_ground_and_walk_turns_along_a_path(), smooth_hand_over_between_walks(), walk_bends_knees_in_the_swing_and_elbows_forward(), walk_cycle_alternates_legs_and_keeps_feet_on_the_ground() (+2 more)

### Community 36 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 37 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 38 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

## Knowledge Gaps
- **54 isolated node(s):** `Linear`, `Smooth`, `In`, `Out`, `Bounce` (+49 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 217 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `V3`, `tests/anim.rs`, `Plan`, `m_point`, `lang.rs`, `Build`, `src/beat.rs`, `beast.rs`, `src/anim.rs`, `sub`, `rig.rs`, `cubes`?**
  _High betweenness centrality (0.150) - this node is a cross-community bridge._
- **Are the 85 inferred relationships involving `V3` (e.g. with `Arm` and `.reach()`) actually correct?**
  _`V3` has 85 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Linear`, `Smooth`, `In` to the rest of the system?**
  _54 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.08397766323024054 - nodes in this community are weakly interconnected._
- **Why does `Tempo` connect `lang.rs` to `src/beat.rs`, `src/anim.rs`?**
  _High betweenness centrality (0.046) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `sub()` (e.g. with `around()` and `bend()`) actually correct?**
  _`sub()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07536231884057971 - nodes in this community are weakly interconnected._