# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~217,631 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 117 file(s) not represented in the graph (top: .glb 52, .kimilti 46, .kpr 7)
- WARNING: 117 of 263 files seen (44%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1792 nodes · 6834 edges · 86 communities (77 shown, 9 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1525 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `320309f7`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Ease
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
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
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- through
- Limbs
- ease
- m_dir
- on
- sub
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- src/anim.rs
- .at
- fbx.rs
- .add_shot
- find_node
- borrow.rs
- .mesh
- M4
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- m_mul
- Curve
- Doing
- Pivot
- Ride
- .drawn
- .add_stance
- m_inverse
- lang.rs
- Chan
- Part
- between.rs
- V3
- .clips
- From
- gif.rs
- Doing
- FaceNode
- .add_faces
- bow.rs
- Way
- Action
- Node
- m_dir
- Part
- cubes
- .now
- By
- Prop
- Joint
- add_gaits
- .turn
- BeastDoing
- .value
- Doing

## God Nodes (most connected - your core abstractions)
1. `V3` - 270 edges
2. `sub()` - 178 edges
3. `m_point()` - 159 edges
4. `Glb` - 146 edges
5. `scale()` - 121 edges
6. `M4` - 118 edges
7. `m_mul()` - 95 edges
8. `dot()` - 95 edges
9. `m_inverse()` - 94 edges
10. `norm()` - 90 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs
- `eyes_then_head_turn_to_what_is_watched()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs
- `fingers_close_round_things_and_into_fists()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs
- `what_hangs_swings_and_comes_to_rest()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (86 total, 9 thin omitted)

### Community 0 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.09
Nodes (33): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+25 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (50): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+42 more)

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

### Community 11 - ".at"
Cohesion: 0.12
Nodes (12): catmull_rom(), Curve, thin(), goes_low(), Seg, shake(), Show, Beast (+4 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "parse_with"
Cohesion: 0.13
Nodes (35): drawer(), Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT (+27 more)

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
Cohesion: 0.11
Nodes (9): is(), BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData (+1 more)

### Community 24 - "Build"
Cohesion: 0.20
Nodes (9): Build, Gait, Going, Hold, Pace, Gallop, Trot, Walk (+1 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "through"
Cohesion: 0.12
Nodes (15): through(), Spin, Keys, Phase, Down, Fall, Leap, On (+7 more)

### Community 29 - "Limbs"
Cohesion: 0.16
Nodes (13): Goals, set(), measure(), Measured, around(), ends_low(), joints(), let_go() (+5 more)

### Community 30 - "ease"
Cohesion: 0.16
Nodes (8): ease(), Busy, Butt, Carried, Dies, Low, out_of_sight(), Plan

### Community 31 - "m_dir"
Cohesion: 0.24
Nodes (3): heading(), Mounted, Plan

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.15
Nodes (38): m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), armed() (+30 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (32): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+24 more)

### Community 36 - "stance.rs"
Cohesion: 0.15
Nodes (10): EASE, Facing, Ahead, Body, Turning, IN, Moves, OUT (+2 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.05
Nodes (50): Beast, Drive, Leg, DRAWN, DT, Loose, most_of(), named_end() (+42 more)

### Community 39 - "Plan"
Cohesion: 0.22
Nodes (14): about(), around(), below(), curve(), Local, look(), Made, put() (+6 more)

### Community 40 - "src/anim.rs"
Cohesion: 0.21
Nodes (22): Aim, AimTarget, Node, Point, arm_guards(), climb_curve(), expand_beast(), expand_walk() (+14 more)

### Community 41 - ".at"
Cohesion: 0.11
Nodes (35): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+27 more)

### Community 42 - "fbx.rs"
Cohesion: 0.11
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, file_name(), Moves, NONE (+12 more)

### Community 43 - ".add_shot"
Cohesion: 0.20
Nodes (3): Plan, Shot, tips()

### Community 44 - "find_node"
Cohesion: 0.23
Nodes (18): add_performers(), beast_legs(), beast_show(), box_through(), expand_act(), face_partners(), face_wall(), find_node() (+10 more)

### Community 45 - "borrow.rs"
Cohesion: 0.09
Nodes (29): along(), back(), Body, Clip, clip_names(), clips(), corners(), Drive (+21 more)

### Community 46 - ".mesh"
Cohesion: 0.16
Nodes (7): Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 47 - "M4"
Cohesion: 0.06
Nodes (26): Plan, around(), doing(), End, Flight, Hand, Hold, Meet (+18 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "m_mul"
Cohesion: 0.21
Nodes (7): part(), Plan, Plan, Plan, Plan, rest_world(), m_mul()

### Community 52 - "Curve"
Cohesion: 0.18
Nodes (11): FINE, Gait, Hold, Level, natural_cycles(), place(), stairs(), steepest() (+3 more)

### Community 53 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Ride"
Cohesion: 0.25
Nodes (3): at(), part(), Ride

### Community 56 - ".drawn"
Cohesion: 0.28
Nodes (3): Carried, Plan, State

### Community 57 - ".add_stance"
Cohesion: 0.15
Nodes (11): at(), bounds(), Carried, Few, Local, MANY, Solid, SOON (+3 more)

### Community 58 - "m_inverse"
Cohesion: 0.12
Nodes (35): active(), blend(), Source, laid(), turn_to(), local_matrix(), back(), Rod (+27 more)

### Community 59 - "lang.rs"
Cohesion: 0.19
Nodes (19): find(), free_hand(), Act, answer_blows(), blow(), bring_partners(), called(), drag_along() (+11 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "between.rs"
Cohesion: 0.24
Nodes (12): between(), Gait, LOOK, moment(), moves(), reach(), settle(), Stay (+4 more)

### Community 63 - "V3"
Cohesion: 0.05
Nodes (63): Arm, Aside, Channels, Cover, crouch(), FAR, Performer, smooth() (+55 more)

### Community 64 - ".clips"
Cohesion: 0.33
Nodes (3): model(), read(), Scene<'a>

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
Cohesion: 0.20
Nodes (7): Jaw, JawBone, Plan, script_name(), Span, blinks(), felt_in()

### Community 70 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 71 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 72 - "Action"
Cohesion: 0.24
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "m_dir"
Cohesion: 0.32
Nodes (7): bend(), is_blade(), Size, size(), handle(), thing(), m_dir()

### Community 75 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 76 - "cubes"
Cohesion: 0.07
Nodes (40): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), borrowed_clips_keep_their_pose_and_their_feet() (+32 more)

### Community 77 - ".now"
Cohesion: 0.32
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 78 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "Joint"
Cohesion: 0.16
Nodes (11): Beast, leg_of(), Pose, Joint, Arm, Forearm, Head, Neck (+3 more)

### Community 81 - "add_gaits"
Cohesion: 0.40
Nodes (3): add_gaits(), Track, uneven()

### Community 83 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 85 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

## Knowledge Gaps
- **126 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+121 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 379 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `.at`, `parse_with`, `cubes`, `Glb`, `Build`, `src/face.rs`, `through`, `Limbs`, `ease`, `m_dir`, `sub`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `src/anim.rs`, `.at`, `fbx.rs`, `.add_shot`, `find_node`, `borrow.rs`, `.mesh`, `M4`, `parse`, `build.rs`, `m_mul`, `Curve`, `Pivot`, `.add_stance`, `m_inverse`, `lang.rs`, `between.rs`, `.clips`, `FaceNode`, `bow.rs`, `Node`, `m_dir`, `cubes`, `Joint`, `BeastDoing`?**
  _High betweenness centrality (0.199) - this node is a cross-community bridge._
- **Are the 227 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 227 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _126 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `cubes`, `Limbs`, `ease`, `m_dir`, `stance.rs`, `rig.rs`, `Plan`, `src/anim.rs`, `fbx.rs`, `.add_shot`, `find_node`, `borrow.rs`, `.mesh`, `m_mul`, `.add_stance`, `m_inverse`, `between.rs`, `V3`, `.clips`, `.add_faces`, `m_dir`, `add_gaits`?**
  _High betweenness centrality (0.104) - this node is a cross-community bridge._
- **Are the 34 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 34 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09013605442176871 - nodes in this community are weakly interconnected._