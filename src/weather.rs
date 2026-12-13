//! Seasons and weather. Both follow the clock, like the time of day, so they
//! need no saving and carry on while the game is closed.
//!
//! Each season lasts four hours, so a full year passes every 16 hours. The
//! weather is rolled afresh whenever the time of day changes (every 15
//! minutes), with odds that depend on the season.

use crate::art::{hex, View};
use crate::pet::{Species, TimeOfDay, PERIOD_SECS};
use crate::scenery::{self, Area, Scene};
use macroquad::prelude::Color;

/// Length of one season, in seconds.
pub const SEASON_SECS: u64 = 4 * 3600;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Season {
    #[default]
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub fn at(secs: u64) -> Season {
        match (secs / SEASON_SECS) % 4 {
            0 => Season::Spring,
            1 => Season::Summer,
            2 => Season::Autumn,
            _ => Season::Winter,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Season::Spring => "Spring",
            Season::Summer => "Summer",
            Season::Autumn => "Autumn",
            Season::Winter => "Winter",
        }
    }

    /// Said when the season changes.
    pub fn announce(self) -> &'static str {
        match self {
            Season::Spring => "Spring is here!",
            Season::Summer => "Summer has arrived!",
            Season::Autumn => "Autumn leaves are falling.",
            Season::Winter => "Winter has come!",
        }
    }

    /// Chance of each kind of weather, in percent.
    fn odds(self) -> &'static [(Weather, u64)] {
        match self {
            Season::Spring => &[(Weather::Clear, 40), (Weather::Cloudy, 25), (Weather::Rain, 30), (Weather::Storm, 5)],
            Season::Summer => &[(Weather::Clear, 60), (Weather::Cloudy, 15), (Weather::Rain, 10), (Weather::Storm, 15)],
            Season::Autumn => &[(Weather::Clear, 30), (Weather::Cloudy, 35), (Weather::Rain, 30), (Weather::Storm, 5)],
            Season::Winter => &[(Weather::Clear, 30), (Weather::Cloudy, 30), (Weather::Snow, 40)],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Weather {
    #[default]
    Clear,
    Cloudy,
    Rain,
    Storm,
    Snow,
}

impl Weather {
    /// The weather at a Unix time. It stays the same for a whole time-of-day
    /// period.
    pub fn at(secs: u64) -> Weather {
        let period = secs / PERIOD_SECS;
        let mut roll = mix(period) % 100;
        for &(w, pct) in Season::at(secs).odds() {
            if roll < pct {
                return w;
            }
            roll -= pct;
        }
        Weather::Clear
    }

    pub fn name(self) -> &'static str {
        match self {
            Weather::Clear => "Clear skies",
            Weather::Cloudy => "Cloudy",
            Weather::Rain => "Raining",
            Weather::Storm => "Stormy",
            Weather::Snow => "Snowing",
        }
    }

    /// Said when the weather changes.
    pub fn announce(self) -> &'static str {
        match self {
            Weather::Clear => "The sky is clearing up.",
            Weather::Cloudy => "Clouds are rolling in.",
            Weather::Rain => "It's starting to rain.",
            Weather::Storm => "A storm is brewing!",
            Weather::Snow => "It's snowing!",
        }
    }

    pub fn wet(self) -> bool {
        matches!(self, Weather::Rain | Weather::Storm)
    }
}

/// Scramble a number (splitmix64), for weather that looks random but is the
/// same every time for a given period.
fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

// ------------------------------------------------------------ drawing
//
// Everything is drawn in play-area coordinates (scenery::W x scenery::H),
// filling the scene's `Area`. Outdoors, the weather fills the whole scene. Indoors, the sky shows through
// an opening (a hole in the roof or a barred window): rain and snow fall
// through holes, daylight streams in, and lightning flashes through.

const W: f32 = scenery::W;
const H: f32 = scenery::H;
/// Top of the ground, matching the scenery.
const G: f32 = 82.0;
/// In a hot scene, falling rain and snow turn to steam below this height.
const STEAM_Y: f32 = 56.0;

