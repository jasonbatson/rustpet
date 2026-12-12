//! Play-area backgrounds. The Meadow is always available; each species
//! unlocks a themed scene the first time one hatches.
//!
//! Scenes are drawn procedurally in local coordinates: 160 x 100, with the
//! ground starting at y = 82 (the pet stands at y = 84).

use crate::art::{hex, View};
use crate::pet::Species;
use macroquad::prelude::Color;
use std::f32::consts::PI;

pub const W: f32 = 160.0;
pub const H: f32 = 100.0;
/// Top of the ground.
const G: f32 = 82.0;

/// `None` is the default Meadow.
pub type Scene = Option<Species>;

/// Every scene, in picker order.
pub fn all() -> impl Iterator<Item = Scene> {
    std::iter::once(None).chain(Species::ALL.iter().map(|s| Some(*s)))
}

pub fn name(scene: Scene) -> &'static str {
    match scene {
        None => "Meadow",
        Some(Species::Goblin) => "Goblin Cave",
        Some(Species::Slime) => "Slime Swamp",
        Some(Species::Kobold) => "Kobold Mine",
        Some(Species::Orc) => "Orc War Camp",
        Some(Species::Skeleton) => "Skeleton Crypt",
        Some(Species::Imp) => "Imp Inferno",
        Some(Species::Myconid) => "Mushroom Grove",
        Some(Species::Troll) => "Troll Bridge",
        Some(Species::Mimic) => "Treasure Vault",
        Some(Species::Dragon) => "Dragon's Peak",
    }
}

/// Short label for the picker thumbnails.
pub fn short_name(scene: Scene) -> &'static str {
    match scene {
        None => "Meadow",
        Some(Species::Goblin) => "Cave",
        Some(Species::Slime) => "Swamp",
        Some(Species::Kobold) => "Mine",
        Some(Species::Orc) => "War camp",
        Some(Species::Skeleton) => "Crypt",
        Some(Species::Imp) => "Inferno",
        Some(Species::Myconid) => "Grove",
        Some(Species::Troll) => "Bridge",
        Some(Species::Mimic) => "Vault",
        Some(Species::Dragon) => "Peak",
    }
}

/// Whether the scene is under open sky, so weather and seasons show.
pub fn outdoors(scene: Scene) -> bool {
    !matches!(
        scene,
        Some(Species::Goblin | Species::Kobold | Species::Skeleton | Species::Imp | Species::Mimic)
    )
}

