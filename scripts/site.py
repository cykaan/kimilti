# SPDX-License-Identifier: MIT OR Apache-2.0
"""Makes the live examples: one page per scene in examples/en, and a front page that shows them with
their scripts. .github/workflows/pages.yml puts them on GitHub Pages.

    python3 scripts/site.py out-folder [--kimilti path/to/kimilti]     (sculta has to be on PATH)"""
import html, pathlib, re, shutil, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent.parent
REPO = "https://github.com/cykaan/kimilti"
# Scene: (what it shows, the clip that is shown with its lines; None: it has one alone).
SCENES = {
    "fight": ("Punches, a kick, a fall", "punches"),
    "horse": ("Up the ramp at a gallop", None),
    "escape": ("The passenger grabs the wheel", "grab_wheel"),
    "parkour": ("Over the wall, under the bar", "parkour"),
    "cart": ("A horse and cart", "get_on_and_go"),
    "archer": ("An arrow into a shield", "into_shield"),
    "swim": ("Dive, swim, climb out", "dive_swim_out"),
    "door": ("Through the door and shut it", "through_door"),
    "catch": ("Throw and catch", "throw_catch"),
    "swords": ("Sword against sword", "sword_to_sword"),
    "wolf": ("A wolf walks, runs, howls", "run"),
    "cape": ("A cape that swings by itself", "run_stop"),
    "boat": ("Into the boat and away", "paddle_off"),
    "cover": ("A firefight from cover", "firefight"),
    "sled": ("Two wolves and a sled", "get_on_and_go"),
    "stairs": ("Up the stairs, down the ramp", None),
    "face": ("Talks, blinks, smiles", "talk"),
    "music": ("To the beat of a song (with sound)", None),
    "car": ("Gets in and drives", "into_car"),
    "rescue": ("Tows a swimmer to safety", "rescue"),
    "rider": ("A charge on horseback", "charge"),
    "stretcher": ("Two carry a stretcher", "stretcher"),
    "farm": ("Chops wood", "chop"),
}
SONGS = {"music": "ritim_sarki.mp3"}

STYLE = """
:root { --ink: #1d2a44; --mint: #bff0e4; --orange: #c8500c; --paper: #fff; color-scheme: light }
* { box-sizing: border-box }
body { margin: 0; background: var(--mint); color: var(--ink); font: 400 17px/1.5 ui-rounded, "SF Pro Rounded", "Nunito", system-ui, sans-serif }
main, header { max-width: 1160px; margin: auto; padding: 0 20px }
header { padding-top: 28px; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr); gap: 36px; align-items: center }
h1 { font-size: clamp(40px, 7vw, 68px); line-height: 1; margin: 0 0 14px; letter-spacing: -.02em }
h1 img { width: 1.25em; vertical-align: -.32em; margin-right: .12em }
h2 { font-size: 30px; margin: 52px 0 6px }
h3 { font-size: 19px; line-height: 1.25; margin: 0 }
p { margin: 0 0 16px; max-width: 62ch }
a { color: inherit }
a:focus-visible { outline: 3px solid var(--orange); outline-offset: 3px; border-radius: 6px }
.go { display: inline-block; background: var(--ink); color: #fff; text-decoration: none; font-weight: 650; padding: 12px 22px; border-radius: 26px; margin: 4px 14px 12px 0 }
.go + a { font-weight: 650; white-space: nowrap }
pre { margin: 0; background: var(--ink); color: #f4f1e8; border-radius: 12px; padding: 12px 14px; font: 500 13px/1.6 ui-monospace, "SF Mono", Menlo, Consolas, monospace; overflow-x: auto }
pre b { color: #ffa36b; font-weight: 500 } pre i { color: #ffd257; font-style: normal } pre u { color: #8fe3cf; text-decoration: none }
figure { margin: 0; background: var(--paper); border-radius: 20px; overflow: hidden }
figure iframe { display: block; width: 100%; height: 400px; border: 0 }
figure pre { border-radius: 0; padding: 16px 20px; font-size: 15px }
ul { list-style: none; margin: 22px 0 60px; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 330px), 1fr)); gap: 20px }
li { background: var(--paper); border-radius: 20px; overflow: hidden; display: flex; flex-direction: column }
li a { display: block; text-decoration: none }
.live { height: 230px; background: #eceef2 }
.live iframe { display: block; width: 100%; height: 100%; border: 0; pointer-events: none }
li div { padding: 14px 16px 16px; display: grid; gap: 10px; align-content: start }
li h3 a::after { content: " \\2192"; color: var(--orange) }
@media (max-width: 860px) { header { grid-template-columns: minmax(0, 1fr); gap: 22px } figure iframe { height: 340px } }
"""


