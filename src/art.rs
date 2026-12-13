//! Pixel-art sprites (parsed from `assets/sprites.txt`), a tiny 3x5 pixel font,
//! and a `View` that maps the low-res virtual screen onto the real window.

use macroquad::prelude::*;
use std::collections::HashMap;

/// Virtual (pixel-art) resolution. Everything is drawn in these units.
pub const VW: f32 = 160.0;
pub const VH: f32 = 200.0;

/// Maps virtual pixels to window pixels using the largest integer scale at
/// which the 160x200 layout fits.
///
/// The window usually has room to spare in one direction, so the virtual
/// screen is bigger than 160x200: the layout's 160-pixel column sits in the
/// middle, and full-width things (backgrounds, the play area) stretch from
/// `x0` to `x1`. The virtual screen runs from y = 0 down to `h`.
pub struct View {
    pub s: f32,
    pub ox: f32,
    pub oy: f32,
    /// Left and right edges of the window, in this view's coordinates.
    pub x0: f32,
    pub x1: f32,
    /// Bottom edge of the window, in this view's coordinates.
    pub h: f32,
}

impl View {
    pub fn fit() -> View {
        View::fit_to(screen_width(), screen_height())
    }

    fn fit_to(sw: f32, sh: f32) -> View {
        let s = (sw / VW).min(sh / VH).floor().max(1.0);
        let w = (sw / s).floor().max(VW);
        let h = (sh / s).floor().max(VH);
        let margin = ((w - VW) / 2.0).floor();
        View {
            s,
            ox: ((sw - w * s) / 2.0).floor() + margin * s,
            oy: ((sh - h * s) / 2.0).floor(),
            x0: -margin,
            x1: w - margin,
            h,
        }
    }

    /// Width of the window, in virtual pixels.
    pub fn w(&self) -> f32 {
        self.x1 - self.x0
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        draw_rectangle(
            self.ox + x.round() * self.s,
            self.oy + y.round() * self.s,
            w * self.s,
            h * self.s,
            c,
        );
    }

    /// A view drawing at virtual (x, y) of this one, `scale` times the size.
    /// Used to draw scenes into the play area and into thumbnails.
    pub fn sub(&self, x: f32, y: f32, scale: f32) -> View {
        View {
            s: self.s * scale,
            ox: self.ox + x * self.s,
            oy: self.oy + y * self.s,
            x0: (self.x0 - x) / scale,
            x1: (self.x1 - x) / scale,
            h: (self.h - y) / scale,
        }
    }

    /// Window coordinates -> virtual coordinates.
    pub fn to_virtual(&self, (mx, my): (f32, f32)) -> (f32, f32) {
        ((mx - self.ox) / self.s, (my - self.oy) / self.s)
    }
}

pub fn hex(h: &str) -> Color {
    let v = u32::from_str_radix(h, 16).unwrap_or(0xff00ff);
    Color::from_rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

pub struct Sprite {
    pub w: usize,
    pub h: usize,
    px: Vec<u8>,
}

#[derive(Default, Clone, Copy)]
pub struct DrawOpts {
    pub flip: bool,
    /// Draw eyes closed.
    pub eyes_closed: bool,
    /// Replace every pixel with this colour (used for the hatch flash).
    pub solid: Option<Color>,
    /// Fade colours toward grey, 0.0 (none) to 1.0 (fully grey). Used for elders.
    pub grey: f32,
}

/// Where an accessory attaches: a named anchor on the species, the pixel of the
/// accessory that goes there, and whether it is drawn behind the body.
struct Accessory {
    slot: String,
    ax: i32,
    ay: i32,
    behind: bool,
}

/// How an evolved form looks: an extra palette, accessories, effects, and
/// optionally a body sprite of its own in place of the species sprite.
#[derive(Default)]
pub struct Look {
    pub pal: Option<String>,
    pub body: Option<String>,
    pub accs: Vec<String>,
    pub flies: bool,
    pub spores: bool,
}

/// Everything needed to draw a pet.
pub struct PetSprite<'a> {
    /// Sprite to draw (usually the species, sometimes a variant like "mimic_closed").
    pub sprite: &'a str,
    /// Species name: base palette and accessory anchors.
    pub species: &'a str,
    /// Look key for an evolved form, e.g. "goblin_good".
    pub look: Option<&'a str>,
    pub shiny: bool,
    /// Draw an elder's walking cane.
    pub cane: bool,
}

const BUILTIN_SPRITES: &str = include_str!("../assets/sprites.txt");

pub struct Art {
    sprites: HashMap<String, Sprite>,
    pals: HashMap<String, HashMap<u8, Color>>,
    anchors: HashMap<String, HashMap<String, (i32, i32)>>,
    accs: HashMap<String, Accessory>,
    looks: HashMap<String, Look>,
}

