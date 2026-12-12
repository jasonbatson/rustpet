//! Pixel-art sprites (parsed from `assets/sprites.txt`), a tiny 3x5 pixel font,
//! and a `View` that maps the low-res virtual screen onto the real window.

use macroquad::prelude::*;
use std::collections::HashMap;

/// Virtual (pixel-art) resolution. Everything is drawn in these units.
pub const VW: f32 = 160.0;
pub const VH: f32 = 200.0;

/// Maps virtual pixels to window pixels using the largest integer scale that fits.
pub struct View {
    pub s: f32,
    pub ox: f32,
    pub oy: f32,
}

impl View {
    pub fn fit() -> View {
        let s = (screen_width() / VW).min(screen_height() / VH).floor().max(1.0);
        View {
            s,
            ox: ((screen_width() - VW * s) / 2.0).floor(),
            oy: ((screen_height() - VH * s) / 2.0).floor(),
        }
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
}

pub struct Art {
    sprites: HashMap<String, Sprite>,
    pals: HashMap<String, HashMap<u8, Color>>,
}

impl Art {
    pub fn load() -> Art {
        let src = include_str!("../assets/sprites.txt");
        let mut sprites = HashMap::new();
        let mut pals = HashMap::new();
        let mut cur: Option<(String, Vec<String>)> = None;

        let mut flush = |cur: &mut Option<(String, Vec<String>)>| {
            if let Some((name, rows)) = cur.take() {
                let w = rows[0].len();
                assert!(rows.iter().all(|r| r.len() == w), "ragged sprite {name}");
                let px = rows.iter().flat_map(|r| r.bytes()).collect();
                sprites.insert(name, Sprite { w, h: rows.len(), px });
            }
        };

        for line in src.lines() {
            let line = line.trim_end();
            if line.starts_with('#') {
                continue;
            } else if let Some(rest) = line.strip_prefix("!pal ") {
                let mut it = rest.split_whitespace();
                let name = it.next().unwrap().to_string();
                let toks: Vec<&str> = it.collect();
                let map = toks
                    .chunks(2)
                    .map(|p| (p[0].as_bytes()[0], hex(p[1])))
                    .collect();
                pals.insert(name, map);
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
        Art { sprites, pals }
    }

    pub fn size(&self, name: &str) -> (f32, f32) {
        let s = &self.sprites[name];
        (s.w as f32, s.h as f32)
    }

    fn color(&self, pal: &str, c: u8) -> Color {
        self.pals
            .get(pal)
            .and_then(|p| p.get(&c))
            .or_else(|| self.pals["common"].get(&c))
            .copied()
            .unwrap_or(MAGENTA)
    }

    /// Draw sprite `name` with its top-left at virtual (x, y), each sprite pixel
    /// being `scale` virtual pixels. `pal` picks the palette ("common" for props).
    pub fn draw(&self, v: &View, name: &str, pal: &str, x: f32, y: f32, scale: f32, o: DrawOpts) {
        let spr = &self.sprites[name];
        let (x, y) = (x.round(), y.round());
        for row in 0..spr.h {
            // Merge horizontal runs of the same colour into one rectangle.
            let mut col = 0;
            while col < spr.w {
                let src_col = |c: usize| if o.flip { spr.w - 1 - c } else { c };
                let mut ch = spr.px[row * spr.w + src_col(col)];
                if o.eyes_closed {
                    ch = match ch {
                        b'w' => b's',
                        b'e' => b'o',
                        c => c,
                    };
                }
                let start = col;
                col += 1;
                while col < spr.w {
                    let mut n = spr.px[row * spr.w + src_col(col)];
                    if o.eyes_closed {
                        n = match n {
                            b'w' => b's',
                            b'e' => b'o',
                            c => c,
                        };
                    }
                    if n != ch {
                        break;
                    }
                    col += 1;
                }
                if ch == b'.' {
                    continue;
                }
                let c = o.solid.unwrap_or_else(|| self.color(pal, ch));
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
