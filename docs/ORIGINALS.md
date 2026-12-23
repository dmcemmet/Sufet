# How the originals worked

What we learned about *Caesar III*, *Pharaoh* and *Zeus* before writing the
rules, and what we did with it. The sources are the official manual and two
decades of players' experiments. **No code or data of the games, nor of any
remake, was read or used.** Players' findings are measurements, not
documentation, so treat numbers here as good approximations.

## Walkers

| In the originals | In SHOFET |
|---|---|
| A *random* walker is not random. It repeats a cycle of four walks, whose first leg is fixed by where it leaves the building [1][2] | Also predictable, but by a rule a player can use: at a junction, take the exit this building has used least lately. The next patrols are drawn on the map |
| Most roam about 26 tiles; engineers, prefects and tax collectors about 43 [3] | 36 to 44 tiles. One way out, then home by the shortest path |
| They serve houses within two tiles, on the way back too [1] | The same |
| *Destination* walkers, such as cart-pushers and buyers, take the shortest road, almost any distance [1] | The same |
| Closed loops give the surest coverage; crossings spoil it [1][2] | Loops are still best, but a crossing only shares patrols out, evenly |
| *Pharaoh*'s roadblocks stop roamers but not those walking home or to a target | Gateposts do the same |
| Recruiters must pass a house before a building gets staff | Dropped. A road link to an inhabited house is enough |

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

## Storage

- A warehouse has eight bays of four loads, one good to a bay; a granary holds
  2,400 units of food.
- Orders for each good: accept, refuse, get, empty.
- A producer sends its cart itself and **stops until the cart is back**. If no
  store will take the goods, the cart waits at the door.
- Markets send buyers to stores, and separate sellers round the houses.
- Sea traders land at a dock, whose porters go to and from the warehouses.

We kept these too. When a cart is stuck, the building says why.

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
