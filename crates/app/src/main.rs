//! The windowed game: hands input, time and sound between the system and `ui`.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod args;
mod crash;
mod deck;
mod host;
mod pads;
mod update;
use args::Args;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ui::{Button, Buzz, Finger, Game, Input, Trouble};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowId};

enum Painter {
    Gpu(Box<gpu::Gpu>, gpu::Screen),
    /// The window's surface, the pages to draw from, and the last picture.
    Soft(softbuffer::Surface<Arc<Window>, Arc<Window>>, Vec<Vec<u8>>, Vec<u8>),
}

struct App {
    args: Args,
    game: Game,
    /// The art, until the painter has it.
    pages: Vec<Vec<u8>>,
    /// Covered or minimised: the city lives on, but need not be drawn.
    hidden: bool,
    sound: Option<audio::Player>,
    window: Option<Arc<Window>>,
    painter: Option<Painter>,
    last: Instant,
    full: bool,
    pads: pads::Pads,
    keys: pads::Keys,
    thumb: deck::Thumb,
    updater: update::Updater,
    /// Start again when the window has closed: a newer version is in place.
    again: bool,
    /// Our window has the keyboard.
    ours: bool,
    /// The system's arrow is hidden, for a controller moves another.
    arrowless: bool,
    failed: Option<String>,
    /// The picture on the screen, so that the same is not painted twice.
    shown: Option<scene::DrawList>,
    /// We asked for the next picture ourselves.
    asked: bool,
}

impl App {
    fn painter(&mut self, window: &Arc<Window>) -> Result<Painter, String> {
        let s = window.inner_size();
        // A graphics card copies the pages, and then their 300 MB are let go.
        let pages = std::mem::take(&mut self.pages);
        if !self.args.software {
            match gpu::Gpu::window(window.clone(), s.width, s.height, &pages) {
                Ok((g, screen)) => {
                    eprintln!("Drawing with {}", g.name);
                    return Ok(Painter::Gpu(Box::new(g), screen));
                }
                Err(e) => eprintln!("No graphics card can be used ({e}); drawing with the processor."),
            }
        }
        let soft = || {
            let context = softbuffer::Context::new(window.clone())?;
            softbuffer::Surface::new(&context, window.clone())
        };
        soft().map(|s| Painter::Soft(s, pages, vec![])).map_err(|e| e.to_string())
    }

    /// A picture of the city alone, for the player to keep.
    fn snap(&mut self) {
        let list = self.game.picture();
        let px = match &mut self.painter {
            Some(Painter::Gpu(g, _)) => g.picture(&list),
            Some(Painter::Soft(_, pages, _)) => raster::render(pages, &list),
            None => return,
        };
        match host::png(&px, list.size) {
            Ok(file) => self.game.keep_picture(&file),
            Err(e) => eprintln!("No picture: {e}"),
        }
    }

