//! Save files, the player's profile, and where they are kept.
use serde::{Deserialize, Serialize};
use sim::{Defs, World};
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

#[derive(Default)]
pub struct Memory(pub BTreeMap<String, Vec<u8>>);
impl Host for Memory {
    fn list(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        self.0.get(name).cloned()
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        self.0.insert(name.into(), bytes.into());
        Ok(())
    }
    fn delete(&mut self, name: &str) {
        self.0.remove(name);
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
            std::fs::create_dir_all(&self.0)?;
            let part = self.0.join(format!("{name}.part"));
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
}

const MAGIC: &[u8; 8] = b"SUFET\x00\x00\x03";

pub fn pack(w: &World, campaign: bool) -> Vec<u8> {
    let meta = Meta {
        city: w.city.name.clone(),
        scenario: w.scenario.id.clone(),
        date: crate::date_text(w),
        people: w.city.people,
        money: w.city.money,
        campaign,
    };
    let head = postcard::to_stdvec(&meta).expect("plain data");
    let mut out = MAGIC.to_vec();
    out.extend((head.len() as u32).to_le_bytes());
    out.extend(head);
    out.extend(zstd::encode_all(w.save().as_slice(), 6).expect("in memory"));
    out
}
fn split(bytes: &[u8]) -> Result<(Meta, &[u8]), String> {
    let rest = bytes.strip_prefix(MAGIC).ok_or("This is not a save from this version of the game.")?;
    let bad = "The file is damaged.";
    let (n, rest) = rest.split_at_checked(4).ok_or(bad)?;
    let n = u32::from_le_bytes(n.try_into().unwrap()) as usize;
    let (head, body) = rest.split_at_checked(n).ok_or(bad)?;
    Ok((postcard::from_bytes(head).map_err(|_| bad)?, body))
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
pub struct Settings {
    /// 0 chooses by the size of the screen.
    pub scale: i32,
    pub music: i32,
    pub sound: i32,
    pub edge_scroll: bool,
    pub fullscreen: bool,
    pub autosave: bool,
    /// Last, so that a profile from before it can still be read.
    pub language: words::Lang,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            scale: 0,
            music: 6,
            sound: 8,
            edge_scroll: false,
            fullscreen: false,
            autosave: true,
            language: words::Lang::English,
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Profile {
    /// Missions won.
    pub done: BTreeSet<String>,
    pub settings: Settings,
}
impl Profile {
    pub fn read(bytes: &[u8]) -> Option<Profile> {
        // Profiles from before there were languages lack the last byte.
        let old = || postcard::from_bytes(&[bytes, &[words::Lang::English as u8]].concat());
        postcard::from_bytes(bytes).or_else(|_| old()).ok()
    }
}
pub const PROFILE: &str = "profile";
pub const AUTOSAVE: &str = "Autosave";
