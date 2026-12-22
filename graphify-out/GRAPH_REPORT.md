# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 77 files · ~260,979 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 180 file(s) not represented in the graph (top: .kimilti 88, .glb 71, .kpr 8)
- WARNING: 180 of 360 files seen (50%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 2063 nodes · 7810 edges · 104 communities (92 shown, 12 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1864 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `de6bc981`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- steps
- render.rs
- close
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
- broken.rs
- m_dir
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- find_node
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
- parse_motion
- act.rs
- .keep_clear
- Kind
- rig.rs
- with
- .play_beast
- Glb
- around.rs
- Doing
- rest_world
- Hold
- Ride
- From
- parse
- build.rs
- stance.rs
- glb.rs
- Curve
- Going
- Ease
- animate
- .pose
- stance.rs
- anim/face.rs
- gear.rs
- Chan
- Part
- image.rs
- gif.rs
- .add_faces
- hold.rs
- site.py
- Doing
- .add_ride
- V3
- Pivot
- .mesh
- .bake
- Node
- Joint
- Part
- lang.rs
- Action
- .add_shot
- .value
- main.rs
- .barrow_carried
- .at
- .play_beast
- Wall
- paddle.rs
- hold/ride.rs
- .channels
- .strike
- FaceNode
- Pace
- json
- credit.rs
- bow.rs
- M4
- origin.rs
- Contributing to kımıltı
- Gait
- By
- Phase
- Action
- .total
- BeastDoing
- near.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 292 edges
2. `sub()` - 217 edges
3. `m_point()` - 203 edges
4. `Glb` - 169 edges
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
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (104 total, 12 thin omitted)

### Community 0 - "replay"
Cohesion: 0.29
Nodes (12): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+4 more)

### Community 1 - "steps"
Cohesion: 0.05
Nodes (40): outputs, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+32 more)

### Community 2 - "render.rs"
Cohesion: 0.14
Nodes (20): Prim, animated_gif(), Bounds, contact_sheet(), Corners, crc32(), Fb, linear() (+12 more)

