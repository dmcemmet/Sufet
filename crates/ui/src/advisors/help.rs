//! How to play, and the keys.
use super::*;

pub(super) const HELP: &[(&str, &str)] = &[
    (
        "Streets carry everything",
        "Workers, carts, water and food all travel by road. Every building and every house needs a road right beside it, and the road at a workplace must lead to houses.",
    ),
    (
        "Patrols",
        "Sellers, water carriers, priestesses, watchmen and the rest walk the streets and serve houses within two tiles. At a crossing they take the way used least lately. Click a building to see its next two rounds.",
    ),
    (
        "Short loops work best",
        "Many branches make a long wait between visits. Keep a quarter small, or set a gatepost: patrols turn back there, while carts and travellers go through.",
    ),
    (
        "People come and go",
        "Settlers come while the mood is fair and homes are empty. Work, food, fair tax and pleasant streets keep it so. Industry, and above all stench, spoils it.",
    ),
    (
        "Better houses",
        "Houses grow by themselves as they get water, food, faith, wares, culture and beauty. The great families want plots of their own in a fine quarter; they pay well and do no work.",
    ),
    (
        "Culture",
        "Music, letters, games and banquets are four kinds. The better the house, the more kinds it wants. Courts and banquet halls stay empty until a school sends them somebody.",
    ),
    (
        "Trade",
        "Open routes on the World page. Ships need a dock and sail from April to October; caravans come to a storehouse all year. Your own ships, from a shipyard, get better prices. Some markets rise and fall: the Trade page says which, and why.",
    ),
    (
        "Over the water",
        "Two ferry landings that face each other across the sea join their roads. So does a bridge, but ships cannot pass it. Water boats fill a tank from a spring under the sea, where there is no rain or well.",
    ),
    (
        "Metals",
        "Copper and a little tin make bronze; iron ore and timber make iron. Smiths turn either into weapons. Silver ore becomes money. There is no tin in these hills.",
    ),
    (
        "The gods",
        "Each god with a temple grows fond of the city, and gives a blessing above 60. Feasts help; the larger ones need a festival square and months of preparation. Large cities need more temples, or a great one.",
    ),
    (
        "Nations",
        "Friends trade, and help if they like you well; gifts and kept promises please them. Rivals close their markets and may come with an army. An overlord wants tribute every year, and a vassal pays it.",
    ),
    (
        "Voyages",
        "With a ship of your own you can found colonies and look for new lands: see Voyages, on the World page. A colony trades and sends silver each year, but one that is forgotten breaks away.",
    ),
    (
        "Heroes",
        "In some cities a hero may be called: build a hall and fetch all that they ask for. A hero helps the city, fights raiders and goes on quests. A beast can be killed by one hero only, so do not send that one away.",
    ),
    (
        "War abroad",
        "Send companies from the World page to conquer a land or plunder its goods. Over the sea each needs a war galley from the ship sheds. Attack a friend, and all the others will hear of it.",
    ),
    (
        "War",
        "Raiders are seen months ahead. Pay them, bow to them, or raise companies in a barracks and send them out from the Army page. An army that reaches the counting house takes the city; twice, and it is lost.",
    ),
    (
        "Great works",
        "Monuments rise in stages. Each stage needs stone, timber or finer things from the storehouses, and many hands.",
    ),
];

const TOUCH: (&str, &str) = (
    "Touchscreen",
    "Tap to choose or to build. One finger moves the view, or lays a street when a tool is in hand. Two fingers move the view and zoom; a tap with two puts the tool away or closes a page. Rest a finger on a button to see what it does.",
);

impl Game {
    pub(super) fn page_help<'a>(&self) -> Node<'a> {
        let half = (HELP.len() + 2).div_ceil(2);
        let tabs = ["The city", "The world"].into_iter().enumerate();
        let tabs = tabs.map(|(i, n)| button(n, Act::Leaf(i), format!("leaf{i}")).on(self.leaf == i)).collect();
        let keys = self.keys_help();
        let all: Vec<(&str, &str)> = HELP.iter().copied().chain([TOUCH, ("Keys", keys.as_str())]).collect();
        let leaf = all.chunks(half).nth(self.leaf).unwrap_or(&[]);
        let part = |(h, t): &(&str, &str)| col(vec![line(Style::Bold, RED, *h), words(Style::Small, INK, *t)]).gap(0);
        let mut sides = leaf.chunks(half.div_ceil(2)).map(|c| c.iter().map(part).collect::<Vec<_>>());
        let (left, right) = (sides.next().unwrap_or_default(), sides.next().unwrap_or_default());
        let sides = grid(2, vec![col(left).gap(10), col(right).gap(10)]).gap(28).grow(1);
        col(vec![grid(2, tabs), sides]).gap(14)
    }

    pub(super) fn keys_help(&self) -> String {
        let k = |id: &str| self.cap(id);
        t!(
            "{road} road · {house} house · {avenue} avenue · {clear} clear · {undo} undo · {pause} pause · {slower} {faster} speed · {closer} {farther} or wheel zoom · arrows move the view · {last} last view · {views} all views · {save} save · {load} load · {bare} hides the interface · {picture} takes a picture · Esc back. Every page and most views have a key too: point at the button. Options, Keys lists them all, and lets you change them. Two fingers on a touchpad or the right button also move the view.",
            road = k("road"),
            house = k("house"),
            avenue = k("avenue"),
            clear = k("clear"),
            undo = k("undo"),
            pause = k("pause"),
            slower = k("slower"),
            faster = k("faster"),
            closer = k("closer"),
            farther = k("farther"),
            last = k("last_view"),
            views = k("views"),
            save = k("save"),
            load = k("load"),
            bare = k("bare"),
            picture = k("picture")
        )
    }
}
