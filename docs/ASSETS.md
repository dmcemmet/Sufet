# Assets and their sources

No picture or sound in this game was drawn, recorded or downloaded. Each is
made by a program in this repository, so the source of every asset is code,
under the same MIT licence as the rest. The only outside files are three
typefaces in `assets/fonts`, under the SIL Open Font License kept beside them:
Metamorphous for headings, Gabriela for all other text, and Cinzel for the name
of the game. Each has every Polish letter; a test checks that. They come in one
weight, so `Assets::set_type` widens the strokes for bold text.

| Output, committed | Source | Rebuild with |
|---|---|---|
| `assets/atlas/*.webp`, `*.txt` | `tools/art` | `cargo run --release -p xtask -- art` (a minute when few models changed, a quarter of an hour for all of them on 4 cores; the cache is in `target/sprites`) |
| `assets/icon/*` | `tools/art/src/icon.rs` | `cargo run --release -p xtask -- icon` |
| `assets/steam/*` | `tools/xtask/src/library.rs`: a view of the demonstration town, and the name | `cargo run --release -p xtask -- library` (needs `ffmpeg`) |
| `assets/audio/*.ogg` | `tools/synth` | `cargo run --release -p xtask -- audio` (seconds; needs `ffmpeg` to encode) |
| `data/maps/*.txt` | `data/places.ron`; the open shore was edited as text | `cargo run --release -p xtask -- maps` |
| `docs/screenshots/*.jpg` | `docs/screenshots/*.jsonl` | `docs/screenshots/make.sh` (needs `ffmpeg`) |

The game reads only the committed output and never runs the art code. Rebuild
after changing a source, and commit both together. `assets/atlas/list.rs` is
written by the packer too, and tells the game which pages to build in. A test
fails if a building, tier or button has no picture, or if a map is out of date.

## Keeping the game small

Pictures and sounds are nine tenths of what a player downloads.

- **Pages are WebP**, packed without loss after colours were rounded to a step or
  two of 256 (`near_lossless`). That is half the size of PNG. Compared as they
  appear on the screen, no pixel of 7,500 sprites moved by more than 8 of 256,
  and the mean is under 1.
- **Smaller zooms are not in the files** where they are only the largest one made
  half as large: the packer leaves those pages out, `list.rs` says how many, and
  `Assets::load` makes them. Ground, roads, small icons and signs are drawn anew
  for each zoom and are kept.
- **Sounds are Ogg Vorbis at quality 3.** Higher made the music half as large
  again.
- **macOS keeps them once.** That download holds a program for each kind of Mac.
  They are built with `--features apart` and read the files from the
  application's folder (`crates/shelf`).

## Keeping the repository small

The atlas is about 28 MB, and Git keeps every version of it for ever. By the end
of 2026 old versions made up most of a 500 MB repository, so the history was
rewritten: **commits from before then name their pictures and sounds, but no
longer hold them**. Their code is all there to read and compare, but those
commits do not build, because the game takes its pictures in when it compiles.

So that it does not happen again:

- Commit the atlas, the sounds and the screenshots once, when a piece of work is
  done, not after each try. `examples/sheet` shows a model without the atlas.
- A change to `trace.rs` or `soft.rs` redraws everything and costs the whole
  28 MB. Gather such changes.
- `docs/screenshots/make.sh` retakes all pictures. Run it for a release.

## Where to change a picture

