# Campaign

You are a governor of the Phoenician cities, from the ruin of the Bronze Age to
the founding of Carthage. The chart of the Great Sea is the hub: win a mission
and the next places open. After Sarepta you choose Arwad or Kition; either one
leads west.

![The chart](screenshots/campaign.jpg)

| Mission | Year BCE | Teaches | Goals |
|---|---:|---|---|
| Gebal (Byblos) | 1070 | Streets, houses, wells, food, safety | 200 people, 8 mudbrick cabins |
| Sarepta | 980 | Workshops, stores, trade, tax, sweet water | 500 people, 8 plastered houses, 2,000 shekels |
| Arwad | 876 | Living on rain; tribute | 450 people, 6 courtyard houses, favour 60 |
| Kition | 840 | Farms and presses; paid orders | 600 people, 25 loads of oil sold, a temple, favour 60 |
| Qart-hadasht (Carthage) | 814 | Everything, on a large map | 1,000 people, 6 two-storey houses, 5,000 shekels, mood 25 |

The computer player wins all five in the tests, so none can become impossible
unnoticed. It says nothing about how hard they are for a person.

## History and invention

| Mission | What is attested | What we made up |
|---|---|---|
| Gebal | The Egyptian *Report of Wenamun*, set about 1070, has its envoy kept waiting 29 days at the harbour and made to pay for cedar. Whether it is a real report or a story is debated | The empty houses, and you |
| Sarepta | Excavated at modern Sarafand, with a large quarter of pottery kilns. Tyre was rising in the tenth century | A governor sent from Tyre |
| Arwad | Ashurnasirpal II lists tribute from "Arwad, which is in the midst of the sea". Strabo describes its cisterns and its water from a sea spring | The size of each demand, and the dry years |
| Kition | A Phoenician town on Cyprus, with a large temple built over a Late Bronze Age one. It is usually dated to the ninth century | The king's orders for oil |
| Qart-hadasht | Ancient authors tell of Elissa (Dido), her brother Pygmalion, the oxhide, and a yearly rent to the Libyans. The traditional date is 814 | The goods asked as rent |

Dates are traditional or approximate. The founding stories of Carthage come from
Greek and Roman writers, centuries later. A historian has not reviewed the text.

## Adding a mission

1. Add an entry to `data/scenarios.ron`: briefing, silver, goals, lessons,
   demands, dry years, and a list of buildings if it should be limited.
2. Draw a map in `data/maps/<id>.txt`, or add its shape to `campaign` in
   `crates/data/src/mapgen.rs` and run `cargo run --release -p xtask -- maps`.
3. Place it on the chart in `crates/ui/src/campaign.rs`.
4. Add it to `crates/harness/tests/cities.rs`, and see that the steward wins.

A goal can use any metric listed by the [harness](HARNESS.md#metrics).
