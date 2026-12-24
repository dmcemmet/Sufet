# Campaign

You are a governor of the Phoenician cities, from the ruin of the Bronze Age to
the wars of Carthage, seven and a half centuries later. The chart of the Great
Sea is the hub: win a mission and the next places open. The first seven missions
are about trade. Then the empires come, and with them walls, armies and great
works.

![The chart](screenshots/campaign.jpg)

| Mission | Year BCE | Opens after | About | Goals |
|---|---:|---|---|---|
| Gebal (Byblos) | 1070 | | Streets, houses, wells, food, safety | 200 people, 8 mudbrick cabins |
| Sarepta | 980 | Gebal | Workshops, stores, tax, sweet water | 500 people, 8 plastered houses, 2,000 shekels |
| Tyre | 960 | Sarepta | An island that must buy its bread; Solomon's orders | 900 people, 9,000 shekels from trade, 3 routes, a temple |
| Arwad | 876 | Tyre | Living on rain; tribute | 450 people, 6 courtyard houses, favour 60 |
| Kition | 840 | Tyre | Mines, farms and presses; the first raid | 600 people, 25 loads of oil and 15 of copper sold, a temple, favour 60 |
| Qart-hadasht (Carthage) | 814 | Arwad or Kition | A large city; Libyan neighbours | 1,000 people, 6 two-storey houses, 5,000 shekels, mood 25 |
| Gadir (Cádiz) | 770 | Arwad or Kition | Silver from Tarshish, and the first great work | 700 people, 3,000 shekels cast, 15 loads of oil sold, the great temple of Melqart |
| Tyre besieged | 586 | Carthage or Gadir | Babylon lands three times and takes no silver | 1,100 people, 3 attacks beaten off, 3,000 shekels |
| Sidon | 452 | The siege | Coins, a great work, an overlord and a war | 1,200 people, 3,000 shekels struck, the great temple of Eshmun, favour 55 |
| Carthage at war | 310 | Sidon | Agathocles lands in Africa; conquest | 1,300 people, 2 attacks beaten off, the harbour mole, one nation that bows |

Four missions begin with a town that already stands: a quarter of Tyre, Tyre and
Sidon as old towns, and Carthage before its war. They lack work, trade and
defence, and the first years are about finding out what is wrong instead of
laying the first street.

A city that was won in an older version stays open. The computer player wins all
ten in the tests, so none can become impossible unnoticed. It says nothing about
how hard they are for a person.

## The places

Each map is drawn from an outline of the real coast in
[`crates/data/src/places.rs`](../crates/data/src/places.rs), by hand and from
general knowledge of the sites, not traced from a survey. **Distances are wrong
on purpose:** what a city needs lies closer together, and small islands are
larger. Sarepta's is the one map that was edited as text.

| Map | From the real place | Changed for play |
|---|---|---|
| Gebal | A headland with a spring on it, a small cove to the north and a wide bay to the south, Lebanon close behind | Fields on a plain that is narrower in truth |
| Sarepta | A headland south of a bay used as a harbour, and the plain behind | Rock and trees |
| Tyre | An island of two joined reefs, 500 to 800 m off the coast [21], the Sidonian harbour in the north-east and the Egyptian in the south, and springs on the mainland | Wells, some soil and a small wood on the island |
| Arwad | An oblong rock whose double harbour faces the mainland, with one spring | Two small fields. The mainland is out of sight |
| Kition | A lagoon harbour behind a spit of pebbles [22], and the salt lake to the south-west | Copper hills that are a day's walk away |
| Gadir | Small Erytheia, long Kotinoussa and the channel between them [23], the mainland across the bay | Erytheia was the town; here Kotinoussa has more room. The vein of silver |
| Carthage | A headland between the Lake of Tunis and the gulf that is now the Sebkha of Ariana, Byrsa hill, Sidi Bou Said, and the isthmus | A vein of iron |
| Sidon | A headland, the reef that shelters its northern harbour, the round bay to the south, and the river by the temple of Eshmun | The river is wide and near |

21. <https://livius.org/articles/place/tyre>,
    <https://www.ancientportsantiques.com/wp-content/uploads/Documents/PLACES/Levant/Tyr/Tyr-Aubet2024.pdf>
22. <https://cris.haifa.ac.il/en/publications/recent-holocene-paleo-environmental-evolution-and-coastline-chang/>
23. <https://link.springer.com/article/10.1007/s11457-020-09258-w>

| ![Tyre](screenshots/tyre.jpg) Tyre | ![Gadir](screenshots/gadir.jpg) Gadir |
|---|---|

## History and invention

