//! Pet simulation: species, stats, care actions, and save/load.

use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds an egg takes to hatch on its own (clicking it speeds this up).
pub const EGG_TIME: f32 = 20.0;
/// Age in seconds at which a baby grows into an adult.
pub const ADULT_AGE: f64 = 15.0 * 60.0;
/// Longest stretch of time simulated after the game was closed.
pub const MAX_OFFLINE: u64 = 12 * 3600;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Species {
    Goblin,
    Orc,
    Troll,
    Slime,
    Kobold,
}

pub struct SpeciesInfo {
    pub name: &'static str,
    /// Sprite and palette name in `assets/sprites.txt`.
    pub sprite: &'static str,
    /// Relative chance of hatching.
    pub weight: u32,
    pub blurb: &'static str,
    pub names: &'static [&'static str],
    // Stat decay multipliers (1.0 = normal).
    pub hunger: f32,
    pub boredom: f32,
    pub dirt: f32,
    pub tire: f32,
    /// Health regeneration multiplier.
    pub regen: f32,
}

impl Species {
    pub const ALL: [Species; 5] = [
        Species::Goblin,
        Species::Orc,
        Species::Troll,
        Species::Slime,
        Species::Kobold,
    ];

    pub fn info(self) -> &'static SpeciesInfo {
        match self {
            Species::Goblin => &SpeciesInfo {
                name: "Goblin",
                sprite: "goblin",
                weight: 30,
                blurb: "Gets bored fast",
                names: &["Snik", "Grib", "Nogg", "Zit", "Skabb", "Wort"],
                hunger: 1.0,
                boredom: 1.4,
                dirt: 1.0,
                tire: 1.0,
                regen: 1.0,
            },
            Species::Slime => &SpeciesInfo {
                name: "Slime",
                sprite: "slime",
                weight: 30,
                blurb: "Stays squeaky clean",
                names: &["Gloop", "Blorb", "Jiggle", "Oozy", "Squish", "Plip"],
                hunger: 0.9,
                boredom: 1.0,
                dirt: 0.5,
                tire: 0.9,
                regen: 1.0,
            },
            Species::Kobold => &SpeciesInfo {
                name: "Kobold",
                sprite: "kobold",
                weight: 20,
                blurb: "Hyper but tires out",
                names: &["Yip", "Skree", "Kip", "Tazzle", "Rikket", "Mik"],
                hunger: 1.1,
                boredom: 0.8,
                dirt: 1.1,
                tire: 1.4,
                regen: 1.0,
            },
            Species::Orc => &SpeciesInfo {
                name: "Orc",
                sprite: "orc",
                weight: 12,
                blurb: "Tough but always hungry",
                names: &["Grukk", "Mog", "Thrak", "Uzga", "Borg", "Durz"],
                hunger: 1.4,
                boredom: 0.9,
                dirt: 1.2,
                tire: 0.8,
                regen: 1.3,
            },
            Species::Troll => &SpeciesInfo {
                name: "Troll",
                sprite: "troll",
                weight: 8,
                blurb: "Heals fast, eats lots",
                names: &["Bonk", "Ugg", "Moss", "Lunk", "Krag", "Gronk"],
                hunger: 1.3,
                boredom: 0.8,
                dirt: 1.3,
                tire: 1.0,
                regen: 2.0,
            },
        }
    }

    pub fn rarity(self) -> &'static str {
        match self.info().weight {
            w if w >= 25 => "Common",
            w if w >= 15 => "Uncommon",
            _ => "Rare",
        }
    }

    fn random() -> Species {
        let total: u32 = Species::ALL.iter().map(|s| s.info().weight).sum();
        let mut roll = gen_range(0, total);
        for s in Species::ALL {
            let w = s.info().weight;
            if roll < w {
                return s;
            }
            roll -= w;
        }
        Species::Goblin
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Egg,
    Alive,
    Dead,
}

/// Things that happened during a tick, for the UI to announce.
#[derive(Debug, PartialEq)]
pub enum Event {
    Hatched,
    GrewUp,
    Pooped,
    GotSick,
    FellAsleep,
    WokeUp,
    Died,
}

/// Result of a care action, for the UI to animate.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Reaction {
    Ate,
    Played,
    Cleaned,
    Cured,
    LightsChanged,
    Refused,
    Nothing,
}

