//! Pictures and clicks: the real game, drawn in memory.
//!
//! `{"shot":"out/a.png","size":[1280,720],"at":[36,36],"zoom":1,...}` draws the
//! city of this session. `{"ui":"press","key":"treasury"}` works the interface.
use crate::{Failure, Session, bad};
use scene::{Camera, Overlay};
use serde_json::{Value, json};
use sim::{Pos, pos};
use ui::{Button, Game, Hand, Input, Screen};

fn input_name(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_string)
}

impl Session {
    pub fn game(&mut self) -> &mut Game {
        if self.game.is_none() {
            let assets = std::sync::Arc::new(scene::Assets::load());
            let host = Box::new(proof::Memory::default());
            let mut g = match self.pack.clone() {
                Some(p) => Game::of(p, self.world.clone(), assets, host),
                None => Game::new(assets, host).expect("the data files are valid"),
            };
            g.weather = false;
            g.enter(self.world.clone());
            g.speed = 0;
            self.game = Some(g);
        }
        self.game.as_mut().unwrap()
    }

    /// Lines that need eyes or hands. The session's city is lent to the game
    /// for the length of the line, then taken back.
    pub(crate) fn look(&mut self, v: &Value) -> Result<Option<Value>, Failure> {
        if v.get("shot").is_none() && v.get("ui").is_none() {
            return Ok(None);
        }
        let world = self.world.clone();
        let g = self.game();
        // In the menus there is no city on the table.
        let lent = g.world.is_some();
        if lent {
            g.world = Some(world);
        }
        let r = if v.get("shot").is_some() { shot(g, v) } else { touch(g, v) };
        if let Some(w) = &self.game.as_ref().unwrap().world {
            self.world = w.clone();
        }
        r.map(Some)
    }
}

fn shot(g: &mut Game, v: &Value) -> Result<Value, Failure> {
    let path = input_name(v, "shot").ok_or_else(|| bad("shot needs a file name"))?;
    let at = |k: &str| v.get(k).and_then(|p| serde_json::from_value::<Pos>(p.clone()).ok());
    if let Some(s) = at("size") {
        g.input(Input::Resize(s.x as i32, s.y as i32));
    }
    if let Some(z) = v.get("zoom").and_then(Value::as_u64) {
        g.cam.zoom = z.min(2) as usize;
    }
    if let Some(p) = at("at") {
        g.cam = Camera::at(p, g.cam.zoom);
    }
    if let Some(o) = input_name(v, "overlay") {
        g.overlay = Overlay::ALL
            .into_iter()
            .find(|x| x.label().eq_ignore_ascii_case(&o) || format!("{x:?}").eq_ignore_ascii_case(&o))
            .ok_or_else(|| bad(format!("no overlay '{o}'")))?;
    }
    if let Some(p) = at("select") {
        g.selected = g.world.as_ref().and_then(|w| w.map.building_at(p));
    }
    if let Some(t) = v.get("time").and_then(Value::as_f64) {
        g.time = t as f32;
    }
    if let Some(d) = v.get("deck").and_then(Value::as_bool) {
        g.deck = d;
    }
    if let Some(w) = v.get("weather").and_then(Value::as_bool) {
        g.weather = w;
    }
    // Controls answer to where they were last drawn, so draw twice.
    g.draw();
    let list = g.draw();
    let px = if v.get("bare").is_some() {
        // The city alone, without the interface.
        let marks = Default::default();
        let mut l = scene::DrawList::new(list.size.0, list.size.1);
        let w = g.world.as_ref().ok_or_else(|| bad("no city to show"))?;
        let view = scene::View {
            world: w,
            defs: &g.defs,
            cam: g.cam,
            overlay: g.overlay,
            time: g.time,
            between: 0.0,
            marks: &marks,
            weather: g.weather,
            safe: false,
            light: true,
        };
        view.draw(&mut l, &g.assets);
        raster::render(&g.assets.pages, &l)
    } else {
        raster::render(&g.assets.pages, &list)
    };
    if let Some(d) = std::path::Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let (w, h) = (list.size.0 as u32, list.size.1 as u32);
    image::save_buffer(&path, &px, w, h, image::ExtendedColorType::Rgba8).map_err(|e| bad(format!("{path}: {e}")))?;
    Ok(json!({"shot": path, "size": [w, h], "quads": list.quads.len()}))
}

