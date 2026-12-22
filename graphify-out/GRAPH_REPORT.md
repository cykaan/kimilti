# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 70 files · ~247,902 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 153 file(s) not represented in the graph (top: .glb 70, .kimilti 64, .kpr 7)
- WARNING: 153 of 324 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1925 nodes · 7590 edges · 85 communities (72 shown, 13 thin omitted)
- Extraction: 75% EXTRACTED · 25% INFERRED · 0% AMBIGUOUS · INFERRED: 1871 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `6fa60744`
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
- lang.rs
- src/beast.rs
- parse_with
- main.rs
- add
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- animate
- Glb
- .turn
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- part
- .of
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- Limbs
- fbx.rs
- act_option
- Plan
- Doing
- bow.rs
- Wall
- Ride
- From
- parse
- build.rs
- hint
- close
- Curve
- Going
- Pivot
- stance.rs
- Motion
- Chan
- Part
- gif.rs
- .add_faces
- hold.rs
- FaceNode
- Doing
- V3
- Hold
- Prop
- .mesh
- Action
- Node
- Joint
- Part
- smooth
- .arrow_at
- M4
- Seg
- Meet
- .value
- paddle.rs
- strike.rs
- BeastDoing
- Doing
- .now

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 216 edges
3. `m_point()` - 202 edges
4. `Glb` - 159 edges
5. `scale()` - 135 edges
6. `M4` - 132 edges
7. `m_mul()` - 121 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `dot()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `run()` --calls--> `animate()`  [INFERRED]
  tests/broken.rs → src/lib.rs
- `opens_and_closes_doors_lids_and_levers()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `packed_models_move_like_plain_ones()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs
- `beast_show()` --calls--> `middle()`  [INFERRED]
  src/anim.rs → tests/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (85 total, 13 thin omitted)

### Community 0 - "replay"
Cohesion: 0.29
Nodes (12): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+4 more)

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

### Community 5 - "borrow.rs"
Cohesion: 0.11
Nodes (27): along(), back(), Body, Clip, clip_names(), clips(), corners(), Drive (+19 more)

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

### Community 11 - "lang.rs"
Cohesion: 0.09
Nodes (20): ANSWERS, Around, BELT, blow(), Bone, Dangle, DRAGS, Heading (+12 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (23): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+15 more)

### Community 13 - "parse_with"
Cohesion: 0.22
Nodes (21): Tempo, axis(), beats(), Change, fold(), is_vec(), need_tempo(), num() (+13 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 15 - "add"
Cohesion: 0.30
Nodes (4): Arm, Leg, Pose, add()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "animate"
Cohesion: 0.11
Nodes (23): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_gun_does_not_go_through_walls(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), borrowed_clips_keep_their_pose_and_their_feet() (+15 more)

### Community 23 - "Glb"
Cohesion: 0.05
Nodes (83): active(), add_gaits(), add_performers(), arm_guards(), BARROW_BEND, beast_legs(), beast_show(), box_through() (+75 more)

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
Cohesion: 0.18
Nodes (5): From, l(), Performer, r(), mean()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 31 - ".of"
Cohesion: 0.12
Nodes (31): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+23 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (54): shoulders(), m_inverse(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher() (+46 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.07
Nodes (21): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+13 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.09
Nodes (43): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, what_swings_is_told_by_whole_words() (+35 more)

### Community 39 - "Limbs"
Cohesion: 0.14
Nodes (7): Beast, Drive, flat(), furthest(), Leg, Source, Link

### Community 40 - "fbx.rs"
Cohesion: 0.12
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+10 more)

### Community 41 - "act_option"
Cohesion: 0.40
Nodes (4): act_option(), pair(), usual_answer(), wound()

### Community 42 - "Plan"
Cohesion: 0.11
Nodes (36): around(), below(), curve(), Local, look(), Made, put(), spot() (+28 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 45 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (22): boat(), loose_in(), named(), Spin, up_from_the_ground(), at(), Keys, part() (+14 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "hint"
Cohesion: 0.60
Nodes (3): hint(), slips(), the_nearest_word_is_named_and_a_far_one_is_not()

### Community 51 - "close"
Cohesion: 0.07
Nodes (60): plan(), a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), BEAST, blows_land_on_the_other_figure(), bottom_pivot_keeps_the_base_on_the_floor() (+52 more)

### Community 52 - "Curve"
Cohesion: 0.20
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 57 - "stance.rs"
Cohesion: 0.07
Nodes (40): Grasp, knee(), Measured, Aim, aim(), arm(), arms(), Busy (+32 more)

### Community 59 - "Motion"
Cohesion: 0.25
Nodes (11): answer_blows(), bring_partners(), called(), drag_along(), Figure, is_four(), join_figures(), mind_the_saddle() (+3 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): find(), Chan, Blink, Jaw, Mood, Open, Press, Purse (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.26
Nodes (4): Plan, Span, blinks(), felt_in()

### Community 65 - "hold.rs"
Cohesion: 0.18
Nodes (9): End, Flight, KICKED, PUT, STOPPED, TAKE, THROWN, Bearer (+1 more)

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "V3"
Cohesion: 0.07
Nodes (35): through(), Stay, frame_turn(), Foot, flat(), Hitch, along(), Dodge (+27 more)

### Community 69 - "Hold"
Cohesion: 0.26
Nodes (3): Hand, Hold, Wrist

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - ".mesh"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.19
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.16
Nodes (11): Beast, leg_of(), Pose, Joint, Arm, Forearm, Head, Neck (+3 more)

### Community 75 - "Part"
Cohesion: 0.18
Nodes (11): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+3 more)

### Community 77 - "smooth"
Cohesion: 0.24
Nodes (4): Pour, TIPPED, smooth(), Swing

### Community 78 - ".arrow_at"
Cohesion: 0.14
Nodes (4): Plan, Plan, Shot, uneven()

### Community 81 - "M4"
Cohesion: 0.08
Nodes (42): about(), blend(), Plan, reach(), face_rotation(), Plan, around(), Barrow (+34 more)

### Community 82 - "Seg"
Cohesion: 0.10
Nodes (19): Aim, AimTarget, Node, Point, cut_short(), goes_low(), Seg, shake() (+11 more)

### Community 85 - "paddle.rs"
Cohesion: 0.40
Nodes (4): aims(), grip_of(), Paddle, plies()

### Community 89 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 96 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 97 - ".now"
Cohesion: 0.32
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

## Knowledge Gaps
- **129 isolated node(s):** `kimilti`, `Beast`, `Node`, `Linear`, `Smooth` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 396 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `borrow.rs`, `lang.rs`, `src/beast.rs`, `parse_with`, `add`, `animate`, `Glb`, `src/face.rs`, `Performer`, `.crouched`, `part`, `.of`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `Limbs`, `fbx.rs`, `Plan`, `bow.rs`, `Ride`, `parse`, `build.rs`, `close`, `Curve`, `Going`, `Pivot`, `stance.rs`, `hold.rs`, `FaceNode`, `Hold`, `.mesh`, `Node`, `Joint`, `smooth`, `.arrow_at`, `M4`, `Seg`, `Meet`, `paddle.rs`, `strike.rs`, `BeastDoing`?**
  _High betweenness centrality (0.240) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `kimilti`, `Beast`, `Node` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `.add_faces`, `render.rs`, `unpack.rs`, `.keep_clear`, `borrow.rs`, `V3`, `Limbs`, `fbx.rs`, `Node`, `Plan`, `Part`, `.mesh`, `src/beat.rs`, `.arrow_at`, `rig.rs`, `M4`, `close`, `stance.rs`?**
  _High betweenness centrality (0.105) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05555555555555555 - nodes in this community are weakly interconnected._