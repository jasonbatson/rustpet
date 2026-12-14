//! Full-window journal screens: the Bestiary and the Graveyard.

use crate::art::{hex, text, text_width, Art, DrawOpts, PetSprite, View, VW};
use crate::achievements::Achievement;
use crate::journal::Journal;
use crate::pet::{DeathCause, Form, Pet, Phase, Species};
use crate::training::Stat;
use crate::platform;
use crate::scenery;
use macroquad::prelude::*;

/// Graves shown per page, on a screen `h` virtual pixels tall: 8 on the
/// smallest.
pub fn graves_per_page(h: f32) -> usize {
    ((h - 11.0 - 26.0) / 19.0).floor().max(1.0) as usize
}

const SILHOUETTE: &str = "0a0a12";

fn look_key(s: Species, f: Form) -> String {
    format!("{}_{}", s.info().sprite, f.key())
}

/// Hint shown for an undiscovered form.
fn form_hint(f: Form) -> &'static str {
    match f {
        Form::Common => "raise it with care",
        Form::Neglected => "neglect it",
        Form::Playful => "play with it a lot",
        Form::Good => "a mystery for now",
    }
}

fn background(v: &View) {
    clear_background(hex("1d1d2b"));
    v.rect(v.x0, 0.0, v.w(), 15.0, hex("14141f"));
}

/// A stripe the full width of the window, behind a row of a list.
fn stripe(v: &View, y: f32, h: f32, c: Color) {
    v.rect(v.x0, y, v.w(), h, c);
}

/// The footer along the bottom of every journal screen, on a screen `h`
/// virtual pixels tall. The whole footer is a back button.
pub fn footer_rect(h: f32) -> Rect {
    Rect::new(0.0, h - 11.0, VW, 11.0)
}

/// Scroll buttons at the right of the footer, on screens that scroll.
pub fn scroll_up(h: f32) -> Rect {
    Rect::new(VW - 24.0, h - 11.0, 11.0, 11.0)
}

pub fn scroll_down(h: f32) -> Rect {
    Rect::new(VW - 12.0, h - 11.0, 11.0, 11.0)
}

