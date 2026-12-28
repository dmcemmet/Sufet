//! Save files, the player's profile, and where they are kept.
use crate::{Message, Swipe};
use serde::{Deserialize, Serialize};
use sim::{Defs, Level, Pos, World};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Storage given by the program around the game.
pub trait Host {
    fn list(&self) -> Vec<String>;
    fn read(&self, name: &str) -> Option<Vec<u8>>;
    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), String>;
    fn delete(&mut self, name: &str);
    /// The language of the player's computer, for the first run.
    fn language(&self) -> words::Lang {
        words::Lang::English
    }
}

/// Files in one directory. Writes go to a temporary file first, so that a crash
/// never leaves half a save.
pub struct Folder(pub PathBuf);
impl Host for Folder {
    fn language(&self) -> words::Lang {
        sys_locale::get_locale().and_then(|l| words::Lang::from_code(&l)).unwrap_or_default()
    }
    fn list(&self) -> Vec<String> {
        let mut v: Vec<(std::time::SystemTime, String)> = std::fs::read_dir(&self.0)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.file_name().into_string().ok()?)))
            .collect();
        v.sort_by(|a, b| b.cmp(a));
        v.into_iter().map(|f| f.1).collect()
    }
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.0.join(name)).ok()
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let put = || -> std::io::Result<()> {
            let part = self.0.join(format!("{name}.part"));
            std::fs::create_dir_all(part.parent().unwrap_or(&self.0))?;
            std::fs::write(&part, bytes)?;
            std::fs::rename(part, self.0.join(name))
        };
        put().map_err(|e| e.to_string())
    }
    fn delete(&mut self, name: &str) {
        let _ = std::fs::remove_file(self.0.join(name));
    }
}

/// What the load screen shows without unpacking the city.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Meta {
    pub city: String,
    pub scenario: String,
    pub date: String,
    pub people: i32,
    pub money: i32,
    pub campaign: bool,
    /// Places on the map to come back to.
    pub places: [Option<Pos>; 3],
    /// The latest news, oldest first.
    #[serde(default)]
    pub news: Vec<Message>,
}
/// The same as it was before its fields had names. It is read by position, so
/// this list never changes.
#[derive(Deserialize)]
struct MetaV5 {
    city: String,
    scenario: String,
    date: String,
    people: i32,
    money: i32,
    campaign: bool,
    places: [Option<Pos>; 3],
}
impl From<MetaV5> for Meta {
    fn from(o: MetaV5) -> Meta {
        let MetaV5 { city, scenario, date, people, money, campaign, places } = o;
        Meta { city, scenario, date, people, money, campaign, places, news: vec![] }
    }
}
/// How much news goes into a save. Older news is let go.
const NEWS: usize = 200;

const MAGIC: &[u8; 8] = b"SUFET\x00\x00\x06";
/// The last form in which the city's fields had no names.
const OLDER: &[u8; 8] = b"SUFET\x00\x00\x05";

