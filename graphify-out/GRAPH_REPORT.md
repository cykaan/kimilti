# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~215,050 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 111 file(s) not represented in the graph (top: .glb 49, .kimilti 43, .kpr 7)
- WARNING: 111 of 254 files seen (44%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1787 nodes · 6774 edges · 81 communities (72 shown, 9 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1490 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1a98517b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- scale
- .measure
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- Glb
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
- anim/face.rs
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- loose.rs
- Seg
- .add_stance
- .at
- on
- sub
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- .channels
- .at
- fbx.rs
- Plan
- Wall
- borrow.rs
- .mesh
- hold.rs
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- Joint
- Curve
- Mouth
- Pivot
- Measured
- Follow
- .add_stance
- M4
- lang.rs
- Chan
- Part
- pair_up
- Performer
- From
- gif.rs
- Doing
- .crouched
- .add_faces
- .matrix
- .strike
- Action
- Node
- Part
- cubes
- act_option
- Prop
- Joint
- bow.rs
- .value
- BeastDoing

## God Nodes (most connected - your core abstractions)
1. `V3` - 270 edges
2. `sub()` - 176 edges
3. `m_point()` - 156 edges
4. `Glb` - 146 edges
5. `scale()` - 121 edges
6. `M4` - 118 edges
7. `m_mul()` - 95 edges
8. `dot()` - 93 edges
9. `m_inverse()` - 92 edges
10. `norm()` - 89 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (81 total, 9 thin omitted)

### Community 0 - "scale"
Cohesion: 0.14
Nodes (30): Leg, heads(), flat(), mean(), Source, frame_turn(), knee(), face_rotation() (+22 more)

### Community 1 - ".measure"
Cohesion: 0.15
Nodes (3): Beast, Drive, Leg

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - "Wall"
Cohesion: 0.11
Nodes (15): at(), Keys, part(), Phase, Down, Fall, On, Slump (+7 more)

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

### Community 11 - "Glb"
Cohesion: 0.05
Nodes (71): part(), active(), add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through() (+63 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "parse_with"
Cohesion: 0.15
Nodes (30): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+22 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.15
Nodes (30): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+22 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.09
Nodes (20): around(), EYES, Faces, Gaze, Head, is_eye(), is_jaw(), Morphs (+12 more)

### Community 24 - "Build"
Cohesion: 0.14
Nodes (10): Doing, Act, Going, Gait, Going, Hold, Pace, Gallop (+2 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, felt_in(), FIST, FLAT (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "loose.rs"
Cohesion: 0.17
Nodes (10): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+2 more)

### Community 29 - "Seg"
Cohesion: 0.09
Nodes (21): Aim, AimTarget, Node, Point, goes_low(), Seg, shake(), Show (+13 more)

### Community 30 - ".add_stance"
Cohesion: 0.23
Nodes (4): Busy, Plan, Moves, Plan

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.14
Nodes (31): m_point(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), armed(), blows_land_on_the_other_figure(), blows_tell_by_side_and_place() (+23 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - "stance.rs"
Cohesion: 0.11
Nodes (23): Aim, aim(), Butt, By, Body, Gun, Hand, Carried (+15 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (29): Limbs, animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers (+21 more)

### Community 39 - "Plan"
Cohesion: 0.09
Nodes (35): between(), carry(), Feet, Gait, Goals, LOOK, moment(), moves() (+27 more)

### Community 40 - ".channels"
Cohesion: 0.22
Nodes (3): From, l(), r()

### Community 41 - ".at"
Cohesion: 0.12
Nodes (39): sub(), a_face_of_parts_blinks_talks_and_frowns(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_weapon_stays_up_whatever_the_rest_does(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+31 more)

### Community 42 - "fbx.rs"
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+9 more)

### Community 43 - "Plan"
Cohesion: 0.36
Nodes (3): Moves, Plan, Played

### Community 44 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 45 - "borrow.rs"
Cohesion: 0.15
Nodes (19): Body, Clip, clip_names(), clips(), corners(), far_end(), files(), Keys (+11 more)

### Community 46 - ".mesh"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 47 - "hold.rs"
Cohesion: 0.06
Nodes (24): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+16 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 51 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 52 - "Curve"
Cohesion: 0.15
Nodes (15): Curve, Curve, FINE, Gait, Hold, Leg, Level, natural_cycles() (+7 more)

### Community 53 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Measured"
Cohesion: 0.20
Nodes (8): CHANGE, fetch(), GRAB, IN, OUT, THERE, tilt(), Worn

### Community 56 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 57 - ".add_stance"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 58 - "M4"
Cohesion: 0.10
Nodes (38): about(), blend(), back(), turn(), FaceNode, around(), laid(), Flight (+30 more)

### Community 59 - "lang.rs"
Cohesion: 0.22
Nodes (14): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+6 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "pair_up"
Cohesion: 1.00
Nodes (3): along(), Drive, pair_up()

### Community 63 - "Performer"
Cohesion: 0.22
Nodes (4): Arm, Aside, Performer, Pose

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - ".add_faces"
Cohesion: 0.24
Nodes (4): Hand, Plan, Span, blinks()

### Community 70 - ".matrix"
Cohesion: 0.18
Nodes (7): euler(), model(), Placing, read(), Scene, Scene<'a>, Span

### Community 71 - ".strike"
Cohesion: 0.22
Nodes (16): around(), below(), curve(), Local, look(), Made, put(), spot() (+8 more)

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 75 - "Part"
Cohesion: 0.18
Nodes (11): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+3 more)

### Community 76 - "cubes"
Cohesion: 0.06
Nodes (42): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), BEAST, beast_words_and_errors(), bodies_of_parts_borrow_clips_and_stay_on_the_floor() (+34 more)

### Community 77 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "Joint"
Cohesion: 0.30
Nodes (4): Beast, Build, leg_of(), Pose

### Community 83 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, through(), along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 87 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

## Knowledge Gaps
- **125 isolated node(s):** `All`, `Corner`, `Face`, `Point`, `Plan` (+120 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 380 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `Plan` to `scale`, `.measure`, `render.rs`, `src/beat.rs`, `Glb`, `parse_with`, `cubes`, `anim/face.rs`, `Build`, `src/face.rs`, `loose.rs`, `Seg`, `sub`, `act.rs`, `stance.rs`, `Kind`, `rig.rs`, `.at`, `borrow.rs`, `.mesh`, `hold.rs`, `parse`, `build.rs`, `Curve`, `Pivot`, `Measured`, `.add_stance`, `M4`, `Performer`, `.crouched`, `.matrix`, `.strike`, `Node`, `Part`, `cubes`, `Joint`, `bow.rs`, `BeastDoing`?**
  _High betweenness centrality (0.231) - this node is a cross-community bridge._
- **Are the 227 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 227 INFERRED edges - model-reasoned connections that need verification._
- **What connects `All`, `Corner`, `Face` to the rest of the system?**
  _125 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `scale` be split into smaller, more focused modules?**
  _Cohesion score 0.1393939393939394 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `scale`, `.measure`, `render.rs`, `unpack.rs`, `src/beat.rs`, `cubes`, `.add_stance`, `stance.rs`, `rig.rs`, `Plan`, `.at`, `fbx.rs`, `borrow.rs`, `.mesh`, `Measured`, `.add_stance`, `M4`, `.add_faces`, `.matrix`, `.strike`, `Part`?**
  _High betweenness centrality (0.109) - this node is a cross-community bridge._
- **Are the 33 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 33 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.056338028169014086 - nodes in this community are weakly interconnected._