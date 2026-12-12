//! Seasons and weather. Both follow the clock, like the time of day, so they
//! need no saving and carry on while the game is closed.
//!
//! Each season lasts four hours, so a full year passes every 16 hours. The
//! weather is rolled afresh whenever the time of day changes (every 15
//! minutes), with odds that depend on the season.

use crate::art::View;
use crate::pet::PERIOD_SECS;
use crate::scenery::{self, Scene};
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
// Both functions draw in play-area coordinates (scenery::W x scenery::H), and
// do nothing in indoor scenes.

const W: f32 = scenery::W;
const H: f32 = scenery::H;
/// Top of the ground, matching the scenery.
const G: f32 = 82.0;

/// Deterministic pseudo-random number in 0..1.
fn rnd(i: u32) -> f32 {
    (mix(i as u64) >> 40) as f32 / (1u64 << 24) as f32
}

fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::new(r, g, b, a)
}

/// Seasonal ground cover, drawn behind the pet.
pub fn draw_ground(v: &View, scene: Scene, season: Season) {
    if !scenery::outdoors(scene) {
        return;
    }
    match season {
        Season::Winter => {
            v.rect(0.0, G, W, 2.0, rgba(0.94, 0.96, 1.0, 1.0));
            for i in 0..40 {
                let x = (rnd(i) * W).floor();
                let y = G + 2.0 + (rnd(i + 500) * (H - G - 2.0)).floor();
                v.rect(x, y, 2.0, 1.0, rgba(0.94, 0.96, 1.0, 0.85));
            }
        }
        Season::Autumn => {
            let cols = [(0.85, 0.51, 0.17), (0.71, 0.33, 0.16), (0.88, 0.69, 0.25)];
            for i in 0..18 {
                let (r, g, b) = cols[i as usize % 3];
                let x = (rnd(i + 900) * (W - 2.0)).floor();
                let y = G + (rnd(i + 950) * (H - G - 1.0)).floor();
                v.rect(x, y, 2.0, 1.0, rgba(r, g, b, 1.0));
            }
        }
        _ => {}
    }
}

/// Sky tints, falling rain, snow, leaves or petals, and lightning. Drawn in
/// front of the pet.
pub fn draw_sky(v: &View, scene: Scene, season: Season, weather: Weather, t: f32) {
    if !scenery::outdoors(scene) {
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
        v.rect(0.0, 0.0, W, H, c);
    }

    match weather {
        Weather::Rain | Weather::Storm => {
            let (n, speed) = if weather == Weather::Storm { (110, 150.0) } else { (60, 110.0) };
            let drop = rgba(0.7, 0.8, 1.0, 0.6);
            for i in 0..n {
                let s = speed * (0.85 + rnd(i + 200) * 0.3);
                let y = (rnd(i + 100) + t * s / H).fract() * (H - 3.0);
                let x = (rnd(i) * W - y * 0.25).rem_euclid(W);
                v.rect(x, y, 1.0, 3.0, drop);
            }
        }
        Weather::Snow => {
            for i in 0..55 {
                let s = 8.0 + rnd(i + 200) * 8.0;
                let y = (rnd(i + 100) + t * s / H).fract() * (H - 1.0);
                let x = (rnd(i) * W + (t * 0.9 + i as f32).sin() * 3.0).rem_euclid(W - 1.0);
                v.rect(x, y, 1.0, 1.0, rgba(1.0, 1.0, 1.0, 0.9));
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
    for i in 0..drifting.len() as u32 * 4 {
        let (r, g, b) = drifting[i as usize % drifting.len()];
        let s = 6.0 + rnd(i + 700) * 6.0;
        let y = (rnd(i + 600) + t * s / H).fract() * (G - 1.0);
        let x = (rnd(i + 650) * W + t * 4.0 + (t * 1.3 + i as f32).sin() * 6.0).rem_euclid(W - 2.0);
        let w = if (t * 2.0 + i as f32).sin() > 0.0 { 2.0 } else { 1.0 };
        v.rect(x, y, w, 1.0, rgba(r, g, b, 1.0));
    }

    // Lightning: about every other six-second window, a double flash.
    if weather == Weather::Storm {
        let window = (t / 6.0).floor();
        let into = t - window * 6.0;
        if rnd(window as u32 + 3000) < 0.5 && (into < 0.1 || (0.2..0.28).contains(&into)) {
            v.rect(0.0, 0.0, W, H, rgba(1.0, 1.0, 0.95, 0.55));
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
