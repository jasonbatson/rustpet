//! Drawing the play area.

use crate::art::{self, hex, text, text_centered, DrawOpts, PetSprite, View, VW};
use crate::pet::{self, Pet, Phase, Reaction, Speed, Stage, TimeOfDay};
use crate::games::{Game, Hand, Kind, Step as Turn, HOLES, REACH};
use crate::scenery;
use crate::shop::{Egg, EggKind};
use crate::training::{Drill, Stat, Step, LIFT_ZONE, ROUNDS, RUNES};
use crate::ui::*;
use crate::weather::{self, Weather};
use macroquad::prelude::*;
use std::f32::consts::PI;

/// Overlay colour for each time of day.
pub fn sky_tint(tod: TimeOfDay) -> Color {
    match tod {
        TimeOfDay::Morning => Color::new(1.0, 0.72, 0.45, 0.14),
        TimeOfDay::Midday => Color::new(1.0, 1.0, 0.9, 0.0),
        TimeOfDay::Dusk => Color::new(0.6, 0.22, 0.38, 0.3),
        TimeOfDay::Night => Color::new(0.02, 0.03, 0.12, 0.45),
    }
}

/// The most urgent thing the pet needs, as a thought-bubble icon.
pub fn need(pet: &Pet) -> Option<&'static str> {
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
pub fn fmt_age(secs: f64) -> String {
    let m = (secs / 60.0) as u64;
    match m {
        0..60 => format!("{m}m"),
        60..1440 => format!("{}h", m / 60),
        _ => format!("{}d", m / 1440),
    }
}

/// Width of the energy meter at the right of the header.
const ENERGY_W: f32 = 28.0;

/// The need each care button meets, out of 100, and whether it wants doing
/// now (as the thought bubble would say). None when there's nothing to show:
/// before hatching, after death, or food for a pet that doesn't eat.
pub fn care_need(pet: &Pet, button: usize) -> Option<(f32, bool)> {
    if pet.phase != Phase::Alive {
        return None;
    }
    match button {
        0 if pet.info().eats => Some((pet.hunger, pet.hunger < 25.0)),
        0 => None,
        1 => Some((pet.happy, pet.happy < 25.0)),
        // Training's stats show on the Train menu.
        2 => None,
        3 => Some((pet.hygiene, pet.hygiene < 25.0 || pet.poops + pet.messes > 0)),
        _ => Some((pet.health, pet.sick)),
    }
}

pub fn bar_color(v: f32) -> Color {
    if v > 50.0 {
        hex("5fc45a")
    } else if v > 25.0 {
        hex("e8c547")
    } else {
        hex("e0504a")
    }
}

