# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 61 files · ~193,553 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 97 file(s) not represented in the graph (top: .glb 42, .kimilti 36, .kpr 7)
- WARNING: 97 of 231 files seen (42%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1678 nodes · 6267 edges · 79 communities (68 shown, 11 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1333 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `54d2f3db`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Q
- unpack.rs
- render.rs
- borrow.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- .add_stance
- src/beast.rs
- parse_with
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- sub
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
- Ease
- Kind
- rig.rs
- V3
- m_inverse
- M4
- Node
- src/anim.rs
- find_node
- cubes
- Prop
- stance.rs
- parse
- build.rs
- Ride
- fbx.rs
- Curve
- .follow_with_eyes
- Pivot
- scale
- Joint
- m_point
- Act
- lang.rs
- Chan
- Part
- .value
- BeastDoing
- Glb
- From
- gif.rs
- .head
- .crouched
- .at
- replay
- Follow
- Action
- fold
- Action
- Phase
- Way
- through
- .trunk

## God Nodes (most connected - your core abstractions)
1. `V3` - 255 edges
2. `sub()` - 155 edges
3. `Glb` - 140 edges
4. `m_point()` - 133 edges
5. `M4` - 109 edges
6. `scale()` - 108 edges
7. `m_mul()` - 86 edges
8. `dot()` - 84 edges
9. `add()` - 83 edges
10. `Q` - 81 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `models_come_out_of_fbx_files()` --calls--> `part()`  [INFERRED]
  tests/anim.rs → src/act.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (79 total, 11 thin omitted)

### Community 0 - "Q"
Cohesion: 0.11
Nodes (27): blend(), along(), back(), Body, Drive, frame_turn(), pair_up(), turn() (+19 more)

### Community 1 - "unpack.rs"
Cohesion: 0.16
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "borrow.rs"
Cohesion: 0.06
Nodes (27): Drive, furthest(), Leg, Clip, clip_names(), clips(), corners(), far_end() (+19 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (47): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+39 more)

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

### Community 11 - ".add_stance"
Cohesion: 0.13
Nodes (8): Show, Beast, Person, Busy, Plan, Low, Moves, Plan

### Community 12 - "src/beast.rs"
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "parse_with"
Cohesion: 0.20
Nodes (17): Tempo, axis(), beats(), Change, is_vec(), need_tempo(), num(), parse() (+9 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "sub"
Cohesion: 0.11
Nodes (42): sub(), a_face_of_parts_blinks_talks_and_frowns(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_weapon_stays_up_whatever_the_rest_does(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors() (+34 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.09
Nodes (21): around(), EYES, Faces, Gaze, Head, is_eye(), is_jaw(), Morphs (+13 more)

### Community 24 - "Going"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (33): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+25 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (45): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor() (+37 more)

### Community 29 - "loose.rs"
Cohesion: 0.20
Nodes (9): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, usual() (+1 more)

### Community 30 - "skin.rs"
Cohesion: 0.10
Nodes (16): file_name(), Scene, By, All, Corner, Face, Point, Corner (+8 more)

### Community 31 - ".play_beast"
Cohesion: 0.29
Nodes (5): Beast, flat(), mean(), Source, turn_to()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (28): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing, Close (+20 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (32): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+24 more)

### Community 36 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.17
Nodes (32): Limbs, skeleton(), animal_leg(), end_of(), FEET, find(), find_among(), find_lender() (+24 more)

### Community 39 - "V3"
Cohesion: 0.11
Nodes (36): around(), below(), curve(), Local, look(), Made, put(), spot() (+28 more)

### Community 40 - "m_inverse"
Cohesion: 0.16
Nodes (17): around(), laid(), heading(), Plan, Plan, Dodge, drawer(), handle() (+9 more)

### Community 41 - "M4"
Cohesion: 0.15
Nodes (14): about(), worlds(), Shot, Mounted, Solid, Fall, Pose, place() (+6 more)

### Community 42 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 43 - "src/anim.rs"
Cohesion: 0.20
Nodes (23): Aim, AimTarget, Node, Point, arm_guards(), catmull_rom(), climb_curve(), expand_beast() (+15 more)

### Community 44 - "find_node"
Cohesion: 0.25
Nodes (19): add_performers(), beast_legs(), beast_show(), box_through(), expand_act(), face_partners(), face_wall(), find_node() (+11 more)

### Community 45 - "cubes"
Cohesion: 0.20
Nodes (22): plan(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), feet_land_on_every_step_of_the_stairs_and_stay_there() (+14 more)

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - "stance.rs"
Cohesion: 0.07
Nodes (35): Grasp, Aim, aim(), arm(), By, Body, Gun, Hand (+27 more)

### Community 48 - "parse"
Cohesion: 0.12
Nodes (21): Doing, Draw, Keep, Reload, Stow, Wear, FaceDoing, Blink (+13 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 51 - "fbx.rs"
Cohesion: 0.10
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+10 more)

### Community 52 - "Curve"
Cohesion: 0.20
Nodes (12): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+4 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "scale"
Cohesion: 0.13
Nodes (19): Arm, Aside, Leg, part(), Performer, Pose, heads(), corners() (+11 more)

### Community 56 - "Joint"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - "m_point"
Cohesion: 0.18
Nodes (23): m_point(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), blows_land_on_the_other_figure(), Clip, clips() (+15 more)

### Community 58 - "Act"
Cohesion: 0.12
Nodes (14): bend(), Plan, tips(), doing(), is_blade(), Plan, Size, size() (+6 more)

### Community 59 - "lang.rs"
Cohesion: 0.16
Nodes (19): find(), act_option(), answer_blows(), ANSWERS, Bend, blow(), Bone, bring_partners() (+11 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 64 - "Glb"
Cohesion: 0.16
Nodes (4): add_gaits(), Track, uneven(), Glb

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".head"
Cohesion: 0.11
Nodes (16): Hand, Part, Brow, Eye, EyeBone, Finger, Head, Jaw (+8 more)

### Community 68 - ".crouched"
Cohesion: 0.25
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - ".at"
Cohesion: 0.22
Nodes (5): active(), Seg, shake(), walk_offset(), Curve

### Community 70 - "replay"
Cohesion: 0.23
Nodes (14): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+6 more)

### Community 71 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 72 - "Action"
Cohesion: 0.23
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "fold"
Cohesion: 0.19
Nodes (11): split_combined(), Around, Dangle, fold(), Heading, parse_around(), parse_dangle(), parse_heading() (+3 more)

### Community 74 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 75 - "Phase"
Cohesion: 0.29
Nodes (5): Phase, Down, Fall, On, Up

### Community 76 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 77 - "through"
Cohesion: 0.47
Nodes (5): through(), along(), fetch(), at(), Keys

## Knowledge Gaps
- **118 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+113 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 360 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Q`, `render.rs`, `borrow.rs`, `src/beat.rs`, `src/beast.rs`, `parse_with`, `sub`, `anim/face.rs`, `Going`, `src/face.rs`, `tests/anim.rs`, `loose.rs`, `skin.rs`, `.play_beast`, `hold.rs`, `Kind`, `rig.rs`, `m_inverse`, `M4`, `Node`, `src/anim.rs`, `find_node`, `cubes`, `stance.rs`, `parse`, `build.rs`, `Curve`, `.follow_with_eyes`, `Pivot`, `scale`, `m_point`, `Act`, `lang.rs`, `BeastDoing`, `.head`, `.crouched`, `.at`, `fold`, `through`, `.trunk`?**
  _High betweenness centrality (0.192) - this node is a cross-community bridge._
- **Are the 212 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 212 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _118 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Q` be split into smaller, more focused modules?**
  _Cohesion score 0.11020408163265306 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `Q`, `unpack.rs`, `render.rs`, `borrow.rs`, `src/beat.rs`, `.add_stance`, `sub`, `anim/face.rs`, `loose.rs`, `skin.rs`, `rig.rs`, `V3`, `m_inverse`, `M4`, `Node`, `src/anim.rs`, `find_node`, `cubes`, `stance.rs`, `fbx.rs`, `scale`, `Act`, `.head`?**
  _High betweenness centrality (0.110) - this node is a cross-community bridge._
- **Are the 26 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 26 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05755693581780538 - nodes in this community are weakly interconnected._