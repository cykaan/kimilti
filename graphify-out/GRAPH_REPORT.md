# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 68 files · ~246,227 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 153 file(s) not represented in the graph (top: .glb 70, .kimilti 64, .kpr 7)
- WARNING: 153 of 322 files seen (48%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1901 nodes · 7566 edges · 99 communities (87 shown, 12 thin omitted)
- Extraction: 75% EXTRACTED · 25% INFERRED · 0% AMBIGUOUS · INFERRED: 1881 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `be83296b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- borrow.rs
- README.md
- with
- with
- bug.yml
- m_mul
- src/beast.rs
- parse_motion
- main.rs
- add
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- tests/anim.rs
- find_node
- scale
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- Seg
- .of
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- Limbs
- fbx.rs
- .new
- around.rs
- Doing
- bow.rs
- Wall
- Ride
- lib.rs
- parse
- build.rs
- .strike
- close
- Curve
- Going
- Pivot
- m_dir
- .clips
- stance.rs
- loose.rs
- Motion
- Chan
- Part
- swing.rs
- gif.rs
- .add_faces
- hold.rs
- FaceNode
- Doing
- Measured
- Hold
- Prop
- .mesh
- Action
- Node
- Joint
- Part
- Glb
- .add_barrow
- M4
- Plan
- animate
- Q
- Ease
- Meet
- .value
- paddle.rs
- .add_ride
- strike.rs
- rise.rs
- BeastDoing
- V3
- src/anim.rs
- add_gaits
- .head
- Follow
- Loose
- Doing
- Mouth
- Together

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 216 edges
3. `m_point()` - 202 edges
4. `Glb` - 158 edges
5. `scale()` - 135 edges
6. `M4` - 132 edges
7. `m_mul()` - 121 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `dot()` - 113 edges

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
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (99 total, 12 thin omitted)

### Community 0 - "replay"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.14
Nodes (14): around(), EYES, Gaze, Head, NECK, Said, Sight, Around (+6 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (20): attributes(), done_with(), DRACO, draco(), From, From<'a>, indices(), lay() (+12 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

### Community 5 - "borrow.rs"
Cohesion: 0.13
Nodes (23): back(), Body, Clip, clip_names(), clips(), corners(), far_end(), files() (+15 more)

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

### Community 11 - "m_mul"
Cohesion: 0.20
Nodes (9): around(), End, Plan, mix(), Plan, Plan, rest_world(), m_mul() (+1 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_motion"
Cohesion: 0.10
Nodes (41): Tempo, split_combined(), act_option(), ANSWERS, Around, axis(), beats(), BELT (+33 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 15 - "add"
Cohesion: 0.22
Nodes (7): Arm, Aside, Leg, part(), Pose, about(), add()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "tests/anim.rs"
Cohesion: 0.07
Nodes (30): aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), armed(), BEAST, bones(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins(), camera_view_preview() (+22 more)

### Community 23 - "find_node"
Cohesion: 0.19
Nodes (24): add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), expand_act(), face_partners(), face_wall() (+16 more)

### Community 24 - "scale"
Cohesion: 0.16
Nodes (19): frame_turn(), face_rotation(), flat(), Plan, rolls(), handle(), Hinge, Plan (+11 more)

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
Cohesion: 0.19
Nodes (4): From, l(), Performer, r()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Seg"
Cohesion: 0.16
Nodes (8): thin(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve

### Community 31 - ".of"
Cohesion: 0.14
Nodes (23): plan(), a_stick_swings_with_the_hand_and_a_ball_flies(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), climbs_a_pole_and_slides_down(), every_beast_move_is_smooth_stays_above_the_floor_and_comes_back() (+15 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (56): joints(), m_inverse(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher() (+48 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.14
Nodes (14): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+6 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.16
Nodes (32): Limbs, animal_leg(), back_of(), end_of(), FEET, find(), find_among(), find_lender() (+24 more)

### Community 39 - "Limbs"
Cohesion: 0.16
Nodes (7): Beast, Drive, flat(), furthest(), Leg, mean(), Source

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+12 more)

### Community 41 - ".new"
Cohesion: 0.40
Nodes (4): every_move_is_smooth_stays_above_the_floor_and_comes_back(), leaps_and_rolls_go_where_they_are_sent(), moves_mirror_follow_on_and_loop(), standing_feet_do_not_slide_in_a_move()

### Community 42 - "around.rs"
Cohesion: 0.23
Nodes (14): around(), below(), curve(), Local, look(), Made, put(), spot() (+6 more)

### Community 43 - "Doing"
Cohesion: 0.14
Nodes (14): Doing, Close, Drag, Dress, doing(), Kick, Meet, Open (+6 more)

### Community 44 - "bow.rs"
Cohesion: 0.20
Nodes (9): ARROW, through(), along(), DRAWN, LOOSES, NOCKS, REACHES, tips() (+1 more)

### Community 45 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (20): boat(), loose_in(), named(), at(), Keys, part(), Phase, Down (+12 more)

### Community 47 - "lib.rs"
Cohesion: 0.15
Nodes (17): Report, Song, clips(), convert(), follow_energy(), follow_hits(), GODOT_IMPORT, grown() (+9 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - ".strike"
Cohesion: 0.14
Nodes (9): Busy, Butt, Carried, Dies, Plan, Worn, Moves, Plan (+1 more)

### Community 51 - "close"
Cohesion: 0.11
Nodes (37): a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), clips_become_separate_animations(), close() (+29 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+5 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (6): Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "m_dir"
Cohesion: 0.25
Nodes (8): bend(), is_blade(), head_end(), Plan, Size, size(), thing(), m_dir()

### Community 56 - ".clips"
Cohesion: 0.35
Nodes (3): model(), read(), Scene<'a>

### Community 57 - "stance.rs"
Cohesion: 0.10
Nodes (24): Grasp, Aim, By, Body, Gun, Hand, close(), EASE (+16 more)

### Community 58 - "loose.rs"
Cohesion: 0.24
Nodes (10): DRAWN, DT, most_of(), named_end(), Plan, Side, Solid, SUB (+2 more)

### Community 59 - "Motion"
Cohesion: 0.21
Nodes (17): find(), free_hand(), Act, answer_blows(), bring_partners(), called(), drag_along(), Figure (+9 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.15
Nodes (12): From, Back, Front, Left, Right, Part, Arm, Belly (+4 more)

### Community 62 - "swing.rs"
Cohesion: 0.50
Nodes (3): Dodge, drawer(), OPEN

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.16
Nodes (8): Hand, Now, Plan, Span, blinks(), felt_in(), hands_in(), shut()

### Community 65 - "hold.rs"
Cohesion: 0.18
Nodes (6): KICKED, TIPPED, PUT, STOPPED, TAKE, THROWN

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Measured"
Cohesion: 0.14
Nodes (14): ease(), Measured, belt(), Carried, CHANGE, GRAB, IN, OUT (+6 more)

### Community 69 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - ".mesh"
Cohesion: 0.11
Nodes (16): file_name(), By, All, Corner, Face, Point, Corner, cut() (+8 more)

### Community 72 - "Action"
Cohesion: 0.24
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.16
Nodes (12): Beast, Build, leg_of(), Pose, Joint, Arm, Forearm, Head (+4 more)

### Community 75 - "Part"
Cohesion: 0.18
Nodes (11): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+3 more)

### Community 76 - "Glb"
Cohesion: 0.12
Nodes (8): BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 77 - ".add_barrow"
Cohesion: 0.13
Nodes (6): flat(), Plan, tipped(), smooth(), Swing, Plan

### Community 78 - "M4"
Cohesion: 0.15
Nodes (8): Hitch, laid(), Plan, Shot, Flight, Fall, Thing, M4

### Community 79 - "Plan"
Cohesion: 0.31
Nodes (3): Moves, Plan, Played

### Community 80 - "animate"
Cohesion: 0.20
Nodes (14): animate(), a_gun_does_not_go_through_walls(), a_thing_from_the_belt_needs_a_free_hand(), build_runs_forma_when_available(), clips_come_out_of_fbx_files(), figure(), from_a_car_seat_it_takes_things_and_shoves_others_out(), looping_clips_are_named_so() (+6 more)

### Community 81 - "Q"
Cohesion: 0.13
Nodes (28): active(), blend(), along(), Drive, pair_up(), turn_to(), local_matrix(), back() (+20 more)

### Community 82 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 85 - "paddle.rs"
Cohesion: 0.67
Nodes (3): aims(), grip_of(), plies()

### Community 86 - ".add_ride"
Cohesion: 0.19
Nodes (4): heading(), Mounted, Plan, Plan

### Community 88 - "rise.rs"
Cohesion: 0.25
Nodes (6): Goals, around(), ends_low(), let_go(), Local, UP

### Community 89 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 90 - "V3"
Cohesion: 0.10
Nodes (31): between(), Feet, Gait, heads(), LOOK, moment(), moves(), Plan (+23 more)

### Community 91 - "src/anim.rs"
Cohesion: 0.15
Nodes (25): Aim, AimTarget, Node, Point, BARROW_BEND, catmull_rom(), climb_curve(), cut_short() (+17 more)

### Community 92 - "add_gaits"
Cohesion: 0.29
Nodes (3): add_gaits(), Track, uneven()

### Community 94 - "Follow"
Cohesion: 0.29
Nodes (5): Follow, Body, Foot, Turn, Link

### Community 96 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 97 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

## Knowledge Gaps
- **129 isolated node(s):** `kimilti`, `Around`, `Node`, `Plan`, `Plan` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 392 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `borrow.rs`, `m_mul`, `src/beast.rs`, `parse_motion`, `add`, `tests/anim.rs`, `find_node`, `scale`, `src/face.rs`, `Performer`, `.crouched`, `Seg`, `.of`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `Limbs`, `fbx.rs`, `around.rs`, `bow.rs`, `lib.rs`, `parse`, `build.rs`, `.strike`, `close`, `Curve`, `Going`, `Pivot`, `m_dir`, `.clips`, `stance.rs`, `loose.rs`, `Motion`, `swing.rs`, `FaceNode`, `Measured`, `Hold`, `.mesh`, `Node`, `Joint`, `Part`, `Glb`, `.add_barrow`, `M4`, `Q`, `Meet`, `.add_ride`, `strike.rs`, `BeastDoing`, `src/anim.rs`, `.head`, `Follow`, `Loose`, `Together`?**
  _High betweenness centrality (0.242) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `kimilti`, `Around`, `Node` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13970588235294118 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `borrow.rs`, `m_mul`, `find_node`, `scale`, `.of`, `.keep_clear`, `rig.rs`, `Limbs`, `fbx.rs`, `around.rs`, `lib.rs`, `.strike`, `m_dir`, `.clips`, `stance.rs`, `loose.rs`, `.add_faces`, `Measured`, `.mesh`, `Part`, `.add_barrow`, `M4`, `Q`, `.add_ride`, `rise.rs`, `V3`, `src/anim.rs`, `add_gaits`, `.head`?**
  _High betweenness centrality (0.122) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07878787878787878 - nodes in this community are weakly interconnected._