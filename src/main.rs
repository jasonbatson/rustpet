mod art;
mod pet;
mod save;

use art::{hex, text, text_centered, Art, DrawOpts, View, VW};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use pet::{Event, Pet, Phase, Reaction};
use std::f32::consts::PI;

// Layout, in virtual pixels.
const PLAY_Y: f32 = 50.0;
const PLAY_H: f32 = 100.0;
const GROUND_Y: f32 = 134.0;
const MSG_Y: f32 = 153.0;
const BTN_Y: f32 = 162.0;
const BTN_W: f32 = 31.0;
const BTN_H: f32 = 36.0;

const BUTTONS: [(&str, &str, KeyCode, KeyCode); 5] = [
    ("FEED", "ico_feed", KeyCode::Key1, KeyCode::F),
    ("PLAY", "ico_play", KeyCode::Key2, KeyCode::P),
    ("CLEAN", "ico_clean", KeyCode::Key3, KeyCode::C),
    ("LIGHT", "ico_light", KeyCode::Key4, KeyCode::L),
    ("MEDS", "ico_meds", KeyCode::Key5, KeyCode::M),
];

fn button_rect(i: usize) -> Rect {
    Rect::new(1.0 + i as f32 * 32.0, BTN_Y, BTN_W, BTN_H)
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
}

impl Ui {
    fn say(&mut self, msg: impl Into<String>) {
        self.msg = msg.into();
        self.msg_t = 4.0;
    }

    fn spawn(&mut self, sprite: &'static str, x: f32, y: f32, vx: f32, vy: f32, life: f32) {
        self.particles.push(Particle { sprite, x, y, vx, vy, life });
    }

    fn react(&mut self, (msg, r): (String, Reaction)) {
        self.say(msg);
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

    let mut ui = Ui {
        art: Art::load(),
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
    };

    let mut pet = match save::load() {
        Ok((p, away)) => {
            if p.phase == Phase::Dead {
                ui.say("Sadly, your pet passed on...");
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
        let clicked = is_mouse_button_pressed(MouseButton::Left);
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
                pet.save();
            }
        } else if let Some(i) = pressed {
            let result = match i {
                0 => pet.feed(),
                1 => pet.play(),
                2 => pet.clean(),
                3 => pet.toggle_lights(),
                _ => pet.medicine(),
            };
            ui.react(result);
            pet.save();
        } else if clicked && Rect::new(ui.pet_x - 26.0, GROUND_Y - 50.0, 52.0, 52.0).contains(mouse.into()) {
            match pet.phase {
                Phase::Egg => {
                    pet.tap_egg();
                    ui.egg_shake = 0.4;
                }
                Phase::Alive if !pet.asleep && ui.pat_cooldown <= 0.0 => {
                    pet.happy = (pet.happy + 2.0).min(100.0);
                    ui.pat_cooldown = 1.5;
                    ui.spawn("heart", ui.pet_x, GROUND_Y - 44.0, 0.0, -12.0, 1.2);
                }
                _ => {}
            }
        }

        // ------------------------------------------------------------ simulate
        pet.tick(dt, &mut events);
        for e in events.drain(..) {
            match e {
                Event::Hatched => {
                    ui.flash = 1.0;
                    ui.say(format!("It's a {}! Meet {}!", pet.info().name, pet.name));
                }
                Event::GrewUp => ui.say(format!("{} grew up!", pet.name)),
                Event::Pooped => ui.say("Uh oh... a stinky surprise."),
                Event::GotSick => ui.say(format!("{} is sick! Give meds.", pet.name)),
                Event::FellAsleep => ui.say("Zzz..."),
                Event::WokeUp => ui.say(format!("{} woke up!", pet.name)),
                Event::Died => {
                    ui.say(format!("{} has passed on...", pet.name));
                    pet.save();
                }
            }
        }

        ui.save_timer += dt;
        if ui.save_timer > 15.0 {
            ui.save_timer = 0.0;
            pet.save();
        }
        if is_quit_requested() || is_key_pressed(KeyCode::Escape) {
            pet.save();
            break;
        }

        update_ui(&mut ui, &pet, dt);
        draw(&view, &ui, &pet, mouse);
        next_frame().await;
    }
}

fn update_ui(ui: &mut Ui, pet: &Pet, dt: f32) {
    let t = get_time() as f32;
    ui.msg_t -= dt;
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

    // Idle wandering.
    if pet.phase == Phase::Alive && !pet.asleep && ui.anim.is_none() {
        if ui.walk_pause > 0.0 {
            ui.walk_pause -= dt;
        } else if (ui.target_x - ui.pet_x).abs() < 1.0 {
            ui.walk_pause = gen_range(1.0, 4.0);
            ui.target_x = gen_range(36.0, VW - 52.0);
        } else {
            let dir = (ui.target_x - ui.pet_x).signum();
            ui.face_left = dir < 0.0;
            ui.pet_x += dir * 14.0 * dt;
        }
    } else if pet.phase != Phase::Alive {
        ui.pet_x = VW / 2.0;
        ui.target_x = VW / 2.0;
    }

    // Ambient emotes.
    if pet.phase == Phase::Alive && pet.asleep && (t * 1.2).fract() < dt * 1.2 {
        ui.spawn("zz", ui.pet_x + 10.0, GROUND_Y - 36.0, 6.0, -8.0, 2.5);
    }

    for p in ui.particles.iter_mut() {
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.life -= dt;
    }
    ui.particles.retain(|p| p.life > 0.0 && p.y > PLAY_Y);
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

fn draw(v: &View, ui: &Ui, pet: &Pet, mouse: (f32, f32)) {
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
            let info = pet.info();
            text(v, &format!("{} THE {}", pet.name, info.name), 4.0, 3.0, white);
            let age = pet.age as u64;
            let stage = if pet.phase == Phase::Dead {
                "RIP".to_string()
            } else if pet.is_adult() {
                format!("ADULT {}M", age / 60)
            } else {
                format!("BABY {}M", age / 60)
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
                v.rect(30.0, y, 126.0, 5.0, hex("0d0d14"));
                let w = (124.0 * val / 100.0).round();
                if w > 0.0 {
                    v.rect(31.0, y + 1.0, w, 3.0, bar_color(*val));
                }
            }
        }
    }

