//! Training: the pet's Strength, Speed and Magic, and the short games
//! ("drills") that raise them.
//!
//! A drill is pure logic: `ui.rs` ticks it with real time, `input.rs` sends it
//! the player's presses and `scene.rs` draws it. When it finishes,
//! `Pet::train` turns the score into stat points.

use crate::pet::{Pet, Reaction, Stage, Trait};
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};

/// Highest a stat can go.
pub const MAX_STAT: f32 = 100.0;
/// Stat at which an adult evolves into that stat's mastery form.
pub const MASTERY: f32 = 60.0;
/// Rounds in each drill.
pub const ROUNDS: usize = 3;
/// Energy a training session needs, and costs before Strength and traits.
const MIN_ENERGY: f32 = 15.0;
const ENERGY_COST: f32 = 12.0;
/// Gains shrink as a stat grows: at `MAX_STAT` they are a third of a fresh
/// pet's.
const ROOM: f32 = 150.0;
/// Bonus to gains for a stat the species has a talent for.
const TALENT: f32 = 1.5;

/// "Get ready" pause before each round, and how long a round's result shows.
const READY_TIME: f32 = 0.8;
const RESULT_TIME: f32 = 0.7;
/// Lift: seconds for the power meter to go up and down, by round...
const LIFT_PERIOD: [f32; ROUNDS] = [1.4, 1.1, 0.85];
/// ...the part of the meter that counts as a hit...
pub const LIFT_ZONE: f32 = 0.78;
/// ...and how long before an untouched round counts as a miss.
const LIFT_TIMEOUT: f32 = 6.0;
/// Dash: the wait before "GO!", and how long the player has to react.
const DASH_WAIT: (f32, f32) = (1.0, 2.5);
const DASH_REACT: f32 = 0.5;
/// Spell: runes to remember in the first round (one more each round), how
/// long each one shows, and how long the player has to repeat them.
const SPELL_START: usize = 3;
const SPELL_SHOW: f32 = 0.6;
const SPELL_TIMEOUT: f32 = 8.0;
/// Number of runes, one per care button.
pub const RUNES: usize = 4;

/// What a drill trains.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stat {
    Strength,
    Speed,
    Magic,
}

impl Stat {
    pub const ALL: [Stat; 3] = [Stat::Strength, Stat::Speed, Stat::Magic];

    /// Suffix used for the mastery form's look in `sprites.txt`, e.g.
    /// "goblin_speed".
    pub fn key(self) -> &'static str {
        match self {
            Stat::Strength => "strength",
            Stat::Speed => "speed",
            Stat::Magic => "magic",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Stat::Strength => "Strength",
            Stat::Speed => "Speed",
            Stat::Magic => "Magic",
        }
    }

    /// Three-letter label for the message bar.
    pub fn short(self) -> &'static str {
        match self {
            Stat::Strength => "STR",
            Stat::Speed => "SPD",
            Stat::Magic => "MAG",
        }
    }

    /// The drill that trains it: its button label and icon.
    pub fn drill(self) -> (&'static str, &'static str) {
        match self {
            Stat::Strength => ("LIFT", "ico_lift"),
            Stat::Speed => ("DASH", "ico_dash"),
            Stat::Magic => ("SPELL", "ico_spell"),
        }
    }

    /// For `species.txt`: "strength", "speed" or "magic".
    pub fn parse(s: &str) -> Option<Stat> {
        Stat::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(s))
    }
}

/// A pet's trained stats, 0 to `MAX_STAT` each.
#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Stats {
    pub strength: f32,
    pub speed: f32,
    pub magic: f32,
}

impl Stats {
    pub fn get(&self, s: Stat) -> f32 {
        match s {
            Stat::Strength => self.strength,
            Stat::Speed => self.speed,
            Stat::Magic => self.magic,
        }
    }

    fn get_mut(&mut self, s: Stat) -> &mut f32 {
        match s {
            Stat::Strength => &mut self.strength,
            Stat::Speed => &mut self.speed,
            Stat::Magic => &mut self.magic,
        }
    }

    /// A stat as shown: whole points.
    pub fn shown(&self, s: Stat) -> u32 {
        self.get(s).floor() as u32
    }

