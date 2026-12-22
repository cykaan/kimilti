# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 77 files · ~261,359 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 180 file(s) not represented in the graph (top: .kimilti 88, .glb 71, .kpr 8)
- WARNING: 180 of 360 files seen (50%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 2069 nodes · 7830 edges · 91 communities (82 shown, 9 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1867 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `307709ac`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- steps
- render.rs
- close
- src/beat.rs
- stance.rs
- README.md
- with
- with
- unpack.rs
- bug.yml
- fbx.rs
- src/beast.rs
- lang.rs
- hold/ride.rs
- smooth
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- m_dir
- src/anim.rs
- Prop
- make_songs.py
- src/face.rs
- check_secrets.py
- Plan
- .crouched
- Scene<'_>
- .at
- on
- sub
- Tempo
- act.rs
- .keep_clear
- Kind
- borrow.rs
- with
- rig.rs
- .channels
- around.rs
- Doing
- rest_world
- Gait
- Ride
- From
- parse
- build.rs
- bow.rs
- Glb
- Curve
- Going
- Ease
- tests/anim.rs
- .pose
- Show
- Sight
- ease
- Chan
- Part
- Mouth
- Phase
- .add_faces
- hold.rs
- site.py
- Doing
- .add_ride
- Pivot
- .mesh
- Node
- Joint
- Part
- lang.rs
- Action
- .add_shot
- .value
- origin.rs
- .add_holds
- Wall
- paddle.rs
- .strike
- anim/face.rs
- Pace
- settle.rs
- V3
- Contributing to kımıltı
- .total
- BeastDoing
- near.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 293 edges
2. `sub()` - 217 edges
3. `m_point()` - 203 edges
4. `Glb` - 170 edges
5. `scale()` - 136 edges
6. `M4` - 135 edges
7. `m_mul()` - 123 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `animate()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `a_move_over_standing_about_is_no_mistake()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (91 total, 9 thin omitted)

### Community 0 - "replay"
Cohesion: 0.23
Nodes (14): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+6 more)

### Community 1 - "steps"
Cohesion: 0.05
Nodes (40): outputs, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+32 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "close"
Cohesion: 0.09
Nodes (52): plan(), animate(), a_face_of_shapes_blinks_and_talks(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default() (+44 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.06
Nodes (59): files(), Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend() (+51 more)

### Community 5 - "stance.rs"
Cohesion: 0.10
Nodes (15): measure(), around(), ends_low(), joints(), let_go(), Local, UP, EASE (+7 more)

### Community 6 - "README.md"
Cohesion: 0.10
Nodes (17): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, Checklist, What this changes, A real run, Commands, Install (+9 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 9 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "fbx.rs"
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+9 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "lang.rs"
Cohesion: 0.19
Nodes (14): Around, Change, Dangle, fold(), Heading, parse(), parse_around(), parse_change() (+6 more)

### Community 14 - "hold/ride.rs"
Cohesion: 0.18
Nodes (9): boat(), loose_in(), named(), Spin, up_from_the_ground(), Seat, Bike, Car (+1 more)

### Community 15 - "smooth"
Cohesion: 0.28
Nodes (4): smooth(), drawer(), OPEN, Swing

### Community 21 - "example_gifs.py"
Cohesion: 0.23
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_dir"
Cohesion: 0.14
Nodes (24): add_performers(), box_through(), thin(), face_wall(), bend(), doing(), is_blade(), Plan (+16 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.14
Nodes (42): add_gaits(), Aim, AimTarget, Node, Point, arm_guards(), BARROW_BEND, beast_legs() (+34 more)

### Community 24 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.52
Nodes (4): findings(), git(), scan_history(), scan_tree()

### Community 28 - "Plan"
Cohesion: 0.15
Nodes (20): between(), carry(), Feet, Gait, Goals, LOOK, moment(), moves() (+12 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Scene<'_>"
Cohesion: 0.28
Nodes (5): file_name(), last(), letters(), Paints, Scene<'_>

### Community 31 - ".at"
Cohesion: 0.15
Nodes (28): a_stick_swings_with_the_hand_and_a_ball_flies(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), blows_tell_by_side_and_place(), blows_tell_on_partners_riders_and_beasts(), climbs_a_pole_and_slides_down(), clips_go_every_way_facing_ahead() (+20 more)

### Community 32 - "on"
Cohesion: 0.33
Nodes (5): name, on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.11
Nodes (55): m_inverse(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend() (+47 more)

### Community 34 - "Tempo"
Cohesion: 0.21
Nodes (15): Tempo, act_option(), axis(), beats(), is_vec(), need_tempo(), num(), pair() (+7 more)

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.15
Nodes (11): at(), bounds(), Carried, Few, Local, MANY, Solid, SOON (+3 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+19 more)

### Community 38 - "borrow.rs"
Cohesion: 0.07
Nodes (28): along(), Beast, Drive, Leg, Body, Clip, clip_names(), clips() (+20 more)

### Community 39 - "with"
Cohesion: 0.05
Nodes (47): if, needs, permissions, runs-on, steps, defaults, runs-on, steps (+39 more)

### Community 40 - "rig.rs"
Cohesion: 0.09
Nodes (44): DRAWN, DT, Loose, most_of(), named_end(), Plan, Side, SUB (+36 more)

### Community 41 - ".channels"
Cohesion: 0.20
Nodes (4): find(), From, l(), r()

### Community 42 - "around.rs"
Cohesion: 0.43
Nodes (11): around(), below(), curve(), Local, look(), Made, put(), spot() (+3 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "rest_world"
Cohesion: 0.19
Nodes (5): active(), End, Hand, Hold, Plan

### Community 46 - "Ride"
Cohesion: 0.19
Nodes (7): through(), at(), Keys, part(), Ride, .FLOOR, Wheel

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 52 - "Curve"
Cohesion: 0.27
Nodes (11): Curve, FINE, Hold, Level, natural_cycles(), ride(), stairs(), steepest() (+3 more)

### Community 53 - "Going"
Cohesion: 0.36
Nodes (3): Build, Going, Hold

### Community 54 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 55 - "tests/anim.rs"
Cohesion: 0.07
Nodes (33): armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), bones(), both_face_each_other_whoever_begins(), build_runs_forma_when_available(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand() (+25 more)

### Community 56 - ".pose"
Cohesion: 0.22
Nodes (5): Arm, Aside, part(), Performer, Pose

### Community 57 - "Show"
Cohesion: 0.29
Nodes (4): Show, Beast, Person, Low

### Community 58 - "Sight"
Cohesion: 0.29
Nodes (6): Gaze, Sight, Around, Node, Point, Way

### Community 59 - "ease"
Cohesion: 0.17
Nodes (10): ease(), Fall, CHANGE, GRAB, IN, OUT, State, THERE (+2 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 63 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Down, Fall, Leap, On, Slump, Up

### Community 64 - ".add_faces"
Cohesion: 0.19
Nodes (5): Head, Plan, Said, Span, Plan

### Community 65 - "hold.rs"
Cohesion: 0.09
Nodes (13): KICKED, Meet, Pour, TIPPED, PUT, STOPPED, Blade, DODGES (+5 more)

### Community 66 - "site.py"
Cohesion: 0.24
Nodes (5): code(), lines(), main(), motion(), painted()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".add_ride"
Cohesion: 0.25
Nodes (3): heading(), Mounted, Plan

### Community 70 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 71 - ".mesh"
Cohesion: 0.13
Nodes (10): Scene, By, All, Corner, Face, Point, Corner, Layer (+2 more)

### Community 73 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - "Part"
Cohesion: 0.20
Nodes (10): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+2 more)

### Community 76 - "lang.rs"
Cohesion: 0.11
Nodes (26): answer_blows(), ANSWERS, BELT, Bend, blow(), Bone, bring_partners(), called() (+18 more)

### Community 77 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 78 - ".add_shot"
Cohesion: 0.21
Nodes (4): Plan, Shot, tips(), Plan

### Community 80 - "origin.rs"
Cohesion: 0.06
Nodes (25): turkish(), demo(), Fail, godot_import(), HELP, main(), picture(), pictures() (+17 more)

### Community 81 - ".add_holds"
Cohesion: 0.14
Nodes (4): Plan, Plan, Track, uneven()

### Community 84 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 85 - "paddle.rs"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 88 - ".strike"
Cohesion: 0.13
Nodes (11): Busy, Butt, Carried, Dies, Facing, Ahead, Body, Turning (+3 more)

### Community 89 - "anim/face.rs"
Cohesion: 0.12
Nodes (13): around(), EYES, FaceNode, Faces, Hand, is_eye(), is_jaw(), Morphs (+5 more)

### Community 90 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 91 - "settle.rs"
Cohesion: 0.13
Nodes (15): cell(), Colours, Gif, lzw(), SAME, a_child_that_would_come_out_askew_keeps_the_turn_where_it_is(), a_name_inside_a_longer_one_is_not_said(), a_turn_comes_off_unless_a_clip_of_the_model_counts_on_it() (+7 more)

### Community 94 - "V3"
Cohesion: 0.05
Nodes (104): Leg, about(), blend(), heads(), reach(), back(), flat(), furthest() (+96 more)

### Community 96 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 102 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 103 - "near.rs"
Cohesion: 0.60
Nodes (3): hint(), slips(), the_nearest_word_is_named_and_a_far_one_is_not()

## Knowledge Gaps
- **129 isolated node(s):** `Act`, `Jump`, `Line`, `Stay`, `Clamp` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 452 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `render.rs`, `close`, `src/beat.rs`, `stance.rs`, `lang.rs`, `hold/ride.rs`, `m_dir`, `src/anim.rs`, `src/face.rs`, `Plan`, `.crouched`, `.at`, `sub`, `Tempo`, `act.rs`, `.keep_clear`, `Kind`, `borrow.rs`, `rig.rs`, `around.rs`, `rest_world`, `Gait`, `parse`, `build.rs`, `bow.rs`, `Glb`, `Curve`, `Going`, `tests/anim.rs`, `.pose`, `Sight`, `ease`, `.add_faces`, `hold.rs`, `.add_ride`, `Pivot`, `.mesh`, `Node`, `lang.rs`, `.add_shot`, `paddle.rs`, `.strike`, `anim/face.rs`, `settle.rs`, `BeastDoing`?**
  _High betweenness centrality (0.215) - this node is a cross-community bridge._
- **Are the 250 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 250 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Act`, `Jump`, `Line` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `steps` be split into smaller, more focused modules?**
  _Cohesion score 0.0524390243902439 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `close`, `src/beat.rs`, `stance.rs`, `unpack.rs`, `fbx.rs`, `m_dir`, `src/anim.rs`, `Plan`, `Scene<'_>`, `.keep_clear`, `borrow.rs`, `rig.rs`, `around.rs`, `rest_world`, `ease`, `.add_faces`, `.add_ride`, `.mesh`, `Node`, `Part`, `.add_shot`, `origin.rs`, `.add_holds`, `.strike`, `settle.rs`, `V3`?**
  _High betweenness centrality (0.093) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05441400304414003 - nodes in this community are weakly interconnected._