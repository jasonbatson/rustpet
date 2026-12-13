//! Sound effects and music. Everything is synthesised in code when the game
//! starts, so there are no audio files to ship: simple chiptune square and
//! triangle waves and noise, shaped by short envelopes.

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use serde::{Deserialize, Serialize};

const RATE: u32 = 44100;
/// Overall music level, relative to the sound effects.
const MUSIC_VOLUME: f32 = 0.55;
/// Seconds to crossfade between tunes.
const FADE_SECS: f32 = 1.5;

/// The sound setting, cycled with the V key and kept in the journal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Volume {
    #[default]
    On,
    NoMusic,
    Muted,
}

impl Volume {
    pub fn next(self) -> Volume {
        match self {
            Volume::On => Volume::NoMusic,
            Volume::NoMusic => Volume::Muted,
            Volume::Muted => Volume::On,
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Volume::On => "Sound and music on",
            Volume::NoMusic => "Music off",
            Volume::Muted => "Sound off",
        }
    }

    pub fn music(self) -> bool {
        self == Volume::On
    }

    /// The music button: turns the music off, or turns sound back on.
    pub fn toggle_music(self) -> Volume {
        if self.music() { Volume::NoMusic } else { Volume::On }
    }

    fn effects(self) -> bool {
        self != Volume::Muted
    }
}

/// The sound effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// Warming the egg.
    Tap,
    Hatch,
    Eat,
    Play,
    Clean,
    Cure,
    Refuse,
    Pat,
    /// The pet needs something.
    Alert,
    Sleep,
    Wake,
    /// Becoming a teen or an elder.
    Grow,
    Evolve,
    Poop,
    /// An imp knocking something over.
    Crash,
    Sick,
    Die,
    Thunder,
    /// Menus and settings.
    Click,
    /// Training: a dash's "GO!", a round won, and the spell runes' notes.
    Go,
    Hit,
    Rune1,
    Rune2,
    Rune3,
    Rune4,
}

impl Sfx {
    /// The spell drill's runes' notes, in order.
    pub const RUNES: [Sfx; 4] = [Sfx::Rune1, Sfx::Rune2, Sfx::Rune3, Sfx::Rune4];

    const ALL: [Sfx; 25] = [
        Sfx::Tap,
        Sfx::Hatch,
        Sfx::Eat,
        Sfx::Play,
        Sfx::Clean,
        Sfx::Cure,
        Sfx::Refuse,
        Sfx::Pat,
        Sfx::Alert,
        Sfx::Sleep,
        Sfx::Wake,
        Sfx::Grow,
        Sfx::Evolve,
        Sfx::Poop,
        Sfx::Crash,
        Sfx::Sick,
        Sfx::Die,
        Sfx::Thunder,
        Sfx::Click,
        Sfx::Go,
        Sfx::Hit,
        Sfx::Rune1,
        Sfx::Rune2,
        Sfx::Rune3,
        Sfx::Rune4,
    ];

