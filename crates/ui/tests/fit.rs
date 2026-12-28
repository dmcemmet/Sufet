//! Every page, window and paper at every size of screen and in every language:
//! no text is cut, and none lies over another.
mod common;
use common::*;
use scene::Rect;
use std::collections::BTreeSet;

/// Words stay on their paper, on their button and off each other. Languages differ
/// in length, so each one is tried.
const SHELVES: [&str; 11] =
    ["food", "water", "raw", "industry", "storage", "safety", "faith", "culture", "beauty", "army", "works"];

fn tidy(g: &Game, what: &str) -> Vec<String> {
    let a = g.audit.as_ref().unwrap();
    assert!(a.texts.len() > 5 && !a.papers.is_empty() || !what.contains("leaf"), "{what}: nothing was seen");
    // Lines may touch above and below, but not side by side.
    let apart = |a: &Rect, b: &Rect| {
        a.x + a.w + 2 <= b.x || b.x + b.w + 2 <= a.x || a.y + a.h <= b.y + 4 || b.y + b.h <= a.y + 4
    };
    let within = |t: &Rect, r: &Rect| t.x >= r.x && t.x + t.w <= r.x + r.w && t.y >= r.y && t.y + t.h <= r.y + r.h + 3;
    let mut out: Vec<String> = a.cut.iter().map(|t| format!("{what}: '{t}' was cut short")).collect();
    // A controller knows a control by its name.
    let named: Vec<_> = g.hits.iter().filter(|h| !h.key.is_empty() && h.r.w > 0).collect();
    for (i, h) in named.iter().enumerate() {
        if named[i + 1..].iter().any(|o| o.key == h.key && o.act != h.act) {
            out.push(format!("{what}: two controls are called {}", h.key));
        }
    }
    for (i, (r, t)) in a.texts.iter().enumerate() {
        if t.trim().is_empty() {
            continue;
        }
        let (sw, sh) = g.units();
        if !within(r, &scene::rect(0, 0, sw, sh)) {
            out.push(format!("{what}: '{t}' runs off the screen"));
        }
        // The one on top: a list may hang over the edge of its window.
        if let Some(p) = a.papers.iter().rfind(|p| p.has(r.x, r.y))
            && !within(r, &p.inset(8))
        {
            out.push(format!("{what}: '{t}' runs off its paper"));
        }
        // The bronze rim is four units wide.
        for f in a.faces.iter().filter(|f| !apart(r, f)) {
            if r.x < f.x + 5 || r.x + r.w > f.x + f.w - 5 || r.y < f.y || r.y + r.h > f.y + f.h + 1 {
                let key = g.hits.iter().find(|h| h.r == *f).map_or("?", |h| &h.key);
                out.push(format!("{what}: '{t}' does not fit the button {key}"));
            }
        }
        for (q, u) in a.texts[i + 1..].iter().filter(|(q, u)| !u.trim().is_empty() && !apart(r, q)) {
            // The shadow under a line that lies on the open city.
            if t != u {
                out.push(format!("{what}: '{t}' and '{u}' overlap at {},{}", q.x, q.y));
            }
        }
    }
    out
}
/// A storehouse without a dock, an army in every state, a fleet on its way and
/// neighbours in every mood.
fn besieged(d: &Defs, w: &mut World) {
    w.city.money = 1_234_567;
    let shed = &d.buildings[d.find("storehouse").unwrap()];
    let at = (0..w.map.terrain.len()).map(|i| w.map.at(i)).find(|p| w.can_place(shed, *p).is_ok()).unwrap();
    w.apply(d, &Command::Build { kind: "storehouse".into(), at }).unwrap();
    for (i, r) in w.city.relations.iter_mut().enumerate().filter(|(_, r)| r.stance != Stance::Distant) {
        r.stance = [Stance::Rival, Stance::Friend, Stance::Lord, Stance::Vassal][i % 4];
        (r.revolt, r.owed, r.provoked) = (i % 8 == 3, 1400, i % 4 == 0);
        r.regard = if i % 4 == 0 { 0 } else { 80 };
    }
    // Wait for one of the rivals to declare war.
    while w.city.threats.is_empty() {
        w.step(d);
    }
    let company = |id: u16| Company {
        id,
        troop: Troop::ALL[id as usize % 2],
        home: Id::default(),
        men: COMPANY,
        morale: 10 * id as i32,
        post: (id == 1).then_some(at),
        broken: id == 2,
        away: id == 3,
        guests: (id == 7).then_some((1, 1 << 40)),
    };
    w.city.companies = (1..=7).map(company).collect();
    let campaign = |nation, home| Campaign {
        nation,
        aim: Aim::Conquer,
        companies: vec![3],
        due: w.tick + 3000,
        home,
        galleys: 1,
        loot: 0,
    };
    w.city.campaigns = vec![campaign(0, false), campaign(1, true)];
}
/// The world beyond, at three moments: nothing begun, games called, everything
/// under way at once in a late year.
fn afar(d: &Defs, w: &mut World, moment: usize) {
    match moment {
        0 => {}
        1 => w.tick = TICKS_PER_YEAR + 100 * TICKS_PER_DAY,
        _ => {
            w.city.champion = Some(Entry { art: Art::Song, trained: true });
            w.city.voyages = vec![Voyage { venture: 6, due: w.tick + 9000, escort: true }];
            w.city.festival = Some(Festival { god: God::Eshmun, scale: Scale::Grand, due: w.tick + 900 });
            (w.city.games_won, w.city.renown) = (2, 48);
            // Carthage cannot be its own colony.
            let second = if w.scenario.id.starts_with("carthage") { "nora" } else { "qart" };
            for (n, id) in ["utica", second].iter().enumerate() {
                let i = d.partners.iter().position(|p| p.id == *id).unwrap();
                w.inherit(d, id, 70);
                w.city.relations[i].stance = Stance::Vassal;
                w.city.relations[i].revolt = n == 1;
            }
        }
    }
}
/// Every beast has come, and every quest is asked for.
fn legends(d: &Defs, w: &mut World) {
    let date = w.date();
    for o in &mut w.legends.omens {
        (o.year, o.month) = (date.year, date.month);
    }
    for q in &mut w.legends.quests {
        (q.year, q.month) = (date.year, date.month);
    }
    (0..TICKS_PER_MONTH).for_each(|_| w.step(d));
    for q in &mut w.legends.quests {
        q.year = 0;
    }
}
/// A city where everything that can be built is short of workers.
#[test]
fn a_long_list_of_troubles_stands_in_two_columns_and_scrolls() {
    let mut g = game();
    g.input(Input::Resize(1024, 720));
    let mut w = data::start("sandbox", 1).unwrap();
    let defs = g.defs.clone();
    w.city.money = 1_000_000;
    for d in &defs.buildings {
        let spot = (0..w.map.terrain.len()).map(|i| w.map.at(i)).find(|p| w.can_place(d, *p).is_ok());
        if let Some(at) = spot {
            let _ = w.apply(&defs, &Command::Build { kind: d.id.clone(), at });
        }
    }
    g.enter(w);
    g.audit = Some(Default::default());
    g.draw();
    press(&mut g, "overview");
    let faults = tidy(&g, "troubles");
    assert!(faults.is_empty(), "{faults:#?}");
    let rows = |g: &Game| g.hits.iter().filter(|h| h.key.starts_with("trouble:")).map(|h| h.r).collect::<Vec<_>>();
    let seen = rows(&g);
    assert!(seen.iter().any(|a| seen.iter().any(|b| a.y == b.y && a.x < b.x)), "two columns");
    let roll = g.rolls.seen.iter().find(|r| r.key == "Overview").expect("it scrolls").most;
    assert!(roll > 0);
    // The wheel brings the last ones into sight, and nothing leaves the paper.
    g.input(Input::Move(seen[0].x + 5, seen[0].y + 5));
    (0..60).for_each(|_| g.input(Input::Scroll { x: 0.0, y: -3.0, exact: false }));
    g.draw();
    assert_ne!(rows(&g), seen);
    let faults = tidy(&g, "troubles, below");
    assert!(faults.is_empty(), "{faults:#?}");
}
#[test]
fn words_fit_in_every_language() {
    let bad: Vec<String> = std::thread::scope(|t| {
        // The second is a Steam Deck, held in the hands.
        let sizes = [(1024, 720), DECK, TV, (1366, 768), (1920, 1080), (3840, 2160)];
        let runs: Vec<_> = words::Lang::ALL
            .into_iter()
            .flat_map(|lang| sizes.map(|size| t.spawn(move || misfits(lang, size))))
            .collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}
/// A number for everything that a frame shows and every control on it. With
/// `SUFET_DRAWN` set to a folder, `words_fit_in_every_language` writes one for each
/// frame it looks at: after a change that should not be seen, compare the files.
fn print(list: &scene::DrawList, g: &Game) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut bytes = vec![];
    list.quads.iter().for_each(|q| q.write(&mut bytes));
    let mut h = std::hash::DefaultHasher::new();
    (bytes, format!("{:?}", g.hits)).hash(&mut h);
    h.finish()
}
const DECK: (i32, i32) = (1280, 800);
/// A television, across the room from a controller.
const TV: (i32, i32) = (1280, 720);
fn misfits(lang: words::Lang, size: (i32, i32)) -> BTreeSet<String> {
    let mut bad = BTreeSet::new();
    {
        let mut g = game();
        g.input(Input::Resize(size.0, size.1));
        g.audit = Some(Default::default());
        words::speak(lang);
        words::watch();
        let mut drawn = String::new();
        let mut look = |g: &mut Game, what: &str| {
            let list = g.draw();
            let what = format!("{} {}x{} {what}", lang.name(), size.0, size.1);
            if let Ok(dir) = std::env::var("SUFET_DRAWN") {
                drawn.push_str(&format!("{:016x} {what}\n", print(&list, g)));
                std::fs::write(format!("{dir}/{}{}.txt", lang.name(), size.0 + size.1), &drawn).unwrap();
            }
            // Only the first thing may cover the screen: later it would hide what is there.
            if list.quads.iter().skip(1).any(|q| q.is_ground(list.size)) {
                bad.insert(format!("{what}: a plain ground hides the rest"));
            }
            bad.extend(tidy(g, &what));
            // Tips are only drawn under the pointer, but must be translated too.
            // A key at the end is no word.
            let key = |t: &str| {
                keys::KEYS.iter().find_map(|k| t.strip_suffix(&format!(" ({})", keys::cap(k.key))).map(str::len))
            };
            g.hits.iter().for_each(|h| drop(words::tr(&h.tip[..key(&h.tip).unwrap_or(h.tip.len())])));
            if size == DECK {
                let all = g.rolls.seen.iter();
                bad.extend(all.map(|r| format!("{what}: '{}' has to scroll by {}", r.key, r.most)));
            }
        };
        (g.pad.held, g.deck, g.updates) = (size == DECK || size == TV, size == DECK, true);
        look(&mut g, "menu");
        let troubles = [Trouble::Silence, Trouble::Locked, Trouble::Moved, Trouble::Broken].map(Update::Failed);
        let (new, more) = ("10.20.30".to_string(), [Update::Looking, Update::Newest, Update::Loading(40)]);
        let known = [Update::Ready(new.clone()), Update::Fetched(new)];
        g.act(Act::Update(Errand::Look));
        for u in troubles.into_iter().chain(more).chain(known) {
            g.update = u.clone();
            look(&mut g, &format!("{u:?}"));
        }
        key(&mut g, "escape");
        g.crashed("/home/somebody/.local/share/sufet/last crash.txt".into());
        look(&mut g, "crashed");
        key(&mut g, "escape");
        for k in ["menu:options", "menu:credits", "menu:load"] {
            press(&mut g, k);
            look(&mut g, k);
            key(&mut g, "escape");
        }
        press(&mut g, "menu:codex");
        for part in ["building", "rule", "people", "mission", "city", "god"] {
            press(&mut g, &format!("codex:{part}"));
            look(&mut g, &format!("codex {part}"));
        }
        for c in Category::ALL {
            g.act(Act::Codex(data::codex::Part::Building));
            g.act(Act::Volume(*c));
            look(&mut g, &format!("codex {c:?}"));
        }
        for l in g.pack.codex.0.clone() {
            g.act(Act::Read(l.id.clone()));
            look(&mut g, &format!("codex {}", l.id));
        }
        key(&mut g, "escape");
        key(&mut g, "escape");
        press(&mut g, "menu:maps");
        look(&mut g, "maps");
        press(&mut g, "blank2");
        look(&mut g, "editor");
        press(&mut g, "bench:save");
        g.act(Act::Write);
        look(&mut g, "a name for a map");
        g.input(Input::Text("Ważna mapa".into()));
        press(&mut g, "save:new");
        for l in [pos(95, 48), pos(0, 48)] {
            g.bench.as_mut().unwrap().land.stroke(l, Ground::Rock, 1);
            g.bench.as_mut().unwrap().land.lift(false);
            g.update(0.2);
            g.update(0.2);
            look(&mut g, "a faulty map");
        }
        key(&mut g, "escape");
        look(&mut g, "editor's menu");
        press(&mut g, "pause:leave");
        press(&mut g, "pause:leave");
        look(&mut g, "maps, with one");
        press(&mut g, "play0");
        look(&mut g, "free play on a map of one's own");
        key(&mut g, "escape");
        key(&mut g, "escape");
        press(&mut g, "menu:free");
        for i in 0..data::mapgen::Land::ALL.len() {
            press(&mut g, &format!("land{i}"));
            look(&mut g, "free play");
        }
        key(&mut g, "escape");
        let all = g.pack.voyages.campaigns.clone();
        g.profile.done = all.iter().flat_map(|c| &c.sites).map(|s| s.id.clone()).collect();
        press(&mut g, "menu:campaign");
        look(&mut g, "campaigns, won");
        for c in &all {
            press(&mut g, &format!("voyage:{}", c.id));
            look(&mut g, &c.id);
            for s in &c.sites {
                press(&mut g, &format!("site:{}", s.id));
                look(&mut g, &s.id);
                key(&mut g, "escape");
            }
            key(&mut g, "escape");
        }
        key(&mut g, "escape");
        for id in [
            "town",
            "byblos",
            "sarepta",
            "tyre",
            "arwad",
            "kition",
            "carthage",
            "gadir",
            "tyre_siege",
            "sidon",
            "carthage_war",
            "sandbox",
            "lixus",
            "carthage_sufet",
            "tyre_alexander",
        ] {
            let mut w = if id == "town" { data::demo_town(&g.defs) } else { data::start(id, 1).unwrap() };
            // The latest demands and threats of the mission, all at once.
            let n = w.scenario.demands.len().min(3);
            w.city.asked = (0..n).map(|i| Asked { demand: i as u16, due: 9 * TICKS_PER_DAY, ready: true }).collect();
            let n = w.scenario.raids.len().min(2);
            w.city.threats = (0..n).map(|i| Threat { raid: i as u16, due: 40 * TICKS_PER_DAY }).collect();
            if id == "sandbox" {
                besieged(&g.defs, &mut w);
            }
            g.enter(w);
            look(&mut g, id);
            for k in
                ["overview", "labour", "people", "treasury", "trade", "gods", "army", "stores", "messages", "views"]
            {
                press(&mut g, k);
                look(&mut g, &format!("{id} {k}"));
            }
            for k in ["rite:great", "rite:grand"] {
                press(&mut g, "gods");
                press(&mut g, k);
                look(&mut g, k);
                key(&mut g, "escape");
            }
            for k in SHELVES {
                press(&mut g, &format!("shelf:{k}"));
                look(&mut g, &format!("{id} shelf {k}"));
            }
            g.shelf = None;
            press(&mut g, "shelf:beauty");
            press(&mut g, "tool:avenue");
            look(&mut g, "avenue");
            key(&mut g, "escape");
            for n in [0, 1, 2] {
                afar(&g.defs, g.world.as_mut().unwrap(), n);
                press(&mut g, "routes");
                press(&mut g, "world:voyages");
                look(&mut g, &format!("{id} voyages {n}"));
                key(&mut g, "escape");
            }
            press(&mut g, "people");
            press(&mut g, "people:years");
            look(&mut g, &format!("{id} years"));
            key(&mut g, "escape");
            for d in [Dialog::Won, Dialog::Lost, Dialog::Options, Dialog::Keys, Dialog::Pause] {
                g.dialog = Some(d);
                look(&mut g, &format!("{id} {d:?}"));
            }
            // The settings with all their lines, and each list open.
            g.dialog = Some(Dialog::Options);
            (g.updates, g.deck) = (true, true);
            look(&mut g, &format!("{id} all options"));
            for k in ["opt:scale", "opt:lang", "opt:level", "opt:swipe", "opt:shake"] {
                press(&mut g, k);
                look(&mut g, &format!("{id} list {k}"));
                key(&mut g, "escape");
            }
            (g.updates, g.deck) = (false, false);
            g.dialog = Some(Dialog::Pad);
            for (i, deck) in (0..8).map(|i| (i % 4, i > 3)) {
                g.deck = deck;
                g.act(Act::PadSheet(i));
                look(&mut g, &format!("{id} controller {i}, {deck}"));
            }
            g.deck = false;
            // How every mission ends.
            for site in all.iter().flat_map(|c| &c.sites).filter(|_| id == "lixus") {
                g.dialog = Some(Dialog::Won);
                let was = std::mem::replace(&mut g.world.as_mut().unwrap().scenario.id, site.id.clone());
                look(&mut g, &format!("the end of {}", site.id));
                g.world.as_mut().unwrap().scenario.id = was;
            }
            g.dialog = None;
            press(&mut g, "routes");
            for i in 0..g.defs.partners.len() {
                if !world(&g).knows(&g.defs, i) {
                    continue;
                }
                let k = format!("partner:{}", g.defs.partners[i].id);
                press(&mut g, &k);
                let peace = world(&g).fortunes.peace;
                for a in ["affair:war", "affair:give", "affair:ask", "affair:trade"].into_iter().skip(peace as usize) {
                    press(&mut g, a);
                    look(&mut g, &format!("{id} {k} {a}"));
                }
            }
            key(&mut g, "i");
            for k in ["leaf0", "leaf1"] {
                press(&mut g, k);
                look(&mut g, k);
            }
            key(&mut g, "escape");
            for id in world(&g).buildings.ids() {
                g.selected = Some(id);
                look(&mut g, "building");
            }
            g.selected = None;
            for id in world(&g).walkers.ids() {
                g.walker = Some(id);
                look(&mut g, "walker");
            }
            g.walker = None;
        }
        // Heroes at home, wounded and away, beasts asleep and awake, and every quest.
        for id in ["ugarit", "kinneret", "joppa", "olbia", "bouthoe"] {
            let w = data::start(id, 1).unwrap();
            let heroes = w.legends.known.clone();
            g.enter(w);
            key(&mut g, "b");
            look(&mut g, &format!("{id} heroes"));
            legends(&g.defs, g.world.as_mut().unwrap());
            for at in [Whereabouts::Coming(TICKS_PER_YEAR), Whereabouts::Hurt(9000), Whereabouts::Away(0, 60_000)] {
                let halls = Id { idx: 0, generation: 0 };
                g.world.as_mut().unwrap().legends.champions =
                    heroes.iter().map(|h| Champion { hero: *h, hall: halls, at }).collect();
                look(&mut g, &format!("{id} heroes {at:?}"));
            }
            key(&mut g, "escape");
            for x in world(&g).walkers.ids() {
                g.walker = Some(x);
                look(&mut g, "a beast");
            }
            g.walker = None;
            press(&mut g, "messages");
            look(&mut g, &format!("{id} messages"));
            key(&mut g, "escape");
        }
        // Every part of every mission: the window, the card, the overview; and a loan.
        for site in all.iter().flat_map(|c| &c.sites) {
            g.enter(data::start(&site.id, 1).unwrap());
            for at in 0..world(&g).story.stages.len() {
                g.world.as_mut().unwrap().story.at = at as u8;
                let name = format!("{} part {}", site.id, at + 1);
                g.dialog = None;
                look(&mut g, &name);
                g.dialog = Some(Dialog::Stage);
                look(&mut g, &format!("{name}, story"));
                g.dialog = None;
                press(&mut g, "overview");
                look(&mut g, &format!("{name}, overview"));
                key(&mut g, "escape");
            }
            for i in 0..world(&g).scenario.demands.len() as u16 {
                for months in [1, 9] {
                    let w = g.world.as_mut().unwrap();
                    w.city.asked =
                        vec![sim::Asked { demand: i, due: w.tick + months * sim::TICKS_PER_MONTH, ready: true }];
                    g.dialog = Some(Dialog::Asked(i));
                    look(&mut g, &format!("{} request {i}, {months} months", site.id));
                }
                g.dialog = None;
            }
            g.world.as_mut().unwrap().city.asked.clear();
            g.world.as_mut().unwrap().loan.offer = 6000;
            for owed in [0, 6600] {
                g.dialog = Some(Dialog::Loan);
                look(&mut g, &format!("{} loan", site.id));
                g.dialog = None;
                press(&mut g, "treasury");
                look(&mut g, &format!("{} treasury with a loan of {owed}", site.id));
                key(&mut g, "escape");
                let l = &mut g.world.as_mut().unwrap().loan;
                (l.offer, l.owed, l.part) = (0, 6600, 1320);
            }
        }
        // Word from the markets, two at a time, with every route open.
        for id in ["shiqmona", "kommos", "myriandos", "memphis", "delos"] {
            let mut w = data::start(id, 1).unwrap();
            w.city.routes.iter_mut().for_each(|r| r.open = true);
            let all = w.fortunes.markets.clone();
            g.enter(w);
            press(&mut g, "trade");
            for two in all.windows(2) {
                let now = two.iter().map(|m| Market { year: 0, month: 0, months: 14, ..m.clone() }).collect();
                g.world.as_mut().unwrap().fortunes.markets = now;
                for part in ["trade:raw", "trade:ware", "trade:food"] {
                    if g.hits.iter().any(|h| h.key == part) {
                        press(&mut g, part);
                    }
                    look(&mut g, &format!("{id} {part}, {:?} and {:?}", two[0].good, two[1].good));
                }
            }
            // The first list opens downwards and the last one has to open upwards.
            let boxes = |h: &&ui::Hit| matches!(h.act, Act::List(_));
            let ends = [g.hits.iter().find(boxes), g.hits.iter().rfind(boxes)].map(|h| h.unwrap().key.clone());
            for k in ends {
                press(&mut g, &k);
                look(&mut g, &format!("{id} list {k}"));
                key(&mut g, "escape");
            }
            press(&mut g, "trade:routes");
            for i in (0..g.defs.partners.len()).filter(|i| world(&g).knows(&g.defs, *i)).collect::<Vec<_>>() {
                let k = format!("partner:{}", g.defs.partners[i].id);
                press(&mut g, &k);
                look(&mut g, &format!("{id} {k}"));
            }
            key(&mut g, "escape");
        }
        let missing = if lang == words::Lang::English { vec![] } else { words::missing() };
        // Each language is offered under its own name; keys and files have but one.
        let own = |m: &String| {
            words::Lang::ALL.iter().any(|l| l.name() == m)
                || keys::KEYS.iter().any(|k| keys::cap(k.key) == *m)
                || m.chars().count() <= 2
                // 9.5k/12k is the same everywhere.
                || m.chars().all(|c| c.is_ascii_digit() || "-,./kM".contains(c))
                || ["crash.txt", "/sufet/", "Ważna mapa"].iter().any(|f| m.contains(f))
        };
        bad.extend(missing.into_iter().filter(|m| !own(m)).map(|m| format!("{} lacks '{m}'", lang.name())));
    }
    bad
}
/// The brushes of the map editor stand in even rows: a name on two lines would
/// push its picture out of the frame.
#[test]
fn brushes_stand_in_even_rows() {
    for lang in words::Lang::ALL {
        words::speak(lang);
        let mut g = game();
        g.input(Input::Resize(1366, 768));
        for key in ["menu:maps", "blank0"] {
            g.draw();
            press(&mut g, key);
        }
        g.draw();
        let tall: Vec<_> = g.hits.iter().filter(|h| h.key.starts_with("ground:")).map(|h| h.r.h).collect();
        assert!(tall.len() > 4 && tall.iter().all(|h| *h == tall[0]), "{}: {tall:?}", lang.name());
    }
}
