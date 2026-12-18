# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 65 files · ~224,790 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 127 file(s) not represented in the graph (top: .glb 57, .kimilti 51, .kpr 7)
- WARNING: 127 of 280 files seen (45%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1821 nodes · 6963 edges · 85 communities (76 shown, 9 thin omitted)
- Extraction: 77% EXTRACTED · 23% INFERRED · 0% AMBIGUOUS · INFERRED: 1612 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `472a62f7`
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
- Glb
- .add_borrowed
- make_songs.py
- src/face.rs
- check_secrets.py
- loose.rs
- .crouched
- add
- q_axis_angle
- on
- sub
- kımıltı yol haritası
- act.rs
- Curve
- Kind
- rig.rs
- Plan
- hold/ride.rs
- .at
- .turn
- .dodge
- Wall
- borrow.rs
- Part
- Hold
- parse
- build.rs
- animate
- bow.rs
- Curve
- Going
- Pivot
- Plan
- Action
- .fits
- M4
- lang.rs
- Chan
- Part
- Joint
- V3
- Doing
- From
- gif.rs
- Doing
- FaceNode
- act_option
- Link
- Phase
- Action
- fbx.rs
- Scene<'_>
- .add_faces
- cubes
- .total
- Ease
- BeastDoing
- add
- .channels
- m_inverse
- Meet
- Doing

## God Nodes (most connected - your core abstractions)
1. `V3` - 274 edges
2. `sub()` - 185 edges
3. `m_point()` - 167 edges
4. `Glb` - 148 edges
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
- `a_blade_lands_where_it_is_aimed_and_stops_there()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (85 total, 9 thin omitted)

### Community 0 - "hold.rs"
Cohesion: 0.18
Nodes (8): End, Flight, Paddle, PUT, Blade, DODGES, TAKE, THROWN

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
Nodes (49): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+41 more)

### Community 5 - "Ride"
Cohesion: 0.14
Nodes (14): through(), at(), Keys, part(), Ride, .FLOOR, Wheel, it_dives_in_swims_treads_water_and_climbs_out() (+6 more)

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
Cohesion: 0.16
Nodes (8): active(), goes_low(), Seg, shake(), Show, Beast, Person, walk_offset()

### Community 12 - "src/beast.rs"
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "parse_with"
Cohesion: 0.14
Nodes (32): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+24 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.15
Nodes (31): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+23 more)

### Community 23 - "Glb"
Cohesion: 0.06
Nodes (72): find(), add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards() (+64 more)

### Community 24 - ".add_borrowed"
Cohesion: 0.16
Nodes (11): Clip, clip_names(), clips(), Keys, Kin, Four, Two, lend() (+3 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "loose.rs"
Cohesion: 0.17
Nodes (10): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+2 more)

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "add"
Cohesion: 0.07
Nodes (40): Grasp, turn_to(), Aim, aim(), arm(), arms(), Busy, Butt (+32 more)

### Community 31 - "q_axis_angle"
Cohesion: 0.38
Nodes (4): Beast, leg_of(), Pose, q_axis_angle()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (35): m_point(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other(), behind_cover_it_is_out_of_sight_until_it_looks() (+27 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - "Curve"
Cohesion: 0.44
Nodes (7): Curve, FINE, Level, natural_cycles(), stairs(), steepest(), tread()

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (25): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+17 more)

### Community 38 - "rig.rs"
Cohesion: 0.16
Nodes (30): Limbs, animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers (+22 more)

### Community 39 - "Plan"
Cohesion: 0.11
Nodes (37): about(), around(), below(), curve(), Local, look(), Made, put() (+29 more)

### Community 40 - "hold/ride.rs"
Cohesion: 0.20
Nodes (8): boat(), loose_in(), named(), Spin, Seat, Bike, Car, Saddle

### Community 41 - ".at"
Cohesion: 0.14
Nodes (27): sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), bones(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand() (+19 more)

### Community 42 - ".turn"
Cohesion: 0.33
Nodes (3): Hand, Now, shut()

### Community 43 - ".dodge"
Cohesion: 0.32
Nodes (4): Dodge, Hinge, OPEN, Swing

### Community 44 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 45 - "borrow.rs"
Cohesion: 0.21
Nodes (16): along(), back(), Body, corners(), Drive, far_end(), files(), Limb (+8 more)

### Community 46 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 47 - "Hold"
Cohesion: 0.19
Nodes (3): Hand, Hold, Wrist

### Community 48 - "parse"
Cohesion: 0.20
Nodes (14): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+6 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "animate"
Cohesion: 0.10
Nodes (36): animate(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), attach_errors_and_validity(), body_bones(), Bone, build_runs_forma_when_available() (+28 more)

### Community 51 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 52 - "Curve"
Cohesion: 0.23
Nodes (6): Gait, Hold, Leg, ride(), Stride, swing()

### Community 53 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Plan"
Cohesion: 0.36
Nodes (3): Moves, Plan, Played

### Community 56 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 57 - ".fits"
Cohesion: 0.11
Nodes (15): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+7 more)

### Community 58 - "M4"
Cohesion: 0.10
Nodes (34): blend(), Hitch, Plan, around(), laid(), Shot, mix(), Plan (+26 more)

### Community 59 - "lang.rs"
Cohesion: 0.21
Nodes (15): answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+7 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Joint"
Cohesion: 0.22
Nodes (9): Pose, Joint, Arm, Forearm, Head, Neck, Shin, Tail (+1 more)

### Community 63 - "V3"
Cohesion: 0.12
Nodes (37): Leg, Feet, heads(), plant(), Stay, mean(), frame_turn(), knee() (+29 more)

### Community 64 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 69 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 70 - "Link"
Cohesion: 0.29
Nodes (5): Follow, Body, Foot, Turn, Link

### Community 71 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Down, Fall, Leap, On, Slump, Up

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "fbx.rs"
Cohesion: 0.07
Nodes (33): BINARY, BROKEN, by_id(), Bytes, Bytes<'a>, Curve, DEPTH, model() (+25 more)

### Community 74 - "Scene<'_>"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 75 - ".add_faces"
Cohesion: 0.16
Nodes (12): Jaw, JawBone, Plan, script_name(), Span, Plan, a_mouth_says_turkish_as_it_is_written(), babble() (+4 more)

### Community 76 - "cubes"
Cohesion: 0.07
Nodes (27): a_blade_lands_where_it_is_aimed_and_stops_there(), animated_gif_decodes_and_moves(), armed(), beast(), BEAST, beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+19 more)

### Community 78 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 79 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 80 - "add"
Cohesion: 0.23
Nodes (4): Arm, Aside, part(), Performer

### Community 81 - ".channels"
Cohesion: 0.22
Nodes (3): From, l(), r()

### Community 82 - "m_inverse"
Cohesion: 0.14
Nodes (7): Beast, Drive, flat(), furthest(), Leg, Source, origin()

### Community 84 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

## Knowledge Gaps
- **126 isolated node(s):** `Linear`, `Smooth`, `In`, `Out`, `Bounce` (+121 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 385 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `hold.rs`, `anim/face.rs`, `render.rs`, `src/beat.rs`, `.at`, `src/beast.rs`, `parse_with`, `cubes`, `Glb`, `.add_borrowed`, `src/face.rs`, `loose.rs`, `.crouched`, `add`, `q_axis_angle`, `sub`, `act.rs`, `Curve`, `Kind`, `rig.rs`, `Plan`, `hold/ride.rs`, `.at`, `.dodge`, `borrow.rs`, `Hold`, `parse`, `build.rs`, `animate`, `bow.rs`, `Curve`, `Going`, `Pivot`, `.fits`, `M4`, `lang.rs`, `FaceNode`, `Link`, `fbx.rs`, `Scene<'_>`, `cubes`, `BeastDoing`, `add`, `m_inverse`, `Meet`?**
  _High betweenness centrality (0.226) - this node is a cross-community bridge._
- **Are the 231 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 231 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Linear`, `Smooth`, `In` to the rest of the system?**
  _126 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12105263157894737 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `rig.rs`, `Plan`, `fbx.rs`, `Scene<'_>`, `.add_faces`, `.at`, `borrow.rs`, `m_inverse`, `cubes`, `.add_borrowed`, `.fits`, `M4`, `add`, `V3`?**
  _High betweenness centrality (0.106) - this node is a cross-community bridge._
- **Are the 37 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 37 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05517503805175038 - nodes in this community are weakly interconnected._