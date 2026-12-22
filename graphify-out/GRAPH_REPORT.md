# Graph Report - kimilti  (2026-12-22)

## Corpus Check
- 73 files · ~257,874 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 156 file(s) not represented in the graph (top: .glb 71, .kimilti 64, .kpr 8)
- WARNING: 156 of 332 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1993 nodes · 7651 edges · 91 communities (79 shown, 12 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1858 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a8617b1d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- Sight
- render.rs
- tests/anim.rs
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
- add
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- m_dir
- src/anim.rs
- Prop
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- .crouched
- scale
- .at
- on
- clips
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- with
- m_point
- Glb
- Plan
- Doing
- m_mul
- Scene<'_>
- Ride
- From
- parse
- build.rs
- FaceNode
- Action
- Curve
- Going
- .take
- V3
- Measured
- stance.rs
- anim/face.rs
- act_option
- Chan
- Part
- Pace
- gif.rs
- .add_faces
- hold.rs
- Ease
- Doing
- .add_ride
- Hold
- Pivot
- .mesh
- Action
- Node
- Joint
- Part
- Motion
- Way
- .arrow_at
- .value
- .total
- M4
- .at
- .bake
- .play
- paddle.rs
- .add_hitches
- Doing
- BeastDoing
- AimTarget
- Mouth

## God Nodes (most connected - your core abstractions)
1. `V3` - 288 edges
2. `sub()` - 216 edges
3. `m_point()` - 202 edges
4. `Glb` - 159 edges
5. `scale()` - 135 edges
6. `M4` - 132 edges
7. `m_mul()` - 121 edges
8. `m_inverse()` - 120 edges
9. `norm()` - 115 edges
10. `dot()` - 113 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `run()` --calls--> `animate()`  [INFERRED]
  tests/broken.rs → src/lib.rs
- `a_move_over_standing_about_is_no_mistake()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs
- `the_demo_runs_without_a_warning()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs
- `the_page_holds_everything_itself()` --calls--> `animate()`  [INFERRED]
  tests/start.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (91 total, 12 thin omitted)

### Community 0 - "replay"
Cohesion: 0.24
Nodes (12): a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, fingers_close_round_things_and_into_fists(), handed(), replay() (+4 more)

### Community 1 - "Sight"
Cohesion: 0.40
Nodes (5): Sight, Around, Node, Point, Way

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (43): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+35 more)

### Community 3 - "tests/anim.rs"
Cohesion: 0.07
Nodes (72): plan(), animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), a_mistyped_word_is_answered_with_the_one_that_was_meant(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), armed() (+64 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.06
Nodes (57): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+49 more)

### Community 5 - "borrow.rs"
Cohesion: 0.16
Nodes (18): Clip, clip_names(), clips(), corners(), far_end(), files(), Keys, Kin (+10 more)

