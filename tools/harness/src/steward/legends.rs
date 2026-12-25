//! Heroes: a hall for each that the goals need, all that they ask for, and the
//! right moment to send them away.
use super::*;

impl Steward {
    /// Whether merchants can reach the city: a dock, or a store for caravans
    /// where no dock may be built.
    pub(super) fn in_reach(&self, s: &Session) -> bool {
        self.count(s, if s.world.may_build("dock") { "dock" } else { "storehouse" }) > 0
    }

    /// The next step towards a hero, a dead beast or a quest.
    pub(super) fn heroes(&mut self, s: &mut Session) -> bool {
        // A careful player calls nobody without a reason.
        let l = &s.world.legends;
        if self.manner == Manner::Careful && l.omens.is_empty() && l.quests.is_empty() {
            return false;
        }
        self.quests(s);
        let lore = s.defs.lore.clone();
        for h in s.world.legends.known.clone() {
            let (i, hero) = (h as usize, &lore.heroes[h as usize]);
            if s.world.legends.champion(i).is_some() {
                continue;
            }
            if self.give(s, Command::CallHero { hero: hero.id.clone() }) {
                return true;
            }
            let people = hero.wants.iter().find(|g| g.metric == "people").map_or(0, |g| g.want);
            if (s.world.city.people as i64) < people * 2 / 3 || s.world.city.money < 900 {
                continue;
            }
            let halls = s.world.legends.champions.len() as i32 + 1;
            if self.count(s, HALL) < halls && self.waited(s, HALL, 24) && self.build(s, HALL, self.middle(), 0) {
                return true;
            }
            for g in &hero.wants {
                if s.world.metric(&s.defs, &g.metric, None).is_some_and(|have| have >= g.want) {
                    continue;
                }
                if let Some(kind) = g.metric.strip_prefix("count.") {
                    if self.count(s, kind) == 0 && self.waited(s, kind, 24) && self.build(s, kind, self.middle(), 0) {
                        return true;
                    }
                } else if let Some(good) = g.metric.strip_prefix("stored.") {
                    self.lay_by(s, good, g.want as i32);
                }
            }
        }
        false
    }

    /// Whether weapons are being saved up for a hero. A barracks would take them.
    pub(super) fn arms_for_a_hero(s: &Session) -> bool {
        let l = &s.world.legends;
        let wants = |h: &u8| s.defs.lore.heroes[*h as usize].wants.iter().any(|g| g.metric == "stored.weapons");
        let called = |h: &u8| l.champion(*h as usize).is_some();
        let needs = |q: &Quest| q.goods.iter().any(|g| g.0 == Good::Weapons);
        let done = |i: usize| l.done.contains(&(i as u8));
        !l.omens.is_empty() && l.known.iter().any(|h| wants(h) && !called(h))
            || l.quests.iter().enumerate().any(|(i, q)| needs(q) && !done(i))
    }

    /// Keep this much of a good, and buy what is missing.
    fn lay_by(&mut self, s: &mut Session, good: &str, want: i32) {
        let named = |g: &Good| format!("{g:?}").eq_ignore_ascii_case(good);
        if let Some(good) = Good::ALL.iter().copied().find(named) {
            self.obtain(s, good, want + LOAD);
            if !s.world.offers(&s.defs, good, false, None).is_empty() || s.world.stored(&s.defs, good) >= want {
                return;
            }
            // Nobody sells it, so it has to be made here.
            let (makers, from): (&[&str], Option<Good>) = match good {
                Good::Cedar => (&["woodcutters"], None),
                Good::Cloth => (&["weaver"], Some(Good::Wool)),
                Good::Oil => (&["olive_grove", "oil_press"], None),
                Good::Weapons => (&["bronzesmith"], Some(Good::Bronze)),
                _ => return,
            };
            if let Some(from) = from {
                self.obtain(s, from, 200);
            }
            for kind in makers {
                if self.count(s, kind) == 0 && self.waited(s, kind, 24) && self.build(s, kind, self.middle(), 10) {
                    return;
                }
            }
        }
    }

    /// Send a hero off, unless a beast that only they can kill is about, or will be soon.
    fn quests(&mut self, s: &mut Session) {
        for i in 0..s.world.legends.quests.len() {
            if !s.world.quest_open(i) {
                continue;
            }
            let q = s.world.legends.quests[i].clone();
            let lore = &s.defs.lore;
            let prey = lore.hero(&q.hero).and_then(|h| lore.beast(&lore.heroes[h].slays));
            if s.world.legends.dens.iter().any(|d| Some(d.beast as usize) == prey) {
                continue;
            }
            for (good, n) in &q.goods {
                self.lay_by(s, &format!("{good:?}"), n * LOAD);
            }
            self.give(s, Command::Quest { quest: i });
        }
    }
}