    fn notes(self) -> Vec<Note> {
        use Wave::*;
        let sq = Square(0.5);
        let thin = Square(0.25);
        match self {
            Sfx::Tap => vec![blip(0.0, 0.05, 900.0, 600.0, sq, 0.2)],
            Sfx::Hatch => {
                let mut n = vec![blip(0.0, 0.08, 3000.0, 1500.0, Noise, 0.3)];
                n.extend(arpeggio(0.1, 0.08, &["C5", "E5", "G5"], thin, 0.2));
                n.push(blip(0.34, 0.35, hz("C6"), hz("C6"), thin, 0.2));
                n
            }
            Sfx::Eat => (0..3)
                .flat_map(|k| {
                    let t = k as f32 * 0.13;
                    [blip(t, 0.07, 260.0, 150.0, sq, 0.2), blip(t, 0.03, 2500.0, 2500.0, Noise, 0.08)]
                })
                .collect(),
            Sfx::Play => vec![blip(0.0, 0.12, 300.0, 800.0, thin, 0.18), blip(0.14, 0.16, 400.0, 1000.0, thin, 0.18)],
            Sfx::Clean => vec![
                blip(0.0, 0.35, 9000.0, 3000.0, Noise, 0.12),
                blip(0.3, 0.35, hz("E6"), hz("E6"), Triangle, 0.25),
                blip(0.38, 0.35, hz("B6"), hz("B6"), Triangle, 0.15),
            ],
            Sfx::Cure => arpeggio(0.0, 0.06, &["C5", "E5", "G5", "C6", "E6"], Triangle, 0.3),
            Sfx::Refuse => vec![blip(0.0, 0.12, 196.0, 196.0, sq, 0.15), blip(0.14, 0.16, 147.0, 147.0, sq, 0.15)],
            Sfx::Pat => vec![blip(0.0, 0.07, 1200.0, 1500.0, Triangle, 0.2)],
            Sfx::Alert => (0..3).map(|k| blip(k as f32 * 0.12, 0.07, 1568.0, 1568.0, thin, 0.1)).collect(),
            Sfx::Sleep => arpeggio(0.0, 0.18, &["G5", "E5", "C5"], Triangle, 0.25),
            Sfx::Wake => {
                let mut n = arpeggio(0.0, 0.1, &["C5", "E5", "G5"], Triangle, 0.25);
                n.push(blip(0.3, 0.2, hz("C6"), hz("C6"), Triangle, 0.25));
                n
            }
            Sfx::Grow => {
                let mut n = arpeggio(0.0, 0.09, &["G4", "C5", "E5", "G5"], thin, 0.18);
                n.push(blip(0.36, 0.3, hz("C6"), hz("C6"), thin, 0.18));
                n.push(blip(0.36, 0.3, hz("C4"), hz("C4"), Triangle, 0.25));
                n
            }
            Sfx::Evolve => {
                let mut n = arpeggio(0.0, 0.08, &["C5", "E5", "G5", "C6", "G5", "C6", "E6"], thin, 0.18);
                n.push(blip(0.56, 0.5, hz("G6"), hz("G6"), thin, 0.18));
                n.push(blip(0.56, 0.5, hz("C4"), hz("C4"), Triangle, 0.3));
                n
            }
            Sfx::Poop => vec![blip(0.0, 0.25, 400.0, 90.0, Triangle, 0.35)],
            Sfx::Crash => vec![
                blip(0.0, 0.4, 6000.0, 1500.0, Noise, 0.3),
                blip(0.05, 0.1, 1800.0, 1800.0, thin, 0.08),
                blip(0.12, 0.1, 2200.0, 2200.0, thin, 0.06),
            ],
            Sfx::Sick => vec![blip(0.0, 0.2, 330.0, 300.0, sq, 0.13), blip(0.22, 0.25, 300.0, 250.0, sq, 0.13)],
            Sfx::Die => {
                let mut n = arpeggio(0.0, 0.3, &["A4", "F4", "D4"], Triangle, 0.3);
                n.push(blip(0.9, 0.9, hz("A3"), hz("A3"), Triangle, 0.3));
                n
            }
            Sfx::Thunder => vec![blip(0.0, 0.3, 400.0, 80.0, Noise, 0.3), blip(0.05, 1.8, 120.0, 40.0, Noise, 0.45)],
            Sfx::Click => vec![blip(0.0, 0.03, 1000.0, 1000.0, thin, 0.1)],
            Sfx::Go => vec![blip(0.0, 0.18, hz("C6"), hz("C6"), sq, 0.15)],
            Sfx::Hit => arpeggio(0.0, 0.06, &["E5", "A5", "E6"], thin, 0.2),
            Sfx::Rune1 => vec![blip(0.0, 0.25, hz("C5"), hz("C5"), Triangle, 0.3)],
            Sfx::Rune2 => vec![blip(0.0, 0.25, hz("E5"), hz("E5"), Triangle, 0.3)],
            Sfx::Rune3 => vec![blip(0.0, 0.25, hz("G5"), hz("G5"), Triangle, 0.3)],
            Sfx::Rune4 => vec![blip(0.0, 0.25, hz("C6"), hz("C6"), Triangle, 0.3)],
        }
    }
}

// ------------------------------------------------------------ synthesis

#[derive(Clone, Copy, Debug)]
enum Wave {
    /// Square wave with the given duty cycle.
    Square(f32),
    Triangle,
    /// A new random level `freq` times a second: high is hiss, low is rumble.
    Noise,
}

#[derive(Clone, Copy, Debug)]
struct Note {
    wave: Wave,
    start: f32,
    dur: f32,
    /// Frequency at the start and end, for slides.
    from: f32,
    to: f32,
    vol: f32,
    /// Music notes hold their level; effects fade out.
    held: bool,
}

/// A sound effect note: fades out over its length.
fn blip(start: f32, dur: f32, from: f32, to: f32, wave: Wave, vol: f32) -> Note {
    Note { wave, start, dur, from, to, vol, held: false }
}

fn arpeggio(start: f32, step: f32, notes: &[&str], wave: Wave, vol: f32) -> Vec<Note> {
    notes
        .iter()
        .enumerate()
        .map(|(i, n)| blip(start + i as f32 * step, step * 1.2, hz(n), hz(n), wave, vol))
        .collect()
}

/// Frequency of a note name such as "C5", "F#4" or "Bb3".
fn hz(name: &str) -> f32 {
    let b = name.as_bytes();
    let base = match b[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => panic!("bad note {name}"),
    };
    let (shift, rest) = match b.get(1) {
        Some(b'#') => (1, &name[2..]),
        Some(b'b') => (-1, &name[2..]),
        _ => (0, &name[1..]),
    };
    let octave: i32 = rest.parse().unwrap_or_else(|_| panic!("bad note {name}"));
    let midi = 12 * (octave + 1) + base + shift;
    440.0 * 2f32.powf((midi - 69) as f32 / 12.0)
}

