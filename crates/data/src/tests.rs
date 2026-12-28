//! The committed data and maps, and the maps that are drawn for free cities.
use crate::mapgen::*;
use sim::{Building, Good, Kind, Pos, Site, dist_to_rect, ring};

/// Nothing that can be played or built is without its page of history.
#[test]
fn the_codex_speaks_of_everything() {
    let pack = crate::Pack::ours().unwrap();
    for s in pack.voyages.campaigns.iter().flat_map(|c| &c.sites) {
        assert!(pack.codex.leaf(&s.id).is_some(), "nothing on {}", s.id);
    }
    for b in &pack.defs.buildings {
        assert!(pack.codex.on(&b.id).is_some(), "no history of {}", b.id);
        let own = pack.codex.leaf(&b.id).unwrap_or_else(|| panic!("no page for {}", b.id));
        assert_eq!(own.part, crate::codex::Part::Building, "{}", b.id);
        assert!(pack.codex.about(&b.id).count() > 0, "nothing more to read on {}", b.id);
    }
    assert_eq!(pack.codex.on("temple_eshmun").unwrap().id, "eshmun", "a god before the general leaf");
    let mut wrong = pack.codex.clone();
    let at = |part| pack.codex.0.iter().position(|l| l.part == part).unwrap();
    wrong.0[at(crate::codex::Part::City)].about.push("pyramid".into());
    wrong.0[at(crate::codex::Part::Mission)].id = "atlantis".into();
    wrong.0[at(crate::codex::Part::God)].known.clear();
    assert_eq!(wrong.problems(|id| id != "atlantis", |b| b != "pyramid").len(), 3);
}

/// The committed maps are what the generator draws today.
#[test]
fn campaign_maps_are_up_to_date() {
    for p in &crate::places::places() {
        // Windows checkouts may change the line ends.
        let kept = std::fs::read_to_string(format!("../../data/maps/{}.txt", p.id)).unwrap().replace('\r', "");
        assert!(kept == crate::land::chart(p), "{} differs: run `cargo run -p xtask -- maps`", p.id);
    }
}

fn every_plan(sizes: &[usize], seeds: std::ops::Range<u32>) -> Vec<Plan> {
    let lands = Land::ALL.into_iter();
    let sized = lands.flat_map(|land| sizes.iter().map(move |size| (land, *size)));
    sized.flat_map(|(land, size)| seeds.clone().map(move |seed| Plan { land, size, seed })).collect()
}

