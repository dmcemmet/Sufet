//! The window with the settings: four groups in two columns, so that all of them
//! are seen at once, on a small screen too.
use super::*;
use sim::{Command, Good, Trade};

/// One line of a list: its name, what it does, how to choose it, and whether it is chosen.
pub(crate) struct Choice {
    name: &'static str,
    tip: &'static str,
    act: Act,
    on: bool,
    able: bool,
}

impl Game {
    pub(crate) fn with(&self, f: impl FnOnce(&mut Settings)) -> Act {
        let mut n = self.profile.settings.clone();
        f(&mut n);
        Act::Set(n)
    }

    /// What the list with this key offers.
    pub(crate) fn choices_of(&self, key: &str) -> Vec<Choice> {
        let s = &self.profile.settings;
        let one = |name, tip, on, act| Choice { name, tip, act, on, able: true };
        match key {
            "opt:scale" => (0..)
                .zip(["Auto", "Small", "Large"])
                .map(|(i, name)| {
                    let tip = "Large needs a screen of at least 2048 × 1400.";
                    one(name, tip, s.scale == i, self.with(|n| n.scale = i))
                })
                .collect(),
            "opt:lang" => Lang::ALL
                .into_iter()
                .map(|l| one(l.name(), "", s.language == l, self.with(|n| n.language = l)))
                .collect(),
            "opt:level" => sim::Level::ALL
                .iter()
                .map(|l| one(l.label(), l.text(), self.level() == *l, self.with(|n| n.level = *l)))
                .collect(),
            "opt:swipe" => [
                (
                    Swipe::Auto,
                    "Auto",
                    "Two fingers move the view, and a wheel zooms. Some touchpads look like a wheel to the game: then choose Move.",
                ),
                (Swipe::Move, "Move", "Scrolling always moves the view. Hold Ctrl to zoom."),
                (Swipe::Zoom, "Zoom", "Scrolling always zooms"),
            ]
            .into_iter()
            .map(|(k, name, tip)| one(name, tip, s.swipe == k, self.with(|n| n.swipe = k)))
            .collect(),
            // Only a Steam Deck has touchpads that tick.
            "opt:shake" => [
                (false, false, "Never", ""),
                (true, false, "At important news", ALERTS),
                (false, true, "In the touchpads", TICKS),
                (true, true, "Both", "At important news, and in the touchpads"),
            ]
            .into_iter()
            .map(|(a, t, name, tip)| {
                one(name, tip, (s.alerts, s.ticks) == (a, t), self.with(|n| (n.alerts, n.ticks) = (a, t)))
            })
            .collect(),
            _ => self.trades(key),
        }
    }

    /// A line of the window with a box that opens a list.
    fn listed<'a>(&self, label: &str, key: &str) -> Node<'a> {
        let now = self.choices_of(key).into_iter().find(|c| c.on);
        let (name, tip) = now.map_or(("", ""), |c| (c.name, c.tip));
        row(vec![line(Style::Bold, INK, label).grow(1), self.combo(name, key, tip)])
    }
    /// The box that opens the list with this key.
    pub(crate) fn combo<'a>(&self, name: &str, key: &str, tip: &str) -> Node<'a> {
        combo(name, self.open_list() == Some(key), Act::List(key.into()), key, tip)
    }
    /// What can be done with a ware on the Trade page.
    fn trades(&self, key: &str) -> Vec<Choice> {
        let of = |g: &&Good| trade_key(**g) == key;
        let (Some(w), Some(good)) = (&self.world, Good::ALL.iter().find(of)) else { return vec![] };
        let now = w.city.trade[good.i()];
        let sells = |sell| !w.offers(&self.defs, *good, sell, None).is_empty();
        [
            (Trade::None, "No trade", "Do not trade", true),
            (Trade::Export, "Sell", "Sell the amount you set, each year", sells(true)),
            (Trade::Import, "Buy", "Buy the amount you set, each year", sells(false)),
        ]
        .into_iter()
        .map(|(mode, name, tip, able)| {
            // Sell all that is wanted, but begin with a little when buying.
            let yearly = (mode == Trade::Import).then_some(5 * sim::LOAD);
            let act = Act::Do(Command::Deal { good: *good, mode, yearly });
            Choice { name, tip, act, on: now == mode, able }
        })
        .collect()
    }

    /// The key of the list that is open in the window before the player.
    pub(crate) fn open_list(&self) -> Option<&str> {
        self.list.as_ref().filter(|l| l.0 == self.dialog).map(|l| l.1.as_str())
    }