/// Draw the game screen. `coins` is the player's balance.
pub fn draw(v: &View, ui: &Ui, pet: &Pet, scene: scenery::Scene, coins: u32, mouse: (f32, f32)) {
    let t = get_time() as f32;
    let art = &ui.art;
    let lay = ui.lay;
    let ground = lay.ground_y();
    let area = lay.scene_area();
    clear_background(hex("1d1d2b"));

    // ------------------------------------------------------------ header
    // One line: the pet's name, and its energy (the one need without a care
    // button). The other needs show on the buttons that meet them.
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let right = |s: &str, c: Color| text(v, s, VW - 4.0 - art::text_width(s), 3.0, c);
    match pet.phase {
        Phase::Egg => {
            let name = match pet.egg {
                Egg { kind: EggKind::Plain, gilded: false } => "A MYSTERIOUS EGG".to_string(),
                egg => format!("A {}", egg.name().to_uppercase()),
            };
            text(v, &name, 4.0, 3.0, white);
            right(&format!("HATCHING IN {:.0}S", pet.egg_left.max(0.0).ceil()), dim);
        }
        _ => {
            let star = if pet.shiny { "*" } else { "" };
            let title = format!("{} THE {}{}", pet.name, pet.title(), star);
            text(v, &title, 4.0, 3.0, if pet.shiny { hex("f2c94c") } else { white });
            if pet.phase == Phase::Dead {
                right("RIP", dim);
            } else {
                // A bolt and four pips, lit a quarter of the way each.
                let x = VW - 4.0 - ENERGY_W;
                art.draw(v, "bolt", &["common"], x, 2.0, 1.0, DrawOpts::default());
                let lit = (pet.energy / 25.0).ceil() as usize;
                for i in 0..4 {
                    let px = x + 9.0 + i as f32 * 5.0;
                    v.rect(px, 3.0, 4.0, 5.0, hex("0d0d14"));
                    let c = if i < lit { bar_color(pet.energy) } else { hex("33334a") };
                    v.rect(px + 1.0, 4.0, 2.0, 3.0, c);
                }
            }
        }
    }

    // ------------------------------------------------------------ play area
    // The scene's 160 x 100 design sits at the bottom of the play area, and
    // its area reaches up to the top and out to the sides of the window.
    let play = v.sub(0.0, lay.scene_y(), 1.0);
    scenery::draw(&play, area, scene, t);
    weather::draw_back(&play, area, scene, ui.now, t);

    // Poops, lined up from the right.
    for i in 0..pet.poops {
        let x = lay.x1 - 14.0 - i as f32 * 11.0;
        art.draw(v, "poop", &["common"], x, ground - 6.0, 1.0, DrawOpts::default());
        if (t * 3.0 + i as f32).sin() > 0.0 {
            v.rect(x + 2.0 + (t * 4.0 + i as f32).sin().round(), ground - 11.0, 1.0, 2.0, hex("8a7a5a"));
        }
    }

    // Things an imp knocked over, lined up from the left.
    for i in 0..pet.messes {
        art.draw(v, "shards", &["common"], lay.x0 + 6.0 + i as f32 * 12.0, ground - 3.0, 1.0, DrawOpts::default());
    }

    let cx = ui.pet_x.round();
    // Shadow.
    v.rect(cx - 12.0, ground - 1.0, 24.0, 2.0, Color::new(0.0, 0.0, 0.0, 0.2));

    match pet.phase {
        Phase::Egg => {
            let near = pet.egg_left < 8.0;
            let shake = if ui.egg_shake > 0.0 || (near && (t * 2.0).fract() < 0.3) {
                ((t * 40.0).sin() * 1.5).round()
            } else {
                0.0
            };
            let x = cx - 24.0 + shake;
            art.draw(v, "egg", &pet.egg.palettes(), x, ground - 46.0, 3.0, DrawOpts::default());
            if pet.egg != Egg::default() && (t * 1.3).fract() < 0.1 {
                // A bought egg glints.
                let (gx, gy) = (x + 12.0 + ((t * 7.0).sin() * 10.0).round(), ground - 36.0 + ((t * 5.0).cos() * 8.0).round());
                art.draw(v, "sparkle", &["common"], gx, gy, 1.0, DrawOpts::default());
            }
            if near {
                art.draw(v, "crack", &["common"], x, ground - 46.0, 3.0, DrawOpts::default());
            }
        }
        Phase::Dead => {
            art.draw(v, "grave", &["common"], cx - 24.0, ground - 44.0, 3.0, DrawOpts::default());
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
                Some((Reaction::Played | Reaction::Trained, el)) => dy = -((el * PI * 2.0).sin().abs() * 18.0).round(),
                Some((Reaction::Ate, el)) => dy = if (el * 8.0).sin() > 0.0 { -1.0 } else { 0.0 },
                Some((Reaction::Refused, el)) => flip = (el * 7.0) as i32 % 2 == 0,
                Some((Reaction::Cured, el)) | Some((Reaction::Cleaned, el)) => {
                    dy = -((el * PI * 3.0).sin().abs() * 4.0).round()
                }
                _ if !pet.asleep => dy = if (t * 2.5).sin() > 0.0 { -1.0 } else { 0.0 },
                _ => {}
            }
            // Guess: the pet looks this way and that, then picks a side.
            if let Some(g) = ui.game.as_ref().filter(|g| g.kind == Kind::Guess) {
                flip = match (g.step, g.guess) {
                    (Turn::Show(_), Some((_, went_left))) => went_left,
                    (Turn::Play, _) => (t * 3.0) as i32 % 2 == 0,
                    _ => flip,
                };
            }
            let disguise = info.disguise.as_deref().filter(|_| pet.asleep || ui.disguised);
            let hidden = disguise.is_some();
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
                sprite: disguise.unwrap_or(&info.sprite),
                species: &info.sprite,
                look: look_key.as_deref(),
                shiny: pet.shiny,
                cane: stage == Stage::Elder,
            };
            // Kobolds shiver in the snow.
            let shiver = if info.feels_cold
                && pet.weather == Weather::Snow
                && !pet.asleep
                && anim.is_none()
                && (t * 0.5).fract() < 0.4
            {
                ((t * 40.0).sin()).round()
            } else {
                0.0
            };
            let (px, py) = (cx - size / 2.0 + shiver, ground - size + dy);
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
                    art.draw(v, ui.eating, &["common"], fx, ground - 8.0 * s - 2.0, s, DrawOpts::default());
                }
            }

            // Thought bubble showing the most urgent need.
            if ui.anim.is_none() && ui.drill.is_none() && ui.game.is_none() && !hidden {
                let need = need(pet);
                if let Some(icon) = need {
                    if (t * 1.5).fract() < 0.7 {
                        let bx = cx + size / 2.0 - 4.0;
                        let by = ground - size - 10.0;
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

    weather::draw_front(&play, area, scene, ui.now, t);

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
        area.fill(&play, tint);
    }

    // Moon and stars on a night out of doors: the moon in the top right
    // corner, and stars over the top half of the 160 x 100 design and
    // everything above it.
    if outdoors && tod == TimeOfDay::Night {
        let (mx, my) = (area.x1 - 28.0, area.y0 + 8.0);
        play.rect(mx, my, 8.0, 8.0, hex("f2eecf"));
        play.rect(mx + 3.0, my - 1.0, 7.0, 7.0, Color::new(0.07, 0.09, 0.2, 1.0));
        for (dx, dy) in area.tiles(VW, 50.0) {
            for i in 0..14 {
                let x = (i * 53 % 157) as f32 + dx;
                let y = 3.0 + (i * 29 % 50) as f32 + dy;
                if ((t * 0.7 + i as f32 * 1.3 + dx + dy).sin()) > -0.6 {
                    area.clip(&play, x, y, 1.0, 1.0, hex("fff6c0"));
                }
            }
        }
    }
    if ui.flash > 0.0 {
        area.fill(&play, Color::new(1.0, 1.0, 1.0, ui.flash.min(1.0) * 0.8));
    }
    if let Some(d) = &ui.drill {
        draw_drill(v, ui, d);
    }
    if let Some(g) = &ui.game {
        draw_game(v, ui, g, pet);
    }

    // Keyboard cursor on the pet: gold corner brackets.
    if ui.focused(Target::Pet) {
        let r = lay.pet_rect(ui.pet_x);
        let gold = hex("f2c94c");
        for (x, y, sx, sy) in [(r.x, r.y, 1.0, 1.0), (r.right() - 1.0, r.y, -1.0, 1.0), (r.x, r.bottom() - 1.0, 1.0, -1.0), (r.right() - 1.0, r.bottom() - 1.0, -1.0, -1.0)] {
            v.rect(x.min(x + sx * 3.0), y, 4.0, 1.0, gold);
            v.rect(x, y.min(y + sy * 3.0), 1.0, 4.0, gold);
        }
    }

    // Journal shortcuts.
    for (i, (r, icon)) in ICONS.into_iter().enumerate() {
        let glow = match r {
            BOOK_RECT => ui.book_glow > 0.0,
            SCENES_RECT => ui.scene_glow > 0.0,
            TROPHY_RECT => ui.trophy_glow > 0.0,
            _ => false,
        };
        let focused = ui.focused(Target::Icon(i));
        let hover = r.contains(mouse.into()) || focused;
        let pulse = glow && (t * 4.0).sin() > 0.0;
        let bg = if pulse { hex("f2c94c") } else if hover { hex("4a4a66") } else { hex("1d1d2b") };
        v.rect(r.x, r.y, r.w, r.h, if focused { hex("f2c94c") } else { hex("0d0d14") });
        v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, bg);
        art.draw(v, icon, &["common"], r.x + 2.0, r.y + 2.0, 2.0, DrawOpts::default());
    }

    // Speed badge, under the icon row, unless running at Normal speed.
    if pet.speed != Speed::Normal {
        let label = pet.speed.name().to_uppercase();
        let w = art::text_width(&label) + 4.0;
        let col = match pet.speed {
            Speed::Relaxed => hex("5fc45a"),
            Speed::Hardcore => hex("e0504a"),
            _ => hex("f2c94c"),
        };
        let (x, y) = (BOOK_RECT.x, BOOK_RECT.bottom() + 2.0);
        v.rect(x, y, w, 11.0, hex("0d0d14"));
        v.rect(x + 1.0, y + 1.0, w - 2.0, 9.0, hex("1d1d2b"));
        text(v, &label, x + 2.0, y + 3.0, col);
    }

    // Coins, in the top right corner under the icon row. (The header has no
    // room beside a long name.)
    let label = coins.to_string();
    let w = art::text_width(&label) + 11.0;
    let (x, y) = (SETTINGS_RECT.right() - w, SETTINGS_RECT.bottom() + 2.0);
    v.rect(x, y, w, 11.0, hex("0d0d14"));
    v.rect(x + 1.0, y + 1.0, w - 2.0, 9.0, hex("1d1d2b"));
    art.draw(v, "coin", &["common"], x + 2.0, y + 3.0, 1.0, DrawOpts::default());
    text(v, &label, x + 9.0, y + 3.0, hex("f2c94c"));

    // Weight badge, under the coins.
    if pet.phase == Phase::Alive && pet.chubby() {
        let label = "CHUBBY";
        let w = art::text_width(label) + 4.0;
        let (x, y) = (SETTINGS_RECT.right() - w, SETTINGS_RECT.bottom() + 15.0);
        v.rect(x, y, w, 11.0, hex("0d0d14"));
        v.rect(x + 1.0, y + 1.0, w - 2.0, 9.0, hex("1d1d2b"));
        text(v, label, x + 2.0, y + 3.0, hex("ffa0d0"));
    }

    // Frame around the play area.
    v.rect(lay.x0, PLAY_Y - 1.0, v.w(), 1.0, hex("0d0d14"));
    v.rect(lay.x0, PLAY_Y + lay.play_h(), v.w(), 1.0, hex("0d0d14"));

    // ------------------------------------------------------------ message
    let msg = if let Some(d) = &ui.drill {
        d.prompt()
    } else if let Some(g) = &ui.game {
        g.prompt()
    } else if let Some(menu) = ui.menu.filter(|_| ui.msg_t <= 0.0) {
        menu.prompt().to_string()
    } else if pet.phase == Phase::Dead && ui.msg_t <= 0.0 {
        "PRESS ANY BUTTON FOR A NEW EGG".to_string()
    } else if ui.msg_t > 0.0 {
        ui.msg.to_uppercase()
    } else if pet.phase == Phase::Egg {
        ["TAP THE EGG TO WARM IT UP", "WHAT MONSTER WILL IT BE?"][(t / 4.0) as usize % 2].to_string()
    } else if pet.phase == Phase::Alive {
        // Cycle through facts about the pet.
        let info = pet.info();
        let shiny = if pet.shiny { "Shiny " } else { "" };
        let talents: Vec<&str> = info.talents.iter().map(|t| t.name()).collect();
        let facts = [
            info.blurb.to_string(),
            pet.stats.summary(),
            if talents.is_empty() { String::new() } else { format!("Talent: {}", talents.join(", ")) },
            format!("{}, {} old", pet.stage().name(), fmt_age(pet.age)),
            pet.personality.map(|p| p.blurb().to_string()).unwrap_or_default(),
            format!("{}{} {}", shiny, pet.species.rarity(), info.name),
            format!("{} {}", pet.season.name(), TimeOfDay::at(ui.now).name()),
            pet.weather.name().to_string(),
        ];
        facts[(t / 4.0) as usize % facts.len()].to_uppercase()
    } else {
        String::new()
    };
    text_centered(v, &msg, VW / 2.0, lay.msg_y(), white);

    // ------------------------------------------------------------ buttons
    // Each care button has a meter for the need it meets, and a red edge and
    // a blinking "!" when that need wants doing now. A menu shows its choices
    // in place of the care buttons, on its own colours: the foods without
    // meters, and on the Play menu, each drill with a meter for its stat.
    if let Some(d) = &ui.drill {
        drill_buttons(v, ui, d, mouse, t);
        return;
    }
    if let Some(g) = &ui.game {
        game_buttons(v, ui, g, mouse, t);
        return;
    }
    let slots = ui.slots();
    // `i` picks from whichever list is showing: the care buttons or a menu.
    #[allow(clippy::needless_range_loop)]
    for i in 0..slots {
        let (label, icon, meter) = match ui.menu {
            Some(Menu::Food) => {
                let food = pet::Food::ALL[i];
                (food.label(pet.species), food.sprite(pet.species), None)
            }
            Some(Menu::Play) => {
                let (label, icon) = Kind::ALL[i].button();
                (label, icon, None)
            }
            Some(Menu::Train) => {
                let stat = Stat::ALL[i];
                let (label, icon) = stat.drill();
                (label, icon, Some((pet.stats.get(stat), hex(STAT_BLUE), false)))
            }
            None => {
                let (label, icon, _, _) = BUTTONS[i];
                (label, icon, care_need(pet, i).map(|(v, now)| (v, bar_color(v), now)))
            }
        };
        let (face, lit, edge) = match ui.menu {
            Some(Menu::Food) => (hex("4a3a33"), hex("66504a"), hex("3a2a25")),
            Some(Menu::Play) => (hex("2f4a36"), hex("456a4e"), hex("223a28")),
            Some(Menu::Train) => (hex("2f414a"), hex("455d6a"), hex("22313a")),
            None => (hex("33334a"), hex("4a4a66"), hex("25253a")),
        };
        let r = lay.slot_rect(i, slots);
        let focused = ui.focused(Target::Care(i));
        let hover = r.contains(mouse.into()) || focused;
        let urgent = meter.is_some_and(|(_, _, now)| now);
        let border = if focused {
            hex("f2c94c")
        } else if urgent {
            hex("e0504a")
        } else {
            hex("0d0d14")
        };
        v.rect(r.x, r.y, r.w, r.h, border);
        v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, if hover { lit } else { face });
        v.rect(r.x + 1.0, r.y + r.h - 3.0, r.w - 2.0, 2.0, edge);
        let (icon_y, label_y) = if meter.is_some() { (3.0, 20.0) } else { (4.0, 22.0) };
        art.draw(v, icon, &["common"], r.x + (r.w - 16.0) / 2.0, r.y + icon_y, 2.0, DrawOpts::default());
        text_centered(v, label, r.x + r.w / 2.0, r.y + label_y, if hover { white } else { hex("c0c0d0") });
        text(v, &format!("{}", i + 1), r.x + 2.0, r.y + 2.0, hex("6a6a88"));
        if let Some((val, col, _)) = meter {
            let (mx, my, mw) = (r.x + 3.0, r.y + 27.0, r.w - 6.0);
            v.rect(mx, my, mw, 5.0, hex("0d0d14"));
            let w = ((mw - 2.0) * val / 100.0).round();
            if w > 0.0 {
                v.rect(mx + 1.0, my + 1.0, w, 3.0, col);
            }
        }
        if urgent && (t * 3.0).fract() < 0.6 {
            let (bx, by) = (r.right() - 8.0, r.y + 1.0);
            v.rect(bx, by, 7.0, 7.0, hex("e0504a"));
            text(v, "!", bx + 2.0, by + 1.0, white);
        }
    }
}