pub fn pack(defs: &Defs, w: &World, campaign: bool, places: [Option<Pos>; 3], news: &[Message]) -> Vec<u8> {
    let meta = Meta {
        city: w.city.name.clone(),
        scenario: w.scenario.id.clone(),
        date: crate::date_text(w),
        people: w.city.people,
        money: w.city.money,
        campaign,
        places,
        news: news[news.len().saturating_sub(NEWS)..].to_vec(),
    };
    let head = rmp_serde::to_vec_named(&meta).expect("plain data");
    let mut out = MAGIC.to_vec();
    out.extend((head.len() as u32).to_le_bytes());
    out.extend(head);
    out.extend(zstd::encode_all(w.save(defs).as_slice(), 6).expect("in memory"));
    out
}
fn split(bytes: &[u8]) -> Result<(Meta, &[u8]), String> {
    let older = bytes.strip_prefix(OLDER);
    let rest = older.or(bytes.strip_prefix(MAGIC)).ok_or("This is not a save from this version of the game.")?;
    let bad = "The file is damaged.";
    let (n, rest) = rest.split_at_checked(4).ok_or(bad)?;
    let n = u32::from_le_bytes(n.try_into().unwrap()) as usize;
    let (head, body) = rest.split_at_checked(n).ok_or(bad)?;
    let meta = if older.is_some() {
        postcard::from_bytes::<MetaV5>(head).ok().map(Meta::from)
    } else {
        rmp_serde::from_slice(head).ok()
    };
    Ok((meta.ok_or(bad)?, body))
}
pub fn meta(bytes: &[u8]) -> Result<Meta, String> {
    split(bytes).map(|s| s.0)
}
pub fn unpack(defs: &Defs, bytes: &[u8]) -> Result<(Meta, World), String> {
    let (meta, body) = split(bytes)?;
    let raw = zstd::decode_all(body).map_err(|_| "The file is damaged.")?;
    Ok((meta, World::load(defs, &raw).map_err(|_| "The file is damaged.")?))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 0 chooses by the size of the screen.
    pub scale: i32,
    pub music: i32,
    pub sound: i32,
    /// Work, voices, sea and birds.
    pub city: i32,
    pub edge_scroll: bool,
    pub fullscreen: bool,
    pub autosave: bool,
    pub language: words::Lang,
    /// What two fingers on a touchpad, or the wheel, do.
    pub swipe: Swipe,
    /// The level at which new cities begin.
    pub level: Level,
    /// Views in blue and orange instead of green and red.
    pub safe_colours: bool,
    /// Clouds, birds and evening light.
    pub light: bool,
    /// The living city is drawn half as often.
    pub thrift: bool,
    /// The touchpads of a Steam Deck tick under the thumbs.
    pub ticks: bool,
    /// The left touchpad has the pointer and the right one the land.
    pub swap_pads: bool,
    /// The touchpad takes the pointer over the whole screen, not only over the land.
    pub free_pointer: bool,
    /// How far the touchpads take the pointer and the view, and how fast the sticks do,
    /// from 0 to 10. See `Settings::pace`.
    pub pad_pointer: i32,
    pub pad_view: i32,
    pub stick_pointer: i32,
    pub stick_view: i32,
    /// A controller shakes at important news.
    pub alerts: bool,
    /// Look for a newer version when the game starts.
    pub updates: bool,
    /// Orders with another key than the usual one.
    pub keys: BTreeMap<String, String>,
}
impl Settings {
    /// What a sensitivity makes of a speed: 5 leaves it, three steps halve or double it.
    pub fn pace(steps: i32) -> f32 {
        ((steps.clamp(0, 10) - 5) as f32 / 3.0).exp2()
    }
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            scale: 0,
            music: 6,
            sound: 8,
            city: 7,
            edge_scroll: false,
            fullscreen: false,
            autosave: true,
            language: words::Lang::English,
            swipe: Swipe::Auto,
            level: Level::Fair,
            safe_colours: false,
            light: true,
            thrift: false,
            ticks: true,
            swap_pads: false,
            free_pointer: false,
            pad_pointer: 5,
            pad_view: 5,
            stick_pointer: 5,
            stick_view: 5,
            alerts: true,
            updates: true,
            keys: BTreeMap::new(),
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// Missions won.
    pub done: BTreeSet<String>,
    pub settings: Settings,
    /// The best score in each mission.
    pub best: BTreeMap<String, i32>,
    /// How each city won remembers its founder, 0 to 100.
    pub regard: BTreeMap<String, i32>,
}
/// A profile from before its fields had names. It is read by position, so this
/// list never changes, whatever `Settings` gains.
#[derive(Serialize, Deserialize)]
struct Unnamed {
    done: BTreeSet<String>,
    scale: i32,
    music: i32,
    sound: i32,
    edge_scroll: bool,
    fullscreen: bool,
    autosave: bool,
    language: words::Lang,
    swipe: Swipe,
    level: Level,
    best: BTreeMap<String, i32>,
    regard: BTreeMap<String, i32>,
}
impl From<Unnamed> for Profile {
    fn from(o: Unnamed) -> Profile {
        let settings = Settings {
            scale: o.scale,
            music: o.music,
            sound: o.sound,
            edge_scroll: o.edge_scroll,
            fullscreen: o.fullscreen,
            autosave: o.autosave,
            language: o.language,
            swipe: o.swipe,
            level: o.level,
            ..Settings::default()
        };
        Profile { done: o.done, settings, best: o.best, regard: o.regard }
    }
}
impl Profile {
    pub fn write(&self) -> Vec<u8> {
        [NAMED, &rmp_serde::to_vec_named(self).expect("plain data")].concat()
    }
    pub fn read(bytes: &[u8]) -> Option<Profile> {
        if let Some(body) = bytes.strip_prefix(NAMED) {
            return rmp_serde::from_slice(body).ok();
        }
        // Older profiles end sooner: first came the language, then the touchpad,
        // the level and two empty lists.
        let since = [Swipe::Auto as u8, Level::Fair as u8, 0, 0];
        let older = [&[][..], &since, &[&[words::Lang::English as u8], &since[..]].concat()];
        older.iter().find_map(|end| postcard::from_bytes::<Unnamed>(&[bytes, end].concat()).ok()).map(Profile::from)
    }
    /// Remember a city that has been won.
    pub fn won(&mut self, defs: &Defs, w: &World) {
        let id = &w.scenario.id;
        self.done.insert(id.clone());
        let best = self.best.entry(id.clone()).or_default();
        *best = w.total_score(defs).max(*best);
        self.regard.insert(id.clone(), (55 + w.city.mood / 2).clamp(35, 90));
    }
    /// Cities founded in earlier missions are on the map of later ones.
    pub fn bequeath(&self, defs: &Defs, w: &mut World) {
        let bonds = [
            ("kition", "kition", &["carthage", "gadir", "tyre_siege", "sidon"][..]),
            ("carthage", "qart", &["tyre_siege", "sidon"]),
            ("gadir", "gadir", &["tyre_siege", "sidon", "carthage_war"]),
        ];
        for (won, colony, heirs) in bonds {
            if self.done.contains(won) && heirs.contains(&w.scenario.id.as_str()) {
                w.inherit(defs, colony, self.regard.get(won).copied().unwrap_or(60));
            }
        }
    }
}
pub const PROFILE: &str = "profile";
/// Begins a profile whose fields have names.
const NAMED: &[u8] = b"sufet profile\n";
pub const AUTOSAVE: &str = "Autosave";
