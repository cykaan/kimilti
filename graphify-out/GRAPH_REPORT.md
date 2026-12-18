# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 66 files · ~226,612 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 129 file(s) not represented in the graph (top: .glb 58, .kimilti 52, .kpr 7)
- WARNING: 129 of 284 files seen (45%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1826 nodes · 7002 edges · 83 communities (71 shown, 12 thin omitted)
- Extraction: 77% EXTRACTED · 23% INFERRED · 0% AMBIGUOUS · INFERRED: 1598 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `40f9068c`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- hold.rs
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- Ride
- README.md
- with
- with
- bug.yml
- .total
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
- hold/ride.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- lib.rs
- .crouched
- stance.rs
- .act
- on
- sub
- kımıltı yol haritası
- act.rs
- .turn
- Kind
- rig.rs
- about
- fbx.rs
- .at
- .clips
- Doing
- Hold
- borrow.rs
- BeastDoing
- From
- parse
- build.rs
- replay
- bow.rs
- Curve
- Going
- Pivot
- Plan
- smooth
- .fits
- V3
- lang.rs
- Chan
- Part
- Joint
- .turned
- Part
- .strike
- gif.rs
- Doing
- FaceNode
- Show
- Prop
- Action
- Node
- Scene<'_>
- .add_faces
- tests/anim.rs
- Ease
- .pose
- .channels
- Way
- Q
- .value
- Plan

## God Nodes (most connected - your core abstractions)
1. `V3` - 274 edges
2. `sub()` - 187 edges
3. `m_point()` - 169 edges
4. `Glb` - 150 edges
5. `scale()` - 125 edges
6. `M4` - 121 edges
7. `dot()` - 99 edges
8. `m_mul()` - 99 edges
9. `m_inverse()` - 98 edges
10. `norm()` - 93 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (83 total, 12 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.18
Nodes (8): End, Flight, Paddle, PUT, Blade, DODGES, TAKE, THROWN

### Community 1 - "anim/face.rs"
Cohesion: 0.14
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (45): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, Prim (+37 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

### Community 5 - "Ride"
Cohesion: 0.06
Nodes (33): through(), fetch(), at(), Keys, part(), Phase, Down, Fall (+25 more)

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

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.12
Nodes (37): Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT, blow() (+29 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.10
Nodes (45): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor() (+37 more)

### Community 23 - "Glb"
Cohesion: 0.05
Nodes (87): part(), active(), add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through() (+79 more)

### Community 24 - "hold/ride.rs"
Cohesion: 0.32
Nodes (4): boat(), loose_in(), named(), Spin

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "lib.rs"
Cohesion: 0.14
Nodes (19): Report, Song, clips(), convert(), files(), follow_energy(), follow_hits(), GODOT_IMPORT (+11 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "stance.rs"
Cohesion: 0.10
Nodes (24): Goals, set(), ends_low(), let_go(), Local, UP, Aim, aim() (+16 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (41): Foot, m_point(), sub(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does() (+33 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (28): Face, face_side(), Kind, Act, Beast, Bend, Face, Hop (+20 more)

### Community 38 - "rig.rs"
Cohesion: 0.06
Nodes (53): Beast, Drive, flat(), furthest(), Leg, mean(), Source, back() (+45 more)

### Community 39 - "about"
Cohesion: 0.24
Nodes (16): about(), around(), below(), curve(), Local, look(), Made, put() (+8 more)

### Community 40 - "fbx.rs"
Cohesion: 0.11
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, euler(), Moves, NONE (+12 more)

### Community 41 - ".at"
Cohesion: 0.11
Nodes (33): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), bones(), borrowed_clips_keep_their_pose_and_their_feet(), carries_while_walking_and_drinks_while_sitting(), climbs_a_pole_and_slides_down(), climbs_hand_over_hand(), close_to() (+25 more)

### Community 42 - ".clips"
Cohesion: 0.29
Nodes (3): model(), read(), Scene<'a>

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

### Community 45 - "borrow.rs"
Cohesion: 0.12
Nodes (27): along(), back(), Body, Clip, clip_names(), clips(), corners(), Drive (+19 more)

### Community 46 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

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
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 52 - "Curve"
Cohesion: 0.15
Nodes (15): catmull_rom(), Curve, straight(), Gait, Hold, Leg, Level, natural_cycles() (+7 more)

### Community 53 - "Going"
Cohesion: 0.18
Nodes (7): Gait, Going, Hold, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Plan"
Cohesion: 0.27
Nodes (3): Moves, Plan, Played

### Community 57 - ".fits"
Cohesion: 0.11
Nodes (15): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+7 more)

### Community 58 - "V3"
Cohesion: 0.12
Nodes (27): Aim, AimTarget, Node, Point, Feet, plant(), frame_turn(), knee() (+19 more)

### Community 59 - "lang.rs"
Cohesion: 0.20
Nodes (18): find(), answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt() (+10 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 63 - ".turned"
Cohesion: 0.36
Nodes (4): Dodge, Hinge, OPEN, Swing

### Community 64 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 65 - ".strike"
Cohesion: 0.08
Nodes (24): ease(), Busy, Butt, Carried, Dies, Facing, Ahead, Body (+16 more)

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "FaceNode"
Cohesion: 0.19
Nodes (5): FaceNode, Faces, Morphs, Now, shut()

### Community 69 - "Show"
Cohesion: 0.29
Nodes (3): Show, Beast, Person

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 72 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Scene<'_>"
Cohesion: 0.11
Nodes (16): file_name(), By, All, Corner, Face, Point, Corner, cut() (+8 more)

### Community 75 - ".add_faces"
Cohesion: 0.18
Nodes (10): Jaw, JawBone, Plan, script_name(), a_mouth_says_turkish_as_it_is_written(), babble(), blinks(), felt_in() (+2 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.07
Nodes (31): plan(), a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), beast(), BEAST, beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+23 more)

### Community 78 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 80 - ".pose"
Cohesion: 0.20
Nodes (6): Arm, Aside, Leg, Performer, Pose, q_axis_angle()

### Community 81 - ".channels"
Cohesion: 0.20
Nodes (3): From, l(), r()

### Community 83 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 85 - "Q"
Cohesion: 0.15
Nodes (18): moves(), reach(), settle(), worlds(), Loose, Swung, around(), joints() (+10 more)

### Community 89 - "Plan"
Cohesion: 0.12
Nodes (15): between(), blend(), Gait, heads(), LOOK, moment(), Plan, Stay (+7 more)

## Knowledge Gaps
- **128 isolated node(s):** `Plan`, `Close`, `Drag`, `Dress`, `Meet` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 387 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `Ride`, `parse_with`, `cubes`, `Glb`, `hold/ride.rs`, `src/face.rs`, `lib.rs`, `.crouched`, `stance.rs`, `.act`, `sub`, `Kind`, `rig.rs`, `about`, `fbx.rs`, `.at`, `.clips`, `Hold`, `borrow.rs`, `BeastDoing`, `parse`, `build.rs`, `bow.rs`, `Curve`, `Going`, `Pivot`, `smooth`, `.fits`, `lang.rs`, `.turned`, `.strike`, `FaceNode`, `Node`, `Scene<'_>`, `tests/anim.rs`, `.pose`, `Way`, `Q`, `Plan`?**
  _High betweenness centrality (0.216) - this node is a cross-community bridge._
- **Are the 231 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 231 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Plan`, `Close`, `Drag` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.14210526315789473 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `anim/face.rs`, `render.rs`, `unpack.rs`, `cubes`, `lib.rs`, `stance.rs`, `rig.rs`, `about`, `fbx.rs`, `.clips`, `borrow.rs`, `.fits`, `V3`, `.strike`, `Scene<'_>`, `.add_faces`, `tests/anim.rs`, `Q`, `Plan`?**
  _High betweenness centrality (0.117) - this node is a cross-community bridge._
- **Are the 38 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 38 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05297297297297297 - nodes in this community are weakly interconnected._