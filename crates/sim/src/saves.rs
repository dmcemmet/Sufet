//! The state as bytes. A save names every field, building and nation, so that a
//! later version of the game, or of its data, still understands it:
//!
//! - a new field needs `#[serde(default)]`, and one that is not the last of `World`
//!   `deserialize_with = "crate::saves::list::later"` too; a field that is gone is skipped;
//! - buildings, nations and ventures may be added and moved, but not renamed;
//! - goods, services, gods and the like may only be added at the end of their
//!   lists, and so may the kinds of house.
use crate::*;
use serde::{Deserialize, Serialize};

const MAGIC: &[u8] = b"sufet world 6\n";

/// What the numbers in a world stand for.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Names {
    buildings: Vec<String>,
    partners: Vec<String>,
    ventures: Vec<String>,
}
impl Names {
    fn of(defs: &Defs) -> Names {
        Names {
            buildings: defs.buildings.iter().map(|b| b.id.clone()).collect(),
            partners: defs.partners.iter().map(|p| p.id.clone()).collect(),
            ventures: defs.ventures.iter().map(|v| v.id.clone()).collect(),
        }
    }
    /// The lists as they were when saves held numbers alone.
    fn first() -> Names {
        let list = |s: &str| s.split_whitespace().map(String::from).collect();
        Names { buildings: list(BUILDINGS), partners: list(PARTNERS), ventures: list(VENTURES) }
    }
}
const BUILDINGS: &str = "house great_house fishing_quay barley_farm goat_fold well cistern fountain water_boats woodcutters quarry copper_mine iron_mine silver_mine sheepfold murex_landing foundry bloomery bronzesmith blacksmith weaver dyeworks mint clay_pit potter olive_grove oil_press granary storehouse bazaar ferry dock shipyard watchpost mason healer shrine temple temple_astarte temple_eshmun temple_baal square stage wrestling_ground scribal_school letters_court singers_school banquet_hall counting_house garden paving statue palms pillar sphinx lotus_pool pavilion stele barracks arsenal tower wall great_temple great_temple_eshmun palace mole royal_tomb"; // words: skip
const PARTNERS: &str = "tyre egypt cyprus damascus israel assyria tarshish greece athens philistia que babylon persia libya sardinia sicily etruria kition gadir utica motya nora lixus qart"; // words: skip
const VENTURES: &str =
    "found_kition found_utica found_gadir found_motya found_nora found_lixus ophir isles africa tin chariot"; // words: skip

#[derive(Serialize)]
struct Out<'a> {
    names: Names,
    world: &'a World,
}
#[derive(Deserialize)]
struct In {
    names: Names,
    world: World,
}

impl World {
    pub fn save(&self, defs: &Defs) -> Vec<u8> {
        let body = rmp_serde::to_vec_named(&Out { names: Names::of(defs), world: self }).expect("plain data");
        let sum = xxhash_rust::xxh3::xxh3_64(&body).to_le_bytes();
        [MAGIC, &sum, &body].concat()
    }
    pub fn load(defs: &Defs, bytes: &[u8]) -> Result<World, String> {
        let In { names, mut world } = match bytes.strip_prefix(MAGIC) {
            Some(rest) => {
                let (sum, body) = rest.split_at_checked(8).ok_or("cut short")?;
                if xxhash_rust::xxh3::xxh3_64(body).to_le_bytes() != *sum {
                    return Err("damaged".into());
                }
                rmp_serde::from_slice(body).map_err(|e| e.to_string())?
            }
            // Before this form the fields followed each other without names. The
            // oldest of those saves end just before `homage_after`, and none has
            // what has been added behind it since.
            None => {
                let world: World = [32]
                    .iter()
                    .find_map(|n| list::of_old(|| postcard::from_bytes(&[bytes, &vec![0; *n]].concat()).ok()))
                    .ok_or("damaged, or from another version")?;
                In { names: Names::first(), world }
            }
        };
        if names != Names::of(defs) {
            world.renumber(defs, &names)?;
        }
        // Goals counted measures of wares once; now the player sees loads.
        let steps = world.story.stages.iter_mut().flat_map(|s| s.steps.iter_mut().map(|g| (&g.metric, &mut g.text)));
        let goals = world.scenario.goals.iter_mut().map(|g| (&g.metric, &mut g.text)).chain(steps);
        for (_, text) in goals.filter(|g| metric_unit(g.0) > 1) {
            *text = text.replacen("Measures of", "Loads of", 1); // words: skip
        }
        world.rebuild(defs);
        Ok(world)
    }
    /// The same for the same city, on every computer.
    pub fn hash(&self) -> u64 {
        xxhash_rust::xxh3::xxh3_64(&postcard::to_stdvec(self).expect("plain data"))
    }

