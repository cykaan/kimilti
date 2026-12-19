# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~244,613 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 151 file(s) not represented in the graph (top: .glb 69, .kimilti 63, .kpr 7)
- WARNING: 151 of 320 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1899 nodes · 7533 edges · 83 communities (72 shown, 11 thin omitted)
- Extraction: 75% EXTRACTED · 25% INFERRED · 0% AMBIGUOUS · INFERRED: 1863 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5bfdfdfa`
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
- Glb
- gear.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- Seg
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
- bow.rs
- .clips
- Ride
- From
- parse
- build.rs
- Tempo
- close
- Curve
- Going
- Pivot
- By
- .add_ride
- stance.rs
- Ease
- Motion
- Chan
- Part
- Doing
- gif.rs
- Aside
- hold.rs
- FaceNode
- Doing
- m_mul
- Prop
- .mesh
- Action
- Node
- Joint
- .add_faces
- .add_stance
- .add_barrow
- Q
- .value
- BeastDoing
- Way
- .total
- .paddle_at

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (83 total, 11 thin omitted)

### Community 0 - "replay"
Cohesion: 0.29
Nodes (12): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+4 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.10
Nodes (21): around(), EYES, Gaze, Hand, Head, is_eye(), is_jaw(), NECK (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

### Community 5 - "borrow.rs"
Cohesion: 0.08
Nodes (26): Body, Clip, clip_names(), clips(), corners(), far_end(), files(), Keys (+18 more)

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
Cohesion: 0.19
Nodes (5): Plan, Shot, Skin, M4, M_ID

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_motion"
Cohesion: 0.14
Nodes (28): ANSWERS, Around, axis(), BELT, blow(), Bone, Change, Dangle (+20 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "tests/anim.rs"
Cohesion: 0.06
Nodes (39): a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins(), climb_errors_and_warnings(), Clip (+31 more)

### Community 23 - "Glb"
Cohesion: 0.06
Nodes (75): part(), add_gaits(), add_performers(), AimTarget, Node, Point, arm_guards(), BARROW_BEND (+67 more)

### Community 24 - "gear.rs"
Cohesion: 0.20
Nodes (12): belt(), CHANGE, fetch(), GRAB, IN, OUT, places(), State (+4 more)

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
Nodes (4): From, l(), Performer, r()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Seg"
Cohesion: 0.17
Nodes (12): Aim, Feet, Stay, furthest(), cut_short(), flat(), Hitch, Dodge (+4 more)

### Community 31 - "scale"
Cohesion: 0.14
Nodes (25): Arm, Leg, Pose, heads(), plant(), flat(), mean(), Source (+17 more)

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
Cohesion: 0.07
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.06
Nodes (49): Beast, Drive, Leg, DRAWN, DT, Loose, most_of(), named_end() (+41 more)

### Community 39 - "act_option"
Cohesion: 0.40
Nodes (4): act_option(), pair(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, file_name(), is(), Moves (+12 more)

### Community 41 - ".at"
Cohesion: 0.12
Nodes (33): plan(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones() (+25 more)

### Community 42 - "about"
Cohesion: 0.11
Nodes (37): about(), around(), below(), curve(), Local, look(), Made, put() (+29 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 45 - ".clips"
Cohesion: 0.33
Nodes (3): model(), read(), Scene<'a>

### Community 46 - "Ride"
Cohesion: 0.05
Nodes (37): through(), boat(), loose_in(), named(), Spin, up_from_the_ground(), at(), Keys (+29 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (16): Face, FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch (+8 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "Tempo"
Cohesion: 0.48
Nodes (7): Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option(), files()

### Community 51 - "close"
Cohesion: 0.11
Nodes (42): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), blows_land_on_the_other_figure() (+34 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (6): Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "By"
Cohesion: 0.40
Nodes (5): By, All, Corner, Face, Point

### Community 57 - "stance.rs"
Cohesion: 0.07
Nodes (45): blend(), ease(), Grasp, turn_to(), Show, Beast, Person, Aim (+37 more)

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

### Community 62 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 65 - "hold.rs"
Cohesion: 0.07
Nodes (19): End, Flight, Hand, Hold, Meet, Pour, TIPPED, PUT (+11 more)

### Community 66 - "FaceNode"
Cohesion: 0.14
Nodes (11): FaceNode, Faces, Morphs, Part, Brow, Eye, Finger, Head (+3 more)

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 69 - "m_mul"
Cohesion: 0.25
Nodes (3): active(), Plan, m_mul()

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - ".mesh"
Cohesion: 0.15
Nodes (8): Corner, last(), Layer, letters(), Paints, Part, Scene<'_>, Shape

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.22
Nodes (5): by_id(), Node, NONE, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.16
Nodes (12): Beast, Build, leg_of(), Pose, Joint, Arm, Forearm, Head (+4 more)

### Community 75 - ".add_faces"
Cohesion: 0.20
Nodes (8): Plan, script_name(), a_mouth_says_turkish_as_it_is_written(), babble(), blinks(), felt_in(), Mouth, speech()

### Community 77 - ".add_stance"
Cohesion: 0.19
Nodes (5): Busy, Plan, Moves, Plan, points()

### Community 78 - ".add_barrow"
Cohesion: 0.30
Nodes (5): rolls(), Barrow, flat(), Plan, tipped()

### Community 81 - "Q"
Cohesion: 0.11
Nodes (20): along(), back(), Drive, pair_up(), turn(), face_rotation(), laid(), back() (+12 more)

### Community 86 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 87 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 90 - ".paddle_at"
Cohesion: 0.19
Nodes (9): around(), mix(), aims(), grip_of(), head_end(), Paddle, Plan, plies() (+1 more)

## Knowledge Gaps
- **128 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Take` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 391 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `Seg` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `borrow.rs`, `M4`, `src/beast.rs`, `parse_motion`, `tests/anim.rs`, `Glb`, `gear.rs`, `src/face.rs`, `Performer`, `.crouched`, `scale`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `fbx.rs`, `.at`, `about`, `bow.rs`, `.clips`, `Ride`, `parse`, `build.rs`, `close`, `Curve`, `Going`, `Pivot`, `.add_ride`, `stance.rs`, `Aside`, `hold.rs`, `FaceNode`, `m_mul`, `.mesh`, `Node`, `Joint`, `.add_stance`, `.add_barrow`, `Q`, `BeastDoing`, `Way`, `.paddle_at`?**
  _High betweenness centrality (0.224) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09879032258064516 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `anim/face.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `borrow.rs`, `gear.rs`, `scale`, `.keep_clear`, `rig.rs`, `fbx.rs`, `.at`, `about`, `.clips`, `stance.rs`, `FaceNode`, `.mesh`, `.add_faces`, `.add_stance`, `.add_barrow`, `Q`, `.paddle_at`?**
  _High betweenness centrality (0.094) - this node is a cross-community bridge._
- **Are the 46 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 46 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.058823529411764705 - nodes in this community are weakly interconnected._