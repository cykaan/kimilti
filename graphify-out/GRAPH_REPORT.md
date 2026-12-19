# Graph Report - kimilti  (2026-12-19)

## Corpus Check
- 69 files · ~241,679 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 147 file(s) not represented in the graph (top: .glb 67, .kimilti 61, .kpr 7)
- WARNING: 147 of 314 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 1893 nodes · 7425 edges · 94 communities (80 shown, 14 thin omitted)
- Extraction: 76% EXTRACTED · 24% INFERRED · 0% AMBIGUOUS · INFERRED: 1803 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0fd730b0`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- replay
- anim/face.rs
- render.rs
- unpack.rs
- src/beat.rs
- borrow.rs
- README.md
- with
- with
- bug.yml
- m_inverse
- src/beast.rs
- parse_motion
- main.rs
- main
- CLAUDE.md
- .claude/CLAUDE.md
- SECURITY.md
- kimilti
- example_gifs.py
- cubes
- src/anim.rs
- Wall
- make_songs.py
- src/face.rs
- check_secrets.py
- .turn
- .crouched
- V3
- scale
- on
- sub
- kımıltı yol haritası
- act.rs
- .keep_clear
- Kind
- rig.rs
- act_option
- fbx.rs
- .at
- about
- Doing
- Hold
- .play_beast
- Ride
- From
- parse
- build.rs
- smooth
- through
- Curve
- Going
- Pivot
- hold/ride.rs
- .add_ride
- stance.rs
- Ease
- lang.rs
- Chan
- Part
- .arrow_at
- gif.rs
- m_dir
- hold.rs
- FaceNode
- Doing
- Way
- Pace
- Prop
- skin.rs
- Action
- Node
- Joint
- .add_faces
- tests/anim.rs
- src/ride.rs
- .barrow_carried
- Phase
- Tempo
- M4
- gear.rs
- Way
- .value
- Glb
- BeastDoing
- Hang
- .total
- .add_hitches
- .paddle_at
- through
- Mouth
- strike.rs

## God Nodes (most connected - your core abstractions)
1. `V3` - 286 edges
2. `sub()` - 208 edges
3. `m_point()` - 194 edges
4. `Glb` - 155 edges
5. `scale()` - 133 edges
6. `M4` - 131 edges
7. `m_mul()` - 117 edges
8. `m_inverse()` - 116 edges
9. `norm()` - 112 edges
10. `dot()` - 111 edges

## Surprising Connections (you probably didn't know these)
- `kımıltı — rehber / full guide` --references--> `kick()`  [INFERRED]
  docs/REHBER.md → tools/make_songs.py
- `SOLE` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `HOOF` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `MID` --references--> `V3`  [INFERRED]
  tests/anim.rs → src/math.rs
- `local_at()` --calls--> `plan()`  [INFERRED]
  tests/anim.rs → src/anim.rs

## Import Cycles
- 1-file cycle: `src/anim/loose.rs -> src/anim/loose.rs`
- 2-file cycle: `src/anim.rs -> src/beast.rs -> src/anim.rs`
- 2-file cycle: `src/anim.rs -> src/climb.rs -> src/anim.rs`
- 2-file cycle: `src/act.rs -> src/anim.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/act/cover.rs -> src/act.rs`
- 2-file cycle: `src/act.rs -> src/ride.rs -> src/act.rs`
- 2-file cycle: `src/anim/stance.rs -> src/anim/stance/clear.rs -> src/anim/stance.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/barrow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/ride.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/swing.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/bow.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/together.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/meet.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/paddle.rs -> src/anim/hold.rs`
- 2-file cycle: `src/anim/hold.rs -> src/anim/hold/pour.rs -> src/anim/hold.rs`
- 3-file cycle: `src/act.rs -> src/anim.rs -> src/beast.rs -> src/act.rs`
- 3-file cycle: `src/anim.rs -> src/beast.rs -> src/climb.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`
- 4-file cycle: `src/anim.rs -> src/rig.rs -> src/face.rs -> src/lib.rs -> src/anim.rs`
- 5-file cycle: `src/anim.rs -> src/rig.rs -> src/glb.rs -> src/image.rs -> src/lib.rs -> src/anim.rs`

## Communities (94 total, 14 thin omitted)

### Community 0 - "replay"
Cohesion: 0.23
Nodes (14): animal(), animals_borrow_clips_whatever_bones_they_are_made_of(), body_bones(), Bone, eyes_then_head_turn_to_what_is_watched(), faces_feel_what_the_figure_does(), fingers_close_round_things_and_into_fists(), handed() (+6 more)

### Community 1 - "anim/face.rs"
Cohesion: 0.12
Nodes (17): around(), EYES, Gaze, Head, is_eye(), is_jaw(), NECK, EyeBone (+9 more)

### Community 2 - "render.rs"
Cohesion: 0.06
Nodes (44): is(), BIN_CHUNK, JSON_CHUNK, Look, MAGIC, MAX_BYTES, Prim, SkinData (+36 more)

### Community 3 - "unpack.rs"
Cohesion: 0.16
Nodes (21): attributes(), done_with(), DRACO, draco(), filter(), From, From<'a>, indices() (+13 more)

### Community 4 - "src/beat.rs"
Cohesion: 0.07
Nodes (50): Report, analyze(), at(), Audio, backbeat(), best_phase(), detrend(), ENV_RATE (+42 more)

### Community 5 - "borrow.rs"
Cohesion: 0.06
Nodes (35): along(), back(), Beast, Drive, furthest(), Leg, Body, Clip (+27 more)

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

### Community 11 - "m_inverse"
Cohesion: 0.19
Nodes (4): Plan, Plan, uneven(), m_inverse()

### Community 12 - "src/beast.rs"
Cohesion: 0.08
Nodes (22): Action, ACTIONS, FEET, FORE, FWD, HIND, Hold, Key (+14 more)

### Community 13 - "parse_motion"
Cohesion: 0.19
Nodes (17): Around, axis(), Change, fold(), Heading, is_vec(), num(), parse_around() (+9 more)

### Community 14 - "main.rs"
Cohesion: 0.31
Nodes (8): Fail, godot_import(), HELP, main(), picture(), pictures(), read_input(), run()

### Community 21 - "example_gifs.py"
Cohesion: 0.22
Nodes (6): daily(), draw(), frames(), label_font(), several(), write()

### Community 22 - "cubes"
Cohesion: 0.11
Nodes (41): animate(), a_face_of_shapes_blinks_and_talks(), a_thing_from_the_belt_needs_a_free_hand(), animated_gif_decodes_and_moves(), attach_errors_and_validity(), attached_part_turns_about_its_joint_by_default(), attached_parts_follow_their_parent_without_shear(), beast_words_and_errors() (+33 more)

### Community 23 - "src/anim.rs"
Cohesion: 0.14
Nodes (46): add_gaits(), add_performers(), Aim, AimTarget, Node, Point, arm_guards(), BARROW_BEND (+38 more)

### Community 25 - "make_songs.py"
Cohesion: 0.27
Nodes (8): hat(), kick(), snare(), song(), song_with_chorus(), tone(), write_mp3(), write_wav()

### Community 26 - "src/face.rs"
Cohesion: 0.11
Nodes (29): BLINK, BLINK_BOTH, BLINK_L, BLINK_R, FEEL, FIST, FLAT, GRIP (+21 more)

### Community 27 - "check_secrets.py"
Cohesion: 0.27
Nodes (5): name, findings(), git(), scan_history(), scan_tree()

### Community 28 - ".turn"
Cohesion: 0.36
Nodes (3): Hand, Span, Fingers

### Community 29 - ".crouched"
Cohesion: 0.28
Nodes (5): Cover, crouch(), FAR, Performer, smooth()

### Community 30 - "V3"
Cohesion: 0.10
Nodes (20): Stay, cut_short(), goes_low(), Cord, Dodge, Hinge, Bearer, Together (+12 more)

### Community 31 - "scale"
Cohesion: 0.12
Nodes (23): Arm, Aside, From, Leg, part(), Performer, Pose, heads() (+15 more)

### Community 32 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 33 - "sub"
Cohesion: 0.10
Nodes (43): Foot, m_point(), a_barrow_goes_up_a_slope_and_down_with_its_wheel_on_the_ground(), a_barrow_rolls_ahead_and_two_carry_a_stretcher(), a_barrow_turned_round_is_pushed_round_a_tight_bend(), a_four_legged_one_turns_round_where_it_stands_and_into_a_new_way(), a_gun_does_not_go_through_walls(), a_horse_draws_a_cart_that_trails_and_turns_after_it() (+35 more)

### Community 34 - "kımıltı yol haritası"
Cohesion: 0.67
Nodes (3): kımıltı yol haritası, Sırada (fikirler), Yapıldı

### Community 35 - "act.rs"
Cohesion: 0.06
Nodes (32): ASIDE, BACK, DROP, ELBOW, FWD, GRIP, HOVER, IN (+24 more)

### Community 36 - ".keep_clear"
Cohesion: 0.10
Nodes (16): at(), bounds(), Carried, crosses(), Few, Local, MANY, room() (+8 more)

### Community 37 - "Kind"
Cohesion: 0.09
Nodes (26): Bend, face_side(), Kind, Act, Beast, Bend, Face, Hop (+18 more)

### Community 38 - "rig.rs"
Cohesion: 0.10
Nodes (41): DRAWN, DT, Loose, named_end(), Side, SUB, Swung, usual() (+33 more)

### Community 39 - "act_option"
Cohesion: 0.40
Nodes (4): act_option(), pair(), usual_answer(), wound()

### Community 40 - "fbx.rs"
Cohesion: 0.18
Nodes (11): BINARY, BROKEN, Bytes, DEPTH, Moves, NONE, OLD, SECOND (+3 more)

### Community 41 - ".at"
Cohesion: 0.10
Nodes (44): sub(), a_face_of_parts_blinks_talks_and_frowns(), a_stick_swings_with_the_hand_and_a_ball_flies(), a_weapon_stays_up_whatever_the_rest_does(), aims_for_as_long_as_told_and_on_the_move(), beast(), beast_gaits_have_their_footfalls_and_loop_in_place(), beasts_plant_their_feet_on_flat_ground_ramps_and_stairs() (+36 more)

### Community 42 - "about"
Cohesion: 0.11
Nodes (37): around(), below(), curve(), Local, look(), Made, put(), spot() (+29 more)

### Community 43 - "Doing"
Cohesion: 0.17
Nodes (12): Doing, Close, Drag, Dress, Meet, Open, Put, Shoot (+4 more)

### Community 44 - "Hold"
Cohesion: 0.22
Nodes (3): Hand, Hold, Wrist

### Community 45 - ".play_beast"
Cohesion: 0.16
Nodes (6): flat(), Source, Show, Beast, Person, Link

### Community 46 - "Ride"
Cohesion: 0.22
Nodes (4): at(), part(), Ride, .FLOOR

### Community 47 - "From"
Cohesion: 0.40
Nodes (5): From, Back, Front, Left, Right

### Community 48 - "parse"
Cohesion: 0.17
Nodes (15): FaceDoing, Blink, Hand, Mood, Stance, Talk, Watch, parse() (+7 more)

### Community 49 - "build.rs"
Cohesion: 0.22
Nodes (5): nanos(), run_forma(), split_combined(), Path, combined_file_splits_at_the_motion_line()

### Community 50 - "smooth"
Cohesion: 0.32
Nodes (3): smooth(), OPEN, Swing

### Community 51 - "through"
Cohesion: 0.22
Nodes (10): through(), along(), fetch(), along(), EDGE, FOREVER, HIGH, Key (+2 more)

### Community 52 - "Curve"
Cohesion: 0.19
Nodes (12): Curve, FINE, Gait, Hold, Leg, Level, natural_cycles(), ride() (+4 more)

### Community 54 - "Pivot"
Cohesion: 0.29
Nodes (7): Pivot, Auto, Bottom, Center, Origin, Point, Top

### Community 55 - "hold/ride.rs"
Cohesion: 0.32
Nodes (4): boat(), loose_in(), named(), Spin

### Community 56 - ".add_ride"
Cohesion: 0.23
Nodes (3): heading(), Mounted, Plan

### Community 57 - "stance.rs"
Cohesion: 0.06
Nodes (44): Grasp, back(), Rod, Solid, Aim, aim(), arm(), arms() (+36 more)

### Community 58 - "Ease"
Cohesion: 0.18
Nodes (10): Ease, Bounce, Hop, In, Linear, Out, Pulse, Smooth (+2 more)

### Community 59 - "lang.rs"
Cohesion: 0.13
Nodes (24): answer_blows(), ANSWERS, BELT, blow(), Bone, bring_partners(), called(), Dangle (+16 more)

### Community 60 - "Chan"
Cohesion: 0.20
Nodes (12): find(), Chan, Blink, Jaw, Mood, Open, Press, Purse (+4 more)

### Community 61 - "Part"
Cohesion: 0.29
Nodes (7): Part, Arm, Belly, Blast, Head, Knees, Leg

### Community 63 - "gif.rs"
Cohesion: 0.18
Nodes (5): cell(), Colours, Gif, lzw(), SAME

### Community 64 - "m_dir"
Cohesion: 0.18
Nodes (15): Plan, Plan, Plan, drawer(), handle(), Plan, Plan, performer() (+7 more)

### Community 65 - "hold.rs"
Cohesion: 0.15
Nodes (6): Meet, Pour, TIPPED, PUT, TAKE, THROWN

### Community 66 - "FaceNode"
Cohesion: 0.23
Nodes (5): FaceNode, Faces, Morphs, Now, shut()

### Community 67 - "Doing"
Cohesion: 0.33
Nodes (6): Doing, Draw, Keep, Reload, Stow, Wear

### Community 68 - "Way"
Cohesion: 0.29
Nodes (7): Channels, Steps, Way, Ahead, Back, Side, Up

### Community 69 - "Pace"
Cohesion: 0.32
Nodes (5): Gait, Pace, Gallop, Trot, Walk

### Community 70 - "Prop"
Cohesion: 0.30
Nodes (8): Bytes<'a>, Prop, Int, List, Long, Num, Raw, Text

### Community 71 - "skin.rs"
Cohesion: 0.11
Nodes (16): file_name(), Scene, By, All, Corner, Face, Point, Corner (+8 more)

### Community 72 - "Action"
Cohesion: 0.17
Nodes (5): Action, ACTIONS, STILL, Low, out_of_sight()

### Community 73 - "Node"
Cohesion: 0.18
Nodes (7): by_id(), model(), Node, parse(), pictures(), read(), Scene<'a>

### Community 74 - "Joint"
Cohesion: 0.13
Nodes (13): Beast, Doing, Act, Going, leg_of(), Joint, Arm, Forearm (+5 more)

### Community 75 - ".add_faces"
Cohesion: 0.14
Nodes (13): Part, Brow, Eye, Finger, Head, Jaw, JawBone, Mouth (+5 more)

### Community 76 - "tests/anim.rs"
Cohesion: 0.07
Nodes (34): plan(), a_blade_lands_where_it_is_aimed_and_stops_there(), armed(), BEAST, bodies_of_parts_borrow_clips_and_stay_on_the_floor(), both_face_each_other_whoever_begins(), climb_errors_and_warnings(), Clip (+26 more)

### Community 77 - "src/ride.rs"
Cohesion: 0.29
Nodes (6): Keys, Seat, Bike, Car, Saddle, Wheel

### Community 78 - ".barrow_carried"
Cohesion: 0.18
Nodes (6): Barrow, flat(), Plan, tipped(), doing(), Plan

### Community 79 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Down, Fall, Leap, On, Slump, Up

### Community 80 - "Tempo"
Cohesion: 0.60
Nodes (6): Tempo, beats(), need_tempo(), time_at(), time_len(), walk_option()

### Community 81 - "M4"
Cohesion: 0.12
Nodes (28): about(), active(), blend(), reach(), Hitch, Plan, around(), laid() (+20 more)

### Community 82 - "gear.rs"
Cohesion: 0.23
Nodes (10): belt(), CHANGE, GRAB, IN, OUT, places(), surface(), THERE (+2 more)

### Community 83 - "Way"
Cohesion: 0.33
Nodes (5): Way, Bend, Jump, Line, Stay

### Community 85 - "Glb"
Cohesion: 0.14
Nodes (9): floor_of(), bend(), tips(), is_blade(), head_end(), Size, size(), thing() (+1 more)

### Community 86 - "BeastDoing"
Cohesion: 0.50
Nodes (5): as_beast(), Beast, BeastDoing, Act, Go

### Community 87 - "Hang"
Cohesion: 0.40
Nodes (5): Hang, Along, Drop, Jump, Stay

### Community 90 - ".paddle_at"
Cohesion: 0.33
Nodes (4): aims(), grip_of(), Paddle, plies()

### Community 91 - "through"
Cohesion: 0.33
Nodes (5): ARROW, DRAWN, LOOSES, NOCKS, REACHES

### Community 92 - "Mouth"
Cohesion: 0.83
Nodes (4): a_mouth_says_turkish_as_it_is_written(), babble(), Mouth, speech()

## Knowledge Gaps
- **128 isolated node(s):** `Beast`, `Node`, `Around`, `Node`, `Plan` (+123 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 390 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `V3` connect `V3` to `anim/face.rs`, `render.rs`, `src/beat.rs`, `borrow.rs`, `m_inverse`, `src/beast.rs`, `parse_motion`, `cubes`, `src/anim.rs`, `src/face.rs`, `.turn`, `.crouched`, `scale`, `sub`, `.keep_clear`, `Kind`, `rig.rs`, `.at`, `about`, `Hold`, `.play_beast`, `parse`, `build.rs`, `through`, `Curve`, `Going`, `Pivot`, `hold/ride.rs`, `.add_ride`, `stance.rs`, `lang.rs`, `.arrow_at`, `m_dir`, `hold.rs`, `FaceNode`, `Way`, `skin.rs`, `Node`, `.add_faces`, `tests/anim.rs`, `.barrow_carried`, `M4`, `gear.rs`, `Glb`, `BeastDoing`, `.add_hitches`, `.paddle_at`, `strike.rs`?**
  _High betweenness centrality (0.218) - this node is a cross-community bridge._
- **Are the 243 inferred relationships involving `V3` (e.g. with `Arm` and `Aside`) actually correct?**
  _`V3` has 243 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Beast`, `Node`, `Around` to the rest of the system?**
  _128 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `anim/face.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11688311688311688 - nodes in this community are weakly interconnected._
- **Why does `Glb` connect `Glb` to `render.rs`, `unpack.rs`, `src/beat.rs`, `borrow.rs`, `m_inverse`, `cubes`, `src/anim.rs`, `V3`, `scale`, `.keep_clear`, `rig.rs`, `fbx.rs`, `.at`, `about`, `.add_ride`, `stance.rs`, `m_dir`, `skin.rs`, `Node`, `.add_faces`, `tests/anim.rs`, `.barrow_carried`, `M4`, `gear.rs`, `.add_hitches`?**
  _High betweenness centrality (0.082) - this node is a cross-community bridge._
- **Are the 45 inferred relationships involving `sub()` (e.g. with `.crouched()` and `.reaches()`) actually correct?**
  _`sub()` has 45 INFERRED edges - model-reasoned connections that need verification._
- **Should `render.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05517503805175038 - nodes in this community are weakly interconnected._