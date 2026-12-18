# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 66 files · ~229,089 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 131 file(s) not represented in the graph (top: .glb 59, .kimilti 53, .kpr 7)
- WARNING: 131 of 287 files seen (46%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1836 nodes · 7072 edges · 89 communities (79 shown, 10 thin omitted)
- Extraction: 77% EXTRACTED · 23% INFERRED · 0% AMBIGUOUS · INFERRED: 1637 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `be4e8fd4`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- hold.rs
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- Ride
- README.md
- with
- with
- bug.yml
- .total
- src/beast.rs
- parse_with
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- cubes
- Glb
- hold/ride.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- .play_beast
- .crouched
- scale
- .act
- on
- sub
- kımıltı yol haritası
- act.rs
- .add_shot
- Kind
- rig.rs
- about
- fbx.rs
- .at
- .clips
- Doing
- m_mul
- borrow.rs
- .add_ride
- From
- parse
- build.rs
- replay
- bow.rs
- Curve
- Going
- Pivot
- loose.rs
- animate
- M4
- Seg
- lang.rs
- Chan
- Part
- Joint
- lang.rs
- Part
- V3
- gif.rs
- Doing
- FaceNode
- .play
- Prop
- Wall
- Action
- Node
- Scene<'_>
- .add_faces
- tests/anim.rs
- Act
- Ease
- wall.rs
- .pose
- Performer
- through
- Way
- LookAt
- Q
- .value
- Follow
- Plan

## God Nodes (most connected - your core abstractions)
1. `V3` - 275 edges
2. `sub()` - 189 edges
3. `m_point()` - 170 edges
4. `Glb` - 150 edges
5. `scale()` - 127 edges
6. `M4` - 122 edges
7. `dot()` - 100 edges
8. `m_mul()` - 100 edges
9. `m_inverse()` - 99 edges
10. `norm()` - 95 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (89 total, 10 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.08
Nodes (16): Cord, End, Flight, Meet, aims(), grip_of(), Paddle, plies() (+8 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.10
Nodes (21): around(), EYES, Gaze, Hand, Head, is_eye(), is_jaw(), NECK (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, Prim, SkinData (+35 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - "Ride"
Cohesion: 0.23
Nodes (3): part(), Ride, .FLOOR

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

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.17
Nodes (26): Tempo, axis(), beats(), Change, Dangle, fold(), Heading, is_vec() (+18 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.20
Nodes (23): attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), forma_files_take_z_up_offsets() (+15 more)

### Community 23 - "Glb"
Cohesion: 0.13
Nodes (38): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), catmull_rom(), climb_curve(), expand_act() (+30 more)

### Community 24 - "hold/ride.rs"
Cohesion: 0.15
Nodes (11): boat(), loose_in(), named(), Spin, Phase, Down, Fall, Leap (+3 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - ".play_beast"
Cohesion: 0.15
Nodes (8): Beast, Drive, flat(), furthest(), Leg, mean(), Source, origin()

### Community 29 - ".crouched"
Cohesion: 0.27
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "scale"
Cohesion: 0.11
Nodes (31): heads(), frame_turn(), knee(), laid(), head_end(), Dodge, drawer(), handle() (+23 more)

### Community 31 - ".act"
Cohesion: 0.34
Nodes (4): Beast, Build, leg_of(), Pose

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (41): m_point(), sub(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other() (+33 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.07
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - ".add_shot"
Cohesion: 0.16
Nodes (5): Plan, Shot, tips(), size(), Plan

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (24): as_beast(), Beast, BeastDoing, Act, Go, face_side(), Kind, Act (+16 more)

### Community 38 - "rig.rs"
Cohesion: 0.17
Nodes (29): Limbs, animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers (+21 more)

### Community 39 - "about"
Cohesion: 0.14
Nodes (32): about(), around(), below(), curve(), Local, look(), Made, put() (+24 more)

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+12 more)

### Community 41 - ".at"
Cohesion: 0.11
Nodes (36): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+28 more)

### Community 42 - ".clips"
Cohesion: 0.33
Nodes (3): model(), read(), Scene<'a>

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "m_mul"
Cohesion: 0.17
Nodes (11): part(), active(), rolls(), Hand, Hold, Plan, Plan, Plan (+3 more)

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (33): Clip, clip_names(), clips(), corners(), far_end(), files(), Keys, Kin (+25 more)

### Community 46 - ".add_ride"
Cohesion: 0.22
Nodes (3): heading(), Mounted, Plan

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.16
Nodes (6): nanos(), run_forma(), split_combined(), Path, Walk, combined_file_splits_at_the_motion_line()

### Community 50 - "replay"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.15
Nodes (10): Doing, Act, Going, Gait, Going, Hold, Pace, Gallop (+2 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "loose.rs"
Cohesion: 0.17
Nodes (10): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+2 more)

### Community 56 - "animate"
Cohesion: 0.11
Nodes (23): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), armed(), attach_errors_and_validity(), both_face_each_other_whoever_begins(), build_runs_forma_when_available() (+15 more)

### Community 57 - "M4"
Cohesion: 0.22
Nodes (12): box_through(), around(), mix(), Plan, local_matrix(), Plan, Solid, own_bounds() (+4 more)

### Community 58 - "Seg"
Cohesion: 0.08
Nodes (18): Aim, AimTarget, Node, Point, goes_low(), Seg, shake(), Show (+10 more)

### Community 59 - "lang.rs"
Cohesion: 0.25
Nodes (16): find(), answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt() (+8 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 63 - "lang.rs"
Cohesion: 0.14
Nodes (16): act_option(), ANSWERS, Around, BELT, blow(), Bone, DRAGS, pair() (+8 more)

### Community 64 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, Finger, Head, Jaw, Mouth

### Community 65 - "V3"
Cohesion: 0.08
Nodes (45): ease(), Grasp, Measured, joints(), Aim, arm(), arms(), By (+37 more)

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "FaceNode"
Cohesion: 0.24
Nodes (3): FaceNode, Faces, Morphs

### Community 69 - ".play"
Cohesion: 0.26
Nodes (9): along(), back(), Body, Drive, Limb, measure(), pair_up(), turn() (+1 more)

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.24
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Scene<'_>"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 75 - ".add_faces"
Cohesion: 0.18
Nodes (10): JawBone, Plan, script_name(), a_mouth_says_turkish_as_it_is_written(), babble(), blinks(), Face, felt_in() (+2 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.07
Nodes (29): plan(), animated_gif_decodes_and_moves(), BEAST, borrowed_clips_keep_their_pose_and_their_feet(), camera_view_preview(), climb_errors_and_warnings(), Clip, close_to() (+21 more)

### Community 77 - "Act"
Cohesion: 0.35
Nodes (6): bend(), doing(), is_blade(), Size, thing(), Act

### Community 78 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 79 - "wall.rs"
Cohesion: 0.17
Nodes (12): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+4 more)

### Community 80 - ".pose"
Cohesion: 0.23
Nodes (8): Arm, Aside, Leg, Pose, euler(), add(), q_axis_angle(), q_mul()

### Community 81 - "Performer"
Cohesion: 0.18
Nodes (4): From, l(), Performer, r()

### Community 82 - "through"
Cohesion: 0.28
Nodes (8): through(), at(), Keys, Seat, Bike, Car, Saddle, Wheel

### Community 83 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 84 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

### Community 85 - "Q"
Cohesion: 0.14
Nodes (17): set(), face_rotation(), Hitch, Plan, back(), Rod, around(), Plan (+9 more)

### Community 87 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 89 - "Plan"
Cohesion: 0.11
Nodes (10): Plan, Foot, Plan, ends_low(), let_go(), Local, UP, Track (+2 more)

## Knowledge Gaps
- **128 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Take` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 388 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `parse_with`, `cubes`, `Glb`, `hold/ride.rs`, `src/face.rs`, `.play_beast`, `scale`, `.act`, `sub`, `.add_shot`, `Kind`, `rig.rs`, `about`, `fbx.rs`, `.at`, `.clips`, `m_mul`, `borrow.rs`, `.add_ride`, `parse`, `build.rs`, `bow.rs`, `Curve`, `Going`, `Pivot`, `loose.rs`, `M4`, `Seg`, `lang.rs`, `lang.rs`, `FaceNode`, `.play`, `Node`, `Scene<'_>`, `.add_faces`, `tests/anim.rs`, `Act`, `.pose`, `Performer`, `Way`, `LookAt`, `Q`, `Plan`?**
  _High betweenness centrality (0.220) - this node is a cross-community bridge._
- **Are the 232 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 232 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hold.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07575757575757576 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `anim/face.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `cubes`, `.play_beast`, `scale`, `sub`, `.add_shot`, `rig.rs`, `about`, `fbx.rs`, `.clips`, `m_mul`, `borrow.rs`, `.add_ride`, `M4`, `Seg`, `V3`, `.play`, `Scene<'_>`, `.add_faces`, `tests/anim.rs`, `Act`, `Q`, `Plan`?**
  _High betweenness centrality (0.111) - this node is a cross-community bridge._
- **Are the 39 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 39 INFERRED edges - model-reasoned connections that need verification._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10080645161290322 - nodes in this community are weakly interconnected._