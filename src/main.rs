// Nested `if let` + `if` would collapse into let-chains, which need edition
// 2024, but the Android build compiles as edition 2021 (see android/build.sh).
#![allow(clippy::collapsible_if)]

mod art;
mod audio;
mod achievements;
mod games;
mod input;
mod journal;
mod notices;
mod scene;
mod ui;
mod pet;
mod platform;
mod save;
mod scenery;
mod screens;
mod shop;
mod species;
mod training;
mod weather;

use audio::{Audio, Sfx};
use journal::Journal;
use art::{Art, View, VW};
use macroquad::prelude::*;
use pet::{DeathCause, Event, Pet, Phase, Speed};
use ui::{Screen, Ui};

fn window_conf() -> Conf {
    Conf {
        window_title: "RustPet".to_owned(),
        window_width: 640,
        window_height: 800,
        window_resizable: true,
        // Built-in art: mods are read once the game is running.
        icon: Some(window_icon(&Art::builtin())),
        platform: miniquad::conf::Platform {
            // Matches linux/io.github.jasonbatson.rustpet.desktop, so KDE and
            // GNOME show that entry's icon and name for the window.
            linux_wm_class: "io.github.jasonbatson.rustpet",
            ..Default::default()
        },
        ..Default::default()
    }
}

/// The app icon (the Baby Dragon) for the title bar and taskbar, at the three
/// sizes miniquad wants: the 16x16 sprite at 1x, 2x and 4x.
fn window_icon(art: &Art) -> miniquad::conf::Icon {
    let px = |scale| art.rgba("dragon", &["dragon"], scale);
    miniquad::conf::Icon {
        small: px(1).try_into().unwrap(),
        medium: px(2).try_into().unwrap(),
        big: px(4).try_into().unwrap(),
    }
}

/// Notices the window being minimised or losing focus (on Android: the app
/// being paused), so the game can save before it might be killed, and send
/// notifications while it's in the background.
struct Lifecycle {
    subscriber: usize,
    hidden: bool,
    /// Whether the window is minimised or unfocused right now.
    away: bool,
}

impl Lifecycle {
    fn new() -> Self {
        Lifecycle { subscriber: utils::register_input_subscriber(), hidden: false, away: false }
    }

    /// Whether the window was hidden since the last call.
    fn hidden(&mut self) -> bool {
        utils::repeat_all_miniquad_input(self, self.subscriber);
        std::mem::take(&mut self.hidden)
    }
}

impl miniquad::EventHandler for Lifecycle {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) {
        self.hidden = true;
        self.away = true;
    }
    fn window_restored_event(&mut self) {
        self.away = false;
    }
}

/// A gap between frames longer than this (seconds) counts as time away.
const CATCH_UP_AFTER: u64 = 5;

/// Seconds between automatic saves while playing.
const SAVE_EVERY: f32 = 15.0;

