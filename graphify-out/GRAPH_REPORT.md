# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 72 files · ~252,912 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 156 file(s) not represented in the graph (top: .glb 71, .kimilti 64, .kpr 8)
- WARNING: 156 of 330 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1987 nodes · 7647 edges · 87 communities (79 shown, 8 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1856 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0feb4873`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- anim/face.rs
- render.rs
- tests/anim.rs
- src/beat.rs
- borrow.rs
- README.md
- with
- with
- unpack.rs
- bug.yml
- fbx.rs
- src/beast.rs
- lang.rs
- main.rs
- add
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- .at
- Glb
- Prop
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- Phase
- .of
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- attach
- .barrow_carried
- on
- V3
- Doing
- hold/ride.rs
- Wall
- Ride
- From
- parse
- build.rs
- fold
- close
- Curve
- Going
- Limbs
- steps
- Measured
- stance.rs
- FaceNode
- lang.rs
- Chan
- Part
- Pace
- gif.rs
- .add_faces
- hold.rs
- Ease
- Doing
- include
- Hold
- with
- .mesh
- Action
- Node
- Joint
- Part
- Pivot
- .find
- .arrow_at
- .value
- build
- M4
- .at
- .total
- paddle.rs
- BeastDoing
- Mouth

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 216 edges
3. `m_point()` - 202 edges
4. `Glb` - 159 edges
5. `scale()` - 135 edges
6. `M4` - 132 edges
7. `m_mul()` - 121 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `dot()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `run()` --calls--> `animate()`  [INFERRED]
  tests/broken.rs → src/lib.rs
- `a_move_over_standing_about_is_no_mistake()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs
- `the_demo_runs_without_a_warning()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs
- `climb_errors_and_warnings()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (87 total, 8 thin omitted)

### Community 0 - "replay"
Cohesion: 0.29
Nodes (12): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+4 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (17): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, EyeBone (+9 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (46): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, Prim, SkinData (+38 more)

### Community 3 - "tests/anim.rs"
Cohesion: 0.07
Nodes (34): animated_gif_decodes_and_moves(), beast(), BEAST, beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), borrowed_clips_keep_their_pose_and_their_feet(), camera_view_preview() (+26 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (50): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+42 more)

### Community 5 - "borrow.rs"
Cohesion: 0.06
Nodes (38): along(), back(), Beast, Drive, flat(), furthest(), Leg, mean() (+30 more)

### Community 6 - "README.md"
Cohesion: 0.09
Nodes (20): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes, Kredi / Credit, kımıltı — rehber / full guide (+12 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 9 - "unpack.rs"
Cohesion: 0.16
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "fbx.rs"
Cohesion: 0.11
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+12 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (23): through(), along(), Action, ACTIONS, FEET, FORE, FWD, HIND (+15 more)

### Community 13 - "lang.rs"
Cohesion: 0.16
Nodes (21): Tempo, act_option(), axis(), beats(), Change, is_vec(), need_tempo(), num() (+13 more)

### Community 14 - "main.rs"
Cohesion: 0.07
Nodes (19): turkish(), demo(), Fail, godot_import(), HELP, main(), picture(), pictures() (+11 more)

### Community 15 - "add"
Cohesion: 0.22
Nodes (5): Arm, Aside, part(), Performer, Pose

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - ".at"
Cohesion: 0.15
Nodes (19): a_blade_lands_where_it_is_aimed_and_stops_there(), aims_for_as_long_as_told_and_on_the_move(), armed(), bones(), both_face_each_other_whoever_begins(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand(), draws_a_bow_and_shoots() (+11 more)

### Community 23 - "Glb"
Cohesion: 0.05
Nodes (79): add_gaits(), add_performers(), arm_guards(), BARROW_BEND, beast_legs(), beast_show(), box_through(), catmull_rom() (+71 more)

### Community 24 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.16
Nodes (4): find(), From, l(), r()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Phase"
Cohesion: 0.14
Nodes (13): Keys, Phase, Down, Fall, Leap, On, Slump, Up (+5 more)

### Community 31 - ".of"
Cohesion: 0.20
Nodes (17): plan(), a_stick_swings_with_the_hand_and_a_ball_flies(), climbs_a_pole_and_slides_down(), fbx_files_say_things_in_more_than_one_place(), gets_over_walls_and_up_onto_them(), hangs_goes_along_and_comes_down(), jumps_for_a_high_edge_and_slides_under_a_low_one(), opens_and_closes_doors_lids_and_levers() (+9 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.11
Nodes (56): m_inverse(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend() (+48 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.10
Nodes (16): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+8 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.07
Nodes (48): back(), DRAWN, DT, Loose, most_of(), named_end(), Side, SUB (+40 more)

### Community 39 - "attach"
Cohesion: 0.18
Nodes (11): if, needs, permissions, runs-on, env, TAG, jobs, attach (+3 more)

### Community 40 - ".barrow_carried"
Cohesion: 0.17
Nodes (6): active(), Barrow, flat(), Plan, tipped(), Plan

### Community 41 - "on"
Cohesion: 0.20
Nodes (10): tag, on, pull_request, release, workflow_dispatch, paths, types, description (+2 more)

### Community 42 - "V3"
Cohesion: 0.09
Nodes (41): Aim, AimTarget, Node, Point, around(), below(), curve(), Local (+33 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "hold/ride.rs"
Cohesion: 0.28
Nodes (5): boat(), loose_in(), named(), Spin, up_from_the_ground()

### Community 45 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 46 - "Ride"
Cohesion: 0.23
Nodes (4): at(), part(), Ride, .FLOOR

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "fold"
Cohesion: 0.17
Nodes (12): Around, Dangle, fold(), Heading, parse_around(), parse_dangle(), parse_heading(), split_top() (+4 more)

### Community 51 - "close"
Cohesion: 0.10
Nodes (41): animate(), a_face_of_shapes_blinks_and_talks(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor() (+33 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+5 more)

### Community 53 - "Going"
Cohesion: 0.38
Nodes (3): Build, Going, Hold

### Community 54 - "Limbs"
Cohesion: 0.21
Nodes (8): around(), ends_low(), heading(), joints(), let_go(), Local, Plan, UP

### Community 55 - "steps"
Cohesion: 0.31
Nodes (9): steps, steps, GH_REPO, GH_TOKEN, RUSTFLAGS, env, name, run (+1 more)

### Community 56 - "Measured"
Cohesion: 0.15
Nodes (13): corners(), belt(), CHANGE, fetch(), GRAB, IN, OUT, places() (+5 more)

### Community 57 - "stance.rs"
Cohesion: 0.07
Nodes (43): ease(), Measured, Aim, aim(), arm(), arms(), Busy, Butt (+35 more)

### Community 58 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 59 - "lang.rs"
Cohesion: 0.11
Nodes (26): answer_blows(), ANSWERS, BELT, Bend, blow(), Bone, bring_partners(), called() (+18 more)

### Community 60 - "Chan"
Cohesion: 0.18
Nodes (13): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+5 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.24
Nodes (4): Plan, Span, blinks(), felt_in()

### Community 65 - "hold.rs"
Cohesion: 0.08
Nodes (18): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, KICKED, Meet (+10 more)

### Community 66 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "include"
Cohesion: 0.29
Nodes (7): strategy, name, os, target, include, fail-fast, matrix

### Community 69 - "Hold"
Cohesion: 0.19
Nodes (3): Hand, Hold, Wrist

### Community 70 - "with"
Cohesion: 0.29
Nodes (7): with, if-no-files-found, merge-multiple, name, path, ref, targets

### Community 71 - ".mesh"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.17
Nodes (6): by_id(), model(), Node, parse(), read(), Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.13
Nodes (14): Beast, Doing, Act, Going, leg_of(), Pose, Joint, Arm (+6 more)

### Community 75 - "Part"
Cohesion: 0.20
Nodes (10): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+2 more)

### Community 76 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 77 - ".find"
Cohesion: 0.16
Nodes (8): Paddle, Plan, smooth(), Dodge, drawer(), Hinge, OPEN, Swing

### Community 80 - "build"
Cohesion: 0.40
Nodes (5): defaults, runs-on, run, build, shell

### Community 81 - "M4"
Cohesion: 0.12
Nodes (30): Leg, about(), blend(), frame_turn(), Hand, face_rotation(), Hitch, around() (+22 more)

### Community 82 - ".at"
Cohesion: 0.14
Nodes (13): cut_short(), goes_low(), tips(), Seg, shake(), Show, Beast, Person (+5 more)

### Community 85 - "paddle.rs"
Cohesion: 0.67
Nodes (3): aims(), grip_of(), plies()

### Community 89 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 97 - "Mouth"
Cohesion: 0.38
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

## Knowledge Gaps
- **129 isolated node(s):** `kimilti`, `Beast`, `Node`, `Blink`, `Mood` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 424 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `tests/anim.rs`, `src/beat.rs`, `borrow.rs`, `fbx.rs`, `src/beast.rs`, `lang.rs`, `add`, `.at`, `Glb`, `src/face.rs`, `.crouched`, `.of`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `.barrow_carried`, `hold/ride.rs`, `parse`, `build.rs`, `fold`, `close`, `Curve`, `Going`, `Limbs`, `Measured`, `stance.rs`, `FaceNode`, `lang.rs`, `hold.rs`, `Hold`, `.mesh`, `Node`, `Joint`, `Part`, `Pivot`, `.find`, `.arrow_at`, `M4`, `.at`, `BeastDoing`?**
  _High betweenness centrality (0.218) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `kimilti`, `Beast`, `Node` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11688311688311688 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `.add_faces`, `sub`, `render.rs`, `.keep_clear`, `borrow.rs`, `src/beat.rs`, `.mesh`, `rig.rs`, `Node`, `V3`, `Part`, `fbx.rs`, `unpack.rs`, `close`, `Limbs`, `Measured`, `stance.rs`, `.of`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05368421052631579 - nodes in this community are weakly interconnected._