/// Colour of the stat meters on the Train menu.
const STAT_BLUE: &str = "5b8bd6";

/// The Spell drill's runes: label, sprite and colour.
const RUNE_LOOKS: [(&str, &str, &str); RUNES] = [
    ("FIRE", "rune_fire", "e0504a"),
    ("ICE", "rune_ice", "4fa8ff"),
    ("LEAF", "rune_leaf", "5fc45a"),
    ("STAR", "rune_star", "f2c94c"),
];

/// A drill's display in the play area: a pip for each round, and the Lift
/// meter, the Dash signal and each round's result.
fn draw_drill(v: &View, ui: &Ui, d: &Drill) {
    let ground = ui.lay.ground_y();
    let gold = hex("f2c94c");
    let (green, red) = (hex("5fc45a"), hex("e0504a"));

    let y = BOOK_RECT.bottom() + 4.0;
    let left = VW / 2.0 - (ROUNDS as f32 * 8.0 - 2.0) / 2.0;
    for i in 0..ROUNDS {
        let x = left + i as f32 * 8.0;
        let c = match d.results.get(i) {
            Some(true) => green,
            Some(false) => red,
            None if i == d.round() => gold,
            None => hex("33334a"),
        };
        v.rect(x, y, 6.0, 6.0, hex("0d0d14"));
        v.rect(x + 1.0, y + 1.0, 4.0, 4.0, c);
    }

    // Big words over the pet.
    let big = v.sub(0.0, ground - 70.0, 2.0);
    let say = |word: &str, c: Color| text_centered(&big, word, VW / 4.0, 0.0, c);
    match d.step {
        Step::Result(hit) => say(d.note, if hit { green } else { red }),
        Step::Play if d.stat == Stat::Speed => {
            if d.go() {
                say("GO!", green);
            } else {
                say("READY", gold);
            }
        }
        _ => {}
    }

    // The Lift power meter, beside the pet, with the gold zone at the top.
    if d.stat == Stat::Strength {
        let (h, w) = (40.0, 6.0);
        let x = if ui.pet_x + 40.0 < ui.lay.x1 { ui.pet_x + 30.0 } else { ui.pet_x - 36.0 };
        let top = ground - 4.0 - h;
        let inner = h - 2.0;
        v.rect(x, top, w, h, hex("0d0d14"));
        v.rect(x + 1.0, top + 1.0, w - 2.0, inner, hex("33334a"));
        v.rect(x + 1.0, top + 1.0, w - 2.0, (inner * (1.0 - LIFT_ZONE)).round(), gold);
        if d.step == Step::Play {
            let my = (top + 1.0 + inner * (1.0 - d.power())).round();
            v.rect(x - 2.0, my - 1.0, w + 4.0, 2.0, WHITE);
        }
    }
}

