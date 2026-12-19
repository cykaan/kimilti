# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~244,712 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 151 file(s) not represented in the graph (top: .glb 69, .kimilti 63, .kpr 7)
- WARNING: 151 of 320 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1900 nodes · 7506 edges · 90 communities (75 shown, 15 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1836 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7d9bfa06`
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
- Glb
- gear.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- V3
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
- Tempo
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
- Hold
- Prop
- .mesh
- Action
- Node
- Joint
- .add_faces
- Phase
- .strike
- M4
- Way
- through
- Q
- .turn
- Meet
- .value
- paddle.rs
- BeastDoing
- strike.rs
- Plan

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 213 edges
3. `m_point()` - 200 edges
4. `Glb` - 158 edges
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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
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

## Communities (90 total, 15 thin omitted)

### Community 0 - "replay"
Cohesion: 0.13
Nodes (22): a_person_slides_under_a_bar(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), blows_land_on_the_other_figure(), body_bones(), Bone, clips_go_every_way_facing_ahead(), clips_go_round_without_sliding() (+14 more)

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
Cohesion: 0.07
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

### Community 5 - "borrow.rs"
Cohesion: 0.06
Nodes (29): Beast, Drive, flat(), furthest(), Leg, Source, Body, Clip (+21 more)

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
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_motion"
Cohesion: 0.14
Nodes (27): ANSWERS, Around, axis(), BELT, Bone, Change, Dangle, DRAGS (+19 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "tests/anim.rs"
Cohesion: 0.07
Nodes (35): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST (+27 more)

### Community 23 - "Glb"
Cohesion: 0.05
Nodes (79): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), BARROW_BEND (+71 more)

### Community 24 - "gear.rs"
Cohesion: 0.21
Nodes (11): belt(), CHANGE, fetch(), GRAB, IN, OUT, places(), surface() (+3 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.17
Nodes (6): Arm, Aside, From, part(), Performer, Pose

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "V3"
Cohesion: 0.09
Nodes (19): Stay, mean(), face_rotation(), goes_low(), Solid, Seg, shake(), Show (+11 more)

### Community 31 - "dot"
Cohesion: 0.25
Nodes (11): Leg, heads(), corners(), struck_with(), Thing, cut(), bone_weights(), add() (+3 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (45): m_inverse(), m_point(), sub(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend(), a_face_of_parts_blinks_talks_and_frowns() (+37 more)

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
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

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
Cohesion: 0.09
Nodes (43): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+35 more)

### Community 42 - "about"
Cohesion: 0.12
Nodes (36): around(), below(), curve(), Local, look(), Made, put(), spot() (+28 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 46 - "Ride"
Cohesion: 0.23
Nodes (3): part(), Ride, .FLOOR

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "Tempo"
Cohesion: 0.48
Nodes (7): Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option(), files()

### Community 51 - "close"
Cohesion: 0.15
Nodes (31): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+23 more)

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
Cohesion: 0.17
Nodes (12): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+4 more)

### Community 56 - "hold/ride.rs"
Cohesion: 0.20
Nodes (8): boat(), loose_in(), named(), up_from_the_ground(), Seat, Bike, Car, Saddle

### Community 57 - "stance.rs"
Cohesion: 0.10
Nodes (34): Grasp, knee(), Measured, heading(), Aim, aim(), arm(), arms() (+26 more)

### Community 58 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 59 - "Motion"
Cohesion: 0.25
Nodes (12): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, is_four(), join_figures() (+4 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "smooth"
Cohesion: 0.23
Nodes (5): smooth(), Dodge, Hinge, OPEN, Swing

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".now"
Cohesion: 0.32
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 65 - "hold.rs"
Cohesion: 0.16
Nodes (9): End, Flight, TIPPED, PUT, TAKE, THROWN, Bearer, Together (+1 more)

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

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

### Community 76 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Down, Fall, Leap, On, Slump, Up

### Community 77 - ".strike"
Cohesion: 0.14
Nodes (9): Busy, Butt, Carried, Dies, Low, Moves, out_of_sight(), Plan (+1 more)

### Community 78 - "M4"
Cohesion: 0.09
Nodes (27): about(), active(), blend(), reach(), worlds(), cut_short(), Hitch, Plan (+19 more)

### Community 79 - "Way"
Cohesion: 0.33
Nodes (5): Way, Bend, Jump, Line, Stay

### Community 80 - "through"
Cohesion: 0.60
Nodes (4): through(), at(), Keys, Wheel

### Community 81 - "Q"
Cohesion: 0.15
Nodes (20): along(), back(), Drive, frame_turn(), pair_up(), turn(), flat(), back() (+12 more)

### Community 85 - "paddle.rs"
Cohesion: 0.67
Nodes (3): aims(), grip_of(), plies()

### Community 86 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 90 - "Plan"
Cohesion: 0.12
Nodes (9): Plan, Foot, Cord, Paddle, Plan, Pour, Spin, Plan (+1 more)

## Knowledge Gaps
- **128 isolated node(s):** `Take`, `Put`, `Throw`, `Open`, `Close` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 392 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `borrow.rs`, `src/beast.rs`, `parse_motion`, `tests/anim.rs`, `Glb`, `gear.rs`, `src/face.rs`, `Performer`, `.crouched`, `dot`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `.at`, `about`, `bow.rs`, `parse`, `build.rs`, `close`, `Curve`, `Going`, `Pivot`, `stance.rs`, `smooth`, `hold.rs`, `FaceNode`, `Hold`, `.mesh`, `Node`, `.strike`, `M4`, `Q`, `Meet`, `BeastDoing`, `strike.rs`, `Plan`?**
  _High betweenness centrality (0.198) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Take`, `Put`, `Throw` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `replay` be split into smaller, more focused modules?**
  _Cohesion score 0.1341991341991342 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `borrow.rs`, `tests/anim.rs`, `gear.rs`, `V3`, `dot`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `close`, `stance.rs`, `.mesh`, `Node`, `.add_faces`, `.strike`, `M4`, `Q`?**
  _High betweenness centrality (0.124) - this node is a cross-community bridge._
- **Are the 46 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 46 INFERRED edges - model-reasoned connections that need verification._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._