    pub fn best(&self) -> f32 {
        Stat::ALL.iter().map(|s| self.get(*s)).fold(0.0, f32::max)
    }

    /// "STR 12  SPD 4  MAG 20".
    pub fn summary(&self) -> String {
        let parts: Vec<String> = Stat::ALL.iter().map(|s| format!("{} {}", s.short(), self.shown(*s))).collect();
        parts.join("  ")
    }

    /// Energy cost of play and training: strong pets tire less, up to a
    /// quarter less at full Strength.
    pub fn effort(&self) -> f32 {
        1.0 - self.strength / MAX_STAT * 0.25
    }

    /// How fast the pet walks around: up to twice as fast at full Speed.
    pub fn stride(&self) -> f32 {
        1.0 + self.speed / MAX_STAT
    }

    /// Health regeneration: up to half as fast again at full Magic.
    pub fn mending(&self) -> f32 {
        1.0 + self.magic / MAX_STAT * 0.5
    }
}

impl Pet {
    /// Whether the pet is up for training, or what it says if not.
    pub fn can_train(&self) -> Result<(), (String, Reaction)> {
        self.awake_check()?;
        if self.energy < MIN_ENERGY {
            return Err(("Too tired to train...".into(), Reaction::Refused));
        }
        if self.sick {
            return Err(("Too sick to train...".into(), Reaction::Refused));
        }
        Ok(())
    }

    /// Points of `stat` a session with `hits` rounds won would give.
    pub fn training_gain(&self, stat: Stat, hits: usize) -> f32 {
        let base = 1.0 + 2.0 * hits.min(ROUNDS) as f32;
        let stage = match self.stage() {
            Stage::Baby | Stage::Elder => 0.5,
            Stage::Teen | Stage::Adult => 1.0,
        };
        let talent = if self.info().talents.contains(&stat) { TALENT } else { 1.0 };
        let room = 1.0 - self.stats.get(stat) / ROOM;
        base * stage * talent * room
    }

    /// Finish a training session in which `hits` of the rounds were won.
    pub fn train(&mut self, stat: Stat, hits: usize) -> (String, Reaction) {
        if let Err(e) = self.can_train() {
            return e;
        }
        let before = self.stats.shown(stat);
        let gain = self.training_gain(stat, hits);
        let v = self.stats.get_mut(stat);
        *v = (*v + gain).min(MAX_STAT);

        let lazy = if self.personality == Some(Trait::Lazy) { 1.5 } else { 1.0 };
        self.spend(ENERGY_COST * lazy * self.stats.effort(), 4.0 * hits as f32);

        let after = self.stats.shown(stat);
        let name = stat.name();
        let msg = if before as f32 >= MAX_STAT {
            format!("{name} is already maxed out!")
        } else if hits == ROUNDS {
            format!("Perfect! {name} {after} (+{})", after - before)
        } else if hits > 0 {
            format!("Good work! {name} {after} (+{})", after - before)
        } else {
            format!("Keep practising! {name} {after}")
        };
        (msg, Reaction::Trained)
    }
}

/// Something that happened in a drill, for the UI to play a sound for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Beat {
    /// A dash's "GO!".
    Go,
    /// A rune lit up, while showing the spell or as the player pressed it.
    Rune(usize),
    Hit,
    Miss,
    Done,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    /// A pause before each round.
    Ready,
    /// The round is on.
    Play,
    /// Showing whether the round was won.
    Result(bool),
    Done,
}

/// A training game in progress: three short rounds.
#[derive(Clone, Debug)]
pub struct Drill {
    pub stat: Stat,
    pub step: Step,
    /// Seconds into the current step.
    pub t: f32,
    /// Whether each finished round was won.
    pub results: Vec<bool>,
    /// What the last result was about, e.g. "TOO SOON!".
    pub note: &'static str,
    /// Dash: when "GO!" shows, in seconds into the round.
    go_at: f32,
    /// Spell: the runes to repeat this round, and how many have been.
    pub seq: Vec<usize>,
    pub entered: usize,
    /// Spell: the rune the player last pressed, and when.
    pressed: Option<(usize, f32)>,
}

