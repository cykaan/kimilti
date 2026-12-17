# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~207,667 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 103 file(s) not represented in the graph (top: .glb 45, .kimilti 39, .kpr 7)
- WARNING: 103 of 242 files seen (43%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1756 nodes · 6681 edges · 89 communities (79 shown, 10 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1460 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cdb2d1ac`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- M4
- unpack.rs
- render.rs
- borrow.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- .take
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
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- Seg
- skin.rs
- .play_beast
- on
- sub
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- m_inverse
- .at
- Node
- plan_all
- .add_faces
- add_gaits
- Prop
- src/anim.rs
- parse
- build.rs
- .of
- fbx.rs
- Curve
- Performer
- Pivot
- scale
- Joint
- .fits
- Ride
- lang.rs
- Chan
- Part
- .value
- Plan
- Glb
- From
- gif.rs
- .at
- .crouched
- Ease
- loose.rs
- replay
- Action
- Doing
- through
- FaceNode
- animate
- .arrow_at
- Plan
- M4
- By
- .strike
- Phase
- Link
- Mouth
- Doing
- Way
- Part

## God Nodes (most connected - your core abstractions)
1. `V3` - 266 edges
2. `sub()` - 171 edges
3. `m_point()` - 149 edges
4. `Glb` - 144 edges
5. `scale()` - 120 edges
6. `M4` - 118 edges
7. `m_mul()` - 94 edges
8. `dot()` - 90 edges
9. `m_inverse()` - 89 edges
10. `norm()` - 85 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `a_thing_from_the_belt_needs_a_free_hand()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (89 total, 10 thin omitted)

### Community 0 - "M4"
Cohesion: 0.18
Nodes (12): about(), End, Flight, Plan, Pose, Skin, M4, m_decompose() (+4 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (33): halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges(), Pixels (+25 more)

### Community 3 - "borrow.rs"
Cohesion: 0.14
Nodes (22): along(), back(), Body, Clip, clip_names(), clips(), Drive, files() (+14 more)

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

### Community 11 - ".take"
Cohesion: 0.10
Nodes (20): bend(), doing(), is_blade(), Meet, PUT, Size, size(), smooth() (+12 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (23): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+15 more)

### Community 13 - "parse_with"
Cohesion: 0.14
Nodes (34): Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT, Bone (+26 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - ".add_ride"
Cohesion: 0.32
Nodes (3): heading(), Mounted, Plan

### Community 23 - "anim/face.rs"
Cohesion: 0.10
Nodes (18): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+10 more)

### Community 24 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (29): a_blade_lands_where_it_is_aimed_and_stops_there(), a_thing_from_the_belt_needs_a_free_hand(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), both_face_each_other_whoever_begins(), climb_errors_and_warnings(), Clip (+21 more)

### Community 29 - "Seg"
Cohesion: 0.16
Nodes (8): active(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve

### Community 30 - "skin.rs"
Cohesion: 0.15
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 31 - ".play_beast"
Cohesion: 0.13
Nodes (9): Beast, Drive, furthest(), Leg, corners(), far_end(), origin(), pivot() (+1 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.17
Nodes (31): m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), behind_cover_it_is_out_of_sight_until_it_looks(), blows_land_on_the_other_figure() (+23 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - "stance.rs"
Cohesion: 0.09
Nodes (25): Grasp, Aim, aim(), By, Body, Gun, Hand, close() (+17 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (28): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+20 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (28): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+20 more)

### Community 39 - "Plan"
Cohesion: 0.14
Nodes (29): around(), below(), curve(), Local, look(), Made, put(), spot() (+21 more)

### Community 40 - "m_inverse"
Cohesion: 0.14
Nodes (9): part(), Hand, Hold, Plan, Plan, Plan, Plan, m_dir() (+1 more)

### Community 41 - ".at"
Cohesion: 0.13
Nodes (22): aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting(), climbs_hand_over_hand() (+14 more)

### Community 42 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 43 - "plan_all"
Cohesion: 0.26
Nodes (20): add_performers(), beast_legs(), beast_show(), box_through(), expand_act(), expand_beast(), face_partners(), face_wall() (+12 more)

### Community 44 - ".add_faces"
Cohesion: 0.24
Nodes (4): is_eye(), is_jaw(), Plan, thin()

### Community 45 - "add_gaits"
Cohesion: 0.22
Nodes (5): add_gaits(), ends_low(), let_go(), Track, uneven()

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - "src/anim.rs"
Cohesion: 0.14
Nodes (25): Aim, AimTarget, Node, Point, arm_guards(), catmull_rom(), climb_curve(), expand_walk() (+17 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - ".of"
Cohesion: 0.23
Nodes (15): plan(), a_stick_swings_with_the_hand_and_a_ball_flies(), climbs_a_pole_and_slides_down(), gets_over_walls_and_up_onto_them(), hangs_goes_along_and_comes_down(), jumps_for_a_high_edge_and_slides_under_a_low_one(), opens_and_closes_doors_lids_and_levers(), pulls_doors_and_drawers_towards_itself() (+7 more)

### Community 51 - "fbx.rs"
Cohesion: 0.12
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+10 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (12): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+4 more)

### Community 53 - "Performer"
Cohesion: 0.16
Nodes (7): Arm, Aside, From, l(), Performer, Pose, r()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "scale"
Cohesion: 0.13
Nodes (29): Leg, heads(), flat(), mean(), Source, frame_turn(), knee(), face_rotation() (+21 more)

### Community 56 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - ".fits"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 58 - "Ride"
Cohesion: 0.27
Nodes (4): at(), Keys, part(), Ride

### Community 59 - "lang.rs"
Cohesion: 0.15
Nodes (24): find(), free_hand(), Act, answer_blows(), as_beast(), BeastDoing, Act, Go (+16 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "Plan"
Cohesion: 0.14
Nodes (9): Gait, moment(), Plan, tips(), Reach, Cord, Loose, Swung (+1 more)

### Community 64 - "Glb"
Cohesion: 0.12
Nodes (10): is(), BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim (+2 more)

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 68 - ".crouched"
Cohesion: 0.25
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 70 - "loose.rs"
Cohesion: 0.17
Nodes (12): back(), DRAWN, DT, most_of(), named_end(), Side, Solid, SUB (+4 more)

### Community 71 - "replay"
Cohesion: 0.22
Nodes (10): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, faces_feel_what_the_figure_does(), handed(), replay() (+2 more)

### Community 72 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 74 - "through"
Cohesion: 0.22
Nodes (8): ARROW, through(), along(), DRAWN, LOOSES, NOCKS, REACHES, fetch()

### Community 75 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 76 - "animate"
Cohesion: 0.11
Nodes (41): animate(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), build_runs_forma_when_available() (+33 more)

### Community 77 - ".arrow_at"
Cohesion: 0.23
Nodes (3): Plan, Shot, tips()

### Community 78 - "Plan"
Cohesion: 0.36
Nodes (3): Moves, Plan, Played

### Community 79 - "M4"
Cohesion: 0.14
Nodes (31): between(), blend(), Feet, plant(), Stay, around(), laid(), mix() (+23 more)

### Community 80 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 81 - ".strike"
Cohesion: 0.09
Nodes (19): ease(), Busy, Butt, Carried, Dies, CHANGE, GRAB, IN (+11 more)

### Community 82 - "Phase"
Cohesion: 0.29
Nodes (5): Phase, Down, Fall, On, Up

### Community 83 - "Link"
Cohesion: 0.29
Nodes (5): Follow, Body, Foot, Turn, Link

### Community 84 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 88 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 90 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 93 - "Part"
Cohesion: 0.20
Nodes (10): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+2 more)

## Knowledge Gaps
- **121 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+116 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 371 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `M4` to `M4`, `render.rs`, `borrow.rs`, `src/beat.rs`, `.take`, `src/beast.rs`, `parse_with`, `.add_ride`, `anim/face.rs`, `Build`, `src/face.rs`, `tests/anim.rs`, `Seg`, `skin.rs`, `.play_beast`, `sub`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `m_inverse`, `.at`, `Node`, `plan_all`, `.add_faces`, `src/anim.rs`, `parse`, `.of`, `fbx.rs`, `Curve`, `Performer`, `Pivot`, `scale`, `.fits`, `lang.rs`, `Plan`, `Glb`, `.crouched`, `loose.rs`, `through`, `FaceNode`, `animate`, `.arrow_at`, `.strike`, `Link`, `Way`?**
  _High betweenness centrality (0.229) - this node is a cross-community bridge._
- **Are the 223 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 223 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _121 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08484848484848485 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `M4`, `unpack.rs`, `render.rs`, `borrow.rs`, `src/beat.rs`, `.take`, `.add_ride`, `skin.rs`, `.play_beast`, `sub`, `stance.rs`, `rig.rs`, `Plan`, `m_inverse`, `Node`, `plan_all`, `.add_faces`, `add_gaits`, `src/anim.rs`, `.of`, `fbx.rs`, `scale`, `.fits`, `animate`, `.arrow_at`, `M4`, `.strike`, `Part`?**
  _High betweenness centrality (0.097) - this node is a cross-community bridge._
- **Are the 31 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 31 INFERRED edges - model-reasoned connections that need verification._
- **Should `borrow.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13725490196078433 - nodes in this community are weakly interconnected._