impl Art {
    /// The built-in sprite sheet only.
    pub fn builtin() -> Art {
        Art::parse(BUILTIN_SPRITES)
    }

    /// The built-in sprite sheet followed by `mods/sprites.txt` in the data
    /// folder, if there is one, so a mod can add sprites or replace them. A
    /// mod file that doesn't parse is ignored, with a message.
    pub fn load() -> Art {
        let path = crate::platform::data_dir().join("mods/sprites.txt");
        let Ok(extra) = std::fs::read_to_string(&path) else {
            return Art::builtin();
        };
        let src = format!("{BUILTIN_SPRITES}\n{extra}");
        std::panic::catch_unwind(|| Art::parse(&src)).unwrap_or_else(|_| {
            eprintln!("rustpet: {} is damaged; ignored", path.display());
            Art::builtin()
        })
    }

    pub fn has_sprite(&self, name: &str) -> bool {
        self.sprites.contains_key(name)
    }

    fn parse(src: &str) -> Art {
        let mut sprites = HashMap::new();
        let mut pals = HashMap::new();
        let mut anchors = HashMap::new();
        let mut accs = HashMap::new();
        let mut looks = HashMap::new();
        let mut cur: Option<(String, Vec<String>)> = None;

        let mut flush = |cur: &mut Option<(String, Vec<String>)>| {
            if let Some((name, rows)) = cur.take() {
                let w = rows[0].len();
                assert!(rows.iter().all(|r| r.len() == w), "ragged sprite {name}");
                let px = rows.iter().flat_map(|r| r.bytes()).collect();
                sprites.insert(name, Sprite { w, h: rows.len(), px });
            }
        };
        let num = |s: &str| s.parse::<i32>().expect("bad number in sprites.txt");

        for line in src.lines() {
            let line = line.trim_end();
            let toks: Vec<&str> = line.split_whitespace().collect();
            if line.starts_with('#') {
                continue;
            } else if line.starts_with("!pal ") {
                let map = toks[2..]
                    .chunks(2)
                    .map(|p| (p[0].as_bytes()[0], hex(p[1])))
                    .collect();
                pals.insert(toks[1].to_string(), map);
            } else if line.starts_with("!anchor ") {
                let map = toks[2..]
                    .chunks(3)
                    .map(|p| (p[0].to_string(), (num(p[1]), num(p[2]))))
                    .collect();
                anchors.insert(toks[1].to_string(), map);
            } else if line.starts_with("!acc ") {
                accs.insert(
                    toks[1].to_string(),
                    Accessory {
                        slot: toks[2].to_string(),
                        ax: num(toks[3]),
                        ay: num(toks[4]),
                        behind: toks.get(5) == Some(&"behind"),
                    },
                );
            } else if line.starts_with("!look ") {
                let mut look = Look::default();
                let mut i = 2;
                while i < toks.len() {
                    match toks[i] {
                        "pal" => {
                            look.pal = Some(toks[i + 1].to_string());
                            i += 1;
                        }
                        "body" => {
                            look.body = Some(toks[i + 1].to_string());
                            i += 1;
                        }
                        "acc" => {
                            look.accs = toks[i + 1].split(',').map(str::to_string).collect();
                            i += 1;
                        }
                        "flies" => look.flies = true,
                        "spores" => look.spores = true,
                        other => panic!("unknown look option {other}"),
                    }
                    i += 1;
                }
                looks.insert(toks[1].to_string(), look);
            } else if let Some(name) = line.strip_prefix('@') {
                flush(&mut cur);
                cur = Some((name.trim().to_string(), Vec::new()));
            } else if line.is_empty() {
                flush(&mut cur);
            } else if let Some((_, rows)) = cur.as_mut() {
                rows.push(line.to_string());
            }
        }
        flush(&mut cur);
        Art { sprites, pals, anchors, accs, looks }
    }

    pub fn size(&self, name: &str) -> (f32, f32) {
        let s = &self.sprites[name];
        (s.w as f32, s.h as f32)
    }

    pub fn look(&self, key: &str) -> Option<&Look> {
        self.looks.get(key)
    }

    /// Colour of palette character `c`, trying each palette in `chain` and then
    /// "common".
    fn color(&self, chain: &[&str], c: u8) -> Color {
        chain
            .iter()
            .chain(std::iter::once(&"common"))
            .find_map(|p| self.pals.get(*p).and_then(|p| p.get(&c)))
            .copied()
            .unwrap_or(MAGENTA)
    }