### Community 3 - "close"
Cohesion: 0.07
Nodes (52): plan(), a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), bottom_pivot_keeps_the_base_on_the_floor() (+44 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.06
Nodes (59): files(), Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend() (+51 more)

### Community 5 - "borrow.rs"
Cohesion: 0.11
Nodes (16): Clip, Keys, Kin, Four, Two, lend(), Lent, Limb (+8 more)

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
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+9 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "lang.rs"
Cohesion: 0.19
Nodes (14): Around, Change, Dangle, fold(), Heading, parse(), parse_around(), parse_change() (+6 more)

### Community 14 - "broken.rs"
Cohesion: 0.14
Nodes (8): counts_and_offsets_past_the_end_are_told(), run(), SCENE, what_is_not_a_list_or_points_to_nothing_is_told(), with(), a_move_over_standing_about_is_no_mistake(), the_demo_runs_without_a_warning(), the_page_holds_everything_itself()

### Community 15 - "m_dir"
Cohesion: 0.32
Nodes (6): heading(), Size, handle(), Plan, m_dir(), q_rot()

### Community 21 - "example_gifs.py"
Cohesion: 0.23
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "find_node"
Cohesion: 0.12
Nodes (15): box_through(), thin(), face_wall(), find_node(), floor_of(), Plan, Plan, Plan (+7 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.14
Nodes (42): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), BARROW_BEND (+34 more)

### Community 24 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (33): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+25 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.52
Nodes (4): findings(), git(), scan_history(), scan_tree()

### Community 28 - "Plan"
Cohesion: 0.12
Nodes (20): between(), carry(), Feet, Gait, Goals, LOOK, moment(), moves() (+12 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Q"
Cohesion: 0.17
Nodes (18): Leg, along(), back(), Drive, frame_turn(), pair_up(), face_rotation(), turn_to() (+10 more)

### Community 31 - ".at"
Cohesion: 0.11
Nodes (36): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+28 more)

### Community 32 - "on"
Cohesion: 0.33
Nodes (5): name, on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (55): m_inverse(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend() (+47 more)

### Community 34 - "parse_motion"
Cohesion: 0.21
Nodes (15): Tempo, act_option(), axis(), beats(), is_vec(), need_tempo(), num(), pair() (+7 more)

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.15
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.09
Nodes (44): DRAWN, DT, Loose, most_of(), named_end(), Plan, Side, SUB (+36 more)

### Community 39 - "with"
Cohesion: 0.05
Nodes (47): if, needs, permissions, runs-on, steps, defaults, runs-on, steps (+39 more)

### Community 40 - ".play_beast"
Cohesion: 0.16
Nodes (3): Beast, Drive, Leg

### Community 41 - "Glb"
Cohesion: 0.16
Nodes (8): clip_names(), clips(), corners(), far_end(), pivot(), way_to(), head_end(), Glb

### Community 42 - "around.rs"
Cohesion: 0.45
Nodes (10): around(), below(), curve(), Local, look(), Made, put(), spot() (+2 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "rest_world"
Cohesion: 0.30
Nodes (3): End, Plan, rest_world()

### Community 45 - "Hold"
Cohesion: 0.13
Nodes (7): Hand, Hold, smooth(), drawer(), OPEN, Swing, Wrist

### Community 46 - "Ride"
Cohesion: 0.19
Nodes (7): through(), at(), Keys, part(), Ride, .FLOOR, Wheel

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "stance.rs"
Cohesion: 0.11
Nodes (18): Grasp, Measured, around(), ends_low(), joints(), let_go(), Local, UP (+10 more)

### Community 51 - "glb.rs"
Cohesion: 0.14
Nodes (7): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 52 - "Curve"
Cohesion: 0.30
Nodes (11): Curve, FINE, Hold, Level, natural_cycles(), ride(), stairs(), steepest() (+3 more)

### Community 54 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 55 - "animate"
Cohesion: 0.10
Nodes (28): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins() (+20 more)

### Community 56 - ".pose"
Cohesion: 0.21
Nodes (5): Arm, Aside, part(), Performer, Pose

### Community 57 - "stance.rs"
Cohesion: 0.12
Nodes (26): reach(), knee(), heading(), Aim, aim(), arm(), arms(), By (+18 more)

### Community 58 - "anim/face.rs"
Cohesion: 0.10
Nodes (19): around(), EYES, Gaze, Hand, Head, is_eye(), is_jaw(), NECK (+11 more)

### Community 59 - "gear.rs"
Cohesion: 0.14
Nodes (9): Carried, CHANGE, GRAB, IN, OUT, Plan, State, THERE (+1 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "image.rs"
Cohesion: 0.24
Nodes (12): halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges(), Pixels (+4 more)

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.26
Nodes (4): Jaw, JawBone, Plan, script_name()

### Community 65 - "hold.rs"
Cohesion: 0.11
Nodes (12): KICKED, Meet, Pour, TIPPED, PUT, STOPPED, Blade, DODGES (+4 more)

### Community 66 - "site.py"
Cohesion: 0.24
Nodes (5): code(), lines(), main(), motion(), painted()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 69 - "V3"
Cohesion: 0.13
Nodes (18): heads(), furthest(), tips(), Dodge, Hinge, corners(), belt(), fetch() (+10 more)

### Community 70 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 71 - ".mesh"
Cohesion: 0.16
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 73 - "Node"
Cohesion: 0.17
Nodes (8): by_id(), model(), Node, parse(), pictures(), read(), Scene, Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 76 - "lang.rs"
Cohesion: 0.11
Nodes (26): answer_blows(), ANSWERS, BELT, Bend, blow(), Bone, bring_partners(), called() (+18 more)

### Community 77 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 78 - ".add_shot"
Cohesion: 0.16
Nodes (8): bend(), Plan, Shot, doing(), is_blade(), size(), Plan, thing()

### Community 80 - "main.rs"
Cohesion: 0.26
Nodes (10): demo(), Fail, godot_import(), HELP, main(), picture(), pictures(), read_input() (+2 more)

### Community 81 - ".barrow_carried"
Cohesion: 0.30
Nodes (6): flat(), rolls(), Barrow, flat(), Plan, tipped()

### Community 82 - ".at"
Cohesion: 0.20
Nodes (8): active(), cut_short(), goes_low(), Seg, shake(), walk_offset(), add(), lerp()

### Community 83 - ".play_beast"
Cohesion: 0.22
Nodes (7): flat(), mean(), Source, Body, origin(), turn(), Link

### Community 84 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 85 - "paddle.rs"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 86 - "hold/ride.rs"
Cohesion: 0.18
Nodes (9): boat(), loose_in(), named(), Spin, up_from_the_ground(), Seat, Bike, Car (+1 more)

### Community 87 - ".channels"
Cohesion: 0.20
Nodes (4): find(), From, l(), r()

### Community 88 - ".strike"
Cohesion: 0.11
Nodes (15): ease(), Show, Beast, Person, Busy, Butt, Carried, Dies (+7 more)

### Community 89 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 90 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 91 - "json"
Cohesion: 0.42
Nodes (5): fixed(), own(), says(), settle(), world()

### Community 93 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 94 - "M4"
Cohesion: 0.10
Nodes (24): about(), blend(), Hitch, Plan, around(), laid(), Flight, mix() (+16 more)

### Community 95 - "origin.rs"
Cohesion: 0.26
Nodes (9): Wrap, Clamp, Mirror, Repeat, moved(), shift(), still(), the_same_motion_however_the_model_is_put_together() (+1 more)

### Community 96 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 98 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 99 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Down, Fall, Leap, On, Slump, Up

### Community 100 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 102 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 103 - "near.rs"
Cohesion: 0.60
Nodes (3): hint(), slips(), the_nearest_word_is_named_and_a_far_one_is_not()

## Knowledge Gaps
- **130 isolated node(s):** `Beast`, `Node`, `Glb`, `Jump`, `Line` (+125 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 452 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `render.rs`, `close`, `src/beat.rs`, `borrow.rs`, `src/beast.rs`, `lang.rs`, `m_dir`, `find_node`, `src/anim.rs`, `src/face.rs`, `Plan`, `.crouched`, `Q`, `.at`, `sub`, `parse_motion`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `.play_beast`, `Glb`, `around.rs`, `rest_world`, `Hold`, `parse`, `build.rs`, `stance.rs`, `glb.rs`, `Curve`, `Going`, `animate`, `.pose`, `stance.rs`, `anim/face.rs`, `hold.rs`, `.add_ride`, `Pivot`, `.mesh`, `Node`, `lang.rs`, `.add_shot`, `.barrow_carried`, `.at`, `.play_beast`, `paddle.rs`, `hold/ride.rs`, `.strike`, `FaceNode`, `bow.rs`, `M4`, `Gait`, `BeastDoing`?**
  _High betweenness centrality (0.216) - this node is a cross-community bridge._
- **Are the 249 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 249 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Glb` to the rest of the system?**
  _130 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `steps` be split into smaller, more focused modules?**
  _Cohesion score 0.0524390243902439 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `close`, `src/beat.rs`, `borrow.rs`, `unpack.rs`, `fbx.rs`, `m_dir`, `find_node`, `src/anim.rs`, `Plan`, `.keep_clear`, `rig.rs`, `.play_beast`, `around.rs`, `rest_world`, `stance.rs`, `glb.rs`, `stance.rs`, `gear.rs`, `.add_faces`, `.add_ride`, `V3`, `.mesh`, `.bake`, `Node`, `.add_shot`, `.barrow_carried`, `.strike`, `json`, `M4`, `origin.rs`?**
  _High betweenness centrality (0.092) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.14193548387096774 - nodes in this community are weakly interconnected._