/// Draw the footer: `hint` normally, or "< BACK" when the mouse is over it or
/// the keyboard cursor is on it (`focused`). `arrows` adds scroll buttons.
fn footer(v: &View, hint: &str, mouse: (f32, f32), focused: bool, arrows: bool) {
    let m: Vec2 = mouse.into();
    let (foot, up, down) = (footer_rect(v.h), scroll_up(v.h), scroll_down(v.h));
    let on_arrows = arrows && (up.contains(m) || down.contains(m));
    let lit = focused || (foot.contains(m) && !on_arrows);
    let dim = hex("8a8aa0");
    stripe(v, foot.y, foot.h, hex("14141f"));
    if lit {
        v.rect(foot.x, foot.y, foot.w, foot.h, hex("33334a"));
    }
    let y = foot.y + 3.0;
    if lit {
        let s = "< BACK";
        text(v, s, ((VW - text_width(s)) / 2.0).round(), y, hex("f2c94c"));
    } else {
        text(v, "<", 3.0, y, dim);
        let x = ((VW - text_width(hint)) / 2.0).round();
        text(v, &hint.to_uppercase(), x, y, dim);
    }
    if arrows {
        for (r, up) in [(up, true), (down, false)] {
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
    let (col, row) = ((i % 4) as f32, (i / 4) as f32);
    Rect::new(3.0 + col * 39.0, 18.0 + row * 34.0, 36.0, 22.5)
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
            scenery::draw(&v.sub(r.x, r.y, r.w / scenery::W), scenery::Area::DESIGN, scene, t);
        } else {
            v.rect(r.x, r.y, r.w, r.h, hex(SILHOUETTE));
            text(v, "?", r.x + 17.0, r.y + 9.0, dim);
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

/// Bestiary rows shown per page, on a screen `h` virtual pixels tall: 10 on
/// the smallest, enough for the built-in species.
pub fn bestiary_per_page(h: f32) -> usize {
    ((h - 11.0 - 24.0) / 16.0).floor().max(1.0) as usize
}

/// The bestiary's two tabs, adult forms and mastery forms: clicking either
/// switches to it.
pub fn bestiary_tab_rect(mastery: bool) -> Rect {
    if mastery { Rect::new(26.0, 15.0, 32.0, 9.0) } else { Rect::new(2.0, 15.0, 23.0, 9.0) }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_bestiary(
    v: &View,
    art: &Art,
    j: &Journal,
    scroll: usize,
    mouse: (f32, f32),
    focus: Option<usize>,
    mastery: bool,
) {
    background(v);
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let gold = hex("f2c94c");

    text(v, "BESTIARY", 4.0, 3.0, white);
    let masters = Species::all().filter(|s| s.info().masters.is_some()).count();
    let seen = j.forms_seen();
    let counts = format!(
        "SPECIES {}/{}  FORMS {}/{}",
        j.species.len(),
        Species::count(),
        seen,
        (Species::count() + masters) * Form::ALL.len()
    );
    text(v, &counts, VW - 4.0 - text_width(&counts), 3.0, dim);

    // Tabs: the active one is bright and underlined.
    for (tab, label) in [(false, "FORMS"), (true, "MASTERY")] {
        let r = bestiary_tab_rect(tab);
        let on = tab == mastery;
        let hot = r.contains(mouse.into());
        text(v, label, r.x + 2.0, 17.0, if on || hot { white } else { dim });
        if on {
            v.rect(r.x + 2.0, 23.0, text_width(label), 1.0, gold);
        }
    }
    const FORM_X: [f32; 3] = [96.0, 117.0, 138.0];
    let labels = if mastery { ["STR", "SPD", "MAG"] } else { ["ADULT", "BAD", "PLAY"] };
    for (label, x) in labels.iter().zip(FORM_X) {
        text(v, label, x + 8.0 - (text_width(label) / 2.0).round(), 17.0, dim);
    }

    let mut hover: Option<String> = None;
    let per_page = bestiary_per_page(v.h);
    for (i, s) in Species::all().enumerate().skip(scroll).take(per_page) {
        let info = s.info();
        let y = 24.0 + (i - scroll) as f32 * 16.0;
        let known = j.species.contains(&s);
        if focus == Some(i) {
            stripe(v, y, 16.0, hex("3a3a58"));
        } else if i % 2 == 0 {
            stripe(v, y, 16.0, hex("23233a"));
        }

        let opts = DrawOpts {
            solid: (!known).then(|| hex(SILHOUETTE)),
            ..DrawOpts::default()
        };
        let base = PetSprite { sprite: &info.sprite, species: &info.sprite, look: None, shiny: false, cane: false };
        art.draw_pet(v, &base, 3.0, y, 1.0, opts);
        text(v, if known { &info.name } else { "???" }, 22.0, y + 2.0, if known { white } else { dim });
        text(v, s.rarity(), 22.0, y + 9.0, dim);
        if j.shinies.contains(&s) {
            text(v, "*", 22.0 + text_width(s.rarity()) + 3.0, y + 9.0, gold);
        }
        if focus == Some(i) || Rect::new(0.0, y, 92.0, 16.0).contains(mouse.into()) {
            hover = Some(if known {
                format!("{} - {}", info.name, info.blurb)
            } else {
                format!("??? - {}", j.unlock_hint(s))
            });
        }

        for (k, x) in FORM_X.into_iter().enumerate() {
            // Each column: whether it's been reached, its look, its name and
            // how to reach it.
            let (have, key, name, hint) = if mastery {
                let stat = Stat::ALL[k];
                let Some(names) = &info.masters else {
                    text(v, "-", x + 6.0, y + 5.0, dim);
                    continue;
                };
                let hint = format!("train its {}", stat.key());
                (j.has_mastery(s, stat), format!("{}_{}", info.sprite, stat.key()), &names[k], hint)
            } else {
                let f = Form::ALL[k];
                (j.has_form(s, f), look_key(s, f), &info.forms[f as usize], form_hint(f).to_string())
            };
            let sprite = PetSprite { sprite: &info.sprite, species: &info.sprite, look: Some(&key), shiny: false, cane: false };
            let opts = DrawOpts {
                solid: (!have).then(|| hex(SILHOUETTE)),
                ..DrawOpts::default()
            };
            art.draw_pet(v, &sprite, x, y, 1.0, opts);
            if Rect::new(x - 2.0, y, 20.0, 16.0).contains(mouse.into()) {
                hover = Some(if have { name.to_string() } else { format!("??? - {hint}") });
            }
        }
    }

    let back = focus == Some(Species::count());
    let arrows = Species::count() > per_page;
    footer(v, hover.as_deref().unwrap_or("B: close  G: graves  </>: tab"), mouse, back, arrows);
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

    let per_page = graves_per_page(v.h);
    for (row, g) in j.graves.iter().rev().skip(scroll).take(per_page).enumerate() {
        let y = 26.0 + row as f32 * 19.0;
        if row % 2 == 0 {
            stripe(v, y - 1.0, 19.0, hex("23233a"));
        }
        let info = g.species.info();
        let key = g.look_key();
        let sprite = PetSprite {
            sprite: &info.sprite,
            species: &info.sprite,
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

    let more = j.graves.len() > per_page;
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
    // Two on the smallest screen; more if there is room.
    let recent = 2 + ((v.h - 200.0) / 18.0).floor().max(0.0) as usize;
    for (row, g) in j.graves.iter().rev().take(recent).enumerate() {
        let y = 120.0 + row as f32 * 18.0;
        let info = g.species.info();
        let key = g.look_key();
        let sprite = PetSprite { sprite: &info.sprite, species: &info.sprite, look: key.as_deref(), shiny: g.shiny, cane: false };
        let opts = DrawOpts { grey: 0.6, eyes_closed: true, ..DrawOpts::default() };
        art.draw_pet(v, &sprite, 3.0, y - 4.0, 1.0, opts);
        let line = format!("{} - {} - {}", g.name, fmt_lifetime(g.age), g.cause.map(|c| c.describe()).unwrap_or("?")).to_uppercase();
        text(v, &line, 22.0, y, if g.shiny { gold } else { white });
    }

    footer(v, "H: close   G: graveyard", mouse, focus.is_some(), false);
}

/// The settings rows: sound, game speed, background.
/// Settings rows: sound, speed, background, and notifications where the
/// platform has them.
pub const SETTING_ROWS: usize = if platform::CAN_NOTIFY { 4 } else { 3 };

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

    let notices = if j.notifications_off { "Off" } else { "On" };
    let rows = [
        ("SOUND", j.volume.describe().to_string(), "Sound and music, music off, or all sound off"),
        ("GAME SPEED", j.speed.name().to_string(), "Relaxed 0.5x needs, Hardcore 2x"),
        ("BACKGROUND", scenery::name(j.scene()).to_string(), "Open the background picker"),
        ("NOTIFICATIONS", notices.to_string(), "Alerts while the window is in the background"),
    ];
    let rows = &rows[..SETTING_ROWS];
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

/// Achievements shown per page, on a screen `h` virtual pixels tall: 8 on
/// the smallest.
pub fn achievements_per_page(h: f32) -> usize {
    ((h - 11.0 - 20.0) / 21.0).floor().max(1.0) as usize
}

/// Achievements. Locked ones show only a name; how to earn them stays hidden.
pub fn draw_achievements(v: &View, j: &Journal, scroll: usize, mouse: (f32, f32), focus: Option<usize>) {
    background(v);
    let white = hex("f0f0f0");
    let dim = hex("8a8aa0");
    let gold = hex("f2c94c");
    text(v, "ACHIEVEMENTS", 4.0, 3.0, white);
    let count = format!("{}/{}", j.achievements.len(), Achievement::ALL.len());
    text(v, &count, VW - 4.0 - text_width(&count), 3.0, dim);

    let per_page = achievements_per_page(v.h);
    for (row, a) in Achievement::ALL.iter().skip(scroll).take(per_page).enumerate() {
        let y = 20.0 + row as f32 * 21.0;
        if row % 2 == 0 {
            stripe(v, y - 1.0, 21.0, hex("23233a"));
        }
        let got = j.has_achievement(*a);
        v.rect(4.0, y + 2.0, 12.0, 12.0, hex("0d0d14"));
        v.rect(5.0, y + 3.0, 10.0, 10.0, if got { gold } else { hex("33334a") });
        text(v, if got { "*" } else { "?" }, 8.0, y + 5.0, if got { hex("0d0d14") } else { dim });
        text(v, &a.name().to_uppercase(), 22.0, y + 3.0, if got { gold } else { white });
        let line = if got { a.condition().to_uppercase() } else { "???".to_string() };
        text(v, &line, 22.0, y + 11.0, dim);
    }
    let more = Achievement::ALL.len() > per_page;
    footer(v, "A: close", mouse, focus.is_some(), more);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_fit_above_the_footer() {
        for h in [200.0, 216.0, 374.0, 1000.0] {
            let foot = footer_rect(h).y;
            assert!(26.0 + graves_per_page(h) as f32 * 19.0 - 1.0 <= foot, "graves at {h}");
            assert!(20.0 + achievements_per_page(h) as f32 * 21.0 - 1.0 <= foot, "achievements at {h}");
            assert!(24.0 + bestiary_per_page(h) as f32 * 16.0 <= foot, "bestiary at {h}");
        }
        assert_eq!((graves_per_page(200.0), achievements_per_page(200.0)), (8, 8));
        let open = Species::all().filter(|s| !s.info().secret).count();
        assert!(bestiary_per_page(200.0) >= open, "the species that aren't secret fit without scrolling");
    }

    #[test]
    fn every_background_fits_in_the_picker() {
        let n = crate::scenery::all().count();
        let last = scene_rect(n - 1);
        // Each thumbnail has its label 3 pixels below it, 5 tall.
        assert!(last.y + last.h + 3.0 + 5.0 <= footer_rect(200.0).y, "{n} scenes run into the footer");
        assert!((0..n).all(|i| scene_rect(i).x >= 1.0 && scene_rect(i).x + scene_rect(i).w <= VW - 1.0));
    }
}