fn touch(g: &mut Game, v: &Value) -> Result<Value, Failure> {
    let kind = input_name(v, "ui").unwrap_or_default();
    let key = input_name(v, "key").unwrap_or_default();
    let point = |k: &str| v.get(k).and_then(|p| serde_json::from_value::<Pos>(p.clone()).ok());
    g.draw();
    match kind.as_str() {
        "press" => {
            if !proof::press(g, &key) {
                return Err(Failure { code: 1, message: format!("no control '{key}' on screen") });
            }
        }
        "key" => {
            g.input(Input::Key(key.clone(), true));
            g.input(Input::Key(key.clone(), false));
        }
        "move" | "click" | "drag" => {
            // `at` and `to` are pixels; `tile` and `to_tile` are places on the map.
            let size = g.size();
            let spot = |g: &Game, px: &str, tile: &str| -> Option<Pos> {
                point(px).or_else(|| {
                    let t = point(tile)?;
                    let (x, y) = g.cam.project(size, t.x as f32 + 0.5, t.y as f32 + 0.5);
                    Some(pos(x as i16, y as i16))
                })
            };
            let a = spot(g, "at", "tile").ok_or_else(|| bad("needs 'at' or 'tile'"))?;
            g.input(Input::Move(a.x as i32, a.y as i32));
            if kind != "move" {
                g.draw();
                g.input(Input::Down(Button::Left));
                if let Some(b) = spot(g, "to", "to_tile") {
                    g.input(Input::Move(b.x as i32, b.y as i32));
                    g.draw();
                }
                if v.get("hold").is_none() {
                    g.input(Input::Up(Button::Left));
                }
            }
        }
        "pad" => {
            let find = |b: &ui::PadButton| format!("{b:?}").eq_ignore_ascii_case(&key);
            let b = ui::PadButton::ALL.into_iter().find(find);
            let b = b.ok_or_else(|| bad(format!("no button '{key}'; there are {:?}", ui::PadButton::ALL)))?;
            g.input(Input::Pad(b, true));
            g.draw();
            if v.get("hold").is_none() {
                g.input(Input::Pad(b, false));
            }
        }
        "stick" => {
            let of = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
            let which = if key == "right" { ui::Stick::Right } else { ui::Stick::Left };
            g.input(Input::Stick(which, of("x"), of("y")));
        }
        // A touchpad of a Deck, the left one unless "key" is "right": [[x, y], …], each a
        // picture later. With "click" it is pressed at the end.
        "thumb" => {
            let path: Vec<(f32, f32)> =
                v.get("path").and_then(|p| serde_json::from_value(p.clone()).ok()).unwrap_or_default();
            if path.is_empty() {
                return Err(bad("needs 'path': a list of places [x, y] from -1 to 1"));
            }
            let hand = if v.get("key").and_then(Value::as_str) == Some("right") { Hand::Right } else { Hand::Left };
            let click = v.get("click").and_then(Value::as_bool) == Some(true);
            for at in path.into_iter().map(Some).chain([None]) {
                if at.is_none() && click {
                    for down in [true, false] {
                        g.input(Input::Squeeze(hand, down));
                        g.update(0.033);
                        g.draw();
                    }
                }
                g.input(Input::Thumb(hand, at));
                g.update(0.033);
                g.draw();
            }
        }
        // A newer version of the game is said to be out.
        "version" => {
            g.updates = true;
            g.updated(ui::Update::Ready(v.get("text").and_then(Value::as_str).unwrap_or("9.0.0").into()));
            g.update(0.05);
        }
        // One finger or more, each along its own points: [[[x, y], [x, y]], …].
        "touch" => {
            let paths: Vec<Vec<[i32; 2]>> =
                v.get("fingers").and_then(|f| serde_json::from_value(f.clone()).ok()).unwrap_or_default();
            if paths.iter().any(Vec::is_empty) || paths.is_empty() {
                return Err(bad("needs 'fingers': for each a list of points [x, y]"));
            }
            for step in 0..paths.iter().map(Vec::len).max().unwrap_or(0) {
                for (i, [x, y]) in paths.iter().enumerate().filter_map(|(i, p)| Some((i, *p.get(step)?))) {
                    let what = if step == 0 { ui::Finger::Down } else { ui::Finger::Move };
                    g.input(Input::Touch(i as u64, x, y, what));
                }
                g.draw();
            }
            let rest = v.get("seconds").and_then(Value::as_f64).unwrap_or(0.0);
            (0..(rest * 20.0) as usize).for_each(|_| g.update(0.05));
            if v.get("hold").is_none() {
                for (i, p) in paths.iter().enumerate() {
                    let [x, y] = p[p.len() - 1];
                    g.input(Input::Touch(i as u64, x, y, ui::Finger::Up));
                }
            }
        }
        "text" => g.input(Input::Text(key.clone())),
        "wait" => {
            let s = v.get("seconds").and_then(Value::as_f64).unwrap_or(1.0);
            (0..(s * 20.0) as usize).for_each(|_| g.update(0.05));
        }
        "keys" => {
            let mut k: Vec<&str> = g.hits.iter().map(|h| h.key.as_str()).filter(|k| !k.is_empty()).collect();
            k.dedup();
            return Ok(json!({"keys": k}));
        }
        _ => {
            return Err(bad(
                "ui must be press, key, text, move, click, drag, touch, pad, stick, thumb, version, wait or keys",
            ));
        }
    }
    g.draw();
    let screen = match g.screen {
        Screen::Menu => "menu",
        Screen::Voyages => "voyages",
        Screen::Chart => "chart",
        Screen::Free => "free",
        Screen::Briefing => "briefing",
        Screen::City => "city",
        Screen::Maps => "maps",
        Screen::Atelier => "editor",
    };
    Ok(json!({"screen": screen, "note": g.note.as_ref().map(|n| n.0.clone())}))
}
