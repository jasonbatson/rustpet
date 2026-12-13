//! Full-window journal screens: the Bestiary and the Graveyard.

use crate::art::{hex, text, text_width, Art, DrawOpts, PetSprite, View, VH, VW};
use crate::achievements::Achievement;
use crate::journal::Journal;
use crate::pet::{DeathCause, Form, Pet, Phase, Species};
use crate::scenery;
use macroquad::prelude::*;

/// Graves shown per page.
pub const GRAVES_PER_PAGE: usize = 8;

const SILHOUETTE: &str = "0a0a12";

fn look_key(s: Species, f: Form) -> String {
    format!("{}_{}", s.info().sprite, f.key())
}

/// Hint shown for an undiscovered form.
fn form_hint(f: Form) -> &'static str {
    match f {
        Form::Good => "raise it with care",
        Form::Neglected => "neglect it",
        Form::Playful => "play with it a lot",
    }
}

fn background(v: &View) {
    v.rect(0.0, 0.0, VW, VH, hex("1d1d2b"));
    v.rect(0.0, 0.0, VW, 15.0, hex("14141f"));
}

/// The footer along the bottom of every journal screen. The whole footer is
/// a back button.
pub const FOOTER: Rect = Rect { x: 0.0, y: VH - 11.0, w: VW, h: 11.0 };
/// Scroll buttons at the right of the footer, on screens that scroll.
pub const SCROLL_UP: Rect = Rect { x: VW - 24.0, y: VH - 11.0, w: 11.0, h: 11.0 };
pub const SCROLL_DOWN: Rect = Rect { x: VW - 12.0, y: VH - 11.0, w: 11.0, h: 11.0 };

/// Draw the footer: `hint` normally, or "< BACK" when the mouse is over it or
/// the keyboard cursor is on it (`focused`). `arrows` adds scroll buttons.
fn footer(v: &View, hint: &str, mouse: (f32, f32), focused: bool, arrows: bool) {
    let m: Vec2 = mouse.into();
    let on_arrows = arrows && (SCROLL_UP.contains(m) || SCROLL_DOWN.contains(m));
    let lit = focused || (FOOTER.contains(m) && !on_arrows);
    let dim = hex("8a8aa0");
    v.rect(FOOTER.x, FOOTER.y, FOOTER.w, FOOTER.h, if lit { hex("33334a") } else { hex("14141f") });
    if lit {
        let s = "< BACK";
        text(v, s, ((VW - text_width(s)) / 2.0).round(), VH - 8.0, hex("f2c94c"));
    } else {
        text(v, "<", 3.0, VH - 8.0, dim);
        let x = ((VW - text_width(hint)) / 2.0).round();
        text(v, &hint.to_uppercase(), x, VH - 8.0, dim);
    }
    if arrows {
        for (r, up) in [(SCROLL_UP, true), (SCROLL_DOWN, false)] {
            let bg = if r.contains(m) { hex("4a4a66") } else { hex("23233a") };
            v.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, bg);
            for k in 0..3 {
                let row = if up { k } else { 2 - k };
                let w = 1.0 + 2.0 * row as f32;
                v.rect(r.x + 5.0 - row as f32, r.y + 4.0 + k as f32, w, 1.0, hex("f0f0f0"));
            }
        }
    }
}

/// Where the `i`th scene thumbnail sits on the picker screen.
pub fn scene_rect(i: usize) -> Rect {
    let (col, row) = ((i % 3) as f32, (i / 3) as f32);
    Rect::new(5.0 + col * 52.0, 20.0 + row * 41.0, 48.0, 30.0)
}

