#!/bin/sh
# Take every picture in this folder again. No display or graphics card needed,
# only ffmpeg to turn them into JPEG.
set -e
cd "$(dirname "$0")/../.."
cargo build --release -q -p harness
bin=target/release/sufet-headless
mkdir -p out/shots
rm -f out/shots/*.png
$bin run --script tests/scenarios/potters_town.jsonl --save out/town.world >/dev/null
$bin run --load out/town.world --script docs/screenshots/town.jsonl &
$bin run --scenario byblos --script docs/screenshots/menus.jsonl &
# Cities built by the computer player.
$bin steward --scenario carthage --save out/carthage.world >/dev/null
printf '%s\n' '{"ui":"press","key":"speed1"}' \
    '{"shot":"out/shots/carthage.png","size":[1920,1080],"zoom":1,"at":[46,50]}' \
    '{"shot":"out/shots/carthage_far.png","zoom":0,"at":[42,42]}' >out/big.jsonl
$bin run --load out/carthage.world --script out/big.jsonl &
$bin steward --scenario sidon --save out/sidon.world >/dev/null
printf '%s\n' '{"ui":"press","key":"speed1"}' \
    '{"shot":"out/shots/sidon.png","size":[1920,1080],"zoom":1,"at":[40,40]}' >out/sidon.jsonl
$bin run --load out/sidon.world --script out/sidon.jsonl &
for id in tyre gadir; do
    $bin steward --scenario $id --save out/$id.world >/dev/null
    printf '%s\n' '{"ui":"press","key":"speed1"}' "{\"shot\":\"out/shots/$id.png\",\"size\":[1920,1080],\"zoom\":0}" \
        | $bin run --load out/$id.world --script /dev/stdin &
done
# Played with a controller on a Steam Deck, and the map editor.
$bin run --load out/town.world --script docs/screenshots/deck.jsonl &
# From the other campaigns.
for shot in "motya 8 0 41,44" "tyre_alexander 9 0 50,48" "lixus 14 0 56,58" "memphis 7 0 36,54" "delos 10 0 28,34"; do
    set -- $shot
    $bin steward --scenario $1 --years $2 --save out/$1.world >/dev/null
    printf '%s\n' '{"ui":"press","key":"speed1"}' "{\"shot\":\"out/shots/$1.png\",\"size\":[1920,1080],\"zoom\":$3,\"at\":[$4]}" \
        | $bin run --load out/$1.world --script /dev/stdin >/dev/null &
done
# Iolaos meets Litan, and his page.
at=$(cargo run --release -q -p harness --example legends joppa out/legends.world)
printf '%s\n' "{\"shot\":\"out/shots/litan.png\",\"size\":[1600,900],\"zoom\":1,\"at\":[$at]}" \
    '{"ui":"press","key":"routes"}' '{"ui":"press","key":"world:heroes"}' \
    '{"shot":"out/shots/heroes.png","size":[1280,800]}' >out/legends.jsonl
$bin run --load out/legends.world --script out/legends.jsonl >/dev/null &
# Hunters and a herd at Ugarit.
$bin steward --scenario ugarit --save out/ugarit.world >/dev/null
at=$(cargo run --release -q -p harness --example hunt out/ugarit.world out/hunt.world aim)
printf '%s\n' "{\"shot\":\"out/shots/hunt.png\",\"size\":[1600,900],\"zoom\":2,\"at\":[$at]}" \
    | $bin run --load out/hunt.world --script /dev/stdin >/dev/null &
# Honest Weights: a river, a free port, and word from the markets.
$bin steward --scenario memphis --years 3 --save out/markets.world >/dev/null
printf '%s\n' '{"ui":"press","key":"trade"}' '{"shot":"out/shots/markets.png","size":[1280,800]}' \
    | $bin run --load out/markets.world --script /dev/stdin >/dev/null &
# A quarter put together by hand to show every kind of building at once. It was
# arranged, not played.
cargo run --release -q -p harness --example showcase out/quarter.world
$bin run --load out/quarter.world --script docs/screenshots/realm.jsonl &
printf '%s\n' '{"shot":"out/shots/luxury.png","size":[1600,900],"zoom":2,"at":[39,72]}' \
    | $bin run --load out/quarter.world --script /dev/stdin >/dev/null &
# Flax in flower, and the workshops that make clothes.
cargo run --release -q -p harness --example looms out/town.world out/looms.world >/dev/null
printf '%s\n' '{"ui":"press","key":"speed1"}' '{"shot":"out/shots/clothing.png","size":[1600,900],"zoom":2,"at":[48,41]}' \
    | $bin run --load out/looms.world --script /dev/stdin >/dev/null &
# Bad weather, and bad company.
for k in storm corsairs; do
    cargo run --release -q -p harness --example trouble $k out/$k.world
done
printf '%s\n' '{"ui":"press","key":"speed1"}' \
    '{"shot":"out/shots/storm.png","size":[1600,900],"zoom":1,"at":[46,78],"weather":true}' >out/storm.jsonl
$bin run --load out/storm.world --script out/storm.jsonl &
printf '%s\n' '{"ui":"press","key":"speed1"}' \
    '{"shot":"out/shots/corsairs.png","size":[1600,900],"zoom":1,"at":[40,86]}' >out/corsairs.jsonl
$bin run --load out/corsairs.world --script out/corsairs.jsonl &
# So was the festival.
cargo run --release -q -p harness --example festival out/festival.world
$bin run --load out/festival.world --script docs/screenshots/festival.jsonl
wait
for f in out/shots/*.png; do
    ffmpeg -v error -y -i "$f" -q:v 3 -pix_fmt yuvj444p "docs/screenshots/$(basename "$f" .png).jpg"
done
