//! Plays cues, background sounds and music through the sound card. The sounds
//! themselves are made by the `synth` crate.
use kira::sound::FromFileError;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Panning, Tween};
use sim::Noise;
use std::io::Cursor;
use std::time::Duration;
use ui::{Ambience, Cue, Heard, save::Settings};

macro_rules! ogg {
    ($n:literal) => {
        shelf::asset!("audio/", $n, ".ogg")
    };
}
/// Sounds by number, each fetched when it is wanted.
macro_rules! oggs {
    ($($n:literal)+) => { [$(|| ogg!($n)),+] };
}
type Fetch = fn() -> &'static [u8];
/// In the order of `Ambience::music`.
#[rustfmt::skip]
const MUSIC: [Fetch; 13] = oggs!(
    "music_menu"
    "music_calm"
    "music_lively"
    "music_uneasy"
    "music_still"
    "music_rains"
    "music_incense"
    "music_war"
    "music_orchard"
    "music_caravan"
    "music_feast"
    "music_elders"
    "music_voyage"
);
const BACK: [Fetch; 5] = oggs!("sea" "town" "birds" "rain" "wind");
const CUES: [Cue; 15] = {
    use Cue::*;
    [Click, Road, Build, Clear, Deny, Coin, Fire, Crash, Ship, News, Horn, Bell, Won, Lost, Roar]
};

/// Read every sound. Says whether a copy of the game is whole, without playing any.
pub fn check() -> Result<(), String> {
    let some = CUES.into_iter().map(file).chain(Noise::ALL.iter().map(|n| place(*n)));
    let all = some.chain(MUSIC.iter().chain(&BACK).map(|fetch| fetch()));
    let odd = all.filter(|f| !f.starts_with(b"OggS")).count();
    if odd == 0 { Ok(()) } else { Err(format!("{odd} sounds are not Ogg files")) }
}

fn file(c: Cue) -> &'static [u8] {
    match c {
        Cue::Click => ogg!("click"),
        Cue::Road => ogg!("road"),
        Cue::Build => ogg!("build"),
        Cue::Clear => ogg!("clear"),
        Cue::Deny => ogg!("deny"),
        Cue::Coin => ogg!("coin"),
        Cue::Fire => ogg!("fire"),
        Cue::Crash => ogg!("crash"),
        Cue::Ship => ogg!("ship"),
        Cue::News => ogg!("news"),
        Cue::Horn => ogg!("horn"),
        Cue::Bell => ogg!("bell"),
        Cue::Won => ogg!("won"),
        Cue::Lost => ogg!("lost"),
        Cue::Roar => ogg!("at_roar"),
    }
}

fn place(n: Noise) -> &'static [u8] {
    match n {
        Noise::Hammer => ogg!("at_hammer"),
        Noise::Furnace => ogg!("at_furnace"),
        Noise::Strike => ogg!("at_strike"),
        Noise::Pick => ogg!("at_pick"),
        Noise::Chisel => ogg!("at_chisel"),
        Noise::Axe => ogg!("at_axe"),
        Noise::Saw => ogg!("at_saw"),
        Noise::Loom => ogg!("at_loom"),
        Noise::Wheel => ogg!("at_wheel"),
        Noise::Press => ogg!("at_press"),
        Noise::Splash => ogg!("at_splash"),
        Noise::Pour => ogg!("at_pour"),
        Noise::Dig => ogg!("at_dig"),
        Noise::Rustle => ogg!("at_rustle"),
        Noise::Jars => ogg!("at_jars"),
        Noise::Mortar => ogg!("at_mortar"),
        Noise::Oars => ogg!("at_oars"),
        Noise::Cart => ogg!("at_cart"),
        Noise::March => ogg!("at_march"),
        Noise::Clash => ogg!("at_clash"),
        Noise::Crackle => ogg!("at_crackle"),
        Noise::Thunder => ogg!("at_thunder"),
        Noise::Man => ogg!("at_man"),
        Noise::ManCross => ogg!("at_man_cross"),
        Noise::Woman => ogg!("at_woman"),
        Noise::WomanCross => ogg!("at_woman_cross"),
        Noise::Child => ogg!("at_child"),
        Noise::Market => ogg!("at_market"),
        Noise::Pupils => ogg!("at_pupils"),
        Noise::Cheer => ogg!("at_cheer"),
        Noise::Chant => ogg!("at_chant"),
        Noise::Strings => ogg!("at_strings"),
        Noise::Goats => ogg!("at_goats"),
        Noise::Sheep => ogg!("at_sheep"),
        Noise::Donkey => ogg!("at_donkey"),
        Noise::Dog => ogg!("at_dog"),
        Noise::Gulls => ogg!("at_gulls"),
        Noise::Roar => ogg!("at_roar"),
        Noise::Hiss => ogg!("at_hiss"),
    }
}

