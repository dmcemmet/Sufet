//! Missions made up for generated maps: a theme that the land can bear, goals
//! that go with it, and now and then a king who asks for goods or a raid.
use crate::mapgen::{self, Plan};
use sim::{Defs, Demand, Goal, Good, Raid, Scenario, TileMap, World};

/// What a mission is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    /// Many people in fair houses.
    Growth,
    Potters,
    Oil,
    /// Copper for the market of the mother city.
    Copper,
    /// Silver ore from the hills or from Tarshish, and a mint.
    Mint,
    /// A great work, with its stone and timber.
    Monument,
    /// A town that must hold its ground.
    Frontier,
    /// A city of good houses and content people.
    Stately,
}
impl Theme {
    pub const ALL: [Theme; 8] = [
        Theme::Growth,
        Theme::Potters,
        Theme::Oil,
        Theme::Copper,
        Theme::Mint,
        Theme::Monument,
        Theme::Frontier,
        Theme::Stately,
    ];
}

/// Numbers out of a seed, the same on every machine.
struct Dice(u64);
impl Dice {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % n
    }
    /// A multiple of `step` from `low` to `high`.
    fn round(&mut self, low: i64, high: i64, step: i64) -> i64 {
        low + self.below(((high - low) / step + 1) as u64) as i64 * step
    }
}

fn goal(text: &str, metric: &str, want: i64) -> Goal {
    Goal { text: text.into(), metric: metric.into(), want }
}

/// A mission for a map. The theme follows from the seed unless it is given.
pub fn mission(plan: Plan, theme: Option<Theme>) -> Result<(Theme, Scenario), String> {
    let mut d = Dice(plan.seed as u64 * 6 + plan.land as u64);
    let theme = theme.unwrap_or_else(|| Theme::ALL[d.below(8) as usize]);
    let mut s = crate::scenarios()?.into_iter().find(|s| s.id == "sandbox").ok_or("no sandbox")?;
    s.id = format!("mission-{:?}-{}-{}", plan.land, plan.size, plan.seed).to_lowercase();
    s.name = format!("{theme:?}");
    s.lively = true;
    // Small maps hold small cities.
    let most = (plan.size as i64 * 10).clamp(500, 1000);
    // Nor can they pay for a great temple.
    let small = plan.size < 96;
    let people =
        |d: &mut Dice, share: i64| goal("People", "people", d.round(most * share / 10000 * 50, most * share / 100, 50));
    s.money = 6000;
    s.goals = match theme {
        Theme::Growth => vec![people(&mut d, 100), goal("Plastered houses or better", "atleast5", d.round(8, 20, 4))],
        Theme::Potters => vec![
            people(&mut d, 80),
            goal("Measures of pottery sold abroad", "exported.pottery", d.round(3000, 6000, 500)),
        ],
        Theme::Oil => {
            vec![people(&mut d, 80), goal("Measures of oil sold abroad", "exported.oil", d.round(1500, 3500, 500))]
        }
        Theme::Copper => vec![
            people(&mut d, 80),
            goal("Measures of copper sold abroad", "exported.copper", d.round(1000, 2500, 500)),
        ],
        Theme::Mint => vec![people(&mut d, 90), goal("Shekels struck", "minted", d.round(1500, 3000, 500))],
        Theme::Monument => {
            s.money = 9000;
            let (name, id) = [
                ("The great temple of Melqart", "great_temple"),
                ("The great temple of Eshmun", "great_temple_eshmun"),
                ("The royal palace", "palace"),
                ("The harbour mole", "mole"),
                ("The royal tomb", "royal_tomb"),
            ][if small { 2 + d.below(3) } else { d.below(5) } as usize];
            vec![people(&mut d, 90), goal(name, &format!("done.{id}"), 1)]
        }
        Theme::Frontier => {
            s.money = 8000;
            for (n, men) in [(3 + d.below(2), 8), (6 + d.below(2), 14)] {
                s.raids.push(Raid {
                    year: n as u32,
                    month: 4 + d.below(4) as u8,
                    from: "The tribes of the interior".into(),
                    men,
                    ransom: men * 50,
                    text: "They have heard about the treasury.".into(),
                    nation: None,
                });
            }
            vec![people(&mut d, 80), goal("Raids met without a ransom", "raids_met", 2)]
        }
        Theme::Stately => vec![
            people(&mut d, 90),
            goal("Courtyard houses or better", "atleast6", d.round(4, 10, 2)),
            goal("The city's mood", "mood", d.round(10, 25, 5)),
        ],
    };
    // Two missions in three have a king who asks for something.
    if d.below(3) > 0 {
        let pay = d.below(2) as i32;
        for (year, loads) in [(2, 4), (5, 8)] {
            let good = if d.below(2) == 0 { Good::Pottery } else { Good::Oil };
            s.demands.push(Demand {
                year,
                month: d.below(12) as u8,
                from: "The king of Tyre".into(),
                good,
                loads,
                months: 16,
                pay: pay * loads * 90,
                text: "The mother city asks her daughter for help.".into(),
                nation: None,
            });
        }
        s.goals.push(goal("Favour", "favour", d.round(50, 60, 5)));
    }
    Ok((theme, s))
}

/// Found the city of a generated mission.
pub fn start(defs: &Defs, plan: Plan, theme: Option<Theme>) -> Result<World, String> {
    let (_, s) = mission(plan, theme)?;
    Ok(World::new(defs, s, TileMap::parse(&mapgen::free(plan))?, plan.seed as u64))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapgen::Land;

    #[test]
    fn every_goal_can_be_measured_and_is_not_met_at_the_start() {
        let defs = crate::defs().unwrap();
        for land in Land::ALL {
            for theme in Theme::ALL {
                let w = start(&defs, Plan { land, size: 80, seed: 4 }, Some(theme)).unwrap();
                assert!(w.scenario.goals.len() >= 2);
                for g in &w.scenario.goals {
                    let have = w.metric(&defs, &g.metric, None).unwrap_or_else(|| panic!("{} unknown", g.metric));
                    assert!(have < g.want || matches!(&*g.metric, "favour" | "mood"), "{land:?} {theme:?} {}", g.text);
                }
            }
        }
    }
    #[test]
    fn seeds_give_every_theme_and_the_same_mission_twice() {
        let of = |seed| mission(Plan { land: Land::Bay, size: 96, seed }, None).unwrap();
        for t in Theme::ALL {
            assert!((0..60).any(|s| of(s).0 == t), "{t:?} never comes up");
        }
        assert_eq!(ron::to_string(&of(9).1).unwrap(), ron::to_string(&of(9).1).unwrap());
    }
}
