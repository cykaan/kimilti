# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~244,815 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 151 file(s) not represented in the graph (top: .glb 69, .kimilti 63, .kpr 7)
- WARNING: 151 of 320 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1900 nodes · 7488 edges · 95 communities (80 shown, 15 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1823 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ad69e123`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- borrow.rs
- README.md
- with
- with
- bug.yml
- norm
- src/beast.rs
- parse_motion
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- tests/anim.rs
- src/anim.rs
- gear.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- Seg
- dot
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
- bow.rs
- Wall
- Ride
- From
- parse
- build.rs
- parse_motion
- close
- Curve
- Going
- Pivot
- wall.rs
- hold/ride.rs
- stance.rs
- Ease
- Motion
- Chan
- Part
- smooth
- gif.rs
- .now
- hold.rs
- FaceNode
- Doing
- Part
- rest_world
- Prop
- .mesh
- Action
- Node
- Joint
- .add_faces
- Glb
- .add_shot
- M4
- Way
- src/ride.rs
- Q
- .turn
- Meet
- .value
- paddle.rs
- .add_ride
- strike.rs
- lib.rs
- Plan
- .take
- smooth
- .add_hitches

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 213 edges
3. `m_point()` - 200 edges
4. `Glb` - 157 edges
5. `scale()` - 134 edges
6. `M4` - 132 edges
7. `m_mul()` - 120 edges
8. `m_inverse()` - 119 edges
9. `norm()` - 114 edges
10. `dot()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `close()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (95 total, 15 thin omitted)

### Community 0 - "replay"
Cohesion: 0.26
Nodes (13): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (44): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+36 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

### Community 5 - "borrow.rs"
Cohesion: 0.06
Nodes (28): Beast, Drive, flat(), furthest(), Leg, Source, Body, Clip (+20 more)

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

### Community 11 - "norm"
Cohesion: 0.13
Nodes (14): flat(), Plan, Plan, Plan, drawer(), handle(), Plan, Plan (+6 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_motion"
Cohesion: 0.12
Nodes (26): split_combined(), ANSWERS, Around, BELT, Bone, Change, Dangle, DRAGS (+18 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "tests/anim.rs"
Cohesion: 0.07
Nodes (42): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST (+34 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.15
Nodes (42): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), BARROW_BEND (+34 more)

### Community 24 - "gear.rs"
Cohesion: 0.21
Nodes (11): belt(), CHANGE, fetch(), GRAB, IN, OUT, places(), surface() (+3 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.17
Nodes (6): Arm, Aside, From, part(), Performer, Pose

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Seg"
Cohesion: 0.17
Nodes (9): active(), cut_short(), goes_low(), Seg, shake(), Show, Beast, Person (+1 more)

### Community 31 - "dot"
Cohesion: 0.25
Nodes (11): Leg, heads(), corners(), struck_with(), Thing, cut(), bone_weights(), add() (+3 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (53): m_inverse(), m_point(), sub(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend(), a_face_of_parts_blinks_talks_and_frowns() (+45 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.05
Nodes (39): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+31 more)

### Community 36 - ".keep_clear"
Cohesion: 0.10
Nodes (16): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+8 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (24): as_beast(), Beast, BeastDoing, Act, Go, face_side(), Kind, Act (+16 more)

### Community 38 - "rig.rs"
Cohesion: 0.09
Nodes (45): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+37 more)

### Community 39 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.18
Nodes (11): BINARY, BROKEN, Bytes, DEPTH, Moves, NONE, OLD, SECOND (+3 more)

### Community 41 - ".at"
Cohesion: 0.10
Nodes (37): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+29 more)

### Community 42 - "about"
Cohesion: 0.10
Nodes (41): around(), below(), curve(), Local, look(), Made, put(), spot() (+33 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 46 - "Ride"
Cohesion: 0.23
Nodes (4): at(), part(), Ride, .FLOOR

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "parse_motion"
Cohesion: 0.22
Nodes (16): Tempo, axis(), beats(), is_vec(), Look, LookAt, Node, Point (+8 more)

### Community 51 - "close"
Cohesion: 0.16
Nodes (30): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+22 more)

### Community 52 - "Curve"
Cohesion: 0.14
Nodes (15): Curve, Curve, FINE, Gait, Hold, Leg, Level, natural_cycles() (+7 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "wall.rs"
Cohesion: 0.16
Nodes (13): through(), along(), EDGE, FOREVER, Hang, Along, Drop, Jump (+5 more)

### Community 56 - "hold/ride.rs"
Cohesion: 0.16
Nodes (10): boat(), loose_in(), named(), Phase, Down, Fall, Leap, On (+2 more)

### Community 57 - "stance.rs"
Cohesion: 0.07
Nodes (37): Aim, aim(), arms(), Busy, Butt, By, Body, Gun (+29 more)

### Community 58 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 59 - "Motion"
Cohesion: 0.21
Nodes (15): answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+7 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): find(), Chan, Blink, Jaw, Mood, Open, Press, Purse (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "smooth"
Cohesion: 0.32
Nodes (4): Dodge, Hinge, OPEN, Swing

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".now"
Cohesion: 0.32
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 65 - "hold.rs"
Cohesion: 0.16
Nodes (8): Flight, TIPPED, PUT, TAKE, THROWN, Bearer, Together, Wrist

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 69 - "rest_world"
Cohesion: 0.21
Nodes (5): End, Hand, Hold, Plan, rest_world()

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - ".mesh"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 72 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.20
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - ".add_faces"
Cohesion: 0.20
Nodes (7): Jaw, JawBone, Plan, script_name(), Span, blinks(), felt_in()

### Community 76 - "Glb"
Cohesion: 0.14
Nodes (9): box_through(), thin(), face_wall(), head_end(), local_matrix(), Plan, Rod, own_bounds() (+1 more)

### Community 77 - ".add_shot"
Cohesion: 0.14
Nodes (5): Plan, Shot, tips(), Plan, uneven()

### Community 78 - "M4"
Cohesion: 0.11
Nodes (26): about(), blend(), turn(), worlds(), Hitch, around(), Barrow, tipped() (+18 more)

### Community 79 - "Way"
Cohesion: 0.33
Nodes (5): Way, Bend, Jump, Line, Stay

### Community 80 - "src/ride.rs"
Cohesion: 0.29
Nodes (6): Keys, Seat, Bike, Car, Saddle, Wheel

### Community 81 - "Q"
Cohesion: 0.13
Nodes (20): along(), back(), mean(), Drive, frame_turn(), Grasp, knee(), pair_up() (+12 more)

### Community 85 - "paddle.rs"
Cohesion: 0.67
Nodes (3): aims(), grip_of(), plies()

### Community 86 - ".add_ride"
Cohesion: 0.21
Nodes (3): heading(), Mounted, Plan

### Community 89 - "lib.rs"
Cohesion: 0.14
Nodes (18): Report, Song, clips(), convert(), files(), follow_energy(), follow_hits(), GODOT_IMPORT (+10 more)

### Community 90 - "Plan"
Cohesion: 0.13
Nodes (13): Plan, Stay, Foot, Cord, Paddle, Pour, Spin, Plan (+5 more)

### Community 91 - ".take"
Cohesion: 0.34
Nodes (7): floor_of(), bend(), doing(), is_blade(), Size, size(), thing()

### Community 93 - ".add_hitches"
Cohesion: 0.40
Nodes (3): flat(), Plan, rolls()

## Knowledge Gaps
- **128 isolated node(s):** `Linear`, `Smooth`, `In`, `Out`, `Bounce` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 392 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `Plan` to `anim/face.rs`, `render.rs`, `borrow.rs`, `norm`, `src/beast.rs`, `parse_motion`, `tests/anim.rs`, `src/anim.rs`, `gear.rs`, `src/face.rs`, `Performer`, `.crouched`, `Seg`, `dot`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `.at`, `about`, `bow.rs`, `parse`, `build.rs`, `parse_motion`, `close`, `Curve`, `Going`, `Pivot`, `stance.rs`, `Motion`, `smooth`, `hold.rs`, `FaceNode`, `rest_world`, `.mesh`, `Node`, `Glb`, `.add_shot`, `M4`, `Q`, `Meet`, `.add_ride`, `strike.rs`, `lib.rs`, `.take`, `.add_hitches`?**
  _High betweenness centrality (0.231) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Linear`, `Smooth`, `In` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `borrow.rs`, `norm`, `src/anim.rs`, `gear.rs`, `dot`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `close`, `stance.rs`, `rest_world`, `.mesh`, `Node`, `.add_faces`, `.add_shot`, `M4`, `Q`, `.add_ride`, `lib.rs`, `Plan`, `.take`, `.add_hitches`?**
  _High betweenness centrality (0.086) - this node is a cross-community bridge._
- **Are the 46 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 46 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05517503805175038 - nodes in this community are weakly interconnected._