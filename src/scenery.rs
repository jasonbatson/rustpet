//! Play-area backgrounds. The Meadow is always available; each species
//! unlocks a themed scene the first time one hatches.
//!
//! Scenes are drawn procedurally in local coordinates: 160 x 100, with the
//! ground starting at y = 82 (the pet stands at y = 84). On a bigger screen
//! the scene fills an `Area` that reaches further left, right and up: the sky,
//! walls and ground stretch to fill it, and repeating details (clouds, specks,
//! fence posts) carry on across it.

use crate::art::{hex, View};
use crate::pet::Species;
use macroquad::prelude::Color;
use std::f32::consts::PI;

pub const W: f32 = 160.0;
pub const H: f32 = 100.0;
/// Top of the ground.
const G: f32 = 82.0;

/// The part of a scene to draw, in scene coordinates: from `x0` to `x1`
/// across, and from `y0` down to the bottom (`H`). It always covers the
/// 160 x 100 design.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
}

impl Area {
    /// Just the 160 x 100 design, as in the picker's thumbnails.
    pub const DESIGN: Area = Area { x0: 0.0, x1: W, y0: 0.0 };

    /// Draw `rect` clipped to the area.
    pub fn clip(&self, v: &View, x: f32, y: f32, w: f32, h: f32, col: Color) {
        let (x0, y0) = (x.round().max(self.x0), y.round().max(self.y0));
        let (x1, y1) = ((x + w).round().min(self.x1), (y + h).round().min(H));
        if x1 > x0 && y1 > y0 {
            v.rect(x0, y0, x1 - x0, y1 - y0, col);
        }
    }

    /// Fill the whole area.
    pub fn fill(&self, v: &View, col: Color) {
        self.clip(v, self.x0, self.y0, self.x1 - self.x0, H - self.y0, col);
    }

    /// Offsets that repeat a `w` x `h` tile, placed at (0, 0), across the
    /// area: (0, 0) itself, then copies to the sides and above.
    pub fn tiles(&self, w: f32, h: f32) -> impl Iterator<Item = (f32, f32)> {
        let cols = (self.x0 / w).floor() as i32..(self.x1 / w).ceil() as i32;
        let rows = 0..=(-self.y0 / h).ceil() as i32;
        rows.flat_map(move |r| cols.clone().map(move |c| (c as f32 * w, -r as f32 * h)))
    }

    /// Positions `step` apart, lined up with 0, from the left edge to the
    /// right: the first at or before `x0`, the last at or after `x1`.
    pub fn across(&self, step: f32) -> impl Iterator<Item = f32> {
        let first = (self.x0 / step).floor() as i32;
        let last = (self.x1 / step).ceil() as i32;
        (first..=last).map(move |i| i as f32 * step)
    }
}

/// `None` is the default Meadow.
pub type Scene = Option<Species>;

/// Every scene, in picker order: the Meadow, then each species' scene.
pub fn all() -> impl Iterator<Item = Scene> {
    std::iter::once(None).chain(Species::all().filter(|s| s.info().scene.is_some()).map(Some))
}

/// Which scenery to draw: one of `species::SCENE_KINDS`.
pub fn kind(scene: Scene) -> &'static str {
    scene.and_then(|s| s.info().scene.as_ref()).map_or("meadow", |sc| &sc.kind)
}

pub fn name(scene: Scene) -> &'static str {
    scene.and_then(|s| s.info().scene.as_ref()).map_or("Meadow", |sc| &sc.name)
}

/// Short label for the picker thumbnails.
pub fn short_name(scene: Scene) -> &'static str {
    scene.and_then(|s| s.info().scene.as_ref()).map_or("Meadow", |sc| &sc.label)
}

/// Whether the scene is under open sky, so weather and seasons show.
pub fn outdoors(scene: Scene) -> bool {
    !matches!(kind(scene), "cave" | "mine" | "crypt" | "inferno" | "vault")
}

/// Draw `scene` into `v`, a view whose origin is the top-left of the 160 x
/// 100 design, filling `area`.
pub fn draw(v: &View, area: Area, scene: Scene, t: f32) {
    let p = Painter { v, a: area };
    match kind(scene) {
        "cave" => cave(&p, t),
        "swamp" => swamp(&p, t),
        "mine" => mine(&p, t),
        "war_camp" => war_camp(&p, t),
        "crypt" => crypt(&p, t),
        "inferno" => inferno(&p, t),
        "grove" => grove(&p, t),
        "bridge" => bridge(&p, t),
        "vault" => vault(&p, t),
        "peak" => peak(&p, t),
        "ruin" => ruin(&p, t),
        "quarry" => quarry(&p, t),
        "cliff" => cliff(&p, t),
        _ => meadow(&p, t),
    }
}

// ------------------------------------------------------------ drawing helpers

/// Deterministic pseudo-random number in 0..1 for decoration placement.
fn rnd(i: u32) -> f32 {
    let x = i.wrapping_mul(2654435761).rotate_left(13).wrapping_mul(2246822519);
    (x >> 8) as f32 / (1u32 << 24) as f32
}

struct Painter<'a> {
    v: &'a View,
    a: Area,
}