/// Deterministic pseudo-random number in 0..1.
fn rnd(i: u32) -> f32 {
    (mix(i as u64) >> 40) as f32 / (1u64 << 24) as f32
}

fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::new(r, g, b, a)
}

/// About every other six-second window of a storm, a double flash.
pub fn lightning(t: f32) -> bool {
    let window = (t / 6.0).floor();
    let into = t - window * 6.0;
    rnd(window as u32 + 3000) < 0.5 && (into < 0.1 || (0.2..0.28).contains(&into))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A gap in the roof, at the top of the scene. Rain and snow fall through.
    Hole,
    /// A barred window in the wall.
    Window,
}

/// Where an indoor scene opens onto the sky.
#[derive(Clone, Copy)]
struct Opening {
    kind: Kind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// Colour of the surrounding rock or stone frame.
    rim: &'static str,
    /// Rain and snow turn to steam on the way down.
    hot: bool,
}

const fn hole(x: f32, w: f32, h: f32, rim: &'static str, hot: bool) -> Opening {
    Opening { kind: Kind::Hole, x, y: 0.0, w, h, rim, hot }
}

const fn window(x: f32, y: f32, w: f32, h: f32, rim: &'static str) -> Opening {
    Opening { kind: Kind::Window, x, y, w, h, rim, hot: false }
}

/// A crack in the cave roof.
const CAVE: [Opening; 1] = [hole(62.0, 22.0, 6.0, "4a3a2e", false)];
/// An air shaft above the mine's roof beam.
const MINE: [Opening; 1] = [hole(110.0, 10.0, 8.0, "201c24", false)];
/// A fissure high in the inferno's rock ceiling.
const INFERNO: [Opening; 1] = [hole(72.0, 18.0, 5.0, "1a0606", true)];
const CRYPT: [Opening; 1] = [window(72.0, 12.0, 16.0, 20.0, "5a5a6a")];
const VAULT: [Opening; 2] = [window(58.0, 8.0, 10.0, 14.0, "4a4058"), window(92.0, 8.0, 10.0, 14.0, "4a4058")];

fn openings(scene: Scene) -> &'static [Opening] {
    match scene {
        Some(Species::Goblin) => &CAVE,
        Some(Species::Kobold) => &MINE,
        Some(Species::Imp) => &INFERNO,
        Some(Species::Skeleton) => &CRYPT,
        Some(Species::Mimic) => &VAULT,
        _ => &[],
    }
}

/// The openings of `scene` drawn in `a`: holes in the roof move up to the
/// top, however tall the area.
fn placed(scene: Scene, a: Area) -> impl Iterator<Item = Opening> {
    openings(scene).iter().map(move |o| match o.kind {
        Kind::Hole => Opening { y: o.y + a.y0, ..*o },
        Kind::Window => *o,
    })
}

/// The colour of the sky seen through an opening.
fn sky_colour(tod: TimeOfDay, weather: Weather) -> Color {
    let (r, g, b) = match tod {
        TimeOfDay::Morning => (0.96, 0.72, 0.54),
        TimeOfDay::Midday => (0.56, 0.80, 0.94),
        TimeOfDay::Dusk => (0.54, 0.29, 0.48),
        TimeOfDay::Night => (0.08, 0.10, 0.20),
    };
    let ((gr, gg, gb), k) = match weather {
        Weather::Clear => ((r, g, b), 0.0),
        Weather::Cloudy => ((0.55, 0.58, 0.64), 0.45),
        Weather::Rain => ((0.36, 0.40, 0.48), 0.6),
        Weather::Storm => ((0.16, 0.17, 0.23), 0.75),
        Weather::Snow => ((0.78, 0.82, 0.88), 0.45),
    };
    let dark = if tod == TimeOfDay::Night { 0.3 } else { 1.0 };
    let mix = |a: f32, b: f32| a + (b * dark - a) * k;
    rgba(mix(r, gr), mix(g, gg), mix(b, gb), 1.0)
}