/// Draw `scene` into `v`, a view whose origin is the play area's top-left.
pub fn draw(v: &View, scene: Scene, t: f32) {
    let p = Painter { v };
    match scene {
        None => meadow(&p, t),
        Some(Species::Goblin) => cave(&p, t),
        Some(Species::Slime) => swamp(&p, t),
        Some(Species::Kobold) => mine(&p, t),
        Some(Species::Orc) => war_camp(&p, t),
        Some(Species::Skeleton) => crypt(&p, t),
        Some(Species::Imp) => inferno(&p, t),
        Some(Species::Myconid) => grove(&p, t),
        Some(Species::Troll) => bridge(&p, t),
        Some(Species::Mimic) => vault(&p, t),
        Some(Species::Dragon) => peak(&p, t),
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
}

impl Painter<'_> {
    /// Rectangle clipped to the scene.
    fn c(&self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        let (x0, y0) = (x.round().max(0.0), y.round().max(0.0));
        let (x1, y1) = ((x + w).round().min(W), (y + h).round().min(H));
        if x1 > x0 && y1 > y0 {
            self.v.rect(x0, y0, x1 - x0, y1 - y0, col);
        }
    }

    fn r(&self, x: f32, y: f32, w: f32, h: f32, col: &str) {
        self.c(x, y, w, h, hex(col));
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

    fn clouds(&self, t: f32, col: &str) {
        for (i, cx) in [20.0, 95.0, 150.0].iter().enumerate() {
            let x = (cx + t * (2.0 + i as f32)) % (W + 40.0) - 20.0;
            let y = 8.0 + i as f32 * 9.0;
            self.r(x, y, 18.0, 4.0, col);
            self.r(x + 4.0, y - 3.0, 9.0, 3.0, col);
        }
    }

    /// Ground strip with a lighter top edge and scattered specks.
    fn ground(&self, col: &str, edge: &str, speck: &str) {
        self.r(0.0, G, W, H - G, col);
        self.r(0.0, G, W, 1.0, edge);
        for i in 0..20 {
            let x = (i * 37 % 160) as f32;
            let y = G + 2.0 + (i * 13 % 14) as f32;
            self.r(x, y, 2.0, 1.0, speck);
        }
    }

    /// Brick wall filling the scene down to the ground.
    fn bricks(&self, base: &str, brick: &str) {
        self.r(0.0, 0.0, W, G, base);
        for row in 0..11 {
            let y = row as f32 * 8.0;
            let off = if row % 2 == 0 { 0.0 } else { -6.0 };
            let mut x = off;
            while x < W {
                self.r(x, y, 11.0, 7.0, brick);
                x += 12.0;
            }
        }
    }
}

// ------------------------------------------------------------ scenes

fn meadow(p: &Painter, t: f32) {
    p.r(0.0, 0.0, W, H, "8ecbf0");
    p.r(0.0, 30.0, W, 20.0, "a6d8f4");
    p.clouds(t, "ffffff");
    // Rolling hills, one pixel column at a time.
    for x in 0..W as i32 {
        let xf = x as f32;
        let h = (12.0 + 5.0 * (xf / 14.0).sin() + 3.0 * (xf / 5.3 + 1.0).sin()).round();
        p.r(xf, G + 2.0 - h, 1.0, h, "6fb85a");
    }
    p.ground("4e9a3a", "4e9a3a", "3c7d2c");
}

fn cave(p: &Painter, t: f32) {
    p.r(0.0, 0.0, W, H, "2e241e");
    for i in 0..6 {
        p.r(0.0, i as f32 * 14.0, W, 7.0, "34291f");
    }
    for i in 0..40 {
        p.r(rnd(i) * W, rnd(i + 99) * 78.0, 3.0, 2.0, "241c17");
    }
    for i in 0..9 {
        let x = i as f32 * 18.0 + rnd(i + 7) * 8.0;
        p.itri(x, 0.0, 8.0 + rnd(i + 3) * 14.0, 0.35, "4a3a2e");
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
    for i in 0..32 {
        let x = i as f32 * 5.0 + rnd(i) * 3.0;
        let h = 6.0 + rnd(i + 40) * 10.0;
        p.r(x, 74.0 - h, 1.0, h, "4a6a3a");
    }
    p.r(0.0, 72.0, W, 10.0, "3e6a62");
    for i in 0..8 {
        let x = (i as f32 * 23.0 + t * 6.0) % W;
        p.r(x, 74.0 + (i % 3) as f32 * 2.0, 6.0, 1.0, "5a8a80");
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
    for i in 0..40 {
        p.r(rnd(i) * W, rnd(i + 50) * 78.0, 4.0, 2.0, "201c24");
    }
    let gems = ["e04050", "40c0e0", "f0d040", "70e070"];
    for i in 0..8 {
        let (x, y) = (rnd(i + 200) * W, 18.0 + rnd(i + 300) * 56.0);
        p.r(x, y, 2.0, 2.0, gems[i as usize % gems.len()]);
        if (t * 2.0 + i as f32).sin() > 0.8 {
            p.r(x, y, 1.0, 1.0, "ffffff");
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
    for x in (0..W as i32).step_by(8) {
        p.r(x as f32, 87.0, 3.0, 9.0, "5a4022");
    }
    p.r(0.0, 88.0, W, 1.0, "8a8a96");
    p.r(0.0, 94.0, W, 1.0, "8a8a96");
}

fn war_camp(p: &Painter, t: f32) {
    p.bands(&["c8603a", "d8703e", "e88a48", "f0a058", "f4b468"], 12.0);
    p.r(0.0, 60.0, W, 40.0, "f4b468");
    p.r(118.0, 26.0, 12.0, 12.0, "ffd890");
    for (x, h) in [(20.0, 30.0), (60.0, 38.0), (105.0, 28.0), (150.0, 34.0)] {
        p.tri(x, 62.0 - h, h, 1.1, "7a3a3a");
    }
    // Palisade.
    for x in (0..W as i32).step_by(5) {
        let x = x as f32;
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
    for i in 0..12 {
        let i = i as f32;
        p.r(i, i, 1.0, 1.0, "8a8a98");
        p.r(W - 1.0 - i, i, 1.0, 1.0, "8a8a98");
    }
    for i in 0..8 {
        let i = i as f32;
        p.r(i * 1.5, 8.0 - i, 1.0, 1.0, "8a8a98");
        p.r(W - 1.0 - i * 1.5, 8.0 - i, 1.0, 1.0, "8a8a98");
    }
    p.r(0.0, G, W, H - G, "2a2a36");
    for x in (0..W as i32).step_by(20) {
        p.r(x as f32, G, 1.0, H - G, "22222c");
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
    for i in 0..10 {
        let x = (i as f32 * 17.0 + t * 10.0) % W;
        p.r(x, 72.0 + (i % 3) as f32 * 3.0, 6.0, 1.0, "ffc040");
    }
    for i in 0..14 {
        let phase = (t * 0.3 + rnd(i)).fract();
        let x = rnd(i + 5) * W + (t + i as f32).sin() * 3.0;
        p.r(x, 80.0 - phase * 78.0, 1.0, 1.0, "ffa040");
    }
    p.ground("2a1a18", "3a2420", "1e1210");
    for i in 0..5 {
        p.r(10.0 + i as f32 * 33.0, 89.0 + (i % 2) as f32 * 4.0, 6.0, 1.0, "c04010");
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
    for i in 0..16 {
        let x = rnd(i) * W + (t * 0.5 + i as f32).sin() * 4.0;
        let y = 14.0 + rnd(i + 20) * 60.0 + (t * 0.7 + i as f32).cos() * 3.0;
        if (t * 1.5 + i as f32).sin() > -0.3 {
            p.r(x, y, 1.0, 1.0, if i % 2 == 0 { "a0ffb0" } else { "ffe080" });
        }
    }
    p.ground("2a4a2a", "3a6a32", "22401f");
    for i in 0..6 {
        let x = 8.0 + i as f32 * 27.0;
        p.r(x, G - 2.0, 1.0, 2.0, "e8dcc0");
        p.r(x - 1.0, G - 3.0, 3.0, 1.0, "d04040");
    }
}

fn bridge(p: &Painter, t: f32) {
    p.r(0.0, 0.0, W, H, "9aaabb");
    p.r(0.0, 0.0, W, 15.0, "8a9aac");
    p.clouds(t, "c0c8d0");
    p.mound(40.0, 66.0, 50.0, 14.0, "6a7a6a");
    p.mound(130.0, 66.0, 44.0, 10.0, "6a7a6a");
    p.r(0.0, 64.0, W, G - 64.0, "4a6a8a");
    for i in 0..8 {
        let x = (i as f32 * 21.0 - t * 8.0).rem_euclid(W);
        p.r(x, 67.0 + (i % 4) as f32 * 3.0, 7.0, 1.0, "6a8aaa");
    }
    // Stone bridge: railing, deck, then an arch between two pillars.
    p.r(0.0, 10.0, W, 2.0, "5e5e68");
    for x in (0..W as i32).step_by(12) {
        p.r(x as f32, 6.0, 2.0, 4.0, "5e5e68");
    }
    p.r(0.0, 12.0, W, 8.0, "7a7a84");
    for x in 0..W as i32 {
        let xf = x as f32;
        let bottom = if xf < 22.0 || xf >= 138.0 {
            G
        } else {
            24.0 + 40.0 * (1.0 - (PI * (xf - 22.0) / 116.0).sin())
        };
        p.r(xf, 20.0, 1.0, bottom - 20.0, "6e6e78");
    }
    for i in 0..30 {
        p.r(rnd(i) * W, 13.0 + rnd(i + 9) * 6.0, 3.0, 1.0, "5e5e68");
    }
    for x in [24.0, 40.0, 120.0, 136.0] {
        p.r(x, 28.0, 1.0, 6.0, "4a7a3a");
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
    for x in (0..W as i32).step_by(16) {
        p.r(x as f32, G, 1.0, H - G, "241e2c");
    }
    p.r(0.0, G, W, 1.0, "3e3448");
}

fn peak(p: &Painter, t: f32) {
    p.bands(&["3a3a7a", "5a4a8a", "8a5a9a", "c06a8a", "e08a7a", "f0b080"], 10.0);
    p.r(0.0, 60.0, W, 40.0, "f0c890");
    for (cx, h) in [(20.0, 46.0), (84.0, 58.0), (142.0, 42.0)] {
        let top = 74.0 - h;
        p.tri(cx, top, h, 1.0, "4a4a6a");
        p.tri(cx, top, 7.0, 1.0, "e8e8f8");
    }
    // Sea of clouds below the ledge.
    p.r(0.0, 70.0, W, 12.0, "f0e0e8");
    for i in 0..8 {
        let x = (i as f32 * 24.0 + t * 3.0) % (W + 20.0) - 10.0;
        p.mound(x, 72.0, 10.0, 4.0, "f8eef4");
    }
    p.ground("5a5260", "6a6270", "4a4250");
    for i in 0..6 {
        if (t * 2.0 + i as f32).sin() > 0.3 {
            p.r(12.0 + i as f32 * 26.0, 87.0 + (i % 3) as f32 * 3.0, 1.0, 1.0, "f2c94c");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_has_a_name() {
        let names: Vec<_> = all().map(name).collect();
        assert_eq!(names.len(), Species::ALL.len() + 1);
        assert!(names.iter().all(|n| !n.is_empty()));
        assert!(all().all(|s| text_fits(short_name(s))));
    }

    /// Thumbnail labels must fit under a 48-pixel thumbnail.
    fn text_fits(s: &str) -> bool {
        crate::art::text_width(s) <= 48.0
    }
}
