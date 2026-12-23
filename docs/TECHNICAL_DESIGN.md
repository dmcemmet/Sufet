# Technical design

Status: draft 1, nothing implemented yet. Commands and formats below are
specifications, not existing features.

Contents:
[1 Principles](#1-principles) ·
[2 Workspace](#2-workspace) ·
[3 Libraries](#3-libraries) ·
[4 Simulation](#4-simulation) ·
[5 Data files](#5-data-files) ·
[6 Rendering](#6-rendering) ·
[7 Interface and audio](#7-interface-and-audio) ·
[8 Headless harness](#8-headless-harness) ·
[9 Instrumentation](#9-instrumentation) ·
[10 Testing](#10-testing) ·
[11 Saves and replays](#11-saves-and-replays) ·
[12 Performance](#12-performance) ·
[13 Platforms and CI](#13-platforms-and-ci)

---

## 1. Principles

1. **The simulation is a library.** It knows nothing of windows, files, clocks,
   sound or drawing.
2. **Same input, same result.** A seed plus a command list gives bit-identical
   state on every platform.
3. **One way in.** The mouse, scripts, replays, the tutorial and the test
   governor all change the city through the same `Command` type.
4. **Pictures need no GPU.** Any state can be drawn to a PNG on a machine with
   no display and no graphics driver.
5. **Rules live in data.** Costs, chains and tiers are files, not code.

```
 mouse/keys --+
 script ------+--> Command --> [ sim ] --> events ----> audio, messages, trace
 replay ------+                   |
 test bot ----+                   +------> read-only view
                                              |
                                              v
                                   scene + UI -> DrawList
                                              |
                              +---------------+--------------+
                              v                              v
                         GPU backend                    CPU backend
                          (window)                 (PNG, no display)
```

---

## 2. Workspace

| Crate | Responsibility | May depend on |
|---|---|---|
| `sim` | All rules and state | `serde`, small pure crates only |
| `data` | Load and validate data files into `sim` definitions | `sim` |
| `scene` | Camera, sprite choice, depth order → `DrawList` | `sim` |
| `ui` | Panels, overlays, input → `Command`; also yields `DrawList` | `sim`, `scene` |
| `raster` | CPU backend: `DrawList` → pixels | `scene` |
| `gpu` | GPU backend: `DrawList` → window | `scene` |
| `audio` | Events → sounds | `sim` |
| `harness` | Script runner, queries, dumps, screenshots; library and `shofet-headless` binary | `data`, `ui`, `raster` |
| `app` | The game: window, main loop, settings | everything above |
| `xtask` | Atlas packing, placeholder art, balance report, release bundles | as needed |

`harness` must never depend on `gpu`, `audio` or a windowing crate. CI checks
this from `cargo tree`.

```
assets/   sprites, atlases, sounds, fonts, language files
data/     buildings, goods, houses, walkers, gods, empires, missions, maps
tests/    scenarios, golden images, replays
```

---

## 3. Libraries

Versions are those published in December 2026. The graphics, core and audio sets
were each compile-checked on Linux with Rust 1.97, as three separate builds.
Windows and macOS have not been checked.

| Need | Choice | Version | Notes |
|---|---|---|---|
| Window, input | `winit` | 0.30 | |
| GPU | `wgpu` | **30** | Not 31: `egui-wgpu` 0.38 uses 30, and mixing compiles both copies. Upgrade them together |
| GPU helpers | `bytemuck`, `pollster`, `glam` | 1, 1, 0.34 | `glam` never enters `sim` |
| Text | `cosmic-text` | 0.19 | Shaping and fallback fonts. Bundle fonts; never use system fonts in tests |
| Developer overlay | `egui`, `egui-wgpu`, `egui-winit` | 0.38 | Behind a `dev-ui` feature. Needs Rust 1.95 |
| Audio | `kira` | 0.12 | Mixing, fades, streaming |
| Images | `image` | 0.25 | PNG feature only |
| Serialisation | `serde`, `ron`, `postcard`, `serde_json` | 1, 0.12, 1, 1 | RON for data, postcard for saves, JSON for the harness |
| Compression | `zstd` | 0.14 | Saves and replays |
| State hash | `xxhash-rust` | 0.8 | xxh3 |
| Randomness | `rand_pcg`, `rand_core` | 0.10 | Range helpers are our own, so a library update cannot change results |
| Language files | `fluent` | 0.17 | |
| Command line | `clap` | 4 | |
| Logs, spans | `tracing`, `tracing-subscriber` | 0.1, 0.3 | |
| Errors | `thiserror` | 2 | |
| User folders | `directories` | 6 | |
| Tests | `proptest`, `insta`, `divan` | 1, 1, 0.1 | Properties, text snapshots, benchmarks |

### Considered and not chosen

| Option | Why not |
|---|---|
| Bevy | Large and fast-moving. Its strengths are 3D and scheduling; we need a small deterministic core and our own headless path |
| An ECS in `sim` | Rules here are about buildings, tiles and walkers with fixed shapes. Typed arrays are easier to save, hash and debug |
| Godot with Rust | Splits logic between editor and code; harder to test headless |
| `macroquad`, `ggez` | Good for small games, but both expect a graphics context |
| `egui` for the game interface | Looks like a tool, and draws triangle meshes that the CPU backend would have to support |
| Software Vulkan for screenshots | Works, but needs a driver on every machine and pixels vary by version. Useful only to smoke-test the GPU backend |

---

## 4. Simulation

### State

```rust
pub struct World {
    pub tick: u64,
    pub rng: Rng,                 // the only source of randomness
    pub map: TileMap,             // struct of arrays, one entry per tile
    pub buildings: Arena<Building>,
    pub houses: Arena<House>,
    pub walkers: Arena<Walker>,
    pub ships: Arena<Ship>,
    pub city: City,               // treasury, mood, labour, gods, statistics
    pub foreign: Foreign,         // empires, routes, colonies
}

impl World {
    pub fn new(defs: &Defs, scenario: &Scenario, seed: u64) -> World;
    pub fn apply(&mut self, defs: &Defs, cmd: &Command) -> Result<(), Rejected>;
    pub fn step(&mut self, defs: &Defs, events: &mut Vec<Event>);
    pub fn hash(&self) -> u64;
}
```

`Arena` is our own small generational array: iteration is in slot order, and
an id held by a dead walker never refers to a new one.

### Determinism rules

- No floating point in `sim`. Rates are integers or fixed point (`i32`, 1/256).
- No `HashMap` or `HashSet` iteration. Use arrays, `BTreeMap` or sorted lists.
- No clock, thread, environment or file access.
- Arithmetic on money and stock is checked; overflow is a bug, not a wrap.
- One thread. The budget in §12 does not need more.
- Lints: `clippy::disallowed_types`, `disallowed_methods` and
  `float_arithmetic` are errors in this crate.

### Order of one tick

1. Commands queued for this tick
2. Walkers and ships move and act
3. Building work, one fortieth of the buildings per tick
4. On a new day: house meters, hazards, stores
5. On a new month: migration, wages, tax, water, gods, requests
6. On a new year: statistics, quotas, imperial tribute
7. Win and loss checks

Staggering in step 3 is by slot number, so it is even and repeatable.

### Derived data

Road connectivity, desirability, stench and water networks are caches. They are
rebuilt for the changed area after a command, excluded from saves and rebuilt
on load. A debug check compares each cache with a full rebuild.

### Pathfinding

- Roads: breadth-first search with a reused buffer; results cached per pair
  until a road changes.
- Open land and water: A* with integer costs and a fixed tie-break.
- Armies: one flow field per target.

### Explaining

```rust
pub fn explain(world: &World, defs: &Defs, about: Subject) -> Vec<Reason>;
```

`Reason` is an enum such as `MissingGood { good, last_seen_day }` or
`NoPatrolPassed { service, nearest }`. The "Why?" panel, walker lines, advisors
and harness all use this one function.

---

## 5. Data files

RON files with typed identifiers. For example:

```ron
(
    id: "dyeworks",
    size: (3, 3),
    cost: 250,
    workers: 16,
    makes: Some((
        inputs: [("murex", 1200), ("cloth", 300)],  // units per year
        output: ("purple_cloth", 300),
    )),
    desirability: (value: -12, step: 2, range: 6),
    stench: Some((upwind: 2, downwind: 8)),
)
```

Loading fails with file and line on: unknown names, a good with no source, a
house need that no building meets, or a missing language key. A hash of all data
is stored in saves and replays. In development builds, files reload on change.

---

## 6. Rendering

### DrawList

`scene` and `ui` produce the same plain structure, with no graphics types:

```rust
pub enum Draw {
    Sprite { id: SpriteId, x: i32, y: i32, tint: Rgba, flip: bool, zoom: Zoom },
    NineSlice { id: SpriteId, rect: Rect, tint: Rgba },
    Rect { rect: Rect, color: Rgba },
    Glyph { atlas: GlyphId, x: i32, y: i32, color: Rgba },
    Clip(Option<Rect>),
}
```

Every item is an axis-aligned copy with a tint. That is all this game needs,
and it is what makes the CPU backend small.

### Backends

| | `gpu` | `raster` |
|---|---|---|
| Used for | The game | Screenshots, golden tests, map thumbnails |
| Method | Instanced quads, batched by atlas | Integer blending, row by row |
| Exactness | Close match; small rounding differences | **Bit-identical on all platforms** |

Zoom uses pre-scaled atlases at 0.5×, 1× and 2×, never filtering. So both
backends copy pixels one to one. Glyphs are rasterised to coverage masks before
either backend sees them; if masks prove to differ by platform, golden tests
switch to a bundled bitmap font.

### Drawing order

Terrain, roads, flat overlays, shadows; then buildings and walkers sorted by
tile depth; then effects, overlay markers and interface. Large buildings are cut
into tile-wide strips, so walkers sort correctly beside them.

### Frame timing

The simulation runs in fixed ticks. The window draws at display rate and
interpolates walker positions between ticks. Screenshots always draw exactly
on a tick.

---

## 7. Interface and audio

- `ui` is an immediate-mode layer written for this game: button, list, slider,
  tab, tooltip, text. It takes input events and a view of the world, and
  returns commands and draws.
- It works headless, so a test can click "the Potter button" by name and then
  take a picture. Widgets carry stable names for this purpose.
- `audio` turns `sim` events and the visible area into a list of `SoundCue`s.
  A thin part plays cues through `kira`. The harness records the list.
- If no audio device exists, the game runs silent and logs one warning.

---

## 8. Headless harness

`shofet-headless` runs the whole game except the window and the speakers. It
needs no display, GPU or sound device, and is meant for people, CI and coding
agents alike.

### Commands

| Command | Purpose |
|---|---|
| `run` | Play a scenario or script for some time, then write the requested output |
| `serve` | Read JSON lines on stdin, answer on stdout |
| `shot` | Draw a save file to PNG |
| `replay` | Re-run a replay and verify its hashes |
| `diff` | Compare two saves and report the first differences by field |
| `bot` | Let the test governor play |
| `check` | Validate data files and maps |

```sh
shofet-headless run --scenario sarepta --seed 7 \
    --script tests/scenarios/first_street.jsonl --until y2m1d1 \
    --shot out/street.png --metrics out/metrics.csv --trace out/trace.jsonl
```

### Scripts

One JSON object per line. The same lines work in a script file and in `serve`.

```json
{"do":"road","from":[10,20],"to":[30,20]}
{"do":"build","kind":"house_plot","at":[12,21]}
{"do":"build","kind":"well","at":[15,21]}
{"run":"60d"}
{"query":"house","at":[12,21]}
{"assert":"house.tier >= 2","at":[12,21]}
{"explain":"house","at":[12,21]}
{"click":"build_menu/industry/potter"}
{"shot":"after.png","center":[15,20],"size":[1280,720],"zoom":1}
```

An example answer to `explain`:

```json
{"ok":true,"tick":2400,"reasons":[
  {"kind":"missing_good","good":"any_food","last_seen_day":null},
  {"kind":"no_bazaar_in_reach","nearest":[41,20],"road_tiles":58}]}
```

Rules for the protocol:

- Every line gets exactly one answer, holding `ok` and `tick`.
- A refused command says why: `{"ok":false,"error":"not_enough_money",…}`.
- Time moves only when told to. There is no real-time mode.
- Exit codes: 0 success, 1 failed assertion, 2 bad input, 3 crash or broken
  invariant.
- `{"help":true}` lists all commands with their fields, generated from the code.

### Screenshots on demand

| Option | Meaning |
|---|---|
| `center`, `size`, `zoom` | What to show |
| `full_map` | The entire map at the chosen zoom |
| `overlay` | Any in-game overlay, e.g. `water`, `stench` |
| `ui` | Include panels, or map only |
| `labels` | Print building ids, coordinates and walker states on the picture |
| `every` | One picture per period, for a contact sheet |

Each PNG gets a `.json` file beside it with tick, seed, hash, camera, and the
id and screen rectangle of everything visible. A failure can then be analysed
from data as well as by looking.

In the game itself, **F12** saves the picture, that JSON, a save file and the
last 1,000 events in one folder: a complete bug report. The CPU backend draws
it, so it matches what the harness will reproduce.

### Text maps

For quick checks without any picture, `{"map":"terrain"}` or
`{"map":"desirability"}` returns the area as text:

```
. . ~ ~ ~        .  ground    ~  water
= = = = ~        =  road      H  house (with tier)
H2H2W . ~        W  well
H2H2. . ~
```

The same notation defines small maps inside tests.

---

## 9. Instrumentation

| Output | Format | Content |
|---|---|---|
| Metrics | CSV, one row per month | People, housing by tier, treasury flows, stock per good, coverage per service, unemployment, mood, favour, walkers by kind |
| Trace | JSON lines | Every event with tick, subject and cause. Filter by kind or id |
| Hash log | Text | State hash each month, and a hash per subsystem, to locate a divergence |
| Profile | JSON lines | Time per tick phase; counts of path searches |
| Invariants | Failure | Checked daily in debug and test builds |

Timing data stays outside the world state, so measuring never changes results.

**Invariants**

- Goods balance: made + imported = used + exported + stored + carried + lost.
- Money balance: treasury change equals the sum of ledger entries.
- Population equals the sum of residents.
- Every walker has a living home building or is a traveller.
- Reserved stock never exceeds stock held.
- No walker stays in the same state and place for more than a set limit.
- Caches equal a full rebuild.

---

## 10. Testing

| Level | What | Tool | When |
|---|---|---|---|
| Unit | Single rules, on text maps | `cargo test` | Every push |
| Property | Random valid commands never break an invariant | `proptest` | Every push, longer at night |
| Scenario | Scripts with assertions; at least one per mechanic | `harness` | Every push |
| Replay | Recorded games end with the recorded hash | `harness` | Every push |
| Cross-platform | The same replay hash on all systems | CI matrix | Every push |
| Golden image | CPU pictures equal stored PNGs exactly | `raster` | Every push |
| Interface | Named clicks lead to the right commands | `harness` | Every push |
| GPU smoke | One frame on a software driver, compared with tolerance | `gpu` | Nightly |
| Soak | Test governor plays 50 years on several seeds | `bot` | Nightly |
| Balance | Bot results and chain profits stay in set bands | `xtask balance` | Nightly |
| Speed | Tick and picture time | `divan` | Nightly, reports changes |

Failed scenario or image tests upload the script, save, picture, difference
image and trace. A golden image changes only by an explicit command
(`xtask bless`), and the new picture is reviewed in the pull request.

A mechanic is **done** when it has data, rules, an `explain` reason, a metric,
a scenario test, an overlay or panel, and placeholder art.

---

## 11. Saves and replays

**Save:** a header (magic, format version, game version, data hash, map name,
date, thumbnail) and then the world as `postcard`, compressed with `zstd`.
postcard does not describe itself, so each format version keeps its own structs
and a step that converts to the next. One save per released version stays in the
tests forever. Writing goes to a temporary file which then replaces the old one.

**Replay:** seed, scenario, data hash, and `(tick, Command)` pairs with monthly
hashes. Replays are valid only for the same rules version. The game always
records one; it is included in bug reports.

---

## 12. Performance

Targets on a four-core laptop from about 2020, for a 160×160 map with 10,000
people and 2,000 walkers. **These are goals; nothing has been measured.**

| Item | Target |
|---|---|
| One tick, average | under 1 ms |
| One tick, worst (new year) | under 5 ms |
| Headless speed | at least 1,000 ticks per second, so a year in under 8 s |
| Window frame | 60 per second at 1080p on integrated graphics |
| CPU screenshot, 1280×720 | under 100 ms |
| Memory | under 500 MB |
| Save | under 1 s |

8× speed is 160 ticks per second, so it fits comfortably if the tick target holds.

---

## 13. Platforms and CI

| Platform | Target | Package |
|---|---|---|
| Linux | `x86_64-unknown-linux-gnu` | tar.gz, AppImage; Flatpak later |
| macOS | `aarch64` and `x86_64`, joined | Signed and notarised `.app` in a `.dmg` |
| Windows | `x86_64-pc-windows-msvc` | zip and installer |

Building `app` on Debian or Ubuntu needs `libasound2-dev`, `libdbus-1-dev` and
`pkg-config`, because of the audio library. `harness` needs none of them, which
keeps CI and agent environments simple.

Signing on macOS needs a paid Apple developer account, and unsigned Windows
builds show a warning. Both are decisions for the release milestone.

**Every push, in parallel:** format and lint; tests on Linux, macOS and Windows;
data check; dependency rule for `harness`; licence and advisory check with
`cargo-deny`. **Nightly:** soak, balance, speed, GPU smoke.

The toolchain is pinned in `rust-toolchain.toml`, and `Cargo.lock` is committed.
`unsafe` is forbidden in all our crates except `gpu`, if it proves necessary there.