/// Every free map must offer what a city needs, on the ground settlers reach.
#[test]
fn free_maps_are_playable() {
    let defs = crate::defs().unwrap();
    let poor = |plan: &Plan| {
        let w = crate::ours().unwrap().free(*plan, 0, true).unwrap();
        let s = crate::survey::survey(&defs, &w);
        let whole = s.hearts.len() >= 40 && s.docks >= 6 && s.shoals > 0 && s.trees > 8;
        let good = whole && s.dug.iter().all(|d| d.1 > 0) && w.map.is_road(w.map.land_entry);
        (!good).then(|| format!("{plan:?}: {} town sites, {} docks, {:?}", s.hearts.len(), s.docks, s.dug))
    };
    let plans = every_plan(&[48, 64, 88, 120, 200], 0..8);
    let bad: Vec<String> = std::thread::scope(|t| {
        let work: Vec<_> = plans
            .chunks(plans.len().div_ceil(4))
            .map(|c| t.spawn(|| c.iter().filter_map(poor).collect::<Vec<_>>()))
            .collect();
        work.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    assert!(bad.is_empty(), "{} poor maps:\n{}", bad.len(), bad.join("\n"));
}
/// Two numbers must not give the same place twice.
#[test]
fn free_maps_differ_in_outline_and_in_what_grows_there() {
    for land in Land::ALL {
        let maps: Vec<sim::TileMap> =
            (1..13).map(|seed| sim::TileMap::parse(&free(Plan { land, size: 80, seed })).unwrap()).collect();
        let mut alike = 0;
        for (i, a) in maps.iter().enumerate() {
            for b in &maps[..i] {
                let same = (0..80 * 80).filter(|t| a.terrain[*t].is_water() == b.terrain[*t].is_water()).count();
                alike += (same * 100 > 80 * 80 * 88) as i32;
            }
        }
        assert!(alike <= 3, "{land:?}: {alike} of 66 pairs have nearly the same shore");
        let woods = maps.iter().map(|m| m.tree.iter().filter(|t| **t).count());
        let (least, most) = (woods.clone().min().unwrap(), woods.max().unwrap());
        assert!(most > least * 3, "{land:?}: woods from {least} to {most} tiles");
    }
}
#[test]
fn the_same_plan_gives_the_same_map() {
    let p = Plan { land: Land::Bay, size: 80, seed: 3 };
    assert_eq!(free(p), free(p));
    assert_ne!(free(p), free(Plan { seed: 4, ..p }));
}
/// Towns that stand at the start have no field of wells: each serves a house of its own.
#[test]
fn no_well_of_a_town_is_one_too_many() {
    let d = crate::defs().unwrap();
    for (id, _) in crate::files::TOWNS {
        let w = crate::start(id, 1).unwrap();
        let of = |b: &&Building| matches!(d.b(b.def).kind, Kind::Well { .. });
        let wells: Vec<Pos> = w.buildings.iter().map(|(_, b)| b).filter(of).map(|b| b.at).collect();
        let homes = || w.buildings.iter().map(|(_, b)| b).filter(|b| b.house.is_some());
        let by = |p: &Pos, h: &Building| dist_to_rect(*p, h.at, h.size) <= 4;
        for p in &wells {
            let own = homes().any(|h| by(p, h) && wells.iter().filter(|q| by(q, h)).count() == 1);
            assert!(own, "{id}: the well at {p:?} serves nobody that another does not");
        }
        // A town with a cistern has houses that carriers bring water to.
        let piped = w.buildings.iter().any(|(_, b)| matches!(d.b(b.def).kind, Kind::Cistern { .. }));
        let wet = homes().filter(|h| w.has_well(h)).count();
        assert!(piped || wet * 10 >= homes().count() * 9, "{id}: houses without water");
    }
}
/// Caravans find their way from the edge of the map to the stores of such a town.
#[test]
fn the_towns_lie_on_the_main_road() {
    let d = crate::defs().unwrap();
    let off = |id: &&str| {
        let w = crate::start(id, 1).unwrap();
        let store = |b: &&Building| matches!(d.b(b.def).kind, Kind::Store { .. });
        w.buildings.iter().map(|(_, b)| b).filter(store).any(|b| !w.on_main_road(b))
    };
    let off: Vec<&str> = crate::files::TOWNS.iter().map(|t| t.0).filter(off).collect();
    assert!(off.is_empty(), "{off:?}");
}
/// A mission has what it is about, not all there is, and a part of it opens a handful of
/// buildings. A workshop that could never get its materials is not among them.
#[test]
fn missions_offer_only_what_they_need() {
    let d = crate::defs().unwrap();
    let mut bad = vec![];
    for s in crate::scenarios().unwrap().iter().filter(|s| s.id != "sandbox") {
        let w = crate::ours().unwrap().bare(&s.id, 1).unwrap();
        if s.buildings.is_empty() || s.buildings.len() * 4 > d.buildings.len() * 3 {
            bad.push(format!("{}: {} buildings", s.id, s.buildings.len()));
        }
        for c in w.story.stages.iter().filter(|c| c.opens.len() > 16) {
            bad.push(format!("{}, '{}': {} open at once", s.id, c.name, c.opens.len()));
        }
        for b in d.buildings.iter().filter(|b| w.allows(&b.id)) {
            let sim::Kind::Producer { output, .. } = &b.kind else { continue };
            if !w.can_have(&d, output.0) {
                bad.push(format!("{}: a {} has nothing to work with", s.id, b.id));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
/// A town that cannot build an army must not meet one, nor corsairs.
#[test]
fn missions_without_a_barracks_are_at_peace() {
    for s in crate::scenarios().unwrap().iter().filter(|s| !s.buildings.is_empty() && !s.peace) {
        assert!(s.buildings.iter().any(|b| b == "barracks"), "{}", s.id);
    }
}
/// Every mission grows several foods on its land, and with what is sold there
/// a house can go up to the last floor.
#[test]
fn every_mission_feeds_its_houses_well() {
    let defs = crate::defs().unwrap();
    let best = |elite| defs.tiers.iter().filter(|t| t.elite == elite).map(|t| t.foods).max().unwrap();
    let foods = || Good::ALL.iter().copied().filter(|g| g.is_food());
    let mut bad = vec![];
    for s in crate::scenarios().unwrap() {
        let mut w = crate::ours().unwrap().bare(&s.id, 1).unwrap();
        // The herds are looked for on the first day.
        w.step(&defs);
        let shore = w.map.flood(w.map.land_entry, false, |p| w.map.is_open(p));
        let spots = |d: &sim::BuildingDef| {
            let reached = |p| ring(p, d.size, 1).into_iter().any(|q| shore.dist(&w.map, q).is_some());
            let all = (0..w.map.terrain.len()).map(|i| w.map.at(i));
            let hunt = matches!(d.kind, sim::Kind::Producer { hunt: true, .. });
            all.filter(|p| w.can_place(d, *p).is_ok() && reached(*p) && (!hunt || w.has_game(*p))).count()
        };
        let mut grown = 0;
        for d in &defs.buildings {
            let sim::Kind::Producer { output: (g, _), .. } = d.kind else { continue };
            if g.is_food() && w.allows(&d.id) {
                let n = spots(d);
                grown += (n > 0) as usize;
                // Room for some of them, not for a single one in a corner.
                if n < 12 {
                    bad.push(format!("{}: {n} places for a {}", s.id, d.id));
                }
            }
        }
        let all = foods().filter(|g| w.can_have(&defs, *g)).count();
        if grown < 3 || all < best(false).max(if w.allows("great_house") { best(true) } else { 0 }) {
            bad.push(format!("{}: {grown} foods grown, {all} with trade", s.id));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
#[test]
fn data_is_valid() {
    crate::defs().unwrap();
    for s in crate::scenarios().unwrap() {
        let m = crate::map(&s.id).unwrap();
        assert!(m.is_water(m.sea_entry), "{}: ships need a sea entry", s.id);
        assert!(!m.shoals.is_empty(), "{}: boats need a shoal", s.id);
        let sea = m.flood(m.sea_entry, true, |p| m.is_sailable(p));
        assert!(m.shoals.iter().all(|p| sea.dist(&m, *p).is_some()), "{}: landlocked shoal", s.id);
        assert!(m.is_road(m.land_entry), "{}: settlers need a road in", s.id);
        assert!(m.has_clay, "{}: no clay", s.id);
        // Whatever the mission lets the player dig, there is rock to dig it from.
        let (defs, id) = (crate::defs().unwrap(), s.id.clone());
        let w = crate::start(&id, 1).unwrap();
        let shore = m.flood(m.land_entry, false, |p| m.is_open(p));
        for d in defs.buildings.iter().filter(|d| (d.site.in_rock() || d.site == Site::Clay) && w.allows(&d.id)) {
            let ore = match d.site {
                Site::Copper => Some(Good::Copper),
                Site::Iron => Some(Good::IronOre),
                Site::Silver => Some(Good::SilverOre),
                _ => None,
            };
            if ore.is_some() && !m.ore.contains(&ore) {
                continue;
            }
            let reached = |p| ring(p, d.size, 1).into_iter().any(|q| shore.dist(&m, q).is_some());
            let spots = (0..m.terrain.len()).map(|i| m.at(i)).filter(|p| w.can_place(d, *p).is_ok() && reached(*p));
            assert!(spots.count() > 0, "{id}: nowhere to put a {}", d.id);
        }
    }
}