    // ------------------------------------------------------------ play area
    // Sky, hills, ground.
    v.rect(0.0, PLAY_Y, VW, PLAY_H, hex("8ecbf0"));
    v.rect(0.0, PLAY_Y + 30.0, VW, 20.0, hex("a6d8f4"));
    for (i, cx) in [20.0, 95.0, 150.0].iter().enumerate() {
        let x = (cx + t * (2.0 + i as f32)) % (VW + 40.0) - 20.0;
        let y = PLAY_Y + 8.0 + i as f32 * 9.0;
        v.rect(x, y, 18.0, 4.0, WHITE);
        v.rect(x + 4.0, y - 3.0, 9.0, 3.0, WHITE);
    }
    // Rolling hills, one pixel column at a time.
    for x in 0..VW as i32 {
        let xf = x as f32;
        let h = (12.0 + 5.0 * (xf / 14.0).sin() + 3.0 * (xf / 5.3 + 1.0).sin()).round();
        v.rect(xf, GROUND_Y - h, 1.0, h, hex("6fb85a"));
    }
    v.rect(0.0, GROUND_Y - 2.0, VW, PLAY_Y + PLAY_H - GROUND_Y + 2.0, hex("4e9a3a"));
    for i in 0..20 {
        let x = (i * 37 % 160) as f32;
        let y = GROUND_Y + (i * 13 % 12) as f32;
        v.rect(x, y, 2.0, 1.0, hex("3c7d2c"));
    }

