//! Keyboard and mouse handling: screen switching, care buttons and the pet.
//!
//! Everything can be reached three ways: with the mouse (or a tap), with the
//! keyboard shortcuts, and with only Up / Down / Select (Enter or Space) plus
//! Back (Escape), moving a cursor over the controls.

use crate::achievements;
use crate::audio::Sfx;
use crate::games::{Kind, HOLES};
use crate::journal::Journal;
use crate::pet::{Food, Pet, Phase, Reaction, Species};
use crate::scenery;
use crate::screens;
use crate::training::{Stat, RUNES};
use crate::ui::*;
use macroquad::prelude::*;

/// This frame's cursor keys.
#[derive(Default, Clone, Copy)]
struct Nav {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    select: bool,
}

/// Handle this frame's input. Returns true if the player asked to quit.
pub fn handle(ui: &mut Ui, pet: &mut Pet, journal: &mut Journal, mouse: (f32, f32)) -> bool {
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    if clicked || mouse != ui.last_mouse {
        ui.keys = false;
    }
    ui.last_mouse = mouse;

    let mut nav = Nav {
        up: is_key_pressed(KeyCode::Up),
        down: is_key_pressed(KeyCode::Down),
        left: is_key_pressed(KeyCode::Left),
        right: is_key_pressed(KeyCode::Right),
        select: is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space),
    };
    // Android's back button arrives as KeyCode::Back.
    let back = is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back);
    if !ui.keys && (nav.up || nav.down || nav.left || nav.right || nav.select) {
        // The first key press only shows the cursor, so a stray key never
        // acts on something the player can't see is selected. A dead pet is
        // the exception: any button brings a new egg.
        ui.keys = true;
        let new_egg = nav.select && ui.screen == Screen::Game && pet.phase == Phase::Dead;
        if !new_egg {
            nav = Nav::default();
        }
    }

    let screen_before = ui.screen;
    // Back closes a menu, or stops a drill or game, before it leaves the
    // game screen.
    let in_game = back && ui.screen == Screen::Game;
    let close = in_game && (ui.menu.is_some() || ui.drill.is_some() || ui.game.is_some());
    let quit = is_quit_requested() || (in_game && !close);
    if close {
        if ui.drill.take().is_some() {
            ui.say("Training stopped.");
        }
        if ui.game.take().is_some() {
            ui.say("Game stopped.");
        }
        ui.menu = None;
        ui.audio.play(Sfx::Click);
    } else if back {
        ui.screen = Screen::Game;
    } else {
        shortcuts(ui);
    }
    if ui.screen == screen_before {
        if ui.screen == Screen::Game {
            game(ui, pet, journal, mouse, clicked, nav);
        } else {
            page(ui, journal, mouse, clicked, nav);
        }
    }

    if ui.screen != screen_before {
        ui.audio.play(Sfx::Click);
        opened(ui);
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

/// Open `want`, or close it if it is already open.
fn toggle(ui: &mut Ui, want: Screen) {
    ui.screen = if ui.screen == want { Screen::Game } else { want };
}

/// The journal screens' letter shortcuts, which work from any screen.
fn shortcuts(ui: &mut Ui) {
    let keys = [
        (KeyCode::B, Screen::Bestiary),
        (KeyCode::G, Screen::Graveyard),
        (KeyCode::H, Screen::Stats),
        (KeyCode::A, Screen::Achievements),
        (KeyCode::O, Screen::Settings),
        (KeyCode::S, Screen::Scenery),
    ];
    if let Some((_, screen)) = keys.iter().find(|(k, _)| is_key_pressed(*k)) {
        toggle(ui, *screen);
    }
}

/// Reset the per-screen state after switching screens.
fn opened(ui: &mut Ui) {
    // Leaving the game abandons a drill or game.
    ui.drill = None;
    ui.game = None;
    // Journal screens start with the cursor on the back button, so Select
    // closes them straight away.
    ui.page_cursor = page_items(ui.screen);
    match ui.screen {
        Screen::Bestiary => ui.book_glow = 0.0,
        Screen::Achievements => ui.trophy_glow = 0.0,
        Screen::Scenery => ui.scene_glow = 0.0,
        _ => {}
    }
    if matches!(ui.screen, Screen::Bestiary | Screen::Graveyard | Screen::Achievements) {
        ui.scroll = 0;
    }
}

/// The game screen: care buttons, the pet and the icon row.
fn game(ui: &mut Ui, pet: &mut Pet, journal: &mut Journal, mouse: (f32, f32), clicked: bool, nav: Nav) {
    if ui.drill.is_some() {
        drill(ui, mouse, clicked, nav);
        return;
    }
    if ui.game.is_some() {
        play_game(ui, mouse, clicked, nav);
        return;
    }
    // The cursor skips care-button slots an open menu doesn't fill.
    let n = Target::COUNT;
    let slots = ui.slots();
    let step = if nav.down || nav.right {
        1
    } else if nav.up || nav.left {
        n - 1
    } else {
        0
    };
    if step > 0 {
        loop {
            ui.cursor = (ui.cursor + step) % n;
            if !matches!(Target::at(ui.cursor), Target::Care(i) if i >= slots) {
                break;
            }
        }
    }

    let m: Vec2 = mouse.into();
    // Number keys pick from a menu when one is open; letter keys are always
    // the care buttons.
    let mut letter = false;
    let target = if nav.select {
        Some(Target::at(ui.cursor))
    } else if clicked {
        let icon = ICONS.iter().position(|(r, _)| r.contains(m)).map(Target::Icon);
        let care = (0..slots).find(|i| ui.lay.slot_rect(*i, slots).contains(m)).map(Target::Care);
        let at_pet = ui.lay.pet_rect(ui.pet_x).contains(m).then_some(Target::Pet);
        icon.or(care).or(at_pet)
    } else if let Some(i) = BUTTONS.iter().position(|b| is_key_pressed(b.2)) {
        Some(Target::Care(i))
    } else {
        letter = true;
        BUTTONS.iter().position(|b| is_key_pressed(b.3)).map(Target::Care)
    };

    // With a menu open, the care buttons are its choices. Anything else,
    // including a click on nothing, closes the menu.
    if let Some(menu) = ui.menu.filter(|_| clicked || target.is_some()) {
        ui.menu = None;
        match target {
            Some(Target::Care(i)) if !letter && i < menu.len() => {
                choose(ui, pet, journal, menu, i);
                return;
            }
            // The menu's own letter, a number past its last choice, or a
            // click on nothing only closes it.
            None | Some(Target::Care(_)) if !letter => {
                ui.audio.play(Sfx::Click);
                return;
            }
            Some(Target::Care(i)) if i == menu.button() => {
                ui.audio.play(Sfx::Click);
                return;
            }
            _ => {}
        }
    }

    match target {
        Some(Target::Icon(i)) => icon(ui, journal, i),
        Some(Target::Care(_) | Target::Pet) if pet.phase == Phase::Dead => {
            *pet = Pet::new_egg();
            ui.anim = None;
            ui.particles.clear();
            ui.say("A new egg! Tap it to warm it.");
            ui.audio.play(Sfx::Tap);
            pet.save();
        }
        Some(Target::Care(i)) => care(ui, pet, journal, i),
        Some(Target::Pet) => touch_pet(ui, pet),
        None => {}
    }
}

/// One of the icons along the top of the play area, by index into `ICONS`.
fn icon(ui: &mut Ui, journal: &mut Journal, i: usize) {
    match i {
        0 => toggle(ui, Screen::Bestiary),
        1 => toggle(ui, Screen::Graveyard),
        2 => toggle(ui, Screen::Scenery),
        3 => toggle(ui, Screen::Stats),
        4 => {
            journal.volume = journal.volume.toggle_music();
            journal.save();
            ui.audio.set_volume(journal.volume);
            ui.say(if journal.volume.music() { "Music on" } else { "Music off" });
            ui.audio.play(Sfx::Click);
        }
        5 => toggle(ui, Screen::Achievements),
        _ => toggle(ui, Screen::Settings),
    }
}

/// Feed, Play or Train (which open their menus), clean or medicine, by
/// index into `BUTTONS`.
fn care(ui: &mut Ui, pet: &mut Pet, journal: &mut Journal, i: usize) {
    if i < 3 {
        // Only offer food, games or training to a pet that's awake for them;
        // otherwise the pet says why not.
        let menu = [Menu::Food, Menu::Play, Menu::Train][i];
        if let Err(e) = pet.awake_check() {
            ui.react(if i == 0 { pet.feed(Food::Meat) } else { e });
        } else {
            ui.open_menu(menu);
            ui.say(match menu {
                Menu::Food => format!("What should {} eat?", pet.name),
                Menu::Play => format!("What should {} play?", pet.name),
                Menu::Train => format!("What should {} train?", pet.name),
            });
            ui.audio.play(Sfx::Click);
        }
        return;
    }
    let mess = (pet.poops + pet.messes) as u32;
    let result = if i == 3 { pet.clean() } else { pet.medicine() };
    let c = &mut journal.counts;
    match result.1 {
        Reaction::Cured => c.cured += 1,
        Reaction::Cleaned => c.cleaned += mess,
        _ => {}
    }
    if matches!(result.1, Reaction::Cured | Reaction::Cleaned) {
        journal.save();
    }
    ui.react(result);
    pet.save();
}

/// The `i`th choice on a menu.
fn choose(ui: &mut Ui, pet: &mut Pet, journal: &mut Journal, menu: Menu, i: usize) {
    match menu {
        Menu::Food => eat(ui, pet, journal, Food::ALL[i]),
        Menu::Play => match pet.can_play() {
            Ok(()) => ui.start_game(Kind::ALL[i]),
            Err(e) => ui.react(e),
        },
        Menu::Train => match pet.can_train() {
            Ok(()) => {
                ui.start_drill(Stat::ALL[i]);
                // Spell runes are picked with the cursor on the care buttons.
                if ui.cursor >= RUNES {
                    ui.cursor = 0;
                }
            }
            Err(e) => ui.react(e),
        },
    }
}

/// Input during a game from the Play menu. Catch is steered: hold Left or
/// Right, hold a button, or hold a finger on the play area where the pet
/// should run. The others take a choice: a tap on a button (or, in
/// Whack-a-Rat, on a hole), its number key, or the cursor and Select; in
/// Guess, Left and Right pick too.
fn play_game(ui: &mut Ui, mouse: (f32, f32), clicked: bool, nav: Nav) {
    let Some(kind) = ui.game.as_ref().map(|g| g.kind) else { return };
    let n = kind.choices();
    let m: Vec2 = mouse.into();
    let button = (0..n).find(|i| ui.lay.slot_rect(*i, n).contains(m));
    let on_icon = ICONS.iter().any(|(r, _)| r.contains(m));
    let in_play = m.y >= PLAY_Y && m.y < PLAY_Y + ui.lay.play_h() && !on_icon;

    if kind == Kind::Catch {
        let held = is_mouse_button_down(MouseButton::Left);
        let mut dir = 0.0;
        if is_key_down(KeyCode::Left) || (held && button == Some(0)) {
            dir -= 1.0;
        }
        if is_key_down(KeyCode::Right) || (held && button == Some(1)) {
            dir += 1.0;
        }
        let (lo, hi) = ui.lay.roam();
        if let Some(g) = ui.game.as_mut() {
            if dir == 0.0 && held && in_play {
                let to = (m.x - lo) / (hi - lo) - g.x;
                if to.abs() > 0.03 {
                    dir = to.signum();
                }
            }
            g.steer(dir);
        }
        return;
    }

    let number = BUTTONS[..n].iter().position(|b| is_key_pressed(b.2));
    let arrow = if kind == Kind::Guess && is_key_pressed(KeyCode::Left) {
        Some(0)
    } else if kind == Kind::Guess && is_key_pressed(KeyCode::Right) {
        Some(1)
    } else {
        None
    };
    // A hole is the column of the play area above its button.
    let hole = (kind == Kind::Whack && in_play)
        .then(|| (0..HOLES).find(|i| {
            let r = ui.lay.slot_rect(*i, HOLES);
            m.x >= r.x - 0.5 && m.x < r.right() + 0.5
        }))
        .flatten();
    if kind != Kind::Guess {
        if nav.down || nav.right {
            ui.cursor = (ui.cursor + 1) % n;
        }
        if nav.up || nav.left {
            ui.cursor = (ui.cursor + n - 1) % n;
        }
    }
    let pick = if let Some(i) = number.or(arrow) {
        Some(i)
    } else if clicked {
        button.or(hole)
    } else if nav.select {
        Some(ui.cursor % n)
    } else {
        None
    };
    if let Some(i) = pick {
        if let Some(cue) = ui.game.as_mut().and_then(|g| g.press(i)) {
            ui.cue(cue);
        }
    }
}

/// Input during a training drill. Lift and Dash take any press: a tap on the
/// play area or the button, Space, Enter or a number key. Spell takes a rune:
/// a tap on one, its number key, or the cursor and Select.
fn drill(ui: &mut Ui, mouse: (f32, f32), clicked: bool, nav: Nav) {
    let Some(stat) = ui.drill.as_ref().map(|d| d.stat) else { return };
    let m: Vec2 = mouse.into();
    // Spell has a button for each rune; the others one big button.
    let n = if stat == Stat::Magic { RUNES } else { 1 };
    let number = BUTTONS[..RUNES].iter().position(|b| is_key_pressed(b.2));
    let button = (0..n).find(|i| ui.lay.slot_rect(*i, n).contains(m));
    let on_icon = ICONS.iter().any(|(r, _)| r.contains(m));
    let in_play = m.y >= PLAY_Y && m.y < PLAY_Y + ui.lay.play_h() && !on_icon;
    let press = if stat == Stat::Magic {
        if nav.down || nav.right {
            ui.cursor = (ui.cursor + 1) % RUNES;
        }
        if nav.up || nav.left {
            ui.cursor = (ui.cursor + RUNES - 1) % RUNES;
        }
        if number.is_some() {
            Some(number)
        } else if clicked {
            button.map(Some)
        } else if nav.select {
            Some(Some(ui.cursor % RUNES))
        } else {
            None
        }
    } else {
        let key = [KeyCode::Space, KeyCode::Enter, KeyCode::KpEnter].into_iter().any(is_key_pressed);
        (key || number.is_some() || (clicked && (button.is_some() || in_play))).then_some(None)
    };
    if let Some(rune) = press {
        if let Some(beat) = ui.drill.as_mut().and_then(|d| d.press(rune)) {
            ui.beat(beat);
        }
    }
}

/// Feed the pet a food from the Feed menu.
fn eat(ui: &mut Ui, pet: &mut Pet, journal: &mut Journal, food: Food) {
    let result = pet.feed(food);
    if result.1 == Reaction::Ate {
        ui.eating = food.sprite(pet.species);
        journal.counts.fed += 1;
        journal.save();
    }
    ui.react(result);
    pet.save();
}

/// Tap the egg, pat the pet, or catch a mimic out.
fn touch_pet(ui: &mut Ui, pet: &mut Pet) {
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
            ui.spawn("heart", ui.pet_x, ui.lay.ground_y() - 44.0, 0.0, -12.0, 1.2);
        }
        _ => {}
    }
}

