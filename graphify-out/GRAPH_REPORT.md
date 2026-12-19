# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~239,094 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 145 file(s) not represented in the graph (top: .glb 66, .kimilti 60, .kpr 7)
- WARNING: 145 of 311 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1882 nodes · 7399 edges · 97 communities (86 shown, 11 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1796 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `6f5ff285`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- .swept
- src/beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- cubes
- src/anim.rs
- .add_faces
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
- animate
- borrow.rs
- Ride
- From
- parse
- build.rs
- .play_beast
- .strike
- Curve
- Going
- Pivot
- m_inverse
- .add_ride
- add
- Ease
- lang.rs
- Chan
- Part
- M4
- gif.rs
- Act
- hold.rs
- FaceNode
- Doing
- Performer
- find_node
- Prop
- skin.rs
- Action
- Node
- Joint
- .head
- tests/anim.rs
- Mouth
- .add_loose
- Glb
- .take
- .add_shot
- scale
- BeastDoing
- .value
- add_performers
- Source
- gear.rs
- .at
- Scene<'_>
- .paddle_at
- through
- Action
- .at
- .new
- .overrule
- Follow

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 202 edges
3. `m_point()` - 190 edges
4. `Glb` - 155 edges
5. `scale()` - 132 edges
6. `M4` - 130 edges
7. `m_mul()` - 113 edges
8. `m_inverse()` - 112 edges
9. `norm()` - 109 edges
10. `dot()` - 108 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `figure_line_names_the_parts_once()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (97 total, 11 thin omitted)

### Community 0 - "replay"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.13
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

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

### Community 12 - "src/beast.rs"
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "lang.rs"
Cohesion: 0.14
Nodes (33): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+25 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.16
Nodes (30): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+22 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.16
Nodes (24): AimTarget, Node, Point, arm_guards(), climb_curve(), expand_beast(), expand_walk(), Foot (+16 more)

### Community 24 - ".add_faces"
Cohesion: 0.20
Nodes (5): Hand, Now, Span, blinks(), shut()

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Q"
Cohesion: 0.12
Nodes (24): reach(), back(), flat(), mean(), Source, knee(), turn(), back() (+16 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - ".moved_at"
Cohesion: 0.11
Nodes (18): active(), Aim, Stay, cut_short(), Cord, Flight, Spin, Solid (+10 more)

### Community 31 - "scale"
Cohesion: 0.25
Nodes (3): Aside, Leg, Pose

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (50): m_point(), sub(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_four_legged_one_turns_round_where_it_stands_and_into_a_new_way(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it() (+42 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.05
Nodes (38): Arm, ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP (+30 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (29): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+21 more)

### Community 39 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+10 more)

### Community 41 - ".at"
Cohesion: 0.16
Nodes (20): a_stick_swings_with_the_hand_and_a_ball_flies(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), climbs_a_pole_and_slides_down(), every_beast_move_is_smooth_stays_above_the_floor_and_comes_back(), fbx_files_say_things_in_more_than_one_place() (+12 more)

### Community 42 - "about"
Cohesion: 0.13
Nodes (35): around(), below(), curve(), Local, look(), Made, put(), spot() (+27 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "animate"
Cohesion: 0.10
Nodes (23): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), attach_errors_and_validity(), build_runs_forma_when_available(), clips_become_separate_animations(), clips_come_out_of_fbx_files(), davula_plays_on_each_drum_hit() (+15 more)

### Community 45 - "borrow.rs"
Cohesion: 0.21
Nodes (14): along(), Body, corners(), Drive, far_end(), files(), Limb, measure() (+6 more)

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (21): boat(), loose_in(), named(), up_from_the_ground(), at(), Keys, part(), Phase (+13 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - ".play_beast"
Cohesion: 0.15
Nodes (4): Beast, Drive, furthest(), Leg

### Community 51 - ".strike"
Cohesion: 0.09
Nodes (17): Busy, Butt, Carried, corners(), Dies, Facing, Ahead, Body (+9 more)

### Community 52 - "Curve"
Cohesion: 0.16
Nodes (12): FINE, Gait, Hold, Leg, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "m_inverse"
Cohesion: 0.17
Nodes (7): rolls(), Barrow, flat(), Plan, doing(), Plan, m_inverse()

### Community 56 - ".add_ride"
Cohesion: 0.28
Nodes (3): heading(), Mounted, Plan

### Community 57 - "add"
Cohesion: 0.11
Nodes (26): Feet, plant(), Grasp, Aim, aim(), arms(), By, Body (+18 more)

### Community 58 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 59 - "lang.rs"
Cohesion: 0.23
Nodes (13): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+5 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "M4"
Cohesion: 0.14
Nodes (18): about(), blend(), Plan, worlds(), Hitch, around(), tipped(), laid() (+10 more)

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - "Act"
Cohesion: 0.23
Nodes (12): part(), Plan, Plan, Plan, Plan, performer(), rest_world(), seat_height() (+4 more)

### Community 65 - "hold.rs"
Cohesion: 0.08
Nodes (15): Hand, Hold, Meet, Pour, TIPPED, PUT, smooth(), Blade (+7 more)

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Performer"
Cohesion: 0.19
Nodes (4): From, l(), Performer, r()

### Community 69 - "find_node"
Cohesion: 0.25
Nodes (16): beast_legs(), beast_show(), box_through(), expand_act(), face_partners(), face_wall(), find_node(), floor_of() (+8 more)

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "skin.rs"
Cohesion: 0.12
Nodes (11): By, All, Corner, Face, Point, Corner, Layer, letters() (+3 more)

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - ".head"
Cohesion: 0.16
Nodes (13): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+5 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.07
Nodes (32): aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), bones(), both_face_each_other_whoever_begins(), camera_view_preview() (+24 more)

### Community 77 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 78 - ".add_loose"
Cohesion: 0.17
Nodes (11): DRAWN, DT, Loose, most_of(), named_end(), Plan, Side, SUB (+3 more)

### Community 79 - "Glb"
Cohesion: 0.11
Nodes (8): BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 80 - ".take"
Cohesion: 0.40
Nodes (6): bend(), is_blade(), Size, size(), thing(), turn_to()

### Community 81 - ".add_shot"
Cohesion: 0.23
Nodes (3): Plan, Shot, tips()

### Community 82 - "scale"
Cohesion: 0.14
Nodes (22): frame_turn(), face_rotation(), flat(), Plan, head_end(), Plan, Dodge, drawer() (+14 more)

### Community 83 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 85 - "add_performers"
Cohesion: 0.15
Nodes (5): add_gaits(), add_performers(), Plan, Track, uneven()

### Community 86 - "Source"
Cohesion: 0.21
Nodes (10): Clip, clip_names(), clips(), Keys, Kin, Four, Two, lend() (+2 more)

### Community 87 - "gear.rs"
Cohesion: 0.19
Nodes (11): CHANGE, fetch(), GRAB, IN, OUT, places(), State, surface() (+3 more)

### Community 88 - ".at"
Cohesion: 0.24
Nodes (5): catmull_rom(), Curve, thin(), straight(), Curve

### Community 89 - "Scene<'_>"
Cohesion: 0.32
Nodes (4): file_name(), last(), Paints, Scene<'_>

### Community 90 - ".paddle_at"
Cohesion: 0.29
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 91 - "through"
Cohesion: 0.25
Nodes (7): ARROW, through(), along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 92 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 94 - ".new"
Cohesion: 0.33
Nodes (5): every_move_is_smooth_stays_above_the_floor_and_comes_back(), leaps_and_rolls_go_where_they_are_sent(), moves_mirror_follow_on_and_loop(), Played, standing_feet_do_not_slide_in_a_move()

### Community 96 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

## Knowledge Gaps
- **128 isolated node(s):** `Beast`, `Node`, `Linear`, `Smooth`, `In` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 389 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `.moved_at` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `.swept`, `src/beast.rs`, `lang.rs`, `cubes`, `src/anim.rs`, `src/face.rs`, `Q`, `.crouched`, `scale`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `.at`, `about`, `borrow.rs`, `parse`, `build.rs`, `.play_beast`, `.strike`, `Curve`, `Going`, `Pivot`, `m_inverse`, `.add_ride`, `add`, `M4`, `Act`, `hold.rs`, `FaceNode`, `Performer`, `find_node`, `skin.rs`, `Node`, `.head`, `tests/anim.rs`, `.add_loose`, `Glb`, `.take`, `.add_shot`, `scale`, `BeastDoing`, `gear.rs`, `.at`, `.paddle_at`, `through`?**
  _High betweenness centrality (0.205) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Linear` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13333333333333333 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `anim/face.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `.swept`, `cubes`, `src/anim.rs`, `.add_faces`, `Q`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `borrow.rs`, `.play_beast`, `.strike`, `m_inverse`, `.add_ride`, `add`, `M4`, `Act`, `find_node`, `skin.rs`, `Node`, `.head`, `.add_loose`, `.take`, `.add_shot`, `scale`, `add_performers`, `Source`, `gear.rs`, `Scene<'_>`?**
  _High betweenness centrality (0.115) - this node is a cross-community bridge._
- **Are the 45 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 45 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08200290275761973 - nodes in this community are weakly interconnected._