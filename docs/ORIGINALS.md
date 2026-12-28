# How the originals worked

What we learned about *Caesar III*, *Pharaoh* and *Zeus* before writing the
rules, and what we did with it. The sources are the official manual and two
decades of players' experiments. **No code or data of the games, nor of any
remake, was read or used.** Players' findings are measurements, not
documentation, so treat numbers here as good approximations.

## Walkers

| In the originals | In SUFET |
|---|---|
| A *random* walker is not random. It repeats a cycle of four walks, whose first leg is fixed by where it leaves the building [1][2] | Also predictable, but by a rule a player can use: at a junction, take the exit this building has used least lately. The next patrols are drawn on the map |
| Most roam about 26 tiles; engineers, prefects and tax collectors about 43 [3] | 36 to 44 tiles. One way out, then home by the shortest path |
| They serve houses within two tiles, on the way back too [1] | The same |
| One patrol leaves each building at a time | Two when it has all its workers, so that staffing shows in the streets |
| "A trail of granary boys" follows the market buyer with baskets [4] | Basket boys, one for each load up to three. The donkey carries the goods; they are for the eye |
| *Destination* walkers, such as cart-pushers and buyers, take the shortest road, almost any distance [1] | The same |
| Closed loops give the surest coverage; crossings spoil it [1][2] | Loops are still best, but a crossing only shares patrols out, evenly |
| *Pharaoh*'s roadblocks stop roamers but not those walking home or to a target | Gateposts do the same |
| Recruiters must pass a house before a building gets staff | Dropped. A road link to an inhabited house is enough |
| A house may stand two tiles from a road | A house must touch one |

## Why people come and go

From the manual [4] and players' tests [5][6][7]:

- **Every dwelling has its own mood, and the city's is the average.** Causes are
  work, wages against Rome's rate, tax, food, and poor homes beside rich ones.
  The longer a condition lasts, the more it weighs.
- **Mood sets the flow of settlers**, in steps from full to none, and only while
  there are empty places.
- **People leave from the worst houses**, and a declining house turns out those
  it no longer holds.
- Tents feed themselves; better houses expect a market.
- Crime starts in unhappy houses and is held down by a content city.
- Players advise 5–10% out of work: fewer, and buildings lack staff.

We kept all of this. The steps are 100, 80, 60 and 0 per cent. The People page
shows each cause with its weight, which the originals left to guesswork.

## Economy

- Only houses that a collector passes pay tax, and better houses pay far more.
- Trade usually earns more than tax. Each partner takes a yearly quota of 15, 25
  or 40 loads. *Export over N* keeps some for the city.
- Wages are the largest cost. A raw-material building supplies two workshops.

We kept these. Our quotas are 25 for finished goods and 40 for bulk.

