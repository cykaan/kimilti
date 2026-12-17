# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 60 files · ~183,061 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 93 file(s) not represented in the graph (top: .glb 40, .kimilti 34, .kpr 7)
- WARNING: 93 of 224 files seen (42%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1616 nodes · 6013 edges · 69 communities (59 shown, 10 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1287 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cda3c230`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- V3
- unpack.rs
- render.rs
- src/anim.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- plan_all
- src/beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- glb.rs
- anim/face.rs
- Going
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- loose.rs
- skin.rs
- Glb
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- Ease
- Kind
- rig.rs
- .add_loose
- Way
- .add_faces
- Node
- stance.rs
- Doing
- Hang
- Prop
- Seg
- parse
- build.rs
- Ride
- fbx.rs
- Curve
- .foot
- Pivot
- Performer
- Joint
- Tempo
- find_node
- lang.rs
- Chan
- AimTarget
- .act
- .now
- gif.rs
- .head
- vec3
- Action

## God Nodes (most connected - your core abstractions)
1. `V3` - 250 edges
2. `sub()` - 147 edges
3. `Glb` - 140 edges
4. `m_point()` - 126 edges
5. `M4` - 108 edges
6. `scale()` - 104 edges
7. `m_mul()` - 85 edges
8. `dot()` - 81 edges
9. `Q` - 79 edges
10. `add()` - 79 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `clips_go_every_way_facing_ahead()` --calls--> `square()`  [INFERRED]
  tests/anim.rs → src/anim/stance.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (69 total, 10 thin omitted)

### Community 0 - "V3"
Cohesion: 0.05
Nodes (99): Leg, blend(), Feet, heads(), plant(), reach(), set(), along() (+91 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (20): attributes(), done_with(), DRACO, draco(), From, From<'a>, indices(), lay() (+12 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (36): Prim, halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges() (+28 more)

### Community 3 - "src/anim.rs"
Cohesion: 0.22
Nodes (23): find(), add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), face_partners() (+15 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (47): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+39 more)

### Community 5 - "Wall"
Cohesion: 0.17
Nodes (9): along(), EDGE, FOREVER, HIGH, Key, LOW, Pole, Wall (+1 more)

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

### Community 11 - "plan_all"
Cohesion: 0.31
Nodes (13): catmull_rom(), climb_curve(), expand_walk(), goes(), is_climb(), pace_beasts(), pace_climbs(), plan_all() (+5 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Key, L_PAW (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.26
Nodes (12): Around, Change, fold(), Heading, num(), parse_around(), parse_change(), parse_dangle() (+4 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "glb.rs"
Cohesion: 0.17
Nodes (8): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, SkinData, u32_at()

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (16): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, Said (+8 more)

### Community 24 - "Going"
Cohesion: 0.15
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
Cohesion: 0.05
Nodes (142): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+134 more)

### Community 29 - "loose.rs"
Cohesion: 0.21
Nodes (8): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, what_swings_is_told_by_whole_words()

### Community 30 - "skin.rs"
Cohesion: 0.11
Nodes (14): file_name(), By, All, Corner, Face, Point, Corner, last() (+6 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (29): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing (+21 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (26): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.06
Nodes (56): Clip, clip_names(), clips(), corners(), far_end(), files(), Keys, Kin (+48 more)

### Community 39 - ".add_loose"
Cohesion: 0.57
Nodes (3): most_of(), Plan, usual()

### Community 40 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 41 - ".add_faces"
Cohesion: 0.15
Nodes (7): Hand, Span, thin(), Carried, Plan, State, blinks()

### Community 42 - "Node"
Cohesion: 0.19
Nodes (8): by_id(), model(), Node, parse(), pictures(), read(), Scene, Scene<'a>

### Community 43 - "stance.rs"
Cohesion: 0.05
Nodes (56): through(), around(), below(), curve(), Local, look(), Made, put() (+48 more)

### Community 44 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 45 - "Hang"
Cohesion: 0.40
Nodes (5): Hang, Along, Drop, Jump, Stay

### Community 46 - "Prop"
Cohesion: 0.22
Nodes (9): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text (+1 more)

### Community 47 - "Seg"
Cohesion: 0.15
Nodes (9): active(), Seg, shake(), Show, Beast, Person, Busy, walk_offset() (+1 more)

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "Ride"
Cohesion: 0.17
Nodes (9): at(), Keys, part(), Phase, Down, Fall, On, Up (+1 more)

### Community 51 - "fbx.rs"
Cohesion: 0.12
Nodes (17): BINARY, BROKEN, Bytes, Curve, DEPTH, Moves, NONE, OLD (+9 more)

### Community 52 - "Curve"
Cohesion: 0.20
Nodes (13): Curve, Gait, Hold, Leg, Level, natural_cycles(), place(), ride() (+5 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Performer"
Cohesion: 0.27
Nodes (4): Arm, Performer, Pose, about()

### Community 56 - "Joint"
Cohesion: 0.25
Nodes (8): Joint, Arm, Forearm, Head, Neck, Shin, Tail, Thigh

### Community 57 - "Tempo"
Cohesion: 0.48
Nodes (7): Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option(), files()

### Community 58 - "find_node"
Cohesion: 0.15
Nodes (15): expand_act(), expand_beast(), find_node(), front_of(), bend(), Plan, doing(), is_blade() (+7 more)

### Community 59 - "lang.rs"
Cohesion: 0.16
Nodes (22): answer_blows(), ANSWERS, as_beast(), Beast, BeastDoing, Act, Go, Bend (+14 more)

### Community 60 - "Chan"
Cohesion: 0.13
Nodes (14): Faces, Morphs, Chan, Blink, Jaw, Mood, Open, Press (+6 more)

### Community 61 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 63 - ".act"
Cohesion: 0.34
Nodes (4): Beast, Build, leg_of(), Pose

### Community 64 - ".now"
Cohesion: 0.38
Nodes (6): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, shut(), speech()

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".head"
Cohesion: 0.16
Nodes (13): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+5 more)

### Community 70 - "vec3"
Cohesion: 0.31
Nodes (6): act_option(), axis(), is_vec(), pair(), scale_value(), vec3()

### Community 72 - "Action"
Cohesion: 0.25
Nodes (3): Action, ACTIONS, STILL

## Knowledge Gaps
- **109 isolated node(s):** `Eye`, `Brow`, `Mouth`, `Head`, `Finger` (+104 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 335 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `render.rs`, `src/anim.rs`, `src/beat.rs`, `plan_all`, `glb.rs`, `anim/face.rs`, `Going`, `src/face.rs`, `tests/anim.rs`, `loose.rs`, `skin.rs`, `Glb`, `hold.rs`, `Kind`, `rig.rs`, `.add_loose`, `Node`, `stance.rs`, `Seg`, `parse`, `build.rs`, `fbx.rs`, `Curve`, `.foot`, `Pivot`, `Performer`, `find_node`, `lang.rs`, `AimTarget`, `.act`, `.head`, `vec3`?**
  _High betweenness centrality (0.234) - this node is a cross-community bridge._
- **Are the 207 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 207 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Eye`, `Brow`, `Mouth` to the rest of the system?**
  _109 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `V3` be split into smaller, more focused modules?**
  _Cohesion score 0.051916468411313775 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `V3`, `unpack.rs`, `render.rs`, `src/anim.rs`, `.head`, `src/beat.rs`, `rig.rs`, `.add_loose`, `.add_faces`, `Node`, `plan_all`, `stance.rs`, `fbx.rs`, `glb.rs`, `find_node`, `tests/anim.rs`, `skin.rs`?**
  _High betweenness centrality (0.127) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08220211161387632 - nodes in this community are weakly interconnected._