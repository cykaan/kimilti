# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 48 files · ~129,431 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 74 file(s) not represented in the graph (top: .glb 31, .kimilti 27, .kpr 7)
- WARNING: 74 of 186 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1150 nodes · 4108 edges · 50 communities (41 shown, 9 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 879 edges (avg confidence: 0.72)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `83572dfb`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- src/anim.rs
- tests/anim.rs
- render.rs
- Curve
- src/beat.rs
- Wall
- README.md
- with
- with
- credit.rs
- bug.yml
- Plan
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- act.rs
- Ease
- anim/face.rs
- hold.rs
- make_songs.py
- src/face.rs
- check_secrets.py
- loose.rs
- Q
- rig.rs
- Contributing to kımıltı
- on
- pull_request_template.md
- kımıltı yol haritası
- V3
- anim/face.rs
- Mouth
- Chan
- .head
- Show
- .add_faces
- .turn
- Kind
- Limbs
- .total
- Motion
- build.rs
- parse
- Pivot

## God Nodes (most connected - your core abstractions)
1. `V3` - 172 edges
2. `sub()` - 103 edges
3. `m_point()` - 93 edges
4. `Glb` - 83 edges
5. `M4` - 72 edges
6. `scale()` - 63 edges
7. `m_mul()` - 62 edges
8. `animate()` - 61 edges
9. `add()` - 56 edges
10. `m_inverse()` - 55 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `build_runs_forma_when_available()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/rig.rs
- `eyes_then_head_turn_to_what_is_watched()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/rig.rs
- `fingers_close_round_things_and_into_fists()` --calls--> `find()`  [INFERRED]
  tests/anim.rs → src/rig.rs

## Import Cycles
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
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`

## Communities (50 total, 9 thin omitted)

### Community 0 - "src/anim.rs"
Cohesion: 0.07
Nodes (88): add_gaits(), add_performers(), arm_guards(), beast_legs(), beast_show(), box_through(), climb_curve(), expand_act() (+80 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.05
Nodes (124): plan(), animate(), m_point(), q_angle(), sub(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), a_face_of_shapes_blinks_and_talks() (+116 more)

### Community 2 - "render.rs"
Cohesion: 0.09
Nodes (19): BIN_CHUNK, JSON_CHUNK, MAGIC, MAX_BYTES, Prim, SkinData, u32_at(), animated_gif() (+11 more)

### Community 3 - "Curve"
Cohesion: 0.18
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (41): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+33 more)

### Community 5 - "Wall"
Cohesion: 0.07
Nodes (25): through(), along(), at(), Keys, part(), Phase, Down, Fall (+17 more)

### Community 6 - "README.md"
Cohesion: 0.15
Nodes (12): Kredi / Credit, kımıltı — rehber / full guide, Lisans / License, A real run, Commands, Install, License, Made in Türkiye (+4 more)

### Community 7 - "with"
Cohesion: 0.10
Nodes (20): jobs, review, name, on, pull_request, push, permissions, contents (+12 more)

### Community 8 - "with"
Cohesion: 0.15
Nodes (19): jobs, local-paths, test, with-sculta, runs-on, steps, name, run (+11 more)

### Community 9 - "credit.rs"
Cohesion: 0.15
Nodes (5): made_with(), Gif, index(), lzw(), palette()

### Community 10 - "bug.yml"
Cohesion: 0.18
Nodes (10): description, label, body, attributes, type, validations, description, labels (+2 more)

### Community 11 - "Plan"
Cohesion: 0.14
Nodes (4): Foot, Plan, uneven(), Link

### Community 12 - "beast.rs"
Cohesion: 0.05
Nodes (43): Action, ACTIONS, Beast, Build, Doing, Act, Going, FEET (+35 more)

### Community 13 - "lang.rs"
Cohesion: 0.16
Nodes (29): usual(), Tempo, side(), act_option(), ANSWERS, axis(), beats(), Bone (+21 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "act.rs"
Cohesion: 0.06
Nodes (40): Action, ACTIONS, Arm, Aside, DROP, ELBOW, FWD, GRIP (+32 more)

### Community 22 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.13
Nodes (15): around(), EYES, Gaze, Head, NECK, Said, Sight, Around (+7 more)

### Community 24 - "hold.rs"
Cohesion: 0.06
Nodes (31): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing, Close (+23 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.26
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "loose.rs"
Cohesion: 0.16
Nodes (10): back(), DRAWN, DT, Loose, named_end(), Rod, Side, Solid (+2 more)

### Community 29 - "Q"
Cohesion: 0.26
Nodes (7): active(), face_rotation(), around(), mix(), Q, q_lerp(), QI

### Community 30 - "rig.rs"
Cohesion: 0.15
Nodes (24): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), FINGERS, Follow (+16 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "V3"
Cohesion: 0.19
Nodes (14): Aim, AimTarget, Node, Point, catmull_rom(), Seg, shake(), straight() (+6 more)

### Community 36 - "anim/face.rs"
Cohesion: 0.27
Nodes (4): FaceNode, Faces, Morphs, faces_are_known_by_the_names_tools_give_them()

### Community 37 - "Mouth"
Cohesion: 0.38
Nodes (5): Now, a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 38 - "Chan"
Cohesion: 0.24
Nodes (10): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+2 more)

### Community 39 - ".head"
Cohesion: 0.25
Nodes (8): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, Mouth

### Community 40 - "Show"
Cohesion: 0.29
Nodes (3): Show, Beast, Person

### Community 41 - ".add_faces"
Cohesion: 0.22
Nodes (6): JawBone, Plan, script_name(), Span, thin(), Face

### Community 43 - "Kind"
Cohesion: 0.13
Nodes (20): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+12 more)

### Community 44 - "Limbs"
Cohesion: 0.23
Nodes (9): as_beast(), Beast, BeastDoing, Act, Go, join_figures(), Limbs, talk_with_hands() (+1 more)

### Community 46 - "Motion"
Cohesion: 0.36
Nodes (9): answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), mind_the_saddle(), Motion (+1 more)

### Community 47 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 48 - "parse"
Cohesion: 0.24
Nodes (12): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), Watch (+4 more)

### Community 49 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

## Knowledge Gaps
- **86 isolated node(s):** `Beast`, `Node`, `Eye`, `Brow`, `Mouth` (+81 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 281 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `src/anim.rs`, `tests/anim.rs`, `render.rs`, `Curve`, `src/beat.rs`, `Wall`, `Plan`, `beast.rs`, `lang.rs`, `act.rs`, `anim/face.rs`, `hold.rs`, `src/face.rs`, `loose.rs`, `Q`, `rig.rs`, `anim/face.rs`, `.add_faces`, `.turn`, `Kind`, `Limbs`, `Motion`, `build.rs`, `parse`, `Pivot`?**
  _High betweenness centrality (0.178) - this node is a cross-community bridge._
- **Are the 130 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 130 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Eye` to the rest of the system?**
  _86 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `src/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06745546035631715 - nodes in this community are weakly interconnected._
- **Why does `Kind` connect `Kind` to `src/anim.rs`, `tests/anim.rs`, `V3`, `src/beat.rs`, `.add_faces`, `Limbs`, `lang.rs`, `Motion`, `beast.rs`, `build.rs`, `rig.rs`?**
  _High betweenness centrality (0.049) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.054008966739651755 - nodes in this community are weakly interconnected._