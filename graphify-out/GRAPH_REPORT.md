# Graph Report - kimilti  (2026-12-17)

## Corpus Check
- 54 files · ~154,688 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 81 file(s) not represented in the graph (top: .glb 34, .kimilti 28, .kpr 7)
- WARNING: 81 of 200 files seen (40%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1407 nodes · 4943 edges · 69 communities (57 shown, 12 thin omitted)
- Extraction: 80% EXTRACTED · 20% INFERRED · 0% AMBIGUOUS · INFERRED: 1007 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1e8ac7fb`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Glb
- tests/anim.rs
- render.rs
- unpack.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- V3
- beast.rs
- lang.rs
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- Curve
- anim/face.rs
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- sub
- gif.rs
- Doing
- Contributing to kımıltı
- on
- hold.rs
- kımıltı yol haritası
- act.rs
- loose.rs
- Kind
- Chan
- M4
- Prop
- .add_faces
- Node
- fbx.rs
- m_point
- skin.rs
- Motion
- Ease
- parse
- build.rs
- Ride
- BeastDoing
- Action
- through
- Pivot
- Way
- eyes_then_head_turn_to_what_is_watched
- Scene<'_>
- clips
- Follow
- Chan
- Pace
- Way
- plan
- Phase
- .value
- .total
- Mouth

## God Nodes (most connected - your core abstractions)
1. `V3` - 196 edges
2. `sub()` - 117 edges
3. `Glb` - 116 edges
4. `m_point()` - 99 edges
5. `M4` - 84 edges
6. `scale()` - 78 edges
7. `m_mul()` - 69 edges
8. `animate()` - 65 edges
9. `Q` - 62 edges
10. `dot()` - 62 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `a_face_of_parts_blinks_talks_and_frowns()` --calls--> `animate()`  [INFERRED]
  tests/anim.rs → src/lib.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/act.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/act.rs -> src/climb.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (69 total, 12 thin omitted)

### Community 0 - "Glb"
Cohesion: 0.05
Nodes (71): active(), add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards() (+63 more)

### Community 1 - "tests/anim.rs"
Cohesion: 0.08
Nodes (42): animate(), a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_shapes_blinks_and_talks(), animated_gif_decodes_and_moves(), armed(), attach_errors_and_validity(), BEAST, beast_words_and_errors() (+34 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (38): BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData, u32_at() (+30 more)

### Community 3 - "unpack.rs"
Cohesion: 0.16
Nodes (22): short(), attributes(), done_with(), DRACO, draco(), filter(), From, From<'a> (+14 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.08
Nodes (44): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+36 more)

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
Cohesion: 0.06
Nodes (66): Arm, Aside, Leg, part(), Performer, Body, frame_turn(), knee() (+58 more)

### Community 12 - "beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "lang.rs"
Cohesion: 0.17
Nodes (26): Tempo, side(), act_option(), ANSWERS, axis(), beats(), Bone, Dangle (+18 more)

### Community 14 - "main.rs"
Cohesion: 0.36
Nodes (6): Fail, HELP, main(), picture(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "Curve"
Cohesion: 0.22
Nodes (11): Curve, FINE, Gait, Hold, Level, natural_cycles(), ride(), stairs() (+3 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.11
Nodes (17): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+9 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (28): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+20 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "sub"
Cohesion: 0.13
Nodes (37): sub(), a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), blows_land_on_the_other_figure(), bones() (+29 more)

### Community 29 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 30 - "Doing"
Cohesion: 0.67
Nodes (3): Doing, Act, Going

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
Cohesion: 0.09
Nodes (22): DROP, ELBOW, FWD, GRIP, Key, l(), L_ARM, L_FOOT (+14 more)

### Community 36 - "loose.rs"
Cohesion: 0.19
Nodes (10): DRAWN, DT, Loose, most_of(), named_end(), Side, SUB, Swung (+2 more)

### Community 37 - "Kind"
Cohesion: 0.10
Nodes (25): face_side(), Kind, Act, Beast, Bend, Face, Hop, Limb (+17 more)

### Community 38 - "Chan"
Cohesion: 0.25
Nodes (4): FaceNode, Faces, Morphs, faces_are_known_by_the_names_tools_give_them()

### Community 39 - "M4"
Cohesion: 0.05
Nodes (63): Pose, about(), along(), back(), Clip, clip_names(), clips(), Drive (+55 more)

### Community 40 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 41 - ".add_faces"
Cohesion: 0.16
Nodes (13): Part, Brow, Eye, EyeBone, Finger, Head, Jaw, JawBone (+5 more)

### Community 42 - "Node"
Cohesion: 0.18
Nodes (7): model(), Node, NONE, parse(), pictures(), read(), Scene<'a>

### Community 43 - "fbx.rs"
Cohesion: 0.16
Nodes (14): BINARY, BROKEN, Bytes, DEPTH, is(), Moves, OLD, Placing (+6 more)

### Community 44 - "m_point"
Cohesion: 0.20
Nodes (25): m_point(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor(), close(), cubes(), devam_carries_on_from_the_last_movement(), door_turns_about_its_hinge() (+17 more)

### Community 45 - "skin.rs"
Cohesion: 0.12
Nodes (10): By, All, Corner, Face, Point, Corner, Layer, letters() (+2 more)

### Community 46 - "Motion"
Cohesion: 0.27
Nodes (13): answer_blows(), Bend, bring_partners(), called(), Figure, is_four(), join_figures(), mind_the_saddle() (+5 more)

### Community 47 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 48 - "parse"
Cohesion: 0.24
Nodes (12): FaceDoing, Blink, Hand, Mood, Talk, Watch, parse(), Watch (+4 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 51 - "BeastDoing"
Cohesion: 0.28
Nodes (6): as_beast(), Beast, BeastDoing, Act, Go, Limbs

### Community 52 - "Action"
Cohesion: 0.29
Nodes (3): Action, ACTIONS, STILL

### Community 53 - "through"
Cohesion: 0.60
Nodes (4): through(), along(), at(), Keys

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "Way"
Cohesion: 0.33
Nodes (6): Steps, Way, Ahead, Back, Side, Up

### Community 56 - "eyes_then_head_turn_to_what_is_watched"
Cohesion: 0.23
Nodes (13): a_face_of_parts_blinks_talks_and_frowns(), animal(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+5 more)

### Community 57 - "Scene<'_>"
Cohesion: 0.35
Nodes (4): file_name(), last(), Paints, Scene<'_>

### Community 58 - "clips"
Cohesion: 0.27
Nodes (11): a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), Clip, clips(), clips_say_how_fast_their_feet_go(), pair(), sits_breathes_and_stands_up_as_one(), skeleton() (+3 more)

### Community 59 - "Follow"
Cohesion: 0.50
Nodes (4): Follow, Body, Foot, Turn

### Community 60 - "Chan"
Cohesion: 0.24
Nodes (10): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+2 more)

### Community 61 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 62 - "Way"
Cohesion: 0.29
Nodes (6): Curve, Way, Bend, Jump, Line, Stay

### Community 63 - "plan"
Cohesion: 0.43
Nodes (7): plan(), climb_errors_and_warnings(), feet_land_on_every_step_of_the_stairs_and_stay_there(), figure_line_names_the_parts_once(), footsteps(), slopes_keep_the_body_upright_and_the_feet_down(), walker()

### Community 64 - "Phase"
Cohesion: 0.33
Nodes (5): Phase, Down, Fall, On, Up

### Community 67 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

## Knowledge Gaps
- **98 isolated node(s):** `Int`, `Stay`, `Jump`, `Line`, `Corner` (+93 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 314 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `Glb`, `tests/anim.rs`, `render.rs`, `src/beat.rs`, `beast.rs`, `lang.rs`, `Curve`, `anim/face.rs`, `Build`, `src/face.rs`, `sub`, `hold.rs`, `loose.rs`, `Kind`, `Chan`, `M4`, `.add_faces`, `Node`, `fbx.rs`, `m_point`, `skin.rs`, `Motion`, `parse`, `build.rs`, `BeastDoing`, `through`, `Pivot`, `plan`?**
  _High betweenness centrality (0.176) - this node is a cross-community bridge._
- **Are the 154 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 154 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Int`, `Stay`, `Jump` to the rest of the system?**
  _98 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Glb` be split into smaller, more focused modules?**
  _Cohesion score 0.054913880445795336 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `M4`, `.add_faces`, `Node`, `V3`, `fbx.rs`, `skin.rs`, `m_point`, `Motion`, `Scene<'_>`, `sub`, `plan`?**
  _High betweenness centrality (0.126) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `sub()` (e.g. with `.follow_with_eyes()` and `around()`) actually correct?**
  _`sub()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `tests/anim.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07510204081632653 - nodes in this community are weakly interconnected._