impl Painter<'_> {
    /// Rectangle clipped to the scene. One spanning the design's full width
    /// stretches across the whole area, and up to its top if it starts at
    /// the top of the design: sky, walls, ground and water fill any size.
    fn c(&self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
        if x <= 0.0 && x + w >= W {
            (x, w) = (self.a.x0, self.a.x1 - self.a.x0);
            if y <= 0.0 && y + h > 0.0 {
                (y, h) = (self.a.y0, y + h - self.a.y0);
            }
        }
        self.a.clip(self.v, x, y, w, h, col);
    }

    fn r(&self, x: f32, y: f32, w: f32, h: f32, col: &str) {
        self.c(x, y, w, h, hex(col));
    }

    /// A strip across the whole area, which doesn't stretch upward.
    fn row(&self, y: f32, h: f32, col: &str) {
        self.a.clip(self.v, self.a.x0, y, self.a.x1 - self.a.x0, h, hex(col));
    }

    /// Triangle pointing up, apex at (cx, top), widening by `slope` per row.
    fn tri(&self, cx: f32, top: f32, h: f32, slope: f32, col: &str) {
        for i in 0..h as i32 {
            let w = 1.0 + 2.0 * (i as f32 * slope).round();
            self.r(cx - (w / 2.0).floor(), top + i as f32, w, 1.0, col);
        }
    }

    /// Triangle pointing down (stalactites), base at `top`.
    fn itri(&self, cx: f32, top: f32, h: f32, slope: f32, col: &str) {
        for i in 0..h as i32 {
            let w = 1.0 + 2.0 * ((h - 1.0 - i as f32) * slope).round();
            self.r(cx - (w / 2.0).floor(), top + i as f32, w, 1.0, col);
        }
    }

    /// Half-ellipse sitting on `base`.
    fn mound(&self, cx: f32, base: f32, rx: f32, ry: f32, col: &str) {
        for i in 0..ry as i32 {
            let dy = (ry - i as f32) / ry;
            let half = (rx * (1.0 - dy * dy).max(0.0).sqrt()).round();
            self.r(cx - half, base - ry + i as f32, half * 2.0, 1.0, col);
        }
    }

    /// Horizontal bands from the top, each `h` tall.
    fn bands(&self, cols: &[&str], h: f32) {
        for (i, c) in cols.iter().enumerate() {
            self.r(0.0, i as f32 * h, W, h, c);
        }
    }

    /// Translucent rectangle: `col` at opacity `a`.
    fn ra(&self, x: f32, y: f32, w: f32, h: f32, col: &str, a: f32) {
        let c = hex(col);
        self.c(x, y, w, h, Color::new(c.r, c.g, c.b, a));
    }

    /// Filled circle.
    fn disc(&self, cx: f32, cy: f32, rad: f32, col: &str) {
        for dy in -(rad as i32)..=(rad as i32) {
            let half = (rad * rad - (dy * dy) as f32).max(0.0).sqrt().round();
            self.r(cx - half, cy + dy as f32, half * 2.0, 1.0, col);
        }
    }

    /// Soft light: three stacked translucent discs.
    fn glow(&self, cx: f32, cy: f32, r: f32, col: Color) {
        let faint = Color::new(col.r, col.g, col.b, 0.07);
        for k in 1..=3 {
            let rad = r * k as f32 / 3.0;
            for dy in -(rad as i32)..=(rad as i32) {
                let half = (rad * rad - (dy * dy) as f32).max(0.0).sqrt().round();
                self.c(cx - half, cy + dy as f32, half * 2.0, 1.0, faint);
            }
        }
    }

    fn torch(&self, x: f32, y: f32, t: f32) {
        self.r(x, y, 2.0, 8.0, "6a4a2a");
        let flick = (t * 11.0 + x).sin() > 0.0;
        self.glow(x + 1.0, y - 3.0, 12.0, hex("ff9a30"));
        self.r(x - 1.0, y - 4.0, 4.0, 4.0, "f07a20");
        self.r(x, y - if flick { 7.0 } else { 6.0 }, 2.0, 3.0, "ffd040");
    }

    /// Clouds drifting right, three to every 160 x 36 of sky, wrapping
    /// around the area's sides. Beyond the 160 x 100 design they're
    /// scattered a little, so they don't line up in a grid.
    fn clouds(&self, t: f32, col: &str) {
        let span = self.a.x1 - self.a.x0 + 40.0;
        for (dx, dy) in self.a.tiles(W, 36.0) {
            let tile = ((dx / W) as i32 as u32).wrapping_mul(7919) ^ ((dy / 36.0) as i32 as u32).wrapping_mul(104_729);
            for (i, cx) in [20.0, 95.0, 150.0].iter().enumerate() {
                let (jx, jy) = if (dx, dy) == (0.0, 0.0) {
                    (0.0, 0.0)
                } else {
                    let k = tile.wrapping_add(i as u32 * 101);
                    if rnd(k + 13) < 0.4 {
                        continue;
                    }
                    (rnd(k) * W, (rnd(k + 7) * 10.0).round() - 5.0)
                };
                let x = (cx + jx + dx - self.a.x0 + t * (2.0 + i as f32)).rem_euclid(span) + self.a.x0 - 20.0;
                let y = 8.0 + i as f32 * 9.0 + dy + jy;
                self.r(x, y, 18.0, 4.0, col);
                self.r(x + 4.0, y - 3.0, 9.0, 3.0, col);
            }
        }
    }

    /// Ground strip with a lighter top edge and scattered specks.
    fn ground(&self, col: &str, edge: &str, speck: &str) {
        self.r(0.0, G, W, H - G, col);
        self.r(0.0, G, W, 1.0, edge);
        for dx in self.sideways() {
            for i in 0..20 {
                let x = (i * 37 % 160) as f32;
                let y = G + 2.0 + (i * 13 % 14) as f32;
                self.r(x + dx, y, 2.0, 1.0, speck);
            }
        }
    }

    /// Brick wall filling the scene down to the ground.
    fn bricks(&self, base: &str, brick: &str) {
        self.r(0.0, 0.0, W, G, base);
        let top = (self.a.y0 / 8.0).floor() as i32;
        for row in top..11 {
            let y = row as f32 * 8.0;
            let off = if row.rem_euclid(2) == 0 { 0.0 } else { -6.0 };
            for x in self.a.across(12.0) {
                self.r(x + off, y, 11.0, 7.0, brick);
            }
        }
    }

    /// Offsets repeating the design across the area, side to side only.
    fn sideways(&self) -> impl Iterator<Item = f32> {
        self.a.tiles(W, H).filter(|(_, dy)| *dy == 0.0).map(|(dx, _)| dx)
    }
}