    // Poops, lined up from the right.
    for i in 0..pet.poops {
        let x = VW - 14.0 - i as f32 * 11.0;
        art.draw(v, "poop", "common", x, GROUND_Y - 6.0, 1.0, DrawOpts::default());
        if (t * 3.0 + i as f32).sin() > 0.0 {
            v.rect(x + 2.0 + (t * 4.0 + i as f32).sin().round(), GROUND_Y - 11.0, 1.0, 2.0, hex("8a7a5a"));
        }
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
            art.draw(v, "egg", "common", x, GROUND_Y - 46.0, 3.0, DrawOpts::default());
            if near {
                art.draw(v, "crack", "common", x, GROUND_Y - 46.0, 3.0, DrawOpts::default());
            }
        }
        Phase::Dead => {
            art.draw(v, "grave", "common", cx - 24.0, GROUND_Y - 44.0, 3.0, DrawOpts::default());
        }
        Phase::Alive => {
            let info = pet.info();
            let scale = if pet.is_adult() { 3.0 } else { 2.0 };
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
            let opts = DrawOpts {
                flip,
                eyes_closed: pet.asleep || ui.next_blink < 0.0,
                solid: if ui.flash > 0.5 { Some(WHITE) } else { None },
            };
            art.draw(v, info.sprite, info.sprite, cx - size / 2.0, GROUND_Y - size + dy, scale, opts);

            // Food being eaten next to the pet.
            if let Some((Reaction::Ate, el)) = anim {
                let bites = (el / 0.5) as i32;
                if bites < 4 {
                    let s = if bites < 2 { 2.0 } else { 1.0 };
                    let fx = cx + if ui.face_left { -size / 2.0 - 8.0 * s } else { size / 2.0 };
                    art.draw(v, "meat", "common", fx, GROUND_Y - 8.0 * s - 2.0, s, DrawOpts::default());
                }
            }

            // Thought bubble showing the most urgent need.
            if ui.anim.is_none() && !pet.asleep {
                let need = if pet.sick {
                    Some("skull")
                } else if pet.hunger < 25.0 {
                    Some("meat")
                } else if pet.poops > 0 || pet.hygiene < 25.0 {
                    Some("poop")
                } else if pet.happy < 25.0 || pet.energy < 20.0 {
                    Some("sweat")
                } else {
                    None
                };
                if let Some(icon) = need {
                    if (t * 1.5).fract() < 0.7 {
                        let bx = cx + size / 2.0 - 4.0;
                        let by = GROUND_Y - size - 10.0;
                        v.rect(bx - 1.0, by - 1.0, 12.0, 12.0, hex("1b1b24"));
                        v.rect(bx, by, 10.0, 10.0, WHITE);
                        v.rect(bx - 3.0, by + 10.0, 2.0, 2.0, WHITE);
                        let (w, h) = art.size(icon);
                        art.draw(v, icon, "common", bx + ((10.0 - w) / 2.0).floor(), by + ((10.0 - h) / 2.0).floor(), 1.0, DrawOpts::default());
                    }
                }
            }
        }
    }

    for p in &ui.particles {
        if p.sprite == "crumb" {
            v.rect(p.x, p.y, 1.0, 1.0, hex("a8692e"));
        } else {
            art.draw(v, p.sprite, "common", p.x, p.y, 1.0, DrawOpts::default());
        }
    }

    // Night: darken, then add a moon and stars on top.
    if !pet.lights_on {
        v.rect(0.0, PLAY_Y, VW, PLAY_H, Color::new(0.02, 0.03, 0.12, 0.62));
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

    // Frame around the play area.
    v.rect(0.0, PLAY_Y - 1.0, VW, 1.0, hex("0d0d14"));
    v.rect(0.0, PLAY_Y + PLAY_H, VW, 1.0, hex("0d0d14"));

    // ------------------------------------------------------------ message
    let msg = if pet.phase == Phase::Dead && ui.msg_t <= 0.0 {
        "PRESS ANY BUTTON FOR A NEW EGG".to_string()
    } else if ui.msg_t > 0.0 {
        ui.msg.to_uppercase()
    } else if pet.phase == Phase::Alive {
        let info = pet.info();
        format!("{} - {}", info.blurb, pet.species.rarity()).to_uppercase()
    } else {
        String::new()
    };
    text_centered(v, &msg, VW / 2.0, MSG_Y, white);

    // ------------------------------------------------------------ buttons
    for (i, (label, icon, _, _)) in BUTTONS.iter().enumerate() {
        let r = button_rect(i);
        let hover = r.contains(mouse.into());
        let lit = i == 3 && !pet.lights_on;
        v.rect(r.x, r.y, r.w, r.h, hex("0d0d14"));
        v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, if hover { hex("4a4a66") } else { hex("33334a") });
        v.rect(r.x + 1.0, r.y + r.h - 3.0, r.w - 2.0, 2.0, hex("25253a"));
        art.draw(v, icon, "common", r.x + 7.0, r.y + 4.0, 2.0, DrawOpts::default());
        if lit {
            // Bulb is off: grey it out.
            v.rect(r.x + 7.0, r.y + 4.0, 16.0, 12.0, Color::new(0.1, 0.1, 0.2, 0.6));
        }
        text_centered(v, label, r.x + r.w / 2.0, r.y + 22.0, if hover { white } else { hex("c0c0d0") });
        text(v, &format!("{}", i + 1), r.x + 2.0, r.y + 2.0, hex("6a6a88"));
    }
}
