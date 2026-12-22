# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 76 files · ~259,824 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 180 file(s) not represented in the graph (top: .kimilti 88, .glb 71, .kpr 8)
- WARNING: 180 of 359 files seen (50%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 2047 nodes · 7734 edges · 86 communities (78 shown, 8 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1830 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c777c4e1`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- steps
- render.rs
- animate
- src/beat.rs
- borrow.rs
- README.md
- with
- with
- unpack.rs
- bug.yml
- fbx.rs
- src/beast.rs
- lang.rs
- main.rs
- V3
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- Act
- src/anim.rs
- Prop
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- Q
- .at
- on
- sub
- parse_motion
- act.rs
- .keep_clear
- Kind
- rig.rs
- with
- .play_beast
- Glb
- Plan
- Doing
- m_mul
- Hold
- Ride
- From
- parse
- build.rs
- .clips
- .rise_to_go
- Curve
- Going
- Ease
- tests/anim.rs
- .pose
- stance.rs
- anim/face.rs
- .together_up
- Chan
- Part
- Sight
- gif.rs
- .add_faces
- hold.rs
- site.py
- Doing
- .add_ride
- smooth
- Pivot
- .mesh
- Action
- Node
- Joint
- Part
- lang.rs
- Doing
- .add_shot
- .value
- .barrow_carried
- .at
- Wall
- paddle.rs
- .add_stance
- Contributing to kımıltı

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 216 edges
3. `m_point()` - 202 edges
4. `Glb` - 162 edges
5. `scale()` - 136 edges
6. `M4` - 131 edges
7. `m_mul()` - 121 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `dot()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `run()` --calls--> `animate()`  [INFERRED]
  tests/broken.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (86 total, 8 thin omitted)

### Community 0 - "replay"
Cohesion: 0.23
Nodes (14): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists() (+6 more)

### Community 1 - "steps"
Cohesion: 0.05
Nodes (40): outputs, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+32 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "animate"
Cohesion: 0.11
Nodes (23): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed(), borrowed_clips_keep_their_pose_and_their_feet(), both_face_each_other_whoever_begins() (+15 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.06
Nodes (57): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+49 more)

### Community 5 - "borrow.rs"
Cohesion: 0.16
Nodes (17): along(), Body, corners(), Drive, far_end(), Grasp, Limb, measure() (+9 more)

### Community 6 - "README.md"
Cohesion: 0.10
Nodes (17): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, Checklist, What this changes, A real run, Commands, Install (+9 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 9 - "unpack.rs"
Cohesion: 0.08
Nodes (33): Clip, clip_names(), clips(), Keys, Kin, Four, Two, lend() (+25 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.15
Nodes (17): Around, Change, Dangle, fold(), Heading, parse(), parse_around(), parse_change() (+9 more)

### Community 14 - "main.rs"
Cohesion: 0.06
Nodes (23): turkish(), demo(), Fail, godot_import(), HELP, main(), picture(), pictures() (+15 more)

### Community 15 - "V3"
Cohesion: 0.17
Nodes (23): Feet, plant(), Stay, flat(), mean(), frame_turn(), knee(), flat() (+15 more)

### Community 21 - "example_gifs.py"
Cohesion: 0.23
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Act"
Cohesion: 0.18
Nodes (13): rolls(), bend(), doing(), is_blade(), head_end(), Plan, size(), Plan (+5 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.12
Nodes (49): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), BARROW_BEND (+41 more)

### Community 24 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (33): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+25 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.52
Nodes (4): findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.19
Nodes (5): find(), From, l(), Performer, r()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "Q"
Cohesion: 0.15
Nodes (24): Leg, blend(), back(), turn(), face_rotation(), Plan, around(), laid() (+16 more)

### Community 31 - ".at"
Cohesion: 0.12
Nodes (31): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), bones(), carries_while_walking_and_drinks_while_sitting(), climbs_a_pole_and_slides_down(), climbs_hand_over_hand(), every_move_is_smooth_stays_above_the_floor_and_comes_back(), fbx_files_say_things_in_more_than_one_place() (+23 more)

### Community 32 - "on"
Cohesion: 0.33
Nodes (5): name, on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.12
Nodes (53): m_inverse(), m_point(), sub(), a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend() (+45 more)

### Community 34 - "parse_motion"
Cohesion: 0.21
Nodes (15): Tempo, act_option(), axis(), beats(), is_vec(), need_tempo(), num(), pair() (+7 more)

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.11
Nodes (18): Hitch, Cord, at(), bounds(), Carried, crosses(), Few, Local (+10 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.07
Nodes (49): Plan, back(), DRAWN, DT, Loose, most_of(), named_end(), Plan (+41 more)

### Community 39 - "with"
Cohesion: 0.05
Nodes (47): if, needs, permissions, runs-on, steps, defaults, runs-on, steps (+39 more)

### Community 40 - ".play_beast"
Cohesion: 0.14
Nodes (5): Beast, Drive, furthest(), Leg, Source

### Community 42 - "Plan"
Cohesion: 0.14
Nodes (29): about(), around(), below(), curve(), Local, look(), Made, put() (+21 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 44 - "m_mul"
Cohesion: 0.18
Nodes (10): heading(), Plan, Plan, Size, handle(), Plan, rest_world(), m_dir() (+2 more)

### Community 45 - "Hold"
Cohesion: 0.19
Nodes (3): Hand, Hold, Wrist

### Community 46 - "Ride"
Cohesion: 0.07
Nodes (27): ARROW, through(), along(), DRAWN, LOOSES, NOCKS, REACHES, boat() (+19 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - ".clips"
Cohesion: 0.31
Nodes (3): model(), read(), Scene<'a>

### Community 51 - ".rise_to_go"
Cohesion: 0.25
Nodes (8): around(), ends_low(), heading(), joints(), let_go(), Local, Plan, UP

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (13): FINE, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Going"
Cohesion: 0.24
Nodes (6): Gait, Going, Pace, Gallop, Trot, Walk

### Community 54 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 55 - "tests/anim.rs"
Cohesion: 0.06
Nodes (62): plan(), a_face_of_shapes_blinks_and_talks(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), beast(), BEAST, beast_gaits_have_their_footfalls_and_loop_in_place() (+54 more)

### Community 56 - ".pose"
Cohesion: 0.22
Nodes (4): Arm, Aside, part(), Pose

### Community 57 - "stance.rs"
Cohesion: 0.07
Nodes (50): ease(), Measured, turn_to(), Aim, aim(), arm(), arms(), Butt (+42 more)

### Community 58 - "anim/face.rs"
Cohesion: 0.13
Nodes (11): around(), EYES, FaceNode, Faces, Hand, Morphs, NECK, Now (+3 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Sight"
Cohesion: 0.29
Nodes (6): Gaze, Sight, Around, Node, Point, Way

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.18
Nodes (7): Head, is_eye(), is_jaw(), EyeBone, Plan, Said, Span

### Community 65 - "hold.rs"
Cohesion: 0.12
Nodes (13): End, Flight, KICKED, Pour, TIPPED, PUT, STOPPED, Blade (+5 more)

### Community 66 - "site.py"
Cohesion: 0.24
Nodes (5): code(), lines(), main(), motion(), painted()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".add_ride"
Cohesion: 0.22
Nodes (3): find_node(), Mounted, Plan

### Community 69 - "smooth"
Cohesion: 0.20
Nodes (5): Meet, smooth(), drawer(), OPEN, Swing

### Community 70 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 71 - ".mesh"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 72 - "Action"
Cohesion: 0.24
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 74 - "Joint"
Cohesion: 0.15
Nodes (12): Beast, Build, leg_of(), Pose, Joint, Arm, Forearm, Head (+4 more)

### Community 75 - "Part"
Cohesion: 0.20
Nodes (10): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+2 more)

### Community 76 - "lang.rs"
Cohesion: 0.10
Nodes (30): answer_blows(), ANSWERS, as_beast(), Beast, Go, BELT, Bend, blow() (+22 more)

### Community 77 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 78 - ".add_shot"
Cohesion: 0.14
Nodes (5): Plan, Shot, tips(), Plan, uneven()

### Community 81 - ".barrow_carried"
Cohesion: 0.35
Nodes (4): Barrow, flat(), Plan, tipped()

### Community 82 - ".at"
Cohesion: 0.11
Nodes (14): active(), catmull_rom(), Curve, cut_short(), thin(), goes_low(), Seg, shake() (+6 more)

### Community 84 - "Wall"
Cohesion: 0.13
Nodes (14): along(), EDGE, FOREVER, Hang, Along, Drop, Jump, Stay (+6 more)

### Community 85 - "paddle.rs"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 88 - ".add_stance"
Cohesion: 0.23
Nodes (4): Busy, Plan, Moves, Plan

### Community 96 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

## Knowledge Gaps
- **129 isolated node(s):** `Take`, `Put`, `Throw`, `Open`, `Close` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 452 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `render.rs`, `animate`, `src/beat.rs`, `borrow.rs`, `fbx.rs`, `src/beast.rs`, `lang.rs`, `Act`, `src/anim.rs`, `src/face.rs`, `Performer`, `.crouched`, `Q`, `.at`, `sub`, `parse_motion`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `.play_beast`, `Glb`, `Plan`, `m_mul`, `Hold`, `Ride`, `parse`, `build.rs`, `.clips`, `.rise_to_go`, `Curve`, `Going`, `tests/anim.rs`, `.pose`, `stance.rs`, `anim/face.rs`, `Sight`, `.add_faces`, `hold.rs`, `.add_ride`, `smooth`, `Pivot`, `.mesh`, `Node`, `Joint`, `Part`, `lang.rs`, `.add_shot`, `.barrow_carried`, `.at`, `paddle.rs`?**
  _High betweenness centrality (0.210) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Take`, `Put`, `Throw` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `steps` be split into smaller, more focused modules?**
  _Cohesion score 0.0524390243902439 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `src/beat.rs`, `borrow.rs`, `unpack.rs`, `fbx.rs`, `V3`, `Act`, `src/anim.rs`, `sub`, `.keep_clear`, `rig.rs`, `.play_beast`, `Plan`, `m_mul`, `Ride`, `.clips`, `.rise_to_go`, `tests/anim.rs`, `stance.rs`, `.add_faces`, `.add_ride`, `.mesh`, `Part`, `.add_shot`, `.add_stance`?**
  _High betweenness centrality (0.087) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05555555555555555 - nodes in this community are weakly interconnected._