// ------------------------------------------------------------ scenes

fn meadow(p: &Painter, t: f32) {
    p.r(0.0, 0.0, W, H, "8ecbf0");
    p.r(0.0, 30.0, W, 20.0, "a6d8f4");
    p.clouds(t, "ffffff");
    // Rolling hills, one pixel column at a time.
    for xf in p.a.across(1.0) {
        let h = (12.0 + 5.0 * (xf / 14.0).sin() + 3.0 * (xf / 5.3 + 1.0).sin()).round();
        p.r(xf, G + 2.0 - h, 1.0, h, "6fb85a");
    }
    p.ground("4e9a3a", "4e9a3a", "3c7d2c");
}

fn cave(p: &Painter, t: f32) {
    p.r(0.0, 0.0, W, H, "2e241e");
    for i in (p.a.y0 / 14.0).floor() as i32..6 {
        p.row(i as f32 * 14.0, 7.0, "34291f");
    }
    for (dx, dy) in p.a.tiles(W, 78.0) {
        for i in 0..40 {
            p.r(rnd(i) * W + dx, rnd(i + 99) * 78.0 + dy, 3.0, 2.0, "241c17");
        }
    }
    // Stalactites hang from the ceiling, at the top however tall the cave.
    for dx in p.sideways() {
        for i in 0..9 {
            let x = i as f32 * 18.0 + rnd(i + 7) * 8.0 + dx;
            p.itri(x, p.a.y0, 8.0 + rnd(i + 3) * 14.0, 0.35, "4a3a2e");
        }
    }
    p.torch(24.0, 40.0, t);
    p.torch(134.0, 40.0, t);
    // A heap of junk the goblin has collected.
    p.mound(132.0, G, 16.0, 7.0, "4a3a2e");
    p.r(126.0, G - 6.0, 3.0, 2.0, "d8d0b8");
    p.r(136.0, G - 5.0, 4.0, 1.0, "d8d0b8");
    p.r(131.0, G - 7.0, 2.0, 2.0, "8a8a96");
    p.ground("4a3a2a", "5e4a36", "5e4a36");
}

fn swamp(p: &Painter, t: f32) {
    p.r(0.0, 0.0, W, H, "6f9a7e");
    p.r(0.0, 30.0, W, 30.0, "7fae8a");
    p.r(0.0, 55.0, W, 12.0, "8fbe98");
    for (x, h) in [(18.0, 64.0), (122.0, 56.0), (148.0, 70.0)] {
        let top = G - h;
        p.r(x, top, 4.0, h, "34402e");
        p.r(x - 8.0, top + 12.0, 8.0, 2.0, "34402e");
        p.r(x + 4.0, top + 20.0, 9.0, 2.0, "34402e");
        p.r(x - 4.0, top + 6.0, 4.0, 1.0, "34402e");
        p.r(x + 4.0, top + 3.0, 3.0, 1.0, "34402e");
    }
    for dx in p.sideways() {
        for i in 0..32 {
            let x = i as f32 * 5.0 + rnd(i) * 3.0 + dx;
            let h = 6.0 + rnd(i + 40) * 10.0;
            p.r(x, 74.0 - h, 1.0, h, "4a6a3a");
        }
    }
    p.r(0.0, 72.0, W, 10.0, "3e6a62");
    for dx in p.sideways() {
        for i in 0..8 {
            let x = (i as f32 * 23.0 + t * 6.0) % W + dx;
            p.r(x, 74.0 + (i % 3) as f32 * 2.0, 6.0, 1.0, "5a8a80");
        }
    }
    p.r(30.0, 75.0, 8.0, 2.0, "4a9a3a");
    p.r(98.0, 78.0, 7.0, 2.0, "4a9a3a");
    p.r(100.0, 77.0, 2.0, 1.0, "e060a0");
    for i in 0..4 {
        let phase = (t * 0.5 + i as f32 * 0.25).fract();
        p.r(20.0 + i as f32 * 37.0, 81.0 - phase * 9.0, 1.0, 1.0, "9ad0b0");
    }
    p.ground("4a5230", "5e6a3a", "3a4226");
}

