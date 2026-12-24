//! The windowed game: hands input, time and sound between the system and `ui`.
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ui::{Button, Game, Input};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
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
    failed: Option<String>,
}

/// Where the system keeps a program's data.
fn data_dir() -> PathBuf {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    };
    base.unwrap_or_else(|| PathBuf::from(".")).join("sufet")
}

fn key_name(k: &Key) -> Option<String> {
    let s = match k {
        Key::Character(c) => return Some(c.to_lowercase()),
        Key::Named(n) => match n {
            NamedKey::Escape => "escape",
            NamedKey::Space => "space",
            NamedKey::Enter => "enter",
            NamedKey::Tab => "tab",
            NamedKey::ArrowLeft => "left",
            NamedKey::ArrowRight => "right",
            NamedKey::ArrowUp => "up",
            NamedKey::ArrowDown => "down",
            NamedKey::Shift => "shift",
            NamedKey::Control => "ctrl",
            NamedKey::F1 => "f1",
            NamedKey::F2 => "f2",
            NamedKey::F3 => "f3",
            NamedKey::F4 => "f4",
            NamedKey::F5 => "f5",
            NamedKey::F9 => "f9",
            _ => return None,
        },
        _ => return None,
    };
    Some(s.into())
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

    fn frame(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        self.game.update((now - self.last).as_secs_f32());
        self.last = now;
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
        if self.game.quit {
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
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                if let Some(k) = key_name(&event.logical_key) {
                    self.game.input(Input::Key(k, event.state == ElementState::Pressed));
                }
            }
            WindowEvent::Focused(false) => self.game.release(),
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Args = clap::Parser::parse();
    let folder = args.data.clone().unwrap_or_else(data_dir);
    let (mut art, host) = (scene::Assets::load(), Box::new(ui::Folder(folder)));
    let pages = std::mem::take(&mut art.pages);
    let art = Arc::new(art);
    let game = match &args.game {
        Some(dir) => {
            let pack = data::Pack::read(dir)?;
            let first = pack.scenarios.first().ok_or("the game has no scenario")?.id.clone();
            let backdrop = pack.start(&first, 1)?;
            Game::of(pack, backdrop, art, host)
        }
        None => Game::new(art, host)?,
    };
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
        failed: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    match app.failed {
        Some(e) => Err(e.into()),
        None => Ok(()),
    }
}