    /// Turn the numbers of the program that saved this into those of this one.
    fn renumber(&mut self, defs: &Defs, old: &Names) -> Result<(), String> {
        let find = |id: Option<&String>, now: &[String]| {
            let id = id.ok_or("a number without a name")?;
            now.iter().position(|n| n == id).ok_or(format!("unknown: {id}"))
        };
        let now = Names::of(defs);
        for (_, b) in self.buildings.iter_mut() {
            b.def = find(old.buildings.get(b.def as usize), &now.buildings)? as u16;
        }
        let nation = |n: &mut u8| -> Result<(), String> {
            *n = find(old.partners.get(*n as usize), &now.partners)? as u8;
            Ok(())
        };
        for (_, w) in self.walkers.iter_mut() {
            w.partner.as_mut().map(nation).transpose()?;
        }
        let c = &mut self.city;
        c.foe.as_mut().map(nation).transpose()?;
        c.colonies.iter_mut().try_for_each(nation)?;
        self.fortunes.blockade.as_mut().and_then(|b| b.nation.as_mut()).map(nation).transpose()?;
        c.campaigns.iter_mut().try_for_each(|x| nation(&mut x.nation))?;
        c.companies.iter_mut().filter_map(|x| x.guests.as_mut()).try_for_each(|g| nation(&mut g.0))?;
        let venture = |n: &mut u8| -> Result<(), String> {
            *n = find(old.ventures.get(*n as usize), &now.ventures)? as u8;
            Ok(())
        };
        c.voyages.iter_mut().try_for_each(|v| venture(&mut v.venture))?;
        c.explored.iter_mut().try_for_each(venture)?;
        // Nations that were not known then are as they are at the start.
        let at = |id: &String| old.partners.iter().position(|p| p == id);
        let (relations, routes) = City::strangers(defs, &self.scenario);
        let known = |id: &String| at(id).and_then(|i| c.relations.get(i).cloned());
        c.relations = now.partners.iter().zip(relations).map(|(id, r)| known(id).unwrap_or(r)).collect();
        let known = |id: &String| at(id).and_then(|i| c.routes.get(i).cloned());
        c.routes = now.partners.iter().zip(routes).map(|(id, r)| known(id).unwrap_or(r)).collect();
        Ok(())
    }
}

/// A list with one entry for each good, god and so on. If it has grown since the
/// save was made, the new entries are empty.
pub mod list {
    use serde::de::{Deserialize, Deserializer, SeqAccess, Visitor};
    use serde::ser::{Serialize, SerializeTuple, Serializer};

    pub fn serialize<S: Serializer, T: Serialize, const N: usize>(list: &[T; N], s: S) -> Result<S::Ok, S::Error> {
        let mut t = s.serialize_tuple(N)?;
        list.iter().try_for_each(|x| t.serialize_element(x))?;
        t.end()
    }
    pub fn deserialize<'de, D, T, const N: usize>(d: D) -> Result<[T; N], D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de> + Default + Copy,
    {
        struct Fill<T, const N: usize>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de> + Default + Copy, const N: usize> Visitor<'de> for Fill<T, N> {
            type Value = [T; N];
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "at most {N} entries") // words: skip
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<[T; N], A::Error> {
                let mut out = [T::default(); N];
                for x in &mut out {
                    let Some(v) = seq.next_element()? else { break };
                    *x = v;
                }
                Ok(out)
            }
        }
        d.deserialize_tuple(if OLD.get() { then(N) } else { N }, Fill(std::marker::PhantomData))
    }
    /// How long a list was when saves held numbers alone, which do not say it.
    fn then(now: usize) -> usize {
        match now {
            crate::Good::N => 20,
            crate::MoodCause::N => crate::MoodCause::Trouble as usize,
            _ => now,
        }
    }
    /// A field that came later, in the middle of a struct.
    pub fn later<'de, D: Deserializer<'de>, T: Deserialize<'de> + Default>(d: D) -> Result<T, D::Error> {
        if OLD.get() { Ok(T::default()) } else { T::deserialize(d) }
    }
    thread_local! { static OLD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }
    /// Read something from the time when saves held numbers alone.
    pub fn of_old<T>(read: impl FnOnce() -> T) -> T {
        OLD.set(true);
        let out = read();
        OLD.set(false);
        out
    }
}
