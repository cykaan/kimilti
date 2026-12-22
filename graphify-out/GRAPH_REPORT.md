# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 72 files · ~252,960 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 156 file(s) not represented in the graph (top: .glb 71, .kimilti 64, .kpr 8)
- WARNING: 156 of 330 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1985 nodes · 7645 edges · 101 communities (88 shown, 13 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1856 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d26d4970`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- Sight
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
- m_dir
- src/anim.rs
- Prop
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- scale
- .at
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- with
- .barrow_carried
- Glb
- V3
- Doing
- m_mul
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
- .strike
- Measured
- stance.rs
- anim/face.rs
- lang.rs
- Chan
- Part
- Pace
- gif.rs
- .add_faces
- hold.rs
- Ease
- Doing
- .add_ride
- Hold
- loose.rs
- .mesh
- Action
- Node
- Joint
- Part
- Motion
- smooth
- M4
- .value
- around.rs
- Q
- .at
- .bake
- Plan
- paddle.rs
- start.rs
- json
- .drawn
- BeastDoing
- credit.rs
- attributes
- bow.rs
- Way
- part
- AimTarget
- Meet
- Mouth
- Pour
- swing.rs
- strike.rs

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
- `a_mistyped_word_is_answered_with_the_one_that_was_meant()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (101 total, 13 thin omitted)

### Community 0 - "replay"
Cohesion: 0.23
Nodes (14): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+6 more)

### Community 1 - "Sight"
Cohesion: 0.29
Nodes (6): Gaze, Sight, Around, Node, Point, Way

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "tests/anim.rs"
Cohesion: 0.06
Nodes (35): a_blade_lands_where_it_is_aimed_and_stops_there(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), borrowed_clips_keep_their_pose_and_their_feet() (+27 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (50): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+42 more)

