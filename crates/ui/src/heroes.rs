//! The page of heroes: who may be called and what they ask for, which quests
//! wait for them, and what is known of the beasts.
use crate::advisors::*;
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

/// A person as large as the art allows, in the middle of a frame.
fn portrait<'a>(name: String) -> Node<'a> {
    paint(64, 92, move |pen, r| {
        pen.p.frame("inset", r);
        let (k, assets) = (pen.p.scale, pen.p.assets);
        let Some(s) = assets.sprite(2, &name) else { return };
        let (x, y) = ((r.x + r.w / 2) * k - s.w as i32 * k / 2, (r.y + r.h / 2) * k - s.h as i32 * k / 2);
        pen.p.list.stretched(s, x - s.ox as i32 * k, y - s.oy as i32 * k, k, WHITE);
    })
}

impl Game {
    /// Whether this is a city that stories are told of.
    pub(crate) fn has_heroes(&self, w: &World) -> bool {
        !w.legends.known.is_empty()
    }

    pub(crate) fn page_heroes<'a>(&self, w: &World) -> Node<'a> {
        let l = &w.legends;
        let mut parts: Vec<Node> = l.dens.iter().map(|d| self.den(w, d)).collect();
        if l.known.is_empty() {
            parts.push(words(Style::Body, FADED, "There are no heroes and no beasts in this mission."));
        } else if w.free_hall(&self.defs).is_none() && l.known.iter().any(|h| l.champion(*h as usize).is_none()) {
            let text =
                "Every hero needs a separate hall. Build it on a street. You will find it among the culture buildings.";
            parts.push(words(Style::Small, FADED, text));
        }
        parts.extend(l.known.iter().map(|h| self.hero(w, *h as usize)));
        let open: Vec<usize> = (0..l.quests.len()).filter(|i| w.quest_open(*i)).collect();
        if !open.is_empty() {
            parts.push(space(0, 4));
            parts.push(head("Quests"));
            parts.extend(open.into_iter().map(|i| self.quest(w, i)));
        }
        col(parts).gap(6)
    }

    fn spot(&self, w: &World, id: Id) -> Act {
        w.walkers.get(id).map_or(Act::Nothing, |x| Act::Center(x.tile))
    }
    fn den<'a>(&self, w: &World, d: &Den) -> Node<'a> {
        let lore = &self.defs.lore;
        let b = &lore.beasts[d.beast as usize];
        let slayer = lore.slayer(d.beast as usize).map_or("", |h| &lore.heroes[h].name);
        let what = match w.walkers.get(d.walker).map(|x| x.job.clone()) {
            Some(Job::Lie { until, .. }) if until > w.tick => {
                let n = (until - w.tick).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
                t!(
                    "It sleeps in its lair, and wakes in {n} {n|month|months}. Only {hero} can kill it.",
                    n,
                    hero = tr(slayer)
                )
            }
            _ => t!("It is awake, and pulls houses down! Only {hero} can kill it.", hero = tr(slayer)),
        };
        let about = col(vec![words(Style::Bold, RED, &b.name), words(Style::Small, INK, what)]).gap(0).grow(1);
        let show =
            button("Show", self.spot(w, d.walker), format!("den:{}", b.id)).tip("Look at it on the map").tall(26);
        row(vec![picture("mark/problems", 28, 28), about, show]).gap(10).pad(12, 6).face("slot").tip(&b.text)
    }

