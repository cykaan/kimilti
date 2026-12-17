# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 52 files · ~145,284 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 78 file(s) not represented in the graph (top: .glb 34, .kimilti 28, .kpr 7)
- WARNING: 78 of 195 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1288 nodes · 4584 edges · 55 communities (47 shown, 8 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 958 edges (avg confidence: 0.72)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0472e4ee`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Glb
- animate
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- tests/anim.rs
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- sub
- anim/face.rs
- eyes_then_head_turn_to_what_is_watched
- make_songs.py
- src/face.rs
- check_secrets.py
- m_point
- gif.rs
- clips
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- loose.rs
- Kind
- Chan
- figure
- V3
- .add_faces
- Part
- Mouth
- Motion
- Ease
- parse
- build.rs
- Ride
- Limbs
- Action
- through
- Pivot
- Way
- Phase

## God Nodes (most connected - your core abstractions)
1. `V3` - 185 edges
2. `sub()` - 113 edges
3. `Glb` - 98 edges
4. `m_point()` - 98 edges
5. `M4` - 78 edges
6. `scale()` - 72 edges
7. `animate()` - 65 edges
8. `m_mul()` - 65 edges
9. `m_inverse()` - 58 edges
10. `dot()` - 58 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `local_at()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `opens_and_closes_doors_lids_and_levers()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `slopes_keep_the_body_upright_and_the_feet_down()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `world_after()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (55 total, 8 thin omitted)

### Community 0 - "Glb"
Cohesion: 0.05
Nodes (97): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), along(), back(), Body (+89 more)

### Community 1 - "animate"
Cohesion: 0.12
Nodes (38): animate(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), build_runs_forma_when_available() (+30 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (38): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+30 more)

### Community 3 - "unpack.rs"
Cohesion: 0.16
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (42): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+34 more)

### Community 5 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 6 - "README.md"
Cohesion: 0.12
Nodes (14): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, Checklist, What this changes, A real run, Commands, Install (+6 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "tests/anim.rs"
Cohesion: 0.09
Nodes (27): plan(), q_angle(), a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), BEAST, beast_words_and_errors(), bodies_of_parts_borrow_clips_and_stay_on_the_floor(), both_face_each_other_whoever_begins() (+19 more)

### Community 12 - "beast.rs"
Cohesion: 0.05
Nodes (44): Action, ACTIONS, Beast, Build, Doing, Act, Going, FEET (+36 more)

### Community 13 - "lang.rs"
Cohesion: 0.21
Nodes (25): drawer(), Tempo, act_option(), ANSWERS, axis(), beats(), Dangle, fold() (+17 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "sub"
Cohesion: 0.15
Nodes (32): sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), borrowed_clips_keep_their_pose_and_their_feet() (+24 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (17): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+9 more)

### Community 24 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.24
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "m_point"
Cohesion: 0.06
Nodes (65): Arm, Aside, Leg, part(), Performer, Pose, about(), frame_turn() (+57 more)

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - "clips"
Cohesion: 0.29
Nodes (11): a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), blows_land_on_the_other_figure(), Clip, clips(), clips_say_how_fast_their_feet_go(), pair(), sits_breathes_and_stands_up_as_one() (+3 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (31): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, tips(), Doing (+23 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "loose.rs"
Cohesion: 0.12
Nodes (13): Plan, back(), DRAWN, DT, Loose, most_of(), named_end(), Plan (+5 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (27): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+19 more)

### Community 38 - "Chan"
Cohesion: 0.14
Nodes (13): Faces, Morphs, Chan, Blink, Jaw, Mood, Open, Press (+5 more)

### Community 39 - "figure"
Cohesion: 0.25
Nodes (8): every_move_is_smooth_stays_above_the_floor_and_comes_back(), figure(), leaps_and_rolls_go_where_they_are_sent(), looping_clips_are_named_so(), moves_mirror_follow_on_and_loop(), skeleton_bones_are_found_or_named(), stands_up_from_wherever_it_is(), upper_body_moves_play_over_walks_and_jumps()

### Community 40 - "V3"
Cohesion: 0.07
Nodes (34): active(), Aim, AimTarget, Node, Point, catmull_rom(), Curve, Seg (+26 more)

### Community 41 - ".add_faces"
Cohesion: 0.31
Nodes (4): Jaw, JawBone, Plan, script_name()

### Community 42 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 43 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 46 - "Motion"
Cohesion: 0.29
Nodes (11): seat_height(), Act, answer_blows(), Bend, bring_partners(), called(), Figure, is_four() (+3 more)

### Community 47 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 48 - "parse"
Cohesion: 0.22
Nodes (13): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+5 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 51 - "Limbs"
Cohesion: 0.21
Nodes (10): Face, as_beast(), Beast, BeastDoing, Act, Go, join_figures(), Limbs (+2 more)

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 53 - "through"
Cohesion: 0.60
Nodes (4): through(), along(), at(), Keys

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 56 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

## Knowledge Gaps
- **90 isolated node(s):** `Beast`, `Node`, `Eye`, `Brow`, `Mouth` (+85 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 298 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Glb`, `animate`, `render.rs`, `src/beat.rs`, `tests/anim.rs`, `beast.rs`, `lang.rs`, `sub`, `anim/face.rs`, `src/face.rs`, `m_point`, `hold.rs`, `loose.rs`, `Kind`, `Motion`, `parse`, `Limbs`, `through`, `Pivot`?**
  _High betweenness centrality (0.192) - this node is a cross-community bridge._
- **Are the 143 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 143 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Eye` to the rest of the system?**
  _90 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Glb` be split into smaller, more focused modules?**
  _Cohesion score 0.05163160154572778 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `animate`, `render.rs`, `unpack.rs`, `V3`, `.add_faces`, `tests/anim.rs`, `m_point`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `animate` be split into smaller, more focused modules?**
  _Cohesion score 0.12010796221322537 - nodes in this community are weakly interconnected._