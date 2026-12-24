//! Plays cues, background sounds and music through the sound card. The sounds
//! themselves are made by the `synth` crate.
use kira::sound::FromFileError;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Tween};
use std::io::Cursor;
use std::time::Duration;
use ui::{Ambience, Cue};

macro_rules! ogg {
    ($n:literal) => {
        include_bytes!(concat!("../../../assets/audio/", $n, ".ogg")).as_slice()
    };
}
/// In the order of `Ambience::music`.
const MUSIC: [&[u8]; 8] = [
    ogg!("music_menu"),
    ogg!("music_calm"),
    ogg!("music_lively"),
    ogg!("music_uneasy"),
    ogg!("music_still"),
    ogg!("music_rains"),
    ogg!("music_incense"),
    ogg!("music_war"),
];
const BACK: [&[u8]; 4] = [ogg!("sea"), ogg!("town"), ogg!("birds"), ogg!("rain")];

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
    }
}

/// Loudness 0 to 1 as decibels.
fn db(v: f32) -> Decibels {
    if v <= 0.001 { Decibels::SILENCE } else { Decibels(20.0 * v.log10()) }
}
fn slow(seconds: f32) -> Tween {
    Tween { duration: Duration::from_secs_f32(seconds), ..Default::default() }
}

pub struct Player {
    m: AudioManager,
    cues: Vec<(Cue, StaticSoundData)>,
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
            let s = StaticSoundData::from_cursor(Cursor::new(b)).map_err(|e| e.to_string())?;
            back.push((m.play(s.loop_region(..).volume(Decibels::SILENCE)).map_err(|e| e.to_string())?, 0.0));
        }
        Ok(Player { m, cues: vec![], back, music: None, since: 0 })
    }

    /// Once a frame. `music` and `sound` are the player's settings, 0 to 10.
    pub fn update(&mut self, cues: &[Cue], a: Ambience, music: i32, sound: i32) {
        // Loudness is heard as a ratio, so a square feels even.
        let level = |v: i32| (v as f32 / 10.0).powi(2);
        for c in cues {
            if !self.cues.iter().any(|x| x.0 == *c)
                && let Ok(d) = StaticSoundData::from_cursor(Cursor::new(file(*c)))
            {
                self.cues.push((*c, d));
            }
            if let Some((_, d)) = self.cues.iter().find(|x| x.0 == *c) {
                let _ = self.m.play(d.clone().volume(db(level(sound))));
            }
        }
        for ((h, now), want) in self.back.iter_mut().zip([a.sea, a.town, a.birds, a.rain]) {
            let want = want * level(sound) * 0.8;
            if (want - *now).abs() > 0.01 || (want == 0.0) != (*now == 0.0) {
                h.set_volume(db(want), slow(0.8));
                *now = want;
            }
        }
        self.since = self.since.saturating_add(1);
        let volume = level(music) * 0.9;
        let changed = self.music.as_ref().is_none_or(|m| m.0 != a.music);
        // The menu and an attack change the music at once; moods wait a while.
        let menu = a.music == 0 || a.music == 7 || self.music.as_ref().is_none_or(|m| m.0 == 0);
        if changed && (menu || self.since > 60 * 45) {
            if let Some((_, mut old, _)) = self.music.take() {
                old.stop(slow(3.0));
            }
            if let Ok(d) = StreamingSoundData::from_cursor(Cursor::new(MUSIC[a.music]))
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
        use Cue::*;
        for c in [Click, Road, Build, Clear, Deny, Coin, Fire, Crash, Ship, News, Horn, Bell, Won, Lost] {
            let d = StaticSoundData::from_cursor(Cursor::new(file(c))).unwrap();
            assert!((0.05..6.0).contains(&d.duration().as_secs_f32()), "{c:?}");
        }
        for m in MUSIC.iter().chain(&BACK) {
            assert!(StreamingSoundData::from_cursor(Cursor::new(*m)).unwrap().duration().as_secs_f32() > 10.0);
        }
    }
}
