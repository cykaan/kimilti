# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~216,649 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 115 file(s) not represented in the graph (top: .glb 51, .kimilti 45, .kpr 7)
- WARNING: 115 of 260 files seen (44%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1790 nodes · 6833 edges · 82 communities (69 shown, 13 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1522 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f40afef7`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Ease
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- Glb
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
- Sight
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- V3
- M4
- .add_stance
- m_dir
- on
- sub
- kımıltı yol haritası
- act.rs
- norm
- Kind
- rig.rs
- Plan
- parse_motion
- .at
- fbx.rs
- .add_shot
- hold.rs
- borrow.rs
- .mesh
- Hold
- parse
- build.rs
- eyes_then_head_turn_to_what_is_watched
- .let_go
- Curve
- Doing
- Pivot
- Measured
- .drawn
- .add_stance
- Q
- lang.rs
- Chan
- Part
- .act
- scale
- Action
- From
- gif.rs
- Doing
- .crouched
- .add_faces
- act_option
- Way
- Action
- Node
- .take
- Part
- cubes
- LookAt
- Prop
- Joint
- .value

## God Nodes (most connected - your core abstractions)
1. `V3` - 270 edges
2. `sub()` - 178 edges
3. `m_point()` - 158 edges
4. `Glb` - 146 edges
5. `scale()` - 121 edges
6. `M4` - 118 edges
7. `m_mul()` - 95 edges
8. `dot()` - 95 edges
9. `m_inverse()` - 94 edges
10. `norm()` - 90 edges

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
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (82 total, 13 thin omitted)

### Community 0 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (15): around(), EYES, FaceNode, Faces, Gaze, Hand, Head, Morphs (+7 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (41): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, Prim, SkinData, u32_at() (+33 more)

### Community 3 - "unpack.rs"
Cohesion: 0.15
Nodes (22): MAX_BYTES, attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (51): files(), Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend() (+43 more)

### Community 5 - "Wall"
Cohesion: 0.06
Nodes (33): through(), along(), fetch(), at(), Keys, part(), Phase, Down (+25 more)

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

### Community 11 - "Glb"
Cohesion: 0.05
Nodes (71): part(), active(), add_gaits(), add_performers(), Aim, AimTarget, Node, Point (+63 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.10
Nodes (17): FEET, FORE, FWD, HIND, L_PAW, LOOSE, N, NECK (+9 more)

### Community 13 - "parse_with"
Cohesion: 0.16
Nodes (21): split_combined(), ANSWERS, Around, BELT, Bone, Change, Dangle, DRAGS (+13 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.16
Nodes (30): plan(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), climb_errors_and_warnings(), close(), cubes(), devam_carries_on_from_the_last_movement() (+22 more)

### Community 23 - "Sight"
Cohesion: 0.40
Nodes (5): Sight, Around, Node, Point, Way

### Community 24 - "Build"
Cohesion: 0.16
Nodes (10): Doing, Act, Going, Gait, Going, Hold, Pace, Gallop (+2 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (36): a_mouth_says_turkish_as_it_is_written(), ASLEEP, babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL (+28 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "V3"
Cohesion: 0.10
Nodes (20): Feet, plant(), Stay, Grasp, Cord, Flight, Spin, Dodge (+12 more)

### Community 29 - "M4"
Cohesion: 0.15
Nodes (16): about(), blend(), Plan, set(), heading(), joints(), Plan, goal_of() (+8 more)

### Community 30 - ".add_stance"
Cohesion: 0.26
Nodes (3): Busy, Moves, Plan

### Community 31 - "m_dir"
Cohesion: 0.24
Nodes (4): heading(), Mounted, Plan, m_dir()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.13
Nodes (32): m_point(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), at_the_wheel_it_shoots_with_one_hand_and_steers_with_the_other(), blows_land_on_the_other_figure() (+24 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (32): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+24 more)

### Community 36 - "norm"
Cohesion: 0.08
Nodes (35): face_rotation(), handle(), Aim, aim(), arms(), Butt, By, Body (+27 more)

### Community 37 - "Kind"
Cohesion: 0.12
Nodes (17): as_beast(), Beast, Go, face_side(), Kind, Act, Beast, Bend (+9 more)

### Community 38 - "rig.rs"
Cohesion: 0.10
Nodes (41): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, what_swings_is_told_by_whole_words() (+33 more)

### Community 39 - "Plan"
Cohesion: 0.14
Nodes (33): around(), below(), curve(), Local, look(), Made, put(), spot() (+25 more)

### Community 40 - "parse_motion"
Cohesion: 0.18
Nodes (19): Tempo, axis(), beats(), is_vec(), Hop, Move, Rotate, Scale (+11 more)

### Community 41 - ".at"
Cohesion: 0.13
Nodes (39): sub(), a_face_of_parts_blinks_talks_and_frowns(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), behind_cover_it_is_out_of_sight_until_it_looks() (+31 more)

### Community 42 - "fbx.rs"
Cohesion: 0.12
Nodes (18): BINARY, BROKEN, Bytes, Curve, DEPTH, file_name(), Moves, NONE (+10 more)

### Community 43 - ".add_shot"
Cohesion: 0.15
Nodes (8): ARROW, DRAWN, LOOSES, NOCKS, Plan, REACHES, Shot, tips()

### Community 44 - "hold.rs"
Cohesion: 0.14
Nodes (11): bend(), doing(), is_blade(), Meet, PUT, Blade, DODGES, TAKE (+3 more)

### Community 45 - "borrow.rs"
Cohesion: 0.06
Nodes (33): along(), back(), Beast, Drive, flat(), furthest(), Leg, Source (+25 more)

### Community 46 - ".mesh"
Cohesion: 0.12
Nodes (14): By, All, Corner, Face, Point, Corner, last(), Layer (+6 more)

### Community 47 - "Hold"
Cohesion: 0.15
Nodes (5): End, Hand, Hold, smooth(), Swing

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.29
Nodes (12): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+4 more)

### Community 52 - "Curve"
Cohesion: 0.16
Nodes (12): FINE, Gait, Hold, Leg, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 53 - "Doing"
Cohesion: 0.18
Nodes (11): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+3 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Measured"
Cohesion: 0.23
Nodes (10): belt(), CHANGE, GRAB, IN, OUT, places(), surface(), THERE (+2 more)

### Community 56 - ".drawn"
Cohesion: 0.27
Nodes (3): Carried, Plan, State

### Community 57 - ".add_stance"
Cohesion: 0.16
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 58 - "Q"
Cohesion: 0.17
Nodes (22): frame_turn(), turn(), around(), laid(), mix(), turn_to(), back(), Rod (+14 more)

### Community 59 - "lang.rs"
Cohesion: 0.23
Nodes (16): find(), answer_blows(), Bend, bring_partners(), called(), drag_along(), Figure, from_the_belt() (+8 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "scale"
Cohesion: 0.11
Nodes (20): Arm, Aside, From, Leg, Performer, Pose, heads(), mean() (+12 more)

### Community 64 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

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

### Community 70 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 71 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 72 - "Action"
Cohesion: 0.20
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.19
Nodes (8): by_id(), model(), Node, parse(), pictures(), read(), Scene, Scene<'a>

### Community 75 - "Part"
Cohesion: 0.20
Nodes (10): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+2 more)

### Community 76 - "cubes"
Cohesion: 0.06
Nodes (45): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST, beast_words_and_errors() (+37 more)

### Community 77 - "LookAt"
Cohesion: 0.50
Nodes (4): Look, LookAt, Node, Point

### Community 79 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 80 - "Joint"
Cohesion: 0.19
Nodes (10): Beast, leg_of(), Joint, Arm, Forearm, Head, Neck, Shin (+2 more)

## Knowledge Gaps
- **126 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+121 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 378 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `Wall`, `Glb`, `parse_with`, `cubes`, `Sight`, `Build`, `src/face.rs`, `M4`, `m_dir`, `sub`, `norm`, `Kind`, `rig.rs`, `Plan`, `parse_motion`, `.at`, `.add_shot`, `hold.rs`, `borrow.rs`, `.mesh`, `Hold`, `parse`, `build.rs`, `.let_go`, `Curve`, `Pivot`, `Measured`, `.add_stance`, `Q`, `lang.rs`, `.act`, `scale`, `.crouched`, `Way`, `Node`, `.take`, `Part`, `cubes`, `LookAt`?**
  _High betweenness centrality (0.199) - this node is a cross-community bridge._
- **Are the 227 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 227 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _126 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11954022988505747 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `cubes`, `V3`, `M4`, `.add_stance`, `m_dir`, `norm`, `rig.rs`, `Plan`, `fbx.rs`, `.add_shot`, `hold.rs`, `borrow.rs`, `.mesh`, `.let_go`, `Measured`, `.add_stance`, `.add_faces`, `Node`, `.take`, `Part`?**
  _High betweenness centrality (0.100) - this node is a cross-community bridge._
- **Are the 34 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 34 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05547785547785548 - nodes in this community are weakly interconnected._