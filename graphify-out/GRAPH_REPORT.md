# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 62 files · ~196,736 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 97 file(s) not represented in the graph (top: .glb 42, .kimilti 36, .kpr 7)
- WARNING: 97 of 232 files seen (42%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1698 nodes · 6370 edges · 79 communities (67 shown, 12 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1338 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `08aa2e8f`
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
- Act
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
- stance.rs
- m_mul
- .act
- Node
- src/anim.rs
- Face
- .meet
- Prop
- Tempo
- parse
- build.rs
- Ride
- fbx.rs
- Curve
- FaceNode
- Pivot
- V3
- Joint
- .at
- .add_shot
- lang.rs
- Chan
- Part
- .value
- lang.rs
- Glb
- From
- gif.rs
- .add_faces
- .crouched
- .at
- By
- Follow
- Action
- Doing
- Mouth
- Phase
- Way
- bow.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 257 edges
2. `sub()` - 157 edges
3. `Glb` - 142 edges
4. `m_point()` - 136 edges
5. `scale()` - 111 edges
6. `M4` - 110 edges
7. `m_mul()` - 88 edges
8. `add()` - 85 edges
9. `dot()` - 85 edges
10. `Q` - 81 edges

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
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (79 total, 12 thin omitted)

### Community 0 - "M4"
Cohesion: 0.17
Nodes (21): blend(), set(), thin(), around(), laid(), mix(), local_matrix(), most_of() (+13 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (20): attributes(), done_with(), DRACO, draco(), From, From<'a>, indices(), lay() (+12 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (42): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Node, Prim, SkinData (+34 more)

### Community 3 - "borrow.rs"
Cohesion: 0.15
Nodes (23): along(), Body, Clip, clip_names(), clips(), corners(), Drive, far_end() (+15 more)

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

### Community 11 - "Act"
Cohesion: 0.25
Nodes (8): EyeBone, bend(), doing(), is_blade(), Size, size(), thing(), Act

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.31
Nodes (14): axis(), Change, fold(), is_vec(), num(), parse_around(), parse_change(), parse_dangle() (+6 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (17): back(), around(), EYES, Gaze, Hand, Head, NECK, Now (+9 more)

### Community 24 - "Going"
Cohesion: 0.23
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.05
Nodes (143): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+135 more)

### Community 29 - "loose.rs"
Cohesion: 0.19
Nodes (9): back(), DRAWN, DT, Loose, named_end(), Side, SUB, Swung (+1 more)

### Community 30 - "skin.rs"
Cohesion: 0.14
Nodes (9): file_name(), Corner, last(), letters(), Paints, Part, Scene<'_>, Shape (+1 more)

### Community 31 - ".play_beast"
Cohesion: 0.15
Nodes (5): Beast, Drive, flat(), Leg, Source

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.08
Nodes (21): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+13 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.16
Nodes (30): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), find_among(), find_lender() (+22 more)

### Community 39 - "stance.rs"
Cohesion: 0.05
Nodes (69): around(), below(), curve(), Local, look(), Made, put(), spot() (+61 more)

### Community 40 - "m_mul"
Cohesion: 0.22
Nodes (8): Plan, heading(), Plan, Plan, rest_world(), m_dir(), m_inverse(), m_mul()

### Community 41 - ".act"
Cohesion: 0.24
Nodes (5): Beast, Doing, Act, Going, Pose

### Community 42 - "Node"
Cohesion: 0.19
Nodes (8): by_id(), model(), Node, NONE, parse(), pictures(), read(), Scene<'a>

### Community 43 - "src/anim.rs"
Cohesion: 0.15
Nodes (40): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+32 more)

### Community 44 - "Face"
Cohesion: 0.20
Nodes (10): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+2 more)

### Community 45 - ".meet"
Cohesion: 0.27
Nodes (3): Moves, Plan, Played

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - "Tempo"
Cohesion: 0.39
Nodes (8): files(), Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option(), files()

### Community 48 - "parse"
Cohesion: 0.20
Nodes (14): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+6 more)

### Community 49 - "build.rs"
Cohesion: 0.25
Nodes (4): nanos(), run_forma(), split_combined(), combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.25
Nodes (5): through(), at(), Keys, part(), Ride

### Community 51 - "fbx.rs"
Cohesion: 0.11
Nodes (19): BINARY, BROKEN, Bytes, Curve, DEPTH, is(), Moves, OLD (+11 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 53 - "FaceNode"
Cohesion: 0.39
Nodes (3): FaceNode, Faces, Morphs

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "V3"
Cohesion: 0.05
Nodes (73): Arm, Aside, From, l(), Leg, part(), Performer, Pose (+65 more)

### Community 56 - "Joint"
Cohesion: 0.22
Nodes (9): leg_of(), Joint, Arm, Forearm, Head, Neck, Shin, Tail (+1 more)

### Community 58 - ".add_shot"
Cohesion: 0.19
Nodes (3): Plan, Shot, Plan

### Community 59 - "lang.rs"
Cohesion: 0.19
Nodes (15): find(), act_option(), answer_blows(), Bend, blow(), bring_partners(), called(), Figure (+7 more)

### Community 60 - "Chan"
Cohesion: 0.22
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "lang.rs"
Cohesion: 0.15
Nodes (18): ANSWERS, Around, as_beast(), Beast, BeastDoing, Act, Go, Bone (+10 more)

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".add_faces"
Cohesion: 0.27
Nodes (3): Plan, Span, Plan

### Community 68 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - ".at"
Cohesion: 0.11
Nodes (14): active(), Aim, AimTarget, Node, Point, goes_low(), Seg, shake() (+6 more)

### Community 70 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 71 - "Follow"
Cohesion: 0.29
Nodes (5): Follow, Body, Foot, Turn, Link

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 74 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 75 - "Phase"
Cohesion: 0.29
Nodes (5): Phase, Down, Fall, On, Up

### Community 76 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 77 - "bow.rs"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

## Knowledge Gaps
- **119 isolated node(s):** `Ahead`, `Back`, `Side`, `Up`, `Beast` (+114 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 366 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `M4`, `render.rs`, `borrow.rs`, `src/beat.rs`, `Act`, `src/beast.rs`, `parse_with`, `.add_ride`, `anim/face.rs`, `Going`, `src/face.rs`, `tests/anim.rs`, `loose.rs`, `skin.rs`, `.play_beast`, `hold.rs`, `Kind`, `rig.rs`, `stance.rs`, `m_mul`, `.act`, `Node`, `src/anim.rs`, `Face`, `parse`, `fbx.rs`, `Curve`, `FaceNode`, `Pivot`, `.add_shot`, `lang.rs`, `lang.rs`, `Glb`, `.crouched`, `.at`, `Follow`, `Way`, `bow.rs`?**
  _High betweenness centrality (0.210) - this node is a cross-community bridge._
- **Are the 214 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 214 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ahead`, `Back`, `Side` to the rest of the system?**
  _119 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05673076923076923 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `M4`, `unpack.rs`, `render.rs`, `borrow.rs`, `src/beat.rs`, `Act`, `.add_ride`, `tests/anim.rs`, `skin.rs`, `.play_beast`, `rig.rs`, `stance.rs`, `m_mul`, `Node`, `src/anim.rs`, `Face`, `fbx.rs`, `V3`, `.add_shot`, `.add_faces`?**
  _High betweenness centrality (0.106) - this node is a cross-community bridge._
- **Are the 26 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 26 INFERRED edges - model-reasoned connections that need verification._
- **Should `borrow.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1492063492063492 - nodes in this community are weakly interconnected._