# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~243,892 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 149 file(s) not represented in the graph (top: .glb 68, .kimilti 62, .kpr 7)
- WARNING: 149 of 317 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1898 nodes · 7486 edges · 94 communities (80 shown, 14 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1825 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `049ca596`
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
- M4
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
- Wall
- make_songs.py
- src/face.rs
- check_secrets.py
- .measure
- .crouched
- Seg
- Performer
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
- .clips
- Ride
- From
- parse
- build.rs
- .add_loose
- close
- Curve
- Going
- Pivot
- scale
- .add_ride
- stance.rs
- Ease
- Motion
- Chan
- Part
- .bake
- gif.rs
- .take
- hold.rs
- FaceNode
- Doing
- Glb
- m_dir
- Prop
- skin.rs
- Action
- Node
- Joint
- .add_faces
- animate
- .add_stance
- .add_barrow
- Scene<'_>
- .add_hitches
- Q
- Plan
- smooth
- .value
- Pace
- BeastDoing
- Way
- .total
- Loose
- .paddle_at
- Sight
- Mouth
- AimTarget

## God Nodes (most connected - your core abstractions)
1. `V3` - 287 edges
2. `sub()` - 212 edges
3. `m_point()` - 198 edges
4. `Glb` - 157 edges
5. `scale()` - 134 edges
6. `M4` - 132 edges
7. `m_mul()` - 119 edges
8. `m_inverse()` - 118 edges
9. `dot()` - 113 edges
10. `norm()` - 113 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (94 total, 14 thin omitted)

### Community 0 - "replay"
Cohesion: 0.26
Nodes (13): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.13
Nodes (15): around(), EYES, Gaze, Hand, Head, NECK, Now, EyeBone (+7 more)

### Community 2 - "render.rs"
Cohesion: 0.07
Nodes (41): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, halved() (+33 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

### Community 5 - "borrow.rs"
Cohesion: 0.08
Nodes (28): along(), Drive, Body, Clip, clip_names(), clips(), corners(), Drive (+20 more)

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

### Community 11 - "M4"
Cohesion: 0.18
Nodes (12): ARROW, along(), Cord, DRAWN, laid(), LOOSES, NOCKS, Plan (+4 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "parse_motion"
Cohesion: 0.12
Nodes (35): Tempo, split_combined(), ANSWERS, Around, axis(), beats(), BELT, Bone (+27 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "tests/anim.rs"
Cohesion: 0.07
Nodes (30): animated_gif_decodes_and_moves(), BEAST, borrowed_clips_keep_their_pose_and_their_feet(), camera_view_preview(), Clip, close_to(), decode_gif(), every_move_is_smooth_stays_above_the_floor_and_comes_back() (+22 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.14
Nodes (42): add_gaits(), add_performers(), arm_guards(), BARROW_BEND, beast_legs(), beast_show(), catmull_rom(), climb_curve() (+34 more)

### Community 24 - "Wall"
Cohesion: 0.09
Nodes (22): through(), CHANGE, fetch(), GRAB, IN, OUT, THERE, tilt() (+14 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (32): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - ".measure"
Cohesion: 0.18
Nodes (8): Feet, plant(), Beast, flat(), furthest(), Leg, mean(), Source

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Seg"
Cohesion: 0.13
Nodes (15): Channels, active(), cut_short(), goes_low(), flat(), Seg, shake(), Show (+7 more)

### Community 31 - "Performer"
Cohesion: 0.14
Nodes (9): Arm, Aside, From, Leg, Performer, Pose, corners(), shoulders() (+1 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (53): m_inverse(), m_point(), sub(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend(), a_face_of_parts_blinks_talks_and_frowns(), a_four_legged_one_turns_round_where_it_stands_and_into_a_new_way() (+45 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (32): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+24 more)

### Community 36 - ".keep_clear"
Cohesion: 0.12
Nodes (14): at(), bounds(), Carried, Few, Local, MANY, room(), Solid (+6 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.14
Nodes (33): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), FINGERS, fingers() (+25 more)

### Community 39 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+12 more)

### Community 41 - ".at"
Cohesion: 0.12
Nodes (32): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+24 more)

### Community 42 - "about"
Cohesion: 0.10
Nodes (40): about(), around(), below(), curve(), Local, look(), Made, put() (+32 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Hold"
Cohesion: 0.17
Nodes (5): End, Flight, Hand, Hold, Wrist

### Community 45 - ".clips"
Cohesion: 0.33
Nodes (3): model(), read(), Scene<'a>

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
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - ".add_loose"
Cohesion: 0.22
Nodes (11): DRAWN, DT, most_of(), named_end(), Plan, Rod, Side, Solid (+3 more)

### Community 51 - "close"
Cohesion: 0.16
Nodes (30): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+22 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.27
Nodes (5): Build, Gait, Going, Hold, Pose

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "scale"
Cohesion: 0.12
Nodes (28): frame_turn(), face_rotation(), Dodge, drawer(), handle(), Hinge, OPEN, heading() (+20 more)

### Community 56 - ".add_ride"
Cohesion: 0.21
Nodes (3): heading(), Mounted, Plan

### Community 57 - "stance.rs"
Cohesion: 0.08
Nodes (34): ease(), Grasp, Measured, Aim, arms(), Butt, By, Body (+26 more)

### Community 58 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 59 - "Motion"
Cohesion: 0.23
Nodes (16): find(), answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt() (+8 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".take"
Cohesion: 0.26
Nodes (7): bend(), tips(), is_blade(), head_end(), Size, size(), thing()

### Community 65 - "hold.rs"
Cohesion: 0.11
Nodes (10): Meet, Pour, TIPPED, PUT, Blade, DODGES, TAKE, THROWN (+2 more)

### Community 66 - "FaceNode"
Cohesion: 0.17
Nodes (9): FaceNode, Faces, Morphs, Part, Brow, Eye, Finger, Head (+1 more)

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 69 - "m_dir"
Cohesion: 0.17
Nodes (13): part(), doing(), Plan, Plan, Plan, Plan, Plan, Plan (+5 more)

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "skin.rs"
Cohesion: 0.13
Nodes (10): By, All, Corner, Face, Point, Corner, Layer, Part (+2 more)

### Community 72 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.24
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - ".add_faces"
Cohesion: 0.20
Nodes (6): is_eye(), is_jaw(), Jaw, JawBone, Plan, script_name()

### Community 76 - "animate"
Cohesion: 0.13
Nodes (16): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), armed(), attach_errors_and_validity(), both_face_each_other_whoever_begins(), build_runs_forma_when_available() (+8 more)

### Community 77 - ".add_stance"
Cohesion: 0.19
Nodes (5): Busy, Plan, Moves, Plan, Face

### Community 78 - ".add_barrow"
Cohesion: 0.23
Nodes (6): Hitch, rolls(), Barrow, flat(), Plan, tipped()

### Community 79 - "Scene<'_>"
Cohesion: 0.28
Nodes (5): file_name(), last(), letters(), Paints, Scene<'_>

### Community 80 - ".add_hitches"
Cohesion: 0.33
Nodes (3): box_through(), floor_of(), Plan

### Community 81 - "Q"
Cohesion: 0.14
Nodes (22): blend(), back(), turn_to(), back(), Plan, arm(), mix(), euler() (+14 more)

### Community 85 - "Pace"
Cohesion: 0.38
Nodes (4): Pace, Gallop, Trot, Walk

### Community 86 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 87 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 90 - ".paddle_at"
Cohesion: 0.24
Nodes (8): around(), mix(), aims(), grip_of(), Paddle, Plan, plies(), mul()

### Community 91 - "Sight"
Cohesion: 0.40
Nodes (5): Sight, Around, Node, Point, Way

### Community 92 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 93 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

## Knowledge Gaps
- **128 isolated node(s):** `Around`, `Node`, `Plan`, `Clamp`, `Mirror` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 392 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `Seg` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `borrow.rs`, `M4`, `parse_motion`, `tests/anim.rs`, `src/anim.rs`, `Wall`, `src/face.rs`, `.measure`, `.crouched`, `Performer`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `fbx.rs`, `.at`, `about`, `Hold`, `.clips`, `Ride`, `parse`, `build.rs`, `.add_loose`, `close`, `Curve`, `Going`, `Pivot`, `scale`, `.add_ride`, `stance.rs`, `Motion`, `.take`, `hold.rs`, `FaceNode`, `Glb`, `m_dir`, `skin.rs`, `Node`, `.add_faces`, `.add_stance`, `.add_barrow`, `.add_hitches`, `Q`, `BeastDoing`, `Loose`, `.paddle_at`, `Sight`, `AimTarget`?**
  _High betweenness centrality (0.199) - this node is a cross-community bridge._
- **Are the 244 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 244 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Around`, `Node`, `Plan` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12681159420289856 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `borrow.rs`, `src/anim.rs`, `Wall`, `.measure`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `.clips`, `.add_loose`, `close`, `scale`, `.add_ride`, `stance.rs`, `.bake`, `.take`, `m_dir`, `skin.rs`, `.add_faces`, `.add_stance`, `Scene<'_>`, `.add_hitches`, `Q`?**
  _High betweenness centrality (0.096) - this node is a cross-community bridge._
- **Are the 46 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 46 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06753246753246753 - nodes in this community are weakly interconnected._