/// Mix notes into a buffer `len` seconds long.
fn render(notes: &[Note], len: f32) -> Vec<f32> {
    let mut buf = vec![0.0f32; (len * RATE as f32) as usize];
    let mut seed = 0x2545_f491u32;
    for n in notes {
        let first = (n.start * RATE as f32) as usize;
        let count = (n.dur * RATE as f32) as usize;
        let (mut phase, mut level) = (0.0f32, 0.0f32);
        for i in 0..count {
            let Some(out) = buf.get_mut(first + i) else { break };
            let p = i as f32 / count as f32;
            let t = i as f32 / RATE as f32;
            let freq = n.from * (n.to / n.from).powf(p);
            let next = phase + freq / RATE as f32;
            let wrapped = next >= 1.0;
            phase = next.fract();
            let v = match n.wave {
                Wave::Square(duty) => {
                    if phase < duty {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
                Wave::Noise => {
                    if wrapped || i == 0 {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        level = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
                    }
                    level
                }
            };
            let attack = (t / 0.004).min(1.0);
            let env = if n.held {
                let release = ((n.dur - t) / 0.03).min(1.0);
                attack * release * (1.0 - 0.35 * p)
            } else {
                attack * (1.0 - p) * (1.0 - p)
            };
            *out += v * env * n.vol;
        }
    }
    buf
}

/// Encode samples as a 16-bit mono WAV file.
fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes());
    }
    out
}

// ------------------------------------------------------------ music

/// One part of a tune, written as space-separated `note:beats` pairs, with
/// `-` for a rest. Bar lines (`|`) are just for reading.
fn part(score: &str, bpm: f32, wave: Wave, vol: f32) -> Vec<Note> {
    let beat = 60.0 / bpm;
    let mut t = 0.0;
    let mut notes = Vec::new();
    for tok in score.split_whitespace().filter(|s| *s != "|") {
        let (name, beats) = tok.split_once(':').unwrap_or((tok, "1"));
        let beats: f32 = beats.parse().unwrap_or_else(|_| panic!("bad beats in {tok}"));
        if name != "-" {
            let f = hz(name);
            let dur = beats * beat * 0.92;
            notes.push(Note { wave, start: t, dur, from: f, to: f, vol, held: true });
        }
        t += beats * beat;
    }
    notes
}

/// Length of a part in seconds.
fn part_len(score: &str, bpm: f32) -> f32 {
    let beats: f32 = score
        .split_whitespace()
        .filter(|s| *s != "|")
        .map(|tok| tok.split_once(':').map_or(1.0, |(_, b)| b.parse().unwrap_or(1.0)))
        .sum();
    beats * 60.0 / bpm
}

const DAY_BPM: f32 = 120.0;
const DAY_MELODY: &str = "E5:1 G5:1 C6:2 | B5:1 G5:1 E5:2 | F5:1 A5:1 D6:2 | C6:1 B5:1 G5:2 \
    | E5:1 G5:1 C6:1 E6:1 | D6:1 C6:1 A5:2 | B5:1 G5:1 A5:1 B5:1 | C6:3 -:1";
const DAY_BASS: &str = "C3 C4 C3 C4 | E3 E4 E3 E4 | D3 D4 D3 D4 | G2 G3 G2 G3 \
    | C3 C4 C3 C4 | F3 F4 F3 F4 | G2 G3 G2 G3 | C3 G2 C3:2";

const NIGHT_BPM: f32 = 66.0;
const NIGHT_MELODY: &str = "C5 E5 G5 | A5:2 G5 | F5 E5 D5 | E5:3 | C5 E5 G5 | A5:2 C6 | B5 A5 G5 | C5:2 -:1";
const NIGHT_BASS: &str = "C3:3 | F2:3 | G2:3 | C3:3 | A2:3 | F2:3 | G2:3 | C3:2 -:1";

fn day_tune() -> Vec<f32> {
    let len = part_len(DAY_MELODY, DAY_BPM);
    let mut notes = part(DAY_MELODY, DAY_BPM, Wave::Square(0.25), 0.1);
    notes.extend(part(DAY_BASS, DAY_BPM, Wave::Triangle, 0.16));
    // A soft hi-hat on the off-beats.
    let beat = 60.0 / DAY_BPM;
    let mut t = beat / 2.0;
    while t < len {
        notes.push(blip(t, 0.03, 8000.0, 8000.0, Wave::Noise, 0.03));
        t += beat;
    }
    render(&notes, len)
}

