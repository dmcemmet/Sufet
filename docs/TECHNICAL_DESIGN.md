# Technical design

How the prototype is built. Plans that are not built yet are marked **planned**.

Contents:
[1 Principles](#1-principles) ·
[2 Workspace](#2-workspace) ·
[3 Libraries](#3-libraries) ·
[4 Simulation](#4-simulation) ·
[5 Data files](#5-data-files) ·
[6 Rendering](#6-rendering) ·
[7 Interface](#7-interface) ·
[8 Sound](#8-sound) ·
[9 Testing](#9-testing) ·
[10 Saves](#10-saves) ·
[11 Speed](#11-speed) ·
[12 Platforms](#12-platforms)

---

## 1. Principles

1. **The simulation is a library.** It knows nothing of windows, files, clocks,
   sound or drawing.
2. **Same input, same result.** A seed and a list of orders give bit-identical
   state on every platform.
3. **One way in.** The mouse, scripts and the computer player all change the city
   through the same `Command` type.
4. **Pictures need no GPU.** Any state can be drawn to a PNG on a machine with no
   display and no graphics driver.
5. **Rules live in data.** Costs, chains and tiers are files, not code.

```
 mouse, keys --+
 script -------+--> Command --> [ sim ] --> events --> messages, sound cues, trace
 steward ------+                   |
                                   v read only
                           scene + ui --> DrawList
                                              |
                              +---------------+--------------+
                              v                              v
                             gpu                          raster
                           (window)                  (PNG, or no GPU)
```

## 2. Workspace

The game is in `crates/`. What makes its maps, art and sound, and what tries it, is
in `tools/`. Nothing in `crates/` needs anything in `tools/` outside of its tests.

| Crate | Responsibility | Uses |
|---|---|---|
| `shelf` | Finds pictures and sounds: in the program, or beside it on macOS | – |
| `words` | Languages: the catalogue, plurals, numbers | – |
| `sim` | All rules and state | `serde`, `postcard`, `rmp-serde`, `xxhash-rust` only |
| `data` | Data files built in and checked; map generator; the rules of the map editor | `sim` |
| `scene` | Camera, choice of pictures, depth order, text → `DrawList` | `sim` |
| `kit` | Widgets, layout and scrolling, for any game | `scene`, `words` |
| `ui` | Menus, campaign, city screen, saves; input → `Command` | `kit`, `scene`, `data`, `words` |
| `raster` | `DrawList` → pixels, in memory | `scene` |
| `gpu` | `DrawList` → window, with `wgpu` | `scene` |
| `audio` | Cues, backgrounds and music → sound card | – |
| `app` | The game: window, main loop, folders | all above |

| Tool | Responsibility | Uses |
|---|---|---|
| `harness` | Scripts, pictures, metrics, computer player, made-up missions | `ui`, `raster` |
| `proof` | What tests and tools share: the statements that must always hold, pressing a control by name, a disk in memory | `sim`, `ui` |
| `art`, `synth` | Make the pictures and sounds | – |
| `xtask` | Runs `art`, `synth` and the map generator; gathers texts to translate | those |

Three things tests want to know can only be noted inside the game: where each text
was drawn, which texts lacked a translation, and what a graphics card draws without
a window. They lie behind a feature named `proof`, which only tests and tools turn
on. `tools/xtask/tests/apart.rs` fails if a tool or that feature gets into the game.

| Profile | For | What is special |
|---|---|---|
| `release` | Playing at home, running the tools | Builds quickly |
| `trial` | Tests | As fast, but stops at every overflow and broken assumption |
| `dist` | Players' downloads | Optimised across all crates, without symbols. Slow to build |

`cargo build` and `cargo run` alone mean the game; give `-p harness` or `-p xtask`
for a tool.

`harness` never depends on `gpu`, `audio` or a window library, so it builds and
runs anywhere.

A file with parts of its own has a folder of the same name beside it.

In `sim`:

| Files | Work |
|---|---|
| `world.rs`, `world/` | The state; events, scenarios, the ground, and what is worked out again after a change (`caches.rs`) |
| `commands.rs`, `commands/` | What a player may order, and why an order is refused |
| `daily.rs`, `daily/` | Once a day: labour, industry, homes, mood, dangers |
| `walkers.rs`, `walkers/` | People move; who is sent out (`errands.rs`), and what they do on arrival (`arrivals.rs`) |
| `trade.rs`, `markets.rs`, `stores.rs`, `treasury.rs` | Goods and silver |
| `nations.rs`, `nations/`, `army.rs`, `army/` | Opinions, gifts, demands, war and battle |
| `faith.rs`, `heroes.rs`, `heroes/`, `ventures.rs`, `works.rs`, `wild.rs` | Gods, heroes and beasts, voyages, great works, game for the hunters |
| `story.rs`, `metrics.rs`, `explain.rs`, `voices.rs` | Goals, what is counted, why a building stands idle, what people say |

In `data`, `files.rs` lists what is built into the program, `pack.rs` reads and
checks a whole game, and `mapgen.rs`, `land.rs` and `land/` make maps.

In `scene`, `city.rs` puts the picture in order from what `city/gather.rs`
collects; `city/land.rs` and `city/folk.rs` draw land and people,
`city/overlay.rs` holds the views, `city/camera.rs` the eye, and `air.rs` what
moves above it all.

In `ui`, by what they do:

| Files | Work |
|---|---|
| `game.rs`, `game/` | The state of the interface; what every control does (`Act`, `acts.rs`), the clock, cities kept in files |
| `input.rs`, `swipe.rs`, `keys.rs`, `pad.rs`, `pad/layout.rs`, `touch.rs`, `typing.rs` | One pointer, whoever moves it: mouse, touchpad, fingers on the screen, keys, controller; and fields for names |
| `frame.rs`, `pad/hints.rs` | Puts a frame together; the names of the controller's buttons |
| `side.rs`, `info.rs`, `advisors.rs`, `realm.rs`, `ventures.rs`, `heroes.rs`, `menus.rs`, `codex.rs`, `diorama.rs`, `atelier.rs`, and the folders `side/`, `advisors/`, `realm/`, `menus/` | The panels, pages and windows, one file to a page or a group of them; the codex and the small worlds that are its pictures; the map editor |
| `news.rs`, `noise.rs` | Events of the city as messages; what can be heard, and the music |
| `save.rs`, `campaign.rs` | The form of files and the profile; how places fall on the chart |

A controller presses the same controls as a mouse, and a control does nothing but
hand over an `Act`. So whatever one can do, the other can, and a test can press
either. `Game::clear_table` is the one place that closes what was open when a
city or a map gives way to another.

## 3. Libraries

| Need | Choice | Notes |
|---|---|---|
| Window, input | `winit` 0.30 | |
| GPU | `wgpu` 30 | |
| Window without GPU | `softbuffer` 0.4 | `--software`, or when no adapter is found |
| Controllers | `gilrs` 0.11 | Only in `app` |
| Ticks in the Deck's touchpads | `hidapi` 2.6 | Only in `app` on Linux, and only its part written in Rust |
| Sound | `kira` 0.12 | Mixing, fades, loops |
| Images | `image-webp`, `png` | The atlas; screenshots and the icon. The tools use `image` |
| Files | `serde`, `ron`, `postcard`, `serde_json` | RON for data, MessagePack (`rmp-serde`) for saves, postcard for state hashes, JSON for the harness |
| Compression | `zstd` | Saves |
| State hash | `xxhash-rust` | xxh3 |
| Command line | Our own `args.rs` | `clap` 4 in the tools |
| Language of the computer | `sys-locale` 0.3 | First run only |

Features of libraries that we do not use are switched off in `Cargo.toml` (`kira`
reads only Ogg, `zstd` leaves out its oldest formats). `wgpu`, `naga` and `winit`
are most of the program's code. They stay whole: a cut copy would have to follow
every change in drivers and systems by hand, for a few MB.

Text, layout, controls, random numbers and the map generator are our own.

| Considered | Why not |
|---|---|
| Bevy | Large and fast-moving. Its strengths are 3D and scheduling; we need a small deterministic core and our own headless path |
| An ECS in `sim` | The rules concern buildings, tiles and walkers with fixed shapes. Typed arrays are easier to save, hash and debug |
| `egui` for the interface | Looks like a tool, and draws triangles which the software renderer would have to support |
| `cosmic-text` | We need two fonts at a few sizes. They are packed into the atlas like any other picture |
| Software Vulkan for screenshots | Needs a driver on every machine, and pixels vary by version. Used only to test the GPU renderer |

## 4. Simulation

`World` holds everything: tiles, buildings, walkers, the city's books, the random
state and the scenario. `World::apply` takes an order, `World::step` moves one
tick, and `World::hash` sums it all up. Buildings and walkers live in small
generational arrays: iteration is in slot order, and the id of a dead walker
never refers to a new one.

| Unit | Is |
|---|---|
| Tick | 1/20 second at normal speed |
| Day | 40 ticks |
| Month, year | 16 days, 192 days |
| Load | 100 units |

**Determinism**

- No floating point in `sim`; a lint forbids it.
- No hash maps. `BTreeMap` and arrays only.
- No clock, thread, environment or file.
- One thread is enough (§11).

**A tick:** walkers move and act, then a share of the buildings work, so the load
is even. A new day brings meters, hazards, moods and movers; a new month wages,
trade levels and demands; a new year quotas and accounts.

**Derived data.** Road doors, links to housing, desirability and well coverage are
caches. `rebuild` makes them after an order and after loading. They are not
saved. The daily check compares desirability and wells with a full rebuild.

**Paths.** Floods over roads, land or water, with a fixed order of neighbours.

**Explaining.** `explain(building)` returns typed reasons, such as `NoRoad` or
`NoWorkersLinked`. The panel in the game, the warning signs, the harness and the
computer player all use it. A rule without a reason is not finished.

**Crowds.** Neighbours on errands and basket boys are real walkers, so they can be
clicked and scripts see them, but they touch no stock and draw no random
numbers from the city: a test holds that a city without them fares the same.
Dancers, pupils and those who perform at a stage or court are not simulated at
all. `scene/src/company.rs` derives them from a leader's last two tiles or from
a building at work.

**Books.** Every unit made, bought, used, sold or lost is counted, and so is every
shekel. The invariants in [HARNESS.md](HARNESS.md#invariants) add them up.

## 5. Data files

| File | Holds |
|---|---|
| `data/buildings.ron` | Cost, size, workers, site, desirability, hazards, what it does |
| `data/houses.ron` | The tiers and their needs |
| `data/rules.ron` | Rates, prices, quotas |
| `data/scenarios.ron` | Missions |
| `data/ventures.ron` | Voyages and colonies |
| `data/voices.ron` | What people say, by who they are and what troubles them |
| `data/partners.ron` | Nations: goods, prices, strength, wealth, dates |
| `data/words/pl.po` | Polish |
| `data/maps/*.txt` | Maps as text, one letter a tile (`k` is clay ground); each file begins with its key |

They are built into the program and checked when loaded: unknown names, needs
nothing can meet, and maps without a road or sea entry are errors.

## 6. Rendering

`scene` and `ui` write one flat list of rectangles, each a part of an atlas page
with a tint, or a plain colour. Both renderers draw exactly this list.

| | `gpu` | `raster` |
|---|---|---|
| Used for | The game | Screenshots, tests, computers without a GPU |
| Method | Instanced quads, one texture array | Integer blending, in bands on several threads |
| Exactness | A test allows small rounding differences | The same on every platform by construction |

- **No scaling.** The art is rendered three times, for tiles 32, 64 and 128 wide,
  and copied pixel to pixel. Only the soft shadows of clouds are stretched.
- **Shores and fields** use the dual grid: each drawn tile looks at the four
  corners around it, so 16 masks for each pair of grounds give rounded edges.
- **Order:** ground, roads, shadows; then buildings and walkers by depth; then
  effects, signs and the interface.
- **Sea:** glints, crests and schools of fish are drawn on the water, before roads and boats
  (`sea.rs`). Each follows from the time and its place on the map, and the simulation knows nothing of them.
- **Air:** rain, clouds, birds and evening light come last (`air.rs`). They follow
  from the date, the wind and the clock of the window, and never reach `sim`.
  Pictures from the harness leave them out unless asked with `"weather":true`.
- Walkers are drawn between their last tile and the next. Pictures taken by the
  harness fall exactly on a tick.

## 7. Interface

Screens are trees of nodes from `kit`, which finds the places by itself. How to
write one, and how to make another game, is in [ENGINE.md](ENGINE.md).

An immediate-mode layer of our own. Each frame draws the panels and records every
control with its rectangle, name, tip and action. A click looks up the topmost
rectangle; a test presses a control by name. The interface never touches files
directly. It is given a `Host`, which is a folder in the game and memory in tests.

`Act` lists everything a control can do, so mouse, keys and scripts share a path.

**Languages.** English text in the source is the key into a gettext catalogue
built into the program. `tr("Sell")` looks a text up; `t!("{n} {n|day|days}", n)`
fills in values and picks the plural. The simulation knows no language: its
events and refusals carry data, and `ui` turns them into sentences. See
[TRANSLATING.md](TRANSLATING.md).

**Layout audit.** On request the painter notes where each text and each sheet of
parchment lies. A test walks through every screen in every language and fails
if words run off their panel, out of their button or into each other.

**Nothing moves while numbers change.** All figures of the typeface are equally wide, a
column of numbers has room for large ones (`kit::figure`, `Node::room`), and `words::count` writes 12,345 as
12.3k. A window or a paper never shrinks while it is open (`Rolls::keep`), and a good that was once listed on it stays
listed. `crates/ui/tests/steady.rs` lets a city live and fails if any word or button on a page has moved.

## 8. Sound

The interface turns events into cues (`Cue::Coin`) and the view into an
`Ambience`: how much sea, town and birdsong is near, and which music suits the
city. `ui::noise` listens to what is on screen: about every 0.7 seconds the kind of
work, beast or voice that has been silent longest is heard from one of its
places, louder near the middle and close by, from the left or the right
(`Heard`). It has its own chance and never touches the city's. `audio` plays them
all, fading between pieces. Tests check everything without a sound card. Without a device the game runs silently and says so once.

## 9. Testing

Run everything with `cargo test --profile trial --workspace`. The game is also
linted alone, as players get it, for the tests open ways into it.

| Crate | Tests |
|---|---|
| `sim` | Each refusal and order; growth and decline; labour; patrols against their preview; gateposts; stores; hazards; trade; mood; rain; demands; goals; gods, monuments, armies, nations and wars. A loaded city goes on as the saved one. Thousands of random orders never break the books |
| `data` | Files are valid; maps match their generator; 240 generated maps offer what a city needs, and no two have the same shore |
| `scene`, `raster` | Every building, tier and sign has a picture; picking a tile; wrapping; clipping; the same picture twice |
| `gpu` | A town drawn by both renderers, compared. Skipped without an adapter |
| `ui` | A mission played with the mouse; every control pressed; layouts at three sizes; every screen in both languages; saving, loading, deleting; the campaign can be finished |
| `harness` | The computer player wins every mission and lives well on every land; its orders replay to the same hash; a scripted town keeps its hash; four cities between them use every building |
| `words` | Nothing untranslated or left over; values and plurals match |
| `synth`, `audio` | Loops have no seam, nothing clips; every file decodes |

A change of rules changes the hash in `tools/harness/tests/cities.rs`. That is
the test's purpose: update it only when you meant to change the game. Because CI
checks that one hash on three systems, it also proves determinism.

**Definition of done** for a mechanic: data, rules, a reason in `explain`, a
metric, a test, a view or panel, and art.

**Planned:** stored reference pictures; fifty-year soaks; a balance report.

## 10. Saves

A header with a version, the name of the city and its date, then the world with a
checksum in MessagePack, every field by its name, compressed with `zstd`. Files are written beside the old one and then
renamed. A damaged file gives a message, never a crash. The game saves itself
when a city is left by closing the window.

**Rules may grow without breaking saves.**

- A new field gets `#[serde(default)]`. A new good, god or service goes at the end
  of its list, and saved arrays of them may be shorter than today's.
- A save holds the names of the buildings, nations and voyages it knows, so these
  may be added, removed or reordered in the data. `saves.rs` renumbers them; a new
  field that holds such a number must be added to `renumber`.
- Saves of the first versions (`sufet save 5`, `postcard` without names) still
  open. Two of them are kept in `tests/saves`. They end before
  `World::fortunes`, which must stay last and mean "nothing" when it is all zero.

## 11. Speed

`sufet-headless bench out/city.world` measures a saved city: its ticks, saves,
draw lists and pictures. `--copies 3` first puts nine of it side by side on one
map, which makes a city far larger than the game allows.

Milliseconds at 1920×1080 on a four-core cloud machine without a graphics card,
before and after the work of the first speed review:

| Item | 1,900 people, 160×160 | | 13,200 people, 288×288 | |
|---|---|---|---|---|
| | before | after | before | after |
| Tick, mean | 0.054 | 0.035 | 0.54 | 0.22 |
| Tick, 99 in 100 are faster | 0.49 | 0.35 | 4.4 | 1.0 |
| Tick, worst of two months or more | 1.7 | 1.5 | 11 | 8 |
| Tick that begins a day, mean | 0.27 | 0.20 | 1.7 | 1.0 |
| Draw list, far / middle / near | 3.8 / 1.9 / 1.3 | 1.8 / 1.1 / 0.6 | 5.2 / 2.2 / 1.7 | 2.4 / 1.4 / 1.7 |
| Drawn by the processor, far / middle / near | 34 / 42 / 41 | 10 / 13 / 12 | 30 / 35 / 39 | 8 / 10 / 12 |

Numbers move by a fifth from one run to the next. Loading the pictures takes
0.7 s, a save under 3 ms and opening one under 4 ms in the smaller city.

What holds this up, and should stay:

- **Searches** (`TileMap::flood_until`) take their working memory from the last
  one. A mark that counts up tells old tiles from new, so nothing is cleared.
  They stop at the distance where the answer is certain. Newcomers who set out
  from one tile share one search.
- **Names** of pictures are looked up once for each thing in a frame, together
  with the shadow. Sorting moves numbers, not things.
- **The small map** is laid out in memory and sent as runs of one colour
  (`DrawList::mosaic`): it used to be more than half of all pieces.
- **The software renderer** treats plain colours, opaque pictures and cut edges
  apart from the general case. A test compares it with the plain rule.
- **The pages** of the atlas, 300 MB, are let go once the card has them. A
  hidden window is not drawn.

None of it changes a city or a picture: five cities played on for a year and 49
pictures were compared byte for byte.

### Energy

The game was drawing 60 pictures a second at all times. Now it draws what is worth seeing
(`Game::pace`), and the window program rests in between:

| | Pictures a second |
|---|---|
| A hand on mouse, keys, screen or controller, and one second after | 60 |
| A living city | 60, or 30 with *Options, Save energy* |
| Menus, and the codex | 30 |
| A stopped city, windows over it, and the map editor | 20 |
| Another window has the keyboard | 30 at most |
| Covered or minimised | 10 steps, nothing drawn |

A picture equal to the last is not painted again. Where there are two graphics
chips the thriftier is asked for; `WGPU_POWER_PREF=high` asks for the other.

**What the card paints.** Tiles and buildings are diamonds in rectangular pictures, so
the corners are empty. `Assets` finds them once (`scene::Cut`), and the shader draws
eight corners instead of four around what is left. The ground colour is the card's own
clear, and the city is not painted under the side panel and the top bar. In two large
cities at 1280×800 each pixel was painted 5.0 to 7.0 times, and is now painted 2.6 to
4.0 times, with the same picture. With a software driver a picture takes about a third
less time. On a Steam Deck the city took little of the processor and a moderate part of
the card before this change; the gain there **has not been measured**.
`cargo run --release -p harness --example overdraw -- FILE.world` counts it for any save.

Measured with the window program at 1280×800 without a graphics card, in parts of one
processor core: the menu 2.5 before and 1.3 after; a stopped city 2.7 and 0.9 to 1.2; a
living city 2.7, and 1.8 with *Save energy*. With a card the processor only makes the list of pieces, 1 to 4 ms a
picture, so its work falls in the same proportion. Watts on a laptop or a Steam Deck
**have not been measured**.

The goals were 10,000 people within 1 ms a tick, which holds on average and for
99 ticks in 100, though not for the worst; and 60 frames a second at 1080p on
integrated graphics, which **has not been measured**, since there was no such
card. The processor's share of a frame is about 2 ms of the 16. Link-time
optimisation was tried and gained nothing that could be told from noise.

## 12. Platforms

| Platform | State |
|---|---|
| Linux | Built and tested in CI. The window was run under a virtual display |
| macOS, Windows | Built and tested in CI. Nobody has yet played it there |

CI (`.github/workflows/ci.yml`) checks format, lints and all tests for each pull
request on three systems, and once more on Linux when it reaches `main`.
Linux needs `libasound2-dev`, `libdbus-1-dev`, `libudev-dev` and `pkg-config` to build `app`;
`harness` needs none of them.

**Downloads.** A tag such as `v0.1.0` starts `.github/workflows/release.yml`. It
builds the game on three systems, packs it with `packaging/pack.sh`, unpacks it
again, starts it with `--check` (load, paint one picture, stop) and puts it on
the release, which it makes unless the tag was made on GitHub's *Releases* page.
Each archive goes up as soon as it is ready; if GitHub has no Mac to spare, only the
Mac archive is late, and *Re-run failed jobs* brings it. The tag must say the same as
`version` in `Cargo.toml` on `main`, or the build stops at once. Started
by hand, it only keeps the archives for a week. The Mac program
holds both kinds of processor. Nothing is signed with a paid certificate yet, so
Windows and macOS ask the player before the first start.

**Steam library.** The Linux archive holds `install_on_steamos.sh` and
`steamos/install.py`. Steam keeps non-Steam games in a binary file of nested tables,
`userdata/<account>/config/shortcuts.vdf`. The installer reads it, writes it again and
compares: only if every byte comes back the same does it change anything. The
release workflow installs the finished archive into an empty home and starts it.

The toolchain is pinned in `rust-toolchain.toml` and `Cargo.lock` is committed.
`unsafe` is forbidden in all our crates.
