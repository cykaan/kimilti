# Graph Report - kimilti  (2026-12-18)

## Corpus Check
- 63 files · ~207,777 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 103 file(s) not represented in the graph (top: .glb 45, .kimilti 39, .kpr 7)
- WARNING: 103 of 242 files seen (43%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1756 nodes · 6681 edges · 82 communities (73 shown, 9 thin omitted)
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 1468 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f1bc77be`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- .play
- unpack.rs
- render.rs
- borrow.rs
- src/beat.rs
- Wall
- README.md
- with
- with
- bug.yml
- .take
- src/beast.rs
- parse_with
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- gear.rs
- anim/face.rs
- Build
- make_songs.py
- src/face.rs
- check_secrets.py
- tests/anim.rs
- Seg
- skin.rs
- .play_beast
- on
- sub
- kımıltı yol haritası
- act.rs
- stance.rs
- Kind
- rig.rs
- Plan
- AimTarget
- .at
- Node
- plan_all
- .add_faces
- Prop
- src/anim.rs
- parse
- build.rs
- plan
- fbx.rs
- Curve
- Performer
- Pivot
- scale
- Joint
- .fits
- lang.rs
- Chan
- Part
- .value
- V3
- Glb
- From
- gif.rs
- .drawn
- .crouched
- Ease
- loose.rs
- Action
- Doing
- through
- FaceNode
- animate
- Plan
- .clips
- By
- .strike
- Link
- Mouth
- Way

## God Nodes (most connected - your core abstractions)
1. `V3` - 266 edges
2. `sub()` - 171 edges
3. `m_point()` - 149 edges
4. `Glb` - 144 edges
5. `scale()` - 120 edges
6. `M4` - 118 edges
7. `m_mul()` - 94 edges
8. `dot()` - 90 edges
9. `m_inverse()` - 89 edges
10. `norm()` - 85 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `figure_line_names_the_parts_once()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (82 total, 9 thin omitted)

### Community 0 - ".play"
Cohesion: 0.19
Nodes (11): along(), back(), Body, Drive, Limb, origin(), pair_up(), pivot() (+3 more)

### Community 1 - "unpack.rs"
Cohesion: 0.17
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 2 - "render.rs"
Cohesion: 0.08
Nodes (35): halved(), Image, jpeg(), jpegs_in_colour_and_in_grey(), made(), MOST, pictures_go_on_beyond_their_edges(), Pixels (+27 more)

### Community 3 - "borrow.rs"
Cohesion: 0.18
Nodes (15): Clip, clip_names(), clips(), corners(), far_end(), files(), Keys, Kin (+7 more)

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

### Community 11 - ".take"
Cohesion: 0.06
Nodes (32): Aside, bend(), Doing, Close, Drag, Dress, doing(), Meet (+24 more)

### Community 12 - "src/beast.rs"
Cohesion: 0.09
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_with"
Cohesion: 0.14
Nodes (34): Tempo, act_option(), ANSWERS, Around, axis(), beats(), BELT, Bone (+26 more)

### Community 14 - "main.rs"
Cohesion: 0.33
Nodes (7): Fail, HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "gear.rs"
Cohesion: 0.26
Nodes (9): belt(), CHANGE, GRAB, IN, OUT, places(), surface(), THERE (+1 more)

### Community 23 - "anim/face.rs"
Cohesion: 0.10
Nodes (18): around(), EYES, Gaze, Hand, Head, NECK, Now, Said (+10 more)

### Community 24 - "Build"
Cohesion: 0.24
Nodes (7): Build, Gait, Going, Pace, Gallop, Trot, Walk

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.10
Nodes (31): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, blinks(), FEEL, felt_in(), FIST (+23 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - "tests/anim.rs"
Cohesion: 0.08
Nodes (29): a_blade_lands_where_it_is_aimed_and_stops_there(), a_face_of_parts_blinks_talks_and_frowns(), animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), body_bones() (+21 more)

### Community 29 - "Seg"
Cohesion: 0.15
Nodes (8): goes_low(), Seg, shake(), Show, Beast, Person, walk_offset(), Curve

### Community 30 - "skin.rs"
Cohesion: 0.16
Nodes (7): Corner, last(), letters(), Paints, Part, Scene<'_>, Shape

### Community 31 - ".play_beast"
Cohesion: 0.14
Nodes (5): Beast, Drive, furthest(), Leg, way_to()

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.17
Nodes (31): m_point(), sub(), a_gun_does_not_go_through_walls(), a_person_slides_under_a_bar(), a_walk_on_the_spot_has_no_seam(), a_weapon_stays_up_whatever_the_rest_does(), behind_cover_it_is_out_of_sight_until_it_looks(), blows_land_on_the_other_figure() (+23 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.07
Nodes (30): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+22 more)

### Community 36 - "stance.rs"
Cohesion: 0.09
Nodes (25): Grasp, Aim, By, Body, Gun, Hand, close(), EASE (+17 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (27): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+19 more)

### Community 38 - "rig.rs"
Cohesion: 0.18
Nodes (29): animal_leg(), end_of(), FEET, find(), find_among(), find_lender(), Fingers, FINGERS (+21 more)

### Community 39 - "Plan"
Cohesion: 0.13
Nodes (25): around(), below(), curve(), Local, look(), Made, put(), spot() (+17 more)

### Community 40 - "AimTarget"
Cohesion: 0.50
Nodes (4): Aim, AimTarget, Node, Point

### Community 41 - ".at"
Cohesion: 0.11
Nodes (36): a_stick_swings_with_the_hand_and_a_ball_flies(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beast_words_and_errors(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs(), bones(), carries_while_walking_and_drinks_while_sitting() (+28 more)

### Community 42 - "Node"
Cohesion: 0.25
Nodes (4): by_id(), Node, parse(), pictures()

### Community 43 - "plan_all"
Cohesion: 0.20
Nodes (24): add_gaits(), add_performers(), beast_legs(), beast_show(), box_through(), expand_act(), expand_beast(), face_partners() (+16 more)

### Community 44 - ".add_faces"
Cohesion: 0.12
Nodes (15): is_eye(), is_jaw(), Part, Brow, Eye, EyeBone, Finger, Head (+7 more)

### Community 46 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 47 - "src/anim.rs"
Cohesion: 0.22
Nodes (16): arm_guards(), catmull_rom(), climb_curve(), expand_walk(), goes(), is_climb(), layer_acts(), pace_beasts() (+8 more)

### Community 48 - "parse"
Cohesion: 0.20
Nodes (14): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+6 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "plan"
Cohesion: 0.24
Nodes (11): plan(), climb_errors_and_warnings(), feet_land_on_every_step_of_the_stairs_and_stay_there(), footsteps(), middle(), packed_models_move_like_plain_ones(), skin_errors(), skinned_strip_bends_at_the_elbow() (+3 more)

### Community 51 - "fbx.rs"
Cohesion: 0.11
Nodes (20): BINARY, BROKEN, Bytes, Curve, DEPTH, file_name(), Moves, NONE (+12 more)

### Community 52 - "Curve"
Cohesion: 0.17
Nodes (14): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), place() (+6 more)

### Community 53 - "Performer"
Cohesion: 0.16
Nodes (5): Arm, From, l(), Performer, r()

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "scale"
Cohesion: 0.06
Nodes (79): Leg, part(), Pose, about(), active(), blend(), reach(), flat() (+71 more)

### Community 56 - "Joint"
Cohesion: 0.12
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 57 - ".fits"
Cohesion: 0.15
Nodes (13): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+5 more)

### Community 59 - "lang.rs"
Cohesion: 0.15
Nodes (24): find(), free_hand(), Act, answer_blows(), as_beast(), BeastDoing, Act, Go (+16 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): Chan, Blink, Jaw, Mood, Open, Press, Purse, Round (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "V3"
Cohesion: 0.17
Nodes (19): between(), carry(), Feet, Gait, heads(), LOOK, moment(), moves() (+11 more)

### Community 64 - "Glb"
Cohesion: 0.10
Nodes (12): uneven(), is(), BIN_CHUNK, Glb, JSON_CHUNK, Look, MAGIC, MAX_BYTES (+4 more)

### Community 65 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 66 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 67 - ".drawn"
Cohesion: 0.27
Nodes (3): Carried, Plan, State

### Community 68 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 69 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 70 - "loose.rs"
Cohesion: 0.15
Nodes (11): DRAWN, DT, Loose, most_of(), named_end(), Side, Solid, SUB (+3 more)

### Community 72 - "Action"
Cohesion: 0.27
Nodes (3): Action, ACTIONS, STILL

### Community 73 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 74 - "through"
Cohesion: 0.25
Nodes (7): ARROW, along(), Cord, DRAWN, LOOSES, NOCKS, REACHES

### Community 75 - "FaceNode"
Cohesion: 0.33
Nodes (3): FaceNode, Faces, Morphs

### Community 76 - "animate"
Cohesion: 0.11
Nodes (42): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), bottom_pivot_keeps_the_base_on_the_floor() (+34 more)

### Community 78 - "Plan"
Cohesion: 0.36
Nodes (3): Moves, Plan, Played

### Community 79 - ".clips"
Cohesion: 0.33
Nodes (3): model(), read(), Scene<'a>

### Community 80 - "By"
Cohesion: 0.25
Nodes (6): By, All, Corner, Face, Point, Layer

### Community 81 - ".strike"
Cohesion: 0.16
Nodes (9): ease(), Busy, Butt, Carried, Dies, tilt(), Low, out_of_sight() (+1 more)

### Community 83 - "Link"
Cohesion: 0.29
Nodes (5): Follow, Body, Foot, Turn, Link

### Community 84 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

### Community 90 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

## Knowledge Gaps
- **121 isolated node(s):** `Beast`, `Node`, `Ahead`, `Back`, `Side` (+116 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 371 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `.play`, `render.rs`, `borrow.rs`, `src/beat.rs`, `Wall`, `.take`, `src/beast.rs`, `parse_with`, `gear.rs`, `anim/face.rs`, `Build`, `src/face.rs`, `tests/anim.rs`, `Seg`, `skin.rs`, `.play_beast`, `sub`, `stance.rs`, `Kind`, `rig.rs`, `Plan`, `AimTarget`, `.at`, `Node`, `plan_all`, `.add_faces`, `src/anim.rs`, `parse`, `build.rs`, `plan`, `fbx.rs`, `Curve`, `Performer`, `Pivot`, `scale`, `.fits`, `lang.rs`, `Glb`, `.crouched`, `loose.rs`, `through`, `FaceNode`, `animate`, `.clips`, `.strike`, `Link`, `Way`?**
  _High betweenness centrality (0.222) - this node is a cross-community bridge._
- **Are the 223 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 223 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Ahead` to the rest of the system?**
  _121 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08220211161387632 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `.play`, `unpack.rs`, `render.rs`, `borrow.rs`, `src/beat.rs`, `.take`, `gear.rs`, `skin.rs`, `.play_beast`, `sub`, `stance.rs`, `rig.rs`, `Plan`, `plan_all`, `.add_faces`, `src/anim.rs`, `plan`, `fbx.rs`, `scale`, `.fits`, `V3`, `animate`, `.clips`, `.strike`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **Are the 31 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 31 INFERRED edges - model-reasoned connections that need verification._
- **Should `src/beat.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07792207792207792 - nodes in this community are weakly interconnected._