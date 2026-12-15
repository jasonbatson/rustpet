//! Visual state and layout shared by input and drawing.

use crate::art::{Art, View, VH, VW};
use crate::audio::{Audio, Sfx, Tune};
use crate::games::{Cue, Game, Kind};
use crate::journal::Journal;
use crate::pet::{Food, Pet, Phase, Reaction, Stage};
use crate::scene::need;
use crate::shop::{self, Prompt};
use crate::scenery;
use crate::training::{Beat, Drill, Stat, ROUNDS};
use crate::weather::{self, Season, Weather};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::PI;

// Layout, in virtual pixels, for the smallest (160x200) screen. A bigger
// screen keeps the one-line header at the top and the message and buttons at
// the bottom; the play area grows to fill the space between them and the full
// width of the window. See `Layout`.
pub const PLAY_Y: f32 = 12.0;
pub const PLAY_H: f32 = 138.0;
/// Top of the scene's 160 x 100 design, which sits at the bottom of the play
/// area; the scene reaches up from there to the top of the play area.
pub const SCENE_Y: f32 = 50.0;
pub const GROUND_Y: f32 = 134.0;
pub const MSG_Y: f32 = 153.0;
pub const BTN_Y: f32 = 162.0;
pub const BTN_H: f32 = 36.0;

/// The care buttons: label, icon, number key and letter key.
pub const BUTTONS: [(&str, &str, KeyCode, KeyCode); 5] = [
    ("FEED", "ico_feed", KeyCode::Key1, KeyCode::F),
    ("PLAY", "ico_play", KeyCode::Key2, KeyCode::P),
    ("TRAIN", "ico_train", KeyCode::Key3, KeyCode::R),
    ("CLEAN", "ico_clean", KeyCode::Key4, KeyCode::C),
    ("MEDS", "ico_meds", KeyCode::Key5, KeyCode::M),
];

/// Seconds a menu stays open without a choice.
pub const MENU_TIME: f32 = 10.0;

/// The icon row along the top of the play area: square buttons with their
/// 7x7 sprites drawn at 2x, big enough to tap on a phone.
pub const ICON_SIZE: f32 = 18.0;
const ICON_STEP: f32 = ICON_SIZE + 4.0;

/// Where the `i`th icon from the left sits; the row is centred in the column.
const fn icon_rect(i: usize) -> Rect {
    let left = (VW - (6.0 * ICON_STEP + ICON_SIZE)) / 2.0;
    Rect { x: left + i as f32 * ICON_STEP, y: PLAY_Y + 2.0, w: ICON_SIZE, h: ICON_SIZE }
}

/// Journal shortcuts, from the top-left corner of the play area.
pub const BOOK_RECT: Rect = icon_rect(0);
pub const GRAVES_RECT: Rect = icon_rect(1);
pub const SCENES_RECT: Rect = icon_rect(2);
pub const STATS_RECT: Rect = icon_rect(3);
/// The shop, beside the journal shortcuts. (Music is in Settings, and the V
/// key.)
pub const SHOP_RECT: Rect = icon_rect(4);
pub const TROPHY_RECT: Rect = icon_rect(5);
pub const SETTINGS_RECT: Rect = icon_rect(6);

/// The icon row along the top of the play area, left to right.
pub const ICONS: [(Rect, &str); 7] = [
    (BOOK_RECT, "ico_book"),
    (GRAVES_RECT, "ico_grave"),
    (SCENES_RECT, "ico_scene"),
    (STATS_RECT, "ico_stats"),
    (SHOP_RECT, "ico_shop"),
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

/// Where things are on this frame's screen, which depends on the window's
/// shape. In virtual pixels, relative to the layout's 160-pixel column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Left and right edges of the window.
    pub x0: f32,
    pub x1: f32,
    /// Bottom edge of the window.
    pub h: f32,
}

impl Layout {
    /// The 160x200 screen everything was designed for.
    pub const SMALL: Layout = Layout { x0: 0.0, x1: VW, h: VH };

    pub fn of(v: &View) -> Layout {
        Layout { x0: v.x0, x1: v.x1, h: v.h }
    }

    /// Extra height beyond 200, all of which goes to the play area.
    pub fn extra(&self) -> f32 {
        self.h - VH
    }

    pub fn play_h(&self) -> f32 {
        PLAY_H + self.extra()
    }

