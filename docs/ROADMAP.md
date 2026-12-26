# Roadmap

Each milestone ends in something that runs, both in a window and headless. Tasks
are sized **S** (one sitting), **M** (a few) or **L** (split before starting).
No calendar dates are given, since team size is not decided.

A mechanic counts as done under the definition in the
[technical design](TECHNICAL_DESIGN.md#9-testing).

## Where we are

The prototype was built across the milestones rather than through them: enough of
each to play, with final-style art from the start.

| Milestone | State |
|---|---|
| M0 Foundations | **Done**, with our own interface and text code instead of `cosmic-text`. No placeholder art was needed |
| M1 First street | **Done**, except that no outside player has tested it |
| M2 Economy | **Done for the goods we kept**, with schools, wrestling and all twelve kinds of house. Saves survive new versions. Missing: wine, glass, furniture |
| M3 Sea | **Mostly:** cisterns, water boats, ferries, dry years, world map, routes, own ships, colonies, voyages of discovery, harbour mole, purple and its stench, storms |
| M4 Power and faith | **Mostly:** four gods, three festivals, games, nations, tribute, five great works, walls, companies, galleys, wars abroad, corsairs and blockades. Missing: embargoes |
| M5 Campaign | **Begun:** eight campaigns with forty missions, one of them only about trade and one about heroes and beasts, on two charts and on maps after the real places, thirteen of them with a town that stands, free play on generated maps. Cities won return as sister cities; four levels of difficulty and a score. A codex of 188 pages, with a living picture on each. A map editor for maps of one's own. Missing: a historian's review |
| M6 Art and sound | **In place for all that is built** |
| M7 Beta | **Begun:** Polish, keys, colour-blind views, crash reports, controllers and the size of a Steam Deck. Missing: everything that needs players |
| M8 Release | **Begun:** packages for three systems and an installer for SteamOS. Missing: signing, and tries on clean machines |

**Next, in this order**

1. Let people play it, and watch them. Nothing about feel or difficulty has been
   judged by a person yet, nor has the music been judged by ear.
2. Tune by what they say. The computer player proves that missions can be won and that every
   building works, not that it is fun.
3. Try a real controller, a real Steam Deck, and the installer on it.
4. Have a Polish speaker read the Polish, and a historian the history.

```
M0 --> M1 --> M2 --> M3 --> M4 --> M5 --> M7 --> M8
                      \                   ^
                       +-----> M6 --------+
```

M6 (final art and sound) runs beside M4 and M5, since placeholders cover the gap.

---

## M0 Foundations

*Goal: prove the risky technical ideas before building on them.*

| ID | Task | Size | After |
|---|---|---|---|
| 0.1 | Workspace, pinned toolchain, lints, CI on three systems | M | – |
| 0.2 | `sim` skeleton: world, arena, random numbers, tick, hash | M | 0.1 |
| 0.3 | `Command`, `Event`, replay recording and checking | M | 0.2 |
| 0.4 | `DrawList` and CPU backend | M | 0.1 |
| 0.5 | Placeholder art generator | S | 0.4 |
| 0.6 | Harness: `run`, `serve`, `shot`, text maps | M | 0.3, 0.4 |
| 0.7 | Window and GPU backend drawing the same list | M | 0.4 |
| 0.8 | Text with a bundled font on both backends | M | 0.4 |

**Accept when:** a script lays a road and writes a PNG on a machine with no
display; the image and state hash are identical on Linux, macOS and Windows; the
window shows the same scene.

## M1 First street

*Goal: roads, houses, water and walkers. The game's feel can be judged.*

| ID | Task | Size | After |
|---|---|---|---|
| 1.1 | Terrain, placement rules, demolition, undo | M | M0 |
| 1.2 | Data loading and validation | M | M0 |
| 1.3 | Road network and paths | M | 1.1 |
| 1.4 | Roamers with the least-recent-exit rule; patrol preview | M | 1.3 |
| 1.5 | Gateposts | S | 1.4 |
| 1.6 | Settlers; house tiers 1–4; growth and decline | M | 1.3 |
| 1.7 | Wells, shrines, labour pool | M | 1.6 |
| 1.8 | Fishing quay, granary, couriers, bazaar | L | 1.3 |
| 1.9 | `explain` with its first reasons | S | 1.6 |
| 1.10 | Basic interface: build menu, info panel, speed, overlays | L | 1.1 |
| 1.11 | Metrics, trace, invariants | M | 1.8 |

**Accept when:** a scripted 300-person town holds tier 4 for five years; every
decline has a correct reason; playtesters can predict patrols after ten minutes.

## M2 Economy

*Goal: a self-supporting inland town.*

| ID | Task | Size | After |
|---|---|---|---|
| 2.1 | Calendar, seasons, harvests | S | M1 |
| 2.2 | All raw materials and workshops | M | 2.1 |
| 2.3 | Storehouses and special orders | M | 2.2 |
| 2.4 | Money, wages, tax walker, debt | M | M1 |
| 2.5 | Desirability and gardens | M | M1 |
| 2.6 | House tiers 5–9, needs and consumption | M | 2.2, 2.5 |
| 2.7 | Healer, school, music, games | M | 2.6 |
| 2.8 | Fire, collapse, sickness, crime, mood | L | 2.4 |
| 2.9 | Saves with versions and migration | M | 2.4 |
| 2.10 | Test governor, first version, and balance report | L | 2.6 |

**Accept when:** the 2,000-person example in the game design stands up in the
simulation within 10%; the bot keeps a city alive for 50 years on 10 seeds.

## M3 Sea

*Goal: the features that make this game its own. This is the vertical slice: the
point to decide whether to continue.*

| ID | Task | Size | After |
|---|---|---|---|
| 3.1 | Cisterns, channels, fountain houses, water carriers | L | M2 |
| 3.2 | Water boats; dry years and omens | M | 3.1 |
| 3.3 | Water paths, docks, queues | M | M2 |
| 3.4 | World map, routes, quotas, prices | L | 3.3 |
| 3.5 | Sailing season, storms, breakwater, lighthouse | M | 3.4 |
| 3.6 | Shipyard and own ships | L | 3.4 |
| 3.7 | Murex, dyeworks, wind and stench | M | M2 |
| 3.8 | House tiers 10–12 | S | 3.7 |
| 3.9 | One street, one harbour and five walkers in final art | L | M2 |
| 3.10 | Audio layer with test sounds | M | M2 |

**Accept when:** an Arwad-like island is winnable by a person and a script;
outside playtesters finish it and want another; performance targets are measured.

## M4 Power and faith

| ID | Task | Size | After |
|---|---|---|---|
| 4.1 | Five gods, temples, festivals, omens | L | M3 |
| 4.2 | Empires, favour, requests, embargoes | L | M3 |
| 4.3 | Monuments with stages and crews | L | M3 |
| 4.4 | Walls, towers, companies, battles | L | M3 |
| 4.5 | Galleys, pirates, blockade, siege | L | 4.4, 3.6 |
| 4.6 | Advisors and "Why?" for all systems | M | 4.1, 4.2 |

**Accept when:** every system in the game design is playable in a sandbox; a
siege lasting two years can be survived by preparation alone.

## M5 Campaign

| ID | Task | Size | After |
|---|---|---|---|
| 5.1 | Mission format: goals, events, briefing, triggers | M | M3 |
| 5.2 | Map editor (done) | L | 5.1 |
| 5.3 | Campaign state and persistent colonies | M | 5.1 |
| 5.4 | Missions 1–4 with tutorial | L | 5.2 |
| 5.5 | Missions 5–8 | L | 5.4, M4 |
| 5.6 | Missions 9–12 | L | 5.5 |
| 5.7 | Six sandbox maps | M | 5.2 |
| 5.8 | Codex text (done) and historical review | L | 5.4 |

**Accept when:** each mission has a winning replay in CI, and the campaign can be
won with the lowest colony ratings.

## M6 Art and sound

| ID | Task | Size | After |
|---|---|---|---|
| 6.1 | Style guide and palette | M | 3.9 |
| 6.2 | Blender render scripts and atlas packer | M | 3.9 |
| 6.3 | Terrain and shoreline | L | 6.1 |
| 6.4 | Houses, 12 tiers with variants | L | 6.2 |
| 6.5 | All other buildings and monuments | L | 6.2 |
| 6.6 | Walkers and ships | L | 6.2 |
| 6.7 | Interface art and illustrations | L | 6.1 |
| 6.8 | Music | L | 3.10 |
| 6.9 | Ambience, effects, walker lines (written lines done: `data/voices.ron`) | L | 3.10 |

**Accept when:** the asset check reports no placeholders.

## M7 Beta

| ID | Task | Size | After |
|---|---|---|---|
| 7.1 | Balance pass from playtests and bot data | L | M5 |
| 7.2 | Interface polish, accessibility, key settings (done: keys, colour-blind views) | L | M5 |
| 7.3 | Speed and memory pass on weak machines | M | M6 |
| 7.4 | Bug report (done: a file beside the saves), tested on all systems | S | M5 |
| 7.5 | Translation-ready text; one trial language | M | M5 |

**Accept when:** no known crash or lost save; new players finish mission 3
without help.

## M8 Release

| ID | Task | Size | After |
|---|---|---|---|
| 8.1 | Packages (done, by `.github/workflows/release.yml`), an installer for SteamOS (done, untried on a Deck), signing, install tests on clean machines | M | M7 |
| 8.2 | Final title, trademark search, licences, credits | M | M7 |
| 8.3 | Store page, trailer, manual | L | M7 |

---

## Risks

| Risk | Early sign | Response |
|---|---|---|
| Art volume is too great for the team | 3.9 takes far longer than planned | Fewer house variants and animations; share modules between buildings |
| Predictable walkers feel mechanical | M1 playtests | Vary speed, idle moments and clothes, never routes |
| Water is tedious rather than tense | M3 playtests | Larger cisterns, better forecast; keep the rule simple |
| Platforms give different results | Hash mismatch in CI | Hash per subsystem finds the cause; blocked from merging |
| Bot-tuned balance is dull for people | Bot succeeds, players bored | Use the bot only for limits; people decide feel |
| `wgpu` and `winit` change often | Failed upgrade | All behind `gpu` and `app`; upgrade as one task |
| Scope growth | A mechanic without a test or explanation | Use the cut list in the game design |
| Too close to the originals | Any copied art, text or layout | Original assets only; reuse ideas, never content |