/// Seasonal ground cover outdoors, or the openings onto the sky indoors.
/// Drawn behind the pet.
pub fn draw_back(v: &View, a: Area, scene: Scene, secs: u64, t: f32) {
    let season = Season::at(secs);
    if !scenery::outdoors(scene) {
        for o in placed(scene, a) {
            draw_opening(v, &o, TimeOfDay::at(secs), season, Weather::at(secs), t);
        }
        return;
    }
    let sideways = || a.tiles(W, H).filter(|(_, dy)| *dy == 0.0).map(|(dx, _)| dx);
    match season {
        Season::Winter => {
            a.clip(v, a.x0, G, a.x1 - a.x0, 2.0, rgba(0.94, 0.96, 1.0, 1.0));
            for dx in sideways() {
                for i in 0..40 {
                    let x = (rnd(i) * W).floor() + dx;
                    let y = G + 2.0 + (rnd(i + 500) * (H - G - 2.0)).floor();
                    a.clip(v, x, y, 2.0, 1.0, rgba(0.94, 0.96, 1.0, 0.85));
                }
            }
        }
        Season::Autumn => {
            let cols = [(0.85, 0.51, 0.17), (0.71, 0.33, 0.16), (0.88, 0.69, 0.25)];
            for dx in sideways() {
                for i in 0..18 {
                    let (r, g, b) = cols[i as usize % 3];
                    let x = (rnd(i + 900) * (W - 2.0)).floor() + dx;
                    let y = G + (rnd(i + 950) * (H - G - 1.0)).floor();
                    a.clip(v, x, y, 2.0, 1.0, rgba(r, g, b, 1.0));
                }
            }
        }
        _ => {}
    }
}

fn draw_opening(v: &View, o: &Opening, tod: TimeOfDay, season: Season, weather: Weather, t: f32) {
    let white = rgba(0.94, 0.96, 1.0, 1.0);
    let rim = hex(o.rim);
    v.rect(o.x, o.y, o.w, o.h, sky_colour(tod, weather));

    // A few stars on a clear night.
    if tod == TimeOfDay::Night && weather == Weather::Clear {
        for i in 0..3 {
            let x = o.x + 1.0 + (rnd(i + 40 + o.x as u32) * (o.w - 2.0)).floor();
            let y = o.y + 1.0 + (rnd(i + 60 + o.x as u32) * (o.h - 3.0)).floor();
            if (t * 0.7 + i as f32 * 2.1).sin() > -0.5 {
                v.rect(x, y, 1.0, 1.0, rgba(1.0, 0.96, 0.75, 1.0));
            }
        }
    }

    // Rain or snow seen through the opening.
    match weather {
        Weather::Rain | Weather::Storm => {
            for i in 0..(o.w as u32 / 2) {
                let s = 110.0 + rnd(i + 200) * 40.0;
                let y = o.y + ((rnd(i + 100) + t * s / H).fract() * (o.h - 2.0)).floor();
                let x = o.x + (rnd(i + o.x as u32) * o.w - (y - o.y) * 0.25).rem_euclid(o.w);
                v.rect(x, y, 1.0, 2.0, rgba(0.75, 0.82, 1.0, 0.7));
            }
        }
        Weather::Snow => {
            for i in 0..(o.w as u32 / 2) {
                let s = 8.0 + rnd(i + 200) * 6.0;
                let y = o.y + ((rnd(i + 100) + t * s / o.h.max(8.0)).fract() * (o.h - 1.0)).floor();
                let x = o.x + (rnd(i + o.x as u32) * o.w + (t + i as f32).sin() * 2.0).rem_euclid(o.w - 1.0);
                v.rect(x, y, 1.0, 1.0, white);
            }
        }
        _ => {}
    }
    if weather == Weather::Storm && lightning(t) {
        v.rect(o.x, o.y, o.w, o.h, rgba(1.0, 1.0, 0.95, 0.85));
    }

    match o.kind {
        Kind::Window => {
            // Stone frame, bars and sill.
            v.rect(o.x - 1.0, o.y - 1.0, o.w + 2.0, 1.0, rim);
            v.rect(o.x - 1.0, o.y, 1.0, o.h, rim);
            v.rect(o.x + o.w, o.y, 1.0, o.h, rim);
            let mut bx = o.x + 3.0;
            while bx < o.x + o.w - 1.0 {
                v.rect(bx, o.y, 1.0, o.h, rim);
                bx += 4.0;
            }
            v.rect(o.x - 2.0, o.y + o.h, o.w + 4.0, 2.0, rim);
            if season == Season::Winter {
                // Snow on the sill and frost in the corners.
                v.rect(o.x - 2.0, o.y + o.h - 1.0, o.w + 4.0, 1.0, white);
                let frost = rgba(0.9, 0.95, 1.0, 0.6);
                for (fx, fy) in [(o.x, o.y), (o.x + o.w - 2.0, o.y)] {
                    v.rect(fx, fy, 2.0, 1.0, frost);
                    v.rect(fx + if fx == o.x { 0.0 } else { 1.0 }, fy + 1.0, 1.0, 1.0, frost);
                }
            }
        }
        Kind::Hole => {
            // Jagged rock around the gap.
            v.rect(o.x - 1.0, o.y, 1.0, o.h, rim);
            v.rect(o.x + o.w, o.y, 1.0, o.h, rim);
            for i in 0..o.w as u32 {
                let d = (rnd(i + o.x as u32 * 7) * 3.0).floor();
                v.rect(o.x + i as f32, o.y + o.h - 1.0 - d, 1.0, d + 1.0, rim);
                if season == Season::Winter && i % 3 != 1 {
                    v.rect(o.x + i as f32, o.y + o.h - 1.0 - d, 1.0, 1.0, white);
                }
            }
            draw_fall(v, o, season, weather, t);
        }
    }
}

