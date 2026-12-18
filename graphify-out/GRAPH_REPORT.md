# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 65 files · ~224,858 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 127 file(s) not represented in the graph (top: .glb 57, .kimilti 51, .kpr 7)
- WARNING: 127 of 280 files seen (45%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1822 nodes · 6947 edges · 90 communities (77 shown, 13 thin omitted)
- Extraction: 77% EXTRACTED · 23% INFERRED · 0% AMBIGUOUS · INFERRED: 1596 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `89ceedfd`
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
- .at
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
- Glb
- make_songs.py
- src/face.rs
- check_secrets.py
- loose.rs
- .crouched
- add
- lib.rs
- on
- sub
- kımıltı yol haritası
- act.rs
- plan_all
- Kind
- rig.rs
- Plan
- fbx.rs
- .at
- .held_at
- find_node
- Wall
- borrow.rs
- Part
- m_inverse
- parse
- build.rs
- replay
- bow.rs
- Curve
- Going
- Pivot
- m_dir
- .fits
- Q
- lang.rs
- Chan
- Part
- Joint
- gear.rs
- Doing
- .add_stance
- gif.rs
- Doing
- FaceNode
- Act
- Prop
- glb.rs
- Action
- Node
- Scene<'_>
- .add_faces
- cubes
- .take
- Ease
- wall.rs
- scale
- Performer
- V3
- Way
- Doing
- Loose
- .value
- .add_hitches
- AimTarget
- .bake

## God Nodes (most connected - your core abstractions)
1. `V3` - 274 edges
2. `sub()` - 185 edges
3. `m_point()` - 167 edges
4. `Glb` - 149 edges
5. `scale()` - 124 edges
6. `M4` - 121 edges
7. `m_mul()` - 98 edges
8. `dot()` - 98 edges
9. `m_inverse()` - 97 edges
10. `norm()` - 92 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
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

## Communities (90 total, 13 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.09
Nodes (13): End, Flight, Hold, Meet, Paddle, PUT, smooth(), Blade (+5 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (17): around(), EYES, Gaze, Head, NECK, Now, EyeBone, Said (+9 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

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

### Community 11 - ".at"
Cohesion: 0.10
Nodes (14): active(), add_gaits(), thin(), goes_low(), ends_low(), let_go(), Seg, shake() (+6 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.14
Nodes (33): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+25 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.10
Nodes (44): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor() (+36 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.18
Nodes (24): find(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), expand_act(), expand_beast() (+16 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (35): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL (+27 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "loose.rs"
Cohesion: 0.24
Nodes (10): DRAWN, DT, most_of(), named_end(), Plan, Rod, Side, SUB (+2 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "add"
Cohesion: 0.09
Nodes (41): ease(), Grasp, knee(), Measured, handle(), turn_to(), Aim, aim() (+33 more)

### Community 31 - "lib.rs"
Cohesion: 0.15
Nodes (17): Report, Song, clips(), convert(), follow_energy(), follow_hits(), GODOT_IMPORT, grown() (+9 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (42): m_point(), sub(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other() (+34 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (33): Aside, ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER (+25 more)

### Community 36 - "plan_all"
Cohesion: 0.28
Nodes (14): catmull_rom(), climb_curve(), Curve, expand_walk(), front_of(), goes(), is_climb(), pace_beasts() (+6 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (26): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.14
Nodes (33): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+25 more)

### Community 39 - "Plan"
Cohesion: 0.11
Nodes (33): around(), below(), curve(), Local, look(), Made, put(), spot() (+25 more)

### Community 40 - "fbx.rs"
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+9 more)

### Community 41 - ".at"
Cohesion: 0.12
Nodes (33): plan(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones() (+25 more)

### Community 42 - ".held_at"
Cohesion: 0.20
Nodes (6): around(), Plan, Shot, mix(), Plan, mul()

### Community 43 - "find_node"
Cohesion: 0.26
Nodes (5): face_partners(), find_node(), Plan, layer_acts(), Script

### Community 44 - "Wall"
Cohesion: 0.28
Nodes (3): along(), Wall, wave()

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (33): along(), Drive, furthest(), Leg, Body, Clip, clip_names(), clips() (+25 more)

### Community 46 - "Part"
Cohesion: 0.20
Nodes (10): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+2 more)

### Community 47 - "m_inverse"
Cohesion: 0.21
Nodes (8): part(), Hand, heading(), Plan, Plan, Plan, rest_world(), m_inverse()

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - "replay"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "bow.rs"
Cohesion: 0.20
Nodes (7): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES, tips()

### Community 52 - "Curve"
Cohesion: 0.16
Nodes (13): FINE, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "m_dir"
Cohesion: 0.25
Nodes (3): Mounted, Plan, m_dir()

### Community 57 - ".fits"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 58 - "Q"
Cohesion: 0.17
Nodes (19): blend(), back(), frame_turn(), face_rotation(), laid(), back(), Plan, mix() (+11 more)

### Community 59 - "lang.rs"
Cohesion: 0.30
Nodes (14): answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four(), join_figures() (+6 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.22
Nodes (9): leg_of(), Joint, Arm, Forearm, Head, Neck, Shin, Tail (+1 more)

### Community 63 - "gear.rs"
Cohesion: 0.21
Nodes (11): belt(), CHANGE, fetch(), GRAB, IN, OUT, places(), surface() (+3 more)

### Community 64 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, doing(), Meet, Open, Put (+4 more)

### Community 65 - ".add_stance"
Cohesion: 0.21
Nodes (4): Busy, Plan, Moves, Plan

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 69 - "Act"
Cohesion: 0.10
Nodes (21): drawer(), OPEN, free_hand(), Act, act_option(), as_beast(), Beast, BeastDoing (+13 more)

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "glb.rs"
Cohesion: 0.17
Nodes (8): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 72 - "Action"
Cohesion: 0.18
Nodes (4): Action, ACTIONS, STILL, through()

### Community 73 - "Node"
Cohesion: 0.17
Nodes (8): by_id(), model(), Node, parse(), pictures(), read(), Scene, Scene<'a>

### Community 74 - "Scene<'_>"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 75 - ".add_faces"
Cohesion: 0.18
Nodes (5): Hand, is_eye(), is_jaw(), Plan, Span

### Community 76 - "cubes"
Cohesion: 0.06
Nodes (32): a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), both_face_each_other_whoever_begins(), climb_errors_and_warnings(), Clip, every_move_is_smooth_stays_above_the_floor_and_comes_back() (+24 more)

### Community 77 - ".take"
Cohesion: 0.42
Nodes (5): bend(), is_blade(), Size, size(), thing()

### Community 78 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 79 - "wall.rs"
Cohesion: 0.17
Nodes (11): EDGE, FOREVER, Hang, Along, Drop, Jump, Stay, HIGH (+3 more)

### Community 80 - "scale"
Cohesion: 0.17
Nodes (13): Arm, Leg, Pose, about(), reach(), Beast, Pose, bone_weights() (+5 more)

### Community 82 - "V3"
Cohesion: 0.10
Nodes (28): Feet, plant(), Stay, Beast, flat(), mean(), Source, Hitch (+20 more)

### Community 83 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 84 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 87 - ".add_hitches"
Cohesion: 0.50
Nodes (3): flat(), Plan, rolls()

### Community 88 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

## Knowledge Gaps
- **126 isolated node(s):** `Around`, `Node`, `Beast`, `Clamp`, `Mirror` (+121 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 386 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `Ride`, `.at`, `src/beast.rs`, `parse_with`, `cubes`, `src/anim.rs`, `Glb`, `src/face.rs`, `loose.rs`, `.crouched`, `add`, `lib.rs`, `sub`, `act.rs`, `plan_all`, `Kind`, `rig.rs`, `Plan`, `fbx.rs`, `.at`, `.held_at`, `find_node`, `borrow.rs`, `Part`, `m_inverse`, `parse`, `bow.rs`, `Curve`, `Going`, `Pivot`, `m_dir`, `.fits`, `Q`, `gear.rs`, `FaceNode`, `Act`, `glb.rs`, `Node`, `Scene<'_>`, `.add_faces`, `cubes`, `.take`, `scale`, `Performer`, `Way`, `Loose`, `.add_hitches`, `AimTarget`?**
  _High betweenness centrality (0.215) - this node is a cross-community bridge._
- **Are the 231 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 231 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Around`, `Node`, `Beast` to the rest of the system?**
  _126 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hold.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0855614973262032 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `.at`, `src/anim.rs`, `loose.rs`, `add`, `lib.rs`, `plan_all`, `rig.rs`, `Plan`, `fbx.rs`, `.at`, `.held_at`, `find_node`, `borrow.rs`, `Part`, `m_inverse`, `bow.rs`, `m_dir`, `.fits`, `Q`, `gear.rs`, `.add_stance`, `glb.rs`, `Node`, `Scene<'_>`, `.add_faces`, `cubes`, `.take`, `scale`, `.add_hitches`, `.bake`?**
  _High betweenness centrality (0.125) - this node is a cross-community bridge._
- **Are the 37 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 37 INFERRED edges - model-reasoned connections that need verification._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11688311688311688 - nodes in this community are weakly interconnected._