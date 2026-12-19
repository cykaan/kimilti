# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~238,103 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 141 file(s) not represented in the graph (top: .glb 64, .kimilti 58, .kpr 7)
- WARNING: 141 of 305 files seen (46%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1876 nodes · 7356 edges · 90 communities (78 shown, 12 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1784 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9d9662d8`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- hold.rs
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- rest_world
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
- .add_stance
- make_songs.py
- src/face.rs
- check_secrets.py
- M4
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
- .play_beast
- stance.rs
- Curve
- Going
- Pivot
- m_inverse
- .add_ride
- Paddle
- .add_shot
- lang.rs
- Chan
- Part
- Joint
- gif.rs
- Act
- smooth
- FaceNode
- Doing
- Part
- skin.rs
- Prop
- Scene<'_>
- Action
- Node
- hold/ride.rs
- .add_faces
- tests/anim.rs
- plan
- bow.rs
- Glb
- V3
- Phase
- gear.rs
- BeastDoing
- .value
- borrowed_clips_keep_their_pose_and_their_feet
- draws_a_bow_and_shoots
- Pour
- Doing

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 199 edges
3. `m_point()` - 187 edges
4. `Glb` - 155 edges
5. `scale()` - 132 edges
6. `M4` - 129 edges
7. `m_mul()` - 110 edges
8. `m_inverse()` - 109 edges
9. `norm()` - 107 edges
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
- `figure_line_names_the_parts_once()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (90 total, 12 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.18
Nodes (9): End, Flight, PUT, Blade, DODGES, TAKE, THROWN, Bearer (+1 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (17): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, EyeBone (+9 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (41): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+33 more)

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

### Community 11 - "rest_world"
Cohesion: 0.18
Nodes (6): active(), floor_of(), flat(), rolls(), Plan, rest_world()

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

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
Cohesion: 0.11
Nodes (40): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor() (+32 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.16
Nodes (37): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), catmull_rom(), climb_curve(), Curve (+29 more)

### Community 24 - ".add_stance"
Cohesion: 0.21
Nodes (4): Busy, Plan, Moves, Plan

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "M4"
Cohesion: 0.10
Nodes (30): about(), Plan, frame_turn(), Hitch, Plan, around(), tipped(), laid() (+22 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - ".moved_at"
Cohesion: 0.09
Nodes (22): Aim, AimTarget, Node, Point, cut_short(), goes_low(), Seg, shake() (+14 more)

### Community 31 - "scale"
Cohesion: 0.14
Nodes (13): Arm, Aside, From, Leg, part(), Performer, Pose, corners() (+5 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (46): Foot, m_point(), sub(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam() (+38 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.05
Nodes (38): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+30 more)

### Community 36 - ".keep_clear"
Cohesion: 0.11
Nodes (14): at(), bounds(), Carried, crosses(), Few, Local, MANY, Solid (+6 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (26): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (45): back(), DRAWN, DT, Loose, most_of(), named_end(), Side, SUB (+37 more)

### Community 39 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+12 more)

### Community 41 - ".at"
Cohesion: 0.10
Nodes (37): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+29 more)

### Community 42 - "about"
Cohesion: 0.09
Nodes (43): around(), below(), curve(), Local, look(), Made, put(), spot() (+35 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

### Community 45 - "borrow.rs"
Cohesion: 0.08
Nodes (31): along(), back(), Drive, Leg, Body, Clip, clip_names(), clips() (+23 more)

### Community 46 - "Ride"
Cohesion: 0.20
Nodes (6): at(), Keys, part(), Ride, .FLOOR, Wheel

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
Cohesion: 0.21
Nodes (6): Beast, flat(), furthest(), mean(), Source, goal_of()

### Community 51 - "stance.rs"
Cohesion: 0.09
Nodes (38): ease(), Aim, aim(), arm(), arms(), Butt, By, Body (+30 more)

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (12): FINE, Gait, Hold, Leg, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 53 - "Going"
Cohesion: 0.22
Nodes (8): Build, Gait, Going, Hold, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "m_inverse"
Cohesion: 0.29
Nodes (10): box_through(), thin(), face_wall(), size(), local_matrix(), Plan, Rod, Solid (+2 more)

### Community 57 - "Paddle"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 58 - ".add_shot"
Cohesion: 0.16
Nodes (3): Plan, Shot, uneven()

### Community 59 - "lang.rs"
Cohesion: 0.22
Nodes (14): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+6 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.16
Nodes (11): Beast, leg_of(), Pose, Joint, Arm, Forearm, Head, Neck (+3 more)

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - "Act"
Cohesion: 0.12
Nodes (18): Barrow, flat(), Plan, bend(), doing(), is_blade(), Plan, Plan (+10 more)

### Community 65 - "smooth"
Cohesion: 0.22
Nodes (3): Meet, smooth(), Swing

### Community 66 - "FaceNode"
Cohesion: 0.17
Nodes (6): FaceNode, Faces, Hand, Morphs, Now, shut()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, Finger, Head, Jaw, Mouth

### Community 69 - "skin.rs"
Cohesion: 0.13
Nodes (10): By, All, Corner, Face, Point, Corner, Layer, Part (+2 more)

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "Scene<'_>"
Cohesion: 0.28
Nodes (5): file_name(), last(), letters(), Paints, Scene<'_>

### Community 72 - "Action"
Cohesion: 0.18
Nodes (4): Action, ACTIONS, STILL, through()

### Community 73 - "Node"
Cohesion: 0.19
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "hold/ride.rs"
Cohesion: 0.20
Nodes (8): boat(), loose_in(), named(), Spin, Seat, Bike, Car, Saddle

### Community 75 - ".add_faces"
Cohesion: 0.20
Nodes (9): JawBone, Plan, script_name(), Span, a_mouth_says_turkish_as_it_is_written(), babble(), Face, Mouth (+1 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.09
Nodes (28): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), BEAST, body_bones(), Bone, Clip, eyes_then_head_turn_to_what_is_watched() (+20 more)

### Community 77 - "plan"
Cohesion: 0.31
Nodes (9): plan(), climb_errors_and_warnings(), feet_land_on_every_step_of_the_stairs_and_stay_there(), footsteps(), skin_errors(), skinned_strip_bends_at_the_elbow(), slopes_keep_the_body_upright_and_the_feet_down(), strip() (+1 more)

### Community 78 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 80 - "V3"
Cohesion: 0.12
Nodes (24): Channels, Grasp, knee(), face_rotation(), tips(), heading(), head_end(), Size (+16 more)

### Community 81 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Down, Fall, Leap, On, Slump, Up

### Community 82 - "gear.rs"
Cohesion: 0.21
Nodes (11): belt(), CHANGE, fetch(), GRAB, IN, OUT, places(), surface() (+3 more)

### Community 83 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 85 - "borrowed_clips_keep_their_pose_and_their_feet"
Cohesion: 0.29
Nodes (7): borrowed_clips_keep_their_pose_and_their_feet(), close_to(), decode_gif(), lzw_decode(), middle(), models_come_out_of_fbx_files(), packed_models_move_like_plain_ones()

### Community 86 - "draws_a_bow_and_shoots"
Cohesion: 0.50
Nodes (4): a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), both_face_each_other_whoever_begins(), draws_a_bow_and_shoots()

### Community 88 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

## Knowledge Gaps
- **128 isolated node(s):** `Beast`, `Node`, `Ahead`, `Back`, `Side` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 388 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `rest_world`, `lang.rs`, `cubes`, `src/anim.rs`, `src/face.rs`, `M4`, `.crouched`, `.moved_at`, `scale`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `fbx.rs`, `.at`, `about`, `Hold`, `borrow.rs`, `parse`, `build.rs`, `.play_beast`, `stance.rs`, `Curve`, `Going`, `Pivot`, `m_inverse`, `.add_ride`, `Paddle`, `.add_shot`, `Joint`, `Act`, `smooth`, `FaceNode`, `skin.rs`, `Node`, `hold/ride.rs`, `.add_faces`, `tests/anim.rs`, `plan`, `bow.rs`, `gear.rs`, `BeastDoing`, `borrowed_clips_keep_their_pose_and_their_feet`, `Pour`?**
  _High betweenness centrality (0.192) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Ahead` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11688311688311688 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `rest_world`, `cubes`, `src/anim.rs`, `.add_stance`, `M4`, `scale`, `sub`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `borrow.rs`, `.play_beast`, `stance.rs`, `m_inverse`, `.add_ride`, `.add_shot`, `Act`, `skin.rs`, `Scene<'_>`, `Node`, `.add_faces`, `plan`, `V3`, `gear.rs`?**
  _High betweenness centrality (0.088) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05853174603174603 - nodes in this community are weakly interconnected._