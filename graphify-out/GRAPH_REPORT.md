# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~236,350 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 139 file(s) not represented in the graph (top: .glb 63, .kimilti 57, .kpr 7)
- WARNING: 139 of 302 files seen (46%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1873 nodes · 7317 edges · 85 communities (73 shown, 12 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1772 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3daa9cbf`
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
- m_dir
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
- src/anim.rs
- .strike
- make_songs.py
- src/face.rs
- check_secrets.py
- Glb
- .crouched
- .add_ride
- animate
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- Plan
- fbx.rs
- .at
- around.rs
- Doing
- Plan
- borrow.rs
- face_wall
- From
- parse
- build.rs
- replay
- bow.rs
- Curve
- Going
- Pivot
- Ease
- .swept
- Paddle
- Seg
- lang.rs
- Chan
- Part
- Joint
- .watch
- .drawn
- Action
- gif.rs
- Doing
- Part
- By
- Prop
- hold/ride.rs
- Action
- Node
- Scene<'_>
- .add_faces
- tests/anim.rs
- Facing
- is
- .arrow_at
- Performer
- gear.rs
- Way
- V3
- act_option

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 197 edges
3. `m_point()` - 184 edges
4. `Glb` - 154 edges
5. `scale()` - 131 edges
6. `M4` - 129 edges
7. `m_mul()` - 108 edges
8. `m_inverse()` - 107 edges
9. `norm()` - 106 edges
10. `dot()` - 106 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `opens_and_closes_doors_lids_and_levers()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (85 total, 12 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.07
Nodes (19): End, Flight, Hand, Hold, Meet, Pour, TIPPED, PUT (+11 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.11
Nodes (16): around(), EYES, FaceNode, Faces, Gaze, Hand, Head, Morphs (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "unpack.rs"
Cohesion: 0.12
Nodes (26): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, attributes(), done_with() (+18 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - "Ride"
Cohesion: 0.06
Nodes (33): through(), fetch(), at(), Keys, part(), Phase, Down, Fall (+25 more)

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

### Community 11 - "m_dir"
Cohesion: 0.13
Nodes (18): part(), find_node(), bend(), tips(), doing(), is_blade(), Plan, head_end() (+10 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (19): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+11 more)

### Community 13 - "parse_with"
Cohesion: 0.14
Nodes (33): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+25 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.12
Nodes (36): plan(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes() (+28 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.19
Nodes (33): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), catmull_rom(), climb_curve(), expand_act() (+25 more)

### Community 24 - ".strike"
Cohesion: 0.16
Nodes (10): ease(), Busy, Butt, Carried, Dies, tilt(), Low, Moves (+2 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 31 - "animate"
Cohesion: 0.12
Nodes (28): animate(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), a_weapon_stays_up_whatever_the_rest_does(), borrowed_clips_keep_their_pose_and_their_feet(), build_runs_forma_when_available(), climbs_a_pole_and_slides_down() (+20 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (40): m_point(), sub(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other() (+32 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (31): Aside, ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER (+23 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (26): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (45): DRAWN, DT, Loose, most_of(), named_end(), Plan, Side, SUB (+37 more)

### Community 39 - "Plan"
Cohesion: 0.11
Nodes (24): between(), carry(), Feet, Gait, Goals, LOOK, moment(), moves() (+16 more)

### Community 40 - "fbx.rs"
Cohesion: 0.12
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+10 more)

### Community 41 - ".at"
Cohesion: 0.14
Nodes (22): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), bones(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand(), every_move_is_smooth_stays_above_the_floor_and_comes_back(), gets_up_from_where_it_fell(), leaps_and_rolls_go_where_they_are_sent() (+14 more)

### Community 42 - "around.rs"
Cohesion: 0.47
Nodes (9): around(), below(), curve(), Local, look(), Made, put(), spot() (+1 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Plan"
Cohesion: 0.25
Nodes (3): Plan, Foot, Plan

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (34): along(), back(), Beast, Drive, furthest(), Leg, Body, Clip (+26 more)

### Community 46 - "face_wall"
Cohesion: 0.28
Nodes (5): box_through(), thin(), face_wall(), floor_of(), own_bounds()

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "replay"
Cohesion: 0.25
Nodes (14): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+6 more)

### Community 51 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 57 - "Paddle"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 58 - "Seg"
Cohesion: 0.11
Nodes (14): active(), Aim, AimTarget, Node, Point, cut_short(), goes_low(), Seg (+6 more)

### Community 59 - "lang.rs"
Cohesion: 0.29
Nodes (15): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+7 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 63 - ".watch"
Cohesion: 0.28
Nodes (7): is_eye(), is_jaw(), Sight, Around, Node, Point, Way

### Community 64 - ".drawn"
Cohesion: 0.28
Nodes (3): Carried, Plan, State

### Community 65 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Part"
Cohesion: 0.25
Nodes (8): Part, Brow, Eye, EyeBone, Finger, Head, JawBone, Mouth

### Community 69 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 70 - "Prop"
Cohesion: 0.22
Nodes (9): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text (+1 more)

### Community 71 - "hold/ride.rs"
Cohesion: 0.32
Nodes (4): boat(), loose_in(), named(), Spin

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Scene<'_>"
Cohesion: 0.15
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 75 - ".add_faces"
Cohesion: 0.18
Nodes (10): Jaw, Plan, script_name(), a_mouth_says_turkish_as_it_is_written(), babble(), blinks(), Face, felt_in() (+2 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.07
Nodes (29): a_blade_lands_where_it_is_aimed_and_stops_there(), animated_gif_decodes_and_moves(), armed(), beast(), BEAST, beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+21 more)

### Community 77 - "Facing"
Cohesion: 0.50
Nodes (4): Facing, Ahead, Body, Turning

### Community 81 - "Performer"
Cohesion: 0.18
Nodes (4): From, l(), Performer, r()

### Community 82 - "gear.rs"
Cohesion: 0.25
Nodes (8): CHANGE, GRAB, IN, OUT, places(), surface(), THERE, Worn

### Community 83 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 85 - "V3"
Cohesion: 0.05
Nodes (106): Arm, Leg, Pose, about(), blend(), heads(), reach(), set() (+98 more)

### Community 92 - "act_option"
Cohesion: 0.17
Nodes (11): act_option(), as_beast(), Beast, BeastDoing, Act, Go, blow(), pair() (+3 more)

## Knowledge Gaps
- **128 isolated node(s):** `Beast`, `Node`, `Linear`, `Smooth`, `In` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 389 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `Ride`, `m_dir`, `src/beast.rs`, `parse_with`, `cubes`, `src/anim.rs`, `.strike`, `src/face.rs`, `Glb`, `.crouched`, `.add_ride`, `animate`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `Plan`, `fbx.rs`, `.at`, `around.rs`, `Plan`, `borrow.rs`, `face_wall`, `parse`, `build.rs`, `bow.rs`, `Curve`, `Going`, `Pivot`, `.swept`, `Paddle`, `Seg`, `.watch`, `hold/ride.rs`, `Node`, `Scene<'_>`, `.add_faces`, `tests/anim.rs`, `.arrow_at`, `Performer`, `gear.rs`, `Way`, `act_option`?**
  _High betweenness centrality (0.243) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Linear` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hold.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07200929152148665 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `m_dir`, `cubes`, `src/anim.rs`, `.strike`, `.add_ride`, `.keep_clear`, `rig.rs`, `Plan`, `fbx.rs`, `around.rs`, `borrow.rs`, `face_wall`, `.swept`, `.watch`, `Node`, `Scene<'_>`, `.add_faces`, `is`, `gear.rs`, `V3`?**
  _High betweenness centrality (0.093) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10804597701149425 - nodes in this community are weakly interconnected._