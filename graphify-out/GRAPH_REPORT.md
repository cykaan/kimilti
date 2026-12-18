# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~212,539 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 107 file(s) not represented in the graph (top: .glb 47, .kimilti 41, .kpr 7)
- WARNING: 107 of 248 files seen (43%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1777 nodes · 6756 edges · 91 communities (80 shown, 11 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1502 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a5a957fd`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- rise.rs
- unpack.rs
- render.rs
- unpack.rs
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
- V3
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
- .drawn
- .measure
- face_wall
- hold.rs
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- Joint
- Curve
- .measure
- Pivot
- m_mul
- Doing
- .add_stance
- .add_strike
- lang.rs
- Chan
- Part
- Doing
- Measured
- Glb
- From
- gif.rs
- Doing
- .crouched
- Ease
- loose.rs
- .bake
- Action
- Node
- Mouth
- .add_faces
- cubes
- m_dir
- Plan
- Prop
- borrow.rs
- .clips
- Way
- Link
- .value
- limb
- Sight
- BeastDoing
- AimTarget
- Plan
- Aside

## God Nodes (most connected - your core abstractions)
1. `V3` - 269 edges
2. `sub()` - 174 edges
3. `m_point()` - 152 edges
4. `Glb` - 146 edges
5. `scale()` - 121 edges
6. `M4` - 118 edges
7. `m_mul()` - 95 edges
8. `dot()` - 92 edges
9. `m_inverse()` - 91 edges
10. `norm()` - 87 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/act.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (91 total, 11 thin omitted)

### Community 0 - "rise.rs"
Cohesion: 0.24
Nodes (8): set(), around(), ends_low(), joints(), let_go(), Local, Plan, UP

### Community 1 - "unpack.rs"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (48): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+40 more)

### Community 5 - "Wall"
Cohesion: 0.06
Nodes (31): through(), Spin, at(), Keys, part(), Phase, Down, Fall (+23 more)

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
Cohesion: 0.25
Nodes (9): bend(), doing(), is_blade(), Size, drawer(), handle(), OPEN, thing() (+1 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.12
Nodes (37): Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT, blow() (+29 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_dir"
Cohesion: 0.18
Nodes (7): Plan, Mounted, Plan, heading(), M4, M_ID, m_inverse()

### Community 23 - "anim/face.rs"
Cohesion: 0.13
Nodes (13): around(), EYES, Faces, Gaze, Head, Morphs, NECK, Now (+5 more)

### Community 24 - "Build"
Cohesion: 0.23
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, FIST, FLAT (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (44): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST (+36 more)

### Community 29 - "Seg"
Cohesion: 0.14
Nodes (9): active(), goes_low(), Seg, shake(), Show, Beast, Person, walk_offset() (+1 more)

### Community 30 - ".add_stance"
Cohesion: 0.16
Nodes (9): ease(), Busy, Butt, Carried, Dies, tilt(), Low, out_of_sight() (+1 more)

### Community 31 - "V3"
Cohesion: 0.06
Nodes (81): Arm, Leg, Pose, about(), blend(), Feet, heads(), plant() (+73 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.18
Nodes (32): m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), behind_cover_it_is_out_of_sight_until_it_looks(), blows_land_on_the_other_figure() (+24 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (32): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+24 more)

### Community 36 - "stance.rs"
Cohesion: 0.11
Nodes (15): By, Body, Gun, Hand, EASE, Facing, Ahead, Body (+7 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (28): Face, Bend, face_side(), Kind, Act, Beast, Bend, Face (+20 more)

### Community 38 - "rig.rs"
Cohesion: 0.22
Nodes (23): animal_leg(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS, fingers() (+15 more)

### Community 39 - "Plan"
Cohesion: 0.21
Nodes (18): around(), below(), curve(), Local, look(), Made, put(), spot() (+10 more)

### Community 41 - ".at"
Cohesion: 0.11
Nodes (35): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+27 more)

### Community 42 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 43 - "plan_all"
Cohesion: 0.18
Nodes (34): add_performers(), arm_guards(), beast_legs(), beast_show(), catmull_rom(), climb_curve(), expand_act(), expand_beast() (+26 more)

### Community 44 - ".drawn"
Cohesion: 0.27
Nodes (3): Carried, Plan, State

### Community 45 - ".measure"
Cohesion: 0.15
Nodes (13): corners(), far_end(), Kin, Four, Two, lend(), Lent, origin() (+5 more)

### Community 46 - "face_wall"
Cohesion: 0.42
Nodes (6): box_through(), thin(), face_wall(), local_matrix(), Plan, own_bounds()

### Community 47 - "hold.rs"
Cohesion: 0.07
Nodes (20): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES, End (+12 more)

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
Cohesion: 0.16
Nodes (11): Beast, leg_of(), Pose, Joint, Arm, Forearm, Head, Neck (+3 more)

### Community 52 - "Curve"
Cohesion: 0.20
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 53 - ".measure"
Cohesion: 0.16
Nodes (3): Beast, Drive, Leg

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "m_mul"
Cohesion: 0.42
Nodes (3): Plan, rest_world(), m_mul()

### Community 56 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 57 - ".add_stance"
Cohesion: 0.16
Nodes (11): at(), bounds(), Carried, Few, Local, MANY, Solid, SOON (+3 more)

### Community 58 - ".add_strike"
Cohesion: 0.17
Nodes (5): Plan, Shot, tips(), size(), Plan

### Community 59 - "lang.rs"
Cohesion: 0.25
Nodes (15): find(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+7 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 63 - "Measured"
Cohesion: 0.23
Nodes (10): Measured, CHANGE, GRAB, IN, OUT, places(), surface(), THERE (+2 more)

### Community 64 - "Glb"
Cohesion: 0.11
Nodes (9): is(), BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData (+1 more)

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
Cohesion: 0.17
Nodes (10): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+2 more)

### Community 71 - ".bake"
Cohesion: 0.40
Nodes (3): add_gaits(), Track, uneven()

### Community 72 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 75 - ".add_faces"
Cohesion: 0.12
Nodes (16): is_eye(), is_jaw(), Part, Brow, Eye, EyeBone, Finger, Head (+8 more)

### Community 76 - "cubes"
Cohesion: 0.16
Nodes (30): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+22 more)

### Community 77 - "m_dir"
Cohesion: 0.38
Nodes (5): part(), heading(), Plan, Plan, m_dir()

### Community 78 - "Plan"
Cohesion: 0.23
Nodes (10): between(), Gait, LOOK, moment(), Stay, tips(), measure(), Reach (+2 more)

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "borrow.rs"
Cohesion: 0.22
Nodes (10): along(), Clip, clip_names(), clips(), Drive, files(), Keys, Limb (+2 more)

### Community 81 - ".clips"
Cohesion: 0.31
Nodes (3): model(), read(), Scene<'a>

### Community 82 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 83 - "Link"
Cohesion: 0.33
Nodes (5): Follow, Body, Foot, Turn, Link

### Community 85 - "limb"
Cohesion: 0.47
Nodes (6): end_of(), is_arm(), Limb, limb(), Arm, Leg

### Community 86 - "Sight"
Cohesion: 0.40
Nodes (5): Sight, Around, Node, Point, Way

### Community 87 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 88 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

## Knowledge Gaps
- **125 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Linear` (+120 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 376 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `rise.rs`, `unpack.rs`, `render.rs`, `src/beat.rs`, `Wall`, `Act`, `src/beast.rs`, `parse_with`, `m_dir`, `Build`, `src/face.rs`, `tests/anim.rs`, `Seg`, `.add_stance`, `sub`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `Performer`, `.at`, `fbx.rs`, `plan_all`, `.measure`, `face_wall`, `hold.rs`, `parse`, `build.rs`, `Joint`, `Curve`, `.measure`, `Pivot`, `m_mul`, `.add_stance`, `.add_strike`, `Measured`, `Glb`, `.crouched`, `loose.rs`, `Node`, `.add_faces`, `cubes`, `m_dir`, `Plan`, `borrow.rs`, `.clips`, `Way`, `Link`, `Sight`, `BeastDoing`, `AimTarget`, `Aside`?**
  _High betweenness centrality (0.230) - this node is a cross-community bridge._
- **Are the 226 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 226 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _125 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `unpack.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10873440285204991 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `rise.rs`, `unpack.rs`, `render.rs`, `unpack.rs`, `src/beat.rs`, `Act`, `m_dir`, `.add_stance`, `V3`, `stance.rs`, `rig.rs`, `Plan`, `fbx.rs`, `plan_all`, `.measure`, `face_wall`, `.measure`, `m_mul`, `.add_stance`, `.add_strike`, `Measured`, `.bake`, `.add_faces`, `cubes`, `m_dir`, `Plan`, `borrow.rs`, `.clips`?**
  _High betweenness centrality (0.095) - this node is a cross-community bridge._
- **Are the 32 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 32 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08220211161387632 - nodes in this community are weakly interconnected._