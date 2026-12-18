# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~214,957 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 111 file(s) not represented in the graph (top: .glb 49, .kimilti 43, .kpr 7)
- WARNING: 111 of 254 files seen (44%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1785 nodes · 6773 edges · 88 communities (77 shown, 11 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1492 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cd069170`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- scale
- By
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- m_inverse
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
- m_dir
- Seg
- .add_stance
- Glb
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
- src/anim.rs
- Wall
- borrow.rs
- .mesh
- hold.rs
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- Doing
- Curve
- .held_at
- Pivot
- Measured
- Ease
- .add_stance
- Q
- lang.rs
- Chan
- Part
- Doing
- Performer
- m_mul
- From
- gif.rs
- Doing
- .crouched
- .add_faces
- V3
- .in_hand
- Action
- Node
- beast_show
- Part
- cubes
- act_option
- M4
- Prop
- Joint
- smooth
- FaceNode
- bow.rs
- .value
- AimTarget
- BeastDoing

## God Nodes (most connected - your core abstractions)
1. `V3` - 270 edges
2. `sub()` - 176 edges
3. `m_point()` - 156 edges
4. `Glb` - 147 edges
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
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (88 total, 11 thin omitted)

### Community 0 - "scale"
Cohesion: 0.18
Nodes (23): heads(), knee(), face_rotation(), heading(), crosses(), corners(), belt(), places() (+15 more)

### Community 1 - "By"
Cohesion: 0.40
Nodes (5): By, All, Corner, Face, Point

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (42): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+34 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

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

### Community 11 - "m_inverse"
Cohesion: 0.14
Nodes (18): part(), bend(), tips(), doing(), is_blade(), Plan, Plan, Size (+10 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "parse_with"
Cohesion: 0.15
Nodes (31): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+23 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.17
Nodes (27): attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), feet_land_on_every_step_of_the_stairs_and_stay_there() (+19 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.10
Nodes (20): around(), EYES, Gaze, Hand, Head, is_eye(), is_jaw(), NECK (+12 more)

### Community 24 - "Build"
Cohesion: 0.22
Nodes (7): Gait, Going, Hold, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "m_dir"
Cohesion: 0.25
Nodes (3): heading(), Mounted, Plan

### Community 29 - "Seg"
Cohesion: 0.16
Nodes (10): active(), catmull_rom(), Curve, thin(), goes_low(), Seg, shake(), straight() (+2 more)

### Community 30 - ".add_stance"
Cohesion: 0.21
Nodes (4): Busy, Plan, Moves, Plan

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.15
Nodes (34): Foot, m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), behind_cover_it_is_out_of_sight_until_it_looks() (+26 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - "stance.rs"
Cohesion: 0.09
Nodes (32): ease(), Grasp, Aim, aim(), arms(), Butt, By, Body (+24 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (26): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (46): DRAWN, DT, Loose, most_of(), named_end(), Side, Solid, SUB (+38 more)

### Community 39 - "Plan"
Cohesion: 0.11
Nodes (39): around(), below(), curve(), Local, look(), Made, put(), spot() (+31 more)

### Community 40 - ".channels"
Cohesion: 0.20
Nodes (3): From, l(), r()

### Community 41 - ".at"
Cohesion: 0.10
Nodes (38): plan(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones() (+30 more)

### Community 42 - "fbx.rs"
Cohesion: 0.12
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+10 more)

### Community 43 - "src/anim.rs"
Cohesion: 0.19
Nodes (34): add_gaits(), arm_guards(), beast_legs(), box_through(), climb_curve(), expand_act(), expand_beast(), expand_walk() (+26 more)

### Community 44 - "Wall"
Cohesion: 0.12
Nodes (16): through(), along(), along(), EDGE, FOREVER, Hang, Along, Drop (+8 more)

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (36): along(), back(), Beast, Drive, flat(), furthest(), Leg, mean() (+28 more)

### Community 46 - ".mesh"
Cohesion: 0.14
Nodes (10): file_name(), Corner, last(), Layer, letters(), Paints, Part, Scene<'_> (+2 more)

### Community 47 - "hold.rs"
Cohesion: 0.17
Nodes (7): Meet, PUT, Blade, DODGES, TAKE, THROWN, Wrist

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (13): FINE, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - ".held_at"
Cohesion: 0.27
Nodes (5): around(), Plan, Shot, mix(), mul()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Measured"
Cohesion: 0.20
Nodes (8): CHANGE, fetch(), GRAB, IN, OUT, THERE, tilt(), Worn

### Community 56 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 57 - ".add_stance"
Cohesion: 0.12
Nodes (13): at(), bounds(), Carried, Few, Local, MANY, Solid, SOON (+5 more)

### Community 58 - "Q"
Cohesion: 0.20
Nodes (14): Leg, frame_turn(), laid(), turn_to(), arm(), euler(), Q, q_angle() (+6 more)

### Community 59 - "lang.rs"
Cohesion: 0.27
Nodes (16): find(), free_hand(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt() (+8 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 63 - "Performer"
Cohesion: 0.23
Nodes (4): Arm, Aside, Performer, Pose

### Community 64 - "m_mul"
Cohesion: 0.26
Nodes (8): about(), reach(), back(), mix(), square(), m_decompose(), m_mul(), m_trs()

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
Cohesion: 0.18
Nodes (10): Jaw, Plan, script_name(), a_mouth_says_turkish_as_it_is_written(), babble(), blinks(), Face, felt_in() (+2 more)

### Community 70 - "V3"
Cohesion: 0.18
Nodes (9): Spin, Dodge, Hinge, Rod, room(), Placing, Node, len() (+1 more)

### Community 72 - "Action"
Cohesion: 0.18
Nodes (5): Action, ACTIONS, STILL, Low, out_of_sight()

### Community 73 - "Node"
Cohesion: 0.19
Nodes (7): by_id(), model(), Node, parse(), read(), Scene, Scene<'a>

### Community 74 - "beast_show"
Cohesion: 0.15
Nodes (7): add_performers(), beast_show(), Show, Beast, Person, Track, uneven()

### Community 75 - "Part"
Cohesion: 0.25
Nodes (8): Part, Brow, Eye, EyeBone, Finger, Head, JawBone, Mouth

### Community 76 - "cubes"
Cohesion: 0.07
Nodes (45): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST (+37 more)

### Community 77 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 78 - "M4"
Cohesion: 0.24
Nodes (6): End, Flight, Hand, Hold, M4, M_ID

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "Joint"
Cohesion: 0.17
Nodes (12): Beast, Build, leg_of(), Pose, Joint, Arm, Forearm, Head (+4 more)

### Community 81 - "smooth"
Cohesion: 0.22
Nodes (4): smooth(), drawer(), OPEN, Swing

### Community 82 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 83 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 85 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 87 - "BeastDoing"
Cohesion: 0.28
Nodes (6): as_beast(), Beast, BeastDoing, Act, Go, Limbs

## Knowledge Gaps
- **125 isolated node(s):** `Body`, `All`, `Corner`, `Face`, `Point` (+120 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 378 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `scale`, `render.rs`, `src/beat.rs`, `m_inverse`, `parse_with`, `cubes`, `anim/face.rs`, `Build`, `src/face.rs`, `m_dir`, `Seg`, `sub`, `act.rs`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `.at`, `src/anim.rs`, `Wall`, `borrow.rs`, `.mesh`, `hold.rs`, `parse`, `build.rs`, `Curve`, `.held_at`, `Pivot`, `Measured`, `.add_stance`, `Q`, `Performer`, `m_mul`, `.crouched`, `.add_faces`, `Node`, `beast_show`, `cubes`, `M4`, `Joint`, `FaceNode`, `bow.rs`, `AimTarget`, `BeastDoing`?**
  _High betweenness centrality (0.199) - this node is a cross-community bridge._
- **Are the 227 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 227 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Body`, `All`, `Corner` to the rest of the system?**
  _125 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.054274084124830396 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `scale`, `render.rs`, `unpack.rs`, `src/beat.rs`, `m_inverse`, `cubes`, `m_dir`, `.add_stance`, `sub`, `stance.rs`, `rig.rs`, `Plan`, `.at`, `fbx.rs`, `src/anim.rs`, `borrow.rs`, `.mesh`, `Measured`, `.add_stance`, `m_mul`, `.add_faces`, `V3`, `Node`, `beast_show`, `cubes`?**
  _High betweenness centrality (0.127) - this node is a cross-community bridge._
- **Are the 33 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 33 INFERRED edges - model-reasoned connections that need verification._
- **Should `src/beat.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07380520266182698 - nodes in this community are weakly interconnected._