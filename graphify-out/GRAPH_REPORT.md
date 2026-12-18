# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~211,717 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 105 file(s) not represented in the graph (top: .glb 46, .kimilti 40, .kpr 7)
- WARNING: 105 of 245 files seen (43%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1774 nodes · 6738 edges · 78 communities (68 shown, 10 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1484 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5bcd584d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- rise.rs
- unpack.rs
- render.rs
- Wall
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
- m_dir
- anim/face.rs
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- Seg
- .add_stance
- Q
- on
- sub
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- Performer
- .at
- fbx.rs
- plan_all
- .add_faces
- through
- .add_loose
- m_inverse
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- Joint
- Curve
- .channels
- Pivot
- M4
- Joint
- .add_stance
- .add_strike
- lang.rs
- Chan
- Part
- Doing
- V3
- From
- gif.rs
- Doing
- .crouched
- Ease
- loose.rs
- .bake
- Action
- act_option
- Mouth
- Part
- cubes
- .head

## God Nodes (most connected - your core abstractions)
1. `V3` - 269 edges
2. `sub()` - 173 edges
3. `m_point()` - 151 edges
4. `Glb` - 147 edges
5. `scale()` - 121 edges
6. `M4` - 118 edges
7. `m_mul()` - 95 edges
8. `dot()` - 92 edges
9. `m_inverse()` - 90 edges
10. `norm()` - 87 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `cubes()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `Q`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `close()` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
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
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (78 total, 10 thin omitted)

### Community 0 - "rise.rs"
Cohesion: 0.19
Nodes (9): Body, Limb, measure(), around(), ends_low(), joints(), let_go(), Local (+1 more)

### Community 1 - "unpack.rs"
Cohesion: 0.07
Nodes (35): file_name(), By, All, Corner, Face, Point, Corner, last() (+27 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (49): clip_names(), Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend() (+41 more)

### Community 5 - "Wall"
Cohesion: 0.12
Nodes (15): Spin, at(), Keys, part(), Phase, Down, Fall, On (+7 more)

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
Cohesion: 0.14
Nodes (15): bend(), doing(), Flight, is_blade(), Meet, PUT, Size, size() (+7 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "parse_with"
Cohesion: 0.15
Nodes (31): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+23 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_dir"
Cohesion: 0.26
Nodes (4): heading(), Mounted, Plan, m_dir()

### Community 23 - "anim/face.rs"
Cohesion: 0.09
Nodes (21): around(), EYES, FaceNode, Faces, Gaze, Head, is_eye(), is_jaw() (+13 more)

### Community 24 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, felt_in(), FIST, FLAT (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (42): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST (+34 more)

### Community 29 - "Seg"
Cohesion: 0.09
Nodes (17): active(), Aim, AimTarget, Node, Point, catmull_rom(), Curve, thin() (+9 more)

### Community 30 - ".add_stance"
Cohesion: 0.17
Nodes (7): Busy, Butt, Plan, Low, Moves, out_of_sight(), Plan

### Community 31 - "Q"
Cohesion: 0.14
Nodes (25): Leg, along(), back(), flat(), Source, Drive, frame_turn(), pair_up() (+17 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.19
Nodes (30): m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), behind_cover_it_is_out_of_sight_until_it_looks(), blows_land_on_the_other_figure() (+22 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - "stance.rs"
Cohesion: 0.08
Nodes (39): ease(), Grasp, Measured, Aim, aim(), arm(), arms(), By (+31 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (29): as_beast(), Beast, Go, face_side(), Kind, Act, Beast, Bend (+21 more)

### Community 38 - "rig.rs"
Cohesion: 0.05
Nodes (56): Beast, Drive, Leg, Clip, clips(), corners(), far_end(), files() (+48 more)

### Community 39 - "Plan"
Cohesion: 0.12
Nodes (33): about(), around(), below(), curve(), Local, look(), Made, put() (+25 more)

### Community 40 - "Performer"
Cohesion: 0.21
Nodes (4): Arm, Aside, Performer, Pose

### Community 41 - ".at"
Cohesion: 0.11
Nodes (36): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+28 more)

### Community 42 - "fbx.rs"
Cohesion: 0.06
Nodes (36): BINARY, BROKEN, by_id(), Bytes, Bytes<'a>, Curve, DEPTH, is() (+28 more)

### Community 43 - "plan_all"
Cohesion: 0.16
Nodes (40): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), climb_curve(), expand_act() (+32 more)

### Community 44 - ".add_faces"
Cohesion: 0.23
Nodes (4): Hand, Plan, Span, blinks()

### Community 45 - "through"
Cohesion: 0.25
Nodes (7): through(), along(), fetch(), Action, ACTIONS, Key, STILL

### Community 46 - ".add_loose"
Cohesion: 0.44
Nodes (4): most_of(), Plan, Rod, usual()

### Community 47 - "m_inverse"
Cohesion: 0.12
Nodes (9): End, Hand, Hold, Plan, Plan, smooth(), Plan, Swing (+1 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 51 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (12): FINE, Gait, Hold, Level, natural_cycles(), place(), ride(), stairs() (+4 more)

### Community 53 - ".channels"
Cohesion: 0.22
Nodes (3): From, l(), r()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "M4"
Cohesion: 0.15
Nodes (13): set(), Cord, Solid, Plan, Fall, points(), Pose, Skin (+5 more)

### Community 56 - "Joint"
Cohesion: 0.24
Nodes (5): Beast, Doing, Act, Going, leg_of()

### Community 57 - ".add_stance"
Cohesion: 0.12
Nodes (13): at(), bounds(), Carried, Few, Local, MANY, room(), Solid (+5 more)

### Community 58 - ".add_strike"
Cohesion: 0.12
Nodes (11): ARROW, DRAWN, LOOSES, NOCKS, Plan, REACHES, Shot, tips() (+3 more)

### Community 59 - "lang.rs"
Cohesion: 0.20
Nodes (17): find(), answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt() (+9 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 63 - "V3"
Cohesion: 0.11
Nodes (39): heads(), reach(), Stay, furthest(), mean(), knee(), face_rotation(), Dodge (+31 more)

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 70 - "loose.rs"
Cohesion: 0.21
Nodes (8): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, what_swings_is_told_by_whole_words()

### Community 72 - "Action"
Cohesion: 0.22
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "act_option"
Cohesion: 0.40
Nodes (5): act_option(), blow(), pair(), part_struck(), wound()

### Community 74 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 75 - "Part"
Cohesion: 0.18
Nodes (11): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+3 more)

### Community 76 - "cubes"
Cohesion: 0.16
Nodes (29): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+21 more)

## Knowledge Gaps
- **124 isolated node(s):** `Clamp`, `Mirror`, `Repeat`, `Camera`, `Iso` (+119 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 375 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `rise.rs`, `unpack.rs`, `render.rs`, `src/beat.rs`, `Wall`, `Act`, `src/beast.rs`, `parse_with`, `m_dir`, `anim/face.rs`, `Build`, `src/face.rs`, `tests/anim.rs`, `Seg`, `Q`, `sub`, `act.rs`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `Performer`, `.at`, `fbx.rs`, `plan_all`, `through`, `.add_loose`, `m_inverse`, `parse`, `build.rs`, `Curve`, `Pivot`, `M4`, `.add_stance`, `.add_strike`, `lang.rs`, `.crouched`, `loose.rs`, `Part`, `cubes`, `.head`?**
  _High betweenness centrality (0.193) - this node is a cross-community bridge._
- **Are the 226 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 226 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Clamp`, `Mirror`, `Repeat` to the rest of the system?**
  _124 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `unpack.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06610169491525424 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `plan_all` to `rise.rs`, `unpack.rs`, `render.rs`, `src/beat.rs`, `Act`, `m_dir`, `tests/anim.rs`, `.add_stance`, `stance.rs`, `rig.rs`, `Plan`, `fbx.rs`, `.add_faces`, `.add_loose`, `m_inverse`, `M4`, `.add_stance`, `.add_strike`, `V3`, `.add_to`, `.bake`, `Part`, `cubes`, `.head`?**
  _High betweenness centrality (0.121) - this node is a cross-community bridge._
- **Are the 32 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 32 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05794556628621598 - nodes in this community are weakly interconnected._