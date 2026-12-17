# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 54 files · ~156,333 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 81 file(s) not represented in the graph (top: .glb 34, .kimilti 28, .kpr 7)
- WARNING: 81 of 200 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1419 nodes · 4975 edges · 73 communities (63 shown, 10 thin omitted)
- Extraction: 80% EXTRACTED · 20% INFERRED · 0% AMBIGUOUS · INFERRED: 1011 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `764db737`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Glb
- tests/anim.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- V3
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- Curve
- anim/face.rs
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- sub
- gif.rs
- Joint
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- loose.rs
- Kind
- Performer
- Q
- Prop
- .add_faces
- Node
- fbx.rs
- animate
- borrow.rs
- Motion
- Seg
- parse
- build.rs
- Ride
- M4
- Action
- through
- Pivot
- Way
- eyes_then_head_turn_to_what_is_watched
- lib.rs
- m_point
- Follow
- Chan
- rig.rs
- .swept
- plan
- Phase
- .value
- .total
- m_decompose
- .clips
- Doing
- bow.rs
- Tempo
- Sight

## God Nodes (most connected - your core abstractions)
1. `V3` - 197 edges
2. `Glb` - 118 edges
3. `sub()` - 117 edges
4. `m_point()` - 99 edges
5. `M4` - 85 edges
6. `scale()` - 78 edges
7. `m_mul()` - 69 edges
8. `animate()` - 64 edges
9. `Q` - 62 edges
10. `dot()` - 62 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (73 total, 10 thin omitted)

### Community 0 - "Glb"
Cohesion: 0.07
Nodes (65): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), beast_legs() (+57 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.09
Nodes (21): BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), build_runs_forma_when_available(), FEET, FIGURE, figure(), HOOF, jumps_for_a_high_edge_and_slides_under_a_low_one() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "unpack.rs"
Cohesion: 0.16
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

