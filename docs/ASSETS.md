# Assets and their sources

No picture or sound in this game was drawn, recorded or downloaded. Each is
made by a program in this repository, so the source of every asset is code,
under the same MIT licence as the rest. The only outside files are two
typefaces in `assets/fonts` (Cinzel and Alegreya Sans), under the SIL Open
Font License kept beside them.

| Output, committed | Source | Rebuild with |
|---|---|---|
| `assets/atlas/*.png`, `*.txt` | `crates/art` | `cargo run --release -p xtask -- art` (about a minute on 4 cores) |
| `assets/maps/*.txt` | `crates/xtask/src/mapgen.rs` | `cargo run -p xtask -- maps` |

The game reads only the committed output and never runs the art code. Rebuild
after changing a source, and commit both together.

## Where to change a picture

| File in `crates/art/src` | What it holds |
|---|---|
| `trace.rs` | The ray tracer: shapes, materials, sun and sky light, shadows |
| `models.rs` | Buildings, house tiers, trees, rocks; the shared palette is at the top |
| `people.rs` | Walkers, carts, donkeys, boats and ships, with their walk cycles |
| `tiles.rs` | Ground, water, coast masks, roads, fire and smoke |
| `uiart.rs` | Frames, buttons, signs and icons |
| `pack.rs` | The list of all sprites, and the atlas packer |

To see a model without rebuilding everything:

    cargo run --release -p art --example sheet -- temple,granary/3 out/look.png
    cargo run --release -p art --example sheet -- houses out/houses.png
    cargo run --release -p art --example sheet -- people out/people.png

A number after the slash is the stage, such as how full a granary is.

## Conventions

- A tile is 1 unit wide and `z` points up. At double size a tile is 128 x 64 pixels.
- `x` runs down to the right of the screen and `y` down to the left. Visitors
  see the `+y` face, which the sun lights, and the shaded `+x` face.
- A sprite's origin is the top corner of its first tile. Atlas indexes list
  `name page x y width height offset-x offset-y`.
- Shadows are separate sprites named `shadow/...`, drawn on the ground first.
- Three atlases hold the same names at tile widths 32, 64 and 128.
- Colours use straight alpha.
