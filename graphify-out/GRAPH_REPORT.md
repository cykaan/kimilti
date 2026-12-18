# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 66 files · ~226,471 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 129 file(s) not represented in the graph (top: .glb 58, .kimilti 52, .kpr 7)
- WARNING: 129 of 284 files seen (45%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1826 nodes · 7023 edges · 81 communities (68 shown, 13 thin omitted)
- Extraction: 77% EXTRACTED · 23% INFERRED · 0% AMBIGUOUS · INFERRED: 1618 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ea806107`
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
- .total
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
- Glb
- hold/ride.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- plan
- .crouched
- add
- .act
- on
- sub
- kımıltı yol haritası
- act.rs
- .turn
- Kind
- rig.rs
- Plan
- fbx.rs
- .at
- src/ride.rs
- By
- Wall
- borrow.rs
- BeastDoing
- From
- parse
- build.rs
- replay
- bow.rs
- Curve
- Going
- Pivot
- .fits
- add
- lang.rs
- Chan
- Part
- Joint
- gear.rs
- .add_stance
- gif.rs
- Doing
- FaceNode
- act_option
- Prop
- Action
- Node
- Scene<'_>
- .add_faces
- cubes
- Ease
- wall.rs
- .pose
- Performer
- Way
- Loose
- .value
- Plan

## God Nodes (most connected - your core abstractions)
1. `V3` - 274 edges
2. `sub()` - 187 edges
3. `m_point()` - 169 edges
4. `Glb` - 149 edges
5. `scale()` - 125 edges
6. `M4` - 121 edges
7. `m_mul()` - 99 edges
8. `dot()` - 99 edges
9. `m_inverse()` - 98 edges
10. `norm()` - 93 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `a_thing_from_the_belt_needs_a_free_hand()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (81 total, 13 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.05
Nodes (29): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+21 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.09
Nodes (25): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Now (+17 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (44): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+36 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (50): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+42 more)

### Community 5 - "Ride"
Cohesion: 0.23
Nodes (4): at(), part(), Ride, .FLOOR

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
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.12
Nodes (34): Tempo, split_combined(), ANSWERS, Around, axis(), beats(), BELT, Bone (+26 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.13
Nodes (31): a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), clips_become_separate_animations(), close(), cubes() (+23 more)

### Community 23 - "Glb"
Cohesion: 0.06
Nodes (86): part(), add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), climb_curve() (+78 more)

### Community 24 - "hold/ride.rs"
Cohesion: 0.16
Nodes (10): boat(), loose_in(), named(), Phase, Down, Fall, Leap, On (+2 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "plan"
Cohesion: 0.19
Nodes (13): plan(), climb_errors_and_warnings(), feet_land_on_every_step_of_the_stairs_and_stay_there(), figure(), figure_line_names_the_parts_once(), footsteps(), looping_clips_are_named_so(), skeleton_bones_are_found_or_named() (+5 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "add"
Cohesion: 0.08
Nodes (47): Aim, AimTarget, Node, Point, Grasp, knee(), Measured, turn_to() (+39 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.14
Nodes (46): animate(), m_point(), sub(), a_face_of_parts_blinks_talks_and_frowns(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam() (+38 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (28): Face, Bend, face_side(), Kind, Act, Beast, Bend, Face (+20 more)

### Community 38 - "rig.rs"
Cohesion: 0.06
Nodes (52): Beast, Drive, flat(), furthest(), Leg, mean(), Source, back() (+44 more)

### Community 39 - "Plan"
Cohesion: 0.13
Nodes (32): around(), below(), curve(), Local, look(), Made, put(), spot() (+24 more)

### Community 40 - "fbx.rs"
Cohesion: 0.10
Nodes (21): BINARY, BROKEN, Bytes, Curve, DEPTH, file_name(), Moves, NONE (+13 more)

### Community 41 - ".at"
Cohesion: 0.16
Nodes (25): a_stick_swings_with_the_hand_and_a_ball_flies(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), climbs_a_pole_and_slides_down(), every_beast_move_is_smooth_stays_above_the_floor_and_comes_back(), every_move_is_smooth_stays_above_the_floor_and_comes_back() (+17 more)

### Community 42 - "src/ride.rs"
Cohesion: 0.29
Nodes (6): Keys, Seat, Bike, Car, Saddle, Wheel

### Community 43 - "By"
Cohesion: 0.40
Nodes (5): By, All, Corner, Face, Point

### Community 45 - "borrow.rs"
Cohesion: 0.11
Nodes (26): back(), Body, Clip, clip_names(), clips(), corners(), far_end(), files() (+18 more)

### Community 46 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "replay"
Cohesion: 0.29
Nodes (12): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+4 more)

### Community 51 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 52 - "Curve"
Cohesion: 0.15
Nodes (15): catmull_rom(), Curve, straight(), Gait, Hold, Leg, Level, natural_cycles() (+7 more)

### Community 53 - "Going"
Cohesion: 0.18
Nodes (7): Gait, Going, Hold, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 57 - ".fits"
Cohesion: 0.11
Nodes (15): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+7 more)

### Community 58 - "add"
Cohesion: 0.09
Nodes (35): about(), active(), blend(), reach(), along(), Drive, frame_turn(), pair_up() (+27 more)

### Community 59 - "lang.rs"
Cohesion: 0.25
Nodes (15): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+7 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 63 - "gear.rs"
Cohesion: 0.20
Nodes (8): CHANGE, fetch(), GRAB, IN, OUT, THERE, tilt(), Worn

### Community 65 - ".add_stance"
Cohesion: 0.23
Nodes (4): Busy, Plan, Moves, Plan

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "FaceNode"
Cohesion: 0.29
Nodes (3): FaceNode, Faces, Morphs

### Community 69 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.17
Nodes (6): by_id(), model(), Node, parse(), read(), Scene<'a>

### Community 74 - "Scene<'_>"
Cohesion: 0.15
Nodes (10): Corner, cut(), last(), Layer, letters(), Paints, Part, Scene<'_> (+2 more)

### Community 75 - ".add_faces"
Cohesion: 0.18
Nodes (10): Jaw, JawBone, Plan, script_name(), a_mouth_says_turkish_as_it_is_written(), babble(), blinks(), felt_in() (+2 more)

### Community 76 - "cubes"
Cohesion: 0.06
Nodes (37): a_blade_lands_where_it_is_aimed_and_stops_there(), a_thing_from_the_belt_needs_a_free_hand(), aims_for_as_long_as_told_and_on_the_move(), animated_gif_decodes_and_moves(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), bones() (+29 more)

### Community 78 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 79 - "wall.rs"
Cohesion: 0.16
Nodes (13): through(), along(), EDGE, FOREVER, Hang, Along, Drop, Jump (+5 more)

### Community 80 - ".pose"
Cohesion: 0.22
Nodes (4): Arm, Aside, Leg, Pose

### Community 81 - "Performer"
Cohesion: 0.17
Nodes (5): From, l(), Performer, r(), packed_models_open()

### Community 83 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 89 - "Plan"
Cohesion: 0.11
Nodes (11): Foot, Cord, Spin, Plan, around(), ends_low(), let_go(), Local (+3 more)

## Knowledge Gaps
- **128 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Take` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 387 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `add` to `hold.rs`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `parse_with`, `cubes`, `Glb`, `src/face.rs`, `plan`, `.crouched`, `.act`, `sub`, `Kind`, `rig.rs`, `Plan`, `fbx.rs`, `.at`, `borrow.rs`, `BeastDoing`, `parse`, `build.rs`, `bow.rs`, `Curve`, `Going`, `Pivot`, `.fits`, `add`, `gear.rs`, `FaceNode`, `Node`, `Scene<'_>`, `cubes`, `.pose`, `Performer`, `Way`, `Loose`, `Plan`?**
  _High betweenness centrality (0.201) - this node is a cross-community bridge._
- **Are the 231 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 231 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hold.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.053544494720965306 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `anim/face.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `cubes`, `plan`, `add`, `sub`, `rig.rs`, `Plan`, `fbx.rs`, `borrow.rs`, `.fits`, `add`, `gear.rs`, `.add_stance`, `Node`, `Scene<'_>`, `.add_faces`, `Plan`?**
  _High betweenness centrality (0.097) - this node is a cross-community bridge._
- **Are the 38 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 38 INFERRED edges - model-reasoned connections that need verification._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08870967741935484 - nodes in this community are weakly interconnected._