### Community 6 - "README.md"
Cohesion: 0.09
Nodes (20): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes, Kredi / Credit, kımıltı — rehber / full guide (+12 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 9 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "fbx.rs"
Cohesion: 0.20
Nodes (10): BINARY, BROKEN, Bytes, DEPTH, Moves, OLD, SECOND, Span (+2 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "lang.rs"
Cohesion: 0.11
Nodes (36): Tempo, ANSWERS, Around, axis(), beats(), BELT, Bone, Change (+28 more)

### Community 14 - "main.rs"
Cohesion: 0.06
Nodes (22): Carried, State, turkish(), demo(), Fail, godot_import(), HELP, main() (+14 more)

### Community 15 - "add"
Cohesion: 0.22
Nodes (6): Arm, Aside, Leg, part(), Performer, Pose

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_dir"
Cohesion: 0.13
Nodes (17): find_node(), Plan, bend(), tips(), doing(), is_blade(), Plan, Plan (+9 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.13
Nodes (46): add_gaits(), add_performers(), arm_guards(), BARROW_BEND, beast_legs(), beast_show(), box_through(), catmull_rom() (+38 more)

### Community 24 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.14
Nodes (4): find(), From, l(), r()

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "scale"
Cohesion: 0.12
Nodes (30): frame_turn(), face_rotation(), turn_to(), back(), Rod, Solid, Aim, aim() (+22 more)

### Community 31 - ".at"
Cohesion: 0.10
Nodes (48): sub(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), behind_cover_it_is_out_of_sight_until_it_looks() (+40 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "clips"
Cohesion: 0.11
Nodes (25): a_ball_kicked_along_the_ground_is_stopped_underfoot_and_passed_back(), a_ball_thrown_to_another_is_caught_and_thrown_back(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), Clip, clips(), clips_say_how_fast_their_feet_go(), from_a_car_seat_it_takes_things_and_shoves_others_out() (+17 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada, Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (37): ASIDE, BACK, Channels, DROP, ELBOW, FWD, GRIP, HOVER (+29 more)

### Community 36 - ".keep_clear"
Cohesion: 0.15
Nodes (14): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+6 more)

### Community 37 - "Kind"
Cohesion: 0.08
Nodes (28): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+20 more)

### Community 38 - "rig.rs"
Cohesion: 0.06
Nodes (50): Beast, Drive, flat(), furthest(), Leg, mean(), Source, DRAWN (+42 more)

### Community 39 - "with"
Cohesion: 0.05
Nodes (47): if, needs, permissions, runs-on, steps, defaults, runs-on, steps (+39 more)

### Community 40 - "m_point"
Cohesion: 0.15
Nodes (30): Barrow, flat(), handle(), Plan, cut(), dot(), m_dir(), m_inverse() (+22 more)

### Community 41 - "Glb"
Cohesion: 0.18
Nodes (3): head_end(), Plan, Glb

### Community 42 - "Plan"
Cohesion: 0.09
Nodes (43): around(), below(), curve(), Local, look(), Made, put(), spot() (+35 more)

### Community 43 - "Doing"
Cohesion: 0.15
Nodes (13): Doing, Close, Drag, Dress, Kick, Meet, Open, Put (+5 more)

### Community 45 - "Scene<'_>"
Cohesion: 0.28
Nodes (5): file_name(), last(), letters(), Paints, Scene<'_>

### Community 46 - "Ride"
Cohesion: 0.06
Nodes (33): through(), fetch(), at(), Keys, part(), Phase, Down, Fall (+25 more)

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.20
Nodes (14): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+6 more)

### Community 49 - "build.rs"
Cohesion: 0.16
Nodes (9): nanos(), run_forma(), split_combined(), fold(), Path, hint(), slips(), the_nearest_word_is_named_and_a_far_one_is_not() (+1 more)

### Community 50 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 51 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 52 - "Curve"
Cohesion: 0.18
Nodes (11): FINE, Gait, Hold, Leg, Level, natural_cycles(), ride(), stairs() (+3 more)

### Community 55 - "V3"
Cohesion: 0.11
Nodes (19): Aim, Stay, Flight, Dodge, Hinge, points(), Thing, swing() (+11 more)

### Community 56 - "Measured"
Cohesion: 0.19
Nodes (14): Grasp, Measured, belt(), CHANGE, GRAB, IN, OUT, places() (+6 more)

### Community 57 - "stance.rs"
Cohesion: 0.07
Nodes (27): Busy, Butt, By, Body, Gun, Hand, Carried, close() (+19 more)

### Community 58 - "anim/face.rs"
Cohesion: 0.13
Nodes (13): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+5 more)

### Community 59 - "act_option"
Cohesion: 0.29
Nodes (6): act_option(), blow(), pair(), part_struck(), usual_answer(), wound()

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 62 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - ".add_faces"
Cohesion: 0.19
Nodes (7): is_eye(), is_jaw(), Jaw, JawBone, Plan, script_name(), Plan

### Community 65 - "hold.rs"
Cohesion: 0.08
Nodes (16): KICKED, Meet, Pour, TIPPED, PUT, boat(), loose_in(), named() (+8 more)

### Community 66 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - ".add_ride"
Cohesion: 0.24
Nodes (3): heading(), Mounted, Plan

### Community 69 - "Hold"
Cohesion: 0.13
Nodes (7): Hand, Hold, smooth(), drawer(), OPEN, Swing, Wrist

### Community 70 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 71 - ".mesh"
Cohesion: 0.13
Nodes (10): Scene, By, All, Corner, Face, Point, Corner, Layer (+2 more)

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Node"
Cohesion: 0.17
Nodes (8): by_id(), model(), Node, NONE, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 75 - "Part"
Cohesion: 0.29
Nodes (7): Part, Brow, Eye, EyeBone, Finger, Head, Mouth

### Community 76 - "Motion"
Cohesion: 0.23
Nodes (15): free_hand(), answer_blows(), bring_partners(), called(), drag_along(), Figure, from_the_belt(), is_four() (+7 more)

### Community 77 - "Way"
Cohesion: 0.33
Nodes (5): Way, Bend, Jump, Line, Stay

### Community 78 - ".arrow_at"
Cohesion: 0.14
Nodes (8): ARROW, along(), DRAWN, LOOSES, NOCKS, Plan, REACHES, Shot

### Community 81 - "M4"
Cohesion: 0.13
Nodes (20): about(), blend(), worlds(), Hitch, around(), tipped(), laid(), mix() (+12 more)

### Community 82 - ".at"
Cohesion: 0.16
Nodes (10): active(), cut_short(), Seg, shake(), Show, Beast, Person, walk_offset() (+2 more)

### Community 84 - ".play"
Cohesion: 0.18
Nodes (10): along(), back(), Body, Drive, Limb, origin(), pair_up(), turn() (+2 more)

### Community 85 - "paddle.rs"
Cohesion: 0.25
Nodes (5): aims(), grip_of(), Paddle, Plan, plies()

### Community 87 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

### Community 89 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 95 - "AimTarget"
Cohesion: 0.67
Nodes (3): AimTarget, Node, Point

### Community 97 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

## Knowledge Gaps
- **129 isolated node(s):** `Around`, `Node`, `Jump`, `Line`, `Stay` (+124 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 424 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Sight`, `render.rs`, `tests/anim.rs`, `src/beat.rs`, `borrow.rs`, `src/beast.rs`, `lang.rs`, `add`, `m_dir`, `src/anim.rs`, `src/face.rs`, `.crouched`, `scale`, `.at`, `act.rs`, `.keep_clear`, `Kind`, `rig.rs`, `m_point`, `Glb`, `Plan`, `m_mul`, `Ride`, `parse`, `build.rs`, `FaceNode`, `Curve`, `Going`, `.take`, `Measured`, `stance.rs`, `.add_faces`, `hold.rs`, `.add_ride`, `Hold`, `Pivot`, `.mesh`, `Node`, `.arrow_at`, `M4`, `.at`, `.play`, `paddle.rs`, `BeastDoing`, `AimTarget`?**
  _High betweenness centrality (0.184) - this node is a cross-community bridge._
- **Are the 245 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 245 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Around`, `Node`, `Jump` to the rest of the system?**
  _129 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05555555555555555 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `tests/anim.rs`, `src/beat.rs`, `borrow.rs`, `unpack.rs`, `fbx.rs`, `m_dir`, `src/anim.rs`, `scale`, `.keep_clear`, `rig.rs`, `m_point`, `Plan`, `m_mul`, `Scene<'_>`, `.take`, `V3`, `Measured`, `stance.rs`, `.add_faces`, `.add_ride`, `.mesh`, `Node`, `M4`, `.bake`, `.add_hitches`?**
  _High betweenness centrality (0.087) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06523655598001764 - nodes in this community are weakly interconnected._