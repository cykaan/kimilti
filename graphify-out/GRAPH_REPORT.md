# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 64 files · ~221,187 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 121 file(s) not represented in the graph (top: .glb 54, .kimilti 48, .kpr 7)
- WARNING: 121 of 270 files seen (45%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1805 nodes · 6898 edges · 85 communities (74 shown, 11 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1546 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7314ba18`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Act
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- Ride
- README.md
- with
- with
- bug.yml
- .at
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
- .act
- make_songs.py
- src/face.rs
- check_secrets.py
- .strike
- .crouched
- stance.rs
- m_dir
- on
- sub
- kımıltı yol haritası
- act.rs
- gear.rs
- Kind
- rig.rs
- Plan
- src/anim.rs
- .at
- fbx.rs
- .add_shot
- about
- borrow.rs
- .mesh
- M4
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- lang.rs
- Curve
- Pace
- Pivot
- Build
- .play_beast
- .keep_clear
- Q
- lang.rs
- Chan
- Part
- Joint
- V3
- Limbs
- From
- gif.rs
- Doing
- FaceNode
- .add_faces
- Way
- Action
- Node
- Doing
- Part
- cubes
- .now
- .in_hand
- Prop
- add
- Leg
- LookAt
- Doing
- .value

## God Nodes (most connected - your core abstractions)
1. `V3` - 271 edges
2. `sub()` - 180 edges
3. `m_point()` - 163 edges
4. `Glb` - 147 edges
5. `scale()` - 122 edges
6. `M4` - 119 edges
7. `m_mul()` - 96 edges
8. `dot()` - 96 edges
9. `m_inverse()` - 95 edges
10. `norm()` - 91 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `a_blade_lands_where_it_is_aimed_and_stops_there()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (85 total, 11 thin omitted)

### Community 0 - "Act"
Cohesion: 0.13
Nodes (17): bend(), doing(), is_blade(), Paddle, PUT, Size, Blade, DODGES (+9 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - "Ride"
Cohesion: 0.05
Nodes (36): through(), boat(), loose_in(), named(), Spin, at(), Keys, part() (+28 more)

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

### Community 11 - ".at"
Cohesion: 0.09
Nodes (21): Aim, AimTarget, Node, Point, goes_low(), Seg, shake(), Show (+13 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "parse_with"
Cohesion: 0.21
Nodes (22): Tempo, axis(), beats(), Change, fold(), is_vec(), need_tempo(), num() (+14 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.10
Nodes (44): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor() (+36 more)

### Community 23 - "Glb"
Cohesion: 0.13
Nodes (26): add_gaits(), add_performers(), beast_legs(), beast_show(), box_through(), face_partners(), thin(), face_wall() (+18 more)

### Community 24 - ".act"
Cohesion: 0.33
Nodes (3): Beast, leg_of(), Pose

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - ".strike"
Cohesion: 0.17
Nodes (9): ease(), Busy, Butt, Carried, Dies, Fall, Low, out_of_sight() (+1 more)

### Community 29 - ".crouched"
Cohesion: 0.27
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "stance.rs"
Cohesion: 0.11
Nodes (21): Measured, joints(), arms(), By, Body, Gun, Hand, EASE (+13 more)

### Community 31 - "m_dir"
Cohesion: 0.22
Nodes (4): heading(), Mounted, Plan, m_dir()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.14
Nodes (39): m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other(), behind_cover_it_is_out_of_sight_until_it_looks() (+31 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (32): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+24 more)

### Community 36 - "gear.rs"
Cohesion: 0.13
Nodes (9): Carried, CHANGE, GRAB, IN, OUT, Plan, State, THERE (+1 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (25): as_beast(), Beast, BeastDoing, Act, Go, Bend, face_side(), Kind (+17 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (45): DRAWN, DT, Loose, most_of(), named_end(), Side, Solid, SUB (+37 more)

### Community 39 - "Plan"
Cohesion: 0.16
Nodes (17): between(), carry(), Gait, Goals, LOOK, moment(), moves(), set() (+9 more)

### Community 40 - "src/anim.rs"
Cohesion: 0.18
Nodes (22): arm_guards(), catmull_rom(), climb_curve(), Curve, expand_act(), expand_beast(), expand_walk(), front_of() (+14 more)

### Community 41 - ".at"
Cohesion: 0.11
Nodes (36): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+28 more)

### Community 42 - "fbx.rs"
Cohesion: 0.10
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+12 more)

### Community 43 - ".add_shot"
Cohesion: 0.13
Nodes (11): ARROW, along(), Cord, DRAWN, laid(), LOOSES, NOCKS, Plan (+3 more)

### Community 44 - "about"
Cohesion: 0.43
Nodes (11): about(), around(), below(), curve(), Local, look(), Made, put() (+3 more)

### Community 45 - "borrow.rs"
Cohesion: 0.07
Nodes (30): along(), back(), Beast, Drive, Leg, Body, Clip, clip_names() (+22 more)

### Community 46 - ".mesh"
Cohesion: 0.10
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 47 - "M4"
Cohesion: 0.12
Nodes (17): around(), End, Flight, Hand, Hold, Meet, mix(), Plan (+9 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "lang.rs"
Cohesion: 0.12
Nodes (17): act_option(), ANSWERS, Around, BELT, blow(), Bone, Dangle, DRAGS (+9 more)

### Community 52 - "Curve"
Cohesion: 0.20
Nodes (10): FINE, Gait, Hold, Level, natural_cycles(), place(), stairs(), steepest() (+2 more)

### Community 53 - "Pace"
Cohesion: 0.38
Nodes (4): Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Build"
Cohesion: 0.31
Nodes (5): Build, Gait, Going, Hold, ride()

### Community 56 - ".play_beast"
Cohesion: 0.60
Nodes (3): flat(), mean(), Source

### Community 57 - ".keep_clear"
Cohesion: 0.15
Nodes (11): at(), bounds(), Carried, Few, Local, MANY, Solid, SOON (+3 more)

### Community 58 - "Q"
Cohesion: 0.10
Nodes (27): active(), blend(), turn(), face_rotation(), back(), Rod, around(), Plan (+19 more)

### Community 59 - "lang.rs"
Cohesion: 0.24
Nodes (13): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, is_four(), join_figures() (+5 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 63 - "V3"
Cohesion: 0.11
Nodes (36): heads(), reach(), furthest(), Grasp, knee(), Dodge, drawer(), handle() (+28 more)

### Community 64 - "Limbs"
Cohesion: 0.20
Nodes (7): measure(), ends_low(), let_go(), Local, UP, Face, Limbs

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 69 - ".add_faces"
Cohesion: 0.17
Nodes (8): Hand, Jaw, JawBone, Plan, script_name(), Span, blinks(), felt_in()

### Community 71 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 72 - "Action"
Cohesion: 0.24
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 75 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 76 - "cubes"
Cohesion: 0.08
Nodes (28): plan(), a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), BEAST, both_face_each_other_whoever_begins(), climb_errors_and_warnings(), Clip, FEET (+20 more)

### Community 77 - ".now"
Cohesion: 0.32
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "add"
Cohesion: 0.11
Nodes (17): Arm, Aside, Channels, From, Leg, part(), Performer, Pose (+9 more)

### Community 82 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

### Community 83 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

## Knowledge Gaps
- **126 isolated node(s):** `Bounce`, `Hop`, `In`, `Linear`, `Out` (+121 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 382 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Act`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `Ride`, `.at`, `parse_with`, `cubes`, `Glb`, `.act`, `src/face.rs`, `.strike`, `stance.rs`, `m_dir`, `sub`, `Kind`, `rig.rs`, `Plan`, `src/anim.rs`, `.at`, `fbx.rs`, `.add_shot`, `about`, `borrow.rs`, `.mesh`, `M4`, `parse`, `build.rs`, `lang.rs`, `Curve`, `Pivot`, `Build`, `.play_beast`, `.keep_clear`, `Q`, `Limbs`, `FaceNode`, `Node`, `cubes`, `.in_hand`, `add`, `Leg`, `LookAt`?**
  _High betweenness centrality (0.184) - this node is a cross-community bridge._
- **Are the 228 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 228 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Bounce`, `Hop`, `In` to the rest of the system?**
  _126 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Act` be split into smaller, more focused modules?**
  _Cohesion score 0.12561576354679804 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `Act`, `render.rs`, `unpack.rs`, `src/beat.rs`, `cubes`, `.strike`, `stance.rs`, `m_dir`, `sub`, `gear.rs`, `rig.rs`, `Plan`, `src/anim.rs`, `fbx.rs`, `.add_shot`, `about`, `borrow.rs`, `.mesh`, `M4`, `.keep_clear`, `Q`, `V3`, `Limbs`, `.add_faces`, `Node`, `cubes`?**
  _High betweenness centrality (0.100) - this node is a cross-community bridge._
- **Are the 35 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 35 INFERRED edges - model-reasoned connections that need verification._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._