# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~238,662 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 143 file(s) not represented in the graph (top: .glb 65, .kimilti 59, .kpr 7)
- WARNING: 143 of 308 files seen (46%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1881 nodes · 7360 edges · 83 communities (75 shown, 8 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1771 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f2d715ad`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- M4
- src/beast.rs
- lang.rs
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
- scale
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
- .clips
- borrow.rs
- Ride
- From
- parse
- build.rs
- .play_beast
- stance.rs
- Curve
- Going
- Pivot
- m_inverse
- .add_ride
- .rise_to_go
- Ease
- lang.rs
- Chan
- Part
- Joint
- gif.rs
- Act
- hold.rs
- FaceNode
- Doing
- .channels
- By
- Prop
- Scene<'_>
- Action
- Node
- Joint
- .head
- tests/anim.rs
- Mouth
- Glb
- .take
- V3
- BeastDoing
- .value

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 201 edges
3. `m_point()` - 189 edges
4. `Glb` - 155 edges
5. `scale()` - 132 edges
6. `M4` - 130 edges
7. `m_mul()` - 112 edges
8. `m_inverse()` - 111 edges
9. `norm()` - 108 edges
10. `dot()` - 107 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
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

## Communities (83 total, 8 thin omitted)

### Community 0 - "replay"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.11
Nodes (19): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Now (+11 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (50): Plan, Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend() (+42 more)

### Community 5 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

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
Cohesion: 0.14
Nodes (15): Plan, around(), Plan, Shot, tips(), End, Flight, mix() (+7 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "lang.rs"
Cohesion: 0.12
Nodes (35): Tempo, split_combined(), ANSWERS, Around, axis(), beats(), BELT, Bone (+27 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.10
Nodes (46): plan(), animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear() (+38 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.15
Nodes (39): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), files(), box_through(), climb_curve() (+31 more)

### Community 24 - ".add_faces"
Cohesion: 0.22
Nodes (5): Hand, Span, thin(), Plan, blinks()

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "scale"
Cohesion: 0.15
Nodes (29): about(), blend(), reach(), along(), back(), Drive, frame_turn(), knee() (+21 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - ".moved_at"
Cohesion: 0.12
Nodes (14): active(), Aim, AimTarget, Node, Point, cut_short(), goes_low(), Seg (+6 more)

### Community 31 - "scale"
Cohesion: 0.22
Nodes (4): Arm, Aside, Performer, Pose

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (47): m_point(), sub(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam() (+39 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.12
Nodes (15): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+7 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.08
Nodes (45): DRAWN, DT, Loose, most_of(), named_end(), Side, Solid, SUB (+37 more)

### Community 39 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+12 more)

### Community 41 - ".at"
Cohesion: 0.10
Nodes (38): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+30 more)

### Community 42 - "about"
Cohesion: 0.12
Nodes (29): around(), below(), curve(), Local, look(), Made, put(), spot() (+21 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - ".clips"
Cohesion: 0.33
Nodes (3): model(), read(), Scene<'a>

### Community 45 - "borrow.rs"
Cohesion: 0.11
Nodes (25): Body, Clip, clip_names(), clips(), corners(), far_end(), Keys, Kin (+17 more)

### Community 46 - "Ride"
Cohesion: 0.07
Nodes (28): ARROW, through(), along(), Cord, DRAWN, LOOSES, NOCKS, REACHES (+20 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - ".play_beast"
Cohesion: 0.15
Nodes (7): Beast, Drive, flat(), furthest(), Leg, mean(), Source

### Community 51 - "stance.rs"
Cohesion: 0.07
Nodes (37): ease(), Grasp, Aim, aim(), arms(), Busy, Butt, By (+29 more)

### Community 52 - "Curve"
Cohesion: 0.16
Nodes (15): catmull_rom(), Curve, straight(), FINE, Gait, Hold, Leg, Level (+7 more)

### Community 53 - "Going"
Cohesion: 0.16
Nodes (11): Doing, Act, Going, Gait, Going, Hold, Pace, Gallop (+3 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "m_inverse"
Cohesion: 0.19
Nodes (8): rolls(), Barrow, flat(), Plan, tipped(), Plan, Plan, m_inverse()

### Community 56 - ".add_ride"
Cohesion: 0.23
Nodes (3): heading(), Mounted, Plan

### Community 57 - ".rise_to_go"
Cohesion: 0.25
Nodes (8): around(), ends_low(), joints(), let_go(), Local, Plan, UP, Track

### Community 58 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 59 - "lang.rs"
Cohesion: 0.23
Nodes (16): find(), answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt() (+8 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.26
Nodes (4): Beast, Build, leg_of(), Pose

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - "Act"
Cohesion: 0.14
Nodes (14): part(), doing(), Plan, Plan, Plan, drawer(), handle(), Plan (+6 more)

### Community 65 - "hold.rs"
Cohesion: 0.07
Nodes (21): Hand, Hold, Meet, aims(), grip_of(), head_end(), Paddle, Plan (+13 more)

### Community 66 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".channels"
Cohesion: 0.22
Nodes (3): From, l(), r()

### Community 69 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "Scene<'_>"
Cohesion: 0.16
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 72 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.24
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 75 - ".head"
Cohesion: 0.17
Nodes (12): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+4 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.07
Nodes (28): a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins(), Clip, close_to() (+20 more)

### Community 77 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 79 - "Glb"
Cohesion: 0.15
Nodes (3): Blade, DODGES, Glb

### Community 80 - ".take"
Cohesion: 0.40
Nodes (5): bend(), is_blade(), Size, size(), thing()

### Community 82 - "V3"
Cohesion: 0.09
Nodes (35): Leg, Measured, Foot, Hitch, Spin, Dodge, turn_to(), Plan (+27 more)

### Community 83 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

## Knowledge Gaps
- **128 isolated node(s):** `Around`, `Node`, `Clamp`, `Mirror`, `Repeat` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 390 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `M4`, `lang.rs`, `cubes`, `src/anim.rs`, `src/face.rs`, `scale`, `.crouched`, `.moved_at`, `scale`, `sub`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `fbx.rs`, `.at`, `about`, `.clips`, `borrow.rs`, `Ride`, `parse`, `build.rs`, `.play_beast`, `stance.rs`, `Curve`, `Going`, `Pivot`, `m_inverse`, `.add_ride`, `.rise_to_go`, `lang.rs`, `Joint`, `Act`, `hold.rs`, `FaceNode`, `Scene<'_>`, `Node`, `.head`, `tests/anim.rs`, `Glb`, `.take`, `BeastDoing`?**
  _High betweenness centrality (0.231) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Around`, `Node`, `Clamp` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11384615384615385 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `anim/face.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `M4`, `cubes`, `src/anim.rs`, `.add_faces`, `sub`, `.keep_clear`, `rig.rs`, `fbx.rs`, `about`, `.clips`, `borrow.rs`, `.play_beast`, `stance.rs`, `m_inverse`, `.add_ride`, `.rise_to_go`, `Act`, `hold.rs`, `Scene<'_>`, `.head`, `.take`, `V3`?**
  _High betweenness centrality (0.110) - this node is a cross-community bridge._
- **Are the 45 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 45 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05879917184265011 - nodes in this community are weakly interconnected._