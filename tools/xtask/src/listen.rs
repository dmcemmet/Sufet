//! Records what a player would hear, without a sound card: the same sounds at
//! the same moments and levels as `audio` plays them.
use sim::{Noise, TICKS_PER_DAY, World, pos};
use std::collections::HashMap;
use std::sync::Arc;
use synth::{RATE, Sound};
use ui::{Game, Input};

const STEP: f32 = 0.05;
const BACK: [&str; 5] = ["sea", "town", "birds", "rain", "wind"];
/// As in `audio`.
const MUSIC: [&str; 13] = [
    "menu", "calm", "lively", "uneasy", "still", "rains", "incense", "war", "orchard", "caravan", "feast", "elders",
    "voyage",
];

fn make(name: &str) -> Sound {
    (synth::ALL.iter().find(|a| a.0 == name).unwrap_or_else(|| panic!("no sound {name}")).1)()
}
fn level(v: i32) -> f32 {
    (v as f32 / 10.0).powi(2)
}

pub struct Shot {
    pub file: Option<String>,
    pub at: (i16, i16),
    pub zoom: usize,
    pub seconds: f32,
    pub music: bool,
}

pub fn record(o: &Shot) -> Result<Sound, String> {
    let mut g = Game::new(Arc::new(scene::Assets::load()), Box::new(proof::Memory::default()))?;
    g.input(Input::Resize(1600, 900));
    let mut w = match &o.file {
        Some(f) => {
            let bytes = std::fs::read(f).map_err(|e| format!("{f}: {e}"))?;
            World::load(&g.defs, &bytes).map_err(|e| format!("{f}: {e:?}"))?
        }
        None => data::demo_town(&g.defs),
    };
    for _ in 0..10 * TICKS_PER_DAY {
        w.step(&g.defs);
    }
    w.events.clear();
    g.enter(w);
    g.cam = scene::Camera::at(pos(o.at.0, o.at.1), o.zoom);
    let s = g.profile.settings.clone();

    let mut out = Sound::silent(o.seconds);
    let mut known: HashMap<Noise, Sound> = HashMap::new();
    let mut back = vec![];
    for i in 0..(o.seconds / STEP) as usize {
        g.update(STEP);
        let a = g.ambience();
        back.push([a.sea, a.town, a.birds, a.rain, a.wind].map(|v| v * level(s.city) * 0.8));
        for h in std::mem::take(&mut g.heard) {
            println!("{:6.1} s  {:<12} loud {:.2} from {:+.2}", i as f32 * STEP, h.noise.label(), h.gain, h.pan);
            let v = known.entry(h.noise).or_insert_with(|| make(&format!("at_{}", h.noise.label())));
            let start = (i as f32 * STEP * RATE as f32) as usize;
            let gain = h.gain * level(s.city);
            for k in 0..(v.len() as f32 / h.rate) as usize {
                let (Some(l), from) = (out.l.get_mut(start + k), ((k as f32 * h.rate) as usize).min(v.len() - 1))
                else {
                    break;
                };
                *l += v.l[from] * gain * (1.0 - h.pan).min(1.0);
                out.r[start + k] += v.r[from] * gain * (1.0 + h.pan).min(1.0);
            }
        }
    }
    let mut lay = |v: &Sound, gain: &dyn Fn(usize) -> f32| {
        for i in 0..out.l.len() {
            let k = gain(i);
            out.l[i] += v.l[i % v.len()] * k;
            out.r[i] += v.r[i % v.len()] * k;
        }
    };
    for (n, name) in BACK.into_iter().enumerate() {
        let at = |i: usize| back[(i as f32 / RATE as f32 / STEP) as usize % back.len()][n];
        if back.iter().any(|b| b[n] > 0.0) {
            lay(&make(name), &at);
        }
    }
    if o.music {
        let piece = MUSIC[g.ambience().music];
        println!("music: {piece}");
        lay(&make(&format!("music_{piece}")), &|_| level(s.music) * 0.9);
    }
    Ok(out)
}
