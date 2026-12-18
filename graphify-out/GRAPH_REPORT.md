# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~236,432 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 139 file(s) not represented in the graph (top: .glb 63, .kimilti 57, .kpr 7)
- WARNING: 139 of 302 files seen (46%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1872 nodes · 7319 edges · 89 communities (79 shown, 10 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1775 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f26d5077`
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
- m_mul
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
- .strike
- make_songs.py
- src/face.rs
- check_secrets.py
- m_inverse
- .crouched
- V3
- add
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- between.rs
- fbx.rs
- .at
- around.rs
- Doing
- Plan
- borrow.rs
- Ride
- From
- parse
- build.rs
- replay
- stance.rs
- Curve
- Going
- Pivot
- Ease
- .take
- Paddle
- rise.rs
- lang.rs
- Chan
- Part
- Joint
- FaceNode
- .matrix
- .act
- .now
- Doing
- Part
- skin.rs
- Prop
- hold/ride.rs
- Action
- Node
- Scene<'_>
- .add_faces
- tests/anim.rs
- Facing
- Phase
- M4
- part
- Performer
- gear.rs
- Way
- .value
- Q
- Doing
- BeastDoing

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 197 edges
3. `m_point()` - 184 edges
4. `Glb` - 154 edges
5. `scale()` - 131 edges
6. `M4` - 129 edges
7. `m_mul()` - 108 edges
8. `m_inverse()` - 107 edges
9. `dot()` - 106 edges
10. `norm()` - 106 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (89 total, 10 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.08
Nodes (15): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Meet, Pour (+7 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.13
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (44): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+36 more)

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

### Community 11 - "m_mul"
Cohesion: 0.12
Nodes (16): active(), tips(), End, Hand, Hold, Plan, head_end(), Plan (+8 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.13
Nodes (36): Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT, Bone (+28 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.10
Nodes (39): plan(), a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), clips_become_separate_animations() (+31 more)

### Community 23 - "Glb"
Cohesion: 0.05
Nodes (65): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), beast_legs() (+57 more)

### Community 24 - ".strike"
Cohesion: 0.18
Nodes (8): ease(), Busy, Butt, Carried, Dies, Low, out_of_sight(), Plan

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "m_inverse"
Cohesion: 0.13
Nodes (8): Hitch, rolls(), Barrow, flat(), Plan, tipped(), Plan, m_inverse()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "V3"
Cohesion: 0.12
Nodes (33): heads(), reach(), flat(), Source, frame_turn(), knee(), face_rotation(), flat() (+25 more)

### Community 31 - "add"
Cohesion: 0.31
Nodes (5): Arm, Leg, Performer, Pose, add()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.15
Nodes (48): animate(), m_point(), sub(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_face_of_parts_blinks_talks_and_frowns(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar() (+40 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - ".keep_clear"
Cohesion: 0.10
Nodes (16): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+8 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (26): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (44): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+36 more)

### Community 39 - "between.rs"
Cohesion: 0.22
Nodes (17): between(), carry(), Feet, Gait, Goals, LOOK, moment(), moves() (+9 more)

### Community 40 - "fbx.rs"
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+9 more)

### Community 41 - ".at"
Cohesion: 0.11
Nodes (35): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+27 more)

### Community 42 - "around.rs"
Cohesion: 0.26
Nodes (13): about(), around(), below(), curve(), Local, look(), Made, put() (+5 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, doing(), Meet, Open, Put (+5 more)

### Community 44 - "Plan"
Cohesion: 0.18
Nodes (3): Plan, Foot, Plan

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (36): along(), back(), Beast, Drive, furthest(), Leg, Body, Clip (+28 more)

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

### Community 50 - "replay"
Cohesion: 0.26
Nodes (13): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 51 - "stance.rs"
Cohesion: 0.13
Nodes (18): Aim, By, Body, Gun, Hand, close(), EASE, Hand (+10 more)

### Community 52 - "Curve"
Cohesion: 0.16
Nodes (13): FINE, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.23
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 56 - ".take"
Cohesion: 0.45
Nodes (4): bend(), is_blade(), Size, thing()

### Community 57 - "Paddle"
Cohesion: 0.40
Nodes (4): aims(), grip_of(), Paddle, plies()

### Community 58 - "rise.rs"
Cohesion: 0.22
Nodes (6): around(), ends_low(), joints(), let_go(), Local, UP

### Community 59 - "lang.rs"
Cohesion: 0.18
Nodes (20): find(), free_hand(), Act, answer_blows(), blow(), bring_partners(), called(), drag_along() (+12 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.22
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 63 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 64 - ".matrix"
Cohesion: 0.33
Nodes (3): Placing, Scene, Skin

### Community 65 - ".act"
Cohesion: 0.33
Nodes (3): Beast, leg_of(), Pose

### Community 66 - ".now"
Cohesion: 0.38
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Part"
Cohesion: 0.25
Nodes (8): Part, Brow, Eye, EyeBone, Finger, Head, JawBone, Mouth

### Community 69 - "skin.rs"
Cohesion: 0.14
Nodes (10): By, All, Corner, Face, Point, Corner, Layer, letters() (+2 more)

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "hold/ride.rs"
Cohesion: 0.20
Nodes (8): boat(), loose_in(), named(), Spin, Seat, Bike, Car, Saddle

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.20
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Scene<'_>"
Cohesion: 0.32
Nodes (4): file_name(), last(), Paints, Scene<'_>

### Community 75 - ".add_faces"
Cohesion: 0.17
Nodes (8): Hand, Jaw, Plan, script_name(), Span, blinks(), Face, felt_in()

### Community 76 - "tests/anim.rs"
Cohesion: 0.07
Nodes (33): a_blade_lands_where_it_is_aimed_and_stops_there(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), BEAST, borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins(), build_runs_forma_when_available() (+25 more)

### Community 77 - "Facing"
Cohesion: 0.50
Nodes (4): Facing, Ahead, Body, Turning

### Community 78 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Down, Fall, Leap, On, Slump, Up

### Community 79 - "M4"
Cohesion: 0.12
Nodes (14): around(), laid(), Plan, Shot, Flight, heading(), mix(), Plan (+6 more)

### Community 81 - "Performer"
Cohesion: 0.14
Nodes (4): From, l(), r(), mean()

### Community 82 - "gear.rs"
Cohesion: 0.18
Nodes (15): through(), Measured, along(), belt(), CHANGE, fetch(), GRAB, IN (+7 more)

### Community 83 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 85 - "Q"
Cohesion: 0.13
Nodes (25): blend(), Plan, turn_to(), local_matrix(), back(), Solid, Plan, aim() (+17 more)

### Community 86 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 92 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

## Knowledge Gaps
- **128 isolated node(s):** `Beast`, `Node`, `Ahead`, `Back`, `Side` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 388 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `m_mul`, `src/beast.rs`, `parse_with`, `cubes`, `Glb`, `.strike`, `src/face.rs`, `m_inverse`, `.crouched`, `add`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `between.rs`, `.at`, `around.rs`, `Plan`, `borrow.rs`, `parse`, `build.rs`, `stance.rs`, `Curve`, `Going`, `Pivot`, `.take`, `Paddle`, `rise.rs`, `lang.rs`, `FaceNode`, `.matrix`, `.act`, `skin.rs`, `hold/ride.rs`, `Node`, `.add_faces`, `tests/anim.rs`, `M4`, `part`, `Performer`, `gear.rs`, `Way`, `Q`, `BeastDoing`?**
  _High betweenness centrality (0.217) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Ahead` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hold.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0812807881773399 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `anim/face.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `m_mul`, `cubes`, `.strike`, `m_inverse`, `V3`, `.keep_clear`, `rig.rs`, `between.rs`, `fbx.rs`, `around.rs`, `borrow.rs`, `stance.rs`, `.take`, `rise.rs`, `.matrix`, `skin.rs`, `Node`, `Scene<'_>`, `.add_faces`, `gear.rs`, `Q`?**
  _High betweenness centrality (0.089) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13333333333333333 - nodes in this community are weakly interconnected._