fn night_tune() -> Vec<f32> {
    let len = part_len(NIGHT_MELODY, NIGHT_BPM);
    let mut notes = part(NIGHT_MELODY, NIGHT_BPM, Wave::Triangle, 0.14);
    notes.extend(part(NIGHT_BASS, NIGHT_BPM, Wave::Triangle, 0.1));
    render(&notes, len)
}

// ------------------------------------------------------------ playback

/// Which tune should be playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tune {
    Day,
    /// A lullaby while the pet sleeps.
    Night,
    Silence,
}

pub struct Audio {
    effects: Vec<Sound>,
    day: Sound,
    night: Sound,
    volume: Volume,
    /// Current loudness of each tune, 0..1, for crossfading.
    day_level: f32,
    night_level: f32,
}

impl Audio {
    /// Synthesise every sound and start the (silent) music loops.
    pub async fn load(volume: Volume) -> Audio {
        let mut effects = Vec::new();
        for sfx in Sfx::ALL {
            let notes = sfx.notes();
            let len = notes.iter().map(|n| n.start + n.dur).fold(0.0, f32::max) + 0.02;
            effects.push(load(&render(&notes, len)).await);
        }
        let day = load(&day_tune()).await;
        let night = load(&night_tune()).await;
        for tune in [&day, &night] {
            play_sound(tune, PlaySoundParams { looped: true, volume: 0.0 });
        }
        Audio { effects, day, night, volume, day_level: 0.0, night_level: 0.0 }
    }

    pub fn set_volume(&mut self, volume: Volume) {
        self.volume = volume;
    }

    pub fn music_on(&self) -> bool {
        self.volume.music()
    }

    pub fn play(&self, sfx: Sfx) {
        if self.volume.effects() {
            let i = Sfx::ALL.iter().position(|s| *s == sfx).expect("every effect is in ALL");
            play_sound(&self.effects[i], PlaySoundParams { looped: false, volume: 1.0 });
        }
    }

    /// Fade towards `tune`. Call once a frame.
    pub fn update(&mut self, tune: Tune, dt: f32) {
        let on = self.volume.music();
        let step = dt / FADE_SECS;
        let fade = |level: &mut f32, want: bool| {
            let target = if want && on { 1.0 } else { 0.0 };
            *level += (target - *level).clamp(-step, step);
        };
        fade(&mut self.day_level, tune == Tune::Day);
        fade(&mut self.night_level, tune == Tune::Night);
        set_sound_volume(&self.day, self.day_level * MUSIC_VOLUME);
        set_sound_volume(&self.night, self.night_level * MUSIC_VOLUME);
    }
}

async fn load(samples: &[f32]) -> Sound {
    load_sound_from_bytes(&wav(samples)).await.expect("generated WAV data is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_names() {
        assert!((hz("A4") - 440.0).abs() < 1e-3);
        assert!((hz("A5") - 880.0).abs() < 1e-2);
        assert!((hz("C4") - 261.63).abs() < 0.01);
        assert!((hz("F#4") - hz("Gb4")).abs() < 1e-3);
    }

    #[test]
    fn effects_are_short_and_never_clip() {
        for sfx in Sfx::ALL {
            let notes = sfx.notes();
            let len = notes.iter().map(|n| n.start + n.dur).fold(0.0, f32::max);
            assert!(len > 0.0 && len < 2.5, "{sfx:?} lasts {len}s");
            let peak = render(&notes, len).iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!(peak > 0.01 && peak <= 1.0, "{sfx:?} peaks at {peak}");
        }
    }

    #[test]
    fn tunes_loop_cleanly_and_never_clip() {
        assert_eq!(part_len(DAY_MELODY, DAY_BPM), part_len(DAY_BASS, DAY_BPM));
        assert_eq!(part_len(NIGHT_MELODY, NIGHT_BPM), part_len(NIGHT_BASS, NIGHT_BPM));
        for tune in [day_tune(), night_tune()] {
            assert!(tune.iter().all(|s| s.abs() <= 1.0));
            // Silent at the loop point, so it doesn't click.
            assert!(tune.last().unwrap().abs() < 1e-3);
        }
    }

    #[test]
    fn wav_header() {
        let w = wav(&[0.0, 1.0, -1.0]);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(w.len(), 44 + 6);
        assert_eq!(i16::from_le_bytes([w[46], w[47]]), i16::MAX);
    }

    #[test]
    fn volume_cycles() {
        let mut v = Volume::On;
        for _ in 0..3 {
            v = v.next();
        }
        assert_eq!(v, Volume::On);
        assert!(Volume::NoMusic.effects() && !Volume::NoMusic.music());
        assert!(!Volume::Muted.effects());
        assert_eq!(Volume::On.toggle_music(), Volume::NoMusic);
        assert_eq!(Volume::NoMusic.toggle_music(), Volume::On);
        assert_eq!(Volume::Muted.toggle_music(), Volume::On);
    }
}
