# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~216,109 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 113 file(s) not represented in the graph (top: .glb 50, .kimilti 44, .kpr 7)
- WARNING: 113 of 257 files seen (44%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1789 nodes · 6806 edges · 75 communities (64 shown, 11 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1511 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `6d7ca31f`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Ease
- FaceNode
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
- Loose
- Seg
- .add_stance
- .total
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
- Doing
- borrow.rs
- .mesh
- hold.rs
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- Curve
- Mouth
- Pivot
- Measured
- .add_stance
- M4
- lang.rs
- Chan
- Part
- dot
- From
- gif.rs
- Doing
- .crouched
- .add_faces
- .matrix
- .in_hand
- Action
- Node
- Part
- cubes
- Prop
- Joint
- .value
- BeastDoing

## God Nodes (most connected - your core abstractions)
1. `V3` - 270 edges
2. `sub()` - 176 edges
3. `m_point()` - 157 edges
4. `Glb` - 146 edges
5. `scale()` - 121 edges
6. `M4` - 118 edges
7. `m_mul()` - 95 edges
8. `dot()` - 93 edges
9. `m_inverse()` - 93 edges
10. `norm()` - 89 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (75 total, 11 thin omitted)

### Community 0 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 1 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (45): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, Prim (+37 more)

### Community 3 - "unpack.rs"
Cohesion: 0.16
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - "Wall"
Cohesion: 0.06
Nodes (34): through(), along(), Spin, fetch(), at(), Keys, part(), Phase (+26 more)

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
Cohesion: 0.06
Nodes (68): part(), add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), climb_curve() (+60 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "parse_with"
Cohesion: 0.12
Nodes (38): Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT, blow() (+30 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.20
Nodes (23): attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), forma_files_take_z_up_offsets() (+15 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (17): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+9 more)

### Community 24 - "Build"
Cohesion: 0.22
Nodes (8): Build, Gait, Going, Hold, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 29 - "Seg"
Cohesion: 0.12
Nodes (19): active(), Aim, AimTarget, Node, Point, Stay, face_rotation(), goes_low() (+11 more)

### Community 30 - ".add_stance"
Cohesion: 0.19
Nodes (5): Busy, Butt, Carried, Dies, Plan

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.14
Nodes (30): m_point(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), armed(), behind_cover_it_is_out_of_sight_until_it_looks() (+22 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.05
Nodes (38): Aside, ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP (+30 more)

### Community 36 - "stance.rs"
Cohesion: 0.13
Nodes (19): close(), EASE, Facing, Ahead, Body, Turning, Hand, headings() (+11 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (47): back(), DRAWN, DT, most_of(), named_end(), Side, Solid, SUB (+39 more)

### Community 39 - "Plan"
Cohesion: 0.09
Nodes (42): around(), below(), curve(), Local, look(), Made, put(), spot() (+34 more)

### Community 40 - "Performer"
Cohesion: 0.18
Nodes (4): From, l(), Performer, r()

### Community 41 - ".at"
Cohesion: 0.12
Nodes (42): sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), blows_tell_by_side_and_place(), blows_tell_on_partners_riders_and_beasts() (+34 more)

### Community 42 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 43 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (36): along(), back(), Beast, Drive, flat(), furthest(), Leg, mean() (+28 more)

### Community 46 - ".mesh"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 47 - "hold.rs"
Cohesion: 0.05
Nodes (33): ARROW, DRAWN, LOOSES, NOCKS, REACHES, Shot, Doing, Close (+25 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.23
Nodes (14): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+6 more)

### Community 52 - "Curve"
Cohesion: 0.15
Nodes (16): catmull_rom(), Curve, straight(), FINE, Gait, Hold, Leg, Level (+8 more)

### Community 53 - "Mouth"
Cohesion: 0.38
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Measured"
Cohesion: 0.18
Nodes (14): Grasp, Measured, belt(), CHANGE, GRAB, IN, OUT, places() (+6 more)

### Community 57 - ".add_stance"
Cohesion: 0.12
Nodes (15): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+7 more)

### Community 58 - "M4"
Cohesion: 0.13
Nodes (32): about(), blend(), reach(), around(), laid(), mix(), turn_to(), Aim (+24 more)

### Community 59 - "lang.rs"
Cohesion: 0.23
Nodes (15): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+7 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "dot"
Cohesion: 0.21
Nodes (13): Arm, Leg, Pose, frame_turn(), knee(), corners(), euler(), cut() (+5 more)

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
Cohesion: 0.16
Nodes (8): Hand, Jaw, Plan, script_name(), Span, blinks(), Face, felt_in()

### Community 70 - ".matrix"
Cohesion: 0.32
Nodes (3): model(), read(), Scene<'a>

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 75 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, Finger, Head, JawBone, Mouth

### Community 76 - "cubes"
Cohesion: 0.07
Nodes (45): plan(), animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), BEAST, beast_words_and_errors() (+37 more)

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "Joint"
Cohesion: 0.15
Nodes (11): Beast, leg_of(), Pose, Joint, Arm, Forearm, Head, Neck (+3 more)

### Community 87 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

## Knowledge Gaps
- **126 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Linear` (+121 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 380 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `Seg` to `FaceNode`, `render.rs`, `src/beat.rs`, `Wall`, `Glb`, `parse_with`, `cubes`, `anim/face.rs`, `Build`, `src/face.rs`, `Loose`, `.add_stance`, `sub`, `act.rs`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `Performer`, `.at`, `fbx.rs`, `borrow.rs`, `.mesh`, `hold.rs`, `parse`, `build.rs`, `Curve`, `Pivot`, `Measured`, `.add_stance`, `M4`, `dot`, `.crouched`, `.add_faces`, `.matrix`, `.in_hand`, `Node`, `cubes`, `Joint`, `BeastDoing`?**
  _High betweenness centrality (0.214) - this node is a cross-community bridge._
- **Are the 227 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 227 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _126 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05405405405405406 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `stance.rs`, `.add_faces`, `.matrix`, `Plan`, `src/beat.rs`, `rig.rs`, `fbx.rs`, `cubes`, `borrow.rs`, `.mesh`, `cubes`, `Measured`, `.add_stance`, `Seg`, `.add_stance`?**
  _High betweenness centrality (0.112) - this node is a cross-community bridge._
- **Are the 33 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 33 INFERRED edges - model-reasoned connections that need verification._
- **Should `src/beat.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07188778492109878 - nodes in this community are weakly interconnected._