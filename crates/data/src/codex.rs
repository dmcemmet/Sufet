//! The codex: the history behind the missions, the buildings and the gods.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Part {
    #[default]
    People,
    Mission,
    City,
    God,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Leaf {
    /// A mission's leaf has the id of its scenario.
    pub id: String,
    pub part: Part,
    /// Left out for a mission, which has a name already.
    #[serde(default)]
    pub title: String,
    /// The buildings it speaks of. The first is its picture.
    #[serde(default)]
    pub about: Vec<String>,
    /// Another picture, by its name in the atlas.
    #[serde(default)]
    pub picture: String,
    /// What sources or finds say.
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
    /// The leaf on a kind of building. That on a god goes before the general one.
    pub fn on(&self, building: &str) -> Option<&Leaf> {
        let of = || self.0.iter().filter(|l| l.about.iter().any(|b| b == building));
        of().find(|l| l.part == Part::God).or_else(|| of().next())
    }
    /// What is wrong with it: names that nothing has, and leaves with nothing on them.
    pub(crate) fn problems(&self, scenario: impl Fn(&str) -> bool, building: impl Fn(&str) -> bool) -> Vec<String> {
        let mut bad = vec![];
        for (i, l) in self.0.iter().enumerate() {
            let mission = l.part == Part::Mission;
            if mission && !scenario(&l.id) || self.0[..i].iter().any(|o| o.id == l.id) {
                bad.push(format!("the codex has a leaf '{}' that is no mission, or is there twice", l.id));
            }
            if l.known.is_empty() || l.title.is_empty() != mission {
                bad.push(format!("the leaf '{}' lacks its text, or its title", l.id));
            }
            bad.extend(l.about.iter().filter(|b| !building(b)).map(|b| format!("the leaf '{}' is on '{b}'", l.id)));
        }
        bad
    }
}