    fn hero<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let h = &self.defs.lore.heroes[i];
        let at = w.legends.champion(i).map(|c| c.at);
        let left = |due: u64| due.saturating_sub(w.tick);
        let state = match at {
            None => None,
            Some(Whereabouts::Coming(due)) => {
                let n = left(due).div_ceil(TICKS_PER_DAY);
                Some((t!("On the way: {n} {n|day|days}", n), FADED))
            }
            Some(Whereabouts::Hurt(_)) => Some((tr("In bed, with wounds").into_owned(), RED)),
            Some(Whereabouts::Away(_, due)) => {
                let n = left(due).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
                Some((t!("On a quest: {n} {n|month|months}", n), FADED))
            }
            Some(Whereabouts::Here) => {
                let hunting = w.hero_walker(i).and_then(|id| w.walkers.get(id));
                let hunting = hunting.is_some_and(|x| matches!(x.job, Job::Hunt { .. }));
                Some((tr(if hunting { "On the hunt" } else { "At home" }).into_owned(), GREEN))
            }
        };
        let mut top = vec![line(Style::Bold, INK, &h.name), line(Style::Small, FADED, &h.title), spring()];
        if let Some((text, c)) = &state {
            top.push(line(Style::Small, *c, text.clone()));
        }
        let mut body = vec![row(top), words(Style::Small, INK, &h.gift_text)];
        if state.is_none() {
            let want = |(g, (name, have, want)): (&Goal, (String, i64, i64))| {
                let done = have >= want;
                let mark = picture(if done { "sign/check" } else { "sign/close" }, 20, 20);
                let loads = g.metric.starts_with("stored.");
                let unit = if loads { LOAD as i64 } else { 1 };
                let (have, want) = (have.min(want) / unit, want / unit);
                let count = match want {
                    _ if loads => t!("{have} of {n} {n|load|loads}", have, n = want),
                    1 => String::new(),
                    _ => format!("{}/{}", number(have), number(want)),
                };
                let c = if done { GREEN } else { INK };
                row(vec![mark, words(Style::Small, c, name).grow(1), line(Style::Small, c, count).right()]).gap(4)
            };
            body.push(col(h.wants.iter().zip(w.hero_wants(&self.defs, i)).map(want).collect()).gap(0));
        }
        let mut entry = vec![portrait(format!("walker/{}/1/0", h.id)), col(body).gap(2).grow(1)];
        if state.is_none() {
            let tip = match w.may_call(&self.defs, i) {
                Ok(_) => "The hero will be at the gates in twelve days".to_string(),
                Err(e) => e.label().to_string(),
            };
            let call = button("Call", Act::Do(Command::CallHero { hero: h.id.clone() }), format!("call:{}", h.id));
            entry.push(call.tip(tip).able(w.may_call(&self.defs, i).is_ok()).wide(96));
        } else if let Some(id) = w.hero_walker(i) {
            entry.push(
                button("Show", self.spot(w, id), format!("find:{}", h.id)).tip("Look at them on the map").wide(96),
            );
        }
        row(entry).gap(12).pad(12, 6).face(if state.is_some() { "slot_on" } else { "slot" }).tip(&h.text)
    }

    fn quest<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let q = &w.legends.quests[i];
        let who = self.defs.lore.hero(&q.hero).map_or("", |h| &self.defs.lore.heroes[h].name);
        let goods = q.goods.iter().map(|(g, n)| {
            let good = tr(g.label());
            t!("{n} {n|load|loads} of {good:low}", n, good)
        });
        let mut needs = vec![t!("{hero}: {n} {n|month|months} away", hero = tr(who), n = q.months)];
        needs.extend(goods);
        let may = w.may_send(&self.defs, i);
        let tip = match &may {
            Ok(_) => "While the hero is away, nobody else can fight a beast".to_string(),
            Err(e) => e.label().to_string(),
        };
        let send = button("Send", Act::Do(Command::Quest { quest: i }), format!("quest:{}", q.id));
        let top = row(vec![line(Style::Bold, INK, &q.name), spring(), line(Style::Small, FADED, &q.from)]);
        let about = col(vec![top, words(Style::Small, INK, &q.text), words(Style::Small, FADED, needs.join(" · "))]);
        row(vec![about.gap(2).grow(1), send.tip(tip).able(may.is_ok()).wide(96)]).gap(12).pad(12, 6).face("slot")
    }

    /// The panel about a hero or a beast that was clicked.
    pub(crate) fn tale<'a>(&self, w: &World, x: &Walker) -> Option<(String, Vec<Node<'a>>)> {
        let health = |most: i16| {
            let part = x.health.max(0) as i32 * 100 / most.max(1) as i32;
            row(vec![line(Style::Body, INK, "Strength"), bar(part, if part < 40 { LOW } else { FULL }).tall(14)])
        };
        let page =
            || button("Heroes…", Act::Open(Page::Heroes), "info:heroes").tip("Heroes, quests and beasts").wide(150);
        if let Some(b) = x.beast(&self.defs) {
            let slayer = self.defs.lore.slayer(x.name as usize).map_or("", |h| &self.defs.lore.heroes[h].name);
            let only = t!("Only {hero} can kill it.", hero = tr(slayer));
            let body = vec![words(Style::Body, INK, &b.text), words(Style::Bold, RED, only), health(b.health), page()];
            return Some((b.name.clone(), body));
        }
        let h = x.hero(&self.defs)?;
        let said = t!("“{line}”", line = w.walker_line(&self.defs, x));
        let title = words(Style::Bold, FADED, &h.title);
        let body =
            vec![title, words(Style::Body, INK, said), words(Style::Small, FADED, &h.text), health(VIGOUR), page()];
        Some((h.name.clone(), body))
    }
}
