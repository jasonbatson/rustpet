//! Keyboard and mouse handling: screen switching, care buttons and the pet.

use crate::achievements;
use crate::art::{self, VW};
use crate::audio::Sfx;
use crate::journal::Journal;
use crate::pet::{Pet, Phase, Reaction};
use crate::scenery;
use crate::screens;
use crate::ui::*;
use macroquad::prelude::*;

/// Handle this frame's input. Returns true if the player asked to quit.
pub fn handle(ui: &mut Ui, pet: &mut Pet, journal: &mut Journal, mouse: (f32, f32)) -> bool {
    let mut pressed: Option<usize> = None;
    for (i, b) in BUTTONS.iter().enumerate() {
        if is_key_pressed(b.2) || is_key_pressed(b.3) {
            pressed = Some(i);
        }
    }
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
        change_setting(ui, journal);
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
            change_setting(ui, journal);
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
            *pet = Pet::new_egg();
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
        cycle_speed(ui, journal);
    }
    if is_key_pressed(KeyCode::V) {
        cycle_volume(ui, journal);
    }
    quit
}
