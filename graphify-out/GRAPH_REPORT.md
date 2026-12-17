# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~203,940 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 101 file(s) not represented in the graph (top: .glb 44, .kimilti 38, .kpr 7)
- WARNING: 101 of 239 files seen (42%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1747 nodes · 6631 edges · 82 communities (72 shown, 10 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1435 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `30be0673`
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
- .add_ride
- anim/face.rs
- Going
- make_songs.py
- src/face.rs
- check_secrets.py
- V3
- Seg
- skin.rs
- .play_beast
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- .swing
- aim
- Node
- plan_all
- .add_faces
- add_gaits
- Prop
- src/anim.rs
- parse
- build.rs
- .new
- fbx.rs
- Curve
- Performer
- Pivot
- V3
- Joint
- .fits
- .add_shot
- lang.rs
- Chan
- Part
- .value
- Plan
- Glb
- From
- gif.rs
- .drawn
- .crouched
- Ease
- BeastDoing
- Action
- Doing
- .channels
- sub
- .arrow_at
- M4
- .strike
- gear.rs
- Doing
- Way
- FaceNode

## God Nodes (most connected - your core abstractions)
1. `V3` - 266 edges
2. `sub()` - 169 edges
3. `m_point()` - 147 edges
4. `Glb` - 143 edges
5. `scale()` - 119 edges
6. `M4` - 118 edges
7. `m_mul()` - 93 edges
8. `dot()` - 89 edges
9. `m_inverse()` - 88 edges
10. `norm()` - 84 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `models_come_out_of_fbx_files()` --calls--> `part()`  [INFERRED]
  tests/anim.rs → src/act.rs
- `previews_show_the_colours_a_model_wears()` --calls--> `part()`  [INFERRED]
  tests/anim.rs → src/act.rs
- `beast_show()` --calls--> `middle()`  [INFERRED]
  src/anim.rs → tests/anim.rs
- `clips_go_every_way_facing_ahead()` --calls--> `square()`  [INFERRED]
  tests/anim.rs → src/anim/stance.rs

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

## Communities (82 total, 10 thin omitted)

### Community 0 - "M4"
Cohesion: 0.14
Nodes (21): Grasp, bend(), Dodge, drawer(), handle(), Hinge, OPEN, Swing (+13 more)

### Community 1 - "unpack.rs"
Cohesion: 0.16
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (35): halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges(), Pixels (+27 more)

### Community 3 - "borrow.rs"
Cohesion: 0.12
Nodes (26): along(), back(), Body, Clip, clip_names(), clips(), corners(), Drive (+18 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (47): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+39 more)

### Community 5 - "Wall"
Cohesion: 0.07
Nodes (25): through(), fetch(), at(), Keys, part(), Phase, Down, Fall (+17 more)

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
Cohesion: 0.19
Nodes (11): End, Flight, is_blade(), PUT, Size, size(), Blade, DODGES (+3 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.14
Nodes (33): Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT, Bone (+25 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (18): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Now (+10 more)

### Community 24 - "Going"
Cohesion: 0.26
Nodes (4): Build, Going, Hold, Pose

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "V3"
Cohesion: 0.18
Nodes (17): between(), Feet, Gait, heads(), LOOK, moment(), moves(), plant() (+9 more)

### Community 29 - "Seg"
Cohesion: 0.14
Nodes (10): active(), thin(), layer_acts(), Seg, shake(), Show, Beast, Person (+2 more)

### Community 30 - "skin.rs"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 31 - ".play_beast"
Cohesion: 0.17
Nodes (8): Beast, Drive, flat(), furthest(), Leg, mean(), Source, origin()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.12
Nodes (5): Hand, Hold, Meet, smooth(), Wrist

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - "stance.rs"
Cohesion: 0.10
Nodes (18): EASE, Facing, Ahead, Body, Turning, Hand, IN, inward() (+10 more)

### Community 37 - "Kind"
Cohesion: 0.08
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.10
Nodes (39): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, what_swings_is_told_by_whole_words() (+31 more)

### Community 39 - "Plan"
Cohesion: 0.14
Nodes (27): about(), around(), below(), curve(), Local, look(), Made, put() (+19 more)

### Community 40 - ".swing"
Cohesion: 0.28
Nodes (7): part(), heading(), Plan, Plan, Plan, rest_world(), m_mul()

### Community 41 - "aim"
Cohesion: 0.18
Nodes (10): Hand, Aim, aim(), By, Body, Gun, Hand, Put (+2 more)

### Community 42 - "Node"
Cohesion: 0.16
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 43 - "plan_all"
Cohesion: 0.20
Nodes (23): add_performers(), arm_guards(), beast_legs(), beast_show(), files(), box_through(), expand_act(), expand_beast() (+15 more)

### Community 44 - ".add_faces"
Cohesion: 0.16
Nodes (12): Jaw, JawBone, Plan, script_name(), Span, a_mouth_says_turkish_as_it_is_written(), babble(), blinks() (+4 more)

### Community 45 - "add_gaits"
Cohesion: 0.17
Nodes (6): add_gaits(), Plan, ends_low(), let_go(), Track, uneven()

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - "src/anim.rs"
Cohesion: 0.18
Nodes (21): Aim, AimTarget, Node, Point, catmull_rom(), climb_curve(), expand_walk(), goes() (+13 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - ".new"
Cohesion: 0.31
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 51 - "fbx.rs"
Cohesion: 0.12
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+11 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 53 - "Performer"
Cohesion: 0.20
Nodes (6): Arm, Aside, Leg, Performer, Pose, q_axis_angle()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "V3"
Cohesion: 0.18
Nodes (19): frame_turn(), knee(), turn_to(), close(), corners(), places(), headings(), Thing (+11 more)

### Community 56 - "Joint"
Cohesion: 0.14
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - ".fits"
Cohesion: 0.15
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 59 - "lang.rs"
Cohesion: 0.18
Nodes (19): find(), free_hand(), Act, answer_blows(), blow(), bring_partners(), called(), Figure (+11 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "Plan"
Cohesion: 0.16
Nodes (5): Plan, Foot, Cord, Plan, Link

### Community 64 - "Glb"
Cohesion: 0.11
Nodes (10): is(), BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim (+2 more)

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.19
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".drawn"
Cohesion: 0.28
Nodes (3): Carried, Plan, State

### Community 68 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 70 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 72 - "Action"
Cohesion: 0.25
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 75 - ".channels"
Cohesion: 0.22
Nodes (4): Channels, From, l(), r()

### Community 76 - "sub"
Cohesion: 0.05
Nodes (148): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_gun_does_not_go_through_walls() (+140 more)

### Community 77 - ".arrow_at"
Cohesion: 0.13
Nodes (9): ARROW, along(), DRAWN, LOOSES, NOCKS, Plan, REACHES, Shot (+1 more)

### Community 79 - "M4"
Cohesion: 0.16
Nodes (22): blend(), face_rotation(), around(), laid(), mix(), Plan, arm(), arms() (+14 more)

### Community 81 - ".strike"
Cohesion: 0.19
Nodes (5): Busy, Butt, Carried, Dies, Plan

### Community 82 - "gear.rs"
Cohesion: 0.21
Nodes (9): belt(), CHANGE, GRAB, IN, OUT, surface(), THERE, tilt() (+1 more)

### Community 88 - "Doing"
Cohesion: 0.20
Nodes (10): Doing, Close, doing(), Meet, Open, Put, Shoot, Strike (+2 more)

### Community 90 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 93 - "FaceNode"
Cohesion: 0.18
Nodes (10): FaceNode, Faces, Morphs, Part, Brow, Eye, EyeBone, Finger (+2 more)

## Knowledge Gaps
- **119 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+114 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 368 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `M4`, `render.rs`, `borrow.rs`, `src/beat.rs`, `Wall`, `hold.rs`, `parse_with`, `.add_ride`, `anim/face.rs`, `Going`, `src/face.rs`, `Seg`, `skin.rs`, `.play_beast`, `hold.rs`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `.swing`, `aim`, `Node`, `plan_all`, `src/anim.rs`, `parse`, `.new`, `fbx.rs`, `Curve`, `Performer`, `Pivot`, `V3`, `.fits`, `.add_shot`, `lang.rs`, `Plan`, `Glb`, `.crouched`, `BeastDoing`, `.channels`, `sub`, `.arrow_at`, `M4`, `.strike`, `gear.rs`, `FaceNode`?**
  _High betweenness centrality (0.198) - this node is a cross-community bridge._
- **Are the 223 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 223 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _119 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `M4` be split into smaller, more focused modules?**
  _Cohesion score 0.14482758620689656 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `M4`, `unpack.rs`, `render.rs`, `borrow.rs`, `src/beat.rs`, `hold.rs`, `V3`, `skin.rs`, `.play_beast`, `stance.rs`, `rig.rs`, `Plan`, `.swing`, `Node`, `plan_all`, `.add_faces`, `add_gaits`, `src/anim.rs`, `fbx.rs`, `V3`, `.fits`, `.add_shot`, `sub`, `.arrow_at`, `M4`, `.strike`, `gear.rs`?**
  _High betweenness centrality (0.118) - this node is a cross-community bridge._
- **Are the 30 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 30 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08220211161387632 - nodes in this community are weakly interconnected._