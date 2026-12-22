# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 76 files · ~259,888 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 180 file(s) not represented in the graph (top: .kimilti 88, .glb 71, .kpr 8)
- WARNING: 180 of 359 files seen (50%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 2049 nodes · 7738 edges · 101 communities (91 shown, 10 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1830 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `afdefe7e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- steps
- render.rs
- close
- src/beat.rs
- borrow.rs
- README.md
- with
- with
- unpack.rs
- bug.yml
- fbx.rs
- src/beast.rs
- lang.rs
- broken.rs
- scale
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- Act
- src/anim.rs
- Prop
- make_songs.py
- src/face.rs
- check_secrets.py
- V3
- .crouched
- Q
- .at
- on
- sub
- parse_motion
- act.rs
- .keep_clear
- Kind
- rig.rs
- with
- .play_beast
- Glb
- Plan
- Doing
- rest_world
- Hold
- Ride
- From
- parse
- build.rs
- .clips
- glb.rs
- Curve
- Going
- Ease
- tests/anim.rs
- .pose
- stance.rs
- anim/face.rs
- gear.rs
- Chan
- Part
- image.rs
- gif.rs
- .add_faces
- hold.rs
- site.py
- Doing
- .add_ride
- smooth
- Pivot
- .mesh
- Plan
- Node
- Joint
- Part
- lang.rs
- Doing
- M4
- .value
- main.rs
- .barrow_carried
- .at
- loose.rs
- Wall
- paddle.rs
- Plan
- answer_blows
- .strike
- FaceNode
- Pace
- Tempo
- credit.rs
- bow.rs
- .swing_all
- origin.rs
- Contributing to kımıltı
- Follow
- View
- .up

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 216 edges
3. `m_point()` - 202 edges
4. `Glb` - 162 edges
5. `scale()` - 136 edges
6. `M4` - 131 edges
7. `m_mul()` - 121 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `dot()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `run()` --calls--> `animate()`  [INFERRED]
  tests/broken.rs → src/lib.rs
- `a_move_over_standing_about_is_no_mistake()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs
- `the_demo_runs_without_a_warning()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs
- `the_page_holds_everything_itself()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (101 total, 10 thin omitted)

### Community 0 - "replay"
Cohesion: 0.26
Nodes (13): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 1 - "steps"
Cohesion: 0.05
Nodes (40): outputs, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+32 more)

### Community 2 - "render.rs"
Cohesion: 0.17
Nodes (17): Prim, animated_gif(), Bounds, contact_sheet(), Corners, crc32(), Fb, linear() (+9 more)

### Community 3 - "close"
Cohesion: 0.15
Nodes (31): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+23 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.06
Nodes (57): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+49 more)

### Community 5 - "borrow.rs"
Cohesion: 0.15
Nodes (21): Body, Clip, clip_names(), clips(), corners(), far_end(), files(), Keys (+13 more)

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
Nodes (20): attributes(), done_with(), DRACO, draco(), From, From<'a>, indices(), lay() (+12 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "fbx.rs"
Cohesion: 0.11
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+12 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "lang.rs"
Cohesion: 0.15
Nodes (17): Around, Change, Dangle, fold(), Heading, parse(), parse_around(), parse_change() (+9 more)

### Community 14 - "broken.rs"
Cohesion: 0.14
Nodes (9): counts_and_offsets_past_the_end_are_told(), run(), SCENE, what_is_not_a_list_or_points_to_nothing_is_told(), with(), a_move_over_standing_about_is_no_mistake(), the_demo_leaves_what_is_there_alone(), the_demo_runs_without_a_warning() (+1 more)

### Community 15 - "scale"
Cohesion: 0.15
Nodes (21): face_rotation(), rolls(), heading(), Plan, Size, handle(), Plan, Plan (+13 more)

### Community 21 - "example_gifs.py"
Cohesion: 0.23
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Act"
Cohesion: 0.12
Nodes (14): bend(), doing(), is_blade(), head_end(), Plan, Plan, size(), drawer() (+6 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.13
Nodes (47): add_gaits(), add_performers(), arm_guards(), BARROW_BEND, beast_legs(), beast_show(), box_through(), catmull_rom() (+39 more)

### Community 24 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (33): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+25 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.52
Nodes (4): findings(), git(), scan_history(), scan_tree()

### Community 28 - "V3"
Cohesion: 0.15
Nodes (24): Aim, AimTarget, Node, Point, between(), blend(), Feet, Gait (+16 more)

### Community 29 - ".crouched"
Cohesion: 0.25
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Q"
Cohesion: 0.15
Nodes (21): along(), back(), Drive, frame_turn(), pair_up(), turn(), flat(), Hitch (+13 more)

### Community 31 - ".at"
Cohesion: 0.10
Nodes (36): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+28 more)

### Community 32 - "on"
Cohesion: 0.33
Nodes (5): name, on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.11
Nodes (56): Foot, heading(), joints(), m_inverse(), m_mul(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back() (+48 more)

### Community 34 - "parse_motion"
Cohesion: 0.24
Nodes (8): act_option(), axis(), is_vec(), pair(), scale_value(), usual_answer(), vec3(), wound()

### Community 35 - "act.rs"
Cohesion: 0.05
Nodes (43): Action, ACTIONS, ASIDE, BACK, Channels, DROP, ELBOW, find() (+35 more)

### Community 36 - ".keep_clear"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.08
Nodes (28): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+20 more)

### Community 38 - "rig.rs"
Cohesion: 0.17
Nodes (31): Limbs, animal_leg(), back_of(), end_of(), FEET, find(), find_among(), find_lender() (+23 more)

### Community 39 - "with"
Cohesion: 0.05
Nodes (47): if, needs, permissions, runs-on, steps, defaults, runs-on, steps (+39 more)

### Community 40 - ".play_beast"
Cohesion: 0.16
Nodes (7): Beast, Drive, flat(), furthest(), Leg, mean(), Source

### Community 42 - "Plan"
Cohesion: 0.14
Nodes (22): around(), below(), curve(), Local, look(), Made, put(), spot() (+14 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "rest_world"
Cohesion: 0.28
Nodes (4): around(), Plan, rest_world(), mul()

### Community 45 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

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

### Community 50 - ".clips"
Cohesion: 0.31
Nodes (3): model(), read(), Scene<'a>

### Community 51 - "glb.rs"
Cohesion: 0.13
Nodes (7): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, Node, SkinData, u32_at()

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (13): FINE, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.36
Nodes (3): Build, Going, Hold

### Community 54 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 55 - "tests/anim.rs"
Cohesion: 0.07
Nodes (46): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity() (+38 more)

### Community 56 - ".pose"
Cohesion: 0.15
Nodes (8): Arm, Aside, From, Leg, part(), Performer, Pose, add()

### Community 57 - "stance.rs"
Cohesion: 0.11
Nodes (30): Grasp, Measured, Aim, aim(), arm(), arms(), By, Body (+22 more)

### Community 58 - "anim/face.rs"
Cohesion: 0.12
Nodes (18): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Now (+10 more)

### Community 59 - "gear.rs"
Cohesion: 0.11
Nodes (13): through(), along(), Carried, CHANGE, fetch(), GRAB, IN, OUT (+5 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "image.rs"
Cohesion: 0.17
Nodes (16): halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges(), Pixels (+8 more)

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.21
Nodes (5): Hand, Plan, script_name(), Span, Face

### Community 65 - "hold.rs"
Cohesion: 0.10
Nodes (14): End, Flight, KICKED, Meet, Pour, TIPPED, PUT, STOPPED (+6 more)

### Community 66 - "site.py"
Cohesion: 0.24
Nodes (5): code(), lines(), main(), motion(), painted()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".add_ride"
Cohesion: 0.16
Nodes (4): tips(), Mounted, Plan, Plan

### Community 69 - "smooth"
Cohesion: 0.23
Nodes (5): smooth(), Dodge, Hinge, OPEN, Swing

### Community 70 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 71 - ".mesh"
Cohesion: 0.11
Nodes (16): file_name(), By, All, Corner, Face, Point, Corner, cut() (+8 more)

### Community 72 - "Plan"
Cohesion: 0.14
Nodes (5): Loose, Swung, Plan, uneven(), Link

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.18
Nodes (12): about(), Beast, leg_of(), Pose, Joint, Arm, Forearm, Head (+4 more)

### Community 75 - "Part"
Cohesion: 0.25
Nodes (8): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth

### Community 76 - "lang.rs"
Cohesion: 0.10
Nodes (23): ANSWERS, as_beast(), Beast, BeastDoing, Act, Go, BELT, blow() (+15 more)

### Community 77 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 78 - "M4"
Cohesion: 0.20
Nodes (7): Plan, Plan, Shot, mix(), M4, M_ID, Part

### Community 80 - "main.rs"
Cohesion: 0.29
Nodes (9): demo(), Fail, godot_import(), HELP, main(), picture(), pictures(), read_input() (+1 more)

### Community 81 - ".barrow_carried"
Cohesion: 0.36
Nodes (4): Barrow, flat(), Plan, tipped()

### Community 82 - ".at"
Cohesion: 0.14
Nodes (10): active(), cut_short(), goes_low(), Seg, shake(), Show, Beast, Person (+2 more)

### Community 83 - "loose.rs"
Cohesion: 0.21
Nodes (10): back(), DRAWN, DT, most_of(), named_end(), Side, Solid, SUB (+2 more)

### Community 84 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 85 - "paddle.rs"
Cohesion: 0.40
Nodes (4): aims(), grip_of(), Paddle, plies()

### Community 86 - "Plan"
Cohesion: 0.27
Nodes (3): Moves, Plan, Played

### Community 87 - "answer_blows"
Cohesion: 0.42
Nodes (8): answer_blows(), bring_partners(), called(), drag_along(), Figure, is_four(), mind_the_saddle(), riding()

### Community 88 - ".strike"
Cohesion: 0.14
Nodes (12): ease(), Busy, Butt, Carried, Dies, Fall, tilt(), Low (+4 more)

### Community 89 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 90 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 91 - "Tempo"
Cohesion: 0.46
Nodes (8): Tempo, beats(), need_tempo(), num(), sane(), time_at(), time_len(), walk_option()

### Community 93 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 94 - ".swing_all"
Cohesion: 0.62
Nodes (3): local_matrix(), Plan, Rod

### Community 95 - "origin.rs"
Cohesion: 0.48
Nodes (4): moved(), shift(), still(), the_same_motion_wherever_the_origins_are()

### Community 96 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 97 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 98 - "View"
Cohesion: 0.67
Nodes (3): View, Camera, Iso

## Knowledge Gaps
- **129 isolated node(s):** `Jump`, `Line`, `Stay`, `Clamp`, `Mirror` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 452 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `render.rs`, `close`, `src/beat.rs`, `borrow.rs`, `fbx.rs`, `lang.rs`, `scale`, `Act`, `src/anim.rs`, `src/face.rs`, `.crouched`, `Q`, `.at`, `sub`, `parse_motion`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `.play_beast`, `Glb`, `Plan`, `rest_world`, `Hold`, `Ride`, `parse`, `build.rs`, `.clips`, `glb.rs`, `Curve`, `Going`, `tests/anim.rs`, `.pose`, `stance.rs`, `anim/face.rs`, `gear.rs`, `.add_faces`, `hold.rs`, `.add_ride`, `smooth`, `Pivot`, `.mesh`, `Plan`, `Node`, `Joint`, `lang.rs`, `M4`, `.barrow_carried`, `.at`, `loose.rs`, `paddle.rs`, `.strike`, `FaceNode`, `bow.rs`, `.swing_all`, `View`?**
  _High betweenness centrality (0.198) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Jump`, `Line`, `Stay` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `steps` be split into smaller, more focused modules?**
  _Cohesion score 0.0524390243902439 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `close`, `src/beat.rs`, `borrow.rs`, `unpack.rs`, `fbx.rs`, `scale`, `Act`, `src/anim.rs`, `V3`, `Q`, `.keep_clear`, `rig.rs`, `.play_beast`, `Plan`, `rest_world`, `.clips`, `glb.rs`, `stance.rs`, `anim/face.rs`, `gear.rs`, `image.rs`, `.add_faces`, `.add_ride`, `.mesh`, `Plan`, `.strike`, `.swing_all`?**
  _High betweenness centrality (0.077) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `close` be split into smaller, more focused modules?**
  _Cohesion score 0.14516129032258066 - nodes in this community are weakly interconnected._