/// Rain and snow falling through a hole in the roof, with puddles and drifts
/// beneath it, or steam where it's hot.
fn draw_fall(v: &View, o: &Opening, season: Season, weather: Weather, t: f32) {
    let top = o.y + o.h;
    let floor = if o.hot { STEAM_Y } else { G };
    let (n, speed, col, len) = match weather {
        Weather::Rain => (4, 80.0, rgba(0.6, 0.72, 0.95, 0.7), 2.0),
        Weather::Storm => (7, 110.0, rgba(0.6, 0.72, 0.95, 0.7), 3.0),
        Weather::Snow => (6, 10.0, rgba(0.94, 0.96, 1.0, 0.95), 1.0),
        _ => (0, 0.0, rgba(0.0, 0.0, 0.0, 0.0), 0.0),
    };
    let base = o.x as u32 * 13;
    for i in 0..n {
        let s = speed * (0.8 + rnd(base + i + 300) * 0.4);
        let frac = (rnd(base + i + 320) + t * s / (floor - top)).fract();
        let y = top + frac * (floor - top - len);
        let sway = if weather == Weather::Snow { (t * 1.3 + i as f32).sin() * 2.0 } else { 0.0 };
        let x = o.x + 2.0 + (rnd(base + i + 340) * (o.w - 4.0)).floor() + sway;
        v.rect(x, y, 1.0, len, col);
        if !o.hot && weather.wet() && frac > 0.92 {
            v.rect(x - 1.0, G - 1.0, 1.0, 1.0, col);
            v.rect(x + 1.0, G - 1.0, 1.0, 1.0, col);
        }
    }

    if o.hot {
        // Anything that falls in hisses into steam.
        if n > 0 {
            for i in 0..5 {
                let phase = (t * 0.5 + rnd(base + i + 400)).fract();
                let x = o.x + rnd(base + i + 420) * o.w + (t * 1.7 + i as f32).sin() * 2.0;
                let y = STEAM_Y + 2.0 - phase * 26.0;
                v.rect(x, y, 2.0, 2.0, rgba(0.8, 0.8, 0.82, 0.45 * (1.0 - phase)));
            }
        }
        return;
    }
    if weather.wet() {
        // A puddle under the hole.
        v.rect(o.x - 2.0, G, o.w + 4.0, 1.0, rgba(0.45, 0.55, 0.75, 0.7));
        v.rect(o.x + 2.0, G + 1.0, o.w - 4.0, 1.0, rgba(0.45, 0.55, 0.75, 0.5));
    } else if season == Season::Winter {
        // A little drift of snow that has blown in.
        v.rect(o.x, G - 1.0, o.w, 1.0, rgba(0.94, 0.96, 1.0, 1.0));
        v.rect(o.x + 3.0, G - 2.0, o.w - 6.0, 1.0, rgba(0.94, 0.96, 1.0, 1.0));
    }
}