fn mine(p: &Painter, t: f32) {
    p.r(0.0, 0.0, W, H, "2a262e");
    for (dx, dy) in p.a.tiles(W, 78.0) {
        for i in 0..40 {
            p.r(rnd(i) * W + dx, rnd(i + 50) * 78.0 + dy, 4.0, 2.0, "201c24");
        }
    }
    let gems = ["e04050", "40c0e0", "f0d040", "70e070"];
    for (dx, dy) in p.a.tiles(W, 64.0) {
        for i in 0..8 {
            let (x, y) = (rnd(i + 200) * W + dx, 18.0 + rnd(i + 300) * 56.0 + dy);
            p.r(x, y, 2.0, 2.0, gems[i as usize % gems.len()]);
            if (t * 2.0 + i as f32 + dx + dy).sin() > 0.8 {
                p.r(x, y, 1.0, 1.0, "ffffff");
            }
        }
    }
    for x in [10.0, 145.0] {
        p.r(x, 10.0, 5.0, G - 10.0, "7a5a32");
        p.r(x + 4.0, 10.0, 1.0, G - 10.0, "5a4022");
    }
    p.r(6.0, 8.0, 148.0, 5.0, "7a5a32");
    p.r(6.0, 12.0, 148.0, 1.0, "5a4022");
    // Hanging lantern.
    p.r(80.0, 13.0, 1.0, 9.0, "6a6a72");
    p.glow(80.0, 26.0, 16.0, hex("ffd060"));
    p.r(78.0, 22.0, 5.0, 7.0, "3a3a42");
    p.r(79.0, 23.0, 3.0, 5.0, "ffd060");
    p.ground("3a342e", "4a443c", "2e2a24");
    for x in p.a.across(8.0) {
        p.r(x, 87.0, 3.0, 9.0, "5a4022");
    }
    p.r(0.0, 88.0, W, 1.0, "8a8a96");
    p.r(0.0, 94.0, W, 1.0, "8a8a96");
}

fn war_camp(p: &Painter, t: f32) {
    p.bands(&["c8603a", "d8703e", "e88a48", "f0a058", "f4b468"], 12.0);
    p.r(0.0, 60.0, W, 40.0, "f4b468");
    p.r(118.0, 26.0, 12.0, 12.0, "ffd890");
    for dx in p.sideways() {
        for (x, h) in [(20.0, 30.0), (60.0, 38.0), (105.0, 28.0), (150.0, 34.0)] {
            p.tri(x + dx, 62.0 - h, h, 1.1, "7a3a3a");
        }
    }
    // Palisade.
    for x in p.a.across(5.0) {
        p.r(x, 60.0, 4.0, G - 60.0, "6a4626");
        p.tri(x + 1.5, 57.0, 3.0, 0.7, "6a4626");
    }
    p.r(0.0, 66.0, W, 2.0, "4a3018");
    p.r(0.0, 76.0, W, 2.0, "4a3018");
    // Tents with banners.
    for cx in [26.0, 134.0] {
        p.tri(cx, 58.0, 24.0, 0.9, "8a3020");
        p.tri(cx, 70.0, 12.0, 0.25, "3a1208");
        p.r(cx, 46.0, 1.0, 12.0, "3a2a1a");
        let wave = if (t * 3.0 + cx).sin() > 0.0 { 1.0 } else { 0.0 };
        p.r(cx + 1.0, 46.0, 6.0, 2.0, "c02020");
        p.r(cx + 1.0, 48.0, 5.0 + wave, 2.0, "c02020");
    }
    p.ground("7a5a3a", "8a6a44", "6a4a2e");
}

fn crypt(p: &Painter, t: f32) {
    p.bricks("33333f", "40404e");
    for x in [28.0, 118.0] {
        p.r(x, 30.0, 14.0, 28.0, "1e1e28");
        p.r(x + 2.0, 27.0, 10.0, 3.0, "1e1e28");
        p.r(x + 4.0, 25.0, 6.0, 2.0, "1e1e28");
        // A skull resting in the alcove.
        p.r(x + 5.0, 50.0, 4.0, 4.0, "d8d4c4");
        p.r(x + 5.0, 51.0, 1.0, 1.0, "1e1e28");
        p.r(x + 8.0, 51.0, 1.0, 1.0, "1e1e28");
        p.r(x - 3.0, 58.0, 20.0, 2.0, "5a5a6a");
        for cx in [x - 1.0, x + 13.0] {
            p.r(cx, 53.0, 2.0, 5.0, "e8e0c8");
            p.glow(cx + 1.0, 50.0, 7.0, hex("ffcc40"));
            let h = if (t * 9.0 + cx).sin() > 0.0 { 3.0 } else { 2.0 };
            p.r(cx, 53.0 - h, 2.0, h, "ffcc40");
        }
    }
    // Cobwebs in the top corners.
    let (l, r, top) = (p.a.x0, p.a.x1, p.a.y0);
    for i in 0..12 {
        let i = i as f32;
        p.r(l + i, top + i, 1.0, 1.0, "8a8a98");
        p.r(r - 1.0 - i, top + i, 1.0, 1.0, "8a8a98");
    }
    for i in 0..8 {
        let i = i as f32;
        p.r(l + i * 1.5, top + 8.0 - i, 1.0, 1.0, "8a8a98");
        p.r(r - 1.0 - i * 1.5, top + 8.0 - i, 1.0, 1.0, "8a8a98");
    }
    p.r(0.0, G, W, H - G, "2a2a36");
    for x in p.a.across(20.0) {
        p.r(x, G, 1.0, H - G, "22222c");
    }
    p.r(0.0, 90.0, W, 1.0, "22222c");
    p.r(0.0, G, W, 1.0, "3a3a48");
}

