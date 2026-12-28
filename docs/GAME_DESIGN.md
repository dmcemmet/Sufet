# Game design

Working title: **SUFET**. This is the whole intended game. A
[prototype](#22-the-prototype) of its core is playable; §22 lists what is in it
and where it differs.

Contents:
[1 Vision](#1-vision) ·
[2 Setting](#2-setting) ·
[3 Core loop](#3-core-loop) ·
[4 Map, time and units](#4-map-time-and-units) ·
[5 Walkers](#5-walkers) ·
[6 Housing](#6-housing) ·
[7 Water](#7-water) ·
[8 Labour, food and goods](#8-labour-food-and-goods) ·
[9 Trade](#9-trade) ·
[10 Money, empires and favour](#10-money-empires-and-favour) ·
[11 Gods](#11-gods) ·
[12 Hazards](#12-hazards) ·
[13 Military](#13-military) ·
[14 Buildings](#14-buildings) ·
[15 People](#15-people) ·
[16 AI](#16-ai) ·
[17 Campaign](#17-campaign) ·
[18 Interface](#18-interface) ·
[19 Graphics](#19-graphics) ·
[20 Sound](#20-sound) ·
[21 Scope](#21-scope) ·
[22 The prototype](#22-the-prototype)

Every number here is a starting value for tuning. They were chosen to be
consistent with each other (see [the worked example](#worked-example-a-city-of-2000)),
but no person has playtested them yet. For everything already built, the files in
`data/` are the authority, not this document.

---

## 1. Vision

A 2D isometric city builder in the tradition of *Caesar III*, *Pharaoh* and
*Zeus*. You lay roads, place buildings, and watch little people carry the
city's life along those roads. The city is readable by looking at it: if a
house declines, you can find out why by following a walker.

### Pillars

1. **The city is made of people.** Goods and services move by visible walkers.
   No service appears without someone delivering it.
2. **Housing is the scoreboard.** Houses evolve and decline with the services
   and goods that reach them. Everything else exists to feed that.
3. **Little land, all sea.** Islands and headlands are cramped. You build
   upward, collect rain from roofs, and buy what you cannot grow.
4. **Two seasons.** *Winter fills the cisterns; summer fills the treasury.*
   The rain season and the sailing season alternate and set the rhythm of play.
5. **No mysteries.** The game can always explain why something is happening.

### What we keep, and what we change

| Classic mechanic | Decision | Reason |
|---|---|---|
| Roaming service walkers | Keep, but make routes predictable (§5) | Random turns at junctions were the best-known frustration |
| Housing evolution and desirability | Keep | It is the heart of the genre |
| Storehouses, cart-pushers, special orders | Keep | Logistics is half the game |
| Labour-recruiting walkers | Drop; require a road link to housing instead | Adds fiddling, not decisions |
| Requests and favour from a distant ruler | Keep, with *several* competing empires | Suits the setting and adds real choices |
| Gods who bless and punish | Keep, with visible causes and warnings | Feedback was often opaque |
| Multi-stage monuments | Keep | Gives long-term goals |
| Battles with formations | Reduce | Rarely the reason people played |
| Fixed mission list | Keep, plus colonies that persist as trade partners | Makes the campaign feel connected |

### Audience and session

Players who know the originals, and builders who like systemic games. A
mission lasts 1–4 hours. Pausing, building while paused, and saving anywhere
are always allowed.

---

## 2. Setting

**The Phoenician cities and their colonies, about 980–539 BCE**: Tyre, Arwad,
Byblos, then Kition, Carthage, Motya and Gadir.

The Sierra/Impressions series covered Rome, Egypt, Greece (with Atlantis) and
China. Phoenicians and Carthage turn up there as trade partners, rivals or Roman
provinces, but never as a civilisation you play. A search in
December 2026 found no Phoenician game in this style; the nearest neighbour,
*Nebuchadnezzar*, covers Mesopotamia. Repeat that search before announcing.

### Why it suits the genre

| Historical basis | Mechanic it gives us |
|---|---|
| Island cities with little land and many-storeyed houses (Strabo on Tyre) | Houses grow upward on a fixed plot |
| Scarce fresh water; cisterns on Tyre and Arwad | Seasonal rain harvesting |
| Strabo's report that dye-works made Tyre unpleasant but rich | Purple dye: best export, and a wind-blown stench |
| Sea trade as the basis of wealth | Harbours, ships, sailing season |
| Tribute to Assyria and later empires | Competing imperial demands |
| Colonies from Cyprus to Spain | A campaign that is naturally a chain of new cities |
| A governor (*soken*) of a Qart-hadasht, "servant of Hiram" (Baal Lebanon inscription) | The player's role |
| "Judges" ruling Tyre after its kings (Josephus, *Against Apion* 1.157) | The last title in the career |

*Soken* is the player's rank for most of the campaign: a governor appointed by
the king. *Sufet* ("judge"; the Punic word, by way of Latin *sufes*; its Hebrew cousin is *shofet*) is the rank reached at the end,
and it follows the one-title naming of the games that inspired this one.

### Alternatives considered

| Setting | For | Against |
|---|---|---|
| **Phoenicia** | Mechanics follow directly from history; built-in campaign | Fewer surviving buildings to copy |
| Indus Valley | Superb drainage, standard bricks, monsoon | Script undeciphered: rulers, gods and wars would be invented |
| Achaemenid Persia | Qanats, gardens, royal road | Imperial scale, not city scale |
| Khmer Angkor | Water engineering, temples | Medieval, not ancient |
| Kush or Aksum | Fresh and striking | Kush plays close to *Pharaoh* |
| Mesopotamia | Classic fit | Already covered by *Nebuchadnezzar* |

### Historical stance

- Plausible rather than exact. An in-game codex says what is attested, what is
  inferred and what we invented.
- Money is weighed silver in **shekels**. Coins came late in this period.
- Glass is core-formed vessels and beads, not blown glass.
- Slavery existed and the codex says so. It is not a trade good or mechanic.
- Child sacrifice at Carthage is disputed. It is discussed in the codex and is
  not a mechanic.
- Much of what we know comes from the Phoenicians' rivals. The codex notes this.

---

## 3. Core loop

```
 place roads and plots -> settlers arrive -> workers staff buildings
        ^                                             |
        |                                             v
  spend on expansion <- taxes and exports <- food, goods, services
        |                                             |
        +---- houses evolve, needs increase <---------+
```

| Time scale | What the player does |
|---|---|
| Seconds | Place, inspect, follow a walker |
| A season (about 2–3 min) | Fill cisterns or load ships; fix one shortage |
| A year (about 6 min) | Answer an imperial demand, open a route, add a district |
| A mission | Reach population, housing, treasury, favour or monument targets |
| The campaign | Rise from soken of a potters' town to sufet of Tyre |

**Winning:** every goal of the mission is met at the same time.
**Losing:** debt beyond the limit for 12 months, dismissal by the king when
favour hits zero, two years without a single inhabitant, or the counting house
taken twice by the same enemy. The last page says which of these it was.
Sandbox maps have no goals.

---

## 4. Map, time and units

### Map

- Square tile grid in 2:1 isometric projection. Sizes 80, 120 and 160 tiles.
- Terrain: plain, fertile plain, rock, sand beach, cliff, shallow water, deep
  water, marsh, forest, groundwater, ore, and murex bed. Two height levels.
- Every map has a land entry, a sea entry, or both. An island map has sea only.
- One fixed camera direction in 1.0. Rotation would multiply the art workload.

### Time

| Unit | Length |
|---|---|
| Tick | Smallest simulation step |
| Day | 40 ticks |
| Month | 16 days |
| Year | 12 months = 192 days = 7,680 ticks |
| Normal speed | 20 ticks per second, so a year is 6 min 24 s |
| Other speeds | Pause, 0.5×, 2×, 4×, 8× |

| Months | Season | Effect |
|---|---|---|
| Nov–Mar | Rains | Cisterns fill; deep-water ships stay in port |
| Apr–Oct | Sailing | Ships run; almost no rain |
| May–Jun | Grain harvest | Barley arrives in one burst |
| Sep–Oct | Vintage and olives | Grapes and olives arrive |

### Units

- 1 **load** = 100 units. Carts carry 1 load, porters carry 1, donkeys 4.
- Water is counted in **jars**.
- The simulation uses integers only (see the technical design).

---

## 5. Walkers

### Kinds

| Kind | Movement | Examples |
|---|---|---|
| **Roamer** | Walks a patrol from its building and serves houses near it | Water carrier, healer, priest, bazaar seller, luxury merchant |
| **Courier** | Shortest road path to a chosen target and back | Cart-pusher, bazaar buyer |
| **Traveller** | Path to a fixed point, over open land if needed | Settler, emigrant, caravan |
| **Vessel** | Path over water | Fishing boat, merchantman, galley |
| **Responder** | Called to an event | Watchman to a fire, guard to a thief |
| **Soldier** | Company orders | Spearmen, archers |

### Roaming rules

These rules are the most important feel decision in the game.

1. A roamer walks up to **40 road tiles**, then returns by the shortest path.
2. Speed is 1 tile per 10 ticks (2 tiles per second at normal speed).
3. It serves every house within **2 tiles** of its position, including diagonals.
4. At a junction it takes the exit that **its building used least recently**.
   Ties go clockwise from north. It turns back only at a dead end.
5. The building keeps this memory between trips, so patrols rotate evenly
   through a district instead of depending on luck.
6. **Gateposts** on a road block chosen walker categories. Couriers and
   travellers always pass.
7. Selecting a service building previews its next four patrols.

Rule 4 replaces random turns. The same layout always gives the same coverage,
which also makes coverage testable.

### Coverage

A house has one meter per service, from 0 to 96 days. A visit sets it to 96;
it falls by 1 per day. The service counts as present while above 0. A worst-case
patrol is 40 tiles out and 40 back (800 ticks) plus 80 ticks of rest: 22 days.
A house must therefore be passed at least once in every four patrols.

### Pathfinding

Roads for couriers and roamers, open land for travellers, water for ships.
Diagonal steps are allowed only off-road and on water. When a path is broken,
the walker re-plans; if that fails it goes home, and its load is returned to
the building. **Goods are never silently destroyed**: any loss is an event.

---

## 6. Housing

Houses always occupy a **2×2 plot** and grow taller. Settlers arrive when a
plot lies right beside a road that connects to a map entry, and city mood
is not negative.

Each tier needs everything from the tiers below it, plus its own additions.

| Tier | Name | People | New requirement | Desirability | Tax per year at 10% |
|---:|---|---:|---|---:|---:|
| 1 | Reed shelter | 8 | Road access | −99 | 0 |
| 2 | Driftwood hut | 12 | Water (any) | −10 | 4 |
| 3 | Mudbrick cabin | 16 | One food | −5 | 8 |
| 4 | Mudbrick house | 20 | One god's shrine or temple | 0 | 14 |
| 5 | Plastered house | 26 | Pottery | 4 | 22 |
| 6 | Courtyard house | 32 | Sweet water, music | 8 | 34 |
| 7 | Two-storey house | 40 | Olive oil, healer | 14 | 50 |
| 8 | Three-storey house | 50 | Second food, scribe school | 20 | 70 |
| 9 | Tower house | 62 | Cloth, second god | 27 | 95 |
| 10 | Merchant's house | 40 | Wine, games ground | 36 | 260 |
| 11 | Merchant's mansion | 44 | Furniture, third food, third god | 46 | 380 |
| 12 | Shipowner's palace | 48 | Purple cloth, glass | 58 | 540 |

- **Workers:** 40% of the people in tiers 1–9. Tiers 10–12 are elite
  households: no workers, high tax.
- Reaching tier 10 *removes* 25 workers and 22 people from a plot. Too
  much luxury can starve industry; this is intended.
- **Hysteresis:** a house upgrades after 8 days with all needs met and
  declines after 32 days with one missing. A warning icon appears on day 1.
- A plot can be locked at a maximum tier by the player.

### Consumption

| Item | Rate |
|---|---|
| Food | 6 units per person per year, split between available types |
| Water | 12 jars per person per year |
| Pottery, oil, wine | 2 units per person per year each, from the tier that needs it |
| Linen, woollen cloth, robes | 1 unit per person per year each, from the tier that needs it |
| Furniture, glass, purple | 1 unit per person per year each |

### Desirability

Each building adds a value that fades with distance. Gardens, statues, temples
and paving raise it; industry, storehouses and barracks lower it. The dyeworks
is the special case:

**Stench** is carried by the wind. A dyeworks affects tiles up to 2 away
upwind and 8 away downwind, in a cone. Each map has one prevailing wind,
shown on the map and in the overlay. In a storm it may shift for a few days.

---

## 7. Water

Water is the signature infrastructure problem.

| Source | Gives | Limits |
|---|---|---|
| Well | Basic water to houses within 3 tiles | Only on groundwater tiles, which are rare on islands |
| Rain cistern (3×3) | Sweet water to fountain houses | Fills only in the rains; stores 3,500 jars |
| Fountain house (2×2) | Sends out water carriers | Must be joined by channel to a cistern |
| Channel | Joins cisterns and fountain houses | Runs beneath roads |
| Water boat | Sweet water from the mainland or a sea spring | Needs a wharf; stops in storms and sieges |

A cistern collects from the 17×17 area centred on it. Each roofed or paved
tile there yields **30 jars per year**, spread over the five rainy months. When
areas overlap, a tile feeds only the nearest cistern.

At 60% roofed or paved, one cistern collects about 5,200 jars: enough for about
430 people. The seven dry months need about 3,000 of those, so a full cistern
lasts the summer with a small margin.

The tension: a 2×2 courtyard house has 32 people who drink 384 jars, while its
roof yields only 120. Dense districts must import water from paved courts,
from thinly populated districts, or by boat. A map may have dry years, always
announced by an omen in autumn.

---

## 8. Labour, food and goods

### Labour

Each network of roads and ferries has a labour pool of its own: the people whose
doors stand on it. A building hires from the pool of the road at its door. The player ranks sectors by priority. Output
scales with staffing; below 25% the building stops. A workplace can be closed by
order: its people take other posts and its wages stop.

Unemployment above 12% lowers mood; labour shortage is shown per sector.

### Food

| Building | Output, loads per year | Workers | Feeds |
|---|---:|---:|---:|
| Fishing quay | 14 | 8 | 233 |
| Wheat field | 14 (one harvest) | 12 | 233 |
| Barley farm | 12 (one harvest) | 10 | 200 |
| Vineyard | 10 (one harvest) | 9 | 166 |
| Date palms | 10 (one harvest) | 7 | 166 |
| Hunters' lodge | 10 at most | 8 | 166 |
| Fig orchard | 9 (one harvest) | 7 | 150 |
| Goat fold | 8 | 6 | 133 |
| Vegetable garden | 7 | 6 | 116 |

A scenario names the `foods` of its land, four to six of the nine; the rest is
bought abroad. Better houses ask for more kinds: two for a courtyard house,
three above it, four for a merchant prince. A test makes sure that every
mission has room for each of its foods and can reach the best house.

**Herds** settle on open ground far from houses: two to eight on a map, six head
each. They graze, stray, bolt from a shot, and move when the city comes near. A
killed animal is replaced after five months by one that walks in from the edge.
They have dice of their own, so nothing else in the city depends on them.

### Production chains

| Raw material | From | Loads per year | Workers |
|---|---|---:|---:|
| Clay | Clay pit, on clay ground | 24 | 10 |
| Sand | Sand pit, by beach | 24 | 8 |
| Olives | Olive grove | 24 | 8 |
| Grapes | Vineyard | 24 | 10 |
| Wool | Sheepfold | 24 | 8 |
| Murex | Murex landing, by a bed | 12 | 10 |
| Cedar | Cedar camp, by forest | 12 | 12 |
| Stone | Quarry, cut into rock | 16 | 14 |
| Copper | Copper mine, by ore | 12 | 14 |
| Silver | Silver mine, by ore | 8 | 16 |
| Tin, ivory | Import only | – | – |

| Product | From | Inputs per year | Output per year | Workers |
|---|---|---|---:|---:|
| Pottery | Potter | 12 clay | 12 | 12 |
| Olive oil | Oil press | 12 olives | 12 | 10 |
| Wine | Winery | 12 grapes | 12 | 10 |
| Linen | Linen weaver | 12 flax | 12 | 8 |
| Woollen cloth | Wool weaver | 12 wool | 12 | 10 |
| Fine robes | Robe maker | 6 woollen cloth, 1 purple | 6 | 12 |
| Glass | Glasshouse | 6 sand | 6 | 12 |
| Furniture | Cabinetmaker | 6 cedar, 1 ivory | 6 | 12 |
| Bronze | Bronze foundry | 6 copper, 1 tin | 6 | 14 |
| Purple cloth | Dyeworks | 12 murex, 3 cloth | 3 | 16 |

Forests thin out as they are cut and regrow slowly. Murex beds decline if more
than two landings share one, and recover when rested.

### Storage

- **A load is 100 units.** The player sees wares in loads (*2.5 olive oil*) and
  food in units, called measures (*250 barley*). The rules, the data (`want`) and
  the saves count units everywhere.
- **Storehouse:** 8 bays, 4 loads each, any goods except food.
- **Granary:** 2,400 measures of food.
- **Dock:** 15 bays, 4 loads each, for goods on their way out or in. What is for
  sale lies side by side, each kind with its share of the bays and at least one.
  When no bay is free, a merchant lands nothing.
- Orders per good: *accept*, *do not accept*, *fetch* and *empty*, and the
  most of it that the store takes in, by eighths of its room.
- Couriers prefer the nearest valid store. A blocked courier waits at its
  building and shows the reason.

### Distribution

A **bazaar** sends *buyers* to stores and *sellers* on patrol. Sellers refill
houses with the food and goods the player has allowed at that bazaar. One buyer
goes for food and another for wares, each for what is shortest. A buyer does not walk for less than half a load while there is more of something else.
It takes up to 4 loads a trip from the nearest store by road that has them, at
any distance, but the longer the way, the fewer the trips.

A **luxury market** does the same for the great houses alone, with every ware
that they ask for. Where it can be built, bazaars leave out what only great
houses want: bronze and purple.

---

## 9. Trade

### Foreign traders

As in the classics: pay to open a route on the world map, then set each good
to import, export or neither, with stock limits. Each partner buys and sells
fixed yearly quotas. Quotas, not production, limit income.

Ships come only in the sailing season. Caravans come all year on maps with a
land entry.

### Your own ships

From mission 4 the player can build merchantmen and assign them to routes.

| | Foreign trader | Own ship |
|---|---|---|
| Margin | Base price | +30% on exports, −20% on imports |
| Up-front cost | Route only | Ship: 12 cedar, 4 cloth, 400 shekels |
| Risk | None | Storms and pirates; an escort lowers the second |
| Range | Known ports | Can discover new ports |

An own ship may sail out of season at a clearly stated risk of loss.

### Prices, shekels per load

What partners pay you and what they ask, from the lowest price to the highest.
`data/partners.ron` has every one.

| Good | They pay | They ask |
|---|---:|---:|
| Barley | 30–45 | 28–40 |
| Bronze | 300–330 | 340–360 |
| Cedar | 90–125 | 65–85 |
| Cheese | – | 38–40 |
| Clay | 20 | 30 |
| Woollen cloth | 140–165 | 165–170 |
| Copper | 50–75 | 45–65 |
| Dates | – | 36–38 |
| Figs | – | 38–45 |
| Fish | – | 35 |
| Flax | 30–34 | 40–45 |
| Grapes | 38–50 | 40–42 |
| Iron | 240–260 | 220–230 |
| Iron ore | – | 40–50 |
| Linen | 110–130 | 135–145 |
| Meat | – | 42–45 |
| Murex | – | 55–60 |
| Olive oil | 120–155 | 120–155 |
| Olives | 30 | 45–60 |
| Pottery | 110–135 | 100–140 |
| Purple cloth | 1,050–1,300 | – |
| Fine robes | 490–610 | 620–640 |
| Silver ore | 120 | 70–100 |
| Stone | – | 75 |
| Tin | – | 150–210 |
| Vegetables | – | 32–34 |
| Weapons | 380–430 | 370–430 |
| Wheat | 34–50 | 34–42 |
| Wool | 40 | 45–65 |

A mint turns a load of silver ore into 200 shekels by weight.

**Balance rules**, kept by `crates/sim/tests/prices.rs`:

- A good made in a workshop earns 60–125 shekels a year for each worker of its whole
  chain, at the middle price: iron 62, weapons 74, bronze 78, pottery 85, linen 90,
  robes 107, oil 111, woollen cloth 114, purple 120. Iron is meant for the blacksmith.
  Purple also needs a murex bed and brings the stench.
- Every workshop adds at least 60 shekels a worker to what its raw goods would fetch.
- No partner pays more for his own wares than he asks for them, not even from the
  city's own ships.

Buying from one partner to sell to another is allowed. Phoenicians lived by it.

---

## 10. Money, empires and favour

### Income and spending

| Income | Spending |
|---|---|
| House tax, collected by a walker | Wages: 6 shekels per worker per year |
| Exports | Construction and imports |
| Harbour dues | Tribute and gifts |
| Silver mines | Festivals, mercenaries |

Tax is 0–25%, normally 10%. High tax lowers mood. Uncollected tax is lost.
The treasury may go to −3,000 shekels, with interest at 10% a year.

### Worked example: a city of 2,000

20 tier-5, 30 tier-6 and 13 tier-7 houses: 520 + 960 + 520 = 2,000 people.

| Check | Need | Supply |
|---|---:|---:|
| Food, loads per year | 120 | 120 from 4 quays, 4 farms, 2 folds |
| Pottery, loads per year | 40 | 48 from 4 potters and 2 clay pits |
| Water, jars per year | 24,000 | 26,000 from 5 cisterns |
| Workers | 659 jobs including services and trade | 800 available |

Yearly money: 2,110 from tax and up to 13,360 from exports (8 pottery, 25 oil,
6 purple, 12 glass), against 3,954 in wages. That leaves about 11,500 for
imports, building and tribute. Exports carry the city, as they should here.
17.6% unemployment means it is ready for its next industry or for a harbour
project. The numbers will be re-derived from the data files by an automated
balance test.

### Empires

Up to three empires watch a city: Egypt, Assyria, then Babylon and Persia,
according to the date. Each has a **favour** score from 0 to 100. There is also
the favour of your own king, who appointed you.

| Request | Example |
|---|---|
| Tribute | 1,500 shekels by next spring |
| Goods | 12 loads of cedar within 18 months |
| Service | Lend two war galleys for a year |
| Embargo | Stop selling timber to Egypt |

Empires conflict. Accepting Assyria's embargo costs Egypt's favour and its
trade. Low favour leads, in order, to a warning, lost trade, a blockade, and
an army. Requests always show the deadline, reward and penalty.

---

## 11. Gods

| God | Domain | Pleased | Angry |
|---|---|---|---|
| **Melqart** | City, sea, colonies | Faster ships, richer trade | Ships delayed or lost |
| **Astarte** | Households, love | Faster immigration, better mood | People leave |
| **Eshmun** | Healing | Sickness fades | Sickness spreads |
| **Baal Shamem** | Sky, storm, rain | A wet winter | Drought or storm |
| **Reshef** | Plague, war, metal | Stronger soldiers, faster foundries | Fire and fever |

Each god has a mood from 0 to 100, driven by temple coverage relative to other
gods, by festivals and by offerings. A mood below 30 gives an omen at least
**three months** before any punishment, naming the god and the remedy. A map
may have a patron god whose mood moves twice as fast.

---

## 12. Hazards

| Hazard | Cause | Prevention |
|---|---|---|
| Fire | Fire risk meter, higher in dry months and for foundries | Watch-post patrol |
| Collapse | Damage meter, higher for tall houses | Mason patrol |
| Sickness | Poor water, no healer, crowding | Healer, sweet water |
| Crime | Low mood, unemployment | Watch-post, lower tax, festivals |
| Storm | Baal Shamem, or winter weather | Breakwater, stay in port |
| Earthquake | Scripted, rare | Mason coverage lowers losses |
| Pirates | Rich own-ship routes | Escort galley |

Risk meters rise steadily and are visible in overlays. A hazard fires when its
meter is full, not on a hidden dice roll. Seeded randomness only varies the
exact day: fire, collapse and fever strike on one day in eight once the meter is
full, so on average there are eight days in which a patrol can still help.

A fire wears down the buildings that touch it and brings them closer to catching
fire. A household with fever is ill for 24 days or until a healer passes; it is
unhappy, and fever builds up faster next door. People beside either are less content.

---

## 13. Military

Kept small. Phoenician cities relied on walls, ships and hired soldiers.

- **Companies** of 16: militia (raised from workers, weak), spearmen (hired,
  need bronze), archers (hired). Maximum six companies.
- **War galleys:** escort own ships, meet pirates, break a blockade.
- **Walls, gates, towers.** Towers are staffed from the labour pool.
- Orders: move, hold, charge, return. Three formations: line, column, loose.
- The computer may resolve a battle if the player prefers.
- **Sieges** are mostly economic: land and sea entries close, and stored food
  and water decide the result.

---

## 14. Buildings

Cost is in shekels. "W" is workers. Effects on desirability are omitted here
and belong in the data files.

### Infrastructure and water

| Building | Size | Cost | W | Purpose |
|---|---|---:|---:|---|
| Road | 1×1 | 4 | – | Movement |
| Paving | 1×1 | 12 | – | Desirability; collects rain; allows no traffic |
| Gatepost | 1×1 | 20 | – | Filters walkers |
| Bridge | 1×N | 40 per tile | – | A road on piles, straight from shore to shore, up to 24 tiles of water. Ships and boats cannot pass it, and it may not shut a harbour off from the sea. Known wherever ferries are |
| Well | 1×1 | 15 | – | Basic water |
| Channel | 1×1 | 8 | – | Joins the water network |
| Rain cistern | 3×3 | 150 | 2 | Stores rain |
| Fountain house | 2×2 | 60 | 4 | Water carriers |
| Watering wharf | 2×2 | 120 | 6 | Water boats |

### Food, raw materials and industry

| Building | Size | Cost | W | | Building | Size | Cost | W |
|---|---|---:|---:|---|---|---|---:|---:|
| Fishing quay | 2×2 | 60 | 8 | | Quarry | 3×3 | 100 | 14 |
| Barley farm | 3×3 | 50 | 10 | | Copper mine | 2×2 | 120 | 14 |
| Fig orchard | 3×3 | 60 | 8 | | Silver mine | 2×2 | 150 | 16 |
| Goat fold | 2×2 | 50 | 6 | | Potter | 2×2 | 70 | 12 |
| Clay pit | 2×2 | 40 | 10 | | Oil press | 2×2 | 80 | 10 |
| Sand pit | 2×2 | 40 | 8 | | Winery | 2×2 | 90 | 10 |
| Olive grove | 3×3 | 60 | 8 | | Weaver | 2×2 | 90 | 12 |
| Vineyard | 3×3 | 70 | 10 | | Glasshouse | 2×2 | 180 | 12 |
| Sheepfold | 3×3 | 60 | 8 | | Cabinetmaker | 2×2 | 160 | 12 |
| Murex landing | 2×2 | 90 | 10 | | Bronze foundry | 2×2 | 200 | 14 |
| Cedar camp | 2×2 | 80 | 12 | | Dyeworks | 3×3 | 250 | 16 |

### Storage, trade and harbour

| Building | Size | Cost | W | Purpose |
|---|---|---:|---:|---|
| Granary | 3×3 | 100 | 6 | Stores food |
| Storehouse | 3×3 | 100 | 6 | Stores goods |
| Bazaar | 2×2 | 60 | 6 | Distributes to houses |
| Trade dock | 3×3 | 150 | 12 | Loads one ship at a time |
| Shipyard | 4×3 | 300 | 20 | Builds fishing boats, merchantmen, galleys |
| Lighthouse | 2×2 | 400 | 6 | Lowers storm losses |
| Breakwater | 1×N | 80 per tile | – | Shelters docks |

### Services and government

| Building | Size | Cost | W | Purpose |
|---|---|---:|---:|---|
| Watch-post | 1×1 | 30 | 6 | Fire and crime |
| Mason's yard | 1×1 | 30 | 5 | Prevents collapse |
| Healer | 2×2 | 80 | 5 | Health |
| Scribe school | 2×2 | 120 | 8 | Teaches the alphabet |
| Music stage | 2×2 | 70 | 6 | Music |
| Games ground | 4×4 | 300 | 12 | Games |
| Counting house | 2×2 | 100 | 6 | Tax |
| Governor's residence | 4×4 | 500 | 10 | Raises the tax limit; sends envoys |
| Festival square | 5×5 | 250 | – | Festivals |

### Religion and beauty

| Building | Size | Cost | W | Purpose |
|---|---|---:|---:|---|
| Shrine | 1×1 | 25 | – | One god, radius 3 |
| Temple | 2×2 | 90 | 4 | One god, sends a priest |
| Great temple | 3×3 | 300 | 10 | One god, twice the coverage |
| Garden | 1×1 | 10 | – | Desirability |
| Statue | 1×1, 2×2 | 40, 120 | – | Desirability |

### Defence

| Building | Size | Cost | W | Purpose |
|---|---|---:|---:|---|
| Wall | 1×1 | 16 | – | Blocks enemies |
| Tower | 2×2 | 120 | 6 | Archers |
| Gate | 2×2 | 100 | – | Lets traffic through walls |
| Barracks | 3×3 | 200 | 10 | Trains and houses companies |
| War harbour | 4×4 | 400 | 16 | Bases four galleys |

### Monuments

Built in visible stages by crews who need delivered materials.

| Monument | Stages | Main materials |
|---|---:|---|
| Temple of Melqart, with its two pillars | 6 | 120 stone, 40 cedar, 20 bronze |
| Cothon, a basin cut from rock | 5 | 160 stone, 60 cedar |
| Causeway joining two islands | 4 | 200 stone |
| Royal palace | 5 | 90 stone, 60 cedar, 12 glass |

---

## 15. People

Every walker has a name, a home building, a state, and things to say.

| Walker | Kind | From | Does |
|---|---|---|---|
| Settler, emigrant | Traveller | Map entry, house | Moves in or out |
| Water carrier | Roamer | Fountain house | Sweet water |
| Bazaar seller | Roamer | Bazaar | Delivers food and goods |
| Bazaar buyer | Courier | Bazaar | Collects from stores |
| Cart-pusher | Courier | Producers, stores | Moves loads |
| Watchman | Roamer, responder | Watch-post | Fire and crime |
| Mason | Roamer | Mason's yard | Repairs damage |
| Healer | Roamer | Healer | Health |
| Priest, priestess | Roamer | Temples | Religion |
| Scribe | Roamer | School | Learning |
| Musician | Roamer | Music stage | Music |
| Athlete | Roamer | Games ground | Games |
| Tax clerk | Roamer | Counting house | Tax |
| Dock porter | Courier | Trade dock | Ship to store |
| Caravan trader | Traveller | Map entry | Land trade |
| Builder crew | Courier | Mason's yard | Monuments |
| Fishing boat, murex boat, water boat | Vessel | Quay, landing, wharf | Gathers |
| Merchantman | Vessel | Sea entry, shipyard | Trade |
| War galley | Vessel | War harbour | Escort, combat |
| Soldier | Soldier | Barracks | Defence |
| Thief, rioter | Traveller | House | Steals, burns |
| Pirate, enemy soldier, enemy ship | Soldier, vessel | Map entry | Attacks |
| Envoy | Traveller | Map entry | Delivers requests |

**Walker lines** are a diagnostic tool as well as flavour. Clicking a walker
gives the most relevant true statement about what it saw: "Half this street has
never tasted oil." Lines are chosen by priority from state, not at random.

**City mood** runs from −100 to 100. It is moved by tax, jobs, wages, food
variety, festivals and hardship, and controls immigration, crime and work rate.
The advisor screen lists each contribution.

---

## 16. AI

"AI" here means game logic. It is all deterministic, and no machine learning
is needed at run time.

| System | Approach |
|---|---|
| Walkers | Small state machine per kind, plus the patrol rule in §5 |
| Couriers | Score each target by path length, free space and order; reserve space and stock before leaving |
| Bazaar buyers | One fetches food, one wares; each the good that is shortest on the stall |
| Migration | Mood and vacancies set a monthly quota; settlers choose the most desirable free plot |
| Trade ships | Queue for docks; leave after 40 days if not served |
| Enemy companies | Flow field to the chosen target; targets ranked by goal: loot, damage or capture |
| Pirates | Pick a route by cargo value, reduced by escorts |
| Empires | Rule tables by period; wants, patience and relations drive requests |
| Rival cities | Not simulated tile by tile. Yearly supply, demand and events only |
| Advisors | Rules over city statistics; each yields a cause, a remedy and a link to the place |
| "Why?" panel | The same rules, asked about one house or building |
| Test governor | A bot that plays through the public command interface, for soak and balance tests |

Three difficulty settings change costs, hazard rates and deadlines. They never
change the rules.

---

## 17. Campaign

This was the first plan. What was built is eight campaigns, described in
[CAMPAIGN.md](CAMPAIGN.md).

The player leads a family of governors over several generations. Dates are
approximate, and early ones are traditional or debated.

| # | City | Date BCE | Teaches | Main goal |
|---:|---|---|---|---|
| 1 | Sarepta | c. 980 | Roads, houses, water, food | 500 people |
| 2 | Gebal (Byblos) | c. 970 | Industry, storage, Egyptian trade | Cedar exports, 1,000 people |
| 3 | Tyre | c. 955 | Religion, tax, monuments | Join the islands; Temple of Melqart |
| 4 | Arwad | c. 870 | Cisterns, water boats, own ships | 1,500 people on a bare rock |
| 5 | Kition | c. 850 | Copper, bronze, colony play | Bronze exports, first militia |
| 6 | Qart-hadasht (Carthage) | c. 814 | Everything on a large open map | 3,000 people, tower houses |
| 7 | Gadir | c. 800 | Silver, distance, pirates | Silver shipped home |
| 8 | Motya | c. 750 | Murex, stench, Greek rivals | Purple industry in little space |
| 9 | Tyre | c. 734 | Assyrian tribute, embargo | Survive with favour above 40 |
| 10 | Tyre | c. 671 | Three empires at once | Keep Egypt and Assyria apart |
| 11 | Tyre under siege | 585–573 | Endurance | Hold for thirteen years |
| 12 | Tyre of the judges | c. 564 | Mastery | Rebuild; become sufet |

**Persistent colonies.** Finished cities stay on the world map. Your closing
rating, from one to three stars, sets their trade quota and the quality of help
they can send. A poorly run Kition means dearer copper later. The lowest rating
must still leave the campaign winnable.

Between missions 5–8 the player may choose the order. Also planned: 6 sandbox
maps and a map editor.

---

## 18. Interface

- Map fills the screen. A side panel holds the minimap, building categories and
  messages. A top bar shows money, people, date, season and wind.
- **Overlays:** water, stench, desirability, fire, damage, crime, health, each
  god, each service, each good, tax, labour, traffic and problems.
- **Right-click** any object for its panel, with a "Why?" section.
- **Advisors:** labour, trade, population, housing, money, health, faith,
  empires, defence and chief.
- Drag to place roads and plots, with cost and validity shown before release.
- Undo works for the last placement until the next tick runs.
- Everything can be done with the mouse. Every action has a key that can be
  changed.
- **Accessibility:** interface scale 1–3×, overlays that do not rely on colour
  alone, captions for speech, and no flashing.
- All text can be translated; English and Polish are in ([how](TRANSLATING.md)).

---

## 19. Graphics

**Direction:** the look of *Pharaoh* and *Zeus*, redrawn for today's screens.
From them we take the 2:1 view, rich pre-rendered buildings full of small
objects, warm stone against green land and blue sea, and carved wood and
parchment around the city. What we change:

| Then | Now |
|---|---|
| One size of tile, about 58×30 pixels | Three: 32×16, 64×32 and 128×64, each rendered on its own, never stretched |
| 640×480 to 1024×768, fixed panels | Any size of window from 1024×720; interface scale 1 to 3 |
| 256 to 65,000 colours, hard edges | Full colour, smooth edges, soft shadows on a separate layer |
| Bitmap type | Free typefaces of an old cut throughout: Metamorphous for headings, Gabriela for text, Cinzel for the title |
| Stiff steps between tiles | Walkers move smoothly between ticks |

| Item | Specification |
|---|---|
| Light | Sun from the lower left, so the face towards the player is bright; blue sky light in the shade |
| Palette | Limestone, lime plaster, mudbrick and cedar. Blue doors and pools. Awnings give strong colour. Purple is kept for things that matter |
| Houses | Each tier is a new building: reed, driftwood, mudbrick, plaster, then courtyards, storeys and roof gardens. The state of a street is readable from afar |
| Shoreline | Blended from corner masks, so coasts are rounded and never show the grid |
| Walkers | About 40 pixels tall at the closest zoom, known by their dress and what they carry |
| Life | Smoke, sails, fires, waves, rain in winter |
| Interface | Cedar frame, parchment panels, gold lettering |

**Pipeline.** All pictures are made by us, by program: models are described in
Rust and drawn by a small ray tracer (`tools/art`). Nothing is painted by hand,
downloaded or taken from other games, and one command renders everything again.
See [ASSETS.md](ASSETS.md).

**Approximate asset count for 1.0:** 65 building types, 12 house tiers with 4
variants, 28 walker types, 5 vessels, 200 terrain tiles, 4 monuments, 120
interface icons and 40 illustrations.

**Tall buildings hide things.** Holding a key flattens buildings to their
footprints. Selected walkers are outlined through walls.

---

## 20. Sound

| Layer | Content |
|---|---|
| Music | 13 pieces for lyre, double pipe, frame drum and voice. Quiet, busy, uneasy, feast and war, plus one theme. Where a mood has several they change every three months |
| Ambience | Chosen from what is on screen: surf, gulls, market, workshops, wind, rain |
| Buildings | A sound of their own, now and then while people work there; a smithy that stands idle is silent. A click on one makes it sound |
| Walkers | Written lines when clicked, with a word in no language: men, women and children, content or cross. Carts, donkeys and oars |
| Interface | Place, demolish, error, coin, message |
| Events | Horn for ships, bell for fire, drum for attack |

- Music and effects are also made by us, by program: plucked strings, reed pipe,
  drums, cymbals and horn are synthesised in `tools/synth`.
- No Phoenician music survives. The style is an informed invention based on
  instruments seen in regional art, and the codex says so.
- About one sound of the city every 0.7 seconds, whatever the speed of the clock,
  panned to where it comes from. Silence while the game is paused.
- Separate volumes for music, for the interface and news, and for the city.
- The simulation never plays sound. It emits events which the audio layer maps
  to sounds, so tests can check that a sound *would* have played.

---

## 21. Scope

**In 1.0:** 12 missions, 6 sandbox maps, all systems above, the map editor,
English text.

**After 1.0:** more languages, mod support beyond data files, salted fish and
sauce trade, linked cities on one map, a Punic expansion.

**Not planned:** multiplayer, 3D, or run-time generated content.

**Cut first if time is short,** in this order: formations, choice of mission
order, map editor in the shipped game, own-ship discovery, games ground.
**Never cut:** predictable walkers, seasonal water, stench, the "Why?" panel,
the headless test harness.

### Decisions made

- **Licence:** MIT for everything, pictures and music included.
- **Art and music:** made for this project, by program, from source kept here.
- **Look:** *Pharaoh* and *Zeus*, modernised (§19).

### Open decisions

1. Final title. *SUFET: Cities of the Purple Dye* is a working title and needs a trademark search.
   "Caesar", the repository name, belongs to an existing series and must not
   appear in the published name or art.
2. Voice acting, or captions with short sounds.

### Sources and confidence

| Claim | Source | Confidence |
|---|---|---|
| Tyre: tall houses, dye-works unpleasant but enriching | Strabo 16.2.23 | Good; translations differ in emphasis |
| Arwad: cisterns, mainland water, sea spring drawn by funnel and leather pipe | Strabo 16.2.13 | Good |
| Governor of a Qart-hadasht serving Hiram | Baal Lebanon inscription (KAI 31), 8th century BCE | Good; which city and which Hiram are debated |
| Thirteen-year siege, then judges | Josephus, *Against Apion* 1.156–159 | Fair; late source quoting Tyrian records. Equating these judges with *sufet* is a common inference |
| Tyre under Assyrian treaty with an official at court | [Oracc: Phoenician city-states](https://oracc.museum.upenn.edu/saao/aebp/Essentials/Countries/Phoenicians/index.html) | Good |
| Assyrian limits on timber sales to Egypt | Nimrud letters (SAA 19) | **To confirm**; not checked against the edition |
| Foundation dates of colonies | Ancient tradition and archaeology disagree | Approximate by design |
| Music, walker names, daily life details | – | Invented where no source is given |

A historical reviewer should check the codex before release.

---

## 22. The prototype

§1–§21 are the plan as first written. Where the two differ, this section and the
data files are right.

**Built:** 75 kinds of building; eight tiers of common houses and four of great
houses; the walker rules of §5; twenty-six goods from fish to purple, nine of them food; herds and
hunters; a market for the great houses; granaries and
storehouses with orders; trade by sea and land over routes with twenty-five
nations; ships of your own; gifts, tribute, vassals, overlords and wars abroad;
raids by land and sea, companies, towers, walls and galleys; four gods with
festivals of three sizes; five great works; colonies, voyages of discovery and
games; ferries and water boats; neighbours in the streets; earthquakes; four
levels of difficulty and a score; storms, corsairs and shut harbours; towns that
stand when a mission begins; culture of four kinds; beauty, stench and wind; tax,
wages, debt and a mint; cisterns and dry years; fire, collapse, fever and theft;
mood and migration; prices that change with the news, and cities at peace; heroes, their halls, quests and beasts; eight campaigns, free play, saving,
English and Polish; lines for every kind of walker; a codex; graphs of the years;
a map editor; controllers and the Steam Deck ([how](CONTROLLER.md)).

**Not built:** wine, glass and furniture; channels; embargoes.

**Different for now:**

| Design | Prototype | Why |
|---|---|---|
| Twelve tiers in one ladder | Eight common, and four for the rich on plots of their own | *Zeus* does it, and a street no longer loses its workers by success |
| Five gods who can be angry | Four who only bless | As in *Zeus*: neglect costs the blessing and nothing else. Reshef is left out |
| Up to three empires with favour | Twenty-five nations with regard, and favour for the ruler of the mission | One rule for all neighbours |
| Hired spearmen and three formations | Citizens, led by the great houses, who stand where they are sent | Losses should be felt |
| A games ground | Wrestling, letters, music and banquets | Four small venues spread better through a city |
| Silver mined into the treasury | Ore goes to a mint, and before 450 BCE that means weighed silver | True to the age |
| Channels join a cistern to its fountains | A fountain draws from any cistern within 14 tiles | One less network to learn; try channels when water is too easy |
| Gateposts block chosen kinds of walker | They turn back all patrols | Simple and enough for small cities |
| Fountains, markets and others all range 40 tiles | 36 to 44, by kind | As in the originals |
| Mood is one number for the city | Each house has its own, and the city's is the average | How the originals did it, and it says *where* people are unhappy |
| Workers go to sectors strictly in order | Half of each sector's fair part is sure | A city short of hands lost its tax or its watchmen altogether, and nobody saw why |
| Raids end when the raiders leave | They are beaten off when half are dead, or else they rob | A siege could be won without an army |
| Wells reach 3 tiles | 4 | 3 left gaps between ordinary blocks |
| Messages are kept | The latest 200 are | Enough for ten years and more |