    /// Top of the scene's 160 x 100 design.
    pub fn scene_y(&self) -> f32 {
        SCENE_Y + self.extra()
    }

    pub fn ground_y(&self) -> f32 {
        GROUND_Y + self.extra()
    }

    pub fn msg_y(&self) -> f32 {
        MSG_Y + self.extra()
    }

    /// Where the pet can wander: the play area, less room for its size.
    pub fn roam(&self) -> (f32, f32) {
        (self.x0 + 36.0, self.x1 - 52.0)
    }

    /// The `i`th of `n` buttons sharing the care buttons' row: a menu's
    /// choices, or a game's.
    pub fn slot_rect(&self, i: usize, n: usize) -> Rect {
        let span = VW - 1.0;
        let w = ((span - (n - 1) as f32) / n as f32).floor();
        let left = 1.0 + ((span - (n as f32 * (w + 1.0) - 1.0)) / 2.0).floor();
        Rect::new(left + i as f32 * (w + 1.0), BTN_Y + self.extra(), w, BTN_H)
    }

    /// Where the pet can be clicked or tapped.
    pub fn pet_rect(&self, pet_x: f32) -> Rect {
        Rect::new(pet_x - 26.0, self.ground_y() - 50.0, 52.0, 52.0)
    }

    /// The scene's visible area, in scene coordinates.
    pub fn scene_area(&self) -> scenery::Area {
        scenery::Area { x0: self.x0, x1: self.x1, y0: PLAY_Y - self.scene_y() }
    }
}

/// A menu shown in place of the care buttons.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Menu {
    /// From Feed: the foods, `Food::ALL`.
    Food,
    /// From Play: the games, `Kind::ALL`.
    Play,
    /// From Train: a drill for each of `Stat::ALL`.
    Train,
}

impl Menu {
    /// The care button that opens it, by index into `BUTTONS`.
    pub fn button(self) -> usize {
        match self {
            Menu::Food => 0,
            Menu::Play => 1,
            Menu::Train => 2,
        }
    }

    /// How many choices it has.
    pub fn len(self) -> usize {
        match self {
            Menu::Food => Food::ALL.len(),
            Menu::Play => Kind::ALL.len(),
            Menu::Train => Stat::ALL.len(),
        }
    }

    /// What the message bar says while it waits for a choice.
    pub fn prompt(self) -> &'static str {
        match self {
            Menu::Food => "PICK A FOOD",
            Menu::Play => "PICK A GAME",
            Menu::Train => "TRAIN A STAT",
        }
    }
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
    Shop,
}