Our clay pits need clay ground, seen on the map. We remember that the originals
asked for water nearby, but found no page of theirs to confirm it; a remake of
*Pharaoh* [lists clay deposits near water](https://dalerank.github.io/Akhenaten/wiki/player/buildings/clay-pit.html),
which run out. Ours do not run out, but they do lie near water: every patch
touches the shore, a lake or the damp bed of a stream, in made and campaign maps alike.

## Storage

- A warehouse has eight bays of four loads, one good to a bay; a granary holds
  2,400 units of food.
- Orders for each good: accept, refuse, get, empty.
- A producer sends its cart itself and **stops until the cart is back**. If no
  store will take the goods, the cart waits at the door.
- Markets send buyers to stores, and separate sellers round the houses.
- Sea traders land at a dock, whose porters go to and from the warehouses. In
  *Zeus* a pier has 15 bays of its own, and sells only what lies in them [13].
- Wares are counted in loads and food in hundreds.
- A buyer in *Caesar III* and *Pharaoh* goes no farther than 40 tiles [14].

We kept all but the last. Each bazaar has two buyers, one for food and one for wares.
Ours walk as far as the road goes; a long way costs
them time, which the player can see, while a hidden limit cannot be seen. When a cart is stuck, the building says why.

## Trade routes

From the *Caesar III* manual: a route is paid for once; each partner has yearly
quotas; land merchants deal at warehouses and ships at docks; a ship carries
about twice as much as a caravan; you cannot import and export the same good.
We kept it all, and added ships of your own.

## Houses, culture and beauty in *Zeus*

From its manual [8], pp. 29–37, 105–113 and 152–157.

| In *Zeus* | In SUFET |
|---|---|
| Common houses climb by food, water, culture, fleece, more culture, oil | The same idea with our goods: water, food, faith, pottery, culture, linen, oil, woollen cloth |
| Elite housing is a separate plot. Its people do not work; they pay and fight | Great houses. They pay, and each lets one more company of spearmen serve |
| Schools train performers, who go to venues | Two of our four kinds of culture work so |
| Houses count how many kinds of culture reach them | The same, one to four |
| Beauty raises tax and is needed by the best houses; industry spoils it | It is needed to climb, and moves the mood of the house. Stench on the wind is ours |
| Commemorative monuments must be earned | Steles, one for each great deed |

## Gods and monuments

*Zeus* gave each god a sanctuary and made no enemies of gods without one. So do
we: neglect costs only the blessing. *Pharaoh*'s monuments need workers' camps,
crafts and material by the cartload over years [9]. Ours take stone, timber and
fine goods stage by stage, but need no separate guilds.

## Nations and war in *Zeus*

From the manual [8], pp. 135–147 and 161–179.

| In *Zeus* | In SUFET |
|---|---|
| Cities are allies, rivals, vassals, colonies, a parent city, or distant and trade only | Friend, rival, vassal, overlord, distant, and colonies you found |
| Coins and shields by a city show its wealth and strength; a torch means revolt | The same marks on the World page |
| You may request goods, ask for defensive aid, send gifts. Too many gifts count for less | The same; each gift in a year is worth less, and goods that a nation buys please it most |
| Rivals make demands of you, and you may make demands of them | The same. Rivals and those who dislike you give in only if your companies at home match their men; the rest are asked |
| Cities that like you send gifts of their own | From a regard of 60 |
| Ill-treated allies stop trading | Regard changes prices and yearly loads. A friend below 10 becomes a rival |
| Conquer a rival to make a vassal who pays yearly, or raid for one good | The same two aims, with the odds shown |
| Attacking an ally angers all allies; attacking a rival earns rivals' respect | The same |
| Vassals watch your army and may rebel | The same |
| When invaded you may surrender, bribe or fight | The same three |
| If the palace falls you owe tribute. Beaten twice by the same rival, you lose | The same, with the counting house |
| You throw off an overlord by conquering him, or beating him on your soil | The same |
| Troops overseas need triremes, built of wood and armour | Galleys of timber and weapons, one a company |
| Common people fight as rabble, elites as hoplites and horsemen | Spearmen under the great houses, archers without. No horsemen |
| You can ask allies to strike a rival | Left out |

From *Caesar III* we took companies of 16, a morale that breaks, towers, and up
to six companies. Battles abroad are decided by numbers and up to 15% of luck,
as far as we can tell much as in the originals; their formulas are not published.

## What else we borrowed

Taken from the three games' manuals and from memory of playing them; the numbers
are ours.

| Idea | From | In SUFET |
|---|---|---|
| Colonies that stay on the map | *Zeus* | Founded by ship, or cities won earlier in the campaign |
| Adventures abroad | *Zeus* sends heroes | Voyages of discovery with one ship, and quests of heroes |
| Heroes, their halls and monsters | *Zeus* | [Below](#heroes) |
| Festivals of three sizes, and a square | *Pharaoh* | The same, with a procession that walks there |
| Ferries and water carried by boat | *Pharaoh* | Ferry landings; the sea spring of Arwad |
| Royal tombs and robbers | *Pharaoh* | One kind of tomb. Watchmen keep thieves off |
| Games between cities | *Zeus* | The games of Melqart, every second year |
| Difficulty and a score | All three | Four levels, and the best score kept for each mission |
| Avenues | *Zeus* | Lined with trees, lamps and sphinxes |
| Map bookmarks | *Caesar III* | `F2` to `F4` |
| Closing one workplace | *Zeus* and *Pharaoh* stop whole industries | From the panel of each building |
| Earthquakes | *Caesar III* | They crack buildings; masons decide which fall |

Left out on purpose: angry gods who walk the streets, a salary for the governor, ratings
for the city, and a separate dentist and barber.

## Keys

| In the originals | In SUFET |
|---|---|
| `P` pauses and `Space` flips between the last view and the plain city, in *Pharaoh* [10] and *Zeus* [8]. The *Caesar III* manual has `Space` pause [4] | As in the two later games. Building goes on while paused |
| `[` and `]` change the speed by a tenth [10] | The same keys, over three speeds |
| The row of numbers opens the advisors, in an order that changed from game to game [10][11] | The same row. Labour, army, the ruler abroad, ratings, trade, people, gods, money and the chief advisor stand where *Caesar III* had them; stores, messages and the codex fill the gaps |
| `W` `F` `D` `C` `T` show water, fire, damage, crime and problems; *Pharaoh* adds `X` for tax and `Z` for disease [10][12] | The same |
| `Ctrl` with `F1` to `F3` or `F4` marks a place, the key alone goes back [8][11][12] | The same, for three places |
| `L` goes from legion to legion [10][11] | From company to company |
| Only the arrows and the edge of the screen move the map | The same by default. `W` `A` `S` `D` at the press of a button in the options |
| No keys for building | `R` `H` `V` `G` `Del` `Q` are ours |

## Sources

1. StephAmon, *Predicting Roaming Walks*, and the "Ambulomancy" thread:
   <https://caesar3.heavengames.com/cgi-bin/caeforumscgi/display.cgi?action=st&fn=25&tn=6526>
2. Walker experiments:
   <https://caesar3.heavengames.com/cgi-bin/caeforumscgi/display.cgi?action=st&fn=25&tn=3155>
3. *Walker ranges*:
   <https://caesar3.heavengames.com/cgi-bin/caeforumscgi/display.cgi?action=st&fn=2&tn=1336>
4. *Caesar III* manual, pp. 49–60:
   <https://www.sierragamers.com/wp-content/uploads/2019/12/Caesar_3_Manual.pdf>
5. philon on city mood: thread 5881 of the same forum
6. *Exodus*, on people leaving:
   <https://caesar3.heavengames.com/cgi-bin/caeforumscgi/display.cgi?action=st&fn=25&tn=7552>
7. More on mood:
   <https://caesar3.heavengames.com/cgi-bin/caeforumscgi/display.cgi?action=st&fn=2&tn=7572>
8. *Zeus: Master of Olympus* manual: <https://archive.org/details/Zeus_-_Manual>
9. *Pharaoh* monuments: <https://pharaoh.heavengames.com/faqs/monuments/> and
   <https://strategywiki.org/wiki/Pharaoh/Monuments>
10. *Pharaoh* manual, p. 28, as given by Sierra Help:
   <https://sierrahelp.com/Documents/Misc/Pharaoh_Appendices.html>
11. Keys of *Caesar III*, listed by players: <https://defkey.com/caesar-3-heaven-shortcuts>
12. Keys of *Pharaoh*, listed by players: <https://defkey.com/pharaoh-shortcuts>
13. *Zeus: Master of Olympus*, Prima's official strategy guide, 2000:
    <https://ia600104.us.archive.org/21/items/Tekken3PrimasOfficialStrategyGuide1998/Zeus-MasterOfOlympusprimasOfficialStrategyGuide-2000.pdf>
14. *Caesar III*, the game's mechanics:
    <https://gog.com/forum/caesar_series/caesar_3_understanding_the_game_mechanics_experiments_and_general_infolinks>;
    a remake of *Pharaoh*:
    <https://dalerank.github.io/Akhenaten/wiki/player/buildings/bazaar.html>

## Heroes

How it goes in *Zeus*, from its
[manual](https://archive.org/details/Zeus_-_Manual), a
[guide to its monsters](https://gamefaqs.gamespot.com/pc/291596-zeus-master-of-olympus/faqs/9865)
and [two](https://gamicus.fandom.com/wiki/Zeus:_Master_of_Olympus)
[wikis](https://impressionsgames.fandom.com/wiki/Iolcus_(first)):

| In *Zeus* | In SUFET |
|---|---|
| A hero needs a hall, and comes when the city has all that they ask for | The same: a hall on a lived-in street, and three wishes. You call; the hero is there in twelve days |
| Each monster can be killed by one hero only | The same |
| A monster comes with its scenario and lays waste to the city | It sleeps for five months first, so there is time. Then it wakes, eats two buildings, and sleeps for four months |
| Heroes go on quests, and return with something | The same. A hero who is away cannot guard the city |
| Heroes fight invaders | The same |
| A wounded hero rests in the hall | The same, for 24 days |
| Gods send monsters in anger | Left out |
| Eight heroes of Greece | Four of our own: two from the tablets of Ugarit, and two Greeks who were told of Phoenicia |

A living hero also helps the city a little, which is our own idea: archers hit
harder, fields bear more, fever spreads slower or taxes bring in more.

## Hunting and food

- *Pharaoh* has [hunting lodges, where there are wild animals on the map, and
  game meat](https://wikipedia.com/wiki/Pharaoh_(game)). An open rewrite of it
  describes [hunters who walk to the nearest herd and carry the carcass
  back](https://dalerank.github.io/Akhenaten/wiki/player/buildings/hunting-lodge.html).
  We found no word on whether the herds of the original recover. Ours do.
- That better houses ask for more kinds of food is known from *Caesar III*. This
  and the numbers are **from memory, not checked again**.
- Barley came first and wheat close behind it at [Ashkelon in Hellenistic
  times](https://www.bu.edu/archaeology/files/2021/08/Marston-Birney2021_Article_HellenisticAgriculturalEconomi.pdf),
  with pulses, grapes and figs. The wheat that Israel sold to Tyre is in Ezekiel
  27, and the salted tuna of Gadir in Greek comedy: both **from memory**.
- The luxury market is ours.
