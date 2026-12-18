# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 64 files · ~221,084 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 121 file(s) not represented in the graph (top: .glb 54, .kimilti 48, .kpr 7)
- WARNING: 121 of 270 files seen (45%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1803 nodes · 6908 edges · 81 communities (70 shown, 11 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1551 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `217b27c1`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Ease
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
- part
- .crouched
- V3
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
- m_inverse
- M4
- borrow.rs
- .mesh
- M4
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- lang.rs
- Curve
- Going
- Pivot
- act_option
- .play_beast
- .strike
- Q
- lang.rs
- Chan
- Part
- Joint
- scale
- Way
- From
- gif.rs
- Doing
- FaceNode
- .add_faces
- Way
- Action
- Node
- Part
- cubes
- .now
- By
- Prop
- Performer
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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (81 total, 11 thin omitted)

### Community 0 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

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
Cohesion: 0.06
Nodes (35): through(), boat(), loose_in(), Spin, at(), Keys, part(), Phase (+27 more)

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
Cohesion: 0.14
Nodes (13): active(), Aim, AimTarget, Node, Point, thin(), goes_low(), Seg (+5 more)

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
Cohesion: 0.16
Nodes (30): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+22 more)

### Community 24 - ".act"
Cohesion: 0.30
Nodes (4): Beast, Build, leg_of(), Pose

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "part"
Cohesion: 0.25
Nodes (3): Aside, From, part()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "V3"
Cohesion: 0.08
Nodes (36): Leg, Stay, furthest(), Grasp, knee(), tips(), Dodge, Aim (+28 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.15
Nodes (37): m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other(), behind_cover_it_is_out_of_sight_until_it_looks() (+29 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - "gear.rs"
Cohesion: 0.23
Nodes (10): belt(), CHANGE, GRAB, IN, OUT, places(), surface(), THERE (+2 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (25): as_beast(), Beast, BeastDoing, Act, Go, Bend, face_side(), Kind (+17 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (44): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+36 more)

### Community 39 - "Plan"
Cohesion: 0.10
Nodes (41): about(), around(), below(), curve(), Local, look(), Made, put() (+33 more)

### Community 40 - "src/anim.rs"
Cohesion: 0.15
Nodes (39): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+31 more)

### Community 41 - ".at"
Cohesion: 0.10
Nodes (37): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+29 more)

### Community 42 - "fbx.rs"
Cohesion: 0.16
Nodes (13): BINARY, BROKEN, Bytes, DEPTH, is(), Moves, OLD, Placing (+5 more)

### Community 43 - "m_inverse"
Cohesion: 0.11
Nodes (18): bend(), Plan, Shot, doing(), is_blade(), Plan, Plan, Plan (+10 more)

### Community 44 - "M4"
Cohesion: 0.12
Nodes (13): around(), End, Flight, mix(), Solid, room(), Walls, Skin (+5 more)

### Community 45 - "borrow.rs"
Cohesion: 0.07
Nodes (29): along(), Beast, Drive, Leg, Body, Clip, clip_names(), clips() (+21 more)

### Community 46 - ".mesh"
Cohesion: 0.15
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 47 - "M4"
Cohesion: 0.05
Nodes (32): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing (+24 more)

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
Cohesion: 0.10
Nodes (19): ANSWERS, Around, BELT, blow(), Bone, Dangle, DRAGS, Heading (+11 more)

### Community 52 - "Curve"
Cohesion: 0.15
Nodes (15): Curve, Curve, FINE, Gait, Hold, Leg, Level, natural_cycles() (+7 more)

### Community 53 - "Going"
Cohesion: 0.14
Nodes (10): Doing, Act, Going, Gait, Going, Hold, Pace, Gallop (+2 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "act_option"
Cohesion: 0.40
Nodes (4): act_option(), pair(), usual_answer(), wound()

### Community 56 - ".play_beast"
Cohesion: 0.23
Nodes (6): back(), flat(), mean(), Source, turn(), uneven()

### Community 57 - ".strike"
Cohesion: 0.07
Nodes (21): Busy, Butt, at(), bounds(), Carried, Few, Local, MANY (+13 more)

### Community 58 - "Q"
Cohesion: 0.14
Nodes (21): blend(), laid(), back(), Rod, around(), Plan, arm(), arms() (+13 more)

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

### Community 63 - "scale"
Cohesion: 0.15
Nodes (24): heads(), frame_turn(), face_rotation(), heading(), Size, handle(), Hinge, turn_to() (+16 more)

### Community 64 - "Way"
Cohesion: 0.33
Nodes (6): Curve, Way, Bend, Jump, Line, Stay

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
Nodes (8): Hand, Jaw, Plan, script_name(), Span, blinks(), Face, felt_in()

### Community 71 - "Way"
Cohesion: 0.15
Nodes (9): Channels, l(), r(), Steps, Way, Ahead, Back, Side (+1 more)

### Community 72 - "Action"
Cohesion: 0.18
Nodes (5): Action, ACTIONS, STILL, Low, out_of_sight()

### Community 73 - "Node"
Cohesion: 0.19
Nodes (8): by_id(), model(), Node, NONE, parse(), pictures(), read(), Scene<'a>

### Community 75 - "Part"
Cohesion: 0.25
Nodes (8): Part, Brow, Eye, EyeBone, Finger, Head, JawBone, Mouth

### Community 76 - "cubes"
Cohesion: 0.07
Nodes (44): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST (+36 more)

### Community 77 - ".now"
Cohesion: 0.38
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 78 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "Performer"
Cohesion: 0.25
Nodes (3): Arm, Performer, Pose

## Knowledge Gaps
- **126 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+121 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 380 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `Ride`, `.at`, `parse_with`, `cubes`, `Glb`, `.act`, `src/face.rs`, `part`, `.crouched`, `m_dir`, `sub`, `gear.rs`, `Kind`, `rig.rs`, `Plan`, `src/anim.rs`, `.at`, `fbx.rs`, `m_inverse`, `M4`, `borrow.rs`, `.mesh`, `M4`, `parse`, `build.rs`, `lang.rs`, `Curve`, `Going`, `Pivot`, `.play_beast`, `.strike`, `Q`, `scale`, `FaceNode`, `.add_faces`, `Way`, `Node`, `cubes`, `Performer`?**
  _High betweenness centrality (0.200) - this node is a cross-community bridge._
- **Are the 228 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 228 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _126 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `cubes`, `V3`, `m_dir`, `gear.rs`, `rig.rs`, `Plan`, `src/anim.rs`, `fbx.rs`, `m_inverse`, `M4`, `borrow.rs`, `.mesh`, `.play_beast`, `.strike`, `Q`, `scale`, `.add_faces`, `Node`?**
  _High betweenness centrality (0.101) - this node is a cross-community bridge._
- **Are the 35 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 35 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05541346973572037 - nodes in this community are weakly interconnected._