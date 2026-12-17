# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 63 files · ~200,809 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 99 file(s) not represented in the graph (top: .glb 43, .kimilti 37, .kpr 7)
- WARNING: 99 of 236 files seen (42%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1733 nodes · 6493 edges · 96 communities (82 shown, 14 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1387 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c2841cd1`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- .swing_all
- unpack.rs
- render.rs
- borrow.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- Act
- src/beast.rs
- parse_with
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- .add_ride
- anim/face.rs
- Going
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- V3
- skin.rs
- .play_beast
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- .swing
- .act
- Node
- plan_all
- .head
- .meet
- Prop
- .at
- parse
- build.rs
- Ride
- fbx.rs
- Curve
- Q
- Pivot
- V3
- Joint
- .fits
- .add_shot
- lang.rs
- Chan
- Part
- .value
- src/anim.rs
- Glb
- From
- gif.rs
- .drawn
- .crouched
- Ease
- .at
- Follow
- Action
- Doing
- lang.rs
- Performer
- cubes
- bow.rs
- sub
- M4
- replay
- .add_stance
- gear.rs
- lib.rs
- .bake
- .add_borrowed
- .of
- rise.rs
- Doing
- By
- Way
- Sight
- Way
- Faces
- Doing

## God Nodes (most connected - your core abstractions)
1. `V3` - 264 edges
2. `sub()` - 166 edges
3. `m_point()` - 144 edges
4. `Glb` - 143 edges
5. `scale()` - 117 edges
6. `M4` - 115 edges
7. `m_mul()` - 90 edges
8. `dot()` - 87 edges
9. `m_inverse()` - 86 edges
10. `add()` - 83 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `clips_go_every_way_facing_ahead()` --calls--> `square()`  [INFERRED]
  tests/anim.rs → src/anim/stance.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (96 total, 14 thin omitted)

### Community 0 - ".swing_all"
Cohesion: 0.23
Nodes (10): DRAWN, DT, most_of(), named_end(), Plan, Rod, Side, SUB (+2 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "borrow.rs"
Cohesion: 0.19
Nodes (16): along(), back(), Body, corners(), Drive, far_end(), files(), Limb (+8 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.12
Nodes (32): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+24 more)

### Community 5 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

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

### Community 11 - "Act"
Cohesion: 0.23
Nodes (11): bend(), doing(), is_blade(), Size, size(), drawer(), handle(), Hinge (+3 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.19
Nodes (23): Tempo, act_option(), axis(), beats(), Change, fold(), is_vec(), need_tempo() (+15 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 23 - "anim/face.rs"
Cohesion: 0.14
Nodes (12): around(), EYES, Hand, Head, NECK, Now, Said, Span (+4 more)

### Community 24 - "Going"
Cohesion: 0.23
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (33): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+25 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (32): a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins(), climb_errors_and_warnings(), close_to() (+24 more)

### Community 29 - "V3"
Cohesion: 0.11
Nodes (11): Stay, Dodge, Loose, Swung, joints(), shake(), Placing, Node (+3 more)

### Community 30 - "skin.rs"
Cohesion: 0.15
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 31 - ".play_beast"
Cohesion: 0.15
Nodes (7): Beast, Drive, flat(), furthest(), Leg, mean(), Source

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.09
Nodes (13): End, Flight, free_hand(), Hold, Meet, PUT, smooth(), Blade (+5 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (31): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+23 more)

### Community 36 - "stance.rs"
Cohesion: 0.09
Nodes (23): Grasp, By, Body, Gun, Hand, EASE, Facing, Ahead (+15 more)

### Community 37 - "Kind"
Cohesion: 0.08
Nodes (25): as_beast(), Beast, BeastDoing, Act, Go, Bend, face_side(), Kind (+17 more)

### Community 38 - "rig.rs"
Cohesion: 0.16
Nodes (32): is_eye(), is_jaw(), skeleton(), animal_leg(), end_of(), FEET, find(), find_among() (+24 more)

### Community 39 - "Plan"
Cohesion: 0.12
Nodes (34): about(), around(), below(), curve(), Local, look(), Made, put() (+26 more)

### Community 40 - ".swing"
Cohesion: 0.24
Nodes (5): Hand, heading(), Plan, Plan, Plan

### Community 41 - ".act"
Cohesion: 0.33
Nodes (3): Beast, leg_of(), Pose

### Community 42 - "Node"
Cohesion: 0.19
Nodes (8): by_id(), model(), Node, parse(), pictures(), read(), Scene, Scene<'a>

### Community 43 - "plan_all"
Cohesion: 0.24
Nodes (21): find(), add_performers(), arm_guards(), beast_show(), expand_act(), expand_beast(), face_partners(), face_wall() (+13 more)

### Community 44 - ".head"
Cohesion: 0.17
Nodes (12): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+4 more)

### Community 45 - ".meet"
Cohesion: 0.31
Nodes (3): Moves, Plan, Played

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - ".at"
Cohesion: 0.17
Nodes (15): catmull_rom(), climb_curve(), Curve, expand_walk(), goes(), is_climb(), leg_length(), pace_beasts() (+7 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.16
Nodes (9): at(), Keys, part(), Phase, Down, Fall, On, Up (+1 more)

### Community 51 - "fbx.rs"
Cohesion: 0.09
Nodes (19): BINARY, BROKEN, Bytes, DEPTH, is(), Moves, NONE, OLD (+11 more)

### Community 52 - "Curve"
Cohesion: 0.16
Nodes (13): FINE, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Q"
Cohesion: 0.18
Nodes (13): Arm, Leg, Pose, frame_turn(), FaceNode, back(), euler(), Q (+5 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "V3"
Cohesion: 0.15
Nodes (30): heads(), reach(), knee(), face_rotation(), turn_to(), heading(), Aim, aim() (+22 more)

### Community 56 - "Joint"
Cohesion: 0.22
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 57 - ".fits"
Cohesion: 0.15
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 58 - ".add_shot"
Cohesion: 0.25
Nodes (4): Plan, tips(), Plan, m_dir()

### Community 59 - "lang.rs"
Cohesion: 0.22
Nodes (13): answer_blows(), bring_partners(), called(), Figure, is_four(), join_figures(), mind_the_saddle(), Motion (+5 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "src/anim.rs"
Cohesion: 0.14
Nodes (16): add_gaits(), Aim, AimTarget, Node, Point, beast_legs(), box_through(), Foot (+8 more)

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.19
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".drawn"
Cohesion: 0.27
Nodes (3): Carried, Plan, State

### Community 68 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 70 - ".at"
Cohesion: 0.14
Nodes (22): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), bones(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand(), every_move_is_smooth_stays_above_the_floor_and_comes_back(), fbx_files_say_things_in_more_than_one_place(), gets_up_from_where_it_fell() (+14 more)

### Community 71 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 74 - "lang.rs"
Cohesion: 0.12
Nodes (16): ANSWERS, Around, blow(), Bone, Dangle, Heading, Look, LookAt (+8 more)

### Community 75 - "Performer"
Cohesion: 0.16
Nodes (5): Aside, From, l(), part(), Performer

### Community 76 - "cubes"
Cohesion: 0.12
Nodes (39): animate(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), build_runs_forma_when_available() (+31 more)

### Community 77 - "bow.rs"
Cohesion: 0.22
Nodes (8): ARROW, through(), along(), DRAWN, LOOSES, NOCKS, REACHES, fetch()

### Community 78 - "sub"
Cohesion: 0.20
Nodes (28): m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), behind_cover_it_is_out_of_sight_until_it_looks(), blows_land_on_the_other_figure() (+20 more)

### Community 79 - "M4"
Cohesion: 0.18
Nodes (19): active(), blend(), around(), laid(), Shot, mix(), Solid, Plan (+11 more)

### Community 80 - "replay"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 82 - "gear.rs"
Cohesion: 0.14
Nodes (9): Carried, Dies, CHANGE, GRAB, IN, OUT, THERE, tilt() (+1 more)

### Community 83 - "lib.rs"
Cohesion: 0.17
Nodes (16): Report, clips(), convert(), files(), follow_energy(), follow_hits(), grown(), ISO_VIEW (+8 more)

### Community 85 - ".add_borrowed"
Cohesion: 0.20
Nodes (10): Clip, clip_names(), clips(), Keys, Kin, Four, Two, lend() (+2 more)

### Community 86 - ".of"
Cohesion: 0.21
Nodes (15): plan(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), climbs_a_pole_and_slides_down(), every_beast_move_is_smooth_stays_above_the_floor_and_comes_back(), gets_over_walls_and_up_onto_them() (+7 more)

### Community 87 - "rise.rs"
Cohesion: 0.14
Nodes (10): around(), ends_low(), let_go(), Local, UP, Show, Beast, Person (+2 more)

### Community 88 - "Doing"
Cohesion: 0.22
Nodes (9): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+1 more)

### Community 89 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 90 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 91 - "Sight"
Cohesion: 0.29
Nodes (6): Gaze, Sight, Around, Node, Point, Way

### Community 92 - "Way"
Cohesion: 0.33
Nodes (6): Curve, Way, Bend, Jump, Line, Stay

### Community 94 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

## Knowledge Gaps
- **119 isolated node(s):** `Take`, `Put`, `Throw`, `Open`, `Close` (+114 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 371 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `.swing_all`, `render.rs`, `borrow.rs`, `Act`, `src/beast.rs`, `parse_with`, `.add_ride`, `Going`, `src/face.rs`, `tests/anim.rs`, `skin.rs`, `.play_beast`, `hold.rs`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `.swing`, `.act`, `Node`, `plan_all`, `.head`, `.at`, `parse`, `build.rs`, `fbx.rs`, `Curve`, `Q`, `Pivot`, `V3`, `.fits`, `.add_shot`, `src/anim.rs`, `Glb`, `.crouched`, `.at`, `lang.rs`, `Performer`, `cubes`, `bow.rs`, `sub`, `M4`, `gear.rs`, `lib.rs`, `.of`, `Way`, `Sight`?**
  _High betweenness centrality (0.231) - this node is a cross-community bridge._
- **Are the 221 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 221 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Take`, `Put`, `Throw` to the rest of the system?**
  _119 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08220211161387632 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `.swing_all`, `unpack.rs`, `render.rs`, `borrow.rs`, `Act`, `anim/face.rs`, `V3`, `skin.rs`, `.play_beast`, `stance.rs`, `rig.rs`, `Plan`, `.swing`, `Node`, `plan_all`, `.head`, `.at`, `fbx.rs`, `V3`, `.fits`, `.add_shot`, `src/anim.rs`, `M4`, `.add_stance`, `gear.rs`, `lib.rs`, `.bake`, `.add_borrowed`, `.of`, `rise.rs`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **Are the 29 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 29 INFERRED edges - model-reasoned connections that need verification._
- **Should `src/beat.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12280701754385964 - nodes in this community are weakly interconnected._