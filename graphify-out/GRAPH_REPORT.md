# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~213,452 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 109 file(s) not represented in the graph (top: .glb 48, .kimilti 42, .kpr 7)
- WARNING: 109 of 251 files seen (43%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1780 nodes · 6778 edges · 88 communities (74 shown, 14 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1501 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `8c7c78f0`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- unpack.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- smooth
- src/beast.rs
- parse_with
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- M4
- anim/face.rs
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- Seg
- .add_stance
- m_mul
- on
- sub
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- Performer
- .at
- fbx.rs
- Glb
- Wall
- .measure
- animate
- hold.rs
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- Joint
- Curve
- .measure
- Pivot
- Hold
- Doing
- .add_stance
- .arrow_at
- lang.rs
- Chan
- Part
- Doing
- Measured
- .channels
- From
- gif.rs
- Doing
- .crouched
- Hand
- loose.rs
- FaceNode
- Action
- Node
- Mouth
- Part
- cubes
- act_option
- bow.rs
- Prop
- Plan
- .total
- Link
- .value
- strike.rs
- BeastDoing

## God Nodes (most connected - your core abstractions)
1. `V3` - 270 edges
2. `sub()` - 175 edges
3. `m_point()` - 155 edges
4. `Glb` - 146 edges
5. `scale()` - 121 edges
6. `M4` - 118 edges
7. `m_mul()` - 95 edges
8. `dot()` - 92 edges
9. `m_inverse()` - 91 edges
10. `norm()` - 88 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (88 total, 14 thin omitted)

### Community 0 - "V3"
Cohesion: 0.16
Nodes (30): Leg, heads(), reach(), flat(), mean(), Source, frame_turn(), knee() (+22 more)

### Community 1 - "unpack.rs"
Cohesion: 0.11
Nodes (14): By, All, Corner, Face, Point, Corner, last(), Layer (+6 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (44): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+36 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

### Community 5 - "Wall"
Cohesion: 0.11
Nodes (16): Spin, at(), Keys, part(), Phase, Down, Fall, On (+8 more)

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

### Community 11 - "smooth"
Cohesion: 0.22
Nodes (4): smooth(), drawer(), OPEN, Swing

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.13
Nodes (33): Tempo, split_combined(), ANSWERS, Around, axis(), beats(), BELT, Bone (+25 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "M4"
Cohesion: 0.21
Nodes (8): Solid, Fall, points(), Placing, Scene, M4, M_ID, Part

### Community 23 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 24 - "Build"
Cohesion: 0.22
Nodes (7): Gait, Going, Hold, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (30): animated_gif_decodes_and_moves(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), camera_view_preview(), Clip, close_to(), decode_gif(), every_move_is_smooth_stays_above_the_floor_and_comes_back() (+22 more)

### Community 29 - "Seg"
Cohesion: 0.10
Nodes (17): goes_low(), Seg, shake(), Show, Beast, Person, walk_offset(), Ease (+9 more)

### Community 30 - ".add_stance"
Cohesion: 0.26
Nodes (3): Busy, Moves, Plan

### Community 31 - "m_mul"
Cohesion: 0.14
Nodes (29): blend(), along(), back(), Drive, pair_up(), turn(), around(), laid() (+21 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.16
Nodes (33): m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), behind_cover_it_is_out_of_sight_until_it_looks(), blows_land_on_the_other_figure() (+25 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - "stance.rs"
Cohesion: 0.09
Nodes (32): ease(), Grasp, Measured, Aim, aim(), arms(), Butt, By (+24 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.19
Nodes (27): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+19 more)

### Community 39 - "Plan"
Cohesion: 0.10
Nodes (40): about(), around(), below(), curve(), Local, look(), Made, put() (+32 more)

### Community 40 - "Performer"
Cohesion: 0.23
Nodes (4): Arm, Aside, Performer, Pose

### Community 41 - ".at"
Cohesion: 0.12
Nodes (32): plan(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones() (+24 more)

### Community 42 - "fbx.rs"
Cohesion: 0.12
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, file_name(), Moves, NONE (+10 more)

### Community 43 - "Glb"
Cohesion: 0.06
Nodes (74): part(), active(), add_gaits(), add_performers(), Aim, AimTarget, Node, Point (+66 more)

### Community 44 - "Wall"
Cohesion: 0.12
Nodes (17): through(), along(), fetch(), along(), EDGE, FOREVER, Hang, Along (+9 more)

### Community 45 - ".measure"
Cohesion: 0.14
Nodes (21): Body, Clip, clip_names(), clips(), corners(), far_end(), files(), Keys (+13 more)

### Community 46 - "animate"
Cohesion: 0.14
Nodes (16): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), armed(), attach_errors_and_validity(), both_face_each_other_whoever_begins(), build_runs_forma_when_available() (+8 more)

### Community 47 - "hold.rs"
Cohesion: 0.20
Nodes (7): End, Flight, Meet, PUT, TAKE, THROWN, Wrist

### Community 48 - "parse"
Cohesion: 0.17
Nodes (16): Face, FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch (+8 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "Joint"
Cohesion: 0.16
Nodes (12): Beast, Build, leg_of(), Pose, Joint, Arm, Forearm, Head (+4 more)

### Community 52 - "Curve"
Cohesion: 0.18
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - ".measure"
Cohesion: 0.15
Nodes (4): Beast, Drive, furthest(), Leg

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 56 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 57 - ".add_stance"
Cohesion: 0.10
Nodes (16): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+8 more)

### Community 58 - ".arrow_at"
Cohesion: 0.19
Nodes (3): Plan, Shot, uneven()

### Community 59 - "lang.rs"
Cohesion: 0.24
Nodes (13): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, is_four(), join_figures() (+5 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 63 - "Measured"
Cohesion: 0.18
Nodes (11): CHANGE, GRAB, IN, OUT, places(), surface(), THERE, tilt() (+3 more)

### Community 64 - ".channels"
Cohesion: 0.22
Nodes (3): From, l(), r()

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

### Community 70 - "loose.rs"
Cohesion: 0.15
Nodes (12): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+4 more)

### Community 71 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.20
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Mouth"
Cohesion: 0.38
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 75 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 76 - "cubes"
Cohesion: 0.14
Nodes (31): attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), clips_become_separate_animations(), close(), cubes(), devam_carries_on_from_the_last_movement() (+23 more)

### Community 77 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 78 - "bow.rs"
Cohesion: 0.33
Nodes (5): ARROW, DRAWN, LOOSES, NOCKS, REACHES

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "Plan"
Cohesion: 0.36
Nodes (3): Moves, Plan, Played

### Community 83 - "Link"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 87 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

## Knowledge Gaps
- **125 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Take` (+120 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 376 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `unpack.rs`, `render.rs`, `src/beat.rs`, `Wall`, `parse_with`, `M4`, `anim/face.rs`, `Build`, `src/face.rs`, `tests/anim.rs`, `Seg`, `m_mul`, `sub`, `act.rs`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `Performer`, `.at`, `Glb`, `Wall`, `.measure`, `hold.rs`, `parse`, `build.rs`, `Joint`, `Curve`, `.measure`, `Pivot`, `Hold`, `.add_stance`, `.arrow_at`, `Measured`, `.crouched`, `loose.rs`, `FaceNode`, `Node`, `cubes`, `strike.rs`, `BeastDoing`?**
  _High betweenness centrality (0.232) - this node is a cross-community bridge._
- **Are the 227 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 227 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _125 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `unpack.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11363636363636363 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `V3`, `unpack.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `M4`, `.add_stance`, `m_mul`, `sub`, `stance.rs`, `rig.rs`, `Plan`, `.at`, `fbx.rs`, `.measure`, `.measure`, `.add_stance`, `.arrow_at`, `Measured`, `Node`, `cubes`?**
  _High betweenness centrality (0.103) - this node is a cross-community bridge._
- **Are the 33 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 33 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05403348554033485 - nodes in this community are weakly interconnected._