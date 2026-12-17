# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 50 files · ~135,372 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 74 file(s) not represented in the graph (top: .glb 31, .kimilti 27, .kpr 7)
- WARNING: 74 of 188 files seen (39%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1201 nodes · 4200 edges · 55 communities (47 shown, 8 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 941 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `50856dde`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- src/anim.rs
- tests/anim.rs
- render.rs
- Follow
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- Build
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- Ease
- anim/face.rs
- V3
- make_songs.py
- src/face.rs
- check_secrets.py
- loose.rs
- gif.rs
- rig.rs
- Contributing to kımıltı
- on
- Doing
- kımıltı yol haritası
- act.rs
- Action
- bow.rs
- Chan
- Sight
- .moved_at
- .add_faces
- Curve
- Kind
- Limbs
- Motion
- build.rs
- parse
- Pivot
- Ride
- Action
- scale
- Way
- Phase
- through

## God Nodes (most connected - your core abstractions)
1. `V3` - 175 edges
2. `sub()` - 103 edges
3. `m_point()` - 93 edges
4. `Glb` - 83 edges
5. `M4` - 72 edges
6. `scale()` - 65 edges
7. `m_mul()` - 62 edges
8. `animate()` - 61 edges
9. `add()` - 56 edges
10. `m_inverse()` - 56 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (55 total, 8 thin omitted)

### Community 0 - "src/anim.rs"
Cohesion: 0.08
Nodes (63): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), catmull_rom(), climb_curve() (+55 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (128): plan(), animate(), m_point(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks(), a_person_slides_under_a_bar() (+120 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (39): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+31 more)

### Community 3 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (42): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+34 more)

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

### Community 11 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 12 - "beast.rs"
Cohesion: 0.10
Nodes (18): FEET, FORE, FWD, HIND, Hold, L_PAW, LOOSE, N (+10 more)

### Community 13 - "lang.rs"
Cohesion: 0.16
Nodes (22): Tempo, side(), act_option(), axis(), beats(), Dangle, fold(), is_vec() (+14 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (15): around(), EYES, Faces, Gaze, Hand, Head, Morphs, NECK (+7 more)

### Community 24 - "V3"
Cohesion: 0.05
Nodes (69): Arm, Aside, Leg, part(), Performer, Pose, about(), FaceNode (+61 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (32): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "loose.rs"
Cohesion: 0.19
Nodes (8): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, what_swings_is_told_by_whole_words()

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - "rig.rs"
Cohesion: 0.20
Nodes (24): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), Fingers, FINGERS (+16 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "Doing"
Cohesion: 0.22
Nodes (9): Doing, Close, Meet, Open, Put, Shoot, Strike, Take (+1 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "Action"
Cohesion: 0.29
Nodes (4): Action, ACTIONS, Key, STILL

### Community 37 - "bow.rs"
Cohesion: 0.29
Nodes (6): ARROW, along(), DRAWN, LOOSES, NOCKS, REACHES

### Community 38 - "Chan"
Cohesion: 0.20
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 39 - "Sight"
Cohesion: 0.40
Nodes (5): Sight, Around, Node, Point, Way

### Community 40 - ".moved_at"
Cohesion: 0.12
Nodes (12): active(), Aim, AimTarget, Node, Point, Seg, shake(), Show (+4 more)

### Community 41 - ".add_faces"
Cohesion: 0.16
Nodes (13): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+5 more)

### Community 42 - "Curve"
Cohesion: 0.19
Nodes (13): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+5 more)

### Community 43 - "Kind"
Cohesion: 0.11
Nodes (22): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+14 more)

### Community 44 - "Limbs"
Cohesion: 0.28
Nodes (6): as_beast(), Beast, BeastDoing, Act, Go, Limbs

### Community 46 - "Motion"
Cohesion: 0.27
Nodes (15): answer_blows(), ANSWERS, Bend, Bone, bring_partners(), called(), Figure, is_four() (+7 more)

### Community 47 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 48 - "parse"
Cohesion: 0.24
Nodes (12): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), Watch (+4 more)

### Community 49 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 54 - "scale"
Cohesion: 0.15
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 58 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 59 - "through"
Cohesion: 0.83
Nodes (3): through(), at(), Keys

## Knowledge Gaps
- **89 isolated node(s):** `kimilti`, `Repeat`, `Clamp`, `Mirror`, `Iso` (+84 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 296 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `src/anim.rs`, `tests/anim.rs`, `render.rs`, `src/beat.rs`, `Build`, `beast.rs`, `lang.rs`, `src/face.rs`, `loose.rs`, `rig.rs`, `bow.rs`, `Sight`, `.moved_at`, `.add_faces`, `Curve`, `Kind`, `Limbs`, `Motion`, `build.rs`, `parse`, `Pivot`?**
  _High betweenness centrality (0.224) - this node is a cross-community bridge._
- **Are the 133 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 133 INFERRED edges - model-reasoned connections that need verification._
- **What connects `kimilti`, `Repeat`, `Clamp` to the rest of the system?**
  _89 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `src/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07591511180743483 - nodes in this community are weakly interconnected._
- **Why does `sub()` connect `tests/anim.rs` to `src/anim.rs`, `render.rs`, `.moved_at`, `Curve`, `Build`, `V3`, `rig.rs`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05108780108780109 - nodes in this community are weakly interconnected._