### Community 5 - "borrow.rs"
Cohesion: 0.12
Nodes (24): along(), Body, Clip, clip_names(), clips(), corners(), Drive, far_end() (+16 more)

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
Cohesion: 0.22
Nodes (16): done_with(), DRACO, draco(), filter(), From, lay(), meshopt(), NAMES (+8 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.14
Nodes (20): Around, axis(), Change, Dangle, Heading, is_vec(), num(), parse() (+12 more)

### Community 14 - "main.rs"
Cohesion: 0.29
Nodes (9): demo(), Fail, godot_import(), HELP, main(), picture(), pictures(), read_input() (+1 more)

### Community 15 - "add"
Cohesion: 0.30
Nodes (5): Arm, Leg, Pose, shoulders(), add()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_dir"
Cohesion: 0.13
Nodes (17): bend(), doing(), is_blade(), Plan, Size, size(), Plan, handle() (+9 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.15
Nodes (43): add_gaits(), add_performers(), arm_guards(), BARROW_BEND, beast_legs(), beast_show(), box_through(), catmull_rom() (+35 more)

### Community 24 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.19
Nodes (5): find(), From, l(), Performer, r()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "scale"
Cohesion: 0.13
Nodes (27): reach(), frame_turn(), Grasp, knee(), face_rotation(), flat(), Plan, head_end() (+19 more)

### Community 31 - ".at"
Cohesion: 0.10
Nodes (38): plan(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones() (+30 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (57): Foot, points(), animate(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground() (+49 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.07
Nodes (43): Beast, Drive, flat(), furthest(), Leg, mean(), Source, Limbs (+35 more)

### Community 39 - "with"
Cohesion: 0.05
Nodes (47): if, needs, permissions, runs-on, steps, defaults, runs-on, steps (+39 more)

### Community 40 - ".barrow_carried"
Cohesion: 0.24
Nodes (6): Hitch, rolls(), Barrow, flat(), Plan, m_inverse()

### Community 41 - "Glb"
Cohesion: 0.12
Nodes (9): BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, SkinData (+1 more)

### Community 42 - "V3"
Cohesion: 0.18
Nodes (22): between(), carry(), Feet, Gait, Goals, heads(), LOOK, moment() (+14 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "m_mul"
Cohesion: 0.20
Nodes (9): active(), around(), End, mix(), Plan, Plan, Plan, m_mul() (+1 more)

### Community 45 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (22): boat(), loose_in(), named(), Spin, up_from_the_ground(), at(), Keys, part() (+14 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - "fold"
Cohesion: 0.53
Nodes (4): fold(), hint(), slips(), the_nearest_word_is_named_and_a_far_one_is_not()

### Community 51 - "close"
Cohesion: 0.11
Nodes (37): a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), clips_become_separate_animations(), close() (+29 more)

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 54 - "Limbs"
Cohesion: 0.25
Nodes (6): around(), ends_low(), joints(), let_go(), Local, UP

### Community 55 - ".strike"
Cohesion: 0.18
Nodes (7): ease(), Busy, Carried, Low, Moves, out_of_sight(), Plan

### Community 56 - "Measured"
Cohesion: 0.18
Nodes (15): through(), Measured, along(), belt(), CHANGE, fetch(), GRAB, IN (+7 more)

### Community 57 - "stance.rs"
Cohesion: 0.11
Nodes (21): Aim, Butt, By, Body, Gun, Hand, close(), Dies (+13 more)

### Community 58 - "anim/face.rs"
Cohesion: 0.12
Nodes (13): around(), EYES, FaceNode, Faces, Hand, Morphs, NECK, Now (+5 more)

### Community 59 - "lang.rs"
Cohesion: 0.12
Nodes (24): Tempo, act_option(), ANSWERS, beats(), BELT, blow(), Bone, DRAGS (+16 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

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
Cohesion: 0.18
Nodes (6): Head, is_eye(), is_jaw(), Plan, Span, thin()

### Community 65 - "hold.rs"
Cohesion: 0.18
Nodes (8): Flight, KICKED, PUT, STOPPED, TAKE, THROWN, Bearer, Together

### Community 66 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".add_ride"
Cohesion: 0.26
Nodes (3): heading(), Mounted, Plan

### Community 69 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

### Community 70 - "loose.rs"
Cohesion: 0.15
Nodes (12): DRAWN, DT, Loose, most_of(), named_end(), Plan, Side, Solid (+4 more)

### Community 71 - ".mesh"
Cohesion: 0.11
Nodes (16): file_name(), By, All, Corner, Face, Point, Corner, cut() (+8 more)

### Community 72 - "Action"
Cohesion: 0.24
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.12
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - "Part"
Cohesion: 0.17
Nodes (12): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+4 more)

### Community 76 - "Motion"
Cohesion: 0.13
Nodes (22): free_hand(), answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt() (+14 more)

### Community 78 - "M4"
Cohesion: 0.16
Nodes (6): Plan, Shot, tips(), Thing, M4, M_ID

### Community 80 - "around.rs"
Cohesion: 0.27
Nodes (10): around(), below(), curve(), Local, look(), Made, put(), spot() (+2 more)

### Community 81 - "Q"
Cohesion: 0.14
Nodes (24): about(), blend(), back(), pair_up(), turn(), tipped(), laid(), local_matrix() (+16 more)

### Community 82 - ".at"
Cohesion: 0.13
Nodes (9): cut_short(), goes_low(), Seg, shake(), Show, Beast, Person, walk_offset() (+1 more)

### Community 83 - ".bake"
Cohesion: 0.19
Nodes (4): Moves, Plan, Played, uneven()

### Community 84 - "Plan"
Cohesion: 0.22
Nodes (3): Plan, Plan, Link

### Community 85 - "paddle.rs"
Cohesion: 0.33
Nodes (4): aims(), grip_of(), Paddle, plies()

### Community 86 - "start.rs"
Cohesion: 0.22
Nodes (3): a_move_over_standing_about_is_no_mistake(), the_demo_leaves_what_is_there_alone(), the_demo_runs_without_a_warning()

### Community 87 - "json"
Cohesion: 0.31
Nodes (5): counts_and_offsets_past_the_end_are_told(), run(), SCENE, what_is_not_a_list_or_points_to_nothing_is_told(), with()

### Community 88 - ".drawn"
Cohesion: 0.28
Nodes (3): Carried, Plan, State

### Community 89 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 91 - "attributes"
Cohesion: 0.39
Nodes (5): attributes(), From<'a>, indices(), put(), signed()

### Community 92 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 93 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 95 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 97 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 99 - "swing.rs"
Cohesion: 0.50
Nodes (3): Dodge, drawer(), OPEN

## Knowledge Gaps
- **129 isolated node(s):** `Around`, `Node`, `Jump`, `Line`, `Stay` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 422 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Sight`, `render.rs`, `tests/anim.rs`, `src/beat.rs`, `borrow.rs`, `fbx.rs`, `src/beast.rs`, `lang.rs`, `add`, `m_dir`, `src/anim.rs`, `src/face.rs`, `Performer`, `.crouched`, `scale`, `.at`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `.barrow_carried`, `Glb`, `m_mul`, `Ride`, `parse`, `close`, `Curve`, `Going`, `Limbs`, `.strike`, `Measured`, `stance.rs`, `anim/face.rs`, `lang.rs`, `.add_faces`, `hold.rs`, `.add_ride`, `Hold`, `loose.rs`, `.mesh`, `Node`, `Part`, `Motion`, `M4`, `around.rs`, `Q`, `.at`, `Plan`, `paddle.rs`, `BeastDoing`, `bow.rs`, `Way`, `part`, `AimTarget`, `Meet`, `Pour`, `swing.rs`, `strike.rs`?**
  _High betweenness centrality (0.222) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Around`, `Node`, `Jump` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08106219426974144 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `src/beat.rs`, `borrow.rs`, `unpack.rs`, `fbx.rs`, `m_dir`, `src/anim.rs`, `scale`, `.at`, `sub`, `.keep_clear`, `rig.rs`, `.barrow_carried`, `V3`, `m_mul`, `close`, `Limbs`, `.strike`, `Measured`, `stance.rs`, `.add_faces`, `.add_ride`, `.mesh`, `Node`, `Part`, `M4`, `around.rs`, `Q`, `.bake`?**
  _High betweenness centrality (0.115) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06363636363636363 - nodes in this community are weakly interconnected._