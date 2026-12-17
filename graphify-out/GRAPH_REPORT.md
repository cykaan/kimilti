# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 51 files · ~138,617 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 76 file(s) not represented in the graph (top: .glb 33, .kimilti 27, .kpr 7)
- WARNING: 76 of 191 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1235 nodes · 4292 edges · 49 communities (40 shown, 9 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 949 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `496c9f92`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- src/anim.rs
- tests/anim.rs
- render.rs
- unpack.rs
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
- m_point
- anim/face.rs
- V3
- make_songs.py
- src/face.rs
- check_secrets.py
- Performer
- gif.rs
- rig.rs
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- sub
- cubes
- Chan
- Joint
- .at
- .add_faces
- Curve
- eyes_then_head_turn_to_what_is_watched
- Aside
- .reach
- parse
- Ride
- Action

## God Nodes (most connected - your core abstractions)
1. `V3` - 175 edges
2. `sub()` - 104 edges
3. `m_point()` - 94 edges
4. `Glb` - 90 edges
5. `M4` - 72 edges
6. `scale()` - 66 edges
7. `m_mul()` - 62 edges
8. `animate()` - 61 edges
9. `add()` - 56 edges
10. `dot()` - 56 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `previews_show_the_colours_a_model_wears()` --calls--> `part()`  [INFERRED]
  tests/anim.rs → src/unpack.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (49 total, 9 thin omitted)

### Community 0 - "src/anim.rs"
Cohesion: 0.08
Nodes (59): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), beast_legs() (+51 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.07
Nodes (36): animate(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), BEAST, build_runs_forma_when_available(), camera_view_preview(), clips_become_separate_animations() (+28 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (38): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+30 more)

### Community 3 - "unpack.rs"
Cohesion: 0.15
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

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
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.05
Nodes (74): Tempo, nanos(), run_forma(), split_combined(), act_option(), answer_blows(), ANSWERS, as_beast() (+66 more)

### Community 14 - "main.rs"
Cohesion: 0.39
Nodes (5): Fail, HELP, main(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "m_point"
Cohesion: 0.14
Nodes (26): m_point(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), animal(), armed(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear() (+18 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.09
Nodes (19): around(), EYES, Faces, Gaze, Hand, Head, Morphs, NECK (+11 more)

### Community 24 - "V3"
Cohesion: 0.07
Nodes (65): about(), FaceNode, face_rotation(), around(), bend(), laid(), Shot, tips() (+57 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.09
Nodes (32): a_mouth_says_turkish_as_it_is_written(), babble(), BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST (+24 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "Performer"
Cohesion: 0.25
Nodes (5): Arm, l(), Performer, Pose, r()

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - "rig.rs"
Cohesion: 0.13
Nodes (30): is_eye(), is_jaw(), animal_leg(), end_of(), FEET, find(), Fingers, FINGERS (+22 more)

### Community 31 - "Contributing to kımıltı"
Cohesion: 0.33
Nodes (6): Build & Test, Contributing to kımıltı, Five Rules to Keep in Mind, License, Repo Layout, Sending Changes

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "hold.rs"
Cohesion: 0.06
Nodes (30): ARROW, Cord, DRAWN, LOOSES, NOCKS, REACHES, Doing, Close (+22 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.08
Nodes (26): DROP, ELBOW, FWD, GRIP, Key, L_ARM, L_FOOT, LEAN (+18 more)

### Community 36 - "sub"
Cohesion: 0.12
Nodes (37): plan(), sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+29 more)

### Community 37 - "cubes"
Cohesion: 0.23
Nodes (19): bottom_pivot_keeps_the_base_on_the_floor(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge(), feet_land_on_every_step_of_the_stairs_and_stay_there(), footsteps(), forma_files_take_z_up_offsets() (+11 more)

### Community 38 - "Chan"
Cohesion: 0.20
Nodes (11): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+3 more)

### Community 39 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 40 - ".at"
Cohesion: 0.09
Nodes (18): active(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve (+10 more)

### Community 41 - ".add_faces"
Cohesion: 0.14
Nodes (14): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+6 more)

### Community 42 - "Curve"
Cohesion: 0.19
Nodes (12): Curve, FINE, Gait, Hold, Level, natural_cycles(), ride(), stairs() (+4 more)

### Community 43 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.27
Nodes (12): a_face_of_parts_blinks_talks_and_frowns(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed(), replay() (+4 more)

### Community 48 - "parse"
Cohesion: 0.22
Nodes (13): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), side() (+5 more)

### Community 50 - "Ride"
Cohesion: 0.16
Nodes (11): through(), along(), at(), Keys, part(), Phase, Down, Fall (+3 more)

### Community 52 - "Action"
Cohesion: 0.25
Nodes (3): Action, ACTIONS, STILL

## Knowledge Gaps
- **89 isolated node(s):** `Node`, `Gallop`, `Trot`, `Walk`, `Act` (+84 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 300 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `src/anim.rs`, `tests/anim.rs`, `render.rs`, `src/beat.rs`, `Build`, `beast.rs`, `lang.rs`, `m_point`, `anim/face.rs`, `src/face.rs`, `Performer`, `rig.rs`, `hold.rs`, `sub`, `cubes`, `.at`, `.add_faces`, `Curve`, `Aside`, `.reach`, `parse`, `Ride`?**
  _High betweenness centrality (0.215) - this node is a cross-community bridge._
- **Are the 133 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 133 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Node`, `Gallop`, `Trot` to the rest of the system?**
  _89 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `src/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07991038088125467 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `src/anim.rs` to `render.rs`, `unpack.rs`, `sub`, `cubes`, `.add_faces`, `V3`, `rig.rs`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07400555041628122 - nodes in this community are weakly interconnected._