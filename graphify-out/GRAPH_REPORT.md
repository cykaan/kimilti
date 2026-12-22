# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 77 files · ~261,260 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 180 file(s) not represented in the graph (top: .kimilti 88, .glb 71, .kpr 8)
- WARNING: 180 of 360 files seen (50%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 2067 nodes · 7818 edges · 99 communities (88 shown, 11 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1864 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `89c94972`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- steps
- render.rs
- close
- src/beat.rs
- .bake
- README.md
- with
- with
- unpack.rs
- bug.yml
- fbx.rs
- src/beast.rs
- lang.rs
- start.rs
- m_dir
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- rest_world
- src/anim.rs
- Prop
- make_songs.py
- src/face.rs
- check_secrets.py
- Plan
- .crouched
- Q
- .at
- on
- sub
- act_option
- act.rs
- .keep_clear
- Kind
- rig.rs
- with
- .add_loose
- performer
- around.rs
- Doing
- rest_world
- .clips
- Ride
- From
- parse
- build.rs
- broken.rs
- glb.rs
- climb.rs
- Going
- Ease
- tests/anim.rs
- .pose
- Way
- anim/face.rs
- .drawn
- Chan
- Part
- Mouth
- gif.rs
- .add_faces
- hold.rs
- site.py
- Doing
- .add_ride
- V3
- Pivot
- .mesh
- places
- Node
- Joint
- Part
- lang.rs
- Action
- .arrow_at
- .value
- main.rs
- .barrow_carried
- .at
- AimTarget
- Wall
- paddle.rs
- Doing
- stance.rs
- FaceNode
- Pace
- json
- credit.rs
- m_trs
- origin.rs
- Contributing to kımıltı
- .at
- BeastDoing
- near.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 292 edges
2. `sub()` - 217 edges
3. `m_point()` - 203 edges
4. `Glb` - 170 edges
5. `scale()` - 136 edges
6. `M4` - 134 edges
7. `m_mul()` - 122 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `animate()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `run()` --calls--> `animate()`  [INFERRED]
  tests/broken.rs → src/lib.rs
- `a_move_over_standing_about_is_no_mistake()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs
- `the_demo_runs_without_a_warning()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs
- `the_page_holds_everything_itself()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (99 total, 11 thin omitted)

### Community 0 - "replay"
Cohesion: 0.29
Nodes (12): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+4 more)

### Community 1 - "steps"
Cohesion: 0.05
Nodes (40): outputs, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+32 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "close"
Cohesion: 0.12
Nodes (32): a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), clips_become_separate_animations(), close(), cubes() (+24 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.06
Nodes (61): clip_names(), clips(), files(), Report, analyze(), at(), Audio, backbeat() (+53 more)

### Community 6 - "README.md"
Cohesion: 0.10
Nodes (17): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, Checklist, What this changes, A real run, Commands, Install (+9 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 9 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "fbx.rs"
Cohesion: 0.11
Nodes (21): BINARY, BROKEN, Bytes, Curve, DEPTH, euler(), is(), Moves (+13 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "lang.rs"
Cohesion: 0.18
Nodes (22): Tempo, Around, axis(), beats(), Change, fold(), Heading, is_vec() (+14 more)

### Community 14 - "start.rs"
Cohesion: 0.22
Nodes (4): a_move_over_standing_about_is_no_mistake(), the_demo_leaves_what_is_there_alone(), the_demo_runs_without_a_warning(), the_page_holds_everything_itself()

### Community 15 - "m_dir"
Cohesion: 0.32
Nodes (5): Size, drawer(), handle(), Hinge, OPEN

### Community 21 - "example_gifs.py"
Cohesion: 0.23
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "rest_world"
Cohesion: 0.14
Nodes (14): bend(), tips(), doing(), is_blade(), Plan, size(), Plan, Plan (+6 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.22
Nodes (23): arm_guards(), BARROW_BEND, climb_curve(), expand_beast(), expand_walk(), face_partners(), find_node(), follow_leaders() (+15 more)

### Community 24 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.52
Nodes (4): findings(), git(), scan_history(), scan_tree()

### Community 28 - "Plan"
Cohesion: 0.16
Nodes (13): between(), Feet, Gait, heads(), LOOK, moment(), Plan, plant() (+5 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Q"
Cohesion: 0.18
Nodes (15): carry(), moves(), reach(), set(), settle(), worlds(), frame_turn(), Hand (+7 more)

### Community 31 - ".at"
Cohesion: 0.11
Nodes (35): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+27 more)

### Community 32 - "on"
Cohesion: 0.33
Nodes (5): name, on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (60): animate(), m_inverse(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher() (+52 more)

### Community 34 - "act_option"
Cohesion: 0.40
Nodes (4): act_option(), pair(), usual_answer(), wound()

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (33): ASIDE, BACK, DROP, ELBOW, find(), FWD, GRIP, HOVER (+25 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.08
Nodes (28): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+20 more)

### Community 38 - "rig.rs"
Cohesion: 0.05
Nodes (66): along(), back(), Beast, Drive, flat(), furthest(), Leg, mean() (+58 more)

### Community 39 - "with"
Cohesion: 0.05
Nodes (47): if, needs, permissions, runs-on, steps, defaults, runs-on, steps (+39 more)

### Community 40 - ".add_loose"
Cohesion: 0.22
Nodes (11): DRAWN, DT, most_of(), named_end(), Plan, Rod, Side, Solid (+3 more)

### Community 41 - "performer"
Cohesion: 0.20
Nodes (21): add_gaits(), add_performers(), beast_legs(), beast_show(), corners(), box_through(), expand_act(), face_wall() (+13 more)

### Community 42 - "around.rs"
Cohesion: 0.12
Nodes (24): around(), below(), curve(), Local, look(), Made, put(), spot() (+16 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "rest_world"
Cohesion: 0.23
Nodes (10): active(), around(), End, Flight, mix(), Plan, Plan, M4 (+2 more)

### Community 45 - ".clips"
Cohesion: 0.31
Nodes (3): model(), read(), Scene<'a>

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (21): boat(), loose_in(), named(), Spin, at(), Keys, part(), Phase (+13 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.20
Nodes (14): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+6 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "broken.rs"
Cohesion: 0.36
Nodes (5): counts_and_offsets_past_the_end_are_told(), run(), SCENE, what_is_not_a_list_or_points_to_nothing_is_told(), with()

### Community 51 - "glb.rs"
Cohesion: 0.11
Nodes (9): BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, SkinData (+1 more)

### Community 52 - "climb.rs"
Cohesion: 0.16
Nodes (13): FINE, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.36
Nodes (3): Build, Going, Hold

### Community 54 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 55 - "tests/anim.rs"
Cohesion: 0.06
Nodes (40): plan(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), BEAST, borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins() (+32 more)

### Community 56 - ".pose"
Cohesion: 0.14
Nodes (9): Arm, Aside, From, Leg, part(), Performer, Pose, q_mul() (+1 more)

### Community 57 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 58 - "anim/face.rs"
Cohesion: 0.13
Nodes (15): around(), EYES, Gaze, Head, NECK, EyeBone, Said, Sight (+7 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Mouth"
Cohesion: 0.38
Nodes (5): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.17
Nodes (8): is_eye(), is_jaw(), Jaw, JawBone, Plan, script_name(), Span, Plan

### Community 65 - "hold.rs"
Cohesion: 0.06
Nodes (23): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Hand, Hold (+15 more)

### Community 66 - "site.py"
Cohesion: 0.24
Nodes (5): code(), lines(), main(), motion(), painted()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".add_ride"
Cohesion: 0.25
Nodes (3): heading(), Mounted, Plan

### Community 69 - "V3"
Cohesion: 0.11
Nodes (20): Aim, Dodge, Loose, Swung, corners(), inward(), Thing, Stance (+12 more)

### Community 70 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 71 - ".mesh"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 72 - "places"
Cohesion: 0.83
Nodes (3): belt(), places(), surface()

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 75 - "Part"
Cohesion: 0.33
Nodes (6): Part, Brow, Eye, Finger, Head, Mouth

### Community 76 - "lang.rs"
Cohesion: 0.10
Nodes (29): answer_blows(), ANSWERS, BELT, blow(), Bone, bring_partners(), called(), Dangle (+21 more)

### Community 77 - "Action"
Cohesion: 0.24
Nodes (3): Action, ACTIONS, STILL

### Community 80 - "main.rs"
Cohesion: 0.29
Nodes (9): demo(), Fail, godot_import(), HELP, main(), picture(), pictures(), read_input() (+1 more)

### Community 81 - ".barrow_carried"
Cohesion: 0.24
Nodes (9): rolls(), Barrow, flat(), Plan, tipped(), Plan, Plan, m_dir() (+1 more)

### Community 82 - ".at"
Cohesion: 0.20
Nodes (11): cut_short(), goes_low(), Seg, shake(), close(), struck_with(), Table, table() (+3 more)

### Community 83 - "AimTarget"
Cohesion: 0.67
Nodes (3): AimTarget, Node, Point

### Community 84 - "Wall"
Cohesion: 0.08
Nodes (24): through(), along(), CHANGE, fetch(), GRAB, IN, OUT, THERE (+16 more)

### Community 85 - "paddle.rs"
Cohesion: 0.21
Nodes (6): aims(), grip_of(), head_end(), Paddle, Plan, plies()

### Community 86 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 88 - "stance.rs"
Cohesion: 0.06
Nodes (39): Grasp, knee(), turn_to(), Show, Beast, Person, Aim, aim() (+31 more)

### Community 89 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 90 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 91 - "json"
Cohesion: 0.31
Nodes (9): a_name_inside_a_longer_one_is_not_said(), a_turn_comes_off_unless_a_clip_of_the_model_counts_on_it(), fixed(), Glb, own(), part(), says(), settle() (+1 more)

### Community 94 - "m_trs"
Cohesion: 0.15
Nodes (14): about(), blend(), face_rotation(), Hitch, laid(), Beast, leg_of(), Pose (+6 more)

### Community 95 - "origin.rs"
Cohesion: 0.36
Nodes (5): moved(), shift(), still(), the_same_motion_however_the_model_is_put_together(), wrapped()

### Community 96 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 101 - ".at"
Cohesion: 0.17
Nodes (7): catmull_rom(), Curve, thin(), flat(), Plan, straight(), Curve

### Community 102 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 103 - "near.rs"
Cohesion: 0.60
Nodes (3): hint(), slips(), the_nearest_word_is_named_and_a_far_one_is_not()

## Knowledge Gaps
- **129 isolated node(s):** `Act`, `Jump`, `Line`, `Stay`, `Plan` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 452 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `render.rs`, `close`, `src/beat.rs`, `fbx.rs`, `lang.rs`, `m_dir`, `rest_world`, `src/anim.rs`, `src/face.rs`, `Plan`, `.crouched`, `Q`, `.at`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `.add_loose`, `performer`, `around.rs`, `rest_world`, `.clips`, `Ride`, `parse`, `build.rs`, `glb.rs`, `climb.rs`, `Going`, `tests/anim.rs`, `.pose`, `Way`, `anim/face.rs`, `.add_faces`, `hold.rs`, `.add_ride`, `Pivot`, `.mesh`, `places`, `Node`, `lang.rs`, `.arrow_at`, `.barrow_carried`, `.at`, `AimTarget`, `Wall`, `paddle.rs`, `stance.rs`, `FaceNode`, `json`, `m_trs`, `.at`, `BeastDoing`?**
  _High betweenness centrality (0.212) - this node is a cross-community bridge._
- **Are the 249 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 249 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Act`, `Jump`, `Line` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `steps` be split into smaller, more focused modules?**
  _Cohesion score 0.0524390243902439 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `glb.rs` to `render.rs`, `close`, `src/beat.rs`, `.bake`, `unpack.rs`, `fbx.rs`, `m_dir`, `rest_world`, `src/anim.rs`, `Plan`, `Q`, `.keep_clear`, `rig.rs`, `.add_loose`, `performer`, `around.rs`, `rest_world`, `.clips`, `Ride`, `tests/anim.rs`, `.add_faces`, `.add_ride`, `V3`, `.mesh`, `places`, `.barrow_carried`, `Wall`, `paddle.rs`, `stance.rs`, `json`, `origin.rs`, `.at`?**
  _High betweenness centrality (0.101) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08200290275761973 - nodes in this community are weakly interconnected._