impl Drill {
    pub fn new(stat: Stat) -> Drill {
        Drill {
            stat,
            step: Step::Ready,
            t: 0.0,
            results: Vec::new(),
            note: "",
            go_at: 0.0,
            seq: Vec::new(),
            entered: 0,
            pressed: None,
        }
    }

    pub fn round(&self) -> usize {
        self.results.len()
    }

    pub fn hits(&self) -> usize {
        self.results.iter().filter(|h| **h).count()
    }

    /// The score, once the drill is over.
    pub fn score(&self) -> Option<usize> {
        (self.step == Step::Done).then(|| self.hits())
    }

    fn start_round(&mut self) {
        self.step = Step::Play;
        self.t = 0.0;
        self.go_at = gen_range(DASH_WAIT.0, DASH_WAIT.1);
        self.seq = (0..SPELL_START + self.round()).map(|_| gen_range(0, RUNES)).collect();
        self.entered = 0;
        self.pressed = None;
    }

    fn end_round(&mut self, hit: bool, note: &'static str) -> Beat {
        self.results.push(hit);
        self.step = Step::Result(hit);
        self.note = note;
        self.t = 0.0;
        if hit { Beat::Hit } else { Beat::Miss }
    }

    /// Lift: the power meter, 0 (bottom) to 1 (top).
    pub fn power(&self) -> f32 {
        let period = LIFT_PERIOD[self.round().min(ROUNDS - 1)];
        let p = (self.t / period).fract();
        if p < 0.5 { p * 2.0 } else { 2.0 - p * 2.0 }
    }

    /// Dash: whether "GO!" is showing.
    pub fn go(&self) -> bool {
        self.step == Step::Play && self.t >= self.go_at
    }

    /// Spell: whether the runes are still being shown.
    pub fn showing(&self) -> bool {
        self.step == Step::Play && self.t < self.seq.len() as f32 * SPELL_SHOW
    }

    /// Spell: the rune lit up now, while showing the spell or just pressed.
    pub fn lit(&self) -> Option<usize> {
        if self.stat != Stat::Magic || self.step != Step::Play {
            return None;
        }
        if self.showing() {
            let k = (self.t / SPELL_SHOW) as usize;
            return (self.t % SPELL_SHOW < SPELL_SHOW * 0.7).then(|| self.seq[k]);
        }
        self.pressed.filter(|(_, at)| self.t - at < 0.25).map(|(r, _)| r)
    }

    /// Advance by `dt` seconds of real time.
    pub fn update(&mut self, dt: f32) -> Option<Beat> {
        let was = self.t;
        self.t += dt;
        match self.step {
            Step::Ready if self.t >= READY_TIME => {
                self.start_round();
                None
            }
            Step::Play => match self.stat {
                Stat::Strength if self.t >= LIFT_TIMEOUT => Some(self.end_round(false, "TOO SLOW!")),
                Stat::Speed if self.t >= self.go_at + DASH_REACT => Some(self.end_round(false, "TOO SLOW!")),
                Stat::Speed if was < self.go_at && self.go() => Some(Beat::Go),
                Stat::Magic => {
                    let show_end = self.seq.len() as f32 * SPELL_SHOW;
                    if self.t >= show_end + SPELL_TIMEOUT {
                        return Some(self.end_round(false, "TOO SLOW!"));
                    }
                    // A new rune lights at the start of the round and every
                    // SPELL_SHOW seconds after.
                    let k = (self.t / SPELL_SHOW).floor();
                    let new_rune = self.showing() && (was == 0.0 || k != (was / SPELL_SHOW).floor());
                    new_rune.then(|| Beat::Rune(self.seq[k as usize]))
                }
                _ => None,
            },
            Step::Result(_) if self.t >= RESULT_TIME => {
                self.t = 0.0;
                if self.round() >= ROUNDS {
                    self.step = Step::Done;
                    Some(Beat::Done)
                } else {
                    self.step = Step::Ready;
                    None
                }
            }
            _ => None,
        }
    }