fn inferno(p: &Painter, t: f32) {
    p.bands(&["1a0606", "2a0a08", "3e100a", "5a180c", "7a2410"], 12.0);
    p.r(0.0, 60.0, W, 40.0, "7a2410");
    for (cx, top, h) in [(40.0, 26.0, 48.0), (128.0, 36.0, 38.0)] {
        p.tri(cx, top, h, 1.3, "2a1210");
        p.r(cx - 3.0, top, 7.0, 2.0, "ff7020");
        p.r(cx, top + 2.0, 1.0, 10.0, "ff7020");
        p.glow(cx, top, 10.0, hex("ff6020"));
    }
    p.r(0.0, 72.0, W, 10.0, "ff6a1a");
    for dx in p.sideways() {
        for i in 0..10 {
            let x = (i as f32 * 17.0 + t * 10.0) % W + dx;
            p.r(x, 72.0 + (i % 3) as f32 * 3.0, 6.0, 1.0, "ffc040");
        }
    }
    // Embers rising from the lava all the way up.
    let rise = 78.0 - p.a.y0;
    for dx in p.sideways() {
        for i in 0..14 * (rise / 78.0).ceil() as u32 {
            let phase = (t * 0.3 * 78.0 / rise + rnd(i)).fract();
            let x = rnd(i + 5) * W + (t + i as f32).sin() * 3.0 + dx;
            p.r(x, 80.0 - phase * rise, 1.0, 1.0, "ffa040");
        }
    }
    p.ground("2a1a18", "3a2420", "1e1210");
    for dx in p.sideways() {
        for i in 0..5 {
            p.r(10.0 + i as f32 * 33.0 + dx, 89.0 + (i % 2) as f32 * 4.0, 6.0, 1.0, "c04010");
        }
    }
}

fn grove(p: &Painter, t: f32) {
    p.bands(&["162030", "1a2638", "1e2c40", "223248", "263850"], 12.0);
    p.r(0.0, 60.0, W, 40.0, "263850");
    let shrooms = [
        (22.0, 50.0, 30.0, "8a3a6a"),
        (70.0, 36.0, 22.0, "3a6a9a"),
        (118.0, 56.0, 34.0, "9a5a2a"),
        (150.0, 30.0, 16.0, "8a3a6a"),
    ];
    for (x, stem, cap, col) in shrooms {
        p.r(x - 2.0, G - stem, 5.0, stem, "c8b898");
        p.r(x + 2.0, G - stem, 1.0, stem, "a89878");
        p.mound(x, G - stem + 2.0, cap / 2.0, 9.0, col);
        for k in 0..3 {
            p.r(x - cap / 4.0 + k as f32 * cap / 4.0, G - stem - 4.0 + (k % 2) as f32 * 2.0, 2.0, 1.0, "f0e8d8");
        }
    }
    for (dx, dy) in p.a.tiles(W, 60.0) {
        for i in 0..16 {
            let x = rnd(i) * W + (t * 0.5 + i as f32).sin() * 4.0 + dx;
            let y = 14.0 + rnd(i + 20) * 60.0 + (t * 0.7 + i as f32).cos() * 3.0 + dy;
            if (t * 1.5 + i as f32 + dx + dy).sin() > -0.3 {
                p.r(x, y, 1.0, 1.0, if i % 2 == 0 { "a0ffb0" } else { "ffe080" });
            }
        }
    }
    p.ground("2a4a2a", "3a6a32", "22401f");
    for x in p.a.across(27.0) {
        let x = x + 8.0;
        p.r(x, G - 2.0, 1.0, 2.0, "e8dcc0");
        p.r(x - 1.0, G - 3.0, 3.0, 1.0, "d04040");
    }
}

fn bridge(p: &Painter, t: f32) {
    p.r(0.0, 0.0, W, H, "9aaabb");
    p.r(0.0, 0.0, W, 15.0, "8a9aac");
    p.clouds(t, "c0c8d0");
    for dx in p.sideways() {
        p.mound(40.0 + dx, 66.0, 50.0, 14.0, "6a7a6a");
        p.mound(130.0 + dx, 66.0, 44.0, 10.0, "6a7a6a");
    }
    p.r(0.0, 64.0, W, G - 64.0, "4a6a8a");
    for dx in p.sideways() {
        for i in 0..8 {
            let x = (i as f32 * 21.0 - t * 8.0).rem_euclid(W) + dx;
            p.r(x, 67.0 + (i % 4) as f32 * 3.0, 7.0, 1.0, "6a8aaa");
        }
    }
    // Stone bridge: railing, deck, then an arch between two pillars, and
    // more arches to either side.
    p.r(0.0, 10.0, W, 2.0, "5e5e68");
    for x in p.a.across(12.0) {
        p.r(x, 6.0, 2.0, 4.0, "5e5e68");
    }
    p.r(0.0, 12.0, W, 8.0, "7a7a84");
    for xf in p.a.across(1.0) {
        let local = xf.rem_euclid(W);
        let bottom = if !(22.0..138.0).contains(&local) {
            G
        } else {
            24.0 + 40.0 * (1.0 - (PI * (local - 22.0) / 116.0).sin())
        };
        p.r(xf, 20.0, 1.0, bottom - 20.0, "6e6e78");
    }
    for dx in p.sideways() {
        for i in 0..30 {
            p.r(rnd(i) * W + dx, 13.0 + rnd(i + 9) * 6.0, 3.0, 1.0, "5e5e68");
        }
        for x in [24.0, 40.0, 120.0, 136.0] {
            p.r(x + dx, 28.0, 1.0, 6.0, "4a7a3a");
        }
    }
    p.ground("5a6248", "6a7456", "4a5038");
    p.mound(20.0, G + 4.0, 6.0, 4.0, "7a7a84");
    p.mound(146.0, G + 3.0, 5.0, 3.0, "7a7a84");
}

