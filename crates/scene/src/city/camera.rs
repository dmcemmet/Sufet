//! Where the view looks.
use super::*;

/// Where the view looks. Coordinates are pixels at the largest zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    /// 0, 1 or 2 for tiles 32, 64 or 128 pixels wide.
    pub zoom: usize,
}

impl Camera {
    pub fn at(p: Pos, zoom: usize) -> Camera {
        Camera { x: (p.x - p.y) as f64 * 64.0, y: (p.x + p.y + 1) as f64 * 32.0, zoom }
    }
    pub fn tile_width(&self) -> i32 {
        32 << self.zoom
    }
    pub(super) fn k(&self) -> f64 {
        self.tile_width() as f64 / 128.0
    }
    /// Screen position of the map's origin.
    pub(super) fn origin(&self, size: (i32, i32)) -> (i32, i32) {
        (
            (size.0 as f64 / 2.0 - self.x * self.k()).round() as i32,
            (size.1 as f64 / 2.0 - self.y * self.k()).round() as i32,
        )
    }
    /// Screen position of a point on the ground, in tiles.
    pub fn project(&self, size: (i32, i32), x: f32, y: f32) -> (i32, i32) {
        let (ox, oy) = self.origin(size);
        let t = self.tile_width() as f32;
        (ox + ((x - y) * t / 2.0).round() as i32, oy + ((x + y) * t / 4.0).round() as i32)
    }
    /// The same for tiles, of which a frame needs tens of thousands.
    pub(super) fn eye(&self, size: (i32, i32)) -> Eye {
        Eye { origin: self.origin(size), half: self.tile_width() / 2 }
    }
    /// The tile under a screen position.
    pub fn pick(&self, size: (i32, i32), sx: i32, sy: i32) -> Pos {
        let (ox, oy) = self.origin(size);
        let t = self.tile_width() as f64;
        let (a, b) = ((sx - ox) as f64 / (t / 2.0), (sy - oy) as f64 / (t / 4.0));
        pos(((a + b) / 2.0).floor() as i16, ((b - a) / 2.0).floor() as i16)
    }
    pub fn pan(&mut self, m: &TileMap, dx: f64, dy: f64) {
        self.x += dx / self.k();
        self.y += dy / self.k();
        // Keep the centre of the view on the map.
        let (u, v) = (self.x / 64.0, self.y / 32.0);
        let (x, y) = (((u + v) / 2.0).clamp(0.0, m.w as f64), ((v - u) / 2.0).clamp(0.0, m.h as f64));
        (self.x, self.y) = ((x - y) * 64.0, (x + y) * 32.0);
    }
}

/// Where a camera sees each tile, in whole numbers.
#[derive(Clone, Copy)]
pub(super) struct Eye {
    origin: (i32, i32),
    /// Half a tile's width.
    half: i32,
}

impl Eye {
    pub(super) fn at(&self, p: Pos) -> (i32, i32) {
        let (x, y) = (p.x as i32, p.y as i32);
        (self.origin.0 + (x - y) * self.half, self.origin.1 + (x + y) * self.half / 2)
    }
}
