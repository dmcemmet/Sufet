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
| `missions` | Makes up missions for new maps and lets the computer player try them all |
| `maps` | Draws maps for free cities on one sheet, and says what each offers |
| `inspect` | Says what ails a saved city |
| `bench` | Measures how long a saved city takes to live, save and draw |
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
{"open":"all"}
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
- `open` skips to the last part of a mission, where every building may be put up.
- Queries: `city`, `building`, `walkers`, `houses`, `problems`, `patrols`, `events`.
- Maps: `city`, `terrain`, `desirability`, `tiers`, `water`.

### Metrics

`people`, `money`, `mood`, `jobless`, `food`, `favour` and more; `{"help":true}`
lists them. Also `count.<building>`, `stored.<good>`, `exported.<good>` and
`atleast<tier>`, `hero.<id>` (lives here), `beast.<id>` (killed), `quest.<id>` (done), and with `at`: `house.tier`, `house.mood`, `building.stock`.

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

The pictures of the codex can be looked at all at once, on one sheet:

    cargo build --release -p harness --example scenes
    target/release/examples/scenes out/scenes.png dock fountain festivals

The words after the file are pages. How a scene is written is explained in
`crates/ui/src/diorama.rs`.

## Working the interface

Every control has a name, so a script plays as a person does.

```json
{"ui":"press","key":"build:well"}
{"ui":"click","tile":[33,30]}
{"ui":"drag","tile":[30,28],"to_tile":[30,40]}
{"ui":"key","key":"escape"}
{"ui":"wait","seconds":2}
{"ui":"keys"}
{"ui":"pad","key":"a"}
{"ui":"stick","key":"left","x":1.0}
{"ui":"version","text":"9.0.0"}
{"ui":"thumb","path":[[0,0],[0.4,0.1]]}
{"ui":"thumb","key":"right","path":[[0,0],[0.1,0.2]],"click":true}
{"ui":"touch","fingers":[[[500,400],[400,350]]]}
{"ui":"text","key":"Tyre"}
```

`keys` lists every control now on screen.

To see another language, press `opt:lang` and then `opt:lang1` in the options.

## A city to look at

    cargo run --release -p harness --example showcase out/quarter.world
    sufet-headless run --load out/quarter.world --script docs/screenshots/realm.jsonl

The first line arranges a quarter with every kind of building, an army abroad
and an Egyptian fleet ten days away. It is for looking at art, not for balance.

    cargo run --release -p harness --example festival out/festival.world
    sufet-headless run --load out/festival.world --script docs/screenshots/festival.jsonl

This one has a grand festival, a street of the arts, a ferry and a royal tomb.

    cargo run --release -p harness --example trouble storm out/storm.world
    cargo run --release -p harness --example trouble corsairs out/corsairs.world

    cargo run --release -p harness --example legends joppa out/joppa.world
    cargo run --release -p harness --example hunt out/ugarit.world out/hunt.world aim

The computer player plays a mission until its hero meets the beast, and prints
the tile where that happens. The second one takes a saved city that has a
hunters' lodge, and stops when a hunter draws his bow (`aim`), when the animal
lies on the ground (`fallen`) or when he brings it home (`carry`).

Tyre in bad weather and in bad company. Pictures are of calm weather unless a
`shot` says `"weather": true`.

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
exactly the same city. It proves that a mission can be won, not that it is fun.
It exists only here: in the game, other cities act on the world map and never
build.

`--manner` chooses the player:

| Manner | Plays | For |
|---|---|---|
| `careful` | Does what the goals ask. Starts no wars, sends no voyages, enters no games | Proving that missions can be won |
| `thorough` | Tries every building and order, each for the reason a person would have, and goes on after winning | Finding what does not work |
| `careless` | Taxes hard, and forgets the watch, the masons and the raiders | Fires, ruins, plunder, and cities that empty |
| `clumsy` | Means well, but notices late, puts things in odd places, and now and then tears down, shuts, taxes or buys the wrong thing | Whether a mission forgives a beginner |

`--money` sets the purse of a free city, `--level` the difficulty.

### What was used

    sufet-headless steward --land coast --seed 5 --manner thorough --years 30 --coverage

`--coverage` ends with a report: which kinds of building did their work (a
kiln that fired, a tower that shot), and which orders, events and walkers were
seen. What no city uses, nobody has tried. `tools/harness/tests/everything.rs`
plays four lands at once and demands that every kind is built, that nearly all
of them are of use, and that nearly every order and event turns up.

It has already found: no way to close a workplace, raiders who stood for ever
before a gate instead of breaking it, and woodcutters without trees who searched
the whole map twice a day.

### What ails a city

    sufet-headless inspect out/city.world

counts the houses by kind, what they go without, what is in store, and what
stops each kind of workplace.

### How fast it is

    sufet-headless bench out/city.world --days 192 --width 1920 --height 1080
    sufet-headless bench out/city.world --copies 3

prints how long a tick, a save, a draw list and a picture take: the mean, the
median, the time that 99 in 100 stay under, and the worst. `--copies 3` puts
nine of the city side by side first. Compare only runs on the same quiet
machine; docs/TECHNICAL_DESIGN.md has the numbers of the last review.

## Maps and missions in bulk

    sufet-headless maps --count 8 --sizes 96 --image out/maps.png
    sufet-headless missions --count 12 --years 14

`maps` draws every kind of land and prints for each map how many places suit a
town (open ground, springs, fields and a quay in reach), and what it has of
fields, trees, shoals and ore. A map marked `POOR` should never appear: the
generator throws such land away and tries again.

`missions` makes up goals for each map (growth, pottery, oil, copper, the mint,
a great work, a warlike frontier, a stately town), plays them with the computer
player, and prints who won, when, and what ails the city. Of 216 missions on small,
middling and larger maps it wins 203. Ten of the thirteen losses are on islands and
archipelagos, mostly through debt. `tests/missions.rs` holds 24 of them to
a level just below that. `steward --mission --land bay --size 96 --seed 3` plays
one of them, and `--save` keeps the city so that it can be looked at.

Reading the losses has been worth more than the wins. They showed that favour
lost to one missed demand could never be won back (so there are now gifts to the
king), and that stores fill with clay until there is no room for the pots. The last
round showed that a deserted city went on for ever (it is lost after two years now),
that great temples were asked of maps too small to pay for them, and that the player itself built
markets on roads without homes, and waited for timber that it could have bought.

## Orders without sense

`tools/harness/src/chaos.rs` gives random orders to empty land, to towns at war
and to two large cities from old saves. The books must balance after every round,
and a copy that was saved and loaded must fare exactly the same.

## Invariants

Checked every simulated day unless `--fast` is given:

- Goods made and bought equal goods used, sold, lost and held.
- The treasury equals its ledger.
- The people counted equal the people housed, and those who came less those who left.
- No stock is negative, and none is promised twice.
- Every building owns its tiles, and every walker with a home has one that stands.
- Desirability and well coverage equal a full recalculation.
