# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~241,006 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 147 file(s) not represented in the graph (top: .glb 67, .kimilti 61, .kpr 7)
- WARNING: 147 of 314 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1891 nodes · 7403 edges · 100 communities (86 shown, 14 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1794 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `70dd116e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- .play_beast
- README.md
- with
- with
- bug.yml
- m_inverse
- src/beast.rs
- parse_motion
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- cubes
- src/anim.rs
- Wall
- make_songs.py
- src/face.rs
- check_secrets.py
- Q
- .crouched
- .moved_at
- scale
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- act_option
- fbx.rs
- .at
- about
- Doing
- Hold
- borrow.rs
- Ride
- From
- parse
- build.rs
- smooth
- .add_stance
- Curve
- Going
- Pivot
- Glb
- .add_ride
- stance.rs
- Ease
- lang.rs
- Chan
- Part
- .add_shot
- gif.rs
- m_dir
- hold.rs
- FaceNode
- Doing
- .channels
- Pace
- Prop
- skin.rs
- Action
- Node
- Joint
- .add_faces
- figure
- .play
- .barrow_carried
- fold
- Plan
- M4
- V3
- loose.rs
- .value
- .take
- Part
- By
- .total
- Meet
- .paddle_at
- through
- .drawn
- Pour
- LookAt
- strike.rs
- Follow
- a_blade_lands_where_it_is_aimed_and_stops_there
- borrowed_clips_keep_their_pose_and_their_feet

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 206 edges
3. `m_point()` - 193 edges
4. `Glb` - 155 edges
5. `scale()` - 132 edges
6. `M4` - 131 edges
7. `m_mul()` - 116 edges
8. `m_inverse()` - 115 edges
9. `norm()` - 110 edges
10. `dot()` - 109 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (100 total, 14 thin omitted)

### Community 0 - "replay"
Cohesion: 0.23
Nodes (14): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+6 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.10
Nodes (21): around(), EYES, Gaze, Hand, Head, is_eye(), is_jaw(), NECK (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "unpack.rs"
Cohesion: 0.16
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - ".play_beast"
Cohesion: 0.13
Nodes (5): around(), Beast, Drive, Leg, Limbs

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

### Community 11 - "m_inverse"
Cohesion: 0.22
Nodes (7): flat(), Plan, rolls(), Plan, Plan, rest_world(), m_inverse()

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_motion"
Cohesion: 0.19
Nodes (21): Tempo, axis(), beats(), Change, Dangle, is_vec(), need_tempo(), num() (+13 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.06
Nodes (60): plan(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), BEAST (+52 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.15
Nodes (40): add_gaits(), add_performers(), AimTarget, Node, Point, arm_guards(), beast_legs(), beast_show() (+32 more)

### Community 24 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Q"
Cohesion: 0.14
Nodes (22): frame_turn(), face_rotation(), Hitch, around(), laid(), mix(), turn_to(), back() (+14 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - ".moved_at"
Cohesion: 0.18
Nodes (10): active(), Aim, cut_short(), Seg, shake(), Show, Beast, Person (+2 more)

### Community 31 - "scale"
Cohesion: 0.24
Nodes (4): Arm, Aside, part(), Pose

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.14
Nodes (50): animate(), m_point(), sub(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_face_of_parts_blinks_talks_and_frowns(), a_four_legged_one_turns_round_where_it_stands_and_into_a_new_way(), a_gun_does_not_go_through_walls() (+42 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (24): as_beast(), Beast, BeastDoing, Act, Go, face_side(), Kind, Act (+16 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (29): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+21 more)

### Community 39 - "act_option"
Cohesion: 0.40
Nodes (4): act_option(), pair(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+10 more)

### Community 41 - ".at"
Cohesion: 0.12
Nodes (32): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+24 more)

### Community 42 - "about"
Cohesion: 0.13
Nodes (31): below(), curve(), Local, look(), Made, put(), spot(), yaw() (+23 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

### Community 45 - "borrow.rs"
Cohesion: 0.18
Nodes (16): along(), Clip, clip_names(), clips(), corners(), Drive, files(), Keys (+8 more)

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (22): through(), boat(), loose_in(), named(), Spin, at(), Keys, part() (+14 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "smooth"
Cohesion: 0.28
Nodes (4): smooth(), drawer(), OPEN, Swing

### Community 51 - ".add_stance"
Cohesion: 0.29
Nodes (3): Busy, Moves, Plan

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+5 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Glb"
Cohesion: 0.15
Nodes (9): box_through(), thin(), face_wall(), local_matrix(), most_of(), Plan, usual(), own_bounds() (+1 more)

### Community 56 - ".add_ride"
Cohesion: 0.19
Nodes (3): heading(), Mounted, Plan

### Community 57 - "stance.rs"
Cohesion: 0.08
Nodes (34): ease(), Grasp, Aim, aim(), arm(), arms(), Butt, By (+26 more)

### Community 58 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 59 - "lang.rs"
Cohesion: 0.14
Nodes (23): answer_blows(), ANSWERS, BELT, Bend, blow(), Bone, bring_partners(), called() (+15 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): find(), Chan, Blink, Jaw, Mood, Open, Press, Purse (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - ".add_shot"
Cohesion: 0.16
Nodes (4): Plan, Shot, tips(), uneven()

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - "m_dir"
Cohesion: 0.23
Nodes (13): doing(), Plan, Plan, Plan, handle(), Plan, performer(), seat_height() (+5 more)

### Community 65 - "hold.rs"
Cohesion: 0.21
Nodes (7): End, Flight, PUT, TAKE, THROWN, Bearer, Together

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".channels"
Cohesion: 0.20
Nodes (4): From, l(), Performer, r()

### Community 69 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "skin.rs"
Cohesion: 0.14
Nodes (10): file_name(), Corner, last(), Layer, letters(), Paints, Part, Scene<'_> (+2 more)

### Community 72 - "Action"
Cohesion: 0.24
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.19
Nodes (8): by_id(), model(), Node, parse(), pictures(), read(), Scene, Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - ".add_faces"
Cohesion: 0.21
Nodes (8): Jaw, Plan, script_name(), a_mouth_says_turkish_as_it_is_written(), babble(), Face, Mouth, speech()

### Community 76 - "figure"
Cohesion: 0.17
Nodes (12): every_move_is_smooth_stays_above_the_floor_and_comes_back(), figure(), figure_line_names_the_parts_once(), leaps_and_rolls_go_where_they_are_sent(), looping_clips_are_named_so(), moves_mirror_follow_on_and_loop(), skeleton_bones_are_found_or_named(), stable() (+4 more)

### Community 77 - ".play"
Cohesion: 0.21
Nodes (10): back(), Body, far_end(), Limb, measure(), origin(), parents_first(), pivot() (+2 more)

### Community 78 - ".barrow_carried"
Cohesion: 0.18
Nodes (4): Barrow, flat(), Plan, Plan

### Community 79 - "fold"
Cohesion: 0.17
Nodes (10): split_combined(), Around, fold(), Heading, parse_around(), parse_heading(), parse_play(), Play (+2 more)

### Community 80 - "Plan"
Cohesion: 0.31
Nodes (3): Moves, Plan, Played

### Community 81 - "M4"
Cohesion: 0.14
Nodes (14): about(), blend(), Plan, reach(), tipped(), mix(), Pose, place() (+6 more)

### Community 82 - "V3"
Cohesion: 0.09
Nodes (42): Leg, Feet, heads(), plant(), Stay, flat(), furthest(), mean() (+34 more)

### Community 83 - "loose.rs"
Cohesion: 0.21
Nodes (8): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, what_swings_is_told_by_whole_words()

### Community 85 - ".take"
Cohesion: 0.28
Nodes (7): floor_of(), bend(), is_blade(), head_end(), Size, size(), thing()

### Community 86 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, Finger, Head, JawBone, Mouth

### Community 87 - "By"
Cohesion: 0.40
Nodes (5): By, All, Corner, Face, Point

### Community 90 - ".paddle_at"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 91 - "through"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 92 - ".drawn"
Cohesion: 0.28
Nodes (3): Carried, Plan, State

### Community 94 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

### Community 96 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 97 - "a_blade_lands_where_it_is_aimed_and_stops_there"
Cohesion: 0.67
Nodes (3): a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), both_face_each_other_whoever_begins()

### Community 98 - "borrowed_clips_keep_their_pose_and_their_feet"
Cohesion: 0.67
Nodes (3): borrowed_clips_keep_their_pose_and_their_feet(), close_to(), models_come_out_of_fbx_files()

## Knowledge Gaps
- **128 isolated node(s):** `Take`, `Put`, `Throw`, `Open`, `Close` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 390 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `.play_beast`, `m_inverse`, `src/beast.rs`, `parse_motion`, `cubes`, `src/anim.rs`, `src/face.rs`, `Q`, `.crouched`, `.moved_at`, `scale`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `.at`, `about`, `Hold`, `borrow.rs`, `Ride`, `parse`, `build.rs`, `Curve`, `Going`, `Pivot`, `Glb`, `.add_ride`, `stance.rs`, `lang.rs`, `.add_shot`, `m_dir`, `hold.rs`, `FaceNode`, `.channels`, `skin.rs`, `Node`, `.add_faces`, `.play`, `.barrow_carried`, `M4`, `loose.rs`, `.take`, `Meet`, `.paddle_at`, `through`, `Pour`, `LookAt`, `strike.rs`, `borrowed_clips_keep_their_pose_and_their_feet`?**
  _High betweenness centrality (0.247) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Take`, `Put`, `Throw` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09879032258064516 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `anim/face.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `.play_beast`, `m_inverse`, `cubes`, `src/anim.rs`, `Q`, `sub`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `borrow.rs`, `.add_stance`, `.add_ride`, `stance.rs`, `.add_shot`, `m_dir`, `skin.rs`, `Node`, `.add_faces`, `.play`, `M4`, `V3`, `.take`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **Are the 45 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 45 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05835010060362173 - nodes in this community are weakly interconnected._