fn vault(p: &Painter, t: f32) {
    p.bricks("221c2a", "2e2638");
    // Banner.
    p.r(76.0, 6.0, 9.0, 24.0, "8a2030");
    p.r(76.0, 6.0, 9.0, 1.0, "d0a040");
    p.r(79.0, 14.0, 3.0, 3.0, "d0a040");
    p.itri(80.0, 27.0, 3.0, 1.0, "221c2a");
    p.torch(44.0, 34.0, t);
    p.torch(116.0, 34.0, t);
    // Heaps of gold with chests on top.
    p.mound(28.0, G, 26.0, 16.0, "c89a28");
    p.mound(134.0, G, 30.0, 20.0, "c89a28");
    p.mound(26.0, G - 2.0, 16.0, 11.0, "e0b440");
    p.mound(136.0, G - 2.0, 20.0, 15.0, "e0b440");
    p.r(126.0, G - 26.0, 13.0, 9.0, "8a5a2a");
    p.r(126.0, G - 26.0, 13.0, 3.0, "a06a30");
    p.r(126.0, G - 23.0, 13.0, 1.0, "d0a040");
    p.r(131.0, G - 23.0, 2.0, 2.0, "f8e080");
    for i in 0..10 {
        if (t * 2.5 + i as f32 * 1.7).sin() > 0.6 {
            let (x, y) = if i % 2 == 0 {
                (10.0 + rnd(i) * 36.0, G - 2.0 - rnd(i + 3) * 12.0)
            } else {
                (110.0 + rnd(i) * 48.0, G - 2.0 - rnd(i + 3) * 16.0)
            };
            p.r(x, y, 1.0, 1.0, "fff8c0");
        }
    }
    p.r(0.0, G, W, H - G, "2e2636");
    for x in p.a.across(16.0) {
        p.r(x, G, 1.0, H - G, "241e2c");
    }
    p.r(0.0, G, W, 1.0, "3e3448");
}

fn peak(p: &Painter, t: f32) {
    p.bands(&["3a3a7a", "5a4a8a", "8a5a9a", "c06a8a", "e08a7a", "f0b080"], 10.0);
    p.r(0.0, 60.0, W, 40.0, "f0c890");
    for dx in p.sideways() {
        for (cx, h) in [(20.0, 46.0), (84.0, 58.0), (142.0, 42.0)] {
            let top = 74.0 - h;
            p.tri(cx + dx, top, h, 1.0, "4a4a6a");
            p.tri(cx + dx, top, 7.0, 1.0, "e8e8f8");
        }
    }
    // Sea of clouds below the ledge.
    p.r(0.0, 70.0, W, 12.0, "f0e0e8");
    let span = p.a.x1 - p.a.x0 + 20.0;
    for dx in p.sideways() {
        for i in 0..8 {
            let x = (i as f32 * 24.0 + dx - p.a.x0 + t * 3.0).rem_euclid(span) + p.a.x0 - 10.0;
            p.mound(x, 72.0, 10.0, 4.0, "f8eef4");
        }
    }
    p.ground("5a5260", "6a6270", "4a4250");
    for dx in p.sideways() {
        for i in 0..6 {
            if (t * 2.0 + i as f32 + dx).sin() > 0.3 {
                p.r(12.0 + i as f32 * 26.0 + dx, 87.0 + (i % 3) as f32 * 3.0, 1.0, 1.0, "f2c94c");
            }
        }
    }
}

