# Contributing to kımıltı

Contributions are very welcome! The most wanted ones:

- **Ready-made moves.** One word that does something good, like `zıpla` or `nabız`.
- **Examples.** A scene and a script that show off a motion, with its GIF.
- **Fixes** for motions that look wrong, with the script line.
- **English and Turkish keywords** that read more naturally.

See [`ROADMAP.md`](ROADMAP.md) for what's planned. Issues and pull requests can be written in
English or Turkish. / *Türkçe de yazabilirsiniz.*

## Build & Test

```bash
cargo fmt --all                          # format
cargo clippy --all-targets -- -D warnings  # lint
cargo test --release                     # unit and integration tests
cargo run --release -- anim examples/oda.glb examples/oda.kpr -o oda.glb --gif oda.gif
python3 scripts/check_local_paths.py     # no paths from your own computer
python3 scripts/check_secrets.py         # no keys or tokens
```

CI runs all of these and scans every commit for secrets.

## Repo Layout

- `src/lang.rs`: the script language (Turkish and English keywords); `kimilti spec` prints it. A new word goes into
  `SPEC` in `src/lib.rs` and, in English, into `src/spec_en.txt`
- `src/demo/`: the model and script of `kimilti demo`
- `src/anim.rs`: motions, paths, walks and runs, chains, bones and skin
- `src/act.rs`: game character moves, each a short table of key poses
- `src/beast.rs`: four-legged figures: their gaits and moves
- `src/settle.rs`: takes the parts a script names out of the nodes exporters wrap a scene in
- `src/rig.rs`: one-piece characters: finds their bones and has them follow the moves
- `src/climb.rs`: footsteps of walks over slopes and stairs
- `src/beat.rs`: tempo, first beat and kick-drum detection for `--muzik`
- `src/glb.rs`, `src/render.rs`, `src/gif.rs`: reading and writing `.glb`, the frame preview, the GIF
- `src/page.rs`, `src/page.html`: `--html`, the scene as one web page, with its own small WebGL viewer
- `src/build.rs`: `kimilti build`, which runs Sculta-TR and then adds the motion
- `src/anim/borrow.rs`: a figure plays another model's clip (`oyna`)
- `src/fbx.rs`: skeletons and clips out of `.fbx` files; `src/fbx/skin.rs`: meshes and materials
- `src/unpack.rs`: opens models packed with meshopt
- `src/image.rs`: the PNG and JPEG textures the preview draws
- `examples/`: scenes, scripts and the GIFs in the README (`scripts/example_gifs.py` draws them anew)
- `examples/en/`: some of them with English names and words; `scripts/site.py` makes the live examples from these
- `tests/`: integration tests; `tools/make_songs.py` makes the sample songs from scratch
- `docs/`: the [full guide](docs/REHBER.md)
- `graphify-out/`, `CLAUDE.md`, `.claude/`: a map of the code for AI assistants, made by
  [graphify](https://pypi.org/project/graphifyy/). Optional: `uv tool install graphifyy`, then
  `graphify update .` after changing code

## Five Rules to Keep in Mind

1. **Same input, same bytes.** An animation depends only on its scene, script and song. No clocks,
   no random seeds from the system.
2. **One line, one motion.** A new motion should read like a sentence and come in Turkish and
   English. If it needs a paragraph of options, it probably wants a better default.
3. **Standard glTF only.** The output must play in Blender, Unity, Unreal, Godot and three.js
   without a plugin.
4. **No code linking to Sculta-TR.** kımıltı runs Sculta-TR as a separate program and only reads the
   `.glb` files it writes. Sculta-TR is GPL; kımıltı stays MIT OR Apache-2.0.
5. **Small and headless.** No GPU, no window, no network. If your change makes the binary noticeably
   bigger or slower, say so in the PR with the numbers.

## Sending Changes

- **Bug fix or small improvement?** Just open a PR with a test or an example that shows it.
- **New motion or keyword?** Add it to the language in both Turkish and English, add an example,
  and attach the GIF.
- **Big new feature?** Open an issue first so we agree on the shape before you spend time building it.
- **Sign off every commit** with `git commit -s` (the
  [Developer Certificate of Origin](https://developercertificate.org/)): it says you have the
  right to send the change under the project's licence. No other agreement is needed, and the
  copyright of your contribution stays with you.
- **AI-assisted work is welcome.** You sign off the commits in your own name, so read what you
  send.
- **Never commit access tokens, passwords or `.env` files.** A key committed once stays in the
  history even after it is removed, so revoke it.
- **Third-party code and audio:** say where it comes from and under which licence. Code must be
  permissive (MIT, Apache-2.0, BSD, ISC, Zlib and the like), no GPL or AGPL. Audio must be your own
  or freely licensed.

## License

MIT OR Apache-2.0 ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)).
Contributions are licensed the same way. The kımıltı name and logo are not licensed with the code
([`TRADEMARKS.md`](TRADEMARKS.md)).