/// The buttons during a drill: one big button for Lift and Dash, or the
/// four runes for Spell.
fn drill_buttons(v: &View, ui: &Ui, d: &Drill, mouse: (f32, f32), t: f32) {
    let art = &ui.art;
    let lay = ui.lay;
    let m: Vec2 = mouse.into();
    let white = hex("f0f0f0");
    if d.stat != Stat::Magic {
        let r = lay.slot_rect(0, 1);
        let ready = d.step == Step::Play && (d.stat == Stat::Strength || d.go());
        let face = if ready && (t * 6.0).fract() < 0.5 { hex("4a4a66") } else { hex("33334a") };
        v.rect(r.x, r.y, r.w, r.h, if ready { hex("f2c94c") } else { hex("0d0d14") });
        v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, if r.contains(m) { hex("4a4a66") } else { face });
        v.rect(r.x + 1.0, r.y + r.h - 3.0, r.w - 2.0, 2.0, hex("25253a"));
        let (label, icon) = d.stat.drill();
        let label = format!("{label}!");
        let w = 16.0 + 4.0 + art::text_width(&label);
        let x = (r.x + (r.w - w) / 2.0).round();
        art.draw(v, icon, &["common"], x, r.y + 9.0, 2.0, DrawOpts::default());
        text(v, &label, x + 20.0, r.y + 15.0, white);
        return;
    }
    let lit = d.lit();
    let waiting = d.step == Step::Play && !d.showing();
    for (i, (label, sprite, col)) in RUNE_LOOKS.iter().enumerate() {
        let r = lay.slot_rect(i, RUNES);
        let c = hex(col);
        let on = lit == Some(i);
        let hover = waiting && (r.contains(m) || ui.focused(Target::Care(i)));
        let face = if on {
            hex("f4f4f4")
        } else if hover {
            Color::new(c.r * 0.55, c.g * 0.55, c.b * 0.55, 1.0)
        } else {
            Color::new(c.r * 0.3, c.g * 0.3, c.b * 0.3, 1.0)
        };
        let border = if ui.focused(Target::Care(i)) { hex("f2c94c") } else if on { c } else { hex("0d0d14") };
        v.rect(r.x, r.y, r.w, r.h, border);
        v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, face);
        art.draw(v, sprite, &["common"], r.x + (r.w - 16.0) / 2.0, r.y + 4.0, 2.0, DrawOpts::default());
        text_centered(v, label, r.x + r.w / 2.0, r.y + 22.0, if on { c } else { white });
        text(v, &format!("{}", i + 1), r.x + 2.0, r.y + 2.0, hex("6a6a88"));
    }
}