| Mission | What is attested | What we made up |
|---|---|---|
| Gebal | The Egyptian *Report of Wenamun*, set about 1070, has its envoy kept waiting 29 days at the harbour and made to pay for cedar. Whether it is a real report or a story is debated | The empty houses, and you |
| Sarepta | Excavated at modern Sarafand, with a large quarter of pottery kilns. Tyre was rising in the tenth century | A governor sent from Tyre |
| Tyre | Josephus quotes Dius and Menander: Hiram enlarged the city, joined an island to it, felled cedar on Lebanon and built the temples of Melqart and Astarte [24]. 1 Kings 5 has him sell timber to Solomon for wheat and oil. How much of this is history is debated | The size of the orders |
| Arwad | Ashurnasirpal II lists tribute from "Arwad, which is in the midst of the sea". Strabo describes its cisterns and its water from a sea spring | The size of each demand, and the dry years |
| Kition | A Phoenician town on Cyprus, with a large temple built over a Late Bronze Age one. It is usually dated to the ninth century | The king's orders for oil |
| Qart-hadasht | Ancient authors tell of Elissa (Dido), her brother Pygmalion, the oxhide, and a yearly rent to the Libyans. The traditional date is 814 | The goods asked as rent, and the raids |
| Gadir | Finds begin in the late ninth or early eighth century [25], though ancient authors give about 1104. Strabo tells of two bronze pillars eight cubits high in its temple of Melqart [26]. The oracle and three voyages (Strabo 3.5.5) and the anchors of silver (Diodorus 5.35) are **from memory, not looked up** | The orders of the temple in Tyre |
| Tyre besieged | Josephus alone gives thirteen years, some 650 years later; a recent study doubts a siege of that length [27]. Ezekiel 29:18 has the shoulders rubbed raw and no reward. It ended in terms | **Every landing.** No source has Babylon reach the island |
| Sidon | The family of Eshmunazar built for Eshmun at the spring outside the city. Sidon served Persia with its fleet, and struck some of the first Phoenician coins about 450 [1][2] | Athens attacking the city itself. Its fleet did fight around Cyprus in those years (from memory, not looked up). The deserters, and every order of the king |
| Carthage at war | Agathocles escaped the blockade of Syracuse in 310, landed in Africa, won at Tunis, and left his army behind in 307. Peace restored what had been before [28] | The size and dates of the attacks. Carthage's famous round harbour is usually dated later than this |

1. <https://www.coinweek.com/ancient-phoenician-coins/>
2. <https://collections.ecu.edu/os/s/EarlyPhoenicianCoins>
3. The temple: <https://en.wikipedia.org/wiki/Temple_of_Eshmun>
24. <https://lexundria.com/j_ap/1.106-1.127/wst>
25. <https://revistas.ucm.es/index.php/GERI/article/viewFile/46664/43802>
26. <https://en.wikipedia.org/wiki/Temple_of_Hercules_Gaditanus>
27. <https://www.degruyterbrill.com/document/doi/10.1515/jah-2022-0007/html>,
    <https://en.wikipedia.org/wiki/Siege_of_Tyre_(586%E2%80%93573_BC)>
28. <https://en.wikipedia.org/wiki/Agathocles_of_Syracuse>,
    <https://en.wikipedia.org/wiki/Battle_of_White_Tunis>

### The nations

Seventeen peoples trade, ally or fight, each only in its own time: Assyria gives
way to Babylon and then to Persia, and Euboea to Athens. What they sell follows
what is known of ancient trade in broad outline: tin and silver from the far
west, copper from Cyprus, grain and linen from Egypt. **Their dates, strength,
wealth and temper are ours, written from general knowledge and not checked
against sources.** On the World page the cities of the Levant stand further
apart than in truth, so that their marks can be told apart.

### Voyages, colonies and games

| In the game | What the sources say | What is ours |
|---|---|---|
| The road to Ophir | 1 Kings 9:26–28 sends Hiram's sailors from Ezion-geber to Ophir for gold. Where it was is unknown | Price and length |
| Around Africa | Herodotus 4.42 alone, in three years, sowing corn on the way [10]. Many find it credible; nothing proves it | The pharaoh's reward |
| The tin islands | Himilco's report is lost. Pliny mentions him, and Avienus, 900 years later, gives four months and sea beasts [11] | That tin came of it |
| The burning mountain | The *Periplus* of Hanno, known from one Greek manuscript, begins with 60 ships and 30,000 people [12] | A single ship, and the year |
| The isle in the ocean | Diodorus 5.19–20 tells of Phoenicians blown out to a great island [13]. Madeira is one guess | What they brought home |
| Colonies | Ancient dates are about 1104 for Gadir and 1101 for Utica, but finds begin in the ninth century or little before [14] | We use the old dates. All costs and goods |
| Water from the sea bed | Strabo 16.2.13: a lead funnel and a leather pipe at Arwad [15] | That it needs no war |
| The games of Melqart | Games at Tyre every four years appear in 2 Maccabees 4:18, in the second century [16]. An "awakening" of Melqart goes back to Hiram in Josephus [17] | **Holding games so early, every second year, with song** |
| Carthage's tithe to Melqart | Ancient authors mention it (from memory, not looked up) | |
| Tomb robbers | The coffins of Ahiram and Eshmunazar curse whoever opens them [18][19] | How long robbers need. The tower follows the tombs at Amrit, from memory |
| Corsairs before the harbour | Piracy is as old as Homer, who has Phoenicians steal children (Odyssey 15; from memory, not looked up) | **When, how many, and their price** |
| Earthquakes | Strabo 1.3.16 tells of one that swallowed a city above Sidon [20] | How often |