/// The saved state of the pet. See `save.rs` for the file format and versioning:
/// any field added here must also get a migration step or a sensible default.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Pet {
    /// Save format version; set by `save()`, checked by `load()`.
    pub version: u32,
    pub phase: Phase,
    pub species: Species,
    pub name: String,
    pub egg_left: f32,
    pub age: f64,
    pub hunger: f32,
    pub happy: f32,
    pub energy: f32,
    pub hygiene: f32,
    pub health: f32,
    pub sick: bool,
    pub poops: u8,
    /// Seconds until the next poop, if one is on the way.
    pub poop_in: Option<f32>,
    pub asleep: bool,
    pub lights_on: bool,
    /// Unix time of the last save.
    pub saved_at: u64,
}

impl Default for Pet {
    /// Fields missing from a save file take their values from a fresh egg.
    fn default() -> Pet {
        Pet::new_egg()
    }
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Pet {
    pub fn new_egg() -> Pet {
        Pet {
            version: crate::save::SAVE_VERSION,
            phase: Phase::Egg,
            species: Species::Goblin,
            name: String::new(),
            egg_left: EGG_TIME,
            age: 0.0,
            hunger: 70.0,
            happy: 70.0,
            energy: 80.0,
            hygiene: 100.0,
            health: 100.0,
            sick: false,
            poops: 0,
            poop_in: None,
            asleep: false,
            lights_on: true,
            saved_at: now_secs(),
        }
    }

    pub fn info(&self) -> &'static SpeciesInfo {
        self.species.info()
    }

    pub fn is_adult(&self) -> bool {
        self.age >= ADULT_AGE
    }

    /// Advance the simulation by `dt` seconds.
    pub fn tick(&mut self, dt: f32, events: &mut Vec<Event>) {
        match self.phase {
            Phase::Dead => {}
            Phase::Egg => {
                self.egg_left -= dt;
                if self.egg_left <= 0.0 {
                    self.hatch();
                    events.push(Event::Hatched);
                }
            }
            Phase::Alive => self.tick_alive(dt, events),
        }
    }

    pub fn tap_egg(&mut self) {
        if self.phase == Phase::Egg {
            self.egg_left -= 1.0;
        }
    }

    fn hatch(&mut self) {
        self.species = Species::random();
        let names = self.info().names;
        self.name = names[gen_range(0, names.len())].to_string();
        self.phase = Phase::Alive;
        self.age = 0.0;
    }