/// A game's display in the play area: a pip for each round, or a clock-free
/// tally; the falling food, the holes and rats, or the two hands; and the big
/// word for how it went.
fn draw_game(v: &View, ui: &Ui, g: &Game, pet: &Pet) {
    let art = &ui.art;
    let lay = ui.lay;
    let ground = lay.ground_y();
    let gold = hex("f2c94c");
    let (green, red) = (hex("5fc45a"), hex("e0504a"));
    let none = DrawOpts::default();

    // Pips for the rounds.
    if let Some(n) = g.kind.rounds() {
        let y = BOOK_RECT.bottom() + 4.0;
        let left = VW / 2.0 - (n as f32 * 8.0 - 2.0) / 2.0;
        for i in 0..n {
            let x = left + i as f32 * 8.0;
            let c = match g.results.get(i) {
                Some(true) => green,
                Some(false) => red,
                None if i == g.round() => gold,
                None => hex("33334a"),
            };
            v.rect(x, y, 6.0, 6.0, hex("0d0d14"));
            v.rect(x + 1.0, y + 1.0, 4.0, 4.0, c);
        }
    }

    let cx = ui.pet_x.round();
    match g.kind {
        Kind::Guess => {
            // Arrows either side of the pet; the one it went lights up.
            let went = match g.step {
                Turn::Show(_) => g.guess.map(|(_, left)| left),
                _ => None,
            };
            for left in [true, false] {
                let lit = went == Some(left);
                let c = if lit { gold } else { hex("8a8aa0") };
                let x = if left { cx - 44.0 } else { cx + 34.0 };
                arrow(v, x, ground - 30.0, left, c);
            }
        }
        Kind::Duel => {
            // The player's hand left of the pet, the pet's to its right: a
            // "?" until it shows.
            let y = ground - 34.0;
            let (lx, rx) = (cx - 54.0, cx + 30.0);
            if let Some((mine, theirs)) = g.hands {
                art.draw(v, mine.sprite(), &["common"], lx, y, 3.0, none);
                art.draw(v, theirs.sprite(), &["common"], rx, y, 3.0, DrawOpts { flip: true, ..none });
            } else {
                let bob = if (get_time() * 4.0).sin() > 0.0 { -1.0 } else { 0.0 };
                let big = v.sub(0.0, y + 4.0 + bob, 2.0);
                text_centered(&big, "?", (lx + 12.0) / 2.0, 0.0, hex("c0c0d0"));
                text_centered(&big, "?", (rx + 12.0) / 2.0, 0.0, hex("c0c0d0"));
            }
            text_centered(v, "YOU", lx + 12.0, ground + 2.0, hex("c0c0d0"));
        }
        Kind::Catch => {
            // Food falls from under the icons to the pet's reach.
            let (lo, hi) = lay.roam();
            let (top, bottom) = (BOOK_RECT.bottom() + 4.0, ground - 30.0);
            for d in &g.drops {
                let x = lo + (hi - lo) * d.x - 8.0;
                let y = top + (bottom - top) * d.y;
                let sprite = pet::Food::ALL[d.food].sprite(pet.species);
                art.draw(v, sprite, &["common"], x, y, 2.0, none);
            }
            // How far the pet reaches, on the ground.
            let reach = (hi - lo) * REACH;
            v.rect(cx - reach, ground + 1.0, reach * 2.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.25));
        }
        Kind::Whack => {
            // A hole in the ground over each button, with a rat in it or not.
            for (h, rat) in g.rats.iter().enumerate() {
                let r = lay.slot_rect(h, HOLES);
                let x = (r.x + r.w / 2.0).round();
                let y = ground + 8.0;
                v.rect(x - 9.0, y - 2.0, 18.0, 4.0, hex("1b1410"));
                if *rat > 0.0 {
                    art.draw(v, "rat", &["common"], x - 8.0, y - 15.0, 2.0, none);
                }
                // The near lip of the hole hides the rat's feet.
                v.rect(x - 10.0, y + 1.0, 20.0, 3.0, hex("6b4a2e"));
                v.rect(x - 8.0, y + 1.0, 16.0, 1.0, hex("8a6a44"));
            }
        }
    }

    // Big words over the pet.
    if let Some((word, good)) = g.big() {
        let big = v.sub(0.0, ground - 70.0, 2.0);
        text_centered(&big, word, VW / 4.0, 0.0, if good { green } else { red });
    }
}

