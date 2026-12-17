# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 59 files · ~179,016 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 91 file(s) not represented in the graph (top: .glb 39, .kimilti 33, .kpr 7)
- WARNING: 91 of 220 files seen (41%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1577 nodes · 5919 edges · 72 communities (63 shown, 9 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1260 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ce7b6f8f`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- M4
- unpack.rs
- render.rs
- skin.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- V3
- src/beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- add
- anim/face.rs
- Going
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- bow.rs
- skin.rs
- sub
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- m_point
- Kind
- rig.rs
- arms
- cubes
- Part
- Node
- about
- eyes_then_head_turn_to_what_is_watched
- .clips
- Prop
- Seg
- parse
- build.rs
- Ride
- fbx.rs
- Curve
- BeastDoing
- Pivot
- Performer
- Joint
- Tempo
- Glb
- Motion
- Chan
- .value
- FaceNode
- .act
- .now
- .play_beast
- gif.rs
- Part
- plan
- Way
- act_option
- Action

## God Nodes (most connected - your core abstractions)
1. `V3` - 244 edges
2. `sub()` - 144 edges
3. `Glb` - 136 edges
4. `m_point()` - 121 edges
5. `M4` - 105 edges
6. `scale()` - 101 edges
7. `m_mul()` - 84 edges
8. `Q` - 79 edges
9. `dot()` - 78 edges
10. `add()` - 75 edges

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

## Communities (72 total, 9 thin omitted)

### Community 0 - "M4"
Cohesion: 0.11
Nodes (40): about(), blend(), reach(), frame_turn(), face_rotation(), around(), laid(), mix() (+32 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (43): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+35 more)

### Community 3 - "skin.rs"
Cohesion: 0.28
Nodes (5): file_name(), last(), letters(), Paints, Scene<'_>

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

### Community 11 - "V3"
Cohesion: 0.10
Nodes (23): Leg, Gait, heads(), Stay, tips(), Reach, Cord, Plan (+15 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (21): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+13 more)

### Community 13 - "lang.rs"
Cohesion: 0.18
Nodes (22): ANSWERS, Around, axis(), Bone, Change, Dangle, fold(), Heading (+14 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "add"
Cohesion: 0.19
Nodes (17): along(), back(), Body, Drive, far_end(), Grasp, knee(), Lent (+9 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.12
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 24 - "Going"
Cohesion: 0.14
Nodes (10): Doing, Act, Going, Gait, Going, Hold, Pace, Gallop (+2 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.08
Nodes (42): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor() (+34 more)

### Community 29 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES, tips()

### Community 30 - "skin.rs"
Cohesion: 0.13
Nodes (10): By, All, Corner, Face, Point, Corner, Layer, Part (+2 more)

### Community 31 - "sub"
Cohesion: 0.12
Nodes (39): sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones() (+31 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.07
Nodes (24): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+16 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.07
Nodes (28): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+20 more)

### Community 36 - "m_point"
Cohesion: 0.17
Nodes (25): m_point(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), blows_land_on_the_other_figure(), Clip (+17 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.07
Nodes (45): Moves, Plan, DRAWN, DT, Loose, most_of(), named_end(), Side (+37 more)

### Community 39 - "arms"
Cohesion: 0.11
Nodes (11): Plan, arms(), Busy, Carried, Facing, Ahead, Body, Turning (+3 more)

### Community 40 - "cubes"
Cohesion: 0.27
Nodes (16): bottom_pivot_keeps_the_base_on_the_floor(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), forma_files_take_z_up_offsets(), local_at(), look_keeps_facing_a_point_or_a_moving_node() (+8 more)

### Community 41 - "Part"
Cohesion: 0.18
Nodes (8): Hand, Jaw, JawBone, Plan, script_name(), Span, blinks(), felt_in()

### Community 42 - "Node"
Cohesion: 0.24
Nodes (5): by_id(), Node, parse(), pictures(), Scene

### Community 43 - "about"
Cohesion: 0.11
Nodes (36): around(), below(), curve(), Local, look(), Made, put(), spot() (+28 more)

### Community 44 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+5 more)

### Community 45 - ".clips"
Cohesion: 0.35
Nodes (3): model(), read(), Scene<'a>

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - "Seg"
Cohesion: 0.07
Nodes (26): active(), Clip, clip_names(), clips(), Keys, Kin, Four, Two (+18 more)

### Community 48 - "parse"
Cohesion: 0.15
Nodes (17): shapes(), Face, FaceDoing, Blink, Hand, Mood, Stance, Talk (+9 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.17
Nodes (10): through(), at(), Keys, part(), Phase, Down, Fall, On (+2 more)

### Community 51 - "fbx.rs"
Cohesion: 0.18
Nodes (11): BINARY, BROKEN, Bytes, DEPTH, Moves, NONE, OLD, SECOND (+3 more)

### Community 52 - "Curve"
Cohesion: 0.15
Nodes (15): Curve, Curve, FINE, Gait, Hold, Leg, Level, natural_cycles() (+7 more)

### Community 53 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Performer"
Cohesion: 0.21
Nodes (5): Arm, Aside, part(), Performer, Pose

### Community 56 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 57 - "Tempo"
Cohesion: 0.39
Nodes (8): files(), Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option(), files()

### Community 58 - "Glb"
Cohesion: 0.06
Nodes (69): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), beast_legs() (+61 more)

### Community 59 - "Motion"
Cohesion: 0.23
Nodes (12): find(), answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), join_figures() (+4 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 62 - "FaceNode"
Cohesion: 0.39
Nodes (3): FaceNode, Faces, Morphs

### Community 63 - ".act"
Cohesion: 0.30
Nodes (4): Beast, Build, leg_of(), Pose

### Community 64 - ".now"
Cohesion: 0.32
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 65 - ".play_beast"
Cohesion: 0.15
Nodes (7): Beast, Drive, flat(), furthest(), Leg, mean(), Source

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 68 - "plan"
Cohesion: 0.47
Nodes (6): plan(), climb_errors_and_warnings(), figure_line_names_the_parts_once(), footsteps(), slopes_keep_the_body_upright_and_the_feet_down(), walker()

### Community 69 - "Way"
Cohesion: 0.33
Nodes (5): Way, Bend, Jump, Line, Stay

### Community 72 - "Action"
Cohesion: 0.25
Nodes (3): Action, ACTIONS, STILL

## Knowledge Gaps
- **103 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Leg` (+98 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 323 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `M4`, `render.rs`, `src/beat.rs`, `lang.rs`, `add`, `anim/face.rs`, `Going`, `src/face.rs`, `tests/anim.rs`, `bow.rs`, `skin.rs`, `sub`, `hold.rs`, `m_point`, `Kind`, `rig.rs`, `arms`, `cubes`, `Node`, `about`, `.clips`, `Seg`, `parse`, `build.rs`, `Curve`, `BeastDoing`, `Pivot`, `Performer`, `Glb`, `Motion`, `FaceNode`, `.act`, `.play_beast`, `plan`?**
  _High betweenness centrality (0.197) - this node is a cross-community bridge._
- **Are the 201 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 201 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _103 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `M4` be split into smaller, more focused modules?**
  _Cohesion score 0.11468812877263582 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `M4`, `unpack.rs`, `render.rs`, `skin.rs`, `src/beat.rs`, `V3`, `add`, `skin.rs`, `sub`, `rig.rs`, `arms`, `cubes`, `Part`, `about`, `.clips`, `Seg`, `parse`, `fbx.rs`, `.play_beast`, `plan`?**
  _High betweenness centrality (0.122) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05443371378402107 - nodes in this community are weakly interconnected._