fn ruin(p: &Painter, t: f32) {
    p.bands(&["0e0c1e", "141230", "1c1a40", "26244e", "302e5a", "3a3866"], 12.0);
    p.r(0.0, 72.0, W, 28.0, "3a3866");
    for (dx, dy) in p.a.tiles(W, 46.0) {
        for i in 0..26 {
            let col = if i % 3 == 0 { "8a8ac0" } else { "c8c8f0" };
            p.r((rnd(i) * W).floor() + dx, (rnd(i + 50) * 46.0).floor() + dy, 1.0, 1.0, col);
        }
    }
    // A full moon.
    p.glow(122.0, 20.0, 20.0, hex("e8e4ff"));
    p.disc(122.0, 20.0, 9.0, "e8e4f8");
    p.r(117.0, 15.0, 3.0, 3.0, "c8c4e0");
    p.r(125.0, 23.0, 3.0, 2.0, "c8c4e0");
    p.r(121.0, 25.0, 2.0, 2.0, "c8c4e0");
    // A ruined abbey wall, crumbling toward the right, with two arches.
    for (i, h) in [0, 2, 1, 3, 2, 4, 3, 5, 4, 8, 10, 14, 12, 16, 13].into_iter().enumerate() {
        p.r((14.0 + i as f32 * 4.4).round(), 34.0 + h as f32, 5.0, 48.0 - h as f32, "2a2840");
    }
    p.r(22.0, 46.0, 18.0, 36.0, "141224");
    p.tri(31.0, 36.0, 10.0, 0.9, "141224");
    p.r(52.0, 50.0, 18.0, 32.0, "141224");
    p.r(10.0, 76.0, 74.0, 6.0, "22203a");
    for i in 0..6 {
        p.r(12.0 + i as f32 * 12.0, 74.0 + (i % 2) as f32 * 2.0, 5.0, 3.0, "34324c");
    }
    // Leaning gravestones.
    for (gx, lean) in [(96.0, 0.0), (110.0, 1.0), (140.0, -1.0)] {
        let x = gx + lean;
        p.r(x, 68.0, 8.0, 14.0, "4a4860");
        p.mound(x + 4.0, 69.0, 4.0, 3.0, "4a4860");
        p.r(x + 3.0, 71.0, 2.0, 6.0, "34324c");
        p.r(x + 1.0, 73.0, 6.0, 2.0, "34324c");
    }
    // A dead tree.
    p.r(150.0, 44.0, 3.0, 38.0, "1a1828");
    for (bx, by, bw) in [(143.0, 48.0, 8.0), (152.0, 54.0, 7.0), (146.0, 60.0, 5.0)] {
        p.r(bx, by, bw, 1.0, "1a1828");
    }
    // Wisps bobbing among the ruins.
    for (i, (wx, wy)) in [(44.0, 58.0), (88.0, 50.0), (130.0, 60.0), (70.0, 40.0)].into_iter().enumerate() {
        let y = wy + ((t * 1.3 + i as f32 * 1.7).sin() * 2.0).round();
        p.glow(wx, y, 6.0, hex("70f0ff"));
        p.r(wx, y, 2.0, 2.0, "b8fbff");
    }
    p.ground("1e1c30", "2e2c46", "161424");
    // Low mist drifting along the ground.
    let span = p.a.x1 - p.a.x0 + 60.0;
    for dx in p.sideways() {
        for i in 0..5 {
            let x = (rnd(i + 9) * W + dx - p.a.x0 + t * 3.0).rem_euclid(span) + p.a.x0 - 50.0;
            p.ra(x, 78.0 + (i % 3) as f32 * 5.0, 50.0, 2.0, "c8c8f0", 0.18);
        }
    }
}

fn quarry(p: &Painter, t: f32) {
    p.bands(&["7ab0e0", "8abce6", "9ac8ec", "aad2f0"], 10.0);
    p.r(0.0, 40.0, W, 60.0, "aad2f0");
    p.clouds(t, "f4f8ff");
    // Terraced cliff, three steps, with cut lines.
    for (i, (y, face, shade)) in
        [(30.0, "b8aa94", "9a8c76"), (46.0, "a89a82", "8a7c66"), (62.0, "988a72", "7a6c58")].into_iter().enumerate()
    {
        p.r(0.0, y, W, G - y, face);
        p.r(0.0, y, W, 2.0, "d4c8b0");
        for x in p.a.across(23.0) {
            p.r(x + i as f32 * 7.0, y + 3.0, 1.0, 12.0, shade);
        }
    }
    for dx in p.sideways() {
        for i in 0..24 {
            p.r((rnd(i) * W).floor() + dx, 32.0 + (rnd(i + 3) * 44.0).floor(), 3.0, 1.0, "8a7c66");
        }
    }
    // Cut blocks stacked on the right; one carries a glowing rune.
    for (bx, by) in [(118.0, 70.0), (132.0, 70.0), (125.0, 58.0)] {
        p.r(bx, by, 14.0, 12.0, "c4beb0");
        p.r(bx, by, 14.0, 1.0, "e0dacc");
        p.r(bx + 12.0, by, 2.0, 12.0, "9a9488");
    }
    p.glow(132.0, 64.0, 5.0 + (t * 2.0).sin() * 1.5, hex("5ad0f0"));
    p.r(131.0, 62.0, 2.0, 4.0, "5ad0f0");
    p.r(130.0, 63.0, 4.0, 2.0, "5ad0f0");
    // A wooden crane lowering a block, swaying a little.
    p.r(20.0, 30.0, 3.0, 52.0, "7a5230");
    p.r(20.0, 30.0, 34.0, 3.0, "7a5230");
    for i in 0..10 {
        p.r(23.0 + i as f32, 33.0 + i as f32, 1.0, 1.0, "6a4428");
    }
    let sway = ((t * 0.8).sin() * 1.0).round();
    p.r(50.0, 33.0, 1.0, 18.0, "3e3226");
    p.r(45.0 + sway, 51.0, 12.0, 8.0, "c4beb0");
    p.r(45.0 + sway, 51.0, 12.0, 1.0, "e0dacc");
    p.ground("8a7c66", "a89a82", "6a5c48");
    for dx in p.sideways() {
        for i in 0..7 {
            p.r(8.0 + i as f32 * 22.0 + dx, 86.0 + (i % 3) as f32 * 3.0, 3.0, 2.0, "a89a82");
        }
    }
}

