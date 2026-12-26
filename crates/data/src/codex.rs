//! The codex: how the game works, building by building and rule by rule, and the
//! history behind the missions, the buildings and the gods.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Part {
    /// How one building works. The leaf has the building's id, and its name.
    #[default]
    Building,
    /// How something else works.
    Rule,
    People,
    Mission,
    City,
    God,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Leaf {
    /// A mission's leaf has the id of its scenario, and a building's that of the building.
    pub id: String,
    pub part: Part,
    /// Left out for a mission or a building, which has a name already.
    #[serde(default)]
    pub title: String,
    /// The buildings it speaks of.
    #[serde(default)]
    pub about: Vec<String>,
    /// The lines of the scene that is its picture. Without them it is the first
    /// building that the leaf speaks of, at work.
    #[serde(default)]
    pub scene: Vec<String>,
    /// How it works; for the history, what sources or finds say.
    pub known: String,
    /// What the game made up.
    #[serde(default)]
    pub ours: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Codex(pub Vec<Leaf>);

impl Codex {
    pub fn leaf(&self, id: &str) -> Option<&Leaf> {
        self.0.iter().find(|l| l.id == id)
    }
    /// The history of a kind of building. That of a god goes before the general one.
    pub fn on(&self, building: &str) -> Option<&Leaf> {
        let of = || self.0.iter().filter(|l| l.part != Part::Rule && l.about.iter().any(|b| b == building));
        of().find(|l| l.part == Part::God).or_else(|| of().next())
    }
    /// All that speak of a kind of building.
    pub fn about<'a>(&'a self, building: &'a str) -> impl Iterator<Item = &'a Leaf> {
        self.0.iter().filter(move |l| l.about.iter().any(|b| b == building))
    }
    /// What is wrong with it: names that nothing has, and leaves with nothing on them.
    pub(crate) fn problems(&self, scenario: impl Fn(&str) -> bool, building: impl Fn(&str) -> bool) -> Vec<String> {
        let mut bad = vec![];
        for (i, l) in self.0.iter().enumerate() {
            let named = match l.part {
                Part::Mission => Some(scenario(&l.id)),
                Part::Building => Some(building(&l.id)),
                _ => None,
            };
            if named == Some(false) || self.0[..i].iter().any(|o| o.id == l.id) {
                bad.push(format!("the codex has a leaf '{}' on something unknown, or has it twice", l.id));
            }
            if l.known.is_empty() || l.title.is_empty() != named.is_some() {
                bad.push(format!("the leaf '{}' lacks its text, or its title", l.id));
            }
            bad.extend(l.about.iter().filter(|b| !building(b)).map(|b| format!("the leaf '{}' is on '{b}'", l.id)));
        }
        bad
    }
}
