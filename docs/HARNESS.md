# Test harness

`sufet-headless` is the whole game without the window and the speakers. It
needs no display, graphics card or sound device.

    cargo build --release -p harness
    target/release/sufet-headless --help

| Command | Does |
|---|---|
| `run` | Plays a script, then optionally runs on |
| `serve` | Reads JSON lines on stdin and answers each on stdout |
| `steward` | Lets the computer player try to win |
| `check` | Validates the data files and maps |

```sh
sufet-headless run --scenario sarepta --script tests/scenarios/potters_town.jsonl \
    --then 2y --metrics out/metrics.csv --trace out/trace.jsonl --save out/town.world
sufet-headless run --load out/town.world --script look.jsonl
```

`--load` also takes a save made by the game itself, which is the quickest way to
study a player's problem. `--metrics` writes a row a month, `--trace` every
event. Exit codes: 0 success, 1 an assertion failed, 2 bad input, 3 a broken
invariant.

## Lines

One JSON object to a line, the same in a script and in `serve`.

```json
{"do":"road","from":[30,28],"to":[30,40]}
{"do":"build","kind":"well","at":[33,30]}
{"do":"fill","kind":"house","from":[31,29],"to":[34,38]}
{"do":"tax","rate":8}
{"run":"6m"}
{"assert":"people >= 300"}
{"assert":"house.tier >= 3","at":[31,29]}
{"explain":"house","at":[31,29]}
{"query":"problems"}
{"map":"city","from":[20,20],"to":[50,50]}
{"help":true}
```

- Every line gets one answer with `ok` and `tick`. A refused order is not an
  error: it answers `"ok":false` and says why.
- Time moves only when told to: `t` ticks, `d` days, `m` months, `y` years.
- Orders are the `Command` type of the simulation, the same that the mouse makes.
- Queries: `city`, `building`, `walkers`, `houses`, `problems`, `patrols`, `events`.
- Maps: `city`, `terrain`, `desirability`, `tiers`, `water`.

### Metrics

`people`, `money`, `mood`, `jobless`, `food`, `favour` and more; `{"help":true}`
lists them. Also `count.<building>`, `stored.<good>`, `exported.<good>` and
`atleast<tier>`, and with `at`: `house.tier`, `house.mood`, `building.stock`.

## Pictures

```json
{"shot":"out/a.png","size":[1280,720],"at":[36,36],"zoom":1,"overlay":"water"}
```

| Field | Meaning |
|---|---|
| `size` | Pixels |
| `at`, `zoom` | Tile in the middle; zoom 0, 1 or 2 |
| `overlay` | Any view of the game, or `none` |
| `select` | A tile whose building to ask |
| `time`, `weather` | Moment of the animations; rain on or off |
| `bare` | Leave out the interface |

The picture is drawn by the software renderer from the same list of rectangles
that the graphics card draws in the window.

## Working the interface

Every control has a name, so a script plays as a person does.

```json
{"ui":"press","key":"build:well"}
{"ui":"click","tile":[33,30]}
{"ui":"drag","tile":[30,28],"to_tile":[30,40]}
{"ui":"key","key":"escape"}
{"ui":"wait","seconds":2}
{"ui":"keys"}
```

`keys` lists every control now on screen.

To see another language, press `opt:lang1` in the options.

## A city to look at

    cargo run --release -p harness --example showcase out/quarter.world
    sufet-headless run --load out/quarter.world --script docs/screenshots/realm.jsonl

The first line arranges a quarter with every kind of building, an army abroad
and an Egyptian fleet ten days away. It is for looking at art, not for balance.

    cargo run --release -p harness --example festival out/festival.world
    sufet-headless run --load out/festival.world --script docs/screenshots/festival.jsonl

This one has a grand festival, a street of the arts, a ferry and a royal tomb.

## Who is in the streets

    cargo run --release -p harness --example crowd out/carthage.world

prints the average number of each kind of walker in saved cities, and how often
each kind of building has somebody out.

## The steward

A computer player that sees what a person sees and gives the same orders.

```sh
sufet-headless steward --scenario carthage --script out/orders.jsonl
sufet-headless steward --land island --size 128 --seed 5 --years 6
```

It prints a line a year. `--script` writes its orders as a script which leads to
exactly the same city. It also
sends gifts and pays tribute, but starts no wars, sends no voyages and enters no
games; those are covered by tests of their own. It proves that a mission can be
won, not that it is fun.

## Invariants

Checked every simulated day unless `--fast` is given:

- Goods made and bought equal goods used, sold, lost and held.
- The treasury equals its ledger.
- The people counted equal the people housed, and those who came less those who left.
- No stock is negative, and none is promised twice.
- Every building owns its tiles, and every walker with a home has one that stands.
- Desirability and well coverage equal a full recalculation.
