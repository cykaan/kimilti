# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 67 files · ~231,307 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 133 file(s) not represented in the graph (top: .glb 60, .kimilti 54, .kpr 7)
- WARNING: 133 of 291 files seen (46%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1846 nodes · 7126 edges · 95 communities (82 shown, 13 thin omitted)
- Extraction: 77% EXTRACTED · 23% INFERRED · 0% AMBIGUOUS · INFERRED: 1654 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a7394e03`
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
- .fits
- make_songs.py
- src/face.rs
- check_secrets.py
- Beast
- .crouched
- scale
- m_mul
- on
- sub
- kımıltı yol haritası
- act.rs
- image.rs
- Kind
- rig.rs
- about
- fbx.rs
- .at
- glb.rs
- Doing
- Hold
- borrow.rs
- .measure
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
- Paddle
- Seg
- lang.rs
- Chan
- Part
- Joint
- act_option
- .add_stance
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
- .joint
- Plan
- wall.rs
- .pose
- Performer
- gear.rs
- Way
- .drawn
- Q
- .value
- Follow
- smooth
- V3
- .now
- Meet
- BeastDoing
- strike.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 278 edges
2. `sub()` - 191 edges
3. `m_point()` - 173 edges
4. `Glb` - 152 edges
5. `scale()` - 127 edges
6. `M4` - 122 edges
7. `dot()` - 101 edges
8. `m_mul()` - 101 edges
9. `m_inverse()` - 100 edges
10. `norm()` - 98 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `models_come_out_of_fbx_files()` --calls--> `part()`  [INFERRED]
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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (95 total, 13 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.18
Nodes (8): End, Flight, Pour, TIPPED, PUT, TAKE, THROWN, Wrist

### Community 1 - "anim/face.rs"
Cohesion: 0.10
Nodes (18): around(), EYES, Gaze, Hand, Head, is_eye(), is_jaw(), NECK (+10 more)

### Community 2 - "render.rs"
Cohesion: 0.14
Nodes (20): Prim, animated_gif(), Bounds, contact_sheet(), Corners, crc32(), Fb, linear() (+12 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - "Ride"
Cohesion: 0.09
Nodes (21): boat(), loose_in(), named(), Spin, at(), Keys, part(), Phase (+13 more)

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
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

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
Cohesion: 0.15
Nodes (30): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+22 more)

### Community 23 - "Glb"
Cohesion: 0.05
Nodes (81): part(), active(), add_gaits(), add_performers(), Aim, AimTarget, Node, Point (+73 more)

### Community 24 - ".fits"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Beast"
Cohesion: 0.24
Nodes (3): Beast, Drive, Leg

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "scale"
Cohesion: 0.16
Nodes (21): heads(), knee(), face_rotation(), close(), corners(), belt(), places(), surface() (+13 more)

### Community 31 - "m_mul"
Cohesion: 0.22
Nodes (8): about(), heading(), joints(), Plan, Pose, Node, m_mul(), m_trs()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (42): m_point(), sub(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other() (+34 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - "image.rs"
Cohesion: 0.17
Nodes (16): halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges(), Pixels (+8 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (26): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.17
Nodes (30): Limbs, animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers (+22 more)

### Community 39 - "about"
Cohesion: 0.12
Nodes (33): around(), below(), curve(), Local, look(), Made, put(), spot() (+25 more)

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+11 more)

### Community 41 - ".at"
Cohesion: 0.16
Nodes (26): a_stick_swings_with_the_hand_and_a_ball_flies(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), climbs_a_pole_and_slides_down(), every_beast_move_is_smooth_stays_above_the_floor_and_comes_back(), every_move_is_smooth_stays_above_the_floor_and_comes_back() (+18 more)

### Community 42 - "glb.rs"
Cohesion: 0.17
Nodes (7): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 45 - "borrow.rs"
Cohesion: 0.16
Nodes (17): along(), Clip, clip_names(), clips(), corners(), Drive, files(), Keys (+9 more)

### Community 46 - ".measure"
Cohesion: 0.19
Nodes (6): furthest(), far_end(), origin(), parents_first(), pivot(), way_to()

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
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES, tips()

### Community 52 - "Curve"
Cohesion: 0.18
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.22
Nodes (8): Build, Gait, Going, Hold, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "loose.rs"
Cohesion: 0.17
Nodes (10): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+2 more)

### Community 56 - "animate"
Cohesion: 0.11
Nodes (20): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), armed(), attach_errors_and_validity(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins() (+12 more)

### Community 57 - "Paddle"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 58 - "Seg"
Cohesion: 0.10
Nodes (18): cut_short(), goes_low(), Seg, shake(), Show, Beast, Person, walk_offset() (+10 more)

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
Cohesion: 0.22
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 63 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 64 - ".add_stance"
Cohesion: 0.26
Nodes (3): Busy, Moves, Plan

### Community 65 - "V3"
Cohesion: 0.11
Nodes (31): ease(), Grasp, Measured, Aim, aim(), arm(), arms(), Butt (+23 more)

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 69 - ".play"
Cohesion: 0.36
Nodes (5): back(), Body, Limb, measure(), turn()

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "Wall"
Cohesion: 0.28
Nodes (3): along(), Wall, wave()

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), read(), Scene, Scene<'a>

### Community 74 - "Scene<'_>"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 75 - ".add_faces"
Cohesion: 0.15
Nodes (12): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+4 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.06
Nodes (36): aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), bones(), camera_view_preview(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand() (+28 more)

### Community 77 - ".joint"
Cohesion: 0.24
Nodes (5): Beast, Doing, Act, Going, leg_of()

### Community 78 - "Plan"
Cohesion: 0.31
Nodes (3): Moves, Plan, Played

### Community 79 - "wall.rs"
Cohesion: 0.17
Nodes (11): EDGE, FOREVER, Hang, Along, Drop, Jump, Stay, HIGH (+3 more)

### Community 80 - ".pose"
Cohesion: 0.25
Nodes (3): Arm, Aside, Pose

### Community 81 - "Performer"
Cohesion: 0.19
Nodes (4): From, l(), Performer, r()

### Community 82 - "gear.rs"
Cohesion: 0.22
Nodes (8): through(), CHANGE, fetch(), GRAB, IN, OUT, THERE, tilt()

### Community 83 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 84 - ".drawn"
Cohesion: 0.28
Nodes (3): Carried, Plan, State

### Community 85 - "Q"
Cohesion: 0.16
Nodes (25): Leg, blend(), frame_turn(), around(), laid(), mix(), turn_to(), back() (+17 more)

### Community 87 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 88 - "smooth"
Cohesion: 0.32
Nodes (3): smooth(), OPEN, Swing

### Community 89 - "V3"
Cohesion: 0.09
Nodes (19): Plan, Stay, flat(), mean(), Source, Hitch, Cord, Dodge (+11 more)

### Community 90 - ".now"
Cohesion: 0.38
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 92 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

## Knowledge Gaps
- **128 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 389 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `Ride`, `parse_with`, `cubes`, `Glb`, `.fits`, `src/face.rs`, `Beast`, `.crouched`, `scale`, `m_mul`, `sub`, `Kind`, `rig.rs`, `about`, `fbx.rs`, `.at`, `glb.rs`, `Hold`, `borrow.rs`, `.measure`, `parse`, `build.rs`, `bow.rs`, `Curve`, `Going`, `Pivot`, `loose.rs`, `animate`, `Paddle`, `Seg`, `V3`, `FaceNode`, `.play`, `Node`, `Scene<'_>`, `.add_faces`, `tests/anim.rs`, `.pose`, `Performer`, `gear.rs`, `Way`, `Q`, `Meet`, `BeastDoing`, `strike.rs`?**
  _High betweenness centrality (0.244) - this node is a cross-community bridge._
- **Are the 235 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 235 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10461538461538461 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `cubes`, `.fits`, `scale`, `m_mul`, `sub`, `image.rs`, `rig.rs`, `about`, `fbx.rs`, `glb.rs`, `borrow.rs`, `.measure`, `.add_stance`, `V3`, `.play`, `Node`, `Scene<'_>`, `.add_faces`, `gear.rs`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._
- **Are the 40 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 40 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.14193548387096774 - nodes in this community are weakly interconnected._