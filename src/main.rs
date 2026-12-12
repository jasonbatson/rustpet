mod art;
mod audio;
mod achievements;
mod journal;
mod pet;
mod save;
mod scenery;
mod screens;
mod weather;

use audio::{Audio, Sfx, Tune};
use journal::Journal;
use art::{hex, text, text_centered, Art, DrawOpts, PetSprite, View, VW};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use pet::{DeathCause, Event, Pet, Phase, Reaction, Speed, Stage, TimeOfDay};
use std::f32::consts::PI;
use weather::{Season, Weather};

// Layout, in virtual pixels.
const PLAY_Y: f32 = 50.0;
const PLAY_H: f32 = 100.0;
const GROUND_Y: f32 = 134.0;
const MSG_Y: f32 = 153.0;
const BTN_Y: f32 = 162.0;
const BTN_W: f32 = 39.0;
const BTN_H: f32 = 36.0;

const BUTTONS: [(&str, &str, KeyCode, KeyCode); 4] = [
    ("FEED", "ico_feed", KeyCode::Key1, KeyCode::F),
    ("PLAY", "ico_play", KeyCode::Key2, KeyCode::P),
    ("CLEAN", "ico_clean", KeyCode::Key3, KeyCode::C),
    ("MEDS", "ico_meds", KeyCode::Key4, KeyCode::M),
];

