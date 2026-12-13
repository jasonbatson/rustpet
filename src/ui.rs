//! Visual state and layout shared by input and drawing.

use crate::art::{Art, VW};
use crate::audio::{Audio, Sfx, Tune};
use crate::journal::Journal;
use crate::pet::{self, Pet, Phase, Reaction, Stage};
use crate::scene::need;
use crate::weather::{self, Season, Weather};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::PI;

// Layout, in virtual pixels.
pub const PLAY_Y: f32 = 50.0;
pub const PLAY_H: f32 = 100.0;
pub const GROUND_Y: f32 = 134.0;
pub const MSG_Y: f32 = 153.0;
pub const BTN_Y: f32 = 162.0;
pub const BTN_W: f32 = 39.0;
pub const BTN_H: f32 = 36.0;

pub const BUTTONS: [(&str, &str, KeyCode, KeyCode); 4] = [
    ("FEED", "ico_feed", KeyCode::Key1, KeyCode::F),
    ("PLAY", "ico_play", KeyCode::Key2, KeyCode::P),
    ("CLEAN", "ico_clean", KeyCode::Key3, KeyCode::C),
    ("MEDS", "ico_meds", KeyCode::Key4, KeyCode::M),
];

/// Journal shortcuts in the top-left corner of the play area.
pub const BOOK_RECT: Rect = Rect { x: 2.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
pub const GRAVES_RECT: Rect = Rect { x: 15.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
pub const SCENES_RECT: Rect = Rect { x: 28.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
pub const STATS_RECT: Rect = Rect { x: 41.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
pub const TROPHY_RECT: Rect = Rect { x: 67.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
pub const SETTINGS_RECT: Rect = Rect { x: 80.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
/// Music on/off button, beside the journal shortcuts.
pub const MUSIC_RECT: Rect = Rect { x: 54.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };

/// The icon row along the top of the play area, left to right.
pub const ICONS: [(Rect, &str); 7] = [
    (BOOK_RECT, "ico_book"),
    (GRAVES_RECT, "ico_grave"),
    (SCENES_RECT, "ico_scene"),
    (STATS_RECT, "ico_stats"),
    (MUSIC_RECT, "ico_music"),
    (TROPHY_RECT, "ico_trophy"),
    (SETTINGS_RECT, "ico_gear"),
];

/// What the keyboard cursor can select on the game screen, in Up/Down order:
/// the care buttons, then the pet, then the icons.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Care(usize),
    Pet,
    Icon(usize),
}

impl Target {
    pub const COUNT: usize = BUTTONS.len() + 1 + ICONS.len();

    pub fn at(i: usize) -> Target {
        match i % Self::COUNT {
            i if i < BUTTONS.len() => Target::Care(i),
            i if i == BUTTONS.len() => Target::Pet,
            i => Target::Icon(i - BUTTONS.len() - 1),
        }
    }
}

/// Where the pet can be clicked or tapped.
pub fn pet_rect(pet_x: f32) -> Rect {
    Rect::new(pet_x - 26.0, GROUND_Y - 50.0, 52.0, 52.0)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Game,
    Bestiary,
    Graveyard,
    Scenery,
    Stats,
    Settings,
    Achievements,
}

pub fn button_rect(i: usize) -> Rect {
    Rect::new(1.0 + i as f32 * (BTN_W + 1.0), BTN_Y, BTN_W, BTN_H)
}

pub struct Particle {
    pub sprite: &'static str,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
}

/// Purely visual state; nothing here is saved.
pub struct Ui {
    pub art: Art,
    pub audio: Audio,
    /// The need shown in the thought bubble last frame, and when to beep
    /// about a new one.
    pub need: Option<&'static str>,
    pub alert_in: Option<f32>,
    /// Whether lightning was flashing last frame, to time the thunder.
    pub lightning: bool,
    pub msg: String,
    pub msg_t: f32,
    pub anim: Option<(Reaction, f32)>,
    pub pet_x: f32,
    pub target_x: f32,
    pub face_left: bool,
    pub walk_pause: f32,
    pub next_blink: f32,
    pub egg_shake: f32,
    pub flash: f32,
    pub pat_cooldown: f32,
    pub particles: Vec<Particle>,
    pub save_timer: f32,
    /// Mimics sometimes pretend to be an ordinary chest.
    pub disguised: bool,
    pub disguise_t: f32,
    pub screen: Screen,
    /// First grave shown on the graveyard screen.
    pub scroll: usize,
    /// Keyboard cursor on the game screen, an index for `Target::at`.
    pub cursor: usize,
    /// Keyboard cursor on a journal screen. The last position is the footer's
    /// back button.
    pub page_cursor: usize,
    /// Whether the keyboard cursor is showing. Arrow keys show it; moving or
    /// clicking the mouse hides it.
    pub keys: bool,
    /// Mouse position last frame, to notice it moving.
    pub last_mouse: (f32, f32),
    /// Seconds left to highlight the bestiary icon after a new discovery.
    pub book_glow: f32,
    pub trophy_glow: f32,
    /// Seconds left to highlight the backgrounds icon after an unlock.
    pub scene_glow: f32,
    /// Season and weather last frame, to announce changes.
    pub clock: Option<(Season, Weather)>,
    /// The game clock (Unix seconds) that drives time of day, weather and
    /// seasons. Real time, except at Debug speed, when it runs ahead.
    pub now: u64,
    /// How far the game clock has run ahead of real time.
    pub clock_ahead: f64,
}

impl Ui {
    /// Whether the keyboard cursor is on `t` on the game screen.
    pub fn focused(&self, t: Target) -> bool {
        self.keys && Target::at(self.cursor) == t
    }

    /// The keyboard cursor on a journal screen, if showing.
    pub fn page_focus(&self) -> Option<usize> {
        self.keys.then_some(self.page_cursor)
    }

    pub fn say(&mut self, msg: impl Into<String>) {
        self.msg = msg.into();
        self.msg_t = 4.0;
    }

    /// Drop a mimic's disguise for a while.
    pub fn reveal(&mut self) {
        self.disguised = false;
        self.disguise_t = gen_range(8.0, 14.0);
    }

    pub fn burst(&mut self, sprite: &'static str, n: usize) {
        for _ in 0..n {
            let a = gen_range(0.0, PI * 2.0);
            let sp = gen_range(15.0, 35.0);
            self.spawn(sprite, self.pet_x - 2.0, GROUND_Y - 26.0, a.cos() * sp, a.sin() * sp, gen_range(0.6, 1.2));
        }
    }

    pub fn spawn(&mut self, sprite: &'static str, x: f32, y: f32, vx: f32, vy: f32, life: f32) {
        self.particles.push(Particle { sprite, x, y, vx, vy, life });
    }

    pub fn react(&mut self, (msg, r): (String, Reaction)) {
        self.say(msg);
        match r {
            Reaction::Ate => self.audio.play(Sfx::Eat),
            Reaction::Played => self.audio.play(Sfx::Play),
            Reaction::Cleaned => self.audio.play(Sfx::Clean),
            Reaction::Cured => self.audio.play(Sfx::Cure),
            Reaction::Refused | Reaction::Nothing => self.audio.play(Sfx::Refuse),
        }
        self.reveal();
        let (x, y) = (self.pet_x, GROUND_Y - 40.0);
        match r {
            Reaction::Ate | Reaction::Played | Reaction::Cleaned | Reaction::Cured | Reaction::Refused => {
                self.anim = Some((r, 0.0));
            }
            _ => {}
        }
        match r {
            Reaction::Played | Reaction::Cured => {
                for i in 0..4 {
                    self.spawn("heart", x - 10.0 + i as f32 * 6.0, y, gen_range(-6.0, 6.0), -14.0, 1.2 + i as f32 * 0.2);
                }
            }
            Reaction::Cleaned => {
                for _ in 0..14 {
                    self.spawn(
                        "bubble",
                        gen_range(4.0, VW - 8.0),
                        gen_range(GROUND_Y - 10.0, GROUND_Y + 8.0),
                        gen_range(-4.0, 4.0),
                        gen_range(-30.0, -12.0),
                        gen_range(1.0, 2.2),
                    );
                }
            }
            Reaction::Refused => self.spawn("sweat", x + 14.0, y + 4.0, 3.0, -4.0, 1.0),
            _ => {}
        }
    }
}

pub fn cycle_speed(ui: &mut Ui, journal: &mut Journal) {
    journal.speed = journal.speed.next();
    journal.save();
    ui.say(format!("Speed: {}", journal.speed.name()));
    ui.audio.play(Sfx::Click);
}

pub fn cycle_volume(ui: &mut Ui, journal: &mut Journal) {
    journal.volume = journal.volume.next();
    journal.save();
    ui.audio.set_volume(journal.volume);
    ui.say(journal.volume.describe());
    ui.audio.play(Sfx::Click);
}

/// Change the selected row on the settings screen.
pub fn change_setting(ui: &mut Ui, journal: &mut Journal) {
    match ui.page_cursor {
        0 => cycle_volume(ui, journal),
        1 => cycle_speed(ui, journal),
        _ => ui.screen = Screen::Scenery,
    }
}

pub fn update_ui(ui: &mut Ui, pet: &Pet, dt: f32) {
    let t = get_time() as f32;

    // Sound: the alert beep for a new need (after a moment, so it doesn't
    // clash with whatever caused it), thunder, and the music.
    let now_need = need(pet);
    if now_need.is_some() && now_need != ui.need {
        ui.alert_in = Some(1.0);
    }
    ui.need = now_need;
    if let Some(left) = ui.alert_in.as_mut() {
        *left -= dt;
        if *left <= 0.0 {
            ui.alert_in = None;
            if ui.need.is_some() {
                ui.audio.play(Sfx::Alert);
            }
        }
    }
    let flash = pet.weather == Weather::Storm && weather::lightning(t);
    if flash && !ui.lightning {
        ui.audio.play(Sfx::Thunder);
    }
    ui.lightning = flash;
    let tune = match pet.phase {
        Phase::Dead => Tune::Silence,
        Phase::Alive if pet.asleep => Tune::Night,
        _ => Tune::Day,
    };
    ui.audio.update(tune, dt);
    ui.msg_t -= dt;
    ui.book_glow = (ui.book_glow - dt).max(0.0);
    ui.trophy_glow = (ui.trophy_glow - dt).max(0.0);
    ui.scene_glow = (ui.scene_glow - dt).max(0.0);
    ui.flash = (ui.flash - dt * 1.5).max(0.0);
    ui.egg_shake = (ui.egg_shake - dt).max(0.0);
    ui.pat_cooldown -= dt;
    ui.next_blink -= dt;
    if ui.next_blink < -0.15 {
        ui.next_blink = gen_range(1.5, 4.5);
    }

    if let Some((r, el)) = ui.anim.as_mut() {
        *el += dt;
        let len = match r {
            Reaction::Refused => 1.0,
            _ => 2.0,
        };
        if *r == Reaction::Ate && (*el / 0.5).floor() != ((*el - dt) / 0.5).floor() {
            let x = ui.pet_x + if ui.face_left { -20.0 } else { 20.0 };
            ui.particles.push(Particle { sprite: "crumb", x, y: GROUND_Y - 14.0, vx: gen_range(-10.0, 10.0), vy: -20.0, life: 0.5 });
        }
        if *el > len {
            ui.anim = None;
        }
    }

    let alive = pet.phase == Phase::Alive;
    let stationary = alive && pet.info().stationary;

    // Mimics flip between showing themselves and hiding as a chest.
    if stationary && !pet.asleep && ui.anim.is_none() {
        ui.disguise_t -= dt;
        if ui.disguise_t <= 0.0 {
            if ui.disguised {
                ui.reveal();
            } else {
                ui.disguised = true;
                ui.disguise_t = gen_range(5.0, 10.0);
            }
        }
    } else if !stationary {
        ui.disguised = false;
    }

    // Idle wandering.
    if stationary {
        ui.pet_x = VW / 2.0;
    } else if alive && !pet.asleep && ui.anim.is_none() {
        if ui.walk_pause > 0.0 {
            ui.walk_pause -= dt;
        } else if (ui.target_x - ui.pet_x).abs() < 1.0 {
            ui.walk_pause = gen_range(1.0, 4.0);
            ui.target_x = gen_range(36.0, VW - 52.0);
        } else {
            let dir = (ui.target_x - ui.pet_x).signum();
            ui.face_left = dir < 0.0;
            let speed = if pet.stage() == Stage::Elder { 6.0 } else { 14.0 };
            ui.pet_x += dir * speed * dt;
        }
    } else if pet.phase != Phase::Alive {
        ui.pet_x = VW / 2.0;
        ui.target_x = VW / 2.0;
    }

    // Ambient effects.
    let every = |secs: f32| (t / secs).fract() < dt / secs;
    if alive && pet.asleep && every(0.83) {
        ui.spawn("zz", ui.pet_x + 10.0, GROUND_Y - 36.0, 6.0, -8.0, 2.5);
    }
    if alive && pet.shiny && !ui.disguised && every(0.7) {
        let (x, y) = (ui.pet_x + gen_range(-24.0, 20.0), GROUND_Y - gen_range(8.0, 48.0));
        ui.spawn("sparkle", x, y, 0.0, -4.0, 0.6);
    }
    let spores = pet.look_key().and_then(|k| ui.art.look(&k)).is_some_and(|l| l.spores);
    if alive && (spores || (pet.info().night_growth && pet.night)) && every(0.5) {
        let x = ui.pet_x + gen_range(-18.0, 16.0);
        ui.spawn("spore", x, GROUND_Y - 44.0, gen_range(-4.0, 4.0), gen_range(-10.0, -4.0), 2.0);
    }

    // Slimes love the rain.
    if alive && !pet.asleep && pet.species == pet::Species::Slime && pet.weather.wet() && every(3.0) {
        ui.spawn("heart", ui.pet_x, GROUND_Y - 30.0, 0.0, -10.0, 1.2);
    }

    for p in ui.particles.iter_mut() {
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.life -= dt;
    }
    ui.particles.retain(|p| p.life > 0.0 && p.y > PLAY_Y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_visits_every_control_once() {
        let all: Vec<Target> = (0..Target::COUNT).map(Target::at).collect();
        assert_eq!(all[0], Target::Care(0));
        assert_eq!(all[BUTTONS.len()], Target::Pet);
        assert_eq!(all[Target::COUNT - 1], Target::Icon(ICONS.len() - 1));
        for (i, t) in all.iter().enumerate() {
            assert!(!all[..i].contains(t), "{t:?} appears twice");
        }
        assert_eq!(Target::at(Target::COUNT), Target::Care(0), "wraps around");
    }
}