    /// The player pressed: a rune button for a spell, or anything at all for
    /// the other drills.
    pub fn press(&mut self, rune: Option<usize>) -> Option<Beat> {
        if self.step != Step::Play {
            return None;
        }
        match self.stat {
            Stat::Strength => {
                let hit = self.power() >= LIFT_ZONE;
                Some(self.end_round(hit, if hit { "HEAVE!" } else { "TOO WEAK!" }))
            }
            Stat::Speed if !self.go() => Some(self.end_round(false, "TOO SOON!")),
            Stat::Speed => Some(self.end_round(true, "ZOOM!")),
            Stat::Magic => {
                let r = rune?;
                if self.showing() {
                    return None;
                }
                if r != self.seq[self.entered] {
                    return Some(self.end_round(false, "FIZZLE!"));
                }
                self.entered += 1;
                self.pressed = Some((r, self.t));
                if self.entered == self.seq.len() {
                    Some(self.end_round(true, "SPARKLE!"))
                } else {
                    Some(Beat::Rune(r))
                }
            }
        }
    }

    /// What the message bar says.
    pub fn prompt(&self) -> String {
        match self.step {
            Step::Ready => format!("ROUND {} - GET READY...", self.round() + 1),
            Step::Play => match self.stat {
                Stat::Strength => "TAP IN THE GOLD ZONE!".into(),
                Stat::Speed if self.go() => "GO! GO! GO!".into(),
                Stat::Speed => "WAIT FOR IT...".into(),
                Stat::Magic if self.showing() => "WATCH THE RUNES...".into(),
                Stat::Magic => format!("REPEAT THEM! {}/{}", self.entered, self.seq.len()),
            },
            Step::Result(_) | Step::Done => self.note.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Event, Phase, Species, EGG_TIME};

    fn pet(species: &str) -> Pet {
        let mut p = Pet::new_egg();
        p.tick(EGG_TIME + 1.0, &mut Vec::<Event>::new());
        p.species = Species::named(species);
        p.personality = None;
        p.growth = crate::pet::TEEN_GROWTH;
        p.energy = 100.0;
        p
    }

    /// Run a drill for `secs` seconds in small steps, collecting its beats.
    fn run(d: &mut Drill, secs: f32) -> Vec<Beat> {
        let mut beats = Vec::new();
        for _ in 0..(secs * 100.0).round() as usize {
            beats.extend(d.update(0.01));
        }
        beats
    }

    /// Run until `done` says so (giving up after a minute), collecting the
    /// beats.
    fn until(d: &mut Drill, done: impl Fn(&Drill, Option<Beat>) -> bool) -> Vec<Beat> {
        let mut beats = Vec::new();
        for _ in 0..6000 {
            let b = d.update(0.01);
            beats.extend(b);
            if done(d, b) {
                return beats;
            }
        }
        panic!("drill stuck at {:?}", d.step);
    }

    /// Run until the next round starts.
    fn to_play(d: &mut Drill) {
        until(d, |d, _| d.step == Step::Play);
    }

    #[test]
    fn lift_hits_in_the_gold_zone() {
        let mut d = Drill::new(Stat::Strength);
        to_play(&mut d);
        assert_eq!(d.press(None), Some(Beat::Miss), "meter starts at the bottom");
        to_play(&mut d);
        // Half a period in, the meter is at the top.
        run(&mut d, LIFT_PERIOD[1] / 2.0 - 0.02);
        assert!(d.power() > LIFT_ZONE);
        assert_eq!(d.press(None), Some(Beat::Hit));
        assert_eq!(d.press(None), None, "presses between rounds are ignored");
    }

    #[test]
    fn dash_punishes_false_starts_and_slowness() {
        let mut d = Drill::new(Stat::Speed);
        to_play(&mut d);
        assert_eq!(d.press(None), Some(Beat::Miss));
        assert_eq!(d.note, "TOO SOON!");

        to_play(&mut d);
        let beats = until(&mut d, |_, b| b == Some(Beat::Go));
        assert_eq!(beats, vec![Beat::Go]);
        assert!(d.t >= DASH_WAIT.0);
        assert_eq!(d.press(None), Some(Beat::Hit));

        to_play(&mut d);
        let beats = until(&mut d, |d, _| d.step != Step::Play);
        assert_eq!(beats, vec![Beat::Go, Beat::Miss]);
        assert_eq!(d.note, "TOO SLOW!");
        let beats = until(&mut d, |d, _| d.step == Step::Done);
        assert_eq!(beats, vec![Beat::Done]);
        assert_eq!(d.score(), Some(1));
    }

    #[test]
    fn spell_must_be_repeated_in_order() {
        let mut d = Drill::new(Stat::Magic);
        to_play(&mut d);
        let seq = d.seq.clone();
        assert_eq!(seq.len(), SPELL_START);
        assert_eq!(d.press(Some(seq[0])), None, "ignored while the runes show");
        let beats = until(&mut d, |d, _| !d.showing());
        let shown: Vec<Beat> = seq.iter().map(|r| Beat::Rune(*r)).collect();
        assert_eq!(beats, shown);
        assert!(!d.showing());
        assert_eq!(d.press(None), None, "needs a rune");
        for r in &seq[..seq.len() - 1] {
            assert_eq!(d.press(Some(*r)), Some(Beat::Rune(*r)));
        }
        assert_eq!(d.press(Some(seq[seq.len() - 1])), Some(Beat::Hit));

        // The next round is longer; a wrong rune ends it.
        to_play(&mut d);
        assert_eq!(d.seq.len(), SPELL_START + 1);
        until(&mut d, |d, _| !d.showing());
        let wrong = (d.seq[0] + 1) % RUNES;
        assert_eq!(d.press(Some(wrong)), Some(Beat::Miss));
    }

    #[test]
    fn training_raises_stats() {
        let mut p = pet("Goblin");
        let (msg, r) = p.train(Stat::Strength, ROUNDS);
        assert_eq!(r, Reaction::Trained);
        assert!(msg.starts_with("Perfect!"), "{msg}");
        assert!(p.stats.strength > 6.0);
        assert!(p.energy < 100.0);
        assert_eq!(p.stats.speed, 0.0);
    }

    #[test]
    fn better_scores_and_talents_train_faster() {
        let p = pet("Goblin");
        assert!(p.training_gain(Stat::Magic, 3) > p.training_gain(Stat::Magic, 0));
        assert!(p.training_gain(Stat::Magic, 0) > 0.0, "even a bad session helps a bit");
        // Goblins are quick.
        assert!(p.training_gain(Stat::Speed, 1) > p.training_gain(Stat::Strength, 1));

        let mut baby = pet("Goblin");
        baby.growth = 0.0;
        assert!(baby.training_gain(Stat::Magic, 3) < p.training_gain(Stat::Magic, 3));
    }

    #[test]
    fn stats_cap_out() {
        let mut p = pet("Orc");
        for _ in 0..200 {
            p.energy = 100.0;
            p.train(Stat::Strength, ROUNDS);
        }
        assert_eq!(p.stats.strength, MAX_STAT);
        assert!(p.train(Stat::Strength, ROUNDS).0.contains("maxed"));
    }

    #[test]
    fn tired_sick_or_sleeping_pets_dont_train() {
        let mut p = pet("Orc");
        p.energy = 5.0;
        assert_eq!(p.can_train().unwrap_err().1, Reaction::Refused);
        p.energy = 100.0;
        p.sick = true;
        assert_eq!(p.train(Stat::Magic, 3).1, Reaction::Refused);
        p.sick = false;
        p.asleep = true;
        assert_eq!(p.can_train().unwrap_err().1, Reaction::Nothing);
        p.phase = Phase::Dead;
        assert!(p.can_train().is_err());
        assert_eq!(p.stats, Stats::default());
    }

    #[test]
    fn strength_makes_effort_cheaper() {
        let mut weak = pet("Orc");
        let mut strong = pet("Orc");
        strong.stats.strength = MAX_STAT;
        weak.play(1, 1);
        strong.play(1, 1);
        assert!(strong.energy > weak.energy);
    }

    #[test]
    fn every_species_parses_its_talents() {
        assert_eq!(Stat::parse("MAGIC"), Some(Stat::Magic));
        assert_eq!(Stat::parse("luck"), None);
        assert!(Species::all().all(|s| !s.info().talents.is_empty()), "every built-in species has a talent");
    }
}
