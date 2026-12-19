# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~240,174 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 145 file(s) not represented in the graph (top: .glb 66, .kimilti 60, .kpr 7)
- WARNING: 145 of 311 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1885 nodes · 7392 edges · 96 communities (81 shown, 15 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1768 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a3b79938`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- .play_beast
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
- src/anim.rs
- .add_faces
- make_songs.py
- src/face.rs
- check_secrets.py
- Q
- .crouched
- .moved_at
- scale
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
- smooth
- .strike
- Curve
- Going
- Pivot
- Glb
- .add_ride
- stance.rs
- Ease
- lang.rs
- Chan
- Part
- m_decompose
- gif.rs
- m_dir
- hold.rs
- FaceNode
- Doing
- .channels
- Pace
- Prop
- skin.rs
- Action
- Node
- Joint
- .head
- tests/anim.rs
- gear.rs
- .clips
- hold/ride.rs
- Plan
- M4
- V3
- BeastDoing
- .value
- .take
- Way
- Tempo
- .total
- Meet
- .paddle_at
- through
- Carried
- Mouth
- strike.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 205 edges
3. `m_point()` - 192 edges
4. `Glb` - 155 edges
5. `scale()` - 132 edges
6. `M4` - 131 edges
7. `m_mul()` - 115 edges
8. `m_inverse()` - 114 edges
9. `norm()` - 109 edges
10. `dot()` - 108 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (96 total, 15 thin omitted)

### Community 0 - "replay"
Cohesion: 0.26
Nodes (13): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.13
Nodes (16): around(), EYES, Gaze, Head, NECK, EyeBone, Said, Sight (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, Prim, SkinData (+35 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - ".play_beast"
Cohesion: 0.15
Nodes (7): Beast, Drive, flat(), furthest(), Leg, mean(), Source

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
Cohesion: 0.15
Nodes (10): part(), rolls(), Barrow, flat(), Plan, tipped(), Plan, Plan (+2 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.15
Nodes (17): split_combined(), Around, Change, Dangle, fold(), Heading, parse(), parse_around() (+9 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.11
Nodes (39): plan(), a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), clips_become_separate_animations() (+31 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.14
Nodes (42): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), beast_legs() (+34 more)

### Community 24 - ".add_faces"
Cohesion: 0.23
Nodes (4): Hand, Span, Plan, blinks()

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Q"
Cohesion: 0.25
Nodes (12): back(), back(), Rod, Solid, M_ID, Q, q_angle(), q_lerp() (+4 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - ".moved_at"
Cohesion: 0.15
Nodes (9): active(), goes_low(), Seg, shake(), Show, Beast, Person, walk_offset() (+1 more)

### Community 31 - "scale"
Cohesion: 0.22
Nodes (6): Arm, Aside, Leg, Performer, Pose, q_axis_angle()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (52): animate(), m_point(), sub(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_face_of_parts_blinks_talks_and_frowns(), a_four_legged_one_turns_round_where_it_stands_and_into_a_new_way(), a_gun_does_not_go_through_walls() (+44 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.08
Nodes (31): axis(), Bend, face_side(), is_vec(), Kind, Act, Beast, Bend (+23 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (45): DRAWN, DT, Loose, most_of(), named_end(), Plan, Side, SUB (+37 more)

### Community 39 - "act_option"
Cohesion: 0.40
Nodes (4): act_option(), pair(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.11
Nodes (21): BINARY, BROKEN, Bytes, Curve, DEPTH, euler(), is(), Moves (+13 more)

### Community 41 - ".at"
Cohesion: 0.17
Nodes (25): a_stick_swings_with_the_hand_and_a_ball_flies(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), borrowed_clips_keep_their_pose_and_their_feet(), climbs_a_pole_and_slides_down(), every_beast_move_is_smooth_stays_above_the_floor_and_comes_back(), every_move_is_smooth_stays_above_the_floor_and_comes_back() (+17 more)

### Community 42 - "about"
Cohesion: 0.09
Nodes (41): about(), around(), below(), curve(), Local, look(), Made, put() (+33 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Hold"
Cohesion: 0.19
Nodes (3): Hand, Hold, Wrist

### Community 45 - "borrow.rs"
Cohesion: 0.13
Nodes (24): along(), Body, Clip, clip_names(), clips(), corners(), Drive, far_end() (+16 more)

### Community 46 - "Ride"
Cohesion: 0.06
Nodes (32): through(), at(), Keys, part(), Phase, Down, Fall, Leap (+24 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.20
Nodes (14): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+6 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "smooth"
Cohesion: 0.29
Nodes (3): drawer(), OPEN, Swing

### Community 51 - ".strike"
Cohesion: 0.15
Nodes (10): ease(), Busy, Butt, Carried, Dies, Fall, Low, Moves (+2 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.27
Nodes (5): Build, Gait, Going, Hold, Pose

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 56 - ".add_ride"
Cohesion: 0.22
Nodes (3): heading(), Mounted, Plan

### Community 57 - "stance.rs"
Cohesion: 0.13
Nodes (24): Grasp, measure(), Measured, Aim, arm(), arms(), By, Body (+16 more)

### Community 58 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 59 - "lang.rs"
Cohesion: 0.16
Nodes (20): answer_blows(), ANSWERS, BELT, blow(), Bone, bring_partners(), called(), drag_along() (+12 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): find(), Chan, Blink, Jaw, Mood, Open, Press, Purse (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "m_decompose"
Cohesion: 0.19
Nodes (6): cut_short(), Hitch, Plan, local_matrix(), uneven(), m_decompose()

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - "m_dir"
Cohesion: 0.13
Nodes (20): bend(), tips(), doing(), is_blade(), Plan, head_end(), size(), Plan (+12 more)

### Community 65 - "hold.rs"
Cohesion: 0.19
Nodes (9): End, Flight, Pour, TIPPED, PUT, TAKE, THROWN, Bearer (+1 more)

### Community 66 - "FaceNode"
Cohesion: 0.20
Nodes (5): FaceNode, Faces, Morphs, Now, shut()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".channels"
Cohesion: 0.20
Nodes (3): From, l(), r()

### Community 69 - "Pace"
Cohesion: 0.38
Nodes (4): Pace, Gallop, Trot, Walk

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "skin.rs"
Cohesion: 0.10
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - ".head"
Cohesion: 0.15
Nodes (13): is_eye(), is_jaw(), Part, Brow, Eye, Finger, Head, Jaw (+5 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.06
Nodes (43): a_blade_lands_where_it_is_aimed_and_stops_there(), a_thing_from_the_belt_needs_a_free_hand(), aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), armed(), BEAST, beast_words_and_errors(), bones() (+35 more)

### Community 77 - "gear.rs"
Cohesion: 0.19
Nodes (12): belt(), CHANGE, fetch(), GRAB, IN, OUT, places(), State (+4 more)

### Community 78 - ".clips"
Cohesion: 0.32
Nodes (3): model(), read(), Scene<'a>

### Community 79 - "hold/ride.rs"
Cohesion: 0.28
Nodes (5): boat(), loose_in(), named(), Spin, up_from_the_ground()

### Community 80 - "Plan"
Cohesion: 0.31
Nodes (3): Moves, Plan, Played

### Community 81 - "M4"
Cohesion: 0.16
Nodes (13): blend(), around(), laid(), Plan, Shot, mix(), Plan, Plan (+5 more)

### Community 82 - "V3"
Cohesion: 0.12
Nodes (35): Stay, frame_turn(), knee(), face_rotation(), flat(), Dodge, Hinge, turn_to() (+27 more)

### Community 83 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 86 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 87 - "Tempo"
Cohesion: 0.57
Nodes (7): Tempo, beats(), need_tempo(), num(), time_at(), time_len(), walk_option()

### Community 90 - ".paddle_at"
Cohesion: 0.40
Nodes (4): aims(), grip_of(), Paddle, plies()

### Community 91 - "through"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 93 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

## Knowledge Gaps
- **128 isolated node(s):** `Beast`, `Node`, `Linear`, `Smooth`, `In` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 387 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `.play_beast`, `m_mul`, `parse_with`, `cubes`, `src/anim.rs`, `src/face.rs`, `Q`, `.crouched`, `.moved_at`, `scale`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `fbx.rs`, `.at`, `about`, `Hold`, `borrow.rs`, `parse`, `build.rs`, `.strike`, `Curve`, `Going`, `Pivot`, `Glb`, `.add_ride`, `stance.rs`, `lang.rs`, `m_decompose`, `m_dir`, `hold.rs`, `FaceNode`, `skin.rs`, `Node`, `.head`, `tests/anim.rs`, `gear.rs`, `.clips`, `hold/ride.rs`, `M4`, `BeastDoing`, `.take`, `Way`, `Meet`, `.paddle_at`, `through`, `strike.rs`?**
  _High betweenness centrality (0.217) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Linear` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13450292397660818 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `.play_beast`, `m_mul`, `cubes`, `src/anim.rs`, `.add_faces`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `borrow.rs`, `.strike`, `.add_ride`, `stance.rs`, `m_decompose`, `m_dir`, `skin.rs`, `.head`, `gear.rs`, `.clips`, `V3`, `.take`?**
  _High betweenness centrality (0.089) - this node is a cross-community bridge._
- **Are the 45 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 45 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05456095481670929 - nodes in this community are weakly interconnected._