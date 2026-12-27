//! What the city and another nation can do for, or to, each other.
use super::*;

impl Game {
    /// Trade, gifts, requests and war: one list at a time.
    pub(super) fn dealings<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let peace = w.fortunes.peace;
        let affair = if peace && self.affair == Affair::War { Affair::Trade } else { self.affair };
        let (sign, ask) = if w.demands(i) { ("demand", "Demand") } else { ("ask", "Ask") };
        let tabs = [
            (Affair::Trade, "trade", "Trade", "affair:trade"),
            (Affair::Give, "give", "Give", "affair:give"),
            (Affair::Ask, sign, ask, "affair:ask"),
            (Affair::War, "war", "War", "affair:war"),
        ];
        let tabs = tabs.into_iter().filter(|t| !peace || t.0 != Affair::War);
        let mut heading = "";
        let tabs = tabs.map(|(a, sign, name, key)| {
            if affair == a {
                heading = name;
            }
            mark(sign, "", Act::Affair(a), key).tip(name).on(affair == a).tall(36).grow(1)
        });
        let far = w.relation(i).stance == Stance::Distant && affair != Affair::Trade;
        let body = match affair {
            _ if far => {
                words(Style::Small, FADED, "They know us only by our merchants. No gift or army would reach them.")
            }
            Affair::Trade => self.nation_trade(w, i),
            Affair::Give => self.nation_gifts(w, i),
            Affair::Ask => self.nation_requests(w, i),
            Affair::War => self.nation_war(w, i),
        };
        let tabs = row(tabs.collect()).gap(4);
        col(vec![tabs, line(Style::Head, INK, heading), body]).gap(8)
    }

    /// One thing that can be done: a picture, what it is, and what comes of it.
    pub(super) fn choice<'a>(
        &self,
        icon: &str,
        name: String,
        note: (String, Rgba),
        deed: Option<Act>,
        key: &str,
        tip: String,
    ) -> Node<'a> {
        let (ink, note_ink, tint) = match deed {
            Some(_) => (INK, note.1, WHITE),
            None => (FADED, FADED, [255, 255, 255, 110]),
        };
        let parts = vec![
            picture(icon, 28, 28).tint(tint),
            line(Style::Bold, ink, name).grow(1),
            line(Style::Bold, note_ink, note.0).right(),
        ];
        let entry = row(parts).pad(8, 2).tall(32).face("slot");
        match deed {
            Some(act) => entry.press(act, key, tip),
            None => entry.tip(tip),
        }
    }

    /// The picture of a good is that of the place it is made in, or landed at.
    pub(super) fn emblem(&self, g: Good) -> String {
        let makes = |d: &&BuildingDef| matches!(&d.kind, Kind::Producer { output, .. } if output.0 == g);
        format!("small/{}", self.defs.buildings.iter().find(makes).map_or("dock", |d| d.id.as_str()))
    }

    pub(super) fn nation_trade<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (p, route) = (&self.defs.partners[i], &w.city.routes[i]);
        let title = |t: &str| line(Style::Small, FADED, t).right();
        let mut rows = vec![row(vec![space(0, 0), title("Pays"), title("Asks"), title("This year")])];
        let of = |list: &[Offer], g: Good| list.iter().find(|o| o.good == g).cloned();
        for g in Good::ALL {
            let (buys, sells) = (of(&p.buys, *g), of(&p.sells, *g));
            let Some(any) = buys.as_ref().or(sells.as_ref()) else { continue };
            let price = |o: &Option<Offer>, selling| match o {
                Some(o) => number(w.price(&self.defs, i, o, selling, false) as i64),
                None => "–".into(),
            };
            let done = g.count(route.traded[g.i()]);
            let done = format!("{done}/{}", g.count(w.quota(&self.defs, i, any) * LOAD));
            let cell = |c, t| line(Style::Small, c, t).right();
            rows.push(row(vec![
                line(Style::Small, INK, g.label()),
                cell(GREEN, price(&buys, true)),
                cell(INK, price(&sells, false)),
                cell(FADED, done).room("888/888"),
            ]));
        }
        let goods = table(rows).striped().gap(8);
        let side = if !route.open {
            let act = Act::Do(Command::Route { partner: p.id.clone() });
            vec![
                button(t!("Open for {cost}", cost = p.cost), act, "route:open")
                    .tip("Paid once, in gifts and promises")
                    .able(w.trades(i) && w.city.money >= p.cost),
                words(
                    Style::Small,
                    FADED,
                    if w.by_sea(p) { "By ship, April to October" } else { "By caravan, all year" },
                ),
            ]
        } else if !w.trades(i) {
            vec![words(Style::Small, RED, "The route is closed until they think better of us.")]
        } else if w.by_sea(p) {
            let set = |add: bool| Act::Do(Command::Ship { partner: p.id.clone(), add });
            vec![
                stepper(t!("our ships: {n}", n = route.ships), set(false), set(true), "ships"),
                words(
                    Style::Small,
                    FADED,
                    t!("{n} waiting in port. They sell a third dearer and buy a fifth cheaper.", n = w.city.ships),
                ),
            ]
        } else if w.cut_off(&self.defs) {
            let text = "Caravans cannot reach us. Build a storehouse and join it by road to the main road.";
            vec![words(Style::Small, RED, text)]
        } else {
            vec![words(Style::Small, FADED, "Caravans call at a storehouse joined by road to the main road.")]
        };
        col(vec![goods, col(side)]).gap(10)
    }

    pub(super) fn nation_gifts<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (p, k) = (&self.defs.partners[i], w.relation(i));
        let nation = || p.id.clone();
        let left = (4 - k.gifts).max(0);
        let up = |n: i32| (format!("+{n}"), GREEN);
        let mut list = vec![];
        if k.stance == Stance::Lord && k.owed > 0 {
            let act = Act::Do(Command::Tribute { nation: nation() });
            let name = t!("Tribute: {n} {n|shekel|shekels}", n = k.owed);
            let act = (w.city.money >= k.owed).then_some(act);
            let tip = tr("Half a year late, and they lose patience").into_owned();
            list.push(self.choice("small/counting_house", name, up(TRIBUTE_PAID), act, "tribute", tip));
        }
        let act = (left > 0 && w.city.money >= GIFT).then_some(Act::Do(Command::Gift { nation: nation() }));
        let name = t!("{n} {n|shekel|shekels}", n = GIFT);
        list.push(self.choice("small/mint", name, up(w.silver_gift(i)), act, "gift", String::new()));
        for (g, loads, worth, have) in self.presents(w, i) {
            let act = (have && left > 0).then_some(Act::Do(Command::Present { nation: nation(), good: g }));
            let tip = if !have {
                tr("We do not have enough of it in store")
            } else if p.buys.iter().any(|o| o.good == g) {
                tr("They buy this, so they will be glad of it")
            } else if p.sells.iter().any(|o| o.good == g) {
                tr("They make this themselves")
            } else {
                tr("They do not know this, but will be pleased")
            };
            let key = format!("give:{g:?}").to_lowercase();
            list.push(self.choice(
                &self.emblem(g),
                format!("{}: {}", tr(g.label()), g.amount(loads * LOAD)),
                up(worth),
                act,
                &key,
                tip.into(),
            ));
        }
        let text = if left > 0 {
            t!(
                "On the right, what a gift adds to their regard. Each gift in a year adds less. {n} {n|gift|gifts} left this year.",
                n = left
            )
        } else {
            tr("Four gifts a year are enough. More would only make them wonder.").into_owned()
        };
        col(vec![col(list).gap(3), words(Style::Small, FADED, text)]).gap(8)
    }

    /// Goods to offer as a gift: those in store first, and of these what pleases most.
    /// Good, loads, what it adds to their regard, and whether there is enough of it.
    pub(super) fn presents(&self, w: &World, i: usize) -> Vec<(Good, i32, i32, bool)> {
        const MOST: usize = 8;
        let of = |g: &Good| {
            let (loads, worth) = w.present(&self.defs, i, *g);
            (*g, loads, worth, w.unpromised(&self.defs, *g) >= loads * LOAD)
        };
        let wanted = |g: Good| self.defs.partners[i].buys.iter().any(|o| o.good == g);
        let mut all: Vec<_> = Good::ALL.iter().map(of).filter(|x| x.3 || wanted(x.0)).collect();
        all.sort_by_key(|x| (!x.3, -x.2));
        all.truncate(MOST);
        all
    }

    pub(super) fn nation_requests<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (defs, p) = (&self.defs, &self.defs.partners[i]);
        let nation = || p.id.clone();
        let (demand, men, might) = (w.demands(i), w.guard(), w.might(defs, i));
        let may = |regard: i32| w.grants(defs, i, regard).is_ok();
        // What stands in the way is worth more than the price.
        let row = |icon: &str, name: String, need: i32, cost: i32, able: bool, act: Command, key: &str| {
            let cost = (format!("-{}", w.asking_costs(i, cost)), RED);
            let tip = if demand {
                t!(
                    "They yield only to at least as many soldiers as they have. We have {men}, they have {might}.",
                    men,
                    might
                )
            } else {
                t!("They grant this from a regard of {n}", n = w.regard_to_grant(i, need))
            };
            self.choice(icon, name, cost, (able && may(need)).then_some(Act::Do(act)), key, tip)
        };
        let silver = t!("{n} {n|shekel|shekels}", n = w.purse(defs, i));
        let act = Command::AskSilver { nation: nation() };
        let mut list = vec![row("small/mint", silver, GIVES_GOODS, ASKED_SILVER, true, act, "ask:silver")];
        if !w.fortunes.peace && !demand {
            let danger = !w.city.threats.is_empty() || w.city.fighting;
            let name = tr("Twelve soldiers").into_owned();
            let act = Command::Aid { nation: nation() };
            list.push(row("small/barracks", name, GIVES_AID, ASKED_AID, danger, act, "aid"));
        }
        for o in &p.sells {
            let need = if o.good.is_food() { GIVES_FOOD } else { GIVES_GOODS };
            let key = format!("ask:{:?}", o.good).to_lowercase();
            let act = Command::Ask { nation: nation(), good: o.good };
            let name = format!("{}: {}", tr(o.good.label()), o.good.amount(ASKED_LOADS * LOAD));
            list.push(row(&self.emblem(o.good), name, need, ASKED_GOODS, true, act, &key));
        }
        let text = match w.grants(defs, i, GIVES_FOOD) {
            _ if w.relation(i).revolt => "They have risen against us. Only an army will bring them back.",
            _ if w.relation(i).stance == Stance::Lord => "An overlord takes tribute and grants nothing.",
            Err(Rejected::AskedLately) => "They granted us something less than a year ago.",
            Ok(()) if demand => "They fear our soldiers and will not refuse, but they will hate us for it.",
            Err(Rejected::Unafraid) => {
                "They do not like us, so asking is no use. They would yield only if our companies at home had at least as many soldiers as they do."
            }
            Ok(()) => {
                "One thing a year. On the right, what it costs in regard. Soldiers come only when we are in danger, and need a barracks."
            }
            Err(_) => "They do not think well enough of us to grant anything. Gifts would help.",
        };
        col(vec![col(list).gap(3), words(Style::Small, FADED, text)]).gap(8)
    }

    pub(super) fn nation_war<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let defs = &self.defs;
        let (p, k) = (&defs.partners[i], w.relation(i));
        if let Some(c) = w.city.campaigns.iter().find(|c| c.nation as usize == i) {
            let n = w.months_until(c.due);
            let text = if c.home {
                t!("Our army is coming home. It will be here in {n} {n|month|months}.", n)
            } else {
                t!("Our army is on the way. It will be there in {n} {n|month|months}.", n)
            };
            return words(Style::Bold, INK, text);
        }
        let why = match k.stance {
            Stance::Vassal if !k.revolt => Some("They serve us already."),
            _ if w.ready().next().is_none() => Some("No company is ready to march. Raise one at the barracks."),
            _ => None,
        };
        if let Some(why) = why {
            return words(Style::Small, FADED, why);
        }
        let picked: Vec<u16> = w.ready().map(|c| c.id).filter(|c| self.picked.contains(c)).collect();
        let send = w.ready().map(|c| {
            let name = format!("{} {}", c.men, words::low(&tr(c.troop.label())));
            button(name, Act::Pick(c.id), format!("pick{}", c.id))
                .tip("Click to pick this company")
                .on(picked.contains(&c.id))
                .tall(26)
        });
        let send = grid(2, send.collect()).gap(4);
        let galleys = if w.by_sea(p) { picked.len() as i32 } else { 0 };
        let closed = w.by_sea(p) && w.date().is_rainy();
        let can = !picked.is_empty() && !w.city.fighting && w.city.galleys >= galleys && !closed;
        let conquer = (Aim::Conquer, tr("Conquer").into_owned(), "They will pay tribute every year");
        let aims = std::iter::once(conquer).chain(p.sells.iter().map(|o| {
            let tip = "Easier than conquest: only half their army will be there";
            (Aim::Plunder(o.good), t!("Plunder: {good:low}", good = o.good.label()), tip)
        }));
        let aims = aims.map(|(aim, name, tip)| {
            let odds = match w.odds(defs, i, aim, &picked) {
                _ if picked.is_empty() => (String::new(), FADED),
                Odds::Good => (tr("we should win").into_owned(), GREEN),
                Odds::Even => (tr("uncertain").into_owned(), [176, 116, 20, 255]),
                Odds::Poor => (tr("we should lose").into_owned(), RED),
            };
            let (key, icon) = match aim {
                Aim::Conquer => ("conquer".into(), "small/barracks".into()),
                Aim::Plunder(g) => (format!("plunder:{g:?}").to_lowercase(), self.emblem(g)),
            };
            let act = Act::Do(Command::March { nation: p.id.clone(), aim, companies: picked.clone() });
            self.choice(&icon, name, odds, can.then_some(act), &key, tr(tip).into_owned())
        });
        let aims = col(aims.collect()).gap(3);
        let n = p.months;
        let text = if closed {
            tr("No fleet sails before April.").into_owned()
        } else if w.by_sea(p) {
            t!(
                "{n} {n|month|months} by sea, with a galley for each company. In port: {have}.",
                n,
                have = w.city.galleys
            )
        } else {
            t!("{n} {n|month|months} on foot.", n)
        };
        let red = closed || w.city.galleys < galleys;
        col(vec![
            line(Style::Small, FADED, "Who marches"),
            send,
            line(Style::Small, FADED, "What for"),
            aims,
            words(Style::Small, if red { RED } else { FADED }, text),
        ])
        .gap(6)
    }
}