    fn tick_alive(&mut self, dt: f32, events: &mut Vec<Event>) {
        let sp = self.info();
        let was_adult = self.is_adult();
        self.age += dt as f64;
        if !was_adult && self.is_adult() {
            events.push(Event::GrewUp);
        }

        // Rates are "points per second"; 100 / N empties a full bar in N seconds.
        let sleepy = if self.asleep { 0.4 } else { 1.0 };
        self.hunger -= dt * 100.0 / 2400.0 * sp.hunger * sleepy;
        self.happy -= dt * 100.0 / 3000.0 * sp.boredom * if self.asleep { 0.3 } else { 1.0 };
        if self.asleep {
            self.energy += dt * 100.0 / 600.0;
            if self.lights_on {
                // Hard to sleep with the lights on.
                self.happy -= dt * 100.0 / 600.0;
            }
        } else {
            self.energy -= dt * 100.0 / 3600.0 * sp.tire;
        }
        self.hygiene -= dt * 100.0 / 4800.0 * sp.dirt + dt * self.poops as f32 * 100.0 / 1500.0;

        if let Some(t) = self.poop_in.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.poop_in = None;
                self.poops = (self.poops + 1).min(4);
                events.push(Event::Pooped);
            }
        }

        // Neglect can make the pet sick.
        if !self.sick && (self.hygiene < 25.0 || self.poops >= 3 || self.hunger <= 0.0) {
            if gen_range(0.0, 1.0) < dt / 240.0 {
                self.sick = true;
                events.push(Event::GotSick);
            }
        }

        // Health drains for each serious problem, otherwise slowly recovers.
        let problems = [self.sick, self.hunger <= 0.0, self.hygiene <= 0.0, self.happy <= 0.0]
            .iter()
            .filter(|&&p| p)
            .count() as f32;
        if problems > 0.0 {
            self.health -= dt * problems * 100.0 / 1800.0;
        } else {
            self.health += dt * 100.0 / 1200.0 * sp.regen;
        }

        // Sleep cycle.
        if !self.asleep && (self.energy <= 0.0 || (self.energy < 20.0 && !self.lights_on)) {
            self.asleep = true;
            events.push(Event::FellAsleep);
        } else if self.asleep && (self.energy >= 100.0 || (self.lights_on && self.energy > 60.0)) {
            self.asleep = false;
            events.push(Event::WokeUp);
        }

        for v in [
            &mut self.hunger,
            &mut self.happy,
            &mut self.energy,
            &mut self.hygiene,
            &mut self.health,
        ] {
            *v = v.clamp(0.0, 100.0);
        }

        if self.health <= 0.0 {
            self.phase = Phase::Dead;
            self.asleep = false;
            events.push(Event::Died);
        }
    }

    // ------------------------------------------------------------ actions

    fn awake_check(&self) -> Result<(), (String, Reaction)> {
        match self.phase {
            Phase::Egg => Err(("The egg wiggles...".into(), Reaction::Nothing)),
            Phase::Dead => Err(("...".into(), Reaction::Nothing)),
            Phase::Alive if self.asleep => Err(("Shh! It's sleeping.".into(), Reaction::Nothing)),
            Phase::Alive => Ok(()),
        }
    }

    pub fn feed(&mut self) -> (String, Reaction) {
        if let Err(e) = self.awake_check() {
            return e;
        }
        if self.hunger > 90.0 {
            return (format!("{} is full!", self.name), Reaction::Refused);
        }
        self.hunger = (self.hunger + 30.0).min(100.0);
        self.happy = (self.happy + 3.0).min(100.0);
        if self.poop_in.is_none() {
            self.poop_in = Some(gen_range(90.0, 240.0));
        }
        ("Nom nom nom!".into(), Reaction::Ate)
    }

    pub fn play(&mut self) -> (String, Reaction) {
        if let Err(e) = self.awake_check() {
            return e;
        }
        if self.energy < 15.0 {
            return ("Too tired to play...".into(), Reaction::Refused);
        }
        if self.sick {
            return ("Too sick to play...".into(), Reaction::Refused);
        }
        self.happy = (self.happy + 25.0).min(100.0);
        self.energy = (self.energy - 10.0).max(0.0);
        self.hunger = (self.hunger - 5.0).max(0.0);
        self.hygiene = (self.hygiene - 5.0).max(0.0);
        ("Wheee!".into(), Reaction::Played)
    }

    pub fn clean(&mut self) -> (String, Reaction) {
        match self.phase {
            Phase::Alive => {}
            _ => return self.awake_check().unwrap_err(),
        }
        self.poops = 0;
        self.hygiene = 100.0;
        ("Squeaky clean!".into(), Reaction::Cleaned)
    }

    pub fn toggle_lights(&mut self) -> (String, Reaction) {
        self.lights_on = !self.lights_on;
        let msg = if self.lights_on { "Lights on." } else { "Lights off." };
        (msg.into(), Reaction::LightsChanged)
    }

    pub fn medicine(&mut self) -> (String, Reaction) {
        if self.phase != Phase::Alive {
            return self.awake_check().unwrap_err();
        }
        if self.sick {
            self.sick = false;
            self.health = (self.health + 20.0).min(100.0);
            ("Feeling better!".into(), Reaction::Cured)
        } else {
            self.happy = (self.happy - 10.0).max(0.0);
            ("Yuck! Not sick!".into(), Reaction::Refused)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hatched() -> Pet {
        let mut p = Pet::new_egg();
        let mut ev = Vec::new();
        p.tick(EGG_TIME + 1.0, &mut ev);
        assert_eq!(ev, vec![Event::Hatched]);
        p
    }

    #[test]
    fn egg_hatches() {
        let p = hatched();
        assert_eq!(p.phase, Phase::Alive);
        assert!(p.info().names.contains(&p.name.as_str()));
    }

    #[test]
    fn neglect_kills() {
        let mut p = hatched();
        let mut ev = Vec::new();
        for _ in 0..(6 * 3600) {
            p.tick(1.0, &mut ev);
        }
        assert_eq!(p.phase, Phase::Dead);
        assert!(ev.contains(&Event::Died));
    }

    #[test]
    fn care_keeps_alive() {
        let mut p = hatched();
        let mut ev = Vec::new();
        for s in 0..(3 * 3600) {
            p.tick(1.0, &mut ev);
            if s % 600 == 0 {
                p.asleep = false;
                p.feed();
                p.play();
                p.clean();
                p.medicine();
                p.energy = 100.0;
            }
        }
        assert_eq!(p.phase, Phase::Alive);
        assert!(p.is_adult());
    }

    #[test]
    fn full_pet_refuses_food() {
        let mut p = hatched();
        p.hunger = 95.0;
        assert_eq!(p.feed().1, Reaction::Refused);
    }
}
