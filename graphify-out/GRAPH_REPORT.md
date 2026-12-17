# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 56 files · ~165,745 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 85 file(s) not represented in the graph (top: .glb 36, .kimilti 30, .kpr 7)
- WARNING: 85 of 208 files seen (41%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1485 nodes · 5358 edges · 68 communities (57 shown, 11 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1110 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `be7b593f`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Q
- unpack.rs
- render.rs
- .mesh
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- V3
- src/beast.rs
- parse_with
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- m_mul
- anim/face.rs
- Glb
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- Curve
- m_trs
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- Build
- Kind
- rig.rs
- M4
- loose.rs
- .add_faces
- Node
- between
- Ease
- .play_beast
- Prop
- .at
- parse
- build.rs
- Ride
- fbx.rs
- .saddle
- Tempo
- Pivot
- Performer
- Joint
- Show
- Way
- lang.rs
- Chan
- .value
- .total
- Sight
- Mouth
- gif.rs
- FaceNode

## God Nodes (most connected - your core abstractions)
1. `V3` - 218 edges
2. `sub()` - 128 edges
3. `Glb` - 126 edges
4. `m_point()` - 111 edges
5. `M4` - 93 edges
6. `scale()` - 87 edges
7. `m_mul()` - 73 edges
8. `animate()` - 72 edges
9. `dot()` - 70 edges
10. `m_inverse()` - 69 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `beast_show()` --calls--> `middle()`  [INFERRED]
  src/anim.rs → tests/anim.rs
- `fingers_close_round_things_and_into_fists()` --calls--> `reach()`  [INFERRED]
  tests/anim.rs → src/anim/between.rs
- `draws_a_bow_and_shoots()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs
- `rides_gets_on_and_off_and_falls()` --calls--> `turn()`  [INFERRED]
  tests/anim.rs → src/anim/borrow.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (68 total, 11 thin omitted)

### Community 0 - "Q"
Cohesion: 0.16
Nodes (15): along(), back(), Drive, pair_up(), turn(), face_rotation(), back(), Curve (+7 more)

### Community 1 - "unpack.rs"
Cohesion: 0.16
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 2 - "render.rs"
Cohesion: 0.05
Nodes (44): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+36 more)

### Community 3 - ".mesh"
Cohesion: 0.11
Nodes (15): file_name(), By, All, Corner, Face, Point, Corner, last() (+7 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (48): clip_names(), Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend() (+40 more)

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
Cohesion: 0.14
Nodes (27): Stay, furthest(), frame_turn(), Dodge, drawer(), handle(), Hinge, OPEN (+19 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.07
Nodes (25): Action, ACTIONS, Doing, Act, Going, FEET, FORE, FWD (+17 more)

### Community 13 - "parse_with"
Cohesion: 0.17
Nodes (18): split_combined(), act_option(), axis(), Dangle, fold(), is_vec(), num(), pair() (+10 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_mul"
Cohesion: 0.23
Nodes (7): heading(), Plan, Plan, Size, Plan, m_inverse(), m_mul()

### Community 23 - "anim/face.rs"
Cohesion: 0.14
Nodes (12): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+4 more)

### Community 24 - "Glb"
Cohesion: 0.07
Nodes (66): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), beast_legs() (+58 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.05
Nodes (135): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+127 more)

### Community 29 - "Curve"
Cohesion: 0.20
Nodes (12): Curve, FINE, Gait, Hold, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 30 - "m_trs"
Cohesion: 0.24
Nodes (6): about(), Beast, leg_of(), Pose, place(), m_trs()

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (26): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing, Close (+18 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (31): Action, ACTIONS, DROP, ELBOW, FWD, GRIP, Key, l() (+23 more)

### Community 36 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (25): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+17 more)

### Community 38 - "rig.rs"
Cohesion: 0.06
Nodes (60): Drive, Body, Clip, clips(), far_end(), Keys, Kin, Four (+52 more)

### Community 39 - "M4"
Cohesion: 0.17
Nodes (10): worlds(), around(), laid(), Shot, mix(), smooth(), Swing, M4 (+2 more)

### Community 40 - "loose.rs"
Cohesion: 0.13
Nodes (11): Plan, DRAWN, DT, Loose, most_of(), named_end(), Side, SUB (+3 more)

### Community 41 - ".add_faces"
Cohesion: 0.16
Nodes (13): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+5 more)

### Community 42 - "Node"
Cohesion: 0.19
Nodes (8): by_id(), model(), Node, parse(), Placing, read(), Scene, Scene<'a>

### Community 43 - "between"
Cohesion: 0.24
Nodes (13): between(), Feet, Gait, LOOK, moment(), plant(), reach(), set() (+5 more)

### Community 44 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 45 - ".play_beast"
Cohesion: 0.24
Nodes (5): Beast, flat(), Leg, mean(), Source

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - ".at"
Cohesion: 0.31
Nodes (5): active(), Seg, shake(), walk_offset(), lerp()

### Community 48 - "parse"
Cohesion: 0.22
Nodes (13): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+5 more)

### Community 49 - "build.rs"
Cohesion: 0.29
Nodes (3): nanos(), run_forma(), Path

### Community 50 - "Ride"
Cohesion: 0.16
Nodes (11): through(), along(), at(), Keys, part(), Phase, Down, Fall (+3 more)

### Community 51 - "fbx.rs"
Cohesion: 0.17
Nodes (12): BINARY, BROKEN, Bytes, DEPTH, Moves, NONE, OLD, pictures() (+4 more)

### Community 53 - "Tempo"
Cohesion: 0.39
Nodes (8): files(), Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option(), files()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Performer"
Cohesion: 0.19
Nodes (7): Arm, Aside, Leg, part(), Performer, Pose, add()

### Community 56 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 57 - "Show"
Cohesion: 0.33
Nodes (3): Show, Beast, Person

### Community 58 - "Way"
Cohesion: 0.33
Nodes (5): Way, Bend, Jump, Line, Stay

### Community 59 - "lang.rs"
Cohesion: 0.17
Nodes (18): answer_blows(), ANSWERS, as_beast(), Beast, Go, Bend, Bone, bring_partners() (+10 more)

### Community 60 - "Chan"
Cohesion: 0.24
Nodes (10): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+2 more)

### Community 63 - "Sight"
Cohesion: 0.40
Nodes (5): Sight, Around, Node, Point, Way

### Community 64 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 68 - "FaceNode"
Cohesion: 0.25
Nodes (4): FaceNode, Faces, Morphs, faces_are_known_by_the_names_tools_give_them()

## Knowledge Gaps
- **98 isolated node(s):** `Beast`, `Node`, `Linear`, `Smooth`, `In` (+93 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 321 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Q`, `render.rs`, `.mesh`, `src/beat.rs`, `src/beast.rs`, `parse_with`, `m_mul`, `Glb`, `src/face.rs`, `tests/anim.rs`, `Curve`, `m_trs`, `hold.rs`, `Build`, `Kind`, `rig.rs`, `M4`, `loose.rs`, `.add_faces`, `Node`, `between`, `.play_beast`, `.at`, `parse`, `build.rs`, `Ride`, `.saddle`, `Pivot`, `Performer`, `lang.rs`, `Sight`, `FaceNode`?**
  _High betweenness centrality (0.206) - this node is a cross-community bridge._
- **Are the 176 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 176 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Linear` to the rest of the system?**
  _98 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0547945205479452 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `Q`, `unpack.rs`, `render.rs`, `.mesh`, `src/beat.rs`, `rig.rs`, `.add_faces`, `Node`, `between`, `V3`, `fbx.rs`, `m_mul`, `tests/anim.rs`, `m_trs`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `.mesh` be split into smaller, more focused modules?**
  _Cohesion score 0.10873440285204991 - nodes in this community are weakly interconnected._