# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 63 files · ~199,245 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 97 file(s) not represented in the graph (top: .glb 42, .kimilti 36, .kpr 7)
- WARNING: 97 of 233 files seen (42%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1725 nodes · 6454 edges · 86 communities (75 shown, 11 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1351 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f2c4fbdd`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- .swing_all
- unpack.rs
- render.rs
- borrow.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- Act
- src/beast.rs
- parse_with
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- .add_ride
- anim/face.rs
- Going
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- loose.rs
- skin.rs
- .play_beast
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- m_mul
- Action
- Node
- src/anim.rs
- Face
- .meet
- Prop
- Tempo
- parse
- build.rs
- Ride
- fbx.rs
- Curve
- Q
- Pivot
- V3
- Joint
- .fits
- .add_shot
- lang.rs
- Chan
- Part
- .value
- BeastDoing
- From
- gif.rs
- .add_faces
- .crouched
- .at
- .at
- Follow
- Action
- Doing
- Mouth
- Performer
- cubes
- bow.rs
- sub
- m_trs
- replay
- .add_stance
- gear.rs
- limb
- .bake
- act_option

## God Nodes (most connected - your core abstractions)
1. `V3` - 264 edges
2. `sub()` - 163 edges
3. `Glb` - 143 edges
4. `m_point()` - 142 edges
5. `scale()` - 115 edges
6. `M4` - 114 edges
7. `m_mul()` - 89 edges
8. `dot()` - 86 edges
9. `add()` - 85 edges
10. `m_inverse()` - 84 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `clips_go_every_way_facing_ahead()` --calls--> `square()`  [INFERRED]
  tests/anim.rs → src/anim/stance.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (86 total, 11 thin omitted)

### Community 0 - ".swing_all"
Cohesion: 0.36
Nodes (6): local_matrix(), most_of(), Plan, Rod, Solid, usual()

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "borrow.rs"
Cohesion: 0.13
Nodes (22): along(), Body, Clip, clip_names(), clips(), corners(), Drive, far_end() (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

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

### Community 11 - "Act"
Cohesion: 0.12
Nodes (18): bend(), Doing, Close, doing(), Meet, Open, Put, Shoot (+10 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (19): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+11 more)

### Community 13 - "parse_with"
Cohesion: 0.20
Nodes (16): Around, axis(), Change, fold(), Heading, is_vec(), num(), parse_around() (+8 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 23 - "anim/face.rs"
Cohesion: 0.09
Nodes (19): around(), EYES, Faces, Gaze, Hand, Head, Morphs, NECK (+11 more)

### Community 24 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (42): animate(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins() (+34 more)

### Community 29 - "loose.rs"
Cohesion: 0.19
Nodes (9): back(), DRAWN, DT, Loose, named_end(), Side, SUB, Swung (+1 more)

### Community 30 - "skin.rs"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 31 - ".play_beast"
Cohesion: 0.15
Nodes (3): Beast, Drive, Leg

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.10
Nodes (13): End, Flight, Hand, Hold, Meet, PUT, smooth(), Blade (+5 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - "stance.rs"
Cohesion: 0.09
Nodes (33): ease(), Grasp, Aim, aim(), arms(), Busy, By, Body (+25 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (27): is_eye(), is_jaw(), Limbs, animal_leg(), FEET, find(), find_among(), find_lender() (+19 more)

### Community 39 - "Plan"
Cohesion: 0.14
Nodes (31): around(), below(), curve(), Local, look(), Made, put(), spot() (+23 more)

### Community 40 - "m_mul"
Cohesion: 0.19
Nodes (12): about(), Plan, heading(), Plan, Plan, rest_world(), Pose, M4 (+4 more)

### Community 41 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 42 - "Node"
Cohesion: 0.16
Nodes (8): by_id(), model(), Node, NONE, parse(), pictures(), read(), Scene<'a>

### Community 43 - "src/anim.rs"
Cohesion: 0.13
Nodes (45): find(), add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom() (+37 more)

### Community 44 - "Face"
Cohesion: 0.22
Nodes (9): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+1 more)

### Community 45 - ".meet"
Cohesion: 0.31
Nodes (3): Moves, Plan, Played

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - "Tempo"
Cohesion: 0.60
Nodes (6): Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option()

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.16
Nodes (10): through(), at(), Keys, part(), Phase, Down, Fall, On (+2 more)

### Community 51 - "fbx.rs"
Cohesion: 0.11
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, OLD (+11 more)

### Community 52 - "Curve"
Cohesion: 0.20
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Q"
Cohesion: 0.17
Nodes (14): Leg, back(), flat(), mean(), Source, frame_turn(), FaceNode, euler() (+6 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "V3"
Cohesion: 0.14
Nodes (34): heads(), reach(), Stay, furthest(), knee(), face_rotation(), around(), laid() (+26 more)

### Community 56 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - ".fits"
Cohesion: 0.12
Nodes (13): bounds(), Carried, crosses(), Few, Local, MANY, Solid, SOON (+5 more)

### Community 58 - ".add_shot"
Cohesion: 0.18
Nodes (6): Plan, Shot, tips(), size(), Plan, Motion

### Community 59 - "lang.rs"
Cohesion: 0.15
Nodes (19): answer_blows(), ANSWERS, Bend, blow(), Bone, bring_partners(), called(), Dangle (+11 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".add_faces"
Cohesion: 0.23
Nodes (5): part(), Plan, script_name(), Span, Face

### Community 68 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - ".at"
Cohesion: 0.08
Nodes (23): active(), Aim, AimTarget, Node, Point, goes_low(), Seg, shake() (+15 more)

### Community 70 - ".at"
Cohesion: 0.11
Nodes (36): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+28 more)

### Community 71 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 74 - "Mouth"
Cohesion: 0.60
Nodes (5): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech(), talk_with_hands()

### Community 75 - "Performer"
Cohesion: 0.16
Nodes (7): Arm, Aside, From, l(), Performer, Pose, r()

### Community 76 - "cubes"
Cohesion: 0.16
Nodes (29): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+21 more)

### Community 77 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 78 - "sub"
Cohesion: 0.18
Nodes (29): points(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does() (+21 more)

### Community 79 - "m_trs"
Cohesion: 0.17
Nodes (14): blend(), Feet, plant(), turn(), mix(), around(), Plan, mix() (+6 more)

### Community 80 - "replay"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 81 - ".add_stance"
Cohesion: 0.24
Nodes (3): Plan, Moves, Plan

### Community 82 - "gear.rs"
Cohesion: 0.20
Nodes (8): CHANGE, fetch(), GRAB, IN, OUT, THERE, tilt(), Worn

### Community 83 - "limb"
Cohesion: 0.47
Nodes (6): end_of(), is_arm(), Limb, limb(), Arm, Leg

### Community 85 - "act_option"
Cohesion: 0.50
Nodes (3): act_option(), pair(), usual_answer()

## Knowledge Gaps
- **119 isolated node(s):** `Plan`, `Body`, `Turning`, `Ahead`, `Body` (+114 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 370 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `.swing_all`, `render.rs`, `borrow.rs`, `src/beat.rs`, `Act`, `src/beast.rs`, `parse_with`, `.add_ride`, `anim/face.rs`, `Going`, `src/face.rs`, `tests/anim.rs`, `loose.rs`, `skin.rs`, `.play_beast`, `hold.rs`, `act.rs`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `m_mul`, `Node`, `src/anim.rs`, `parse`, `fbx.rs`, `Curve`, `Q`, `Pivot`, `.fits`, `.add_shot`, `lang.rs`, `BeastDoing`, `.add_faces`, `.crouched`, `.at`, `.at`, `Performer`, `cubes`, `bow.rs`, `sub`, `m_trs`, `gear.rs`?**
  _High betweenness centrality (0.241) - this node is a cross-community bridge._
- **Are the 221 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 221 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Plan`, `Body`, `Turning` to the rest of the system?**
  _119 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05662862159789289 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `.swing_all`, `unpack.rs`, `render.rs`, `borrow.rs`, `src/beat.rs`, `Act`, `.add_ride`, `skin.rs`, `.play_beast`, `stance.rs`, `rig.rs`, `Plan`, `m_mul`, `Node`, `fbx.rs`, `V3`, `.fits`, `.add_shot`, `.add_to`, `.add_faces`, `cubes`, `sub`, `m_trs`, `.add_stance`, `gear.rs`, `.bake`?**
  _High betweenness centrality (0.100) - this node is a cross-community bridge._
- **Are the 29 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 29 INFERRED edges - model-reasoned connections that need verification._
- **Should `borrow.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13445378151260504 - nodes in this community are weakly interconnected._