/// Outdoors: tints, falling rain, snow, leaves or petals, and lightning.
/// Indoors: daylight or moonlight streaming through the openings, and
/// lightning flickering through. Drawn in front of the pet.
pub fn draw_front(v: &View, a: Area, scene: Scene, secs: u64, t: f32) {
    let season = Season::at(secs);
    let weather = Weather::at(secs);
    if !scenery::outdoors(scene) {
        draw_beams(v, a, scene, TimeOfDay::at(secs), weather);
        if weather == Weather::Storm && lightning(t) {
            a.fill(v, rgba(0.85, 0.9, 1.0, 0.18));
        }
        return;
    }

    let season_tint = match season {
        Season::Spring => None,
        Season::Summer => Some(rgba(1.0, 0.9, 0.4, 0.06)),
        Season::Autumn => Some(rgba(0.9, 0.5, 0.15, 0.08)),
        Season::Winter => Some(rgba(0.75, 0.85, 1.0, 0.12)),
    };
    let weather_tint = match weather {
        Weather::Clear => None,
        Weather::Cloudy => Some(rgba(0.35, 0.38, 0.45, 0.18)),
        Weather::Rain => Some(rgba(0.25, 0.3, 0.4, 0.28)),
        Weather::Storm => Some(rgba(0.1, 0.1, 0.18, 0.4)),
        Weather::Snow => Some(rgba(0.85, 0.9, 1.0, 0.14)),
    };
    for c in [season_tint, weather_tint].into_iter().flatten() {
        a.fill(v, c);
    }

    // Rain and snow repeat the same 160 x 100 pattern across a bigger area.
    match weather {
        Weather::Rain | Weather::Storm => {
            let (n, speed) = if weather == Weather::Storm { (110, 150.0) } else { (60, 110.0) };
            let drop = rgba(0.7, 0.8, 1.0, 0.6);
            for (dx, dy) in a.tiles(W, H) {
                for i in 0..n {
                    let s = speed * (0.85 + rnd(i + 200) * 0.3);
                    let y = (rnd(i + 100) + t * s / H).fract() * (H - 3.0);
                    let x = (rnd(i) * W - y * 0.25).rem_euclid(W);
                    a.clip(v, x + dx, y + dy, 1.0, 3.0, drop);
                }
            }
        }
        Weather::Snow => {
            for (dx, dy) in a.tiles(W, H) {
                for i in 0..55 {
                    let s = 8.0 + rnd(i + 200) * 8.0;
                    let y = (rnd(i + 100) + t * s / H).fract() * (H - 1.0);
                    let x = (rnd(i) * W + (t * 0.9 + i as f32).sin() * 3.0).rem_euclid(W - 1.0);
                    a.clip(v, x + dx, y + dy, 1.0, 1.0, rgba(1.0, 1.0, 1.0, 0.9));
                }
            }
        }
        _ => {}
    }

    // Drifting autumn leaves and spring petals, unless the rain beats them down.
    let drifting: &[(f32, f32, f32)] = match season {
        Season::Autumn if !weather.wet() => &[(0.85, 0.51, 0.17), (0.71, 0.33, 0.16), (0.88, 0.69, 0.25)],
        Season::Spring if !weather.wet() => &[(0.97, 0.72, 0.82), (1.0, 0.86, 0.9)],
        _ => &[],
    };
    for (dx, dy) in a.tiles(W, G - 1.0) {
        for i in 0..drifting.len() as u32 * 4 {
            let (r, g, b) = drifting[i as usize % drifting.len()];
            let s = 6.0 + rnd(i + 700) * 6.0;
            let y = (rnd(i + 600) + t * s / H).fract() * (G - 1.0);
            let x = (rnd(i + 650) * W + t * 4.0 + (t * 1.3 + i as f32).sin() * 6.0).rem_euclid(W - 2.0);
            let w = if (t * 2.0 + i as f32).sin() > 0.0 { 2.0 } else { 1.0 };
            a.clip(v, x + dx, y + dy, w, 1.0, rgba(r, g, b, 1.0));
        }
    }

    if weather == Weather::Storm && lightning(t) {
        a.fill(v, rgba(1.0, 1.0, 0.95, 0.55));
    }
}

