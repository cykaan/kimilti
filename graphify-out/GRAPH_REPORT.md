# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 56 files · ~165,809 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 85 file(s) not represented in the graph (top: .glb 36, .kimilti 30, .kpr 7)
- WARNING: 85 of 208 files seen (41%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1487 nodes · 5348 edges · 83 communities (72 shown, 11 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1103 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `61272803`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Q
- unpack.rs
- render.rs
- skin.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- V3
- src/beast.rs
- parse_with
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- m_point
- anim/face.rs
- find_node
- make_songs.py
- src/face.rs
- check_secrets.py
- .at
- Curve
- tests/anim.rs
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- Build
- Kind
- rig.rs
- plan_all
- loose.rs
- Part
- Node
- between.rs
- Ease
- .play_beast
- Prop
- .at
- parse
- build.rs
- Ride
- fbx.rs
- M4
- lang.rs
- Pivot
- Performer
- Joint
- Glb
- src/anim.rs
- Motion
- Chan
- .value
- cubes
- animate
- Mouth
- borrow.rs
- gif.rs
- .measure
- FaceNode
- Plan
- Scene<'_>
- .clips
- Action
- Limbs
- clips
- .add_borrowed
- .mesh
- Way
- Phase
- through
- AimTarget
- Follow
- part

## God Nodes (most connected - your core abstractions)
1. `V3` - 218 edges
2. `sub()` - 128 edges
3. `Glb` - 126 edges
4. `m_point()` - 111 edges
5. `M4` - 93 edges
6. `scale()` - 87 edges
7. `m_mul()` - 73 edges
8. `animate()` - 72 edges
9. `dot()` - 70 edges
10. `m_inverse()` - 69 edges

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
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (83 total, 11 thin omitted)

### Community 0 - "Q"
Cohesion: 0.12
Nodes (25): along(), back(), Body, Drive, pair_up(), turn(), FaceNode, around() (+17 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (20): attributes(), done_with(), DRACO, draco(), From, From<'a>, indices(), lay() (+12 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (44): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+36 more)

### Community 3 - "skin.rs"
Cohesion: 0.15
Nodes (9): By, All, Corner, Face, Point, Corner, Layer, letters() (+1 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (47): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+39 more)

### Community 5 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 6 - "README.md"
Cohesion: 0.12
Nodes (14): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, Checklist, What this changes, A real run, Commands, Install (+6 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "V3"
Cohesion: 0.14
Nodes (36): Leg, reach(), frame_turn(), knee(), face_rotation(), Dodge, Hinge, Solid (+28 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.23
Nodes (9): split_combined(), act_option(), axis(), fold(), is_vec(), pair(), scale_value(), vec3() (+1 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_point"
Cohesion: 0.11
Nodes (25): Plan, Shot, heading(), Plan, Plan, Size, handle(), Plan (+17 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (17): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+9 more)

### Community 24 - "find_node"
Cohesion: 0.17
Nodes (16): add_performers(), beast_show(), find_node(), floor_of(), bend(), tips(), doing(), is_blade() (+8 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - ".at"
Cohesion: 0.11
Nodes (36): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+28 more)

### Community 29 - "Curve"
Cohesion: 0.19
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 30 - "tests/anim.rs"
Cohesion: 0.08
Nodes (25): animated_gif_decodes_and_moves(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), body_bones(), Bone, camera_view_preview(), climb_errors_and_warnings(), decode_gif() (+17 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (31): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing (+23 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (25): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+17 more)

### Community 38 - "rig.rs"
Cohesion: 0.22
Nodes (19): is_eye(), is_jaw(), end_of(), FEET, find_among(), find_lender(), FINGERS, helper() (+11 more)

### Community 39 - "plan_all"
Cohesion: 0.21
Nodes (19): arm_guards(), catmull_rom(), climb_curve(), expand_beast(), expand_walk(), front_of(), goes(), is_climb() (+11 more)

### Community 40 - "loose.rs"
Cohesion: 0.17
Nodes (10): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+2 more)

### Community 41 - "Part"
Cohesion: 0.18
Nodes (11): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+3 more)

### Community 42 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 43 - "between.rs"
Cohesion: 0.21
Nodes (9): Gait, LOOK, moment(), Stay, tips(), Measured, Reach, short() (+1 more)

### Community 44 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 45 - ".play_beast"
Cohesion: 0.17
Nodes (11): between(), Feet, plant(), Beast, Drive, flat(), Leg, mean() (+3 more)

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - ".at"
Cohesion: 0.15
Nodes (9): active(), thin(), Seg, shake(), Show, Beast, Person, walk_offset() (+1 more)

### Community 48 - "parse"
Cohesion: 0.22
Nodes (13): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+5 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "Ride"
Cohesion: 0.29
Nodes (3): part(), Ride, gets_up_from_where_it_fell()

### Community 51 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 52 - "M4"
Cohesion: 0.22
Nodes (7): set(), worlds(), worlds(), Mounted, Plan, M4, M_ID

### Community 53 - "lang.rs"
Cohesion: 0.23
Nodes (20): Tempo, ANSWERS, beats(), Bone, Change, Dangle, need_tempo(), num() (+12 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Performer"
Cohesion: 0.19
Nodes (8): Arm, Aside, Performer, Pose, about(), turn_to(), Pose, q_axis_angle()

### Community 56 - "Joint"
Cohesion: 0.12
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - "Glb"
Cohesion: 0.14
Nodes (7): Plan, Plan, Glb, skeleton(), find(), joints(), resolve()

### Community 58 - "src/anim.rs"
Cohesion: 0.26
Nodes (17): add_gaits(), beast_legs(), box_through(), expand_act(), face_partners(), face_wall(), given(), joint() (+9 more)

### Community 59 - "Motion"
Cohesion: 0.33
Nodes (9): answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), mind_the_saddle(), Motion (+1 more)

### Community 60 - "Chan"
Cohesion: 0.24
Nodes (10): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+2 more)

### Community 62 - "cubes"
Cohesion: 0.22
Nodes (21): attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), forma_files_take_z_up_offsets() (+13 more)

### Community 63 - "animate"
Cohesion: 0.11
Nodes (21): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), armed(), attach_errors_and_validity(), both_face_each_other_whoever_begins(), build_runs_forma_when_available(), clips_become_separate_animations() (+13 more)

### Community 64 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 65 - "borrow.rs"
Cohesion: 0.18
Nodes (14): Clip, clip_names(), clips(), files(), Keys, Kin, Four, Two (+6 more)

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".measure"
Cohesion: 0.21
Nodes (8): furthest(), corners(), far_end(), measure(), origin(), pivot(), way_to(), is_foot()

### Community 68 - "FaceNode"
Cohesion: 0.32
Nodes (3): Faces, Morphs, faces_are_known_by_the_names_tools_give_them()

### Community 69 - "Plan"
Cohesion: 0.21
Nodes (4): Foot, Plan, Track, uneven()

### Community 70 - "Scene<'_>"
Cohesion: 0.32
Nodes (4): file_name(), last(), Paints, Scene<'_>

### Community 71 - ".clips"
Cohesion: 0.36
Nodes (3): model(), read(), Scene<'a>

### Community 72 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Limbs"
Cohesion: 0.27
Nodes (7): as_beast(), Beast, Go, join_figures(), Limbs, talk_with_hands(), up_from_the_ground()

### Community 74 - "clips"
Cohesion: 0.33
Nodes (10): a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), blows_land_on_the_other_figure(), Clip, clips(), clips_say_how_fast_their_feet_go(), pair(), sits_breathes_and_stands_up_as_one() (+2 more)

### Community 77 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 78 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 79 - "through"
Cohesion: 0.83
Nodes (3): through(), at(), Keys

### Community 80 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 81 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

## Knowledge Gaps
- **98 isolated node(s):** `Linear`, `Smooth`, `In`, `Out`, `Bounce` (+93 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 323 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Q`, `render.rs`, `src/beat.rs`, `src/beast.rs`, `parse_with`, `m_point`, `anim/face.rs`, `find_node`, `src/face.rs`, `.at`, `Curve`, `tests/anim.rs`, `hold.rs`, `Build`, `Kind`, `plan_all`, `loose.rs`, `Part`, `Node`, `between.rs`, `.play_beast`, `.at`, `parse`, `build.rs`, `fbx.rs`, `M4`, `lang.rs`, `Pivot`, `Performer`, `Glb`, `src/anim.rs`, `Motion`, `cubes`, `.measure`, `Plan`, `.clips`, `Limbs`, `.add_borrowed`, `.mesh`, `AimTarget`?**
  _High betweenness centrality (0.208) - this node is a cross-community bridge._
- **Are the 176 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 176 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Linear`, `Smooth`, `In` to the rest of the system?**
  _98 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Q` be split into smaller, more focused modules?**
  _Cohesion score 0.12 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `Q`, `unpack.rs`, `render.rs`, `skin.rs`, `src/beat.rs`, `V3`, `m_point`, `find_node`, `rig.rs`, `plan_all`, `Part`, `between.rs`, `.play_beast`, `fbx.rs`, `M4`, `src/anim.rs`, `cubes`, `borrow.rs`, `.measure`, `Plan`, `Scene<'_>`, `.clips`, `.add_borrowed`, `.mesh`?**
  _High betweenness centrality (0.097) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0528169014084507 - nodes in this community are weakly interconnected._