    fn frame(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        // First the thumb, so that what Steam makes of it is known for that.
        self.thumb.poll(self.ours).into_iter().for_each(|i| self.game.input(i));
        self.pads.poll(self.ours).into_iter().for_each(|i| self.game.input(i));
        self.game.update((now - self.last).as_secs_f32());
        self.last = now;
        if std::mem::take(&mut self.game.snap) {
            self.snap();
        }
        // The system asks when it has lost what was on the screen.
        if !std::mem::take(&mut self.asked) {
            self.shown = None;
        }
        let list = (!self.hidden).then(|| self.game.draw());
        let new = list.filter(|l| self.shown.as_ref() != Some(l));
        let mut done = true;
        match (&mut self.painter, &new) {
            (_, None) => {}
            (Some(Painter::Gpu(g, screen)), Some(list)) => done = screen.show(g, list),
            (Some(Painter::Soft(s, pages, px)), Some(list)) => {
                raster::render_into(pages, list, px);
                let (w, h) = (list.size.0 as u32, list.size.1 as u32);
                if let (Some(w), Some(h)) = (w.try_into().ok(), h.try_into().ok())
                    && s.resize(w, h).is_ok()
                    && let Ok(mut b) = s.buffer_mut()
                {
                    for (d, c) in b.iter_mut().zip(px.chunks_exact(4)) {
                        *d = u32::from_be_bytes([0, c[0], c[1], c[2]]);
                    }
                    let _ = b.present();
                }
            }
            _ => {}
        }
        if new.is_some() {
            self.shown = new.filter(|_| done);
        }
        let (cues, heard) = (std::mem::take(&mut self.game.cues), std::mem::take(&mut self.game.heard));
        if let Some(p) = &mut self.sound {
            p.update(&cues, &heard, self.game.ambience(), &self.game.profile.settings);
        }
        for b in std::mem::take(&mut self.game.buzz) {
            match b {
                Buzz::Left => self.thumb.tick(deck::Side::Left),
                Buzz::Right => self.thumb.tick(deck::Side::Right),
                Buzz::News | Buzz::Alarm => self.pads.shake(b == Buzz::Alarm),
            }
        }
        let full = self.game.profile.settings.fullscreen;
        if full != self.full
            && let Some(w) = &self.window
        {
            self.full = full;
            w.set_fullscreen(full.then_some(Fullscreen::Borderless(None)));
        }
        self.keys.show(self.game.wants_keyboard());
        let hide = self.game.hides_pointer();
        if std::mem::replace(&mut self.arrowless, hide) != hide
            && let Some(w) = &self.window
        {
            w.set_cursor_visible(!hide);
        }
        let errand = self.game.errand.take();
        if self.updater.run(errand, |u| self.game.updated(u)) {
            (self.again, self.game.quit) = (true, true);
        }
        if self.game.quit {
            self.keys.show(None);
            el.exit();
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Sufet: Cities of the Purple Dye")
            .with_window_icon(host::icon())
            .with_inner_size(LogicalSize::new(1440, 900))
            .with_min_inner_size(LogicalSize::new(1024, 720));
        let made = el.create_window(attrs).map_err(|e| e.to_string()).and_then(|w| {
            let w = Arc::new(w);
            let p = self.painter(&w)?;
            Ok((w, p))
        });
        match made {
            Ok((w, p)) => {
                let s = w.inner_size();
                self.game.input(Input::Resize(s.width as i32, s.height as i32));
                w.request_redraw();
                self.window = Some(w);
                self.painter = Some(p);
                self.last = Instant::now();
            }
            Err(e) => {
                self.failed = Some(e);
                el.exit();
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => {
                self.game.closing();
                el.exit()
            }
            WindowEvent::Occluded(hidden) => self.hidden = hidden,
            WindowEvent::Resized(s) => {
                self.shown = None;
                self.hidden = s.width == 0 || s.height == 0;
                if s.width > 0 && s.height > 0 {
                    self.game.input(Input::Resize(s.width as i32, s.height as i32));
                    if let Some(Painter::Gpu(g, screen)) = &mut self.painter {
                        screen.resize(g, s.width, s.height);
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.game.input(Input::Move(position.x as i32, position.y as i32))
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button {
                    MouseButton::Left => Button::Left,
                    MouseButton::Right => Button::Right,
                    MouseButton::Middle => Button::Middle,
                    _ => return,
                };
                self.game.input(if state == ElementState::Pressed { Input::Down(b) } else { Input::Up(b) });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.game.input(match delta {
                    MouseScrollDelta::LineDelta(x, y) => Input::Scroll { x, y, exact: false },
                    MouseScrollDelta::PixelDelta(p) => Input::Scroll { x: p.x as f32, y: p.y as f32, exact: true },
                });
            }
            WindowEvent::Touch(t) => {
                let what = match t.phase {
                    TouchPhase::Started => Finger::Down,
                    TouchPhase::Moved => Finger::Move,
                    TouchPhase::Ended => Finger::Up,
                    TouchPhase::Cancelled => Finger::Lost,
                };
                self.game.input(Input::Touch(t.id, t.location.x as i32, t.location.y as i32, what));
            }
            WindowEvent::PinchGesture { delta, .. } => self.game.input(Input::Pinch(delta as f32)),
            // Held, a key repeats only in a text.
            WindowEvent::KeyboardInput { event, .. } if !event.repeat || self.game.typing.is_some() => {
                let down = event.state == ElementState::Pressed;
                let writing = down && self.game.typing.is_some();
                if let Some(k) = host::key_named(&event.logical_key, &event.physical_key, writing) {
                    self.game.input(Input::Key(k, down));
                }
                if let Some(text) = event.text.filter(|_| writing) {
                    self.game.input(Input::Text(text.to_string()));
                }
            }
            WindowEvent::Focused(ours) => {
                self.ours = ours;
                if !ours {
                    self.game.release();
                }
            }
            WindowEvent::RedrawRequested => self.frame(el),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let wait = Duration::from_millis(rest(self.game.pace(), self.hidden, self.ours));
        el.set_control_flow(ControlFlow::WaitUntil(self.last + wait));
        if let Some(w) = &self.window
            && self.last.elapsed() + Duration::from_millis(1) >= wait
        {
            self.asked = true;
            w.request_redraw();
        }
    }
}

/// Milliseconds from one picture to the next. Behind other windows the city lives
/// on, and that needs few steps; without the keyboard it is only looked at.
fn rest(pace: u32, hidden: bool, ours: bool) -> u64 {
    let most = if hidden {
        10
    } else if ours {
        60
    } else {
        30
    };
    1000 / pace.min(most) as u64
}

fn main() {
    let args = Args::given();
    let folder = args.data.clone().unwrap_or_else(host::data_dir);
    if args.update {
        update_first(args.game.is_none());
    }
    if args.check {
        let ok = check(&args, folder);
        println!("{}", ok.as_ref().err().map_or("All is well.", |e| e));
        std::process::exit(ok.is_err() as i32);
    }
    let before = crash::watch(&folder);
    if let Err(e) = play(args, folder.clone(), before) {
        eprintln!("{e}");
        crash::tell(&folder, &format!("The game could not start: {e}"));
        std::process::exit(1);
    }
}

/// Before anything else, and without a window.
fn update_first(mine: bool) {
    let updater = update::Updater::new(mine);
    let end = |text: &str| {
        eprintln!("{text}");
        std::process::exit(1)
    };
    match updater.now() {
        Ok(None) => println!("This is the newest version."),
        Ok(Some(version)) => {
            println!("Updated to {version}");
            match updater.restart() {
                Ok(()) => std::process::exit(0),
                Err(e) => end(&format!("It cannot be started: {e}")),
            }
        }
        Err(Trouble::Silence) => end("GitHub cannot be reached, or this copy is not updated from there."),
        Err(Trouble::Broken) => end("The download is damaged or does not run here. Nothing has been changed."),
        Err(Trouble::Locked | Trouble::Moved) => end("The game cannot be replaced where it is."),
    }
}

/// The game as it is when the window opens, and its art for the painter.
/// `before` is the report of a crash that the player has not been told about.
fn load(args: &Args, folder: PathBuf, before: Option<PathBuf>) -> Result<(Game, Vec<Vec<u8>>), String> {
    let (mut art, host) = (scene::Assets::load(), Box::new(ui::Folder(folder)));
    let pages = std::mem::take(&mut art.pages);
    let art = Arc::new(art);
    let mut game = match &args.game {
        Some(dir) => {
            let pack = data::Pack::read(dir)?;
            let first = pack.scenarios.first().ok_or("the game has no scenario")?.id.clone();
            let backdrop = pack.start(&first, 1)?;
            Game::of(pack, backdrop, art, host)
        }
        None => Game::new(art, host)?,
    };
    if let Some(file) = before {
        game.crashed(file.display().to_string());
    }
    Ok((game, pages))
}

/// Everything but the window, the sound and the graphics card: load, live
/// through a second, and paint. Says whether a copy of the program is whole.
fn check(args: &Args, folder: PathBuf) -> Result<(), String> {
    audio::check()?;
    let (mut game, pages) = load(args, folder, None)?;
    game.input(Input::Resize(1280, 800));
    game.update(1.0);
    let list = game.draw();
    let px = raster::render(&pages, &list);
    let colours: std::collections::HashSet<_> = px.chunks_exact(4).collect();
    if colours.len() < 1000 {
        return Err(format!("the first picture has only {} colours", colours.len()));
    }
    Ok(())
}

fn play(args: Args, folder: PathBuf, before: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let (mut game, pages) = load(&args, folder, before)?;
    (game.deck, game.steam_keys) = pads::steam(|name| std::env::var(name).ok());
    let sound = if args.silent { None } else { audio::Player::new().inspect_err(|e| eprintln!("No sound: {e}")).ok() };
    let thumb = deck::Thumb::new(game.deck);
    let updater = update::Updater::new(args.game.is_none());
    game.updates = updater.can();
    updater.begin(game.profile.settings.updates);
    let mut app = App {
        args,
        thumb,
        updater,
        again: false,
        game,
        pages,
        hidden: false,
        sound,
        window: None,
        painter: None,
        last: Instant::now(),
        full: false,
        pads: pads::Pads::new(),
        keys: Default::default(),
        ours: true,
        arrowless: false,
        failed: None,
        shown: None,
        asked: false,
    };
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(e) = app.failed.take() {
        return Err(e.into());
    }
    if app.again {
        // The window, the sound and the controllers are let go first.
        let updater = std::mem::replace(&mut app.updater, update::Updater::new(false));
        drop(app);
        updater.restart()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sufet-test-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_window_that_nobody_looks_at_rests() {
        assert_eq!((rest(60, false, true), rest(30, false, true)), (16, 33));
        assert_eq!((rest(60, false, false), rest(60, true, false)), (33, 100));
    }

    #[test]
    fn the_program_starts_paints_and_leaves_nothing_behind() {
        let dir = folder("check");
        let args = Args::read(["--silent"]).unwrap();
        check(&args, dir.clone()).unwrap();
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "a check writes no saves");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn another_game_is_read_from_its_folder_or_refused_with_a_reason() {
        let dir = folder("game");
        let args = |d: &std::path::Path| Args::read(["--game", d.to_str().unwrap()]).unwrap();
        check(&args(std::path::Path::new("../../data")), dir.clone()).unwrap();
        let empty = dir.join("nothing");
        assert!(!check(&args(&empty), dir.clone()).unwrap_err().is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_crash_of_last_time_is_told_when_the_game_opens() {
        let dir = folder("told");
        let args = Args::default();
        let (calm, _) = load(&args, dir.clone(), None).unwrap();
        let (told, _) = load(&args, dir.clone(), Some(dir.join("last crash.txt"))).unwrap();
        assert!(calm.dialog.is_none() && told.dialog.is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