/// Loudness 0 to 1 as decibels.
fn db(v: f32) -> Decibels {
    if v <= 0.001 { Decibels::SILENCE } else { Decibels(20.0 * v.log10()) }
}
fn slow(seconds: f32) -> Tween {
    Tween { duration: Duration::from_secs_f32(seconds), ..Default::default() }
}

/// The sound of `key`, unpacked when it is first wanted.
fn known<K: Copy + PartialEq>(
    list: &mut Vec<(K, StaticSoundData)>,
    key: K,
    file: fn(K) -> &'static [u8],
) -> Option<StaticSoundData> {
    if let Some((_, d)) = list.iter().find(|x| x.0 == key) {
        return Some(d.clone());
    }
    let d = StaticSoundData::from_cursor(Cursor::new(file(key))).ok()?;
    list.push((key, d.clone()));
    Some(d)
}

pub struct Player {
    m: AudioManager,
    cues: Vec<(Cue, StaticSoundData)>,
    places: Vec<(Noise, StaticSoundData)>,
    back: Vec<(StaticSoundHandle, f32)>,
    music: Option<(usize, StreamingSoundHandle<FromFileError>, f32)>,
    /// Frames since the piece last changed, so that moods do not flap.
    since: u32,
}

impl Player {
    pub fn new() -> Result<Player, String> {
        let mut m = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).map_err(|e| e.to_string())?;
        let mut back = vec![];
        for b in BACK {
            let s = StaticSoundData::from_cursor(Cursor::new(b())).map_err(|e| e.to_string())?;
            back.push((m.play(s.loop_region(..).volume(Decibels::SILENCE)).map_err(|e| e.to_string())?, 0.0));
        }
        Ok(Player { m, cues: vec![], places: vec![], back, music: None, since: 0 })
    }

    /// Once a frame, with what happened since the last and the player's settings.
    pub fn update(&mut self, cues: &[Cue], heard: &[Heard], a: Ambience, s: &Settings) {
        // Loudness is heard as a ratio, so a square feels even.
        let level = |v: i32| (v as f32 / 10.0).powi(2);
        for c in cues {
            if let Some(d) = known(&mut self.cues, *c, file) {
                let _ = self.m.play(d.volume(db(level(s.sound))));
            }
        }
        for h in heard.iter().filter(|_| s.city > 0) {
            if let Some(d) = known(&mut self.places, h.noise, place) {
                let d = d.volume(db(h.gain * level(s.city))).panning(Panning(h.pan)).playback_rate(h.rate as f64);
                let _ = self.m.play(d);
            }
        }
        for ((h, now), want) in self.back.iter_mut().zip([a.sea, a.town, a.birds, a.rain, a.wind]) {
            let want = want * level(s.city) * 0.8;
            if (want - *now).abs() > 0.01 || (want == 0.0) != (*now == 0.0) {
                h.set_volume(db(want), slow(0.8));
                *now = want;
            }
        }
        self.since = self.since.saturating_add(1);
        let volume = level(s.music) * 0.9;
        let changed = self.music.as_ref().is_none_or(|m| m.0 != a.music);
        // The menu and an attack change the music at once; moods wait a while.
        let menu = a.music == 0 || a.music == 7 || self.music.as_ref().is_none_or(|m| m.0 == 0);
        if changed && (menu || self.since > 60 * 45) {
            if let Some((_, mut old, _)) = self.music.take() {
                old.stop(slow(3.0));
            }
            if let Ok(d) = StreamingSoundData::from_cursor(Cursor::new(MUSIC[a.music]()))
                && let Ok(h) = self.m.play(d.loop_region(..).volume(db(volume)).fade_in_tween(slow(2.0)))
            {
                self.music = Some((a.music, h, volume));
            }
            self.since = 0;
        } else if let Some((_, h, now)) = &mut self.music
            && (volume - *now).abs() > 0.001
        {
            h.set_volume(db(volume), slow(0.2));
            *now = volume;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_decodes_and_loops_have_length() {
        assert_eq!(check(), Ok(()));
        for c in CUES {
            let d = StaticSoundData::from_cursor(Cursor::new(file(c))).unwrap();
            assert!((0.05..6.0).contains(&d.duration().as_secs_f32()), "{c:?}");
        }
        for n in Noise::ALL {
            let d = StaticSoundData::from_cursor(Cursor::new(place(*n))).unwrap();
            assert!((0.5..6.0).contains(&d.duration().as_secs_f32()), "{n:?}");
        }
        for m in MUSIC.iter().chain(&BACK) {
            assert!(StreamingSoundData::from_cursor(Cursor::new(m())).unwrap().duration().as_secs_f32() > 10.0);
        }
    }
}
