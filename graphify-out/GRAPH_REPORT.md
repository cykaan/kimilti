# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~237,481 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 139 file(s) not represented in the graph (top: .glb 63, .kimilti 57, .kpr 7)
- WARNING: 139 of 302 files seen (46%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1876 nodes · 7318 edges · 90 communities (76 shown, 14 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1754 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `00653ebd`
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
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- cubes
- src/anim.rs
- .strike
- make_songs.py
- src/face.rs
- check_secrets.py
- scale
- .crouched
- .moved_at
- add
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
- Hold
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
- M4
- Paddle
- Plan
- lang.rs
- Chan
- Part
- Joint
- gif.rs
- Act
- smooth
- FaceNode
- Doing
- Part
- skin.rs
- Prop
- .total
- Action
- Node
- .now
- .add_faces
- tests/anim.rs
- Pace
- bow.rs
- Glb
- Way
- Performer
- V3
- BeastDoing
- .value
- .clips
- Meet
- Pour
- strike.rs
- Aside

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 199 edges
3. `m_point()` - 186 edges
4. `Glb` - 155 edges
5. `scale()` - 132 edges
6. `M4` - 129 edges
7. `m_mul()` - 109 edges
8. `m_inverse()` - 108 edges
9. `norm()` - 107 edges
10. `dot()` - 106 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `a_thing_from_the_belt_needs_a_free_hand()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (90 total, 14 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.24
Nodes (7): End, Flight, PUT, TAKE, THROWN, Bearer, Together

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (45): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, Prim (+37 more)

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
Cohesion: 0.18
Nodes (7): around(), mix(), Plan, Plan, uneven(), m_mul(), mul()

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "lang.rs"
Cohesion: 0.13
Nodes (32): Tempo, ANSWERS, Around, axis(), beats(), BELT, Change, Dangle (+24 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.12
Nodes (32): a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), clips_become_separate_animations(), close(), cubes() (+24 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.16
Nodes (40): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+32 more)

### Community 24 - ".strike"
Cohesion: 0.15
Nodes (11): ease(), Busy, Butt, Carried, Dies, Facing, Ahead, Body (+3 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "scale"
Cohesion: 0.12
Nodes (32): frame_turn(), EyeBone, face_rotation(), flat(), Plan, rolls(), Barrow, flat() (+24 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - ".moved_at"
Cohesion: 0.13
Nodes (14): active(), cut_short(), goes_low(), Seg, shake(), Show, Beast, Person (+6 more)

### Community 31 - "add"
Cohesion: 0.28
Nodes (6): Arm, Leg, Pose, corners(), add(), q_axis_angle()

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
Cohesion: 0.07
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - ".keep_clear"
Cohesion: 0.11
Nodes (15): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+7 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.07
Nodes (48): back(), DRAWN, DT, Loose, most_of(), named_end(), Side, Solid (+40 more)

### Community 39 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 41 - ".at"
Cohesion: 0.11
Nodes (35): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+27 more)

### Community 42 - "about"
Cohesion: 0.14
Nodes (31): about(), around(), below(), curve(), Local, look(), Made, put() (+23 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (38): along(), back(), Beast, Drive, flat(), furthest(), Leg, mean() (+30 more)

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (21): boat(), loose_in(), named(), Spin, at(), Keys, part(), Phase (+13 more)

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
Cohesion: 0.12
Nodes (30): Grasp, Measured, Aim, aim(), arm(), arms(), By, Body (+22 more)

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 53 - "Going"
Cohesion: 0.28
Nodes (4): Build, Going, Hold, Pose

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 56 - "M4"
Cohesion: 0.13
Nodes (8): Plan, Shot, heading(), Mounted, Plan, Fall, M4, Part

### Community 57 - "Paddle"
Cohesion: 0.33
Nodes (4): aims(), grip_of(), Paddle, plies()

### Community 58 - "Plan"
Cohesion: 0.10
Nodes (12): Plan, Foot, Hitch, Plan, around(), ends_low(), joints(), let_go() (+4 more)

### Community 59 - "lang.rs"
Cohesion: 0.23
Nodes (16): find(), answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt() (+8 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - "Act"
Cohesion: 0.13
Nodes (16): part(), bend(), tips(), doing(), is_blade(), Plan, head_end(), size() (+8 more)

### Community 65 - "smooth"
Cohesion: 0.24
Nodes (5): smooth(), Dodge, drawer(), OPEN, Swing

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Part"
Cohesion: 0.20
Nodes (10): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+2 more)

### Community 69 - "skin.rs"
Cohesion: 0.10
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - ".now"
Cohesion: 0.32
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 75 - ".add_faces"
Cohesion: 0.19
Nodes (5): Hand, Plan, Span, blinks(), felt_in()

### Community 76 - "tests/anim.rs"
Cohesion: 0.06
Nodes (38): plan(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), BEAST, borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins() (+30 more)

### Community 77 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 78 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 80 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 81 - "Performer"
Cohesion: 0.17
Nodes (4): From, l(), Performer, r()

### Community 82 - "V3"
Cohesion: 0.08
Nodes (30): through(), Aim, AimTarget, Node, Point, Stay, along(), belt() (+22 more)

### Community 83 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 85 - ".clips"
Cohesion: 0.36
Nodes (3): model(), read(), Scene<'a>

## Knowledge Gaps
- **128 isolated node(s):** `Around`, `Node`, `Clamp`, `Mirror`, `Repeat` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 390 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `m_mul`, `lang.rs`, `cubes`, `src/anim.rs`, `.strike`, `src/face.rs`, `scale`, `.crouched`, `.moved_at`, `add`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `fbx.rs`, `.at`, `about`, `Hold`, `borrow.rs`, `Ride`, `parse`, `build.rs`, `stance.rs`, `Curve`, `Going`, `Pivot`, `M4`, `Paddle`, `Plan`, `lang.rs`, `Act`, `smooth`, `FaceNode`, `Part`, `skin.rs`, `Node`, `tests/anim.rs`, `bow.rs`, `Way`, `Performer`, `BeastDoing`, `.clips`, `Meet`, `Pour`, `strike.rs`, `Aside`?**
  _High betweenness centrality (0.217) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Around`, `Node`, `Clamp` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `m_mul`, `cubes`, `src/anim.rs`, `.strike`, `scale`, `sub`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `borrow.rs`, `stance.rs`, `M4`, `Plan`, `Act`, `Part`, `skin.rs`, `.add_faces`, `tests/anim.rs`, `V3`, `.clips`?**
  _High betweenness centrality (0.126) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05368382080710848 - nodes in this community are weakly interconnected._