/// The background picker. Returns nothing; clicks are handled by the caller
/// using `scene_rect`.
pub fn draw_scenes(v: &View, j: &Journal, mouse: (f32, f32), t: f32, focus: Option<usize>) {
    background(v);
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let gold = hex("f2c94c");

    text(v, "BACKGROUNDS", 4.0, 3.0, white);
    let unlocked = scenery::all().filter(|s| j.has_scene(*s)).count();
    let count = format!("UNLOCKED {}/{}", unlocked, scenery::all().count());
    text(v, &count, VW - 4.0 - text_width(&count), 3.0, dim);

    let mut hover: Option<String> = None;
    for (i, scene) in scenery::all().enumerate() {
        let r = scene_rect(i);
        let open = j.has_scene(scene);
        let chosen = j.scene() == scene;
        let focused = focus == Some(i);
        let over = r.contains(mouse.into()) || focused;
        let frame = if focused { white } else if chosen { gold } else if over { hex("8a8aa0") } else { hex("0d0d14") };
        v.rect(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, frame);
        if open {
            scenery::draw(&v.sub(r.x, r.y, r.w / scenery::W), scene, t);
        } else {
            v.rect(r.x, r.y, r.w, r.h, hex(SILHOUETTE));
            text(v, "?", r.x + 23.0, r.y + 12.0, dim);
        }
        let label = if open { scenery::short_name(scene) } else { "???" };
        let label = label.to_uppercase();
        let lx = (r.x + (r.w - text_width(&label)) / 2.0).round();
        text(v, &label, lx, r.y + r.h + 3.0, if chosen { gold } else if open { white } else { dim });
        if over {
            hover = Some(match scene {
                _ if chosen => format!("{} (in use)", scenery::name(scene)),
                _ if open => format!("Use the {}", scenery::name(scene)),
                Some(s) => format!("??? - hatch a {} monster", s.rarity().to_lowercase()),
                None => unreachable!("the Meadow is always unlocked"),
            });
        }
    }
    let back = focus == Some(scenery::all().count());
    footer(v, hover.as_deref().unwrap_or("S: close   pick a scene"), mouse, back, false);
}

