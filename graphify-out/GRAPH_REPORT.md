# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~211,677 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 105 file(s) not represented in the graph (top: .glb 46, .kimilti 40, .kpr 7)
- WARNING: 105 of 245 files seen (43%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1772 nodes · 6756 edges · 83 communities (70 shown, 13 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1501 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f0dd8d54`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- .play
- unpack.rs
- render.rs
- borrow.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- hold.rs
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
- add
- .at
- Node
- plan_all
- .add_faces
- lib.rs
- Prop
- .let_go
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- fbx.rs
- Curve
- Performer
- Pivot
- M4
- Joint
- .add_stance
- .arrow_at
- lang.rs
- Chan
- Part
- Doing
- V3
- Glb
- From
- gif.rs
- Hold
- .crouched
- Ease
- loose.rs
- smooth
- Action
- act_option
- .take
- FaceNode
- cubes
- part
- .total
- BeastDoing
- By
- Link
- Way

## God Nodes (most connected - your core abstractions)
1. `V3` - 269 edges
2. `sub()` - 173 edges
3. `m_point()` - 151 edges
4. `Glb` - 146 edges
5. `scale()` - 121 edges
6. `M4` - 118 edges
7. `m_mul()` - 95 edges
8. `dot()` - 92 edges
9. `m_inverse()` - 90 edges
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

## Communities (83 total, 13 thin omitted)

### Community 0 - ".play"
Cohesion: 0.26
Nodes (8): along(), back(), Body, Drive, Limb, measure(), origin(), pair_up()

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "borrow.rs"
Cohesion: 0.18
Nodes (17): Clip, clip_names(), clips(), corners(), far_end(), files(), Keys, Kin (+9 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.13
Nodes (31): analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE, fft() (+23 more)

### Community 5 - "Wall"
Cohesion: 0.06
Nodes (32): through(), along(), Spin, fetch(), at(), Keys, part(), Phase (+24 more)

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

### Community 11 - "hold.rs"
Cohesion: 0.10
Nodes (15): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, End, Flight (+7 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.15
Nodes (30): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+22 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_dir"
Cohesion: 0.12
Nodes (13): find_node(), bend(), tips(), doing(), is_blade(), Plan, Mounted, Plan (+5 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.10
Nodes (20): around(), EYES, Gaze, Hand, Head, is_eye(), is_jaw(), NECK (+12 more)

### Community 24 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (30): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, free_hand() (+22 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.07
Nodes (43): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST (+35 more)

### Community 29 - "Seg"
Cohesion: 0.13
Nodes (14): Aim, AimTarget, Node, Point, thin(), goes_low(), ends_low(), let_go() (+6 more)

### Community 30 - "skin.rs"
Cohesion: 0.15
Nodes (8): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 31 - ".play_beast"
Cohesion: 0.15
Nodes (7): Beast, Drive, flat(), furthest(), Leg, mean(), Source

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (31): m_point(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), blows_land_on_the_other_figure() (+23 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.07
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - "stance.rs"
Cohesion: 0.07
Nodes (33): ease(), Measured, By, Body, Gun, Hand, Carried, Dies (+25 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (29): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+21 more)

### Community 39 - "Plan"
Cohesion: 0.11
Nodes (34): around(), below(), curve(), Local, look(), Made, put(), spot() (+26 more)

### Community 40 - "add"
Cohesion: 0.26
Nodes (8): Arm, Leg, Pose, shoulders(), euler(), add(), q_axis_angle(), q_mul()

### Community 41 - ".at"
Cohesion: 0.10
Nodes (44): Foot, sub(), a_face_of_parts_blinks_talks_and_frowns(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors() (+36 more)

### Community 42 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 43 - "plan_all"
Cohesion: 0.17
Nodes (40): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+32 more)

### Community 44 - ".add_faces"
Cohesion: 0.19
Nodes (10): JawBone, Plan, script_name(), a_mouth_says_turkish_as_it_is_written(), babble(), blinks(), Face, felt_in() (+2 more)

### Community 45 - "lib.rs"
Cohesion: 0.15
Nodes (18): Report, Song, clips(), convert(), files(), follow_energy(), follow_hits(), grown() (+10 more)

### Community 46 - "Prop"
Cohesion: 0.22
Nodes (9): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text (+1 more)

### Community 48 - "parse"
Cohesion: 0.12
Nodes (21): Doing, Draw, Keep, Reload, Stow, Wear, FaceDoing, Blink (+13 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.26
Nodes (13): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 51 - "fbx.rs"
Cohesion: 0.10
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, NONE (+11 more)

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 53 - "Performer"
Cohesion: 0.18
Nodes (4): From, l(), Performer, r()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "M4"
Cohesion: 0.10
Nodes (32): about(), blend(), Plan, set(), turn(), around(), laid(), mix() (+24 more)

### Community 56 - "Joint"
Cohesion: 0.12
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - ".add_stance"
Cohesion: 0.07
Nodes (18): Busy, Butt, at(), bounds(), Carried, Few, Local, MANY (+10 more)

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

### Community 63 - "V3"
Cohesion: 0.13
Nodes (39): heads(), frame_turn(), Grasp, knee(), face_rotation(), heading(), Dodge, handle() (+31 more)

### Community 64 - "Glb"
Cohesion: 0.18
Nodes (3): Plan, uneven(), Glb

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 68 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 70 - "loose.rs"
Cohesion: 0.11
Nodes (13): Moves, Plan, Played, DRAWN, DT, Loose, most_of(), named_end() (+5 more)

### Community 71 - "smooth"
Cohesion: 0.24
Nodes (4): smooth(), drawer(), OPEN, Swing

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 75 - "FaceNode"
Cohesion: 0.15
Nodes (11): FaceNode, Faces, Morphs, Part, Brow, Eye, EyeBone, Finger (+3 more)

### Community 76 - "cubes"
Cohesion: 0.18
Nodes (23): plan(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), feet_land_on_every_step_of_the_stairs_and_stay_there() (+15 more)

### Community 79 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 80 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 83 - "Link"
Cohesion: 0.33
Nodes (5): Follow, Body, Foot, Turn, Link

### Community 90 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

## Knowledge Gaps
- **124 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+119 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 373 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `.play`, `render.rs`, `borrow.rs`, `Wall`, `hold.rs`, `src/beast.rs`, `parse_with`, `m_dir`, `anim/face.rs`, `Build`, `src/face.rs`, `tests/anim.rs`, `Seg`, `skin.rs`, `.play_beast`, `sub`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `add`, `.at`, `Node`, `plan_all`, `.add_faces`, `lib.rs`, `.let_go`, `parse`, `fbx.rs`, `Curve`, `Performer`, `Pivot`, `M4`, `.add_stance`, `.arrow_at`, `Glb`, `Hold`, `.crouched`, `loose.rs`, `.take`, `FaceNode`, `cubes`, `part`, `BeastDoing`, `Link`, `Way`?**
  _High betweenness centrality (0.234) - this node is a cross-community bridge._
- **Are the 226 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 226 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _124 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.058823529411764705 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `.play`, `unpack.rs`, `render.rs`, `borrow.rs`, `m_dir`, `skin.rs`, `.play_beast`, `stance.rs`, `rig.rs`, `Plan`, `.at`, `Node`, `plan_all`, `.add_faces`, `lib.rs`, `.let_go`, `fbx.rs`, `M4`, `.add_stance`, `V3`, `.take`, `cubes`?**
  _High betweenness centrality (0.101) - this node is a cross-community bridge._
- **Are the 32 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 32 INFERRED edges - model-reasoned connections that need verification._
- **Should `src/beat.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13063063063063063 - nodes in this community are weakly interconnected._