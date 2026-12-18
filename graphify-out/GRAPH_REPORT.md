# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~235,339 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 137 file(s) not represented in the graph (top: .glb 62, .kimilti 56, .kpr 7)
- WARNING: 137 of 299 files seen (46%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1871 nodes · 7305 edges · 92 communities (79 shown, 13 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1761 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ca5773ea`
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
- m_dir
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
- .fits
- make_songs.py
- src/face.rs
- check_secrets.py
- Glb
- .crouched
- .add_ride
- Limbs
- on
- sub
- kımıltı yol haritası
- act.rs
- between.rs
- Kind
- rig.rs
- around.rs
- fbx.rs
- .at
- glb.rs
- Doing
- Hold
- borrow.rs
- .add_faces
- From
- parse
- build.rs
- replay
- bow.rs
- Curve
- Going
- Pivot
- Ease
- animate
- Paddle
- Seg
- lang.rs
- Chan
- Part
- Joint
- Tempo
- .strike
- stance.rs
- gif.rs
- Doing
- FaceNode
- Gait
- Prop
- Wall
- Action
- Node
- Scene<'_>
- .add_faces
- tests/anim.rs
- Doing
- By
- .bake
- Performer
- gear.rs
- Way
- V3
- .value
- smooth
- Plan
- .now
- Meet
- BeastDoing
- strike.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 196 edges
3. `m_point()` - 183 edges
4. `Glb` - 154 edges
5. `scale()` - 131 edges
6. `M4` - 129 edges
7. `m_mul()` - 108 edges
8. `m_inverse()` - 107 edges
9. `dot()` - 105 edges
10. `norm()` - 105 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `figure_line_names_the_parts_once()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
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
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (92 total, 13 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.19
Nodes (7): Pour, TIPPED, PUT, TAKE, THROWN, Bearer, Together

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): around(), EYES, Gaze, Head, NECK, Now, Said, Sight (+8 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - "Ride"
Cohesion: 0.09
Nodes (21): boat(), loose_in(), named(), Spin, at(), Keys, part(), Phase (+13 more)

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
Cohesion: 0.13
Nodes (18): part(), bend(), Plan, doing(), is_blade(), Plan, Plan, size() (+10 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.13
Nodes (25): ANSWERS, Around, BELT, blow(), Bone, Change, Dangle, DRAGS (+17 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.10
Nodes (40): plan(), a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), clips_become_separate_animations() (+32 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.14
Nodes (43): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+35 more)

### Community 24 - ".fits"
Cohesion: 0.10
Nodes (16): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+8 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Glb"
Cohesion: 0.16
Nodes (4): floor_of(), head_end(), Plan, Glb

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 31 - "Limbs"
Cohesion: 0.17
Nodes (11): Goals, measure(), around(), ends_low(), joints(), let_go(), Local, Plan (+3 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (41): m_point(), sub(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does() (+33 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (31): Aside, ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER (+23 more)

### Community 36 - "between.rs"
Cohesion: 0.27
Nodes (13): between(), Feet, Gait, LOOK, moment(), moves(), plant(), set() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.09
Nodes (43): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+35 more)

### Community 39 - "around.rs"
Cohesion: 0.24
Nodes (13): around(), below(), curve(), Local, look(), Made, put(), spot() (+5 more)

### Community 40 - "fbx.rs"
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+9 more)

### Community 41 - ".at"
Cohesion: 0.17
Nodes (24): a_stick_swings_with_the_hand_and_a_ball_flies(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), climbs_a_pole_and_slides_down(), every_beast_move_is_smooth_stays_above_the_floor_and_comes_back(), every_move_is_smooth_stays_above_the_floor_and_comes_back(), fbx_files_say_things_in_more_than_one_place() (+16 more)

### Community 42 - "glb.rs"
Cohesion: 0.15
Nodes (8): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

### Community 45 - "borrow.rs"
Cohesion: 0.08
Nodes (28): along(), Drive, furthest(), Body, Clip, clip_names(), clips(), corners() (+20 more)

### Community 46 - ".add_faces"
Cohesion: 0.28
Nodes (3): Hand, Span, blinks()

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
Cohesion: 0.29
Nodes (6): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 52 - "Curve"
Cohesion: 0.30
Nodes (10): Curve, FINE, Level, natural_cycles(), place(), ride(), stairs(), steepest() (+2 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 56 - "animate"
Cohesion: 0.12
Nodes (22): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), beast_words_and_errors(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins() (+14 more)

### Community 57 - "Paddle"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 58 - "Seg"
Cohesion: 0.12
Nodes (13): active(), Aim, AimTarget, Node, Point, thin(), Seg, shake() (+5 more)

### Community 59 - "lang.rs"
Cohesion: 0.19
Nodes (15): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+7 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.22
Nodes (9): leg_of(), Joint, Arm, Forearm, Head, Neck, Shin, Tail (+1 more)

### Community 63 - "Tempo"
Cohesion: 0.29
Nodes (13): Tempo, act_option(), axis(), beats(), is_vec(), need_tempo(), num(), pair() (+5 more)

### Community 64 - ".strike"
Cohesion: 0.18
Nodes (8): ease(), Busy, Butt, Carried, Dies, Low, out_of_sight(), Plan

### Community 65 - "stance.rs"
Cohesion: 0.11
Nodes (16): Aim, By, Body, Gun, Hand, EASE, Facing, Ahead (+8 more)

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 69 - "Gait"
Cohesion: 0.24
Nodes (4): Gait, Hold, Leg, swing()

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.17
Nodes (8): by_id(), model(), Node, parse(), pictures(), read(), Scene, Scene<'a>

### Community 74 - "Scene<'_>"
Cohesion: 0.15
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 75 - ".add_faces"
Cohesion: 0.15
Nodes (14): is_eye(), is_jaw(), Part, Brow, Eye, EyeBone, Finger, Head (+6 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.07
Nodes (28): aims_for_as_long_as_told_and_on_the_move(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), bones(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand(), Clip, FEET (+20 more)

### Community 77 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 78 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 81 - "Performer"
Cohesion: 0.16
Nodes (4): From, l(), Performer, r()

### Community 82 - "gear.rs"
Cohesion: 0.17
Nodes (14): through(), Measured, along(), CHANGE, fetch(), GRAB, IN, OUT (+6 more)

### Community 83 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 85 - "V3"
Cohesion: 0.05
Nodes (97): Arm, Leg, Pose, about(), blend(), heads(), reach(), back() (+89 more)

### Community 88 - "smooth"
Cohesion: 0.24
Nodes (4): smooth(), drawer(), OPEN, Swing

### Community 89 - "Plan"
Cohesion: 0.22
Nodes (3): Plan, Foot, Plan

### Community 90 - ".now"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 92 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

## Knowledge Gaps
- **128 isolated node(s):** `Beast`, `Node`, `Take`, `Put`, `Throw` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 389 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `Ride`, `m_dir`, `src/beast.rs`, `parse_with`, `cubes`, `src/anim.rs`, `.fits`, `src/face.rs`, `Glb`, `.crouched`, `.add_ride`, `Limbs`, `sub`, `act.rs`, `between.rs`, `Kind`, `rig.rs`, `around.rs`, `.at`, `glb.rs`, `Hold`, `borrow.rs`, `parse`, `build.rs`, `bow.rs`, `Curve`, `Going`, `Pivot`, `animate`, `Paddle`, `Seg`, `Tempo`, `.strike`, `stance.rs`, `FaceNode`, `Gait`, `Node`, `Scene<'_>`, `.add_faces`, `tests/anim.rs`, `Performer`, `gear.rs`, `Way`, `Plan`, `Meet`, `BeastDoing`, `strike.rs`?**
  _High betweenness centrality (0.238) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Take` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `m_dir`, `cubes`, `src/anim.rs`, `.fits`, `.add_ride`, `Limbs`, `sub`, `between.rs`, `rig.rs`, `around.rs`, `fbx.rs`, `glb.rs`, `borrow.rs`, `.add_faces`, `.strike`, `stance.rs`, `Node`, `Scene<'_>`, `.add_faces`, `.bake`, `gear.rs`, `V3`?**
  _High betweenness centrality (0.103) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08220211161387632 - nodes in this community are weakly interconnected._