fn cliff(p: &Painter, t: f32) {
    p.bands(&["1a1e2e", "222838", "2a3244", "343e52", "3e4a60"], 10.0);
    p.r(0.0, 50.0, W, 50.0, "3e4a60");
    for dx in p.sideways() {
        for (cx, cy, rx) in [(20.0, 14.0, 30.0), (70.0, 8.0, 36.0), (124.0, 16.0, 34.0), (160.0, 6.0, 24.0)] {
            p.mound(cx + dx, cy + 8.0, rx, 10.0, "2c3448");
            p.mound(cx + 6.0 + dx, cy + 10.0, rx * 0.7, 6.0, "3a4458");
        }
    }
    // Lightning out at sea every few seconds, lighting up the sky.
    let flash = t.rem_euclid(7.0) < 0.25;
    if flash {
        p.ra(p.a.x0, p.a.y0, p.a.x1 - p.a.x0, 56.0 - p.a.y0, "c8d0ff", 0.12);
        p.glow(67.0, 38.0, 22.0, hex("fff2a8"));
        let bolt = [(70.0, 20.0), (66.0, 28.0), (72.0, 28.0), (64.0, 42.0), (70.0, 42.0), (62.0, 56.0)];
        for w in bolt.windows(2) {
            let ((x0, y0), (x1, y1)): ((f32, f32), (f32, f32)) = (w[0], w[1]);
            let n = (x1 - x0).abs().max((y1 - y0).abs());
            for k in 0..=n as i32 {
                let f = k as f32 / n;
                p.r((x0 + (x1 - x0) * f).round(), (y0 + (y1 - y0) * f).round(), 2.0, 1.0, "fff2a8");
            }
        }
    }
    // The sea to the horizon, with whitecaps rolling in.
    p.r(0.0, 56.0, W, 26.0, "24405a");
    p.r(0.0, 56.0, W, 1.0, "34506a");
    let span = p.a.x1 - p.a.x0 + 10.0;
    for dx in p.sideways() {
        for i in 0..14 {
            let x = (i as f32 * 23.0 + dx - p.a.x0 + t * 6.0).rem_euclid(span) + p.a.x0 - 6.0;
            p.r(x, 60.0 + (i * 7 % 18) as f32, 6.0, 1.0, "6a90b0");
        }
    }
    // A low rocky headland on the right, running off the edge, with waves
    // breaking at its foot.
    let right = p.a.x1;
    p.r(112.0, 58.0, right - 112.0, 24.0, "34343e");
    p.r(118.0, 54.0, right - 118.0, 4.0, "34343e");
    p.r(108.0, 66.0, 6.0, 16.0, "34343e");
    p.r(118.0, 54.0, right - 118.0, 1.0, "4a4a56");
    for i in 0..5 {
        p.r(114.0 + i as f32 * 9.0, 60.0 + (i % 3) as f32 * 6.0, 5.0, 1.0, "2a2a32");
    }
    for i in 0..4 {
        let h = 3.0 + ((t * 3.0 + i as f32).sin() > 0.0) as i32 as f32;
        p.mound(106.0 + i as f32 * 3.0, 70.0 + (i % 2) as f32, 3.0, h, "c8dceb");
    }
    // The lighthouse, its beam sweeping out to sea and back.
    p.r(141.0, 32.0, 8.0, 22.0, "e8e4d4");
    p.r(146.0, 32.0, 3.0, 22.0, "c8c4b4");
    for sy in [36.0, 44.0] {
        p.r(141.0, sy, 8.0, 3.0, "d04040");
    }
    p.r(139.0, 30.0, 12.0, 2.0, "3a3a48");
    p.r(140.0, 25.0, 10.0, 5.0, "3a3a48");
    p.r(142.0, 26.0, 6.0, 3.0, "fff2a8");
    p.mound(145.0, 25.0, 5.0, 3.0, "3a3a48");
    p.glow(145.0, 27.0, 14.0, hex("fff2a8"));
    let sweep = (t * 0.8).sin();
    let (dir, len) = if sweep > 0.0 { (-1.0, 40.0 * sweep) } else { (1.0, -12.0 * sweep) };
    for k in 0..len as i32 {
        let k = k as f32;
        let half = (0.5 + k * 0.15).round();
        let x = if dir < 0.0 { 141.0 - k * 1.5 - 2.0 } else { 149.0 + k * 1.5 };
        p.ra(x, 27.0 - half, 2.0, 1.0 + half * 2.0, "fff2a8", 0.14);
    }
    p.ground("3a3a46", "4e4e5c", "2a2a34");
    for dx in p.sideways() {
        for i in 0..6 {
            p.r(8.0 + i as f32 * 26.0 + dx, 84.0 + (i % 2) as f32 * 4.0, 7.0, 2.0, "2e4a3a");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_has_a_name() {
        let names: Vec<_> = all().map(name).collect();
        assert_eq!(names.len(), Species::count() + 1);
        assert!(names.iter().all(|n| !n.is_empty()));
        assert!(all().all(|s| text_fits(short_name(s))));
        assert_eq!(name(Some(Species::named("Dragon"))), "Dragon's Peak");
    }

    #[test]
    fn underground_scenes_are_sheltered() {
        let indoors: Vec<_> =
            Species::all().filter(|s| !outdoors(Some(*s))).map(|s| s.info().id.as_str()).collect();
        assert_eq!(indoors, ["Goblin", "Kobold", "Skeleton", "Imp", "Mimic"]);
        assert!(outdoors(None));
    }

    /// Thumbnail labels must fit under a 48-pixel thumbnail.
    fn text_fits(s: &str) -> bool {
        crate::art::text_width(s) <= 36.0
    }
}
