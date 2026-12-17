# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 55 files · ~161,783 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 83 file(s) not represented in the graph (top: .glb 35, .kimilti 29, .kpr 7)
- WARNING: 83 of 204 files seen (41%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1461 nodes · 5179 edges · 63 communities (56 shown, 7 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1076 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `b76d55cb`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Glb
- sub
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
- m_point
- anim/face.rs
- src/anim.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- Curve
- Joint
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- Build
- Kind
- borrow.rs
- plan_all
- loose.rs
- .add_faces
- fbx.rs
- Plan
- Ease
- eyes_then_head_turn_to_what_is_watched
- Motion
- .at
- parse
- build.rs
- Ride
- find_node
- Action
- clips
- Pivot
- Performer
- AimTarget
- Doing
- Limbs
- Chan
- rig.rs
- gif.rs
- Link

## God Nodes (most connected - your core abstractions)
1. `V3` - 208 edges
2. `sub()` - 124 edges
3. `Glb` - 123 edges
4. `m_point()` - 105 edges
5. `M4` - 90 edges
6. `scale()` - 83 edges
7. `m_mul()` - 70 edges
8. `dot()` - 66 edges
9. `m_inverse()` - 65 edges
10. `animate()` - 65 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `figure_line_names_the_parts_once()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (63 total, 7 thin omitted)

### Community 0 - "Glb"
Cohesion: 0.11
Nodes (12): is_blade(), size(), thing(), BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC (+4 more)

### Community 1 - "sub"
Cohesion: 0.12
Nodes (39): sub(), a_face_of_parts_blinks_talks_and_frowns(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+31 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "unpack.rs"
Cohesion: 0.07
Nodes (36): short(), file_name(), By, All, Corner, Face, Point, Corner (+28 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (50): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+42 more)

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

### Community 11 - "M4"
Cohesion: 0.06
Nodes (70): Leg, along(), back(), furthest(), Body, Drive, frame_turn(), knee() (+62 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.16
Nodes (29): Tempo, act_option(), ANSWERS, axis(), beats(), Bone, Dangle, is_vec() (+21 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_point"
Cohesion: 0.16
Nodes (31): plan(), m_point(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes() (+23 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.09
Nodes (20): around(), EYES, Faces, Gaze, Hand, Head, Morphs, NECK (+12 more)

### Community 24 - "src/anim.rs"
Cohesion: 0.23
Nodes (21): add_performers(), beast_legs(), beast_show(), box_through(), expand_act(), face_partners(), face_wall(), floor_of() (+13 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (32): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (43): animate(), q_angle(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST (+35 more)

### Community 29 - "Curve"
Cohesion: 0.19
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 30 - "Joint"
Cohesion: 0.16
Nodes (11): Beast, leg_of(), Pose, Joint, Arm, Forearm, Head, Neck (+3 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (29): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing, Close (+21 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.07
Nodes (28): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+20 more)

### Community 36 - "Build"
Cohesion: 0.23
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (19): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+11 more)

### Community 38 - "borrow.rs"
Cohesion: 0.07
Nodes (30): Beast, Drive, flat(), Leg, mean(), Source, Clip, clip_names() (+22 more)

### Community 39 - "plan_all"
Cohesion: 0.26
Nodes (14): catmull_rom(), climb_curve(), expand_walk(), goes(), is_climb(), pace_beasts(), pace_climbs(), plan_all() (+6 more)

### Community 40 - "loose.rs"
Cohesion: 0.18
Nodes (11): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, usual() (+3 more)

### Community 41 - ".add_faces"
Cohesion: 0.16
Nodes (12): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+4 more)

### Community 42 - "fbx.rs"
Cohesion: 0.07
Nodes (34): BINARY, BROKEN, by_id(), Bytes, Bytes<'a>, Curve, DEPTH, model() (+26 more)

### Community 43 - "Plan"
Cohesion: 0.21
Nodes (5): add_gaits(), Foot, Plan, Track, uneven()

### Community 44 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 45 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 46 - "Motion"
Cohesion: 0.38
Nodes (9): Act, answer_blows(), bring_partners(), called(), Figure, is_four(), mind_the_saddle(), Motion (+1 more)

### Community 47 - ".at"
Cohesion: 0.15
Nodes (8): active(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve

### Community 48 - "parse"
Cohesion: 0.24
Nodes (12): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), Watch (+4 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.16
Nodes (11): through(), along(), at(), Keys, part(), Phase, Down, Fall (+3 more)

### Community 51 - "find_node"
Cohesion: 0.33
Nodes (5): arm_guards(), expand_beast(), find_node(), layer_acts(), Script

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 53 - "clips"
Cohesion: 0.27
Nodes (11): a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), Clip, clips(), clips_say_how_fast_their_feet_go(), hangs_goes_along_and_comes_down(), pair(), sits_breathes_and_stands_up_as_one() (+3 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Performer"
Cohesion: 0.22
Nodes (6): Arm, Aside, part(), Performer, Pose, about()

### Community 56 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 57 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 59 - "Limbs"
Cohesion: 0.23
Nodes (9): as_beast(), Beast, BeastDoing, Act, Go, join_figures(), Limbs, talk_with_hands() (+1 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "rig.rs"
Cohesion: 0.17
Nodes (31): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), find_among(), find_lender() (+23 more)

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 68 - "Link"
Cohesion: 0.29
Nodes (5): Follow, Body, Foot, Turn, Link

## Knowledge Gaps
- **98 isolated node(s):** `Beast`, `Node`, `Leg`, `Plan`, `Act` (+93 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 320 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `M4` to `Glb`, `sub`, `render.rs`, `unpack.rs`, `src/beat.rs`, `src/beast.rs`, `lang.rs`, `m_point`, `anim/face.rs`, `src/anim.rs`, `src/face.rs`, `tests/anim.rs`, `Curve`, `Joint`, `hold.rs`, `Build`, `Kind`, `borrow.rs`, `plan_all`, `loose.rs`, `.add_faces`, `fbx.rs`, `Plan`, `Motion`, `.at`, `parse`, `Ride`, `find_node`, `Pivot`, `Performer`, `AimTarget`, `Limbs`, `rig.rs`, `Link`?**
  _High betweenness centrality (0.234) - this node is a cross-community bridge._
- **Are the 166 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 166 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Leg` to the rest of the system?**
  _98 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Glb` be split into smaller, more focused modules?**
  _Cohesion score 0.11428571428571428 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `sub`, `render.rs`, `unpack.rs`, `src/beat.rs`, `borrow.rs`, `plan_all`, `.add_faces`, `fbx.rs`, `Plan`, `M4`, `find_node`, `m_point`, `src/anim.rs`, `rig.rs`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `sub` be split into smaller, more focused modules?**
  _Cohesion score 0.11517165005537099 - nodes in this community are weakly interconnected._