10. <https://www.livius.org/sources/content/herodotus/herodotus-on-the-first-circumnavigation-of-africa>
11. <https://en.wikipedia.org/wiki/Himilco>, <https://www.livius.org/articles/person/himilco/>
12. <https://en.wikipedia.org/wiki/Hanno_the_Navigator>
13. <https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Diodorus_Siculus/5B*.html>
14. <https://www.worldhistory.org/phoenician_colonization/>
15. <https://textbase.scriptorium.ro/strabo/the_geography_of_strabo/book_xvi/chapter_ii/13>
16. <https://biblehub.com/catholic/2_maccabees/4-18.htm>
17. <https://en.wikipedia.org/wiki/Melqart>
18. <https://en.wikipedia.org/wiki/Ahiram>
19. <https://en.wikipedia.org/wiki/Sarcophagus_of_Eshmunazar_II>
20. <https://deadseaquake.info/EarthquakeCatalogOfTheDeadSea/PosidoniusQuake_Summary.html>

### Metals

| In the game | Evidence |
|---|---|
| Bronze needs imported tin | Tin was scarce in the Near East and came from afar; from where is argued [4] |
| Iron beside bronze from the start | Iron spreads in the Levant during the twelfth to tenth centuries, while bronze stays in use [5][6] |
| Silver by weight, then coins | Cut silver was weighed as money until coinage [7]. Phoenicians took silver from Anatolia and Sardinia, then Iberia [8] |
| Purple from murex | Well attested; heaps of shells lie at Sidon and Tyre [9] |

4. <https://en.wikipedia.org/wiki/Tin_sources_and_trade_during_antiquity>
5. <https://www.thetorah.com/article/the-history-of-iron-in-ancient-israel>
6. <https://discovery.ucl.ac.uk/1446144/>
7. Gentelli 2021, on hacksilver:
   <https://acuresearchbank.acu.edu.au/download/94b6a3d3ab12ba53603a0022407dcc827fb17c590c81309b9330fb7ebd4c396d/4327554/OA_Gentelli_2021_Metal_provenance_of_iron_age_hacksilber.pdf>
8. <https://cris.huji.ac.il/en/publications/lead-isotopes-in-silver-reveal-earliest-phoenician-quest-for-meta/>.
   How early the voyages west began is contested
9. <https://www.worldhistory.org/Tyrian_Purple>

### Gods, customs and art

- The two pillars of Melqart's temple are in Herodotus:
  <https://en.wikipedia.org/wiki/Melqart>. The great temple is also modelled on
  the one Hiram's builders raised in Jerusalem (1 Kings 5–7).
- The *marzeah*, a drinking brotherhood that remembered its dead:
  <https://openscience.ub.uni-mainz.de/bitstream/20.500.12030/3849/1/100002415.pdf>
- Palmettes, lotus, sphinxes and winged discs in the interface follow Phoenician
  ivories: <https://www.worldhistory.org/Phoenician_Art/>,
  <https://www.metmuseum.org/art/collection/search/324693>
- Phoenician cities sent soldiers to Qarqar in 853:
  <https://en.wikipedia.org/wiki/Battle_of_Qarqar>
- **Conjecture:** public schools of writing, wrestling for Melqart, and what the
  four blessings do. **From memory, not looked up:** soldiers' dress, the ships,
  the ship sheds at Kition.

Dates are traditional or approximate. The founding stories of Carthage come from
Greek and Roman writers, centuries later. A historian has not reviewed the text.

## Adding a mission

1. Add an entry to `data/scenarios.ron`: briefing, silver, goals, lessons,
   demands, raids, partners, `stances`, `lively`, dry years, and a list of buildings if it should be limited.
2. Draw a map in `data/maps/<id>.txt`, or add its shape to
   `crates/data/src/places.rs` and run `cargo run --release -p xtask -- maps`.
3. List the map in `MAPS` in `crates/data/src/lib.rs`, and place it on the chart in `crates/ui/src/campaign.rs`.
4. To begin with a town, let the steward build one and correct it by hand:
   `sufet-headless town --scenario <id> --people 400 --out data/towns/<id>.txt`.
   List it in `TOWNS`. The format is described in `crates/sim/src/town.rs`.
5. Translate its texts ([how](TRANSLATING.md)).
6. Add it to `crates/harness/tests/cities.rs`, and see that the steward wins.

A goal can use any metric listed by the [harness](HARNESS.md#metrics).
