# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~246,294 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 153 file(s) not represented in the graph (top: .glb 70, .kimilti 64, .kpr 7)
- WARNING: 153 of 323 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1904 nodes · 7568 edges · 97 communities (85 shown, 12 thin omitted)
- Extraction: 75% EXTRACTED · 25% INFERRED · 0% AMBIGUOUS · INFERRED: 1881 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `11a76a3f`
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
- m_dir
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
- scale
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- Seg
- animate
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- Limbs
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
- .add_stance
- close
- Curve
- Going
- Pivot
- Hang
- .clips
- stance.rs
- loose.rs
- Motion
- Chan
- Part
- swing.rs
- gif.rs
- .add_faces
- hold.rs
- FaceNode
- Doing
- .drawn
- Hold
- Prop
- .mesh
- Action
- Node
- Joint
- .head
- Glb
- .add_holds
- M4
- Plan
- .play_beast
- m_mul
- Way
- Meet
- .value
- paddle.rs
- .add_ride
- strike.rs
- .total
- BeastDoing
- Plan
- AimTarget
- smooth
- .add_hitches
- Follow
- Doing

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 216 edges
3. `m_point()` - 202 edges
4. `Glb` - 158 edges
5. `scale()` - 135 edges
6. `M4` - 132 edges
7. `m_mul()` - 121 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `dot()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs
- `eyes_then_head_turn_to_what_is_watched()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs
- `fingers_close_round_things_and_into_fists()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs
- `what_hangs_swings_and_comes_to_rest()` --calls--> `find()`  [INFERRED]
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

## Communities (97 total, 12 thin omitted)

### Community 0 - "replay"
Cohesion: 0.29
Nodes (12): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+4 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.13
Nodes (15): around(), EYES, Gaze, Head, NECK, EyeBone, Said, Sight (+7 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (42): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+34 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

### Community 5 - "borrow.rs"
Cohesion: 0.15
Nodes (20): Body, Clip, clip_names(), clips(), corners(), far_end(), files(), Keys (+12 more)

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

### Community 11 - "m_dir"
Cohesion: 0.15
Nodes (18): part(), active(), bend(), doing(), heading(), is_blade(), Plan, Plan (+10 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_motion"
Cohesion: 0.10
Nodes (40): Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT, blow() (+32 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "tests/anim.rs"
Cohesion: 0.08
Nodes (28): a_blade_lands_where_it_is_aimed_and_stops_there(), animated_gif_decodes_and_moves(), armed(), beast(), BEAST, beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+20 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.14
Nodes (46): add_gaits(), add_performers(), arm_guards(), BARROW_BEND, beast_legs(), beast_show(), box_through(), catmull_rom() (+38 more)

### Community 24 - "scale"
Cohesion: 0.11
Nodes (28): heads(), frame_turn(), knee(), face_rotation(), handle(), Hinge, heading(), belt() (+20 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.17
Nodes (5): Arm, From, l(), Performer, r()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Seg"
Cohesion: 0.10
Nodes (18): cut_short(), goes_low(), Seg, shake(), Show, Beast, Person, walk_offset() (+10 more)

### Community 31 - "animate"
Cohesion: 0.10
Nodes (35): animate(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar(), a_thing_from_the_belt_needs_a_free_hand(), attach_errors_and_validity(), blows_land_on_the_other_figure(), build_runs_forma_when_available(), climbs_a_pole_and_slides_down() (+27 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (48): m_inverse(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend() (+40 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (31): Aside, ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER (+23 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (30): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+22 more)

### Community 39 - "Limbs"
Cohesion: 0.13
Nodes (7): around(), Beast, Drive, flat(), furthest(), Leg, Limbs

### Community 40 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 41 - ".at"
Cohesion: 0.14
Nodes (23): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), bones(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand(), every_move_is_smooth_stays_above_the_floor_and_comes_back(), it_dives_in_swims_treads_water_and_climbs_out(), it_gets_into_a_boat_paddles_falls_overboard_and_gets_out() (+15 more)

### Community 42 - "about"
Cohesion: 0.10
Nodes (40): below(), curve(), Local, look(), Made, put(), spot(), yaw() (+32 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "bow.rs"
Cohesion: 0.20
Nodes (9): ARROW, through(), along(), DRAWN, LOOSES, NOCKS, REACHES, tips() (+1 more)

### Community 45 - "Wall"
Cohesion: 0.17
Nodes (9): along(), EDGE, FOREVER, HIGH, Key, LOW, Pole, Wall (+1 more)

### Community 46 - "Ride"
Cohesion: 0.09
Nodes (20): boat(), loose_in(), named(), at(), Keys, part(), Phase, Down (+12 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - ".add_stance"
Cohesion: 0.26
Nodes (3): Busy, Moves, Plan

### Community 51 - "close"
Cohesion: 0.15
Nodes (31): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+23 more)

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (12): FINE, Gait, Hold, Leg, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 53 - "Going"
Cohesion: 0.23
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Hang"
Cohesion: 0.40
Nodes (5): Hang, Along, Drop, Jump, Stay

### Community 56 - ".clips"
Cohesion: 0.33
Nodes (3): model(), read(), Scene<'a>

### Community 57 - "stance.rs"
Cohesion: 0.09
Nodes (34): Aim, aim(), arm(), arms(), Butt, By, Body, Gun (+26 more)

### Community 58 - "loose.rs"
Cohesion: 0.27
Nodes (8): DRAWN, DT, most_of(), named_end(), Side, SUB, usual(), what_swings_is_told_by_whole_words()

### Community 59 - "Motion"
Cohesion: 0.22
Nodes (14): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+6 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "swing.rs"
Cohesion: 0.50
Nodes (3): Dodge, drawer(), OPEN

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.16
Nodes (10): Hand, Now, Span, a_mouth_says_turkish_as_it_is_written(), babble(), blinks(), hands_in(), Mouth (+2 more)

### Community 65 - "hold.rs"
Cohesion: 0.15
Nodes (10): End, Flight, KICKED, TIPPED, PUT, STOPPED, TAKE, THROWN (+2 more)

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".drawn"
Cohesion: 0.27
Nodes (3): Carried, Plan, State

### Community 69 - "Hold"
Cohesion: 0.26
Nodes (3): Hand, Hold, Wrist

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - ".mesh"
Cohesion: 0.10
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.16
Nodes (11): Beast, leg_of(), Pose, Joint, Arm, Forearm, Head, Neck (+3 more)

### Community 75 - ".head"
Cohesion: 0.15
Nodes (14): is_eye(), is_jaw(), Part, Brow, Eye, Finger, Head, Jaw (+6 more)

### Community 76 - "Glb"
Cohesion: 0.20
Nodes (4): local_matrix(), Plan, Rod, Glb

### Community 77 - ".add_holds"
Cohesion: 0.15
Nodes (3): Plan, Plan, uneven()

### Community 78 - "M4"
Cohesion: 0.15
Nodes (15): worlds(), around(), laid(), mix(), turn_to(), corners(), Thing, Node (+7 more)

### Community 79 - "Plan"
Cohesion: 0.31
Nodes (3): Moves, Plan, Played

### Community 80 - ".play_beast"
Cohesion: 0.36
Nodes (3): mean(), Source, shoulders()

### Community 81 - "m_mul"
Cohesion: 0.15
Nodes (19): Leg, Pose, about(), reach(), along(), back(), Drive, pair_up() (+11 more)

### Community 82 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 85 - "paddle.rs"
Cohesion: 0.40
Nodes (4): aims(), grip_of(), head_end(), plies()

### Community 86 - ".add_ride"
Cohesion: 0.13
Nodes (6): Plan, Shot, Mounted, Plan, Plan, Motion

### Community 89 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 90 - "Plan"
Cohesion: 0.09
Nodes (19): Foot, Hitch, Barrow, flat(), tipped(), Cord, Paddle, Pour (+11 more)

### Community 91 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 92 - "smooth"
Cohesion: 0.24
Nodes (3): Plan, smooth(), Swing

### Community 93 - ".add_hitches"
Cohesion: 0.50
Nodes (3): flat(), Plan, rolls()

### Community 94 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 96 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

## Knowledge Gaps
- **129 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Take` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 394 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `Plan` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `borrow.rs`, `m_dir`, `src/beast.rs`, `parse_motion`, `tests/anim.rs`, `src/anim.rs`, `scale`, `src/face.rs`, `Performer`, `.crouched`, `Seg`, `animate`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `Limbs`, `fbx.rs`, `.at`, `about`, `bow.rs`, `parse`, `build.rs`, `close`, `Curve`, `Going`, `Pivot`, `.clips`, `stance.rs`, `loose.rs`, `swing.rs`, `hold.rs`, `FaceNode`, `Hold`, `.mesh`, `Node`, `Joint`, `.head`, `Glb`, `M4`, `.play_beast`, `m_mul`, `Way`, `Meet`, `paddle.rs`, `.add_ride`, `strike.rs`, `BeastDoing`, `AimTarget`, `.add_hitches`?**
  _High betweenness centrality (0.196) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13450292397660818 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `borrow.rs`, `m_dir`, `src/anim.rs`, `scale`, `.keep_clear`, `rig.rs`, `Limbs`, `fbx.rs`, `about`, `.add_stance`, `close`, `.clips`, `stance.rs`, `.add_faces`, `.mesh`, `.head`, `.add_holds`, `M4`, `paddle.rs`, `.add_ride`, `Plan`, `.add_hitches`?**
  _High betweenness centrality (0.109) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05547785547785548 - nodes in this community are weakly interconnected._