    /// Sprite `name` as RGBA bytes, row by row, each sprite pixel blown up to
    /// `scale` x `scale` and transparent where the sprite is. Used for the
    /// window icon.
    pub fn rgba(&self, name: &str, chain: &[&str], scale: usize) -> Vec<u8> {
        let spr = &self.sprites[name];
        let w = spr.w * scale;
        let mut out = vec![0; w * spr.h * scale * 4];
        for (i, px) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i % w / scale, i / w / scale);
            let ch = spr.px[y * spr.w + x];
            if ch != b'.' {
                *px = self.color(chain, ch).into();
            }
        }
        out
    }

    /// Draw sprite `name` with its top-left at virtual (x, y), each sprite pixel
    /// being `scale` virtual pixels. Colours come from the palettes in `chain`
    /// (first match wins), falling back to "common".
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, v: &View, name: &str, chain: &[&str], x: f32, y: f32, scale: f32, o: DrawOpts) {
        let spr = &self.sprites[name];
        let (x, y) = (x.round(), y.round());
        let pixel = |row: usize, col: usize| {
            let col = if o.flip { spr.w - 1 - col } else { col };
            let ch = spr.px[row * spr.w + col];
            match ch {
                b'w' if o.eyes_closed => b's',
                b'e' if o.eyes_closed => b'o',
                c => c,
            }
        };
        for row in 0..spr.h {
            // Merge horizontal runs of the same colour into one rectangle.
            let mut col = 0;
            while col < spr.w {
                let ch = pixel(row, col);
                let start = col;
                col += 1;
                while col < spr.w && pixel(row, col) == ch {
                    col += 1;
                }
                if ch == b'.' {
                    continue;
                }
                let mut c = o.solid.unwrap_or_else(|| self.color(chain, ch));
                if o.grey > 0.0 {
                    let l = 0.3 * c.r + 0.59 * c.g + 0.11 * c.b;
                    c.r += (l - c.r) * o.grey;
                    c.g += (l - c.g) * o.grey;
                    c.b += (l - c.b) * o.grey;
                }
                v.rect(
                    x + start as f32 * scale,
                    y + row as f32 * scale,
                    (col - start) as f32 * scale,
                    scale,
                    c,
                );
            }
        }
    }

    /// Draw a pet with its form's palette and accessories, top-left at (x, y).
    pub fn draw_pet(&self, v: &View, p: &PetSprite, x: f32, y: f32, scale: f32, o: DrawOpts) {
        let look = p.look.and_then(|k| self.looks.get(k));
        let shiny_pal = format!("{}_shiny", p.species);
        let mut chain: Vec<&str> = Vec::new();
        if p.shiny {
            chain.push(&shiny_pal);
        }
        if let Some(pal) = look.and_then(|l| l.pal.as_deref()) {
            chain.push(pal);
        }
        chain.push(p.species);

        // A look with its own body replaces the species sprite, but not a
        // variant such as a disguise.
        let body = look
            .and_then(|l| l.body.as_deref())
            .filter(|_| p.sprite == p.species)
            .unwrap_or(p.sprite);
        let base_w = self.sprites[body].w as i32;
        let anchors = self.anchors.get(p.species);
        // Place an accessory at sprite-pixel position (ax, ay) relative to the
        // unflipped body, mirroring it when the pet faces the other way.
        let place = |name: &str, px: i32, py: i32| {
            let w = self.sprites[name].w as i32;
            let px = if o.flip { base_w - (px + w) } else { px };
            self.draw(v, name, &chain, x + px as f32 * scale, y + py as f32 * scale, scale, o);
        };
        let accs: Vec<(&str, &Accessory, (i32, i32))> = look
            .map(|l| l.accs.as_slice())
            .unwrap_or(&[])
            .iter()
            .filter_map(|name| {
                let acc = self.accs.get(name)?;
                let at = *anchors?.get(&acc.slot)?;
                Some((name.as_str(), acc, at))
            })
            .collect();

        for (name, acc, (ax, ay)) in accs.iter().filter(|a| a.1.behind) {
            place(name, ax - acc.ax, ay - acc.ay);
        }
        self.draw(v, body, &chain, x, y, scale, o);
        if p.cane {
            let (cw, ch) = self.size("cane");
            place("cane", -(cw as i32) + 2, 16 - ch as i32);
        }
        for (name, acc, (ax, ay)) in accs.iter().filter(|a| !a.1.behind) {
            place(name, ax - acc.ax, ay - acc.ay);
        }
    }
}

// ---------------------------------------------------------------- pixel font