    /// The open list, over everything else.
    pub(crate) fn draw_list(&self, pen: &mut Pen) {
        let Some(key) = self.open_list() else { return };
        let Some(from) = pen.hits.iter().rev().find(|h| h.key == key && h.r.h > 0).map(|h| h.r) else { return };
        pen.layer("list");
        // What lies under it keeps still.
        pen.rolls.seen.clear();
        let one = |(i, c): (usize, Choice)| {
            let (name, tip) = (c.name.into(), c.tip.into());
            Item { name, act: c.act, key: format!("{key}{i}"), tip, on: c.on, able: c.able }
        };
        let items = self.choices_of(key).into_iter().enumerate().map(one).collect();
        pick_list(pen, from, self.units().1 - self.skirt() - 4, Act::List(key.into()), items);
    }
    /// Open a list, with the controller on what is chosen, or close it.
    pub(crate) fn toggle_list(&mut self, key: String) {
        if self.open_list() == Some(&key) {
            self.list = None;
            return;
        }
        let at = self.choices_of(&key).iter().position(|c| c.on);
        self.pad.want = at.filter(|_| self.pad.snapped).map(|i| format!("{key}{i}"));
        self.list = Some((self.dialog, key));
    }

    pub(super) fn options<'a>(&self) -> Node<'a> {
        let s = &self.profile.settings;
        let volume = |label: &str, v: i32, key: &str, set: fn(&mut Settings, i32)| {
            row(vec![line(Style::Bold, INK, label).grow(1), slide(v, 10, key, |v| self.with(|n| set(n, v)))])
        };
        // A switch, and the change that turns it over.
        let yes = |label: &str, key: &str, tip: &str, on: bool, turn: fn(&mut Settings)| {
            tick(label, on, self.with(turn), key, tip)
        };
        let left = vec![
            head("Sound"),
            volume("Music", s.music, "opt:music", |n, v| n.music = v),
            volume("Sounds", s.sound, "opt:sound", |n, v| n.sound = v),
            volume("City sounds", s.city, "opt:city", |n, v| n.city = v),
            head("Picture"),
            self.listed("Size of the interface", "opt:scale"),
            yes("Full screen", "opt:full", "", s.fullscreen, |n| n.fullscreen = !n.fullscreen),
            yes("Clouds, birds and evening light", "opt:light", "", s.light, |n| n.light = !n.light),
            yes("Colour-blind friendly views", "opt:safe", "", s.safe_colours, |n| n.safe_colours = !n.safe_colours),
            yes(
                "Save energy",
                "opt:thrift",
                "Draws the living city 30 times a second instead of 60. Moving the view stays smooth.",
                s.thrift,
                |n| n.thrift = !n.thrift,
            ),
        ];
        let mut right = vec![
            head("Game"),
            self.listed("Language", "opt:lang"),
            self.listed("Difficulty", "opt:level"),
            yes("Save every New Year", "opt:auto", "", s.autosave, |n| n.autosave = !n.autosave),
        ];
        if self.updates {
            let tip = "Asks GitHub for the newest version each time the game starts. It sends nothing but the name of the game.";
            let each = yes("Look for new versions", "opt:updates", tip, s.updates, |n| n.updates = !n.updates);
            let now = button("Look now", Act::Update(Errand::Look), "opt:look").wide(110);
            right.push(row(vec![each.grow(1), now]));
        }
        right.extend([
            head("Controls"),
            self.listed("Touchpad and wheel", "opt:swipe"),
            yes("Scroll at the screen's edge", "opt:edge", "", s.edge_scroll, |n| n.edge_scroll = !n.edge_scroll),
            if self.deck {
                self.listed("Vibration", "opt:shake")
            } else {
                yes("Vibration at important news", "opt:alerts", ALERTS, s.alerts, |n| n.alerts = !n.alerts)
            },
            row(vec![
                button("Keys…", Act::Dialog(Dialog::Keys), "opt:keys")
                    .tip("See the keys, and change them")
                    .tall(32)
                    .grow(1),
                button("Controller…", Act::Dialog(Dialog::Pad), "opt:pad")
                    .tip("What the buttons of a controller do")
                    .tall(32)
                    .grow(1),
            ]),
        ]);
        grid(2, vec![col(left).gap(6), col(right).gap(6)]).gap(36).grow(1)
    }
}
/// The key of the box that says what is done with a ware.
pub(crate) fn trade_key(g: Good) -> String {
    format!("trade:{g:?}").to_lowercase()
}
const ALERTS: &str = "The controller vibrates when there is a fire, a raid or other important news.";
const TICKS: &str = "A light tick under the thumb when the map moves, and when the pointer reaches a button.";
