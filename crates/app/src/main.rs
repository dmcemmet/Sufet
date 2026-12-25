//! The windowed game: hands input, time and sound between the system and `ui`.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod crash;
mod host;
mod pads;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ui::{Button, Game, Input};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowId};

#[derive(clap::Parser)]
#[command(name = "sufet", about = "A Phoenician city builder")]
struct Args {
    /// Draw with the processor instead of the graphics card.
    #[arg(long)]
    software: bool,
    /// Keep saves and settings in this directory.
    #[arg(long)]
    data: Option<PathBuf>,
    /// Play another game: a folder with the files that docs/ENGINE.md describes.
    #[arg(long)]
    game: Option<PathBuf>,
    /// Load the game, paint one picture without a window, and stop.
    #[arg(long)]
    check: bool,
    /// Do not open a sound device.
    #[arg(long)]
    silent: bool,
}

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
    /// Our window has the keyboard.
    ours: bool,
    /// The system's arrow is hidden, for a controller moves another.
    arrowless: bool,
    failed: Option<String>,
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
        self.pads.poll(self.ours).into_iter().for_each(|i| self.game.input(i));
        self.game.update((now - self.last).as_secs_f32());
        self.last = now;
        if std::mem::take(&mut self.game.snap) {
            self.snap();
        }
        match &mut self.painter {
            _ if self.hidden => {}
            Some(Painter::Gpu(g, screen)) => screen.show(g, &self.game.draw()),
            Some(Painter::Soft(s, pages, px)) => {
                let list = self.game.draw();
                raster::render_into(pages, &list, px);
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
            None => {}
        }
        let (cues, heard) = (std::mem::take(&mut self.game.cues), std::mem::take(&mut self.game.heard));
        if let Some(p) = &mut self.sound {
            p.update(&cues, &heard, self.game.ambience(), &self.game.profile.settings);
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
        // The card waits for the screen; the processor is held to 60 a second.
        el.set_control_flow(ControlFlow::WaitUntil(self.last + Duration::from_millis(16)));
        if let Some(w) = &self.window
            && self.last.elapsed() >= Duration::from_millis(15)
        {
            w.request_redraw();
        }
    }
}

fn main() {
    let args: Args = clap::Parser::parse();
    let folder = args.data.clone().unwrap_or_else(host::data_dir);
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
    let mut app = App {
        args,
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
    };
    EventLoop::new()?.run_app(&mut app)?;
    match app.failed {
        Some(e) => Err(e.into()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sufet-test-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_program_starts_paints_and_leaves_nothing_behind() {
        let dir = folder("check");
        let args = Args::try_parse_from(["sufet", "--silent"]).unwrap();
        check(&args, dir.clone()).unwrap();
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "a check writes no saves");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn another_game_is_read_from_its_folder_or_refused_with_a_reason() {
        let dir = folder("game");
        let args = |d: &std::path::Path| Args::try_parse_from(["sufet", "--game", d.to_str().unwrap()]).unwrap();
        check(&args(std::path::Path::new("../../data")), dir.clone()).unwrap();
        let empty = dir.join("nothing");
        assert!(!check(&args(&empty), dir.clone()).unwrap_err().is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_crash_of_last_time_is_told_when_the_game_opens() {
        let dir = folder("told");
        let args = Args::try_parse_from(["sufet"]).unwrap();
        let (calm, _) = load(&args, dir.clone(), None).unwrap();
        let (told, _) = load(&args, dir.clone(), Some(dir.join("last crash.txt"))).unwrap();
        assert!(calm.dialog.is_none() && told.dialog.is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