/// What the shop screen is showing.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ShopState {
    /// The UNLOCKS tab rather than the EGGS tab.
    pub unlocks: bool,
    /// Picking the species for a Kindred Egg.
    pub kindred: bool,
    /// A question before buying, and its keyboard cursor.
    pub prompt: Option<Prompt>,
    pub prompt_cursor: usize,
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
    /// This frame's layout.
    pub lay: Layout,
    /// First grave shown on the graveyard screen.
    pub scroll: usize,
    /// Whether the bestiary shows mastery forms rather than adult forms.
    pub mastery_tab: bool,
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
    /// The menu showing in place of the care buttons, if any, and how long
    /// until it closes by itself.
    pub menu: Option<Menu>,
    pub menu_t: f32,
    /// The training drill being played, if any.
    pub drill: Option<Drill>,
    /// The game from the Play menu being played, if any.
    pub game: Option<Game>,
    /// The food being eaten in the `Ate` animation.
    pub eating: &'static str,
    /// Whether the pet was chubby last frame, to announce changes.
    pub chubby: Option<bool>,
    pub shop: ShopState,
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

    /// Show a menu in place of the care buttons.
    pub fn open_menu(&mut self, menu: Menu) {
        self.menu = Some(menu);
        self.menu_t = MENU_TIME;
    }

    /// How many buttons the care buttons' row has now: the care buttons, or
    /// an open menu's choices.
    pub fn slots(&self) -> usize {
        self.menu.map_or(BUTTONS.len(), |m| m.len())
    }

    /// Start a game from the Play menu.
    pub fn start_game(&mut self, kind: Kind) {
        self.game = Some(Game::new(kind));
        self.anim = None;
        self.reveal();
        self.audio.play(Sfx::Click);
        // The cursor picks from the game's buttons.
        if self.cursor >= kind.choices() {
            self.cursor = 0;
        }
    }

    /// Play the sound for something that happened in a game, and show it.
    pub fn cue(&mut self, cue: Cue) {
        let (x, y) = (self.pet_x, self.lay.ground_y() - 40.0);
        match cue {
            Cue::Pop => self.audio.play(Sfx::Tap),
            Cue::Hit => {
                self.audio.play(Sfx::Hit);
                for i in 0..3 {
                    self.spawn("sparkle", x - 10.0 + i as f32 * 8.0, y, gen_range(-6.0, 6.0), -16.0, 0.8);
                }
            }
            Cue::Whack(hole) => {
                self.audio.play(Sfx::Hit);
                let r = self.lay.slot_rect(hole, crate::games::HOLES);
                let hx = r.x + r.w / 2.0 - 3.0;
                for i in 0..3 {
                    self.spawn("sparkle", hx - 6.0 + i as f32 * 6.0, self.lay.ground_y() - 6.0, gen_range(-8.0, 8.0), -20.0, 0.6);
                }
            }
            Cue::Miss => {
                self.audio.play(Sfx::Refuse);
                self.spawn("sweat", x + 14.0, y + 4.0, 3.0, -4.0, 1.0);
            }
            Cue::Tie => self.audio.play(Sfx::Click),
            Cue::Done => {}
        }
    }

    /// Start a training drill.
    pub fn start_drill(&mut self, stat: Stat) {
        self.drill = Some(Drill::new(stat));
        self.anim = None;
        self.reveal();
        self.audio.play(Sfx::Click);
    }

    /// Play the sound for something that happened in a drill, and show it on
    /// the pet.
    pub fn beat(&mut self, beat: Beat) {
        let (x, y) = (self.pet_x, self.lay.ground_y() - 40.0);
        match beat {
            Beat::Go => self.audio.play(Sfx::Go),
            Beat::Rune(r) => self.audio.play(Sfx::RUNES[r]),
            Beat::Hit => {
                self.audio.play(Sfx::Hit);
                for i in 0..3 {
                    self.spawn("sparkle", x - 10.0 + i as f32 * 8.0, y, gen_range(-6.0, 6.0), -16.0, 0.8);
                }
            }
            Beat::Miss => {
                self.audio.play(Sfx::Refuse);
                self.spawn("sweat", x + 14.0, y + 4.0, 3.0, -4.0, 1.0);
            }
            Beat::Done => {}
        }
    }

    /// Pay the player `n` coins, with a chime and coins flying from the pet.
    /// Saves the journal.
    pub fn pay(&mut self, journal: &mut Journal, n: u32) {
        journal.earn(n);
        journal.save();
        self.audio.play(Sfx::Coin);
        self.burst("coin", n.min(8) as usize);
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
            self.spawn(sprite, self.pet_x - 2.0, self.lay.ground_y() - 26.0, a.cos() * sp, a.sin() * sp, gen_range(0.6, 1.2));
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
            Reaction::Trained => self.audio.play(Sfx::Grow),
            Reaction::Cleaned => self.audio.play(Sfx::Clean),
            Reaction::Cured => self.audio.play(Sfx::Cure),
            Reaction::Refused | Reaction::Nothing => self.audio.play(Sfx::Refuse),
        }
        self.reveal();
        let ground = self.lay.ground_y();
        let (x, y) = (self.pet_x, ground - 40.0);
        match r {
            Reaction::Ate
            | Reaction::Played
            | Reaction::Trained
            | Reaction::Cleaned
            | Reaction::Cured
            | Reaction::Refused => {
                self.anim = Some((r, 0.0));
            }
            _ => {}
        }
        match r {
            Reaction::Played | Reaction::Trained | Reaction::Cured => {
                for i in 0..4 {
                    self.spawn("heart", x - 10.0 + i as f32 * 6.0, y, gen_range(-6.0, 6.0), -14.0, 1.2 + i as f32 * 0.2);
                }
            }
            Reaction::Cleaned => {
                for _ in 0..14 {
                    self.spawn(
                        "bubble",
                        gen_range(self.lay.x0 + 4.0, self.lay.x1 - 8.0),
                        gen_range(ground - 10.0, ground + 8.0),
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

/// Run the training drill for `dt` seconds, and when it's over, train the
/// pet with its score.
pub fn tick_drill(ui: &mut Ui, pet: &mut Pet, journal: &mut Journal, dt: f32) {
    let Some(drill) = ui.drill.as_mut() else { return };
    // Falling asleep (or worse) ends it; the event says why.
    if pet.phase != Phase::Alive || pet.asleep {
        ui.drill = None;
        return;
    }
    let beat = drill.update(dt);
    let (stat, score) = (drill.stat, drill.score());
    if let Some(b) = beat {
        ui.beat(b);
    }
    if let Some(hits) = score {
        ui.drill = None;
        let (msg, reaction) = pet.train(stat, hits);
        ui.react((msg.clone(), reaction));
        if reaction == Reaction::Trained {
            journal.counts.trained += 1;
            if hits == ROUNDS {
                ui.burst("sparkle", 12);
            }
            let pay = shop::drill_pay(hits, ROUNDS);
            ui.pay(journal, pay);
            ui.say(format!("{msg} +{}", shop::coins(pay)));
        }
        pet.save();
    }
}

/// Run the game from the Play menu for `dt` seconds, and when it's over,
/// play with the pet for its score.
pub fn tick_game(ui: &mut Ui, pet: &mut Pet, journal: &mut Journal, dt: f32) {
    let Some(game) = ui.game.as_mut() else { return };
    // Falling asleep (or worse) ends it; the event says why.
    if pet.phase != Phase::Alive || pet.asleep {
        ui.game = None;
        return;
    }
    let cues = game.update(dt);
    let score = game.score();
    for c in cues {
        ui.cue(c);
    }
    if let Some((hits, of)) = score {
        ui.game = None;
        let (msg, reaction) = pet.play(hits, of);
        ui.react((msg.clone(), reaction));
        if reaction == Reaction::Played {
            journal.counts.played += 1;
            if hits >= of {
                ui.burst("sparkle", 12);
            }
            let pay = shop::game_pay(hits, of);
            ui.pay(journal, pay);
            ui.say(format!("{msg} +{}", shop::coins(pay)));
        }
        pet.save();
    }
}

/// Change the selected row on the settings screen.
pub fn change_setting(ui: &mut Ui, journal: &mut Journal) {
    match ui.page_cursor {
        0 => cycle_volume(ui, journal),
        1 => cycle_speed(ui, journal),
        2 => ui.screen = Screen::Scenery,
        _ => toggle_notifications(ui, journal),
    }
}

pub fn toggle_notifications(ui: &mut Ui, journal: &mut Journal) {
    journal.notifications_off = !journal.notifications_off;
    journal.save();
    ui.say(if journal.notifications_off { "Notifications off" } else { "Notifications on" });
    ui.audio.play(Sfx::Click);
}

pub fn update_ui(ui: &mut Ui, pet: &Pet, dt: f32) {
    let t = get_time() as f32;
    let ground = ui.lay.ground_y();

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
    ui.menu_t -= dt;
    if ui.menu_t <= 0.0 || pet.phase != Phase::Alive || pet.asleep {
        ui.menu = None;
    }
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
            ui.particles.push(Particle { sprite: "crumb", x, y: ground - 14.0, vx: gen_range(-10.0, 10.0), vy: -20.0, life: 0.5 });
        }
        if *el > len {
            ui.anim = None;
        }
    }

    let alive = pet.phase == Phase::Alive;
    let stationary = alive && pet.info().stationary();

    // Mimics flip between showing themselves and hiding as a chest.
    let busy = ui.anim.is_some() || ui.drill.is_some() || ui.game.is_some();
    if stationary && !pet.asleep && !busy {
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

    // Idle wandering, or playing a game: running after food in Catch, and
    // coming to the middle for the others.
    let (lo, hi) = ui.lay.roam();
    let game = ui.game.as_ref().filter(|_| alive && !stationary);
    if stationary {
        ui.pet_x = VW / 2.0;
    } else if let Some(g) = game.filter(|g| g.kind == Kind::Catch) {
        ui.pet_x = lo + (hi - lo) * g.x;
        if g.run != 0.0 {
            ui.face_left = g.run < 0.0;
        }
    } else if game.is_some() {
        let to = VW / 2.0 - ui.pet_x;
        if to.abs() >= 1.0 {
            ui.face_left = to < 0.0;
            ui.pet_x += to.signum() * (40.0 * dt).min(to.abs());
        }
        ui.target_x = ui.pet_x;
    } else if alive && !pet.asleep && !busy {
        // Stay in the play area when the window shrinks.
        ui.target_x = ui.target_x.clamp(lo, hi);
        if ui.walk_pause > 0.0 {
            ui.walk_pause -= dt;
        } else if (ui.target_x - ui.pet_x).abs() < 1.0 {
            ui.walk_pause = gen_range(1.0, 4.0);
            ui.target_x = gen_range(lo, hi);
        } else {
            let dir = (ui.target_x - ui.pet_x).signum();
            ui.face_left = dir < 0.0;
            let speed = if pet.stage() == Stage::Elder { 6.0 } else { 14.0 } * pet.stats.stride();
            ui.pet_x += dir * speed * dt;
        }
    } else if pet.phase != Phase::Alive {
        ui.pet_x = VW / 2.0;
        ui.target_x = VW / 2.0;
    }

    // Ambient effects.
    let every = |secs: f32| (t / secs).fract() < dt / secs;
    if alive && pet.asleep && every(0.83) {
        ui.spawn("zz", ui.pet_x + 10.0, ground - 36.0, 6.0, -8.0, 2.5);
    }
    if alive && pet.shiny && !ui.disguised && every(0.7) {
        let (x, y) = (ui.pet_x + gen_range(-24.0, 20.0), ground - gen_range(8.0, 48.0));
        ui.spawn("sparkle", x, y, 0.0, -4.0, 0.6);
    }
    let spores = pet.look_key().and_then(|k| ui.art.look(&k)).is_some_and(|l| l.spores);
    if alive && (spores || (pet.info().night_growth && pet.night)) && every(0.5) {
        let x = ui.pet_x + gen_range(-18.0, 16.0);
        ui.spawn("spore", x, ground - 44.0, gen_range(-4.0, 4.0), gen_range(-10.0, -4.0), 2.0);
    }

    // Slimes love the rain.
    if alive && !pet.asleep && pet.info().loves_rain && pet.weather.wet() && every(3.0) {
        ui.spawn("heart", ui.pet_x, ground - 30.0, 0.0, -10.0, 1.2);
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

    #[test]
    fn layout_pins_header_and_buttons() {
        // The smallest screen is the original layout.
        let small = Layout::SMALL;
        assert_eq!(small.ground_y(), GROUND_Y);
        assert_eq!(small.slot_rect(0, BUTTONS.len()), Rect::new(1.0, BTN_Y, 31.0, BTN_H));
        assert_eq!(small.scene_y() + scenery::H, PLAY_Y + PLAY_H, "the scene's design sits at the bottom");
        assert_eq!(small.scene_area().y0, PLAY_Y - SCENE_Y, "and reaches up to the header");

        // A tall phone: the buttons stay at the bottom, and the play area
        // takes the extra height.
        let tall = Layout { x0: -4.0, x1: 164.0, h: 374.0 };
        let last = tall.slot_rect(BUTTONS.len() - 1, BUTTONS.len());
        assert_eq!(tall.h - last.bottom(), VH - (BTN_Y + BTN_H));
        assert!(last.right() <= VW, "buttons stay in the column");
        assert_eq!(PLAY_Y + tall.play_h(), MSG_Y + tall.extra() - 3.0);
        assert_eq!(tall.ground_y() - (PLAY_Y + tall.play_h()), GROUND_Y - (PLAY_Y + PLAY_H));
        let (lo, hi) = tall.roam();
        assert!(lo < hi);
    }

    #[test]
    fn slots_fill_the_row() {
        let lay = Layout::SMALL;
        for n in 1..=BUTTONS.len() {
            let (first, last) = (lay.slot_rect(0, n), lay.slot_rect(n - 1, n));
            assert!(first.x >= 1.0 && last.right() <= VW, "{n} buttons stay in the column");
            assert!(VW - 1.0 - (last.right() - first.x) < n as f32, "{n} buttons fill the row");
            for i in 1..n {
                assert_eq!(lay.slot_rect(i, n).x, lay.slot_rect(i - 1, n).right() + 1.0, "1px gaps");
            }
        }
        // Four buttons are the old care buttons.
        assert_eq!(lay.slot_rect(3, 4), Rect::new(121.0, BTN_Y, 39.0, BTN_H));
    }
}