/// A 7x7 arrow pointing left or right.
fn arrow(v: &View, x: f32, y: f32, left: bool, c: Color) {
    for i in 0..4 {
        let col = if left { x + i as f32 } else { x + 6.0 - i as f32 };
        v.rect(col, y + 3.0 - i as f32, 1.0, 1.0 + 2.0 * i as f32, c);
    }
    let shaft = if left { x + 4.0 } else { x };
    v.rect(shaft, y + 2.0, 3.0, 3.0, c);
}

/// The buttons during a game: LEFT and RIGHT for Guess and Catch, the three
/// hands for Rock-Paper-Club, and a mallet for each hole in Whack-a-Rat.
fn game_buttons(v: &View, ui: &Ui, g: &Game, mouse: (f32, f32), t: f32) {
    let art = &ui.art;
    let lay = ui.lay;
    let m: Vec2 = mouse.into();
    let white = hex("f0f0f0");
    let n = g.kind.choices();
    let waiting = g.step == Turn::Play;
    for i in 0..n {
        let r = lay.slot_rect(i, n);
        let focused = g.kind != Kind::Catch && ui.focused(Target::Care(i));
        let held = g.kind == Kind::Catch && g.run == if i == 0 { -1.0 } else { 1.0 };
        let hover = waiting && (r.contains(m) || focused || held);
        let pulse = waiting && g.kind != Kind::Catch && (t * 3.0).fract() < 0.5;
        let border = if focused {
            hex("f2c94c")
        } else if g.kind == Kind::Whack && g.rats[i] > 0.0 {
            hex("e0504a")
        } else {
            hex("0d0d14")
        };
        let face = if hover {
            hex("456a4e")
        } else if pulse {
            hex("36533f")
        } else {
            hex("2f4a36")
        };
        v.rect(r.x, r.y, r.w, r.h, border);
        v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, face);
        v.rect(r.x + 1.0, r.y + r.h - 3.0, r.w - 2.0, 2.0, hex("223a28"));
        let label = match g.kind {
            Kind::Guess | Kind::Catch => {
                let left = i == 0;
                arrow(v, r.x + (r.w - 7.0) / 2.0, r.y + 8.0, left, white);
                if left { "LEFT" } else { "RIGHT" }
            }
            Kind::Duel => {
                let hand = Hand::ALL[i];
                art.draw(v, hand.sprite(), &["common"], r.x + (r.w - 16.0) / 2.0, r.y + 4.0, 2.0, DrawOpts::default());
                hand.name()
            }
            Kind::Whack => {
                art.draw(v, "ico_whack", &["common"], r.x + (r.w - 16.0) / 2.0, r.y + 4.0, 2.0, DrawOpts::default());
                "BONK"
            }
        };
        text_centered(v, label, r.x + r.w / 2.0, r.y + 22.0, white);
        if g.kind != Kind::Catch {
            text(v, &format!("{}", i + 1), r.x + 2.0, r.y + 2.0, hex("6a6a88"));
        }
    }
}