def motion(name):
    return (HERE / f"examples/en/{name}.kimilti").read_text().split("--- motion ---\n", 1)[1]


def lines(name, clip):
    """What makes the clip, without the lines that name the parts of a figure."""
    text = motion(name)
    if clip:
        text = re.split(r"(?m)^clip ", text.split(f"\nclip {clip}", 1)[1], maxsplit=1)[0].split("\n", 1)[1]
    skip = r"figure |attach |bone |skin |dangle |stance |fps "
    return [l for l in text.strip().splitlines() if l and not re.match(skip, l)]


def painted(line):
    line = html.escape(line, quote=False)
    line = re.sub(r"^([\w-]+):( *)([\w-]+)", r"<b>\1</b>:\2<i>\3</i>", line)
    return re.sub(r"(?<![\w.])(-?[\d.]+(?:\.\.[\d.]*)|\.\.[\d.]+)", r"<u>\1</u>", line)


def code(name, clip, most=5):
    all_ = lines(name, clip)
    return "<pre>" + "\n".join(map(painted, all_[:most])) + ("\n…" if len(all_) > most else "") + "</pre>"


def main():
    args = sys.argv[1:]
    kimilti = str(HERE / "target/release/kimilti")
    if "--kimilti" in args:
        at = args.index("--kimilti")
        kimilti = args[at + 1]
        del args[at : at + 2]
    if len(args) != 1:
        sys.exit(__doc__)
    out = pathlib.Path(args[0])
    out.mkdir(parents=True, exist_ok=True)
    for name in ["pass", *SCENES]:
        song = ["--muzik", HERE / "examples" / SONGS[name]] if name in SONGS else []
        made = out / f"{name}.glb"
        subprocess.run([kimilti, "build", HERE / f"examples/en/{name}.kimilti", "-o", made, "--html", out / f"{name}.html", "--quiet", *song], check=True)
        made.unlink()
    shutil.copy(HERE / "assets/logo.png", out / "logo.png")
    shutil.copy(HERE / "assets/social-preview.png", out / "social.png")
    cards = []
    for name, (what, clip) in SCENES.items():
        to = f"{name}.html" + (f"#{clip}" if clip else "")
        cards.append(
            f'<li><a href="{to}" class="live" data-scene="{name}.html#card&amp;{clip or ""}" tabindex="-1" aria-hidden="true"></a>'
            f'<div><h3><a href="{to}">{what}</a></h3>{code(name, clip)}</div></li>'
        )
    say = "Write what should move in a few lines of text and get an animated .glb for Blender, Godot, Unity, Unreal or three.js."
    (out / "index.html").write_text(f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>kımıltı: animation from a few lines of text</title>
<meta name="description" content="{say}">
<meta property="og:title" content="kımıltı: animation from a few lines of text">
<meta property="og:description" content="{say}">
<meta property="og:image" content="https://cykaan.github.io/kimilti/social.png">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="logo.png">
<style>{STYLE}</style>
</head>
<body>
<header>
<div>
<h1><img src="logo.png" alt="">kımıltı</h1>
<p>{say}</p>
<p>Two lines make this scene. Drag it to look from another side.</p>
<a class="go" href="{REPO}/releases/latest">Download</a> <a href="{REPO}">Source on GitHub</a>
<p>One small program for Windows, macOS and Linux. Free and open source.</p>
</div>
<figure><iframe src="pass.html" title="Two figures pass a ball, in 3D"></iframe>{code("pass", "pass")}</figure>
</header>
<main>
<h2>Every scene opens in 3D</h2>
<p>Turn it, zoom in, and pick a clip. The lines under each one are part of its script; the <a href="{REPO}/tree/main/examples/en">whole scripts</a> also name the arms and legs of each figure.</p>
<ul>
{chr(10).join(cards)}
</ul>
</main>
<script>
// Only the scenes on the screen are running: a browser keeps no more than some sixteen of them at once.
const near = new IntersectionObserver(all => all.forEach(({{ target, isIntersecting }}) => {{
  if (isIntersecting === !!target.firstChild) return;
  if (!isIntersecting) return target.replaceChildren();
  const frame = document.createElement("iframe");
  frame.src = target.dataset.scene; frame.tabIndex = -1;
  target.append(frame);
}}), {{ rootMargin: "80px" }});
document.querySelectorAll(".live").forEach(a => near.observe(a));
</script>
</body>
</html>
""")
    print(f"{len(SCENES) + 1} scenes in {out}")


main()