### Community 5 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 6 - "README.md"
Cohesion: 0.12
Nodes (14): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, Checklist, What this changes, A real run, Commands, Install (+6 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "V3"
Cohesion: 0.19
Nodes (26): Leg, frame_turn(), knee(), origin(), face_rotation(), Dodge, handle(), Hinge (+18 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.20
Nodes (14): act_option(), axis(), Dangle, is_vec(), num(), pair(), parse(), parse_dangle() (+6 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Curve"
Cohesion: 0.19
Nodes (12): Curve, FINE, Gait, Hold, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.13
Nodes (13): EYES, Faces, Gaze, Hand, Head, Morphs, NECK, Now (+5 more)

### Community 24 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (32): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "sub"
Cohesion: 0.11
Nodes (39): sub(), a_face_of_parts_blinks_talks_and_frowns(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+31 more)

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.09
Nodes (16): Cord, End, Flight, Hand, Hold, Meet, PUT, smooth() (+8 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "loose.rs"
Cohesion: 0.20
Nodes (10): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, usual() (+2 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (25): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+17 more)

### Community 38 - "Performer"
Cohesion: 0.23
Nodes (5): Arm, Aside, part(), Performer, Pose

### Community 39 - "Q"
Cohesion: 0.11
Nodes (18): active(), back(), ease(), turn(), FaceNode, back(), Rod, Solid (+10 more)

### Community 40 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 41 - ".add_faces"
Cohesion: 0.14
Nodes (16): around(), Part, Brow, Eye, EyeBone, Finger, Head, Jaw (+8 more)

### Community 42 - "Node"
Cohesion: 0.21
Nodes (6): by_id(), Node, NONE, parse(), Placing, Scene

### Community 43 - "fbx.rs"
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, OLD, pictures() (+9 more)

### Community 44 - "animate"
Cohesion: 0.13
Nodes (33): animate(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), bottom_pivot_keeps_the_base_on_the_floor(), camera_view_preview(), clips_become_separate_animations(), clips_come_out_of_fbx_files() (+25 more)

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (31): along(), Body, Clip, clip_names(), clips(), Drive, files(), Keys (+23 more)

### Community 46 - "Motion"
Cohesion: 0.16
Nodes (22): answer_blows(), ANSWERS, as_beast(), Beast, BeastDoing, Act, Go, Bend (+14 more)

### Community 47 - "Seg"
Cohesion: 0.11
Nodes (16): Seg, shake(), Show, Beast, Person, walk_offset(), Ease, Bounce (+8 more)

### Community 48 - "parse"
Cohesion: 0.22
Nodes (13): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+5 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 51 - "M4"
Cohesion: 0.21
Nodes (10): about(), worlds(), most_of(), Pose, place(), Skin, M4, m_mul() (+2 more)

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 53 - "through"
Cohesion: 0.83
Nodes (3): through(), at(), Keys

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 56 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.31
Nodes (11): body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed(), replay(), rigged() (+3 more)

### Community 57 - "lib.rs"
Cohesion: 0.15
Nodes (19): Report, Song, is(), clips(), convert(), files(), follow_energy(), follow_hits() (+11 more)

### Community 58 - "m_point"
Cohesion: 0.15
Nodes (25): m_point(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), animal(), armed(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear() (+17 more)

### Community 59 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "rig.rs"
Cohesion: 0.21
Nodes (20): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find_among(), find_lender(), FINGERS (+12 more)

### Community 62 - ".swept"
Cohesion: 0.22
Nodes (4): heading(), Plan, Mounted, Plan

### Community 63 - "plan"
Cohesion: 0.38
Nodes (7): plan(), climb_errors_and_warnings(), figure_line_names_the_parts_once(), footsteps(), opens_and_closes_doors_lids_and_levers(), slopes_keep_the_body_upright_and_the_feet_down(), walker()

### Community 64 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 67 - "m_decompose"
Cohesion: 0.26
Nodes (8): around(), laid(), Shot, mix(), turn_to(), m_decompose(), mul(), q_norm()

### Community 68 - ".clips"
Cohesion: 0.40
Nodes (3): model(), read(), Scene<'a>

### Community 69 - "Doing"
Cohesion: 0.22
Nodes (9): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+1 more)

### Community 70 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES, tips()

### Community 71 - "Tempo"
Cohesion: 0.60
Nodes (6): Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option()

### Community 72 - "Sight"
Cohesion: 0.40
Nodes (5): Sight, Around, Node, Point, Way

## Knowledge Gaps
- **98 isolated node(s):** `Int`, `Stay`, `Jump`, `Line`, `Corner` (+93 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 316 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Glb`, `tests/anim.rs`, `render.rs`, `beast.rs`, `lang.rs`, `Curve`, `anim/face.rs`, `Build`, `src/face.rs`, `sub`, `hold.rs`, `loose.rs`, `Kind`, `Performer`, `Q`, `.add_faces`, `Node`, `animate`, `borrow.rs`, `Motion`, `Seg`, `parse`, `build.rs`, `M4`, `Pivot`, `lib.rs`, `m_point`, `rig.rs`, `.swept`, `plan`, `m_decompose`, `.clips`, `bow.rs`, `Sight`?**
  _High betweenness centrality (0.208) - this node is a cross-community bridge._
- **Are the 155 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 155 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Int`, `Stay`, `Jump` to the rest of the system?**
  _98 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Glb` be split into smaller, more focused modules?**
  _Cohesion score 0.07019354838709678 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `m_decompose`, `.clips`, `unpack.rs`, `Q`, `.add_faces`, `V3`, `fbx.rs`, `borrow.rs`, `animate`, `Motion`, `lib.rs`, `sub`, `rig.rs`, `plan`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Are the 28 inferred relationships involving `Glb` (e.g. with `.add_faces()` and `.can()`) actually correct?**
  _`Glb` has 28 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08735632183908046 - nodes in this community are weakly interconnected._