//! What the system calls things: folders, keys and picture files.
use std::path::PathBuf;
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};

/// Where the system keeps a program's data.
pub fn data_dir() -> PathBuf {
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

/// The row of numbers opens the advisors by place, for on some keyboards its
/// numbers need Shift. In a text only what is typed counts.
pub fn key_named(k: &Key, place: &PhysicalKey, writing: bool) -> Option<String> {
    use KeyCode::*;
    const ROW: [KeyCode; 10] = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9];
    let number = ROW.iter().position(|c| PhysicalKey::Code(*c) == *place);
    number.filter(|_| !writing).map(|n| n.to_string()).or_else(|| key_name(k))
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
            NamedKey::F6 => "f6",
            NamedKey::F7 => "f7",
            NamedKey::F8 => "f8",
            NamedKey::F9 => "f9",
            NamedKey::F10 => "f10",
            NamedKey::F11 => "f11",
            NamedKey::F12 => "f12",
            NamedKey::Home => "home",
            NamedKey::End => "end",
            NamedKey::PageUp => "page up",
            NamedKey::PageDown => "page down",
            NamedKey::Insert => "insert",
            NamedKey::Delete => "delete",
            NamedKey::Backspace => "backspace",
            NamedKey::PrintScreen => "print screen",
            _ => return None,
        },
        _ => return None,
    };
    Some(s.into())
}

/// RGBA rows as a PNG file.
pub fn png(px: &[u8], size: (i32, i32)) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, size.0 as u32, size.1 as u32);
    e.set_color(png::ColorType::Rgba);
    e.write_header().and_then(|mut w| w.write_image_data(px)).map_err(|e| e.to_string())?;
    Ok(out)
}
/// An RGBA picture and its size, from a PNG file.
fn from_png(file: &[u8]) -> Option<(Vec<u8>, (u32, u32))> {
    let mut r = png::Decoder::new(std::io::Cursor::new(file)).read_info().ok()?;
    let mut px = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut px).ok()?;
    (info.color_type == png::ColorType::Rgba).then_some((px, (info.width, info.height)))
}

/// The picture that Windows and Linux show for the window. macOS takes its own
/// from the application's folder.
pub fn icon() -> Option<winit::window::Icon> {
    let (px, (w, h)) = from_png(include_bytes!("../../../assets/icon/64.png"))?;
    winit::window::Icon::from_rgba(px, w, h).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_has_its_icon() {
        assert!(icon().is_some());
    }

    #[test]
    fn every_order_has_a_key_that_the_window_can_name() {
        let named = [
            (NamedKey::Space, "space"),
            (NamedKey::Tab, "tab"),
            (NamedKey::F1, "f1"),
            (NamedKey::F2, "f2"),
            (NamedKey::F3, "f3"),
            (NamedKey::F4, "f4"),
            (NamedKey::F5, "f5"),
            (NamedKey::F6, "f6"),
            (NamedKey::PageUp, "page up"),
            (NamedKey::PageDown, "page down"),
            (NamedKey::Delete, "delete"),
            (NamedKey::F9, "f9"),
            (NamedKey::F10, "f10"),
            (NamedKey::F11, "f11"),
            (NamedKey::F12, "f12"),
        ];
        for k in ui::keys::KEYS.iter().filter(|k| !k.key.is_empty()) {
            let typed = match named.iter().find(|n| n.1 == k.key) {
                Some(n) => Key::Named(n.0),
                None => Key::Character(k.key.to_uppercase().into()),
            };
            assert_eq!(key_name(&typed).as_deref(), Some(k.key), "{}", k.id);
        }
        assert_eq!(key_name(&Key::Named(NamedKey::AudioVolumeUp)), None);
        // On a French keyboard the first of the row is "&".
        let (typed, place) = (Key::Character("&".into()), PhysicalKey::Code(KeyCode::Digit1));
        assert_eq!(key_named(&typed, &place, false).as_deref(), Some("1"));
        assert_eq!(key_named(&typed, &place, true).as_deref(), Some("&"));
    }
    #[test]
    fn saves_have_a_folder_of_their_own() {
        assert!(data_dir().ends_with("sufet"));
    }
    #[test]
    fn a_picture_comes_back_as_it_was() {
        let px: Vec<u8> = (0..3 * 2 * 4).map(|i| i * 10).collect();
        let file = png(&px, (3, 2)).unwrap();
        assert!(file.starts_with(b"\x89PNG"));
        assert_eq!(from_png(&file), Some((px, (3, 2))));
    }
}