/// Journal shortcuts in the top-left corner of the play area.
const BOOK_RECT: Rect = Rect { x: 2.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
const GRAVES_RECT: Rect = Rect { x: 15.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
const SCENES_RECT: Rect = Rect { x: 28.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
const STATS_RECT: Rect = Rect { x: 41.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
const TROPHY_RECT: Rect = Rect { x: 67.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
const SETTINGS_RECT: Rect = Rect { x: 80.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };
/// Music on/off button, beside the journal shortcuts.
const MUSIC_RECT: Rect = Rect { x: 54.0, y: PLAY_Y + 2.0, w: 11.0, h: 11.0 };

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Game,
    Bestiary,
    Graveyard,
    Scenery,
    Stats,
    Settings,
    Achievements,
}

fn button_rect(i: usize) -> Rect {
    Rect::new(1.0 + i as f32 * (BTN_W + 1.0), BTN_Y, BTN_W, BTN_H)
}

struct Particle {
    sprite: &'static str,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
}

/// Purely visual state; nothing here is saved.
struct Ui {
    art: Art,
    audio: Audio,
    /// The need shown in the thought bubble last frame, and when to beep
    /// about a new one.
    need: Option<&'static str>,
    alert_in: Option<f32>,
    /// Whether lightning was flashing last frame, to time the thunder.
    lightning: bool,
    msg: String,
    msg_t: f32,
    anim: Option<(Reaction, f32)>,
    pet_x: f32,
    target_x: f32,
    face_left: bool,
    walk_pause: f32,
    next_blink: f32,
    egg_shake: f32,
    flash: f32,
    pat_cooldown: f32,
    particles: Vec<Particle>,
    save_timer: f32,
    /// Mimics sometimes pretend to be an ordinary chest.
    disguised: bool,
    disguise_t: f32,
    screen: Screen,
    /// First grave shown on the graveyard screen.
    scroll: usize,
    /// Selected row on the settings screen.
    setting: usize,
    /// Seconds left to highlight the bestiary icon after a new discovery.
    book_glow: f32,
    trophy_glow: f32,
    /// Seconds left to highlight the backgrounds icon after an unlock.
    scene_glow: f32,
    /// Season and weather last frame, to announce changes.
    clock: Option<(Season, Weather)>,
    /// The game clock (Unix seconds) that drives time of day, weather and
    /// seasons. Real time, except at Debug speed, when it runs ahead.
    now: u64,
    /// How far the game clock has run ahead of real time.
    clock_ahead: f64,
}

impl Ui {
    fn say(&mut self, msg: impl Into<String>) {
        self.msg = msg.into();
        self.msg_t = 4.0;
    }

    /// Drop a mimic's disguise for a while.
    fn reveal(&mut self) {
        self.disguised = false;
        self.disguise_t = gen_range(8.0, 14.0);
    }

    fn burst(&mut self, sprite: &'static str, n: usize) {
        for _ in 0..n {
            let a = gen_range(0.0, PI * 2.0);
            let sp = gen_range(15.0, 35.0);
            self.spawn(sprite, self.pet_x - 2.0, GROUND_Y - 26.0, a.cos() * sp, a.sin() * sp, gen_range(0.6, 1.2));
        }
    }

    fn spawn(&mut self, sprite: &'static str, x: f32, y: f32, vx: f32, vy: f32, life: f32) {
        self.particles.push(Particle { sprite, x, y, vx, vy, life });
    }

    fn react(&mut self, (msg, r): (String, Reaction)) {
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

/// Overlay colour for each time of day.
fn sky_tint(tod: TimeOfDay) -> Color {
    match tod {
        TimeOfDay::Morning => Color::new(1.0, 0.72, 0.45, 0.14),
        TimeOfDay::Midday => Color::new(1.0, 1.0, 0.9, 0.0),
        TimeOfDay::Dusk => Color::new(0.6, 0.22, 0.38, 0.3),
        TimeOfDay::Night => Color::new(0.02, 0.03, 0.12, 0.45),
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "RustPet".to_owned(),
        window_width: 640,
        window_height: 800,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    macroquad::rand::srand(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1),
    );
    prevent_quit();

    let mut journal = Journal::load();
    let mut ui = Ui {
        art: Art::load(),
        audio: Audio::load(journal.volume).await,
        need: None,
        alert_in: None,
        lightning: false,
        msg: String::new(),
        msg_t: 0.0,
        anim: None,
        pet_x: VW / 2.0,
        target_x: VW / 2.0,
        face_left: false,
        walk_pause: 2.0,
        next_blink: 2.0,
        egg_shake: 0.0,
        flash: 0.0,
        pat_cooldown: 0.0,
        particles: Vec::new(),
        save_timer: 0.0,
        disguised: false,
        disguise_t: 5.0,
        screen: Screen::Game,
        scroll: 0,
        setting: 0,
        book_glow: 0.0,
        trophy_glow: 0.0,
        scene_glow: 0.0,
        clock: None,
        now: pet::now_secs(),
        clock_ahead: 0.0,
    };

    let mut pet = match save::load(!scenery::outdoors(journal.scene()), journal.speed) {
        Ok((p, away)) => {
            if p.phase == Phase::Dead {
                ui.say("Your pet passed on while you were away...");
            } else if away >= 60 {
                ui.say(format!("Welcome back! Away {}h {}m", away / 3600, away / 60 % 60));
            } else {
                ui.say("Welcome back!");
            }
            p
        }
        Err(save::LoadError::Missing) => {
            ui.say("An egg! Click it to warm it.");
            Pet::new_egg()
        }
        Err(save::LoadError::TooNew(_)) => {
            ui.say("Save is from a newer game. Backed up.");
            Pet::new_egg()
        }
        Err(save::LoadError::Corrupt(_)) => {
            ui.say("Save was damaged. Backed up.");
            Pet::new_egg()
        }
    };

    if journal.observe(&pet) {
        journal.save();
    }

    let mut events = Vec::new();
    loop {
        let dt = get_frame_time().min(0.25);
        let view = View::fit();

        // ------------------------------------------------------------ input
        let mut pressed: Option<usize> = None;
        for (i, b) in BUTTONS.iter().enumerate() {
            if is_key_pressed(b.2) || is_key_pressed(b.3) {
                pressed = Some(i);
            }
        }
        let mouse = view.to_virtual(mouse_position());
        let mut clicked = is_mouse_button_pressed(MouseButton::Left);

        // Journal screens.
        let footer = Rect::new(0.0, art::VH - 11.0, VW, 11.0);
        let open = |want: Screen, now: Screen| if now == want { Screen::Game } else { want };
        let screen_before = ui.screen;
        if clicked && ui.screen == Screen::Game && MUSIC_RECT.contains(mouse.into()) {
            clicked = false;
            journal.volume = journal.volume.toggle_music();
            journal.save();
            ui.audio.set_volume(journal.volume);
            ui.say(if journal.volume.music() { "Music on" } else { "Music off" });
            ui.audio.play(Sfx::Click);
        }
        if is_key_pressed(KeyCode::B) || (clicked && ui.screen == Screen::Game && BOOK_RECT.contains(mouse.into())) {
            ui.screen = open(Screen::Bestiary, ui.screen);
            ui.book_glow = 0.0;
            clicked = false;
        } else if is_key_pressed(KeyCode::G) || (clicked && ui.screen == Screen::Game && GRAVES_RECT.contains(mouse.into())) {
            ui.screen = open(Screen::Graveyard, ui.screen);
            ui.scroll = 0;
            clicked = false;
        } else if is_key_pressed(KeyCode::H) || (clicked && ui.screen == Screen::Game && STATS_RECT.contains(mouse.into())) {
            ui.screen = open(Screen::Stats, ui.screen);
            clicked = false;
        } else if is_key_pressed(KeyCode::A) || (clicked && ui.screen == Screen::Game && TROPHY_RECT.contains(mouse.into())) {
            ui.screen = open(Screen::Achievements, ui.screen);
            ui.scroll = 0;
            ui.trophy_glow = 0.0;
            clicked = false;
        } else if is_key_pressed(KeyCode::O) || (clicked && ui.screen == Screen::Game && SETTINGS_RECT.contains(mouse.into())) {
            ui.screen = open(Screen::Settings, ui.screen);
            clicked = false;
        } else if ui.screen == Screen::Settings && clicked && (0..screens::SETTING_ROWS).any(|i| screens::setting_rect(i).contains(mouse.into())) {
            ui.setting = (0..screens::SETTING_ROWS).find(|i| screens::setting_rect(*i).contains(mouse.into())).unwrap_or(0);
            change_setting(&mut ui, &mut journal);
            clicked = false;
        } else if is_key_pressed(KeyCode::S) || (clicked && ui.screen == Screen::Game && SCENES_RECT.contains(mouse.into())) {
            ui.screen = open(Screen::Scenery, ui.screen);
            ui.scene_glow = 0.0;
            clicked = false;
        } else if ui.screen == Screen::Scenery && clicked {
            let picked = scenery::all().enumerate().find(|(i, _)| screens::scene_rect(*i).contains(mouse.into()));
            if let Some((_, scene)) = picked {
                if journal.has_scene(scene) && journal.background != scene {
                    journal.background = scene;
                    journal.save();
                    ui.say(format!("Moved to the {}.", scenery::name(scene)));
                }
            }
        } else if ui.screen != Screen::Game && clicked && footer.contains(mouse.into()) {
            ui.screen = Screen::Game;
        }
        let quit = is_quit_requested() || (is_key_pressed(KeyCode::Escape) && ui.screen == Screen::Game);
        if is_key_pressed(KeyCode::Escape) {
            ui.screen = Screen::Game;
        }
        if ui.screen == Screen::Settings {
            if is_key_pressed(KeyCode::Down) {
                ui.setting = (ui.setting + 1) % screens::SETTING_ROWS;
            }
            if is_key_pressed(KeyCode::Up) {
                ui.setting = (ui.setting + screens::SETTING_ROWS - 1) % screens::SETTING_ROWS;
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Right) {
                change_setting(&mut ui, &mut journal);
            }
        }
        if ui.screen == Screen::Graveyard || ui.screen == Screen::Achievements {
            let max = if ui.screen == Screen::Graveyard {
                journal.graves.len().saturating_sub(screens::GRAVES_PER_PAGE)
            } else {
                achievements::Achievement::ALL.len().saturating_sub(screens::ACHIEVEMENTS_PER_PAGE)
            };
            let wheel = mouse_wheel().1;
            if is_key_pressed(KeyCode::Down) || wheel < 0.0 {
                ui.scroll = (ui.scroll + 1).min(max);
            }
            if is_key_pressed(KeyCode::Up) || wheel > 0.0 {
                ui.scroll = ui.scroll.saturating_sub(1);
            }
        }
        if ui.screen != Screen::Game {
            // The pet can't be cared for from the journal.
            pressed = None;
            clicked = false;
        }

        if clicked {
            for i in 0..BUTTONS.len() {
                if button_rect(i).contains(mouse.into()) {
                    pressed = Some(i);
                }
            }
        }

        if pet.phase == Phase::Dead {
            if pressed.is_some() || is_key_pressed(KeyCode::Space) {
                pet = Pet::new_egg();
                ui.anim = None;
                ui.particles.clear();
                ui.say("A new egg! Click it to warm it.");
                ui.audio.play(Sfx::Tap);
                pet.save();
            }
        } else if let Some(i) = pressed {
            let mess = (pet.poops + pet.messes) as u32;
            let result = match i {
                0 => pet.feed(),
                1 => pet.play(),
                2 => pet.clean(),
                _ => pet.medicine(),
            };
            let c = &mut journal.counts;
            match result.1 {
                Reaction::Ate => c.fed += 1,
                Reaction::Played => c.played += 1,
                Reaction::Cured => c.cured += 1,
                Reaction::Cleaned => c.cleaned += mess,
                _ => {}
            }
            if matches!(result.1, Reaction::Ate | Reaction::Played | Reaction::Cured | Reaction::Cleaned) {
                journal.save();
            }
            ui.react(result);
            pet.save();
        } else if clicked && Rect::new(ui.pet_x - 26.0, GROUND_Y - 50.0, 52.0, 52.0).contains(mouse.into()) {
            match pet.phase {
                Phase::Egg => {
                    pet.tap_egg();
                    ui.egg_shake = 0.4;
                    ui.audio.play(Sfx::Tap);
                }
                Phase::Alive if ui.disguised && !pet.asleep => {
                    ui.say("Surprise! It was a mimic!");
                    ui.reveal();
                    ui.audio.play(Sfx::Pat);
                }
                Phase::Alive if !pet.asleep && ui.pat_cooldown <= 0.0 => {
                    pet.happy = (pet.happy + 2.0).min(100.0);
                    ui.pat_cooldown = 1.5;
                    ui.audio.play(Sfx::Pat);
                    ui.spawn("heart", ui.pet_x, GROUND_Y - 44.0, 0.0, -12.0, 1.2);
                }
                _ => {}
            }
        }

        if ui.screen != screen_before {
            ui.audio.play(Sfx::Click);
        }

        // Game speed and sound.
        if is_key_pressed(KeyCode::T) {
            cycle_speed(&mut ui, &mut journal);
        }
        if is_key_pressed(KeyCode::V) {
            cycle_volume(&mut ui, &mut journal);
        }
        let speed = journal.speed;
        if speed == Speed::Debug {
            ui.clock_ahead += dt as f64 * (speed.time_scale() - 1) as f64;
        } else {
            ui.clock_ahead = 0.0;
        }
        ui.now = pet::now_secs() + ui.clock_ahead as u64;

        // ------------------------------------------------------------ simulate
        pet.speed = speed;
        pet.sheltered = !scenery::outdoors(journal.scene());
        pet.set_clock(ui.now);
        let clock = (pet.season, pet.weather);
        if let Some((season, weather)) = ui.clock.filter(|&c| c != clock) {
            if season != pet.season {
                ui.say(pet.season.announce());
            } else if weather != pet.weather {
                ui.say(pet.weather.announce());
            }
        }
        ui.clock = Some(clock);
        for _ in 0..speed.time_scale() {
            pet.tick(dt, &mut events);
        }
        for e in events.drain(..) {
            ui.audio.play(match e {
                Event::Hatched => Sfx::Hatch,
                Event::BecameTeen | Event::BecameElder => Sfx::Grow,
                Event::Evolved => Sfx::Evolve,
                Event::Pooped => Sfx::Poop,
                Event::Prank => Sfx::Crash,
                Event::GotSick => Sfx::Sick,
                Event::FellAsleep => Sfx::Sleep,
                Event::WokeUp => Sfx::Wake,
                Event::Died => Sfx::Die,
            });
            match e {
                Event::Hatched => {
                    ui.flash = 1.0;
                    if pet.shiny {
                        ui.say(format!("A SHINY {}! Meet {}!", pet.info().name, pet.name));
                        ui.burst("sparkle", 16);
                    } else {
                        ui.say(format!("It's a {}! Meet {}!", pet.info().name, pet.name));
                    }
                }
                Event::BecameTeen => ui.say(format!("{} is a teen now!", pet.name)),
                Event::Evolved => {
                    ui.flash = 1.0;
                    ui.burst("sparkle", 12);
                    ui.say(format!("{} became a {}!", pet.name, pet.title()));
                }
                Event::BecameElder => ui.say(format!("{} is getting old...", pet.name)),
                Event::Prank => ui.say(format!("Crash! {} broke something.", pet.name)),
                Event::Pooped => ui.say("Uh oh... a stinky surprise."),
                Event::GotSick => ui.say(format!("{} is sick! Give meds.", pet.name)),
                Event::FellAsleep => ui.say(if pet.night { "Bedtime. Zzz..." } else { "Time for a nap. Zzz..." }),
                Event::WokeUp => ui.say(format!("{} woke up!", pet.name)),
                Event::Died => {
                    match pet.death {
                        Some(DeathCause::OldAge) => ui.say(format!("{} lived a long, full life.", pet.name)),
                        Some(c) => ui.say(format!("{} died: {}", pet.name, c.describe())),
                        None => ui.say(format!("{} has passed on...", pet.name)),
                    }
                    pet.save();
                }
            }
        }

        let new_species = !journal.species.contains(&pet.species);
        let new_form = pet.form.is_some_and(|f| !journal.has_form(pet.species, f));
        if journal.observe(&pet) {
            journal.save();
            if new_species || new_form {
                ui.book_glow = 8.0;
            }
            if new_species {
                ui.scene_glow = 8.0;
            }
        }

        let unlocked = journal.award(&pet);
        if !unlocked.is_empty() {
            journal.save();
            ui.trophy_glow = 8.0;
            let more = if unlocked.len() > 1 { format!(" (+{})", unlocked.len() - 1) } else { String::new() };
            ui.say(format!("Achievement: {}{}", unlocked[0].name(), more));
            ui.audio.play(Sfx::Evolve);
        }

        ui.save_timer += dt;
        if ui.save_timer > 15.0 {
            ui.save_timer = 0.0;
            pet.save();
        }
        if quit {
            pet.save();
            break;
        }

        update_ui(&mut ui, &pet, dt);
        match ui.screen {
            Screen::Game => draw(&view, &ui, &pet, journal.scene(), mouse),
            Screen::Scenery => screens::draw_scenes(&view, &journal, mouse, get_time() as f32),
            Screen::Bestiary => screens::draw_bestiary(&view, &ui.art, &journal, mouse),
            Screen::Settings => screens::draw_settings(&view, &journal, mouse, ui.setting),
            Screen::Achievements => screens::draw_achievements(&view, &journal, ui.scroll),
            Screen::Stats => screens::draw_stats(&view, &ui.art, &journal, &pet),
            Screen::Graveyard => screens::draw_graveyard(&view, &ui.art, &journal, ui.scroll),
        }
        next_frame().await;
    }
}

fn cycle_speed(ui: &mut Ui, journal: &mut Journal) {
    journal.speed = journal.speed.next();
    journal.save();
    ui.say(format!("Speed: {}", journal.speed.name()));
    ui.audio.play(Sfx::Click);
}

fn cycle_volume(ui: &mut Ui, journal: &mut Journal) {
    journal.volume = journal.volume.next();
    journal.save();
    ui.audio.set_volume(journal.volume);
    ui.say(journal.volume.describe());
    ui.audio.play(Sfx::Click);
}

/// Change the selected row on the settings screen.
fn change_setting(ui: &mut Ui, journal: &mut Journal) {
    match ui.setting {
        0 => cycle_volume(ui, journal),
        1 => cycle_speed(ui, journal),
        _ => ui.screen = Screen::Scenery,
    }
}

fn update_ui(ui: &mut Ui, pet: &Pet, dt: f32) {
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

/// The most urgent thing the pet needs, as a thought-bubble icon.
fn need(pet: &Pet) -> Option<&'static str> {
    if pet.phase != Phase::Alive || pet.asleep {
        None
    } else if pet.sick {
        Some("skull")
    } else if pet.hunger < 25.0 {
        Some("meat")
    } else if pet.poops + pet.messes > 0 || pet.hygiene < 25.0 {
        Some("poop")
    } else if pet.happy < 25.0 {
        Some("sweat")
    } else {
        None
    }
}

/// Compact age: minutes, then hours, then days.
fn fmt_age(secs: f64) -> String {
    let m = (secs / 60.0) as u64;
    match m {
        0..60 => format!("{m}m"),
        60..1440 => format!("{}h", m / 60),
        _ => format!("{}d", m / 1440),
    }
}

fn bar_color(v: f32) -> Color {
    if v > 50.0 {
        hex("5fc45a")
    } else if v > 25.0 {
        hex("e8c547")
    } else {
        hex("e0504a")
    }
}

fn draw(v: &View, ui: &Ui, pet: &Pet, scene: scenery::Scene, mouse: (f32, f32)) {
    let t = get_time() as f32;
    let art = &ui.art;
    clear_background(hex("0d0d14"));
    v.rect(0.0, 0.0, VW, art::VH, hex("1d1d2b"));

    // ------------------------------------------------------------ header
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    match pet.phase {
        Phase::Egg => {
            text(v, "A MYSTERIOUS EGG", 4.0, 4.0, white);
            text(v, &format!("HATCHING IN {:.0}S", pet.egg_left.max(0.0).ceil()), 4.0, 14.0, dim);
            text(v, "CLICK THE EGG TO WARM IT UP", 4.0, 24.0, dim);
            text(v, "WHAT MONSTER WILL IT BE?", 4.0, 34.0, dim);
        }
        _ => {
            let star = if pet.shiny { "*" } else { "" };
            let title = format!("{} THE {}{}", pet.name, pet.title(), star);
            text(v, &title, 4.0, 3.0, if pet.shiny { hex("f2c94c") } else { white });
            let stage = if pet.phase == Phase::Dead {
                "RIP".to_string()
            } else {
                format!("{} {}", pet.stage().name(), fmt_age(pet.age)).to_uppercase()
            };
            text(v, &stage, VW - 4.0 - art::text_width(&stage), 3.0, dim);
            let stats = [
                ("FOOD", pet.hunger),
                ("FUN", pet.happy),
                ("ENERGY", pet.energy),
                ("CLEAN", pet.hygiene),
                ("HEALTH", pet.health),
            ];
            for (i, (label, val)) in stats.iter().enumerate() {
                let y = 12.0 + i as f32 * 7.0;
                text(v, label, 4.0, y, dim);
                if i == 0 && !pet.info().eats {
                    text(v, "NOT NEEDED", 31.0, y, hex("5a5a70"));
                    continue;
                }
                v.rect(30.0, y, 126.0, 5.0, hex("0d0d14"));
                let w = (124.0 * val / 100.0).round();
                if w > 0.0 {
                    v.rect(31.0, y + 1.0, w, 3.0, bar_color(*val));
                }
            }
        }
    }

    // ------------------------------------------------------------ play area
    let play = v.sub(0.0, PLAY_Y, 1.0);
    scenery::draw(&play, scene, t);
    weather::draw_back(&play, scene, ui.now, t);

    // Poops, lined up from the right.
    for i in 0..pet.poops {
        let x = VW - 14.0 - i as f32 * 11.0;
        art.draw(v, "poop", &["common"], x, GROUND_Y - 6.0, 1.0, DrawOpts::default());
        if (t * 3.0 + i as f32).sin() > 0.0 {
            v.rect(x + 2.0 + (t * 4.0 + i as f32).sin().round(), GROUND_Y - 11.0, 1.0, 2.0, hex("8a7a5a"));
        }
    }

    // Things an imp knocked over, lined up from the left.
    for i in 0..pet.messes {
        art.draw(v, "shards", &["common"], 6.0 + i as f32 * 12.0, GROUND_Y - 3.0, 1.0, DrawOpts::default());
    }

    let cx = ui.pet_x.round();
    // Shadow.
    v.rect(cx - 12.0, GROUND_Y - 1.0, 24.0, 2.0, Color::new(0.0, 0.0, 0.0, 0.2));

    match pet.phase {
        Phase::Egg => {
            let near = pet.egg_left < 8.0;
            let shake = if ui.egg_shake > 0.0 || (near && (t * 2.0).fract() < 0.3) {
                ((t * 40.0).sin() * 1.5).round()
            } else {
                0.0
            };
            let x = cx - 24.0 + shake;
            art.draw(v, "egg", &["common"], x, GROUND_Y - 46.0, 3.0, DrawOpts::default());
            if near {
                art.draw(v, "crack", &["common"], x, GROUND_Y - 46.0, 3.0, DrawOpts::default());
            }
        }
        Phase::Dead => {
            art.draw(v, "grave", &["common"], cx - 24.0, GROUND_Y - 44.0, 3.0, DrawOpts::default());
        }
        Phase::Alive => {
            let info = pet.info();
            let stage = pet.stage();
            let scale = if stage == Stage::Baby { 2.0 } else { 3.0 };
            let size = 16.0 * scale;
            let mut dy = 0.0;
            let mut flip = ui.face_left;
            let anim = ui.anim;
            match anim {
                Some((Reaction::Played, el)) => dy = -((el * PI * 2.0).sin().abs() * 18.0).round(),
                Some((Reaction::Ate, el)) => dy = if (el * 8.0).sin() > 0.0 { -1.0 } else { 0.0 },
                Some((Reaction::Refused, el)) => flip = (el * 7.0) as i32 % 2 == 0,
                Some((Reaction::Cured, el)) | Some((Reaction::Cleaned, el)) => {
                    dy = -((el * PI * 3.0).sin().abs() * 4.0).round()
                }
                _ if !pet.asleep => dy = if (t * 2.5).sin() > 0.0 { -1.0 } else { 0.0 },
                _ => {}
            }
            let hidden = info.stationary && (pet.asleep || ui.disguised);
            if hidden {
                dy = 0.0;
            }
            let opts = DrawOpts {
                flip,
                eyes_closed: pet.asleep || ui.next_blink < 0.0,
                solid: if ui.flash > 0.5 { Some(WHITE) } else { None },
                grey: if stage == Stage::Elder { 0.35 } else { 0.0 },
            };
            let look_key = pet.look_key();
            let sprite = PetSprite {
                sprite: if hidden { "mimic_closed" } else { info.sprite },
                species: info.sprite,
                look: look_key.as_deref(),
                shiny: pet.shiny,
                cane: stage == Stage::Elder,
            };
            // Kobolds shiver in the snow.
            let shiver = if pet.species == pet::Species::Kobold
                && pet.weather == Weather::Snow
                && !pet.asleep
                && anim.is_none()
                && (t * 0.5).fract() < 0.4
            {
                ((t * 40.0).sin()).round()
            } else {
                0.0
            };
            let (px, py) = (cx - size / 2.0 + shiver, GROUND_Y - size + dy);
            art.draw_pet(v, &sprite, px, py, scale, opts);

            // Neglected forms attract flies.
            if look_key.and_then(|k| art.look(&k)).is_some_and(|l| l.flies) {
                for k in 0..2 {
                    let a = t * 5.0 + k as f32 * PI;
                    let fx = cx + a.cos() * size * 0.4;
                    let fy = py + 2.0 + (t * 7.0 + k as f32).sin() * 3.0;
                    art.draw(v, "fly", &["common"], fx, fy, 1.0, DrawOpts::default());
                }
            }

            // Food being eaten next to the pet.
            if let Some((Reaction::Ate, el)) = anim {
                let bites = (el / 0.5) as i32;
                if bites < 4 {
                    let s = if bites < 2 { 2.0 } else { 1.0 };
                    let fx = cx + if ui.face_left { -size / 2.0 - 8.0 * s } else { size / 2.0 };
                    art.draw(v, "meat", &["common"], fx, GROUND_Y - 8.0 * s - 2.0, s, DrawOpts::default());
                }
            }

            // Thought bubble showing the most urgent need.
            if ui.anim.is_none() && !hidden {
                let need = need(pet);
                if let Some(icon) = need {
                    if (t * 1.5).fract() < 0.7 {
                        let bx = cx + size / 2.0 - 4.0;
                        let by = GROUND_Y - size - 10.0;
                        v.rect(bx - 1.0, by - 1.0, 12.0, 12.0, hex("1b1b24"));
                        v.rect(bx, by, 10.0, 10.0, WHITE);
                        v.rect(bx - 3.0, by + 10.0, 2.0, 2.0, WHITE);
                        let (w, h) = art.size(icon);
                        art.draw(v, icon, &["common"], bx + ((10.0 - w) / 2.0).floor(), by + ((10.0 - h) / 2.0).floor(), 1.0, DrawOpts::default());
                    }
                }
            }
        }
    }

    for p in &ui.particles {
        if p.sprite == "crumb" {
            v.rect(p.x, p.y, 1.0, 1.0, hex("a8692e"));
        } else {
            art.draw(v, p.sprite, &["common"], p.x, p.y, 1.0, DrawOpts::default());
        }
    }

    weather::draw_front(&play, scene, ui.now, t);

    // Time of day: tint the scene, fading into each new period over a minute.
    // Indoors, with torches and lanterns, it's half as strong.
    let outdoors = scenery::outdoors(scene);
    let now = ui.now;
    let tod = TimeOfDay::at(now);
    let prev = TimeOfDay::at(now + 3600 - pet::PERIOD_SECS);
    let fade = ((now % pet::PERIOD_SECS) as f32 / 60.0).min(1.0);
    let (a, b) = (sky_tint(prev), sky_tint(tod));
    let tint = Color::new(
        a.r + (b.r - a.r) * fade,
        a.g + (b.g - a.g) * fade,
        a.b + (b.b - a.b) * fade,
        (a.a + (b.a - a.a) * fade) * if outdoors { 1.0 } else { 0.5 },
    );
    if tint.a > 0.0 {
        v.rect(0.0, PLAY_Y, VW, PLAY_H, tint);
    }

    // Moon and stars on a night out of doors.
    if outdoors && tod == TimeOfDay::Night {
        v.rect(132.0, PLAY_Y + 8.0, 8.0, 8.0, hex("f2eecf"));
        v.rect(135.0, PLAY_Y + 7.0, 7.0, 7.0, Color::new(0.07, 0.09, 0.2, 1.0));
        for i in 0..14 {
            let x = (i * 53 % 157) as f32;
            let y = PLAY_Y + 3.0 + (i * 29 % 50) as f32;
            if ((t * 0.7 + i as f32 * 1.3).sin()) > -0.6 {
                v.rect(x, y, 1.0, 1.0, hex("fff6c0"));
            }
        }
    }
    if ui.flash > 0.0 {
        v.rect(0.0, PLAY_Y, VW, PLAY_H, Color::new(1.0, 1.0, 1.0, ui.flash.min(1.0) * 0.8));
    }

    // Journal shortcuts.
    let icons = [
        (BOOK_RECT, "ico_book", ui.book_glow > 0.0),
        (GRAVES_RECT, "ico_grave", false),
        (SCENES_RECT, "ico_scene", ui.scene_glow > 0.0),
        (STATS_RECT, "ico_stats", false),
        (MUSIC_RECT, "ico_music", false),
        (TROPHY_RECT, "ico_trophy", ui.trophy_glow > 0.0),
        (SETTINGS_RECT, "ico_gear", false),
    ];
    for (r, icon, glow) in icons {
        let hover = r.contains(mouse.into());
        let pulse = glow && (t * 4.0).sin() > 0.0;
        let bg = if pulse { hex("f2c94c") } else if hover { hex("4a4a66") } else { hex("1d1d2b") };
        v.rect(r.x, r.y, r.w, r.h, hex("0d0d14"));
        v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, bg);
        art.draw(v, icon, &["common"], r.x + 2.0, r.y + 2.0, 1.0, DrawOpts::default());
    }
    if !ui.audio.music_on() {
        // Strike through the note.
        let r = MUSIC_RECT;
        for i in 0..7 {
            v.rect(r.x + 2.0 + i as f32, r.y + 2.0 + i as f32, 1.0, 1.0, hex("e0504a"));
        }
    }

    // Speed badge, unless running at Normal speed.
    if pet.speed != Speed::Normal {
        let label = pet.speed.name().to_uppercase();
        let w = art::text_width(&label) + 4.0;
        let col = match pet.speed {
            Speed::Relaxed => hex("5fc45a"),
            Speed::Hardcore => hex("e0504a"),
            _ => hex("f2c94c"),
        };
        let x = SETTINGS_RECT.x + SETTINGS_RECT.w + 2.0;
        v.rect(x, PLAY_Y + 2.0, w, 11.0, hex("0d0d14"));
        v.rect(x + 1.0, PLAY_Y + 3.0, w - 2.0, 9.0, hex("1d1d2b"));
        text(v, &label, x + 2.0, PLAY_Y + 5.0, col);
    }

    // Frame around the play area.
    v.rect(0.0, PLAY_Y - 1.0, VW, 1.0, hex("0d0d14"));
    v.rect(0.0, PLAY_Y + PLAY_H, VW, 1.0, hex("0d0d14"));

    // ------------------------------------------------------------ message
    let msg = if pet.phase == Phase::Dead && ui.msg_t <= 0.0 {
        "PRESS ANY BUTTON FOR A NEW EGG".to_string()
    } else if ui.msg_t > 0.0 {
        ui.msg.to_uppercase()
    } else if pet.phase == Phase::Alive {
        // Cycle through facts about the pet.
        let info = pet.info();
        let shiny = if pet.shiny { "Shiny " } else { "" };
        let facts = [
            info.blurb.to_string(),
            pet.personality.map(|p| p.blurb().to_string()).unwrap_or_default(),
            format!("{}{} {}", shiny, pet.species.rarity(), info.name),
            format!("{} {}", pet.season.name(), TimeOfDay::at(ui.now).name()),
            pet.weather.name().to_string(),
        ];
        facts[(t / 4.0) as usize % facts.len()].to_uppercase()
    } else {
        String::new()
    };
    text_centered(v, &msg, VW / 2.0, MSG_Y, white);

    // ------------------------------------------------------------ buttons
    for (i, (label, icon, _, _)) in BUTTONS.iter().enumerate() {
        let r = button_rect(i);
        let hover = r.contains(mouse.into());
        v.rect(r.x, r.y, r.w, r.h, hex("0d0d14"));
        v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, if hover { hex("4a4a66") } else { hex("33334a") });
        v.rect(r.x + 1.0, r.y + r.h - 3.0, r.w - 2.0, 2.0, hex("25253a"));
        art.draw(v, icon, &["common"], r.x + (r.w - 16.0) / 2.0, r.y + 4.0, 2.0, DrawOpts::default());
        text_centered(v, label, r.x + r.w / 2.0, r.y + 22.0, if hover { white } else { hex("c0c0d0") });
        text(v, &format!("{}", i + 1), r.x + 2.0, r.y + 2.0, hex("6a6a88"));
    }
}