#[macroquad::main(window_conf)]
async fn main() {
    macroquad::rand::srand(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1),
    );
    prevent_quit();

    // Species first: the journal and save name them.
    let art = Art::load();
    species::install(&art);
    let mut journal = Journal::load();
    let mut ui = Ui {
        art,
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
        lay: ui::Layout::SMALL,
        scroll: 0,
        mastery_tab: false,
        cursor: 0,
        page_cursor: 0,
        keys: false,
        last_mouse: (0.0, 0.0),
        book_glow: 0.0,
        trophy_glow: 0.0,
        scene_glow: 0.0,
        clock: None,
        now: pet::now_secs(),
        clock_ahead: 0.0,
        menu: None,
        drill: None,
        game: None,
        menu_t: 0.0,
        eating: "meat",
        chubby: None,
        shop: ui::ShopState::default(),
    };

    let mut pet = match save::load(!scenery::outdoors(journal.scene()), journal.speed, journal.nest()) {
        Ok((mut p, away)) => {
            if p.phase == Phase::Dead {
                ui.say("Your pet passed on while you were away...");
            } else if p.welcome_prank() {
                ui.audio.play(Sfx::Crash);
                ui.say(format!("Welcome back! Crash! {} had a trap ready.", p.name));
            } else if away >= 60 {
                ui.say(format!("Welcome back! Away {}h {}m", away / 3600, away / 60 % 60));
            } else {
                ui.say("Welcome back!");
            }
            p
        }
        Err(e) => {
            ui.say(match e {
                save::LoadError::Missing => "An egg! Tap it to warm it.",
                save::LoadError::TooNew(_) => "Save is from a newer game. Backed up.",
                save::LoadError::Corrupt(_) => "Save was damaged. Backed up.",
            });
            let mut p = Pet::new_egg();
            p.egg = journal.take_egg();
            journal.save();
            p
        }
    };

    if journal.observe(&pet) {
        journal.save();
    }

    let mut lifecycle = Lifecycle::new();
    let mut notices = notices::Notices::default();
    let mut events = Vec::new();
    let mut wall = pet::now_secs();
    loop {
        let dt = get_frame_time().min(0.25);
        let view = View::fit();
        ui.lay = ui::Layout::of(&view);

        // ------------------------------------------------------------ input
        let mouse = view.to_virtual(mouse_position());
        let quit = input::handle(&mut ui, &mut pet, &mut journal, mouse);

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
        pet.nest = journal.nest();

        // The game stops running while an Android app is in the background
        // (or a laptop sleeps), and a frame's time step is capped, so catch up
        // on any longer gap as time away.
        let was = std::mem::replace(&mut wall, pet::now_secs());
        if wall.saturating_sub(was) > CATCH_UP_AFTER && pet.phase != Phase::Dead {
            let away = pet.catch_up(was, wall);
            if pet.phase == Phase::Dead {
                ui.say("Your pet passed on while you were away...");
            } else if away >= 60 {
                ui.say(format!("Welcome back! Away {}h {}m", away / 3600, away / 60 % 60));
            }
            pet.save();
        }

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
        // Drills and games run in real time, whatever the game speed.
        ui::tick_drill(&mut ui, &mut pet, &mut journal, dt);
        ui::tick_game(&mut ui, &mut pet, &mut journal, dt);
        let (away, notify) = (lifecycle.away, !journal.notifications_off);
        for e in events.drain(..) {
            ui.audio.play(match e {
                Event::Hatched => Sfx::Hatch,
                Event::BecameTeen | Event::BecameElder => Sfx::Grow,
                Event::Evolved | Event::Mastered => Sfx::Evolve,
                Event::Pooped => Sfx::Poop,
                Event::Prank => Sfx::Crash,
                Event::GotSick => Sfx::Sick,
                Event::FellAsleep => Sfx::Sleep,
                Event::WokeUp => Sfx::Wake,
                Event::Died => Sfx::Die,
                Event::Coin => Sfx::Coin,
            });
            match e {
                Event::Hatched => {
                    ui.flash = 1.0;
                    if pet.shiny {
                        ui.say(format!("A SHINY {}! Meet {}!", pet.info().name, pet.name));
                        ui.burst("sparkle", 16);
                    } else if pet.info().secret {
                        ui.say(format!("A secret {}! Meet {}!", pet.info().name, pet.name));
                        ui.burst("sparkle", 12);
                    } else {
                        ui.say(format!("It's a {}! Meet {}!", pet.info().name, pet.name));
                    }
                }
                Event::BecameTeen => ui.say(format!("{} is a teen now!", pet.name)),
                Event::Evolved => {
                    ui.flash = 1.0;
                    ui.burst("sparkle", 12);
                    journal.earn(shop::EVOLVE_PAY);
                    journal.save();
                    ui.burst("coin", 6);
                    let msg = format!("{} became a {}!", pet.name, pet.title());
                    notices.event(&pet.name, &msg, away, notify);
                    ui.say(msg);
                }
                Event::Mastered => {
                    ui.flash = 1.0;
                    ui.burst("sparkle", 20);
                    journal.earn(shop::EVOLVE_PAY);
                    journal.save();
                    ui.burst("coin", 6);
                    ui.say(format!("{} became a {}!", pet.name, pet.title()));
                }
                Event::BecameElder => ui.say(format!("{} is getting old...", pet.name)),
                Event::Prank => ui.say(format!("Crash! {} broke something.", pet.name)),
                Event::Pooped => ui.say("Uh oh... a stinky surprise."),
                Event::GotSick => ui.say(format!("{} is sick! Give meds.", pet.name)),
                Event::FellAsleep => ui.say(if pet.night { "Bedtime. Zzz..." } else { "Time for a nap. Zzz..." }),
                Event::WokeUp => ui.say(format!("{} woke up!", pet.name)),
                Event::Died => {
                    let msg = match pet.death {
                        Some(DeathCause::OldAge) => format!("{} lived a long, full life.", pet.name),
                        Some(c) => format!("{} died: {}", pet.name, c.describe()),
                        None => format!("{} has passed on...", pet.name),
                    };
                    notices.event(&pet.name, &msg, away, notify);
                    ui.say(msg);
                    pet.save();
                }
                Event::Coin => {
                    journal.earn(1);
                    journal.save();
                    ui.spawn("coin", ui.pet_x - 2.0, ui.lay.ground_y() - 40.0, 0.0, -12.0, 1.2);
                    // Quietly, unless the message bar is free.
                    if ui.msg_t <= 0.0 {
                        ui.say(format!("{} is happy! +1 coin", pet.name));
                    }
                }
            }
        }

        // Getting chubby, from food, or slimming down, from Food being used
        // up or from play.
        let chubby = pet.phase == Phase::Alive && pet.chubby();
        if ui.chubby.is_some_and(|was| was != chubby) && pet.phase == Phase::Alive {
            ui.say(if chubby {
                format!("{} is getting chubby!", pet.name)
            } else {
                format!("{} slimmed down.", pet.name)
            });
        }
        ui.chubby = Some(chubby);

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

        // A species unlocked: it can hatch from now on (a secret one is
        // certain to hatch from the next egg).
        let fresh = journal.unlock();
        if !fresh.is_empty() {
            journal.save();
            ui.book_glow = 8.0;
            ui.say(species::unlock_message(&fresh));
            ui.audio.play(Sfx::Evolve);
        }

        let unlocked = journal.award(&pet);
        if !unlocked.is_empty() {
            journal.earn(shop::ACHIEVEMENT_PAY * unlocked.len() as u32);
            journal.save();
            ui.burst("coin", 6);
            ui.trophy_glow = 8.0;
            let more = if unlocked.len() > 1 { format!(" (+{})", unlocked.len() - 1) } else { String::new() };
            ui.say(format!("Achievement: {}{}", unlocked[0].name(), more));
            ui.audio.play(Sfx::Evolve);
        }

        // Save every few seconds, and straight away when the window is hidden:
        // the game might not get a quit event (Android kills paused apps).
        let hidden = lifecycle.hidden();
        notices.update(&pet, lifecycle.away, !journal.notifications_off);
        ui.save_timer += dt;
        if ui.save_timer > SAVE_EVERY || hidden {
            ui.save_timer = 0.0;
            pet.save();
        }
        if quit {
            pet.save();
            if platform::CAN_QUIT || is_quit_requested() {
                break;
            }
            // Back on the game screen, on Android: go to the background.
            platform::hide();
        }

        ui::update_ui(&mut ui, &pet, dt);
        let focus = ui.page_focus();
        match ui.screen {
            Screen::Game => scene::draw(&view, &ui, &pet, journal.scene(), journal.coins, mouse),
            Screen::Scenery => screens::draw_scenes(&view, &journal, mouse, get_time() as f32, focus),
            Screen::Bestiary => screens::draw_bestiary(&view, &ui.art, &journal, ui.scroll, mouse, focus, ui.mastery_tab),
            Screen::Settings => screens::draw_settings(&view, &journal, mouse, focus),
            Screen::Achievements => screens::draw_achievements(&view, &journal, ui.scroll, mouse, focus),
            Screen::Stats => screens::draw_stats(&view, &ui.art, &journal, &pet, mouse, focus),
            Screen::Graveyard => screens::draw_graveyard(&view, &ui.art, &journal, ui.scroll, mouse, focus),
            Screen::Shop => {
                let shop = screens::ShopView { state: ui.shop, weather: pet.weather, scroll: ui.scroll };
                screens::draw_shop(&view, &ui.art, &journal, &shop, mouse, focus)
            }
        }
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_icon_is_the_dragon() {
        let icon = window_icon(&Art::builtin());
        // Top-left is transparent; row 5, column 4 is the dragon's dark outline.
        assert_eq!(icon.small[..4], [0, 0, 0, 0]);
        assert_eq!(icon.small[(5 * 16 + 3) * 4..][..4], [0x16, 0x0e, 0x2a, 255]);
        // The big one is the same picture at 4x.
        assert_eq!(icon.big[(5 * 4 * 64 + 3 * 4) * 4..][..4], [0x16, 0x0e, 0x2a, 255]);
    }
}
