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
| `assets/atlas/*.png`, `*.txt` | `crates/art` | `cargo run --release -p xtask -- art` (a minute or two on 4 cores, less when few models changed; the cache is in `target/sprites`) |
| `assets/audio/*.ogg` | `crates/synth` | `cargo run --release -p xtask -- audio` (seconds; needs `ffmpeg` to encode) |
| `data/maps/*.txt` | `crates/data/src/places.rs`; Sarepta and the open shore were edited as text | `cargo run --release -p xtask -- maps` |
| `docs/screenshots/*.jpg` | `docs/screenshots/*.jsonl` | `docs/screenshots/make.sh` (needs `ffmpeg`) |

The game reads only the committed output and never runs the art code. Rebuild
after changing a source, and commit both together. `assets/atlas/list.rs` is
written by the packer too, and tells the game which pages to build in. A test
fails if a building, tier or button has no picture, or if a map is out of date.

## Where to change a picture

| File in `crates/art/src` | What it holds |
|---|---|
| `brush.rs` | Brush and ink lines for the maps |
| `ornament.rs` | Phoenician borders, palmettes and winged discs |
| `trace.rs` | The ray tracer: shapes, materials, sun and sky light, shadows |
| `models.rs` | Buildings, house tiers, trees, rocks; the shared palette is at the top |
| `figure.rs` | People: bones and joints, bodies, clothes, hair and beards, and what each kind carries |
| `soft.rs` | Rounded shapes that melt into each other and fall in folds, for bodies and cloth |
| `people.rs` | Carts, donkeys, ferries, boats, and ships with their crews |
| `cache.rs` | Skips models that have not changed since the last run |
| `tiles.rs` | Ground, water, coast masks, roads, fire and smoke |
| `uiart.rs` | Frames, buttons, signs and icons |
| `chart.rs` | The chart of the Mediterranean, from hand-entered coastlines and rivers |
| `realm.rs` | Marks, flags and badges of the nations |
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
add a person: a kit and a burden in `figure.rs`, a name in `pack.rs`. A test
fails if anything carried cuts through the body.

## Conventions

- A tile is 1 unit wide and `z` points up. At double size a tile is 128 x 64 pixels.
- `x` runs down to the right of the screen and `y` down to the left. Visitors
  see the `+y` face, which the sun lights, and the shaded `+x` face.
- A sprite's origin is the top corner of its first tile. Atlas indexes list
  `name page x y width height offset-x offset-y`.
- Shadows are separate sprites named `shadow/...`, drawn on the ground first.
- Three atlases hold the same names at tile widths 32, 64 and 128.
- Colours use straight alpha.

## Where to change a sound

| File in `crates/synth/src` | What it holds |
|---|---|
| `instruments.rs` | Plucked lyre, reed pipe, frame drum, cymbal, horn, echo |
| `music.rs` | Eight pieces: menu, calm, lively, uneasy, war, and three slow ones: incense, rains, still |
| `effects.rs` | Clicks, building, fire, coins, ships; sea, birds, town and rain backgrounds |

`cargo run --release -p xtask -- audio music_calm --wav` makes one sound only and
keeps an uncompressed copy. Backgrounds and music loop without a seam, which a
test checks.

The scales and rhythms are invented. Nobody knows how Phoenician music sounded.