/// How many things the cursor can select on a journal screen, not counting
/// the back button, which comes after them. Scrolling screens use Up/Down to
/// scroll instead, so have none.
pub fn page_items(screen: Screen) -> usize {
    match screen {
        Screen::Bestiary => Species::count(),
        Screen::Scenery => scenery::all().count(),
        Screen::Settings => screens::SETTING_ROWS,
        _ => 0,
    }
}

/// How far a scrolling screen can scroll, or None if it doesn't scroll.
fn max_scroll(screen: Screen, journal: &Journal, lay: &Layout) -> Option<usize> {
    match screen {
        Screen::Bestiary => Some(Species::count().saturating_sub(screens::bestiary_per_page(lay.h))),
        Screen::Graveyard => Some(journal.graves.len().saturating_sub(screens::graves_per_page(lay.h))),
        Screen::Achievements => {
            Some(achievements::Achievement::ALL.len().saturating_sub(screens::achievements_per_page(lay.h)))
        }
        _ => None,
    }
}

/// A journal screen: the bestiary, graveyard, backgrounds, stats, settings
/// or achievements.
fn page(ui: &mut Ui, journal: &mut Journal, mouse: (f32, f32), clicked: bool, nav: Nav) {
    let m: Vec2 = mouse.into();
    let items = page_items(ui.screen);
    let back = items;
    let (footer, up, down) = (screens::footer_rect(ui.lay.h), screens::scroll_up(ui.lay.h), screens::scroll_down(ui.lay.h));

    // Up/Down move the cursor on screens with things to select, and scroll
    // the others. The wheel and the arrow buttons always scroll.
    if items > 0 {
        if nav.down {
            ui.page_cursor = (ui.page_cursor + 1) % (items + 1);
        }
        if nav.up {
            ui.page_cursor = (ui.page_cursor + items) % (items + 1);
        }
    }
    if let Some(max) = max_scroll(ui.screen, journal, &ui.lay) {
        // A bigger window shows more per page.
        ui.scroll = ui.scroll.min(max);
        let wheel = mouse_wheel().1;
        let arrows = max > 0;
        let keys = items == 0;
        if (keys && nav.down) || wheel < 0.0 || (clicked && arrows && down.contains(m)) {
            ui.scroll = (ui.scroll + 1).min(max);
        }
        if (keys && nav.up) || wheel > 0.0 || (clicked && arrows && up.contains(m)) {
            ui.scroll = ui.scroll.saturating_sub(1);
        }
        if ui.screen == Screen::Bestiary && (nav.up || nav.down) && ui.page_cursor < items {
            ui.scroll = follow(ui.scroll, ui.page_cursor, screens::bestiary_per_page(ui.lay.h));
        }
        if clicked && arrows && (up.contains(m) || down.contains(m)) {
            return;
        }
    }

    if clicked && footer.contains(m) {
        ui.screen = Screen::Game;
        return;
    }

    match ui.screen {
        Screen::Bestiary => {
            if nav.left || nav.right {
                ui.mastery_tab = !ui.mastery_tab;
            }
            for tab in [false, true] {
                if clicked && screens::bestiary_tab_rect(tab).contains(m) {
                    ui.mastery_tab = tab;
                    return;
                }
            }
        }
        Screen::Settings => {
            let row = (0..screens::SETTING_ROWS).find(|i| screens::setting_rect(*i).contains(m));
            if let (true, Some(i)) = (clicked, row) {
                ui.page_cursor = i;
                change_setting(ui, journal);
                return;
            }
            if (nav.select || nav.right) && ui.page_cursor < items {
                change_setting(ui, journal);
                return;
            }
        }
        Screen::Scenery => {
            let tapped = (0..items).find(|i| screens::scene_rect(*i).contains(m));
            if let (true, Some(i)) = (clicked, tapped) {
                use_scene(ui, journal, i);
            }
            if nav.select && ui.page_cursor < items {
                use_scene(ui, journal, ui.page_cursor);
                return;
            }
        }
        _ => {}
    }

    // Select on the back button closes the screen. Screens with nothing else
    // to select only have the back button.
    if nav.select && (ui.page_cursor == back || ui.screen != Screen::Bestiary) {
        ui.screen = Screen::Game;
    }
}

/// The scroll position that keeps row `row` on a page of `per_page` rows,
/// moving as little as possible from `scroll`.
fn follow(scroll: usize, row: usize, per_page: usize) -> usize {
    if row < scroll {
        row
    } else if row >= scroll + per_page {
        row + 1 - per_page
    } else {
        scroll
    }
}

/// Move to the `i`th background, if it is unlocked.
fn use_scene(ui: &mut Ui, journal: &mut Journal, i: usize) {
    let Some(scene) = scenery::all().nth(i) else { return };
    if journal.has_scene(scene) && journal.background != scene {
        journal.background = scene;
        journal.save();
        ui.say(format!("Moved to the {}.", scenery::name(scene)));
        ui.audio.play(Sfx::Click);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolling_follows_the_cursor() {
        // A page of 10 rows, scrolled to show rows 5..15.
        assert_eq!(follow(5, 7, 10), 5, "already on the page");
        assert_eq!(follow(5, 4, 10), 4, "just above: scroll up one");
        assert_eq!(follow(5, 15, 10), 6, "just below: scroll down one");
        assert_eq!(follow(5, 0, 10), 0, "wrapped round to the top");
        assert_eq!(follow(0, 19, 10), 10, "wrapped round to the bottom");
    }
}
