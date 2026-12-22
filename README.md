<p align="center">
  <img src="assets/logo.png" alt="kımıltı: a little cube with a sprout on top, hopping along an animation curve" width="260">
</p>

<h1 align="center">kımıltı</h1>

<p align="center"><em>For everything that has been standing still for too long.<br>
The first stir is all it takes.</em></p>

<p align="center"><strong>Your scene sat still. Now it moves.</strong><br>
<b>Sahneye bir satırla hareket.</b> A tiny tool that adds motion to <code>.glb</code> scenes from a few lines of
text, Turkish or English. Doors swing, wheels spin, figures walk, fight, drive and dance to your song.
Made for AI agents and for people who'd rather write one line than learn a timeline editor.</p>

<p align="center">
  <a href="https://github.com/cykaan/kimilti/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/cykaan/kimilti/actions/workflows/ci.yml/badge.svg"></a>
  <a href="#license"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue"></a>
  <a href="#made-in-türkiye"><img alt="Made in Türkiye" src="https://img.shields.io/badge/made%20in-T%C3%BCrkiye-e30a17"></a>
</p>

**[See it move in your browser](https://cykaan.github.io/kimilti/)**: 24 scenes in 3D, each with the lines that made it.

**Try it:** [download kımıltı](https://github.com/cykaan/kimilti/releases/latest) for Windows, macOS or Linux
(one file, nothing else to install) and run

```sh
kimilti demo
```

It writes a folder with two figures and a ball (`hero.glb`), a short script (`hero.kpr`) and what comes
out: a moving `.glb`, a GIF, and `hero.html`, which shows it all in 3D in your browser. Change a line of the
script, run it again, and go on from there with your own model:

```sh
kimilti anim room.glb room.kpr -o room_moving.glb --gif room.gif
```

```text
süre 4
kapi2:   döndür z 0 -100, 0.5..2, yumuşak, git-gel, menteşe=(1.05, 2.9, 0)
pervane: rotate z 360, 0..1, repeat
top:     zıpla 1.2, tekrar
```

The door swings on its hinge, the fan spins, the ball bounces. That's the whole script.

![A figure walks, runs round a bend, then slows back to a walk, animated by kımıltı from a few lines of text](examples/yuru_kos.gif)

The output is a standard glTF animation: Blender, Unity, Unreal, Godot and three.js play it.
Agents check their own work from the frame-by-frame preview and the GIF.

| A room comes alive | A car on a track, a camera following it | An arm that bends at the elbow |
| --- | --- | --- |
| ![](examples/oda.gif) | ![](examples/pist_kamera.gif) | ![](examples/kol.gif) |

## A real run

Measured on 14 December 2026, release build, one 2.3 GHz cloud CPU core:

| What | Result |
| --- | --- |
| The room above: door, fan, ball, table ([`oda.kpr`](examples/oda.kpr)) | animated in **4 ms**, a 51 KB `.glb` |
| Same, with the looping GIF preview | **450 ms**, an 84 KB GIF in true colours that opens on any phone |
| The whole program | **3.9 MB** (1.1.0), one file, nothing else to install |
| Same input twice | the same bytes, every time |

## What it moves

- **Anything, by name.** `döndür`/`rotate`, `git`/`move`, `ölçekle`/`scale`, with easing,
  ping-pong, loops and hinges.
- **Faces and hands.** `konuş "Merhaba"` moves the mouth with the words; `göz-kırp`, `ifade mutlu`,
  `el yumruk`; `izle kus` turns eyes and head to a bird as it flies by, and a face winces by itself
  when struck. Works with parts, with a model's blend shapes (ARKit, VRM, visemes) and with finger
  bones, which also close round whatever the hand holds.
- **Capes, hair, tails, flags.** `sarkan pelerin1 pelerin2 -> govde` and they swing by themselves in
  every clip: behind a run, round on a turn, and slowly to rest.
- **Along a path.** A smooth curve through your points at a steady speed, facing where it goes:
  cars on a track, birds on a wavy route.
- **Bodies.** Chain parts (`bağla on_kol -> ust_kol`) or bend one mesh with bones and skin;
  weights are worked out for you.
- **Walking and running.** `yürü` and `koş` on a straight line or a curved path: legs step,
  knees bend, arms swing against the legs, and a walk eases into a run without a jolt.
- **Up stairs and down ramps.** The path's heights are the ground: `basamak=0.18` makes it a
  staircase, and each foot lands on its step and stays there.
- **Game characters.** Name the parts once (`figür`), then one word per move: `bekle`, `vur`,
  `savur`, `tekme`, `savun`, `sarsıl`, `çömel`, `atla`, `yuvarlan`, `selamla`, `al`, `öl` (idle,
  punch, slash, kick, block, hit, crouch, leap, roll, wave, pickup, die). Start a slash during a
  run or a leap and the arms do it while the legs carry on. Each is its own clip in one `.glb`.
- **Moves for action games.** `nişan-al`, `ateş` (take aim, shoot), `gerile`, `yanla` (back up,
  strafe, always facing ahead), `tırman` (climb), `yüz` (swim), `kulaç` (freestyle), `su-bekle`
  (tread water), `dal` (dive in from the edge), `su-altı` (underwater), `kenara-tutun` (hold the edge);
  `çık` climbs out of the water. `kurtar eda 2` (`rescue`) tows someone who is drowning (`boğul`)
  on its back. In place for a game engine, or `tırman 2` to go that far. Aim and shoot while backing away or strafing.
- **Everyday moves.** `otur`, `kucakla`, `kullan`, `it`, `çek`, `sinsi`, `fırlat`, `iç`, `kutla`,
  `kalk`, `doğrul` (sit, carry, use, push, pull, sneak, throw, drink, cheer, stand up, get up). They combine: carry a
  box while walking, drink while sitting, fall and get up again.
- **Sitting that joins up.** `otur, yükseklik=0.45` sits down and stays, `otur, döngü` breathes in
  the seat, `kalk` stands up into `bekle`; `yükseklik=0` sits cross-legged on the ground.
- **Things in hand.** `tut kutu` bends and takes a crate with both hands, `bırak kutu` puts it on a
  table, `tut kilic` then `savur` swings a sword, `fırlat top (3,0,0)` throws a ball that lands there.
- **Doors, chests, levers.** `aç kapi` (`open`) turns a door on its hinge with the hand on the
  handle, `aç kapak` lifts a lid, `aç salter` pulls a lever; `kapat` (`close`) closes them again.
- **Walls.** `aş duvar` (`vault`) goes over a low wall with both hands on it, `çık kasa` (`climb-onto`)
  climbs up onto a crate, whatever their height and thickness. `aç kapi, çekerek` pulls a door open,
  `aç cekmece` a drawer.
- **On the run.** After `koş`, `aş duvar` goes over without losing speed and `kay` (`slide`) under a
  bar; `çık` on a wall higher than its chest jumps, hangs from the edge and pulls itself up.
- **Hanging and climbing.** `asıl duvar` (`hang`) from a high edge, `yanla duvar 2` along it hand over
  hand, `tırman ip 2` up a rope and `in ip` down it.
- **Two figures.** One line moves both: `el-sık eda` (`shake-hands`), `çak eda` (`high-five`),
  `kaldır eda` (`help-up`). Two skeletons in one file work as well.
- **Fights.** `vur eda` (`punch`), `tekme`, `savur`, `ittir` (`shove`), `yere-ser` (`takedown`): the blow
  reaches the other figure, who flinches, falls, blocks or dodges (`vur eda, savun`) just as it lands.
  The file says when each one does (`extras.kimilti.hits`).
- **Weapons.** A sword in the hand reaches whoever it is for and stops at a shield or another blade
  (`savur eda, savun`, `sapla eda`). `ok-at ok eda` takes an arrow from the quiver, draws the bow, string
  and all, and the arrow sticks where it hits.
- **Animals with a skeleton.** `figür at: otomatik` finds the legs of ready-made animals by how they are
  built and named: feet kept apart, three-part hind legs, `FrontUpperLeg.L`, `hind.L.lower`, `Bip01 L Thigh`.
- **Riding.** `bin at` (`mount-up`) gets on a horse, `in at` off it. The rider goes where the horse goes,
  and can slash, shoot and block from the saddle, or be knocked out of it.
- **Facts for the engine.** Each animation carries `extras.kimilti`: whether it loops, how fast its
  feet go (m/s), which way it faces, how long a step takes, how high it sits.
- **Characters you already have.** One piece with a skeleton, from Mixamo or anywhere else:
  `figür adam: otomatik` finds the bones by their names and all the moves here work. Arms come
  down from any pose, feet stay level and still.
- **Clips from other models.** `adam: oyna "dance.fbx"` (`play`): your character plays an animation made
  for another one, straight from Mixamo (`.fbx`) or any `.glb`.
  The character itself can be an `.fbx` too: `kimilti anim hero.fbx motion.kpr -o hero.glb`. Bone names, sizes and rest poses may differ; the feet land where they should.
  Animals borrow from animals: a stag's gallop for your horse, `oyna "kurt.glb" "ulu"` for a howl.
- **From one clip to the next.** `geçiş yürü -> koş` (`transition walk -> run`) adds the clip between
  them: steps go on, feet do not slide, the speed changes evenly.
- **Turns.** `dönüş bekle yürü koş, sol sağ` (`turn idle walk run, left right`) adds clips that go
  round: standing it steps about with the head first, walking and running it leans into the curve.
  Feet do not slide; how fast to turn it is written in the clip.
- **Every way.** `yön yürü koş, hepsi` (`direction walk run, all`) adds the same steps sideways,
  backwards and across, with the chest and the head still facing ahead: for aiming and sword fights.
- **Weapons in hand.** `adam: duruş tüfek tufek` (`stance rifle`) keeps a weapon up while the rest goes
  on: pistol, rifle, sword, sword and shield, or fists, aimed or lowered (`hazır`). The barrel stays on
  its mark while the body sways, both hands on it, also sideways, turning, and in borrowed clips.
- **Drawn, put away, reloaded.** `silah-çek` (`draw`) gets a pistol from the hip, a rifle from the back, a
  sword from its side; `kılıfla` (`holster`) puts it back, `kuşan` (`wear`) leaves it there, and `doldur`
  (`reload`) changes the magazine, also on the run.
- **Where it hurts.** `sarsıl, arkadan, kafa` (`hit, from-behind, head`): a blow from any side, on head, belly,
  shoulder or leg, light or hard. `öl` (`die`) falls back, forward, aside, to its knees or through the air, drops
  its weapon, and `doğrul` gets up from wherever it lies.
- **Cover.** `siper sandık` (`cover crate`) ducks behind a thing just as deep as it is high; `gözetle` (`peek`)
  looks and `siperden-ateş` (`cover-fire`) shoots over it or round its side, then hides again. `yat`, `sürün`
  (`prone`, `crawl`) go flat on the ground. From any of these, or a seat, it runs off or dies without standing up first. A gun never goes
  through a wall: it is drawn in to the chest where there is no room.
- **Wounded, and helped.** `topalla` (`limp`) walks with one bad leg, or bent over a wound: `topalla, karın`. `yaralı`
  (`wounded`) stands and holds it, `sar` (`bandage`) dresses it. `sürükle eda 3` (`drag eda 3`) pulls a fallen friend
  along by the shoulders, `sar eda` kneels beside it, and `kaldır eda` (`help-up eda`) gets it on its feet.
- **Grenade, stock and knife.** `fırlat bomba (6,0,0), kemerden` (`throw grenade ..., from-belt`) gets it from the
  belt with the free hand and throws it, on the run or from behind cover; `dipçik eda` (`butt eda`) strikes with the
  gun itself, `bıçakla bicak eda` (`knife bicak eda`) stabs and puts the knife away. Then it aims again.
- **Cars and motorbikes.** `bin araba` (`get-on car`) gets in by the door, back first, head down, legs swung in;
  `koltuk=yolcu` (`seat=passenger`) sits beside the driver. The driver's hands stay on the wheel and it turns as the
  car does; `ateş 3, camdan` (`shoot 3, out-window`) fires out of the side window, the driver with its outer
  hand while the other one keeps steering. `bin motor` swings a leg over a
  motorbike and reaches for the bars. `in araba` gets out. Shot in its seat, `öl` slumps it over the wheel or
  against its door and the car takes it along; `öl, dışarı` (`die, fall-out`) drops it out of its door, and off a
  motorbike it falls to the side. `siper araba` hides behind the car. From its seat `tut canta` turns round to
  the back seat for a bag and `bırak canta` leaves it on the seat beside; `ittir govde2, dışarı`
  (`shove ..., out-of-car`) pushes the one beside it out of its door. With the driver shot, `direksiyonu-kap`
  (`grab-wheel`) has the passenger lean over and steer; `içeri-çek govde, koltuk=arka-sol` (`pull-in`) reaches
  out to someone by the door, who gets in. `bin araba2, atla` (`get-on ..., leap`) jumps across from the seat it
  is in into another car or onto a motorbike alongside, even as both drive.
- **Farm work.** `odun-kes balta 3` (`chop`) splits wood over a block, `kaz kurek 3` (`dig`) digs and throws the
  earth aside, `tırmıkla tirmik 3` (`rake`) draws a rake over the ground, the tool in both hands; `tut kova,
  sapından` (`by-handle`) carries a bucket hanging upright from one hand.
- **Loads.** `tut cuval, omzunda` (`on-shoulder`) lifts a sack onto the shoulder, one hand on it, and walks
  with it; `dök kova` (`pour`) tips out a bucket held by its handle, the other hand under its bottom;
  `bırak odun, üstüne=kutuk` (`onto=`) puts a log right on top of a block, or of the log put there before.
- **Turning round.** `dön 180` (`turn-round 180`, `dön sağ 90`) steps round where the figure stands, on two legs
  or four; a walk
  that carries on (`devam`) another way turns into it over its first steps instead of all at once.
- **Barrows and stretchers.** `tut elarabasi, kollarından` (`by-handles`) lifts a wheelbarrow by its handles
  and pushes it on its rolling wheel wherever the figure walks, up a slope and down it too; `tut sedye, birlikte` (`together`), said by two,
  has them lift a stretcher between them and carry it level as they walk; round a corner the front one walks a
  path and the one behind goes in its steps with `takip govde` (`go-after`).
- **Loads on stairs.** A bucket, a sack or a box goes up the stairs with the figure; a stretcher rises and
  tips with the steps its two bearers stand on, and is set down on the steps under them.
- **Looking after a horse.** `tımar at` (`groom`) brushes its flank stroke after stroke, `yemle at` (`feed`)
  holds a palm under its muzzle, `yedek at` (`lead`) has it by the halter as the two walk on together.
- **Carts.** `koşum araba -> at` (`hitch`) harnesses a cart behind a horse: wherever the horse walks or gallops the
  cart trails after it on rolling wheels and turns as a trailer does; the driver holds the reins. Two horses can
  draw it side by side (`koşum araba -> at_govde at2_govde`); `dizgin-salla` and `dizgin-çek` (`shake-reins`, `pull-reins`)
  send them off and stop them.
- **Sleds.** Wolves or dogs draw a sled the same way (`koşum kizak -> k_govde k2_govde`); `bin kizak,
  koltuk=ayakta` (`seat=standing`) steps onto its runners at the back, upright, hands on the handlebar. One who
  gets off a moving sled stays where it got down.
- **Boats.** A vehicle called `tekne`, `kayık`, `sandal`, `kano`, `bot`, `boat` or `canoe` has no doors:
  `bin tekne` steps over its side from the jetty and sits, `in tekne` steps back out. `kürek kurek 3` (`paddle kurek 3`) takes the paddle in both
  hands and dips it right and left. Shot, `öl, dışarı` falls overboard; `içeri-çek` pulls a swimmer aboard.
- **Through the door, up the stairs.** With a weapon in hand `aç kapi` (`open door`) uses the free hand and keeps
  the weapon low; past the door it aims again, and on stairs and ramps it points up or down along them.
- **Horses and wolves.** Name fore and hind legs in the `figür` line and the same words move a
  beast: `yürü`, `tırıs`, `koş` (walk, trot, gallop), `saldır`, `şahlan`, `ye`, `ulu`, `öl` (bite,
  rear, eat, howl, die). Hooves stay where they land, on ramps and stairs too.
- **A page to show it.** `--html page.html` puts the moving scene, a viewer and your song into one file that opens
  in any browser, with nothing to install and no network: turn it, zoom in, pick a clip, turn the sound on. Put it on
  a web site and it works on phones too.
- **To the music.** Write times in beats (`0v..1v`), or give it a song: `--muzik song.mp3` and
  kımıltı finds the tempo and the first beat itself. `davula` follows the kick drum, hit by hit;
  `coşku` makes a motion grow in the chorus and calm down in the verse.
- **Ready-made moves.** `zıpla`, `salla`, `titre`, `nabız`: one word each.
- **Cameras.** Move a camera, make it look at a car (`bak araba`), preview through its eyes.
- **Straight into Godot.** `klip yürü, döngü` (`clip walk, loop`) arrives as a clip that already
  loops. Moves were compared with Godot 4.5, pose by pose. By default Godot's importer reads a clip at 30 moments
  a second and thins out its keys, so a curved path or a kicked ball can be up to 20 cm off for an instant;
  `--godot` also writes `out.glb.import`, which brings that down to 3 cm or less.
- **Several clips in one file.** `klip bekle`, `klip selamla`: the game engine plays the one it
  wants.

![Twelve moves of one game character, each written in one word](examples/karakter.gif)

![Aiming, shooting, backing up, strafing, climbing and swimming](examples/macera.gif)

![Sitting, carrying, pushing, sneaking, throwing, falling and getting up](examples/gunluk.gif)

![Taking a crate to a table, swinging a sword, throwing a ball](examples/tasima.gif)

![Through a door and shut behind, a chest opened and closed, a lever pulled](examples/kapi.gif)

![Over a low wall, up onto a crate and down again, a drawer, a door pulled open](examples/duvar.gif)

![Running over a wall, sliding under a bar, pulling itself up a high wall, stepping out of a door's way](examples/parkur.gif)

![Hanging from an edge and going along it, up a rope and down](examples/asili.gif)

![Shaking hands, a high five, helping someone up](examples/ikili.gif)

![Punches, a blocked kick, a shove, a takedown](examples/dovus.gif)

![Sword against shield, sword against sword, a cut ducked under](examples/kilic.gif)

![An archer draws and shoots; the arrow sticks in a shield](examples/okcu.gif)

![Getting on a horse and off, a cut at full gallop, a fall](examples/binici.gif)

![A face blinks, says a sentence and changes its mood; a hand makes a fist, points, gives a thumbs-up](examples/yuz.gif)

![A cape and a ponytail trail behind a run, swing round on a turn; a banner in the wind](examples/sarkan.gif)

![Eyes and head follow a bird; hands go along with talk; one is struck and winces](examples/bakis.gif)

![One recorded clip played by a child, a grown-up and a giant](examples/aktar.gif)

![Stands, walks, runs and stops, with the clips in between](examples/gecis.gif)

![Turns about on the spot, walks and runs round a curve](examples/donus.gif)

![Walks sideways, runs backwards, aims while going aside](examples/yonler.gif)

![Raises a rifle and fires, runs aside aiming, walks with sword and shield](examples/silahli.gif)

![Slings the rifle and draws a pistol, changes a magazine, draws sword and shield](examples/kusam.gif)

![Hides behind a crate, shoots over it and round it; goes crouched from it to a wall; is struck down there, and on a seat](examples/siper.gif)

![Limps, holds its belly and bandages its arm; drags a fallen friend by the shoulders; kneels beside it and dresses the wound](examples/yarali.gif)

![Throws a grenade from behind a crate; strikes with the stock and stabs with a knife; throws on the run](examples/bomba.gif)

![Opens a door with one hand and the rifle in the other, aims again past it and up the stairs; comes down; pulls a door open with a pistol](examples/baskin.gif)

![Gets into a car beside the driver and out again, fires out of the side window on a turn, swings a leg over a motorbike](examples/araba.gif)

![Shot in their seats: one slumps over, one falls out of the door, one fires from the back seat; the rider falls off the motorbike](examples/pusu.gif)

![Turns round for a bag on the back seat and puts it down, pushes the one beside out of the door, gets out of the car and onto the motorbike](examples/yolculuk.gif)

![The driver is shot and the passenger grabs the wheel; the driver pulls a friend in through the back door](examples/kacis.gif)

![Dives in from the edge, swims freestyle and climbs out on the far side; treads water; breaststroke](examples/yuzme.gif)

![Swims under the water; holds the edge and climbs out; tows a drowning one on its back](examples/kurtarma.gif)

![Chops wood on a block; digs and throws the earth aside; rakes; carries a bucket by its handle](examples/ciftlik.gif)

![Carries a sack on the shoulder; pours out a bucket; stacks logs on a block](examples/yuk.gif)

![Pushes a wheelbarrow with a stone in it, its wheel rolling](examples/elarabasi.gif)

![Turns round where it stands with a bucket; turns into each new way as it walks a square](examples/don.gif)

![Turns round with a bucket, a sack on the shoulder, a box in the arms](examples/donus_yuk.gif)

![A bucket, a sack and a box carried up the stairs; a stretcher tipping as two carry it up](examples/merdiven_yuk.gif)

![A wheelbarrow pushed up a slope and down again, its wheel on the ground](examples/yokus.gif)

![A horse turns round where it stands and turns into each new way it walks](examples/at_don.gif)

![Two lift a stretcher between them, carry it and set it down](examples/sedye.gif)

![Grooms a horse's flank; feeds it from the palm; leads it by the halter](examples/bakim.gif)

![Steps onto the back of a sled two wolves draw; a passenger sits in front round a bend; gets off as it goes](examples/kizak.gif)

![The driver shakes the reins and two horses set off; pulls them in and they stop; two horses round a bend](examples/arabaci.gif)

![A horse draws a cart round a bend; gallops with two aboard; the driver gets down; shot, falls off](examples/atarabasi.gif)

![Gets into a boat from the jetty and paddles off; pulls a swimmer aboard; shot, falls overboard; gets out onto the jetty](examples/tekne.gif)

![Struck on head, belly and leg; falls on its face and gets up; dies and drops its rifle](examples/vurulma.gif)

![A deer, a pig and a fox play the clips of a wolf](examples/suru.gif)

![A one-piece rider on a one-piece horse, both with skeletons](examples/binek.gif)

![Strafes, shoots, climbs a ladder and walks along the top of the wall](examples/macera_tirman.gif)

![A one-piece character with a skeleton plays the ready-made moves](examples/iskelet.gif)

| A wolf's gaits and moves | A horse gallops up a ramp and rears |
| --- | --- |
| ![](examples/kurt.gif) | ![](examples/at.gif) |

![A figure climbs a staircase step by step, crosses the landing and walks down a ramp](examples/merdiven.gif)

| Walk to run | To the beat | Ready-made moves |
| --- | --- | --- |
| ![](examples/yuru_kos.gif) | ![](examples/muzik.gif) | ![](examples/hazir.gif) |

With sound: [`examples/muzik_sesli.mp4`](examples/muzik_sesli.mp4). The sample songs are made from
scratch by [`tools/make_songs.py`](tools/make_songs.py).

Some of these scenes with their scripts in English: [`examples/en`](examples/en), and
[live, in 3D](https://cykaan.github.io/kimilti/).

## Commands

```text
kimilti anim scene.glb motion.kpr -o out.glb      add motion to any .glb or .fbx
kimilti build model.sculta motion.kpr -o out.glb   model with Sculta-TR, then move it
kimilti build both.kimilti -o out.glb             model and motion in one file
kimilti convert hero.fbx -o hero.glb              the model as a .glb, nothing added
kimilti nodes scene.glb                           the parts a script can move
kimilti tempo song.mp3                            a song's tempo, first beat, quiet and loud parts
kimilti spec                                      the whole script language, Turkish and English
kimilti spec --en                                 the same, English words only
kimilti demo                                      a model and a script to start from
```

Previews: `-p frames.png`, `--gif preview.gif`, `--html page.html` (3D, with sound), `--camera <node>`, `--clip <name>`, with the
model's own textures (PNG and JPEG) and colours. Every motion,
example and option: [the script language in English](src/spec_en.txt), and
[the full guide](docs/REHBER.md) (mostly Turkish, with English notes).

## What it won't do

- **It isn't a modelling tool.** Shapes come from [Sculta-TR](https://github.com/cykaan/sculta-tr)
  or any `.glb`. kımıltı runs Sculta-TR as a separate program and only reads the `.glb` it writes.
- **It doesn't capture motion.** No video-to-animation and no mocap: motion is what you write.
- **It isn't a game engine.** It writes standard glTF animation; your engine plays it.

If a motion looks wrong, [open an issue](https://github.com/cykaan/kimilti/issues/new/choose) with
the script line. New ready-made moves are the most welcome contribution of all
([CONTRIBUTING.md](CONTRIBUTING.md)).

## Install

Download the file for your computer from the [latest release](https://github.com/cykaan/kimilti/releases/latest),
unpack it and run `kimilti` in a terminal:

| Computer | File |
| --- | --- |
| Windows | `kimilti-windows-x64.zip` |
| Mac with Apple silicon (M1 and later) | `kimilti-macos-apple-silicon.tar.gz` |
| Mac with an Intel processor | `kimilti-macos-intel.tar.gz` |
| Linux | `kimilti-linux-x64.tar.gz` or `kimilti-linux-arm64.tar.gz` |

The programs are built on GitHub from the source here, with checksums in `SHA256SUMS`. They are not signed, so
Windows and macOS may ask before running one the first time.

Or build it yourself with [Rust](https://rustup.rs):

```sh
cargo install --git https://github.com/cykaan/kimilti
```

`kimilti build` also needs the `sculta` program from [Sculta-TR](https://github.com/cykaan/sculta-tr)
on your PATH (or `--sculta <path>`); `kimilti anim` needs nothing else. Formerly called *kipir*;
the old `kipir` command was removed in 1.0.

## Standing on

[Forma](https://github.com/wrong-nebula/sculta) (now sculta) by
[wrong-nebula](https://github.com/wrong-nebula), which showed that a heavy 3D tool can be a tiny
program an agent drives. It had no motion; kımıltı started there. And
[glTF](https://www.khronos.org/gltf/) by Khronos, the format every engine already reads.

## Made in Türkiye

Made in Türkiye 🇹🇷 by [Kaan](https://github.com/cykaan) ([@themightybok](https://x.com/themightybok)),
who also makes [Fl0wers](https://github.com/cykaan/fl0wers) (real cities as game levels) and
[Sculta-TR](https://github.com/cykaan/sculta-tr) (3D modelling for agents, Turkish first).

The `.glb`, `.gif` and `.mp4` files you make are yours. Credit is never required, but a
"Made with kımıltı" line makes my day:

[![Made with kımıltı](assets/made-with-kimilti.svg)](https://github.com/cykaan/kimilti)

Badge code and the dark version: [full guide](docs/REHBER.md#kredi--credit).

## License

MIT OR Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
Use it in any project, open or closed. The kımıltı name and logo are not licensed with the code
([TRADEMARKS.md](TRADEMARKS.md)).

© 2026 Kaan and the kımıltı contributors.