fn glyph(c: char) -> &'static str {
    match c.to_ascii_uppercase() {
        'A' => "010101111101101",
        'B' => "110101110101110",
        'C' => "011100100100011",
        'D' => "110101101101110",
        'E' => "111100110100111",
        'F' => "111100110100100",
        'G' => "011100101101011",
        'H' => "101101111101101",
        'I' => "111010010010111",
        'J' => "001001001101010",
        'K' => "101101110101101",
        'L' => "100100100100111",
        'M' => "101111111101101",
        'N' => "110101101101101",
        'O' => "010101101101010",
        'P' => "110101110100100",
        'Q' => "010101101110011",
        'R' => "110101110101101",
        'S' => "011100010001110",
        'T' => "111010010010010",
        'U' => "101101101101111",
        'V' => "101101101101010",
        'W' => "101101111111101",
        'X' => "101101010101101",
        'Y' => "101101010010010",
        'Z' => "111001010100111",
        '0' => "111101101101111",
        '1' => "010110010010111",
        '2' => "110001010100111",
        '3' => "110001010001110",
        '4' => "101101111001001",
        '5' => "111100110001110",
        '6' => "011100111101111",
        '7' => "111001010010010",
        '8' => "111101111101111",
        '9' => "111101111001110",
        '!' => "010010010000010",
        '?' => "110001010000010",
        '.' => "000000000000010",
        ',' => "000000000010100",
        ':' => "000010000010000",
        '-' => "000000111000000",
        '/' => "001001010100100",
        '%' => "101001010100101",
        '\'' => "010010000000000",
        '+' => "000010111010000",
        '(' => "001010010010001",
        ')' => "100010010010100",
        '>' => "100010001010100",
        '<' => "001010100010001",
        '*' => "000101010101000",
        _ => "000000000000000",
    }
}

pub fn text_width(s: &str) -> f32 {
    (s.chars().count() as f32 * 4.0 - 1.0).max(0.0)
}

pub fn text(v: &View, s: &str, x: f32, y: f32, c: Color) {
    for (i, ch) in s.chars().enumerate() {
        let g = glyph(ch).as_bytes();
        for (k, b) in g.iter().enumerate() {
            if *b == b'1' {
                v.rect(x + i as f32 * 4.0 + (k % 3) as f32, y + (k / 3) as f32, 1.0, 1.0, c);
            }
        }
    }
}

/// Text with a 1px dark drop shadow, horizontally centred on `cx`.
pub fn text_centered(v: &View, s: &str, cx: f32, y: f32, c: Color) {
    let x = (cx - text_width(s) / 2.0).round();
    text(v, s, x + 1.0, y + 1.0, Color::new(0.0, 0.0, 0.0, 0.6));
    text(v, s, x, y, c);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_fills_the_window() {
        // The default desktop window: exactly 4x.
        let v = View::fit_to(640.0, 800.0);
        assert_eq!((v.s, v.x0, v.x1, v.h), (4.0, 0.0, VW, VH));

        // A tall phone (Pixel 10 Pro XL): 8x, and a taller virtual screen.
        let v = View::fit_to(1344.0, 2992.0);
        assert_eq!((v.s, v.x0, v.x1, v.h), (8.0, -4.0, 164.0, 374.0));
        assert_eq!(v.to_virtual((0.0, 0.0)).0.round(), v.x0);

        // A wide desktop window: 5x, with more room at the sides.
        let v = View::fit_to(1920.0, 1080.0);
        assert_eq!((v.s, v.x0, v.x1, v.h), (5.0, -112.0, 272.0, 216.0));
        assert_eq!(v.to_virtual((1920.0, 1080.0)), (v.x1, v.h));

        // Too small for the layout: it overflows rather than shrinking.
        let v = View::fit_to(100.0, 100.0);
        assert_eq!((v.s, v.x0, v.x1, v.h), (1.0, 0.0, VW, VH));
    }

    #[test]
    fn sprite_sheet_is_consistent() {
        let art = Art::builtin();
        for (key, look) in &art.looks {
            let species = key.split('_').next().unwrap();
            assert!(art.sprites.contains_key(species), "look {key}: no sprite {species}");
            assert!(art.anchors.contains_key(species), "look {key}: no anchors for {species}");
            if let Some(pal) = &look.pal {
                assert!(art.pals.contains_key(pal), "look {key}: no palette {pal}");
            }
            if let Some(body) = &look.body {
                let s = art.sprites.get(body).unwrap_or_else(|| panic!("look {key}: no body sprite {body}"));
                assert_eq!((s.w, s.h), (art.sprites[species].w, art.sprites[species].h), "body {body}: wrong size");
            }
            for a in &look.accs {
                let acc = art.accs.get(a).unwrap_or_else(|| panic!("look {key}: no accessory {a}"));
                assert!(art.sprites.contains_key(a), "accessory {a} has no sprite");
                assert!(
                    art.anchors[species].contains_key(&acc.slot),
                    "{species} has no '{}' anchor for {a}",
                    acc.slot
                );
            }
        }
    }
}