/// Long-form age: "3d 4h", "5h 12m" or "12m".
pub fn fmt_lifetime(secs: f64) -> String {
    let m = (secs / 60.0) as u64;
    let (d, h, m) = (m / 1440, m / 60 % 24, m % 60);
    if d > 0 {
        format!("{d}d {h}h")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else {
        format!("{m}m")
    }
}

pub fn draw_bestiary(v: &View, art: &Art, j: &Journal, mouse: (f32, f32), focus: Option<usize>) {
    background(v);
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let gold = hex("f2c94c");

    text(v, "BESTIARY", 4.0, 3.0, white);
    let counts = format!(
        "SPECIES {}/{}  FORMS {}/{}",
        j.species.len(),
        Species::ALL.len(),
        j.forms.len(),
        Species::ALL.len() * 3
    );
    text(v, &counts, VW - 4.0 - text_width(&counts), 3.0, dim);

    const FORM_X: [f32; 3] = [96.0, 117.0, 138.0];
    for (label, x) in ["GOOD", "BAD", "PLAY"].iter().zip(FORM_X) {
        text(v, label, x + 8.0 - (text_width(label) / 2.0).round(), 17.0, dim);
    }

    let mut hover: Option<String> = None;
    for (i, &s) in Species::ALL.iter().enumerate() {
        let info = s.info();
        let y = 24.0 + i as f32 * 16.0;
        let known = j.species.contains(&s);
        if focus == Some(i) {
            v.rect(0.0, y, VW, 16.0, hex("3a3a58"));
        } else if i % 2 == 0 {
            v.rect(0.0, y, VW, 16.0, hex("23233a"));
        }

        let opts = DrawOpts {
            solid: (!known).then(|| hex(SILHOUETTE)),
            ..DrawOpts::default()
        };
        let base = PetSprite { sprite: info.sprite, species: info.sprite, look: None, shiny: false, cane: false };
        art.draw_pet(v, &base, 3.0, y, 1.0, opts);
        text(v, if known { info.name } else { "???" }, 22.0, y + 2.0, if known { white } else { dim });
        text(v, s.rarity(), 22.0, y + 9.0, dim);
        if j.shinies.contains(&s) {
            text(v, "*", 22.0 + text_width(s.rarity()) + 3.0, y + 9.0, gold);
        }
        if focus == Some(i) || Rect::new(0.0, y, 92.0, 16.0).contains(mouse.into()) {
            hover = Some(if known {
                format!("{} - {}", info.name, info.blurb)
            } else {
                "??? - Not hatched yet".to_string()
            });
        }

        for (f, x) in Form::ALL.iter().zip(FORM_X) {
            let have = j.has_form(s, *f);
            let key = look_key(s, *f);
            let sprite = PetSprite { sprite: info.sprite, species: info.sprite, look: Some(&key), shiny: false, cane: false };
            let opts = DrawOpts {
                solid: (!have).then(|| hex(SILHOUETTE)),
                ..DrawOpts::default()
            };
            art.draw_pet(v, &sprite, x, y, 1.0, opts);
            if Rect::new(x - 2.0, y, 20.0, 16.0).contains(mouse.into()) {
                hover = Some(if have {
                    info.forms[*f as usize].to_string()
                } else {
                    format!("??? - {}", form_hint(*f))
                });
            }
        }
    }

    let back = focus == Some(Species::ALL.len());
    footer(v, hover.as_deref().unwrap_or("B: close   G: graveyard"), mouse, back, false);
}

pub fn draw_graveyard(v: &View, art: &Art, j: &Journal, scroll: usize, mouse: (f32, f32), focus: Option<usize>) {
    background(v);
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let gold = hex("f2c94c");

    text(v, "GRAVEYARD", 4.0, 3.0, white);
    let raised = format!("PETS RAISED: {}", j.graves.len());
    text(v, &raised, VW - 4.0 - text_width(&raised), 3.0, dim);

    if j.graves.is_empty() {
        art.draw(v, "grave", &["common"], VW / 2.0 - 16.0, 60.0, 2.0, DrawOpts::default());
        let msg = "NO GRAVES YET.";
        text(v, msg, ((VW - text_width(msg)) / 2.0).round(), 100.0, white);
        let msg = "LONG MAY THEY LIVE!";
        text(v, msg, ((VW - text_width(msg)) / 2.0).round(), 108.0, dim);
        footer(v, "G: close   B: bestiary", mouse, focus.is_some(), false);
        return;
    }

    if let Some(best) = j.oldest() {
        let s = format!("OLDEST: {} ({})", best.name, fmt_lifetime(best.age)).to_uppercase();
        text(v, &s, 4.0, 18.0, gold);
    }

    for (row, g) in j.graves.iter().rev().skip(scroll).take(GRAVES_PER_PAGE).enumerate() {
        let y = 26.0 + row as f32 * 19.0;
        if row % 2 == 0 {
            v.rect(0.0, y - 1.0, VW, 19.0, hex("23233a"));
        }
        let info = g.species.info();
        let key = g.form.map(|f| look_key(g.species, f));
        let sprite = PetSprite {
            sprite: info.sprite,
            species: info.sprite,
            look: key.as_deref(),
            shiny: g.shiny,
            cane: false,
        };
        let opts = DrawOpts { grey: 0.6, eyes_closed: true, ..DrawOpts::default() };
        art.draw_pet(v, &sprite, 3.0, y + 1.0, 1.0, opts);

        let star = if g.shiny { "*" } else { "" };
        let name = format!("{} THE {}{}", g.name, g.title(), star).to_uppercase();
        text(v, &name, 22.0, y + 2.0, if g.shiny { gold } else { white });
        let cause = g.cause.map(|c| c.describe()).unwrap_or("Unknown");
        let line = format!("Lived {} - {}", fmt_lifetime(g.age), cause).to_uppercase();
        text(v, &line, 22.0, y + 10.0, dim);
    }

    let more = j.graves.len() > GRAVES_PER_PAGE;
    footer(v, if more { "G: close" } else { "G: close   B: bestiary" }, mouse, focus.is_some(), more);
}

/// Lifetime statistics and the most recent pets.
pub fn draw_stats(v: &View, art: &Art, j: &Journal, pet: &Pet, mouse: (f32, f32), focus: Option<usize>) {
    background(v);
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let gold = hex("f2c94c");
    let st = j.stats();

    text(v, "STATS", 4.0, 3.0, white);
    let raised = format!("PETS RAISED: {}", st.raised);
    text(v, &raised, VW - 4.0 - text_width(&raised), 3.0, dim);

    // Totals.
    let oldest = j.oldest().map(|g| fmt_lifetime(g.age)).unwrap_or_else(|| "-".into());
    let rows = [
        ("TOTAL TIME", fmt_lifetime(st.total_age)),
        ("AVERAGE LIFE", fmt_lifetime(st.average_age())),
        ("LONGEST LIFE", oldest),
        ("SHINIES", format!("{} PETS / {} SPECIES", st.shiny, j.shinies.len())),
    ];
    for (i, (k, val)) in rows.iter().enumerate() {
        let y = 18.0 + i as f32 * 8.0;
        text(v, k, 4.0, y, dim);
        text(v, &val.to_uppercase(), 70.0, y, if i == 2 { gold } else { white });
    }

    // Deaths by cause, as bars.
    text(v, "CAUSES OF DEATH", 4.0, 54.0, white);
    let most = st.causes.iter().copied().max().unwrap_or(0).max(1);
    for (i, c) in DeathCause::ALL.iter().enumerate() {
        let y = 63.0 + i as f32 * 8.0;
        let n = st.causes[*c as usize];
        text(v, &c.describe().to_uppercase(), 4.0, y, dim);
        let w = (n as f32 / most as f32 * 60.0).round();
        if n > 0 {
            v.rect(60.0, y, w.max(1.0), 6.0, hex("5b8bd6"));
            text(v, &n.to_string(), 64.0 + w, y, white);
        } else {
            text(v, "0", 60.0, y, dim);
        }
    }

    // Recent history, newest first.
    text(v, "RECENT", 4.0, 108.0, white);
    if j.graves.is_empty() {
        let line = if pet.phase == Phase::Dead { "NONE YET" } else { "NO PET HAS DIED YET" };
        text(v, line, 4.0, 118.0, dim);
    }
    for (row, g) in j.graves.iter().rev().take(2).enumerate() {
        let y = 120.0 + row as f32 * 18.0;
        let info = g.species.info();
        let key = g.form.map(|f| look_key(g.species, f));
        let sprite = PetSprite { sprite: info.sprite, species: info.sprite, look: key.as_deref(), shiny: g.shiny, cane: false };
        let opts = DrawOpts { grey: 0.6, eyes_closed: true, ..DrawOpts::default() };
        art.draw_pet(v, &sprite, 3.0, y - 4.0, 1.0, opts);
        let line = format!("{} - {} - {}", g.name, fmt_lifetime(g.age), g.cause.map(|c| c.describe()).unwrap_or("?")).to_uppercase();
        text(v, &line, 22.0, y, if g.shiny { gold } else { white });
    }

    footer(v, "H: close   G: graveyard", mouse, focus.is_some(), false);
}

/// The settings rows: sound, game speed, background.
pub const SETTING_ROWS: usize = 3;

/// Where the `i`th settings row sits.
pub fn setting_rect(i: usize) -> Rect {
    Rect::new(6.0, 22.0 + i as f32 * 26.0, VW - 12.0, 22.0)
}

pub fn draw_settings(v: &View, j: &Journal, mouse: (f32, f32), focus: Option<usize>) {
    background(v);
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let gold = hex("f2c94c");
    text(v, "SETTINGS", 4.0, 3.0, white);

    let rows = [
        ("SOUND", j.volume.describe().to_string(), "Sound and music, music off, or all sound off"),
        ("GAME SPEED", j.speed.name().to_string(), "Relaxed 0.5x needs, Hardcore 2x"),
        ("BACKGROUND", scenery::name(j.scene()).to_string(), "Open the background picker"),
    ];
    let mut hover = None;
    for (i, (label, value, hint)) in rows.iter().enumerate() {
        let r = setting_rect(i);
        let over = r.contains(mouse.into());
        let selected = focus == Some(i);
        let frame = if selected { gold } else if over { dim } else { hex("0d0d14") };
        v.rect(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, frame);
        v.rect(r.x, r.y, r.w, r.h, if over { hex("33334a") } else { hex("23233a") });
        text(v, label, r.x + 4.0, r.y + 4.0, dim);
        text(v, &value.to_uppercase(), r.x + 4.0, r.y + 12.0, if selected { gold } else { white });
        if over || selected {
            hover = Some(*hint);
        }
    }
    footer(v, hover.unwrap_or("O: close   pick to change"), mouse, focus == Some(SETTING_ROWS), false);
}

/// Achievements shown per page.
pub const ACHIEVEMENTS_PER_PAGE: usize = 8;

/// Achievements. Locked ones show only a name; how to earn them stays hidden.
pub fn draw_achievements(v: &View, j: &Journal, scroll: usize, mouse: (f32, f32), focus: Option<usize>) {
    background(v);
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let gold = hex("f2c94c");
    text(v, "ACHIEVEMENTS", 4.0, 3.0, white);
    let count = format!("{}/{}", j.achievements.len(), Achievement::ALL.len());
    text(v, &count, VW - 4.0 - text_width(&count), 3.0, dim);

    for (row, a) in Achievement::ALL.iter().skip(scroll).take(ACHIEVEMENTS_PER_PAGE).enumerate() {
        let y = 20.0 + row as f32 * 21.0;
        if row % 2 == 0 {
            v.rect(0.0, y - 1.0, VW, 21.0, hex("23233a"));
        }
        let got = j.has_achievement(*a);
        v.rect(4.0, y + 2.0, 12.0, 12.0, hex("0d0d14"));
        v.rect(5.0, y + 3.0, 10.0, 10.0, if got { gold } else { hex("33334a") });
        text(v, if got { "*" } else { "?" }, 8.0, y + 5.0, if got { hex("0d0d14") } else { dim });
        text(v, &a.name().to_uppercase(), 22.0, y + 3.0, if got { gold } else { white });
        let line = if got { a.condition().to_uppercase() } else { "???".to_string() };
        text(v, &line, 22.0, y + 11.0, dim);
    }
    let more = Achievement::ALL.len() > ACHIEVEMENTS_PER_PAGE;
    footer(v, "A: close", mouse, focus.is_some(), more);
}
