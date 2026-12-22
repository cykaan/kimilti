# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 70 files · ~247,922 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 153 file(s) not represented in the graph (top: .glb 70, .kimilti 64, .kpr 7)
- WARNING: 153 of 324 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1926 nodes · 7575 edges · 92 communities (83 shown, 9 thin omitted)
- Extraction: 75% EXTRACTED · 25% INFERRED · 0% AMBIGUOUS · INFERRED: 1856 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5227faf0`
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
- bug.yml
- Glb
- src/beast.rs
- lang.rs
- main.rs
- add
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- animate
- src/anim.rs
- performer
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- stance.rs
- .of
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- lib.rs
- m_inverse
- between.rs
- about
- Doing
- bow.rs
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
- Plan
- Measured
- .strike
- .bake
- Motion
- Chan
- Part
- .take
- gif.rs
- .add_faces
- hold.rs
- Ease
- Doing
- V3
- m_mul
- Body
- .mesh
- Action
- fbx.rs
- Joint
- Part
- .watch
- smooth
- M4
- Joint
- AimTarget
- Q
- .at
- Meet
- Pour
- paddle.rs
- Facing
- .add_ride
- BeastDoing
- Doing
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
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `run()` --calls--> `animate()`  [INFERRED]
  tests/broken.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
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

## Communities (92 total, 9 thin omitted)

### Community 0 - "replay"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.11
Nodes (16): around(), EYES, FaceNode, Faces, Gaze, Hand, Head, Morphs (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "tests/anim.rs"
Cohesion: 0.06
Nodes (38): aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), bones(), camera_view_preview(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand() (+30 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

### Community 5 - "borrow.rs"
Cohesion: 0.11
Nodes (23): furthest(), Clip, clip_names(), clips(), corners(), far_end(), files(), Keys (+15 more)

### Community 6 - "README.md"
Cohesion: 0.09
Nodes (20): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes, Kredi / Credit, kımıltı — rehber / full guide (+12 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "Glb"
Cohesion: 0.11
Nodes (8): BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (23): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+15 more)

### Community 13 - "lang.rs"
Cohesion: 0.11
Nodes (35): Tempo, act_option(), ANSWERS, axis(), beats(), BELT, Bone, Change (+27 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 15 - "add"
Cohesion: 0.22
Nodes (6): Arm, Aside, Leg, part(), Pose, add()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "animate"
Cohesion: 0.12
Nodes (19): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_gun_does_not_go_through_walls(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), armed(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins() (+11 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.17
Nodes (35): add_gaits(), arm_guards(), BARROW_BEND, beast_legs(), flat(), catmull_rom(), climb_curve(), expand_act() (+27 more)

### Community 24 - "performer"
Cohesion: 0.11
Nodes (13): add_performers(), beast_show(), box_through(), thin(), face_wall(), floor_of(), Plan, Plan (+5 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.17
Nodes (5): From, l(), Performer, r(), mean()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "stance.rs"
Cohesion: 0.12
Nodes (18): Aim, By, Body, Gun, Hand, close(), Dies, EASE (+10 more)

### Community 31 - ".of"
Cohesion: 0.15
Nodes (21): a_stick_swings_with_the_hand_and_a_ball_flies(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), climbs_a_pole_and_slides_down(), every_beast_move_is_smooth_stays_above_the_floor_and_comes_back(), fbx_files_say_things_in_more_than_one_place() (+13 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (53): m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend(), a_four_legged_one_turns_round_where_it_stands_and_into_a_new_way() (+45 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.07
Nodes (20): at(), bounds(), Carried, crosses(), Few, Local, MANY, Solid (+12 more)

### Community 37 - "Kind"
Cohesion: 0.07
Nodes (35): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+27 more)

### Community 38 - "rig.rs"
Cohesion: 0.06
Nodes (46): Beast, Drive, Leg, Source, DRAWN, DT, Loose, most_of() (+38 more)

### Community 39 - "lib.rs"
Cohesion: 0.14
Nodes (19): Report, Song, clips(), convert(), files(), follow_energy(), follow_hits(), GODOT_IMPORT (+11 more)

### Community 40 - "m_inverse"
Cohesion: 0.23
Nodes (9): flat(), Hitch, Plan, rolls(), Barrow, flat(), Plan, tipped() (+1 more)

### Community 41 - "between.rs"
Cohesion: 0.25
Nodes (15): between(), carry(), Feet, Gait, Goals, LOOK, moment(), moves() (+7 more)

### Community 42 - "about"
Cohesion: 0.26
Nodes (13): about(), around(), below(), curve(), Local, look(), Made, put() (+5 more)

### Community 43 - "Doing"
Cohesion: 0.14
Nodes (14): Doing, Close, Drag, Dress, doing(), Kick, Meet, Open (+6 more)

### Community 44 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 45 - "Wall"
Cohesion: 0.12
Nodes (17): through(), along(), fetch(), along(), EDGE, FOREVER, Hang, Along (+9 more)

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (21): boat(), loose_in(), named(), Spin, at(), Keys, part(), Phase (+13 more)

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
Cohesion: 0.21
Nodes (9): Around, fold(), Heading, parse_around(), parse_heading(), words(), hint(), slips() (+1 more)

### Community 51 - "close"
Cohesion: 0.11
Nodes (38): plan(), a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), clips_become_separate_animations() (+30 more)

### Community 52 - "Curve"
Cohesion: 0.18
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (6): Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Limbs"
Cohesion: 0.16
Nodes (9): measure(), around(), ends_low(), joints(), let_go(), Local, UP, Face (+1 more)

### Community 55 - "Plan"
Cohesion: 0.18
Nodes (3): Plan, Foot, Plan

### Community 56 - "Measured"
Cohesion: 0.24
Nodes (11): Measured, belt(), CHANGE, GRAB, IN, OUT, places(), surface() (+3 more)

### Community 57 - ".strike"
Cohesion: 0.19
Nodes (7): ease(), Busy, Butt, Carried, Low, out_of_sight(), Plan

### Community 58 - ".bake"
Cohesion: 0.18
Nodes (5): Moves, Plan, Played, Track, uneven()

### Community 59 - "Motion"
Cohesion: 0.19
Nodes (17): free_hand(), Act, answer_blows(), blow(), bring_partners(), called(), drag_along(), Figure (+9 more)

### Community 60 - "Chan"
Cohesion: 0.18
Nodes (13): find(), Chan, Blink, Jaw, Mood, Open, Press, Purse (+5 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - ".take"
Cohesion: 0.44
Nodes (5): bend(), is_blade(), Size, size(), thing()

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.20
Nodes (7): Jaw, JawBone, Plan, script_name(), blinks(), felt_in(), hands_in()

### Community 65 - "hold.rs"
Cohesion: 0.16
Nodes (8): KICKED, PUT, STOPPED, DODGES, TAKE, THROWN, Bearer, Together

### Community 66 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "V3"
Cohesion: 0.12
Nodes (33): heads(), reach(), frame_turn(), knee(), face_rotation(), head_end(), Dodge, handle() (+25 more)

### Community 69 - "m_mul"
Cohesion: 0.15
Nodes (14): active(), around(), End, Hand, Hold, mix(), Plan, Plan (+6 more)

### Community 70 - "Body"
Cohesion: 0.36
Nodes (5): along(), Body, Drive, Limb, pair_up()

### Community 71 - ".mesh"
Cohesion: 0.07
Nodes (35): file_name(), By, All, Corner, Face, Point, Corner, last() (+27 more)

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "fbx.rs"
Cohesion: 0.07
Nodes (34): BINARY, BROKEN, by_id(), Bytes, Bytes<'a>, Curve, DEPTH, model() (+26 more)

### Community 74 - "Joint"
Cohesion: 0.29
Nodes (4): Beast, Build, leg_of(), Pose

### Community 75 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 76 - ".watch"
Cohesion: 0.28
Nodes (7): is_eye(), is_jaw(), Sight, Around, Node, Point, Way

### Community 77 - "smooth"
Cohesion: 0.28
Nodes (4): smooth(), drawer(), OPEN, Swing

### Community 78 - "M4"
Cohesion: 0.12
Nodes (11): laid(), Plan, Shot, tips(), Flight, Solid, Placing, Skin (+3 more)

### Community 79 - "Joint"
Cohesion: 0.22
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 80 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 81 - "Q"
Cohesion: 0.14
Nodes (25): blend(), back(), Grasp, turn(), local_matrix(), back(), Plan, arm() (+17 more)

### Community 82 - ".at"
Cohesion: 0.13
Nodes (9): cut_short(), goes_low(), Seg, shake(), Show, Beast, Person, walk_offset() (+1 more)

### Community 85 - "paddle.rs"
Cohesion: 0.33
Nodes (4): aims(), grip_of(), Paddle, plies()

### Community 86 - "Facing"
Cohesion: 0.50
Nodes (4): Facing, Ahead, Body, Turning

### Community 87 - ".add_ride"
Cohesion: 0.20
Nodes (5): heading(), Mounted, Plan, Blade, Plan

### Community 89 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 96 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 97 - "Mouth"
Cohesion: 0.60
Nodes (5): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech(), talk_with_hands()

## Knowledge Gaps
- **129 isolated node(s):** `kimilti`, `Clamp`, `Mirror`, `Repeat`, `Camera` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 397 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `tests/anim.rs`, `borrow.rs`, `Glb`, `src/beast.rs`, `lang.rs`, `add`, `animate`, `src/anim.rs`, `performer`, `src/face.rs`, `Performer`, `.crouched`, `stance.rs`, `.of`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `lib.rs`, `m_inverse`, `between.rs`, `about`, `bow.rs`, `Wall`, `Ride`, `parse`, `close`, `Curve`, `Going`, `Limbs`, `Plan`, `Measured`, `.strike`, `Motion`, `.take`, `hold.rs`, `m_mul`, `Body`, `.mesh`, `fbx.rs`, `Joint`, `.watch`, `M4`, `AimTarget`, `Q`, `.at`, `Meet`, `Pour`, `paddle.rs`, `.add_ride`, `BeastDoing`?**
  _High betweenness centrality (0.227) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `kimilti`, `Clamp`, `Mirror` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10804597701149425 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `borrow.rs`, `src/anim.rs`, `performer`, `stance.rs`, `.keep_clear`, `rig.rs`, `lib.rs`, `m_inverse`, `between.rs`, `about`, `close`, `Limbs`, `Measured`, `.strike`, `.bake`, `.take`, `.add_faces`, `V3`, `m_mul`, `.mesh`, `fbx.rs`, `.watch`, `M4`, `Q`, `.add_ride`?**
  _High betweenness centrality (0.122) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08127721335268505 - nodes in this community are weakly interconnected._