/// Shafts of light falling from each opening to the floor.
fn draw_beams(v: &View, a: Area, scene: Scene, tod: TimeOfDay, weather: Weather) {
    let (r, g, b, strength) = match tod {
        TimeOfDay::Morning => (1.0, 0.85, 0.6, 0.08),
        TimeOfDay::Midday => (1.0, 1.0, 0.85, 0.1),
        TimeOfDay::Dusk => (1.0, 0.6, 0.5, 0.06),
        TimeOfDay::Night => (0.6, 0.7, 1.0, 0.04),
    };
    let alpha = strength
        * match weather {
            Weather::Clear => 1.0,
            Weather::Cloudy | Weather::Snow => 0.6,
            Weather::Rain => 0.4,
            Weather::Storm => 0.2,
        };
    let col = rgba(r, g, b, alpha);
    for o in placed(scene, a) {
        let top = o.y + o.h + if o.kind == Kind::Window { 2.0 } else { 0.0 };
        let (slant, widen) = if o.kind == Kind::Window { (0.35, 0.06) } else { (0.0, 0.12) };
        for row in 0..(G - top) as i32 {
            let row = row as f32;
            let x0 = (o.x - row * widen + row * slant).max(a.x0);
            let x1 = (o.x + o.w + row * widen + row * slant).min(a.x1);
            if x1 > x0 {
                v.rect(x0.round(), top + row, (x1 - x0).round(), 1.0, col);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seasons_change_every_four_hours() {
        let year = 1_700_000_000 / (4 * SEASON_SECS) * (4 * SEASON_SECS);
        assert_eq!(Season::at(year), Season::Spring);
        assert_eq!(Season::at(year + SEASON_SECS - 1), Season::Spring);
        assert_eq!(Season::at(year + SEASON_SECS), Season::Summer);
        assert_eq!(Season::at(year + 2 * SEASON_SECS), Season::Autumn);
        assert_eq!(Season::at(year + 3 * SEASON_SECS), Season::Winter);
        assert_eq!(Season::at(year + 4 * SEASON_SECS), Season::Spring);
    }

    #[test]
    fn odds_add_up() {
        for s in [Season::Spring, Season::Summer, Season::Autumn, Season::Winter] {
            assert_eq!(s.odds().iter().map(|(_, p)| p).sum::<u64>(), 100, "{s:?}");
        }
    }

    #[test]
    fn weather_holds_for_a_period_and_suits_the_season() {
        let start = 1_700_000_000 / PERIOD_SECS * PERIOD_SECS;
        let mut seen = std::collections::HashSet::new();
        for p in 0..2000 {
            let at = start + p * PERIOD_SECS;
            let w = Weather::at(at);
            assert_eq!(w, Weather::at(at + PERIOD_SECS - 1), "changed mid-period");
            if w == Weather::Snow {
                assert_eq!(Season::at(at), Season::Winter, "snow outside winter");
            }
            seen.insert(w);
        }
        assert_eq!(seen.len(), 5, "every kind of weather turns up");
    }
}