| File in `tools/art/src` | What it holds |
|---|---|
| `brush.rs` | Brush and ink lines for the maps |
| `ornament.rs` | Phoenician borders, palmettes and winged discs |
| `miniature.rs` | The game as a small painting, on the screen of the drawn Steam Deck |
| `gods.rs` | Melqart, Astarte, Eshmun and Baal Shamem on steles, after what their worshippers carved: the lion of Amrit, the sphinx throne of Sidon, the snake staff of the temple of Eshmun, the stele of Baal from Ugarit |
| `trace.rs` | The ray tracer: shapes, materials, sun and sky light, shadows |
| `models.rs` | The shared palette, and parts such as walls, doors and jars. In `models/`: `homes`, `land` (water, farms, clay), `crops` (fields, gardens, orchards, the hunters' lodge), `street` (workshops, stores, services), `nature` (trees and rocks) |
| `realm.rs` | More parts. In `realm/`: `crafts`, `culture` (temples and venues), `grounds` (beauty), `guard` (army and boats), `mansions`, `monuments` |
| `figure.rs` | People: bones and joints, bodies, clothes, hair and beards; `figure/gear.rs` holds what each kind carries |
| `soft.rs` | Rounded shapes that melt into each other and fall in folds, for bodies and cloth |
| `beasts.rs`, `game.rs` | The beasts that heroes fight, and the herds that hunters follow |
| `people.rs` | Carts, donkeys, ferries, boats, and ships with their crews |
| `cache.rs` | Skips models that have not changed since the last run |
| `tiles.rs` | Ground, water, coast masks, roads, fire, smoke, clouds, birds, fish and the glints on the sea |
| `gamepad.rs` | The two controllers of the options, in basalt, bronze and gold; their shapes drawn by hand after measures from Valve's [line art of the Steam Deck](https://partner.steamgames.com/doc/steamhardware/steamdeck/svg) and a [photograph of an Xbox controller](https://www.xbox.com/en-US/accessories/controllers/xbox-wireless-controller); `--example pads` shows them without the atlas |
| `icon.rs` | The icon of the program, for three systems |
| `uiart.rs` | Frames, buttons, signs and icons |
| `chart.rs` | The chart of the Mediterranean, from hand-entered coastlines and rivers (`chart/coasts.rs`) and painted marks (`chart/marks.rs`) |
| `pack.rs` | The list of all sprites, and the atlas packer |

To see a model without rebuilding everything:

    cargo run --release -p art --example sheet -- temple,granary/3 out/look.png
    cargo run --release -p art --example sheet -- houses out/houses.png
    cargo run --release -p art --example sheet -- people out/people.png
    cargo run --release -p art --example sheet -- one out/one.png 256 dancer:0 mason:2
    cargo run --release -p art --example sheet -- ships out/ships.png
    cargo run --release -p art --example chart out/chart.png

A number after the slash is the stage, such as how full a granary is; 256 draws
twice as large as the game does, and `:2` turns a person that many eighths. To
add a person: a kit in `figure.rs`, a burden in `figure/gear.rs`, a name in `pack.rs`. A test
fails if anything carried cuts through the body.

## Conventions

- A tile is 1 unit wide and `z` points up. At double size a tile is 128 x 64 pixels.
- `x` runs down to the right of the screen and `y` down to the left. Visitors
  see the `+y` face, which the sun lights, and the shaded `+x` face.
- A sprite's origin is the top corner of its first tile. Atlas indexes list
  `name page x y width height offset-x offset-y`.
- Shadows are separate sprites named `shadow/...`, drawn on the ground first.
- Three atlases hold the same names at tile widths 32, 64 and 128. The two
  smaller ones are mostly made as the game starts.
- Colours use straight alpha.

## Where to change a sound

| File in `tools/synth/src` | What it holds |
|---|---|
| `instruments.rs` | Plucked lyre, reed pipe, frame drum, cymbal, horn, echo |
| `music.rs` | Thirteen pieces: menu; calm and orchard for a quiet city; lively and caravan for a busy one; feast; uneasy and elders for trouble; war; and slow ones: incense, rains, still, voyage |
| `effects.rs` | Clicks, building, fire, coins, ships; sea, birds, town and rain backgrounds |
| `places.rs` | 37 sounds of work and life, files `at_*.ogg`: hammer, loom, potter's wheel, goats, carts, voices; and the wind |

`cargo run --release -p xtask -- audio music_calm --wav` makes one sound only and
keeps an uncompressed copy. Backgrounds and music loop without a seam, which a
test checks.

A building names its sound in `data/buildings.ron` (`sound: Some(hammer)`). The
names are the list `Noise` in `crates/sim/src/defs.rs`; a new one needs a line
there, one in `crates/audio` and a function in `places.rs`.

To hear a city without playing it:

    cargo run --release -p xtask -- listen --music --out out/town.wav
    cargo run --release -p xtask -- listen out/city.world --at 40,40 --zoom 2

This mixes what the game would play at that spot, at the same moments and
levels, and prints what is heard and from where.

The voices speak no language. The scales and rhythms are invented. Nobody knows how Phoenician music sounded.
