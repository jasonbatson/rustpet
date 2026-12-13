//! Pet simulation: species, life stages, evolution, traits and care actions.
//! Saving and loading live in `save.rs`.

use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};
use crate::weather::{Season, Weather};
use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds an egg takes to hatch on its own (clicking it speeds this up).
pub const EGG_TIME: f32 = 20.0;
/// Growth (in seconds) at which a baby becomes a teen.
pub const TEEN_GROWTH: f64 = 10.0 * 60.0;
/// Growth (in seconds) at which a teen evolves into its adult form.
pub const ADULT_GROWTH: f64 = 30.0 * 60.0;
/// Age (in seconds) at which an adult becomes an elder.
pub const ELDER_AGE: f64 = 3.0 * 86400.0;
/// Range of natural lifespans, in seconds; each pet rolls its own.
const LIFESPAN: (f64, f64) = (5.0 * 86400.0, 7.0 * 86400.0);
/// Longest stretch of time simulated after the game was closed.
pub const MAX_OFFLINE: u64 = 12 * 3600;
/// How fast needs drain, and how often trouble strikes, while the game is
/// closed, relative to while it is open. Keeps a cared-for pet alive overnight.
pub const OFFLINE_PACE: f32 = 0.025;
/// Chance an awake imp greets you with a prank when the game opens: 1 in this many.
const WELCOME_PRANK_ODDS: u32 = 10;
/// Chance of a shiny (alternate colour) hatch: 1 in this many.
const SHINY_ODDS: u32 = 50;
/// Plays before adulthood needed for the playful form.
const PLAYFUL_PLAYS: u32 = 8;
/// Fraction of growing-up time spent neglected that leads to the neglected form.
const NEGLECT_LIMIT: f64 = 0.2;
/// Weight at which a pet counts as chubby: it tires faster, can get sick, and
/// counts as neglected while growing up.
pub const CHUBBY: f32 = 50.0;
/// Weight burned per point of Food used up. Meat and favourite foods add just
/// as much weight for each point of Food they give, so a pet on them stays the
/// same weight; fruit adds less and sweets much more.
const BURN_PER_FOOD: f32 = 0.1;
/// Weight burned by each game of Play.
const PLAY_BURN: f32 = 3.0;
/// Sugar from sweets wears off at one sweet per this many seconds...
const SUGAR_WEAR_OFF: f32 = 600.0;
/// ...and eating a sweet with this much sugar still in the pet gives it a
/// tummy ache (a third sweet in quick succession).
const SUGAR_LIMIT: f32 = 2.0;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Species {
    Goblin,
    Orc,
    Troll,
    Slime,
    Kobold,
    Skeleton,
    Imp,
    Myconid,
    Mimic,
    Dragon,
}

pub struct SpeciesInfo {
    pub name: &'static str,
    /// Sprite, palette and anchor name in `assets/sprites.txt`.
    pub sprite: &'static str,
    /// Relative chance of hatching (all weights add up to 100).
    pub weight: u32,
    pub blurb: &'static str,
    pub names: &'static [&'static str],
    /// Adult form names, indexed by `Form`.
    pub forms: [&'static str; 3],
    // Stat decay multipliers (1.0 = normal).
    pub hunger: f32,
    pub boredom: f32,
    pub dirt: f32,
    pub tire: f32,
    /// Health regeneration multiplier.
    pub regen: f32,
    /// False for monsters that never need food.
    pub eats: bool,
    /// Sometimes knocks things over, making a mess.
    pub pranks: bool,
    /// Grows twice as fast at night.
    pub night_growth: bool,
    pub never_sick: bool,
    /// Stays in one spot instead of wandering.
    pub stationary: bool,
    /// Favourite food: the button label and its sprite in `sprites.txt`.
    pub treat: (&'static str, &'static str),
}

const BASE: SpeciesInfo = SpeciesInfo {
    name: "",
    sprite: "",
    weight: 0,
    blurb: "",
    names: &[],
    forms: ["", "", ""],
    hunger: 1.0,
    boredom: 1.0,
    dirt: 1.0,
    tire: 1.0,
    regen: 1.0,
    eats: true,
    pranks: false,
    night_growth: false,
    never_sick: false,
    stationary: false,
    treat: ("TREAT", "meat"),
};

impl Species {
    pub const ALL: [Species; 10] = [
        Species::Goblin,
        Species::Slime,
        Species::Kobold,
        Species::Orc,
        Species::Skeleton,
        Species::Imp,
        Species::Myconid,
        Species::Troll,
        Species::Mimic,
        Species::Dragon,
    ];

    pub fn info(self) -> &'static SpeciesInfo {
        match self {
            Species::Goblin => &SpeciesInfo {
                name: "Goblin",
                sprite: "goblin",
                weight: 21,
                blurb: "Gets bored fast",
                names: &["Snik", "Grib", "Nogg", "Zit", "Skabb", "Wort"],
                forms: ["Goblin Chieftain", "Gremlin", "Goblin Shaman"],
                boredom: 1.4,
                treat: ("BUGS", "food_bugs"),
                ..BASE
            },
            Species::Slime => &SpeciesInfo {
                name: "Slime",
                sprite: "slime",
                weight: 21,
                blurb: "Stays squeaky clean",
                names: &["Gloop", "Blorb", "Jiggle", "Oozy", "Squish", "Plip"],
                forms: ["Royal Slime", "Sludge", "Bouncy Slime"],
                hunger: 0.9,
                dirt: 0.5,
                tire: 0.9,
                treat: ("JELLY", "food_jelly"),
                ..BASE
            },
            Species::Kobold => &SpeciesInfo {
                name: "Kobold",
                sprite: "kobold",
                weight: 14,
                blurb: "Hyper but tires out",
                names: &["Yip", "Skree", "Kip", "Tazzle", "Rikket", "Mik"],
                forms: ["Dragonkin", "Tunnel Rat", "Kobold Trickster"],
                hunger: 1.1,
                boredom: 0.8,
                dirt: 1.1,
                tire: 1.4,
                treat: ("EGG", "food_egg"),
                ..BASE
            },
            Species::Orc => &SpeciesInfo {
                name: "Orc",
                sprite: "orc",
                weight: 9,
                blurb: "Tough but always hungry",
                names: &["Grukk", "Mog", "Thrak", "Uzga", "Borg", "Durz"],
                forms: ["Orc Warlord", "Orc Brute", "Orc Berserker"],
                hunger: 1.4,
                boredom: 0.9,
                dirt: 1.2,
                tire: 0.8,
                regen: 1.3,
                treat: ("ROAST", "food_roast"),
                ..BASE
            },
            Species::Skeleton => &SpeciesInfo {
                name: "Skeleton",
                sprite: "skeleton",
                weight: 9,
                blurb: "Never eats, gets dusty",
                names: &["Rattle", "Bonz", "Clack", "Femur", "Skully", "Tibby"],
                forms: ["Skeleton Knight", "Ghoul", "Dancing Bones"],
                dirt: 2.0,
                eats: false,
                treat: ("MILK", "food_milk"),
                ..BASE
            },
            Species::Imp => &SpeciesInfo {
                name: "Imp",
                sprite: "imp",
                weight: 9,
                blurb: "Knocks things over",
                names: &["Pyx", "Nib", "Smudge", "Cinder", "Fizz", "Tik"],
                forms: ["Imp Lord", "Wretch", "Jester Imp"],
                boredom: 1.2,
                pranks: true,
                treat: ("CHILI", "food_chili"),
                ..BASE
            },
            Species::Myconid => &SpeciesInfo {
                name: "Myconid",
                sprite: "myconid",
                weight: 7,
                blurb: "Grows faster in the dark",
                names: &["Spore", "Morel", "Puff", "Truffle", "Chanty", "Shroom"],
                forms: ["Myconid Sage", "Blight Cap", "Puffball"],
                hunger: 0.8,
                night_growth: true,
                treat: ("MOSS", "food_moss"),
                ..BASE
            },
            Species::Troll => &SpeciesInfo {
                name: "Troll",
                sprite: "troll",
                weight: 6,
                blurb: "Heals fast, eats lots",
                names: &["Bonk", "Ugg", "Moss", "Lunk", "Krag", "Gronk"],
                forms: ["Mountain Troll", "Bog Troll", "Forest Troll"],
                hunger: 1.3,
                boredom: 0.8,
                dirt: 1.3,
                regen: 2.0,
                treat: ("ROCK", "food_rock"),
                ..BASE
            },
            Species::Mimic => &SpeciesInfo {
                name: "Mimic",
                sprite: "mimic",
                weight: 3,
                blurb: "Pretends to be a chest",
                names: &["Chompy", "Lid", "Hinge", "Loot", "Snapper", "Coffer"],
                forms: ["Treasure Mimic", "Rusty Mimic", "Gift Mimic"],
                hunger: 0.7,
                boredom: 1.2,
                tire: 0.7,
                stationary: true,
                treat: ("COIN", "food_coin"),
                ..BASE
            },
            Species::Dragon => &SpeciesInfo {
                name: "Baby Dragon",
                sprite: "dragon",
                weight: 1,
                blurb: "Huge appetite, never sick",
                names: &["Ember", "Scorch", "Azure", "Talon", "Vyrm", "Cinder"],
                forms: ["Gold Dragon", "Shadow Dragon", "Sky Dragon"],
                hunger: 1.6,
                boredom: 1.3,
                regen: 1.5,
                never_sick: true,
                treat: ("GEM", "food_gem"),
                ..BASE
            },
        }
    }

    pub fn rarity(self) -> &'static str {
        match self.info().weight {
            w if w >= 15 => "Common",
            w if w >= 8 => "Uncommon",
            w if w >= 4 => "Rare",
            w if w >= 2 => "Very rare",
            _ => "Legendary",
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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stage {
    Baby,
    Teen,
    Adult,
    Elder,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Baby => "Baby",
            Stage::Teen => "Teen",
            Stage::Adult => "Adult",
            Stage::Elder => "Elder",
        }
    }
}

/// The adult form a pet evolves into, decided by how it was raised.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Form {
    /// Well cared for.
    Good,
    /// Left hungry, dirty, sick or sad too often.
    Neglected,
    /// Played with a lot.
    Playful,
}

impl Form {
    pub const ALL: [Form; 3] = [Form::Good, Form::Neglected, Form::Playful];

    fn index(self) -> usize {
        self as usize
    }

    /// Suffix used for the form's look in `sprites.txt`, e.g. "goblin_good".
    pub fn key(self) -> &'static str {
        match self {
            Form::Good => "good",
            Form::Neglected => "neglected",
            Form::Playful => "playful",
        }
    }
}

/// Why a pet died.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeathCause {
    OldAge,
    Sickness,
    Starvation,
    Filth,
    Sadness,
}

impl DeathCause {
    pub const ALL: [DeathCause; 5] = [
        DeathCause::OldAge,
        DeathCause::Sickness,
        DeathCause::Starvation,
        DeathCause::Filth,
        DeathCause::Sadness,
    ];

    pub fn describe(self) -> &'static str {
        match self {
            DeathCause::OldAge => "Old age",
            DeathCause::Sickness => "Sickness",
            DeathCause::Starvation => "Starvation",
            DeathCause::Filth => "Filth",
            DeathCause::Sadness => "Loneliness",
        }
    }
}

/// "Goblin" for a pet that hasn't evolved, otherwise the form's name.
pub fn title_of(species: Species, form: Option<Form>) -> &'static str {
    match form {
        Some(f) => species.info().forms[f.index()],
        None => species.info().name,
    }
}

/// A personality rolled at hatch time, on top of the species temperament.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trait {
    Glutton,
    Lazy,
    Playful,
    Neat,
}

impl Trait {
    pub const ALL: [Trait; 4] = [Trait::Glutton, Trait::Lazy, Trait::Playful, Trait::Neat];

    pub fn blurb(self) -> &'static str {
        match self {
            Trait::Glutton => "Glutton: always snacking",
            Trait::Lazy => "Lazy: loves a nap",
            Trait::Playful => "Playful: lives for games",
            Trait::Neat => "Neat: hates any mess",
        }
    }

    pub fn random() -> Trait {
        Trait::ALL[gen_range(0, Trait::ALL.len())]
    }
}

/// What the pet can be fed, from the Feed menu.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Food {
    /// Lots of Food.
    Meat,
    /// Less Food, but a little Health and hardly any weight.
    Fruit,
    /// Lots of Fun but little Food, and fattening. Too many in a row give a
    /// tummy ache.
    Sweets,
    /// The species' favourite, `SpeciesInfo::treat`.
    Treat,
}

/// What a food does: points of Food, Fun, Health and weight.
struct Nutrition {
    food: f32,
    fun: f32,
    health: f32,
    weight: f32,
}

impl Food {
    pub const ALL: [Food; 4] = [Food::Meat, Food::Fruit, Food::Sweets, Food::Treat];

    /// Button label.
    pub fn label(self, species: Species) -> &'static str {
        match self {
            Food::Meat => "MEAT",
            Food::Fruit => "FRUIT",
            Food::Sweets => "SWEET",
            Food::Treat => species.info().treat.0,
        }
    }

    /// Sprite for the button and for the food being eaten.
    pub fn sprite(self, species: Species) -> &'static str {
        match self {
            Food::Meat => "meat",
            Food::Fruit => "food_fruit",
            Food::Sweets => "food_sweets",
            Food::Treat => species.info().treat.1,
        }
    }

    fn nutrition(self) -> Nutrition {
        match self {
            Food::Meat => Nutrition { food: 35.0, fun: 3.0, health: 0.0, weight: 3.5 },
            Food::Fruit => Nutrition { food: 20.0, fun: 2.0, health: 5.0, weight: 1.0 },
            Food::Sweets => Nutrition { food: 10.0, fun: 20.0, health: 0.0, weight: 6.0 },
            Food::Treat => Nutrition { food: 25.0, fun: 12.0, health: 0.0, weight: 2.5 },
        }
    }
}

/// Things that happened during a tick, for the UI to announce.
#[derive(Debug, PartialEq)]
pub enum Event {
    Hatched,
    BecameTeen,
    Evolved,
    BecameElder,
    Pooped,
    Prank,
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
    /// Random identifier, so the graveyard records each pet once.
    pub id: u64,
    pub phase: Phase,
    pub species: Species,
    pub name: String,
    pub egg_left: f32,
    /// Real time alive, in seconds.
    pub age: f64,
    /// Progress toward the next life stage, in seconds. Usually equal to age,
    /// but some species grow faster in some conditions.
    pub growth: f64,
    /// Age at which this pet dies of old age.
    pub lifespan: f64,
    pub shiny: bool,
    pub personality: Option<Trait>,
    /// Adult form, chosen when the pet grows up.
    pub form: Option<Form>,
    /// Seconds spent neglected while growing up (decides the form).
    pub neglect: f64,
    /// Times played with while growing up (decides the form).
    pub plays: u32,
    pub hunger: f32,
    pub happy: f32,
    pub energy: f32,
    pub hygiene: f32,
    pub health: f32,
    pub sick: bool,
    pub poops: u8,
    /// Things an imp has knocked over.
    pub messes: u8,
    /// Seconds until the next poop, if one is on the way.
    pub poop_in: Option<f32>,
    /// Extra weight from eating, 0 (lean) to 100. See `CHUBBY`.
    pub weight: f32,
    /// Sweets eaten recently, wearing off over time. See `SUGAR_LIMIT`.
    pub sugar: f32,
    pub asleep: bool,
    /// Whether it's currently night-time. Set from the clock before each
    /// tick rather than saved.
    #[serde(skip)]
    pub night: bool,
    /// The season and weather, also set from the clock.
    #[serde(skip)]
    pub season: Season,
    #[serde(skip)]
    pub weather: Weather,
    /// Whether the background is indoors, halving the weather's effects.
    #[serde(skip)]
    pub sheltered: bool,
    /// The game speed setting, set from the journal.
    #[serde(skip)]
    pub speed: Speed,
    /// True while catching up on time the game was closed; slows decay.
    #[serde(skip)]
    pub offline: bool,
    /// Game-time seconds since the last care mistake (sickness or a need
    /// running dry). Used by achievements.
    pub clean_streak: f64,
    /// Why the pet died, once it has.
    pub death: Option<DeathCause>,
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

/// How fast the game runs. Chosen with the T key and kept in the journal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speed {
    /// Needs drain at half speed.
    Relaxed,
    #[default]
    Normal,
    /// Needs drain twice as fast.
    Hardcore,
    /// Everything, including the clock, runs ten times as fast. For testing.
    Debug,
}

impl Speed {
    pub fn name(self) -> &'static str {
        match self {
            Speed::Relaxed => "Relaxed",
            Speed::Normal => "Normal",
            Speed::Hardcore => "Hardcore",
            Speed::Debug => "Debug 10x",
        }
    }

    pub fn next(self) -> Speed {
        match self {
            Speed::Relaxed => Speed::Normal,
            Speed::Normal => Speed::Hardcore,
            Speed::Hardcore => Speed::Debug,
            Speed::Debug => Speed::Relaxed,
        }
    }

    /// How fast the needs meters drain, relative to Normal.
    pub fn decay(self) -> f32 {
        match self {
            Speed::Relaxed => 0.5,
            Speed::Hardcore => 2.0,
            Speed::Normal | Speed::Debug => 1.0,
        }
    }

    /// How many seconds of game time pass per real second.
    pub fn time_scale(self) -> u32 {
        if self == Speed::Debug { 10 } else { 1 }
    }
}

/// The four quarters of every real-world hour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeOfDay {
    Morning,
    Midday,
    Dusk,
    Night,
}

/// By day, a pet with less Energy than this takes a nap...
pub const NAP_BELOW: f32 = 20.0;
/// ...and wakes once it's back above this.
pub const NAP_UNTIL: f32 = 60.0;

/// Length of one time-of-day period, in seconds.
pub const PERIOD_SECS: u64 = 15 * 60;

impl TimeOfDay {
    /// Which quarter of the hour a Unix timestamp falls in: minutes 0-14 are
    /// morning, 15-29 midday, 30-44 dusk and 45-59 night. The minute within an
    /// hour is the same in almost every time zone, so UTC is fine here.
    pub fn at(secs: u64) -> TimeOfDay {
        match (secs % 3600) / PERIOD_SECS {
            0 => TimeOfDay::Morning,
            1 => TimeOfDay::Midday,
            2 => TimeOfDay::Dusk,
            _ => TimeOfDay::Night,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            TimeOfDay::Morning => "Morning",
            TimeOfDay::Midday => "Midday",
            TimeOfDay::Dusk => "Dusk",
            TimeOfDay::Night => "Night",
        }
    }
}

fn bump(v: &mut f32, by: f32) {
    *v = (*v + by).clamp(0.0, 100.0);
}

/// "BUGS" -> "Bugs".
fn capitalise(s: &str) -> String {
    let lower = s.to_lowercase();
    let mut c = lower.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

impl Pet {
    pub fn new_egg() -> Pet {
        Pet {
            version: crate::save::SAVE_VERSION,
            id: ((gen_range(0u32, u32::MAX) as u64) << 32) | gen_range(0u32, u32::MAX) as u64,
            phase: Phase::Egg,
            species: Species::Goblin,
            name: String::new(),
            egg_left: EGG_TIME,
            age: 0.0,
            growth: 0.0,
            lifespan: gen_range(LIFESPAN.0, LIFESPAN.1),
            shiny: false,
            personality: None,
            form: None,
            neglect: 0.0,
            plays: 0,
            hunger: 70.0,
            happy: 70.0,
            energy: 80.0,
            hygiene: 100.0,
            health: 100.0,
            sick: false,
            poops: 0,
            messes: 0,
            poop_in: None,
            weight: 0.0,
            sugar: 0.0,
            asleep: false,
            night: false,
            season: Season::Spring,
            weather: Weather::Clear,
            sheltered: false,
            speed: Speed::Normal,
            offline: false,
            clean_streak: 0.0,
            death: None,
            saved_at: now_secs(),
        }
    }

    pub fn info(&self) -> &'static SpeciesInfo {
        self.species.info()
    }

    pub fn stage(&self) -> Stage {
        if self.form.is_none() {
            if self.growth >= TEEN_GROWTH { Stage::Teen } else { Stage::Baby }
        } else if self.age >= ELDER_AGE {
            Stage::Elder
        } else {
            Stage::Adult
        }
    }

    /// "Goblin" while growing up, then the form's name, e.g. "Goblin Chieftain".
    pub fn title(&self) -> &'static str {
        title_of(self.species, self.form)
    }

    /// Look key in `sprites.txt` for the current form, e.g. "goblin_good".
    pub fn look_key(&self) -> Option<String> {
        self.form.map(|f| format!("{}_{}", self.info().sprite, f.key()))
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
        self.growth = 0.0;
        self.shiny = gen_range(0, SHINY_ODDS) == 0;
        self.personality = Some(Trait::random());
        if !self.info().eats {
            self.hunger = 100.0;
        }
    }

    /// Update the time of day, season and weather for a Unix time.
    pub fn set_clock(&mut self, secs: u64) {
        self.night = TimeOfDay::at(secs) == TimeOfDay::Night;
        self.season = Season::at(secs);
        self.weather = Weather::at(secs);
    }

    fn has(&self, t: Trait) -> bool {
        self.personality == Some(t)
    }

    pub fn chubby(&self) -> bool {
        self.weight >= CHUBBY
    }

    /// Choose the adult form from how the pet was raised.
    fn choose_form(&self) -> Form {
        if self.neglect / self.growth.max(1.0) > NEGLECT_LIMIT {
            Form::Neglected
        } else if self.plays >= PLAYFUL_PLAYS {
            Form::Playful
        } else {
            Form::Good
        }
    }

    fn tick_alive(&mut self, dt: f32, events: &mut Vec<Event>) {
        let sp = self.info();
        let before = self.stage();

        // Growth and aging.
        self.age += dt as f64;
        let growth_rate = if sp.night_growth && self.night { 2.0 } else { 1.0 };
        self.growth += dt as f64 * growth_rate;
        if self.form.is_none() {
            let neglected = self.hunger < 25.0
                || self.happy < 25.0
                || self.hygiene < 25.0
                || self.sick
                || self.chubby()
                || self.poops + self.messes >= 2;
            if neglected {
                self.neglect += dt as f64;
            }
            if self.growth >= ADULT_GROWTH {
                self.form = Some(self.choose_form());
                events.push(Event::Evolved);
            }
        }
        match (before, self.stage()) {
            (Stage::Baby, Stage::Teen) => events.push(Event::BecameTeen),
            (Stage::Adult, Stage::Elder) => events.push(Event::BecameElder),
            _ => {}
        }
        let elder = self.stage() == Stage::Elder;

        // Multipliers from personality and old age.
        let mut hunger_mul = sp.hunger;
        let mut boredom_mul = sp.boredom;
        let mut dirt_mul = sp.dirt;
        let mut tire_mul = sp.tire;
        match self.personality {
            Some(Trait::Glutton) => hunger_mul *= 1.3,
            Some(Trait::Lazy) => {
                tire_mul *= 1.3;
                boredom_mul *= 0.8;
            }
            Some(Trait::Playful) => boredom_mul *= 1.3,
            Some(Trait::Neat) => dirt_mul *= 0.7,
            None => {}
        }
        if elder {
            tire_mul *= 1.5;
            boredom_mul *= 0.8;
        }
        if self.chubby() {
            tire_mul *= 1.3;
        }

        // Season and weather. A sheltered pet feels only half of each effect.
        let exposure = if self.sheltered { 0.5 } else { 1.0 };
        let feel = |mul: f32| 1.0 + (mul - 1.0) * exposure;
        if self.season == Season::Winter {
            hunger_mul *= feel(1.2); // eating to keep warm
        }
        let slime = self.species == Species::Slime;
        let mut rain_joy = 0.0;
        if self.weather.wet() {
            if slime {
                // Slimes love the rain.
                boredom_mul *= feel(0.0);
                rain_joy = 100.0 / 1800.0 * exposure;
            } else {
                dirt_mul *= feel(1.3); // muddy
            }
        }
        if self.weather == Weather::Storm && !slime && !self.asleep {
            boredom_mul *= feel(1.5); // scared of thunder
        }
        if self.weather == Weather::Snow {
            // Cold weather is tiring; kobolds shiver the most.
            tire_mul *= feel(if self.species == Species::Kobold { 1.6 } else { 1.3 });
        }

        // Game speed, slowed right down for time spent with the game closed.
        let pace = if self.offline { OFFLINE_PACE } else { 1.0 };
        let decay = self.speed.decay() * pace;
        hunger_mul *= decay;
        boredom_mul *= decay;
        dirt_mul *= decay;
        tire_mul *= decay;

        // Rates are "points per second"; 100 / N empties a full bar in N seconds.
        let sleepy = if self.asleep { 0.4 } else { 1.0 };
        if sp.eats {
            // Using up Food burns off weight.
            let used = (dt * 100.0 / 4800.0 * hunger_mul * sleepy).min(self.hunger);
            self.hunger -= used;
            self.weight = (self.weight - used * BURN_PER_FOOD).max(0.0);
        } else {
            self.hunger = 100.0;
        }
        self.happy -= dt * 100.0 / 3000.0 * boredom_mul * if self.asleep { 0.3 } else { 1.0 };
        self.happy += dt * rain_joy;
        if self.asleep {
            self.energy += dt * 100.0 / 600.0;
        } else {
            self.energy -= dt * 100.0 / 7200.0 * tire_mul;
        }
        let mess = (self.poops + self.messes) as f32;
        self.hygiene -= dt * 100.0 / 4800.0 * dirt_mul + dt * mess * 100.0 / 1500.0 * decay;
        if self.has(Trait::Neat) {
            self.happy -= dt * mess * 100.0 / 1800.0 * decay;
        }

        self.sugar = (self.sugar - dt * pace / SUGAR_WEAR_OFF).max(0.0);

        if let Some(t) = self.poop_in.as_mut() {
            *t -= dt * pace;
            if *t <= 0.0 {
                self.poop_in = None;
                self.poops = (self.poops + 1).min(4);
                events.push(Event::Pooped);
            }
        }

        // Imps get up to mischief, but only with an audience.
        if !self.offline && self.can_prank() && gen_range(0.0, 1.0) < dt / 240.0 {
            self.prank();
            events.push(Event::Prank);
        }

        // Neglect can make the pet sick.
        if !self.sick
            && !sp.never_sick
            && (self.hygiene < 25.0 || self.poops + self.messes >= 3 || self.hunger <= 0.0 || self.chubby())
            && gen_range(0.0, 1.0) < dt * pace / 240.0
        {
            self.sick = true;
            events.push(Event::GotSick);
        }

        // Health drains for each serious problem, otherwise slowly recovers.
        let problems = [self.sick, self.hunger <= 0.0, self.hygiene <= 0.0, self.happy <= 0.0]
            .iter()
            .filter(|&&p| p)
            .count() as f32;
        if problems > 0.0 {
            self.health -= dt * problems * 100.0 / 1800.0 * decay;
        } else {
            self.health += dt * 100.0 / 1200.0 * sp.regen;
        }

        // Sleep cycle. Pets go to bed when night falls and sleep until
        // morning. By day, a pet only sleeps while it's tired: it naps when
        // Energy runs low and wakes once it has recovered. That also wakes a
        // pet found asleep by day for any other reason, such as an old save
        // or the clock jumping back after Debug speed.
        if !self.asleep && (self.night || self.energy < NAP_BELOW) {
            self.asleep = true;
            events.push(Event::FellAsleep);
        } else if self.asleep && !self.night && self.energy >= NAP_UNTIL {
            self.asleep = false;
            events.push(Event::WokeUp);
        }

        if self.sick || (sp.eats && self.hunger <= 0.0) || self.hygiene <= 0.0 || self.happy <= 0.0 {
            self.clean_streak = 0.0;
        } else {
            self.clean_streak += dt as f64;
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

        if self.health <= 0.0 || self.age >= self.lifespan {
            self.death = Some(if self.health > 0.0 {
                DeathCause::OldAge
            } else if self.sick {
                DeathCause::Sickness
            } else if self.hunger <= 0.0 {
                DeathCause::Starvation
            } else if self.hygiene <= 0.0 {
                DeathCause::Filth
            } else {
                DeathCause::Sadness
            });
            self.phase = Phase::Dead;
            self.asleep = false;
            events.push(Event::Died);
        }
    }

    fn can_prank(&self) -> bool {
        self.phase == Phase::Alive && self.info().pranks && !self.asleep && self.messes < 3
    }

    fn prank(&mut self) {
        self.messes += 1;
        bump(&mut self.hygiene, -8.0);
        bump(&mut self.happy, 4.0);
    }

    /// Roll for a prank waiting for the player as the game opens. Returns
    /// true if one happened.
    pub fn welcome_prank(&mut self) -> bool {
        if self.can_prank() && gen_range(0, WELCOME_PRANK_ODDS) == 0 {
            self.prank();
            true
        } else {
            false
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

    /// Feed the pet. Returns what it said and how it reacted.
    pub fn feed(&mut self, food: Food) -> (String, Reaction) {
        if let Err(e) = self.awake_check() {
            return e;
        }
        let treat = self.info().treat.0;
        if !self.info().eats {
            // Skeletons don't eat, but a drink of milk is good for the bones.
            if food != Food::Treat {
                return (format!("No stomach! Bones only like {}.", treat.to_lowercase()), Reaction::Refused);
            }
            bump(&mut self.happy, 15.0);
            bump(&mut self.health, 5.0);
            return ("Calcium! Strong bones!".into(), Reaction::Ate);
        }
        // There's always room for dessert.
        if self.hunger > 90.0 && food != Food::Sweets {
            return (format!("{} is full!", self.name), Reaction::Refused);
        }
        let n = food.nutrition();
        let glutton = self.has(Trait::Glutton);
        bump(&mut self.hunger, n.food + if glutton { 10.0 } else { 0.0 });
        bump(&mut self.happy, n.fun + if glutton { 3.0 } else { 0.0 });
        bump(&mut self.health, n.health);
        bump(&mut self.weight, n.weight + if glutton { 1.0 } else { 0.0 });
        if self.poop_in.is_none() {
            self.poop_in = Some(gen_range(90.0, 240.0));
        }
        let msg = match food {
            Food::Sweets => {
                let ache = self.sugar >= SUGAR_LIMIT && !self.info().never_sick;
                self.sugar += 1.0;
                if ache && !self.sick {
                    self.sick = true;
                    return ("Too many sweets! Tummy ache...".into(), Reaction::Ate);
                }
                if self.sugar >= SUGAR_LIMIT { "Sugar rush! That's enough sweets." } else { "Yum, sweets!" }.into()
            }
            Food::Treat => format!("{}! {}'s favourite!", capitalise(treat), self.name),
            Food::Fruit => "Crunch! Healthy.".into(),
            Food::Meat => "Nom nom nom!".into(),
        };
        (msg, Reaction::Ate)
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
        let fun = if self.has(Trait::Playful) { 35.0 } else { 25.0 };
        let cost = if self.has(Trait::Lazy) { 15.0 } else { 10.0 };
        bump(&mut self.happy, fun);
        bump(&mut self.energy, -cost);
        if self.info().eats {
            bump(&mut self.hunger, -5.0);
        }
        bump(&mut self.hygiene, -5.0);
        bump(&mut self.weight, -PLAY_BURN);
        if self.form.is_none() {
            self.plays += 1;
        }
        ("Wheee!".into(), Reaction::Played)
    }

    pub fn clean(&mut self) -> (String, Reaction) {
        if self.phase != Phase::Alive {
            return self.awake_check().unwrap_err();
        }
        self.poops = 0;
        self.messes = 0;
        self.hygiene = 100.0;
        ("Squeaky clean!".into(), Reaction::Cleaned)
    }

    pub fn medicine(&mut self) -> (String, Reaction) {
        if self.phase != Phase::Alive {
            return self.awake_check().unwrap_err();
        }
        if self.sick {
            self.sick = false;
            bump(&mut self.health, 20.0);
            ("Feeling better!".into(), Reaction::Cured)
        } else {
            bump(&mut self.happy, -10.0);
            self.clean_streak = 0.0;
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

    fn as_species(s: Species) -> Pet {
        let mut p = hatched();
        p.species = s;
        p.personality = None;
        p.hunger = 70.0;
        p
    }

    /// Run for `secs` seconds, doing basic care every 5 minutes.
    fn raise(p: &mut Pet, secs: u32, play_every: Option<u32>) -> Vec<Event> {
        let mut ev = Vec::new();
        for s in 0..secs {
            p.tick(1.0, &mut ev);
            if s % 300 == 0 {
                p.asleep = false;
                p.energy = 100.0;
                p.feed(Food::Meat);
                p.clean();
                p.medicine();
                p.happy = 80.0;
            }
            if let Some(n) = play_every {
                if s % n == 0 {
                    p.energy = 100.0;
                    p.play();
                }
            }
        }
        ev
    }

    #[test]
    fn egg_hatches() {
        let p = hatched();
        assert_eq!(p.phase, Phase::Alive);
        assert!(p.info().names.contains(&p.name.as_str()));
        assert!(p.personality.is_some());
        assert_eq!(p.stage(), Stage::Baby);
    }

    #[test]
    fn species_weights_add_to_100() {
        let total: u32 = Species::ALL.iter().map(|s| s.info().weight).sum();
        assert_eq!(total, 100);
    }

    #[test]
    fn neglect_kills() {
        let mut p = as_species(Species::Goblin);
        let mut ev = Vec::new();
        for _ in 0..(6 * 3600) {
            p.tick(1.0, &mut ev);
        }
        assert_eq!(p.phase, Phase::Dead);
        assert!(matches!(p.death, Some(c) if c != DeathCause::OldAge));
        assert!(ev.contains(&Event::Died));
    }

    #[test]
    fn grows_through_stages() {
        let mut p = as_species(Species::Goblin);
        let ev = raise(&mut p, (TEEN_GROWTH + 1.0) as u32, None);
        assert_eq!(p.stage(), Stage::Teen);
        assert!(ev.contains(&Event::BecameTeen));
        let ev = raise(&mut p, (ADULT_GROWTH - TEEN_GROWTH) as u32, None);
        assert_eq!(p.stage(), Stage::Adult);
        assert!(ev.contains(&Event::Evolved));
        assert_eq!(p.phase, Phase::Alive);
    }

    #[test]
    fn good_care_gives_good_form() {
        let mut p = as_species(Species::Goblin);
        raise(&mut p, ADULT_GROWTH as u32 + 1, None);
        assert_eq!(p.form, Some(Form::Good));
        assert_eq!(p.title(), "Goblin Chieftain");
        assert_eq!(p.look_key().as_deref(), Some("goblin_good"));
    }

    #[test]
    fn lots_of_play_gives_playful_form() {
        let mut p = as_species(Species::Orc);
        raise(&mut p, ADULT_GROWTH as u32 + 1, Some(120));
        assert_eq!(p.form, Some(Form::Playful));
        assert_eq!(p.title(), "Orc Berserker");
    }

    #[test]
    fn neglect_gives_neglected_form() {
        let mut p = as_species(Species::Slime);
        p.health = 100.0;
        let mut ev = Vec::new();
        for _ in 0..(ADULT_GROWTH as u32 + 1) {
            p.hunger = 10.0; // always hungry, but kept alive
            p.health = 100.0;
            p.tick(1.0, &mut ev);
        }
        assert_eq!(p.form, Some(Form::Neglected));
        assert_eq!(p.title(), "Sludge");
    }

    #[test]
    fn myconid_grows_faster_at_night() {
        let mut p = as_species(Species::Myconid);
        p.night = true;
        p.energy = 100.0;
        let mut ev = Vec::new();
        p.tick(60.0, &mut ev);
        assert!((p.growth - 120.0).abs() < 1e-6);
        assert!((p.age - 60.0).abs() < 1e-6);
    }

    #[test]
    fn time_of_day_follows_quarters_of_the_hour() {
        let hour = 1_700_000_000 / 3600 * 3600;
        assert_eq!(TimeOfDay::at(hour), TimeOfDay::Morning);
        assert_eq!(TimeOfDay::at(hour + 14 * 60 + 59), TimeOfDay::Morning);
        assert_eq!(TimeOfDay::at(hour + 15 * 60), TimeOfDay::Midday);
        assert_eq!(TimeOfDay::at(hour + 30 * 60), TimeOfDay::Dusk);
        assert_eq!(TimeOfDay::at(hour + 45 * 60), TimeOfDay::Night);
        assert_eq!(TimeOfDay::at(hour + 3599), TimeOfDay::Night);
        assert_eq!(TimeOfDay::at(hour + 3600), TimeOfDay::Morning);
    }

    #[test]
    fn pets_sleep_through_the_night() {
        let mut ev = Vec::new();
        let mut p = as_species(Species::Orc);
        p.energy = 100.0;
        p.tick(1.0, &mut ev);
        assert!(!p.asleep, "awake by day");

        p.night = true;
        p.tick(1.0, &mut ev);
        assert!(p.asleep, "goes to bed when night falls, even when rested");
        for _ in 0..900 {
            p.tick(1.0, &mut ev);
        }
        assert!(p.asleep, "sleeps all night");
        assert_eq!(p.energy, 100.0);

        p.night = false;
        p.tick(1.0, &mut ev);
        assert!(!p.asleep, "wakes in the morning");
    }

    #[test]
    fn tired_pets_nap_by_day() {
        let mut ev = Vec::new();
        let mut p = as_species(Species::Orc);
        p.energy = NAP_BELOW - 1.0;
        p.tick(1.0, &mut ev);
        assert!(p.asleep, "naps when tired");
        p.tick(120.0, &mut ev);
        assert!(p.asleep, "keeps napping until rested");
        p.tick(180.0, &mut ev);
        p.tick(1.0, &mut ev);
        assert!(!p.asleep, "wakes once rested");
        assert!(p.energy >= NAP_UNTIL);
    }

    #[test]
    fn rested_pets_wake_up_by_day() {
        // E.g. an old save, or leaving Debug speed during a sped-up night.
        let mut ev = Vec::new();
        let mut p = as_species(Species::Troll);
        p.asleep = true;
        p.energy = 75.0;
        p.tick(1.0, &mut ev);
        assert!(!p.asleep);
        assert!(ev.contains(&Event::WokeUp));
    }

    #[test]
    fn sleeping_pets_can_still_be_treated() {
        let mut p = as_species(Species::Orc);
        p.asleep = true;
        p.sick = true;
        p.poops = 2;
        assert_eq!(p.medicine().1, Reaction::Cured);
        assert_eq!(p.clean().1, Reaction::Cleaned);
        assert_eq!(p.feed(Food::Meat).1, Reaction::Nothing);
    }

    #[test]
    fn slimes_love_rain() {
        let mut ev = Vec::new();
        let mut p = as_species(Species::Slime);
        p.happy = 50.0;
        p.energy = 100.0;
        p.weather = Weather::Rain;
        p.tick(60.0, &mut ev);
        assert!(p.happy > 50.0);

        let mut o = as_species(Species::Orc);
        o.happy = 50.0;
        o.energy = 100.0;
        o.weather = Weather::Rain;
        o.tick(60.0, &mut ev);
        assert!(o.happy < 50.0);
    }

    #[test]
    fn shelter_halves_weather_effects() {
        let mut ev = Vec::new();
        let drain = |sheltered: bool, weather: Weather| {
            let mut p = as_species(Species::Kobold);
            p.energy = 100.0;
            p.weather = weather;
            p.sheltered = sheltered;
            p.tick(60.0, &mut Vec::new());
            100.0 - p.energy
        };
        let clear = drain(false, Weather::Clear);
        assert!((drain(false, Weather::Snow) / clear - 1.6).abs() < 1e-3);
        assert!((drain(true, Weather::Snow) / clear - 1.3).abs() < 1e-3);
        assert!((drain(true, Weather::Clear) - clear).abs() < 1e-4);

        // Slimes still enjoy the rain indoors, just less.
        let mut out = as_species(Species::Slime);
        let mut inside = as_species(Species::Slime);
        for p in [&mut out, &mut inside] {
            p.happy = 50.0;
            p.energy = 100.0;
            p.weather = Weather::Rain;
        }
        inside.sheltered = true;
        out.tick(60.0, &mut ev);
        inside.tick(60.0, &mut ev);
        assert!(out.happy > inside.happy);
    }

    #[test]
    fn speed_scales_decay() {
        let hunger_after = |speed: Speed| {
            let mut p = as_species(Species::Orc);
            p.hunger = 100.0;
            p.energy = 100.0;
            p.speed = speed;
            p.tick(60.0, &mut Vec::new());
            100.0 - p.hunger
        };
        let normal = hunger_after(Speed::Normal);
        assert!((hunger_after(Speed::Relaxed) / normal - 0.5).abs() < 1e-3);
        assert!((hunger_after(Speed::Hardcore) / normal - 2.0).abs() < 1e-3);
        assert_eq!(Speed::Debug.time_scale(), 10);
    }

    #[test]
    fn cared_for_pet_survives_a_night_away() {
        for s in Species::ALL {
            let mut p = as_species(s);
            p.form = Some(Form::Good);
            p.growth = ADULT_GROWTH;
            for v in [&mut p.hunger, &mut p.happy, &mut p.energy, &mut p.hygiene] {
                *v = 60.0;
            }
            p.offline = true;
            let start = 1_700_000_000;
            for i in 0..MAX_OFFLINE {
                p.set_clock(start + i);
                p.tick(1.0, &mut Vec::new());
            }
            assert_eq!(p.phase, Phase::Alive, "{s:?} died offline: {:?}", p.death);
        }
    }

    #[test]
    fn kobolds_tire_in_snow() {
        let mut ev = Vec::new();
        let (mut a, mut b) = (as_species(Species::Kobold), as_species(Species::Kobold));
        a.energy = 100.0;
        b.energy = 100.0;
        b.weather = Weather::Snow;
        a.tick(60.0, &mut ev);
        b.tick(60.0, &mut ev);
        assert!(100.0 - b.energy > 1.5 * (100.0 - a.energy));
    }

    #[test]
    fn skeleton_never_eats() {
        let mut p = as_species(Species::Skeleton);
        assert_eq!(p.feed(Food::Meat).1, Reaction::Refused);
        let mut ev = Vec::new();
        for _ in 0..3600 {
            p.tick(1.0, &mut ev);
        }
        assert_eq!(p.hunger, 100.0);
        assert_eq!(p.poops, 0);
    }

    #[test]
    fn only_awake_imps_prank_on_opening() {
        let mut goblin = as_species(Species::Goblin);
        let mut sleepy = as_species(Species::Imp);
        sleepy.asleep = true;
        for _ in 0..200 {
            assert!(!goblin.welcome_prank());
            assert!(!sleepy.welcome_prank());
        }

        let mut imp = as_species(Species::Imp);
        let pranks = (0..200).filter(|_| imp.welcome_prank()).count();
        assert!(pranks > 0);
        assert_eq!(imp.messes, 3, "messes cap at 3");
    }

    #[test]
    fn imp_makes_messes() {
        let mut p = as_species(Species::Imp);
        let mut ev = Vec::new();
        for _ in 0..3600 {
            p.energy = 100.0;
            p.health = 100.0;
            p.tick(1.0, &mut ev);
        }
        assert!(ev.contains(&Event::Prank));
        assert!(p.messes > 0);
        p.clean();
        assert_eq!(p.messes, 0);
    }

    #[test]
    fn dragon_never_gets_sick() {
        let mut p = as_species(Species::Dragon);
        let mut ev = Vec::new();
        for _ in 0..7200 {
            p.hygiene = 0.0;
            p.health = 100.0;
            p.tick(1.0, &mut ev);
        }
        assert!(!p.sick);
    }

    #[test]
    fn elders_die_of_old_age() {
        let mut p = as_species(Species::Troll);
        p.form = Some(Form::Good);
        p.age = ELDER_AGE - 1.0;
        let mut ev = Vec::new();
        p.tick(2.0, &mut ev);
        assert_eq!(p.stage(), Stage::Elder);
        assert!(ev.contains(&Event::BecameElder));
        p.age = p.lifespan - 1.0;
        p.tick(2.0, &mut ev);
        assert_eq!(p.phase, Phase::Dead);
        assert_eq!(p.death, Some(DeathCause::OldAge));
    }

    #[test]
    fn traits_change_care() {
        let mut p = as_species(Species::Goblin);
        p.personality = Some(Trait::Glutton);
        p.hunger = 50.0;
        p.feed(Food::Meat);
        assert_eq!(p.hunger, 95.0);

        let mut p = as_species(Species::Goblin);
        p.personality = Some(Trait::Playful);
        p.happy = 50.0;
        p.play();
        assert_eq!(p.happy, 85.0);
    }

    #[test]
    fn full_pet_refuses_food() {
        let mut p = as_species(Species::Goblin);
        p.hunger = 95.0;
        assert_eq!(p.feed(Food::Meat).1, Reaction::Refused);
    }

    #[test]
    fn foods_differ() {
        let fed = |food| {
            let mut p = as_species(Species::Goblin);
            p.hunger = 40.0;
            p.happy = 40.0;
            p.health = 50.0;
            assert_eq!(p.feed(food).1, Reaction::Ate);
            p
        };
        let (meat, fruit, sweets, treat) = (fed(Food::Meat), fed(Food::Fruit), fed(Food::Sweets), fed(Food::Treat));
        assert!(meat.hunger > treat.hunger && treat.hunger > fruit.hunger && fruit.hunger > sweets.hunger);
        assert!(sweets.happy > treat.happy && treat.happy > meat.happy);
        assert!(fruit.health > meat.health);
        assert!(sweets.weight > meat.weight && meat.weight > fruit.weight);
    }

    #[test]
    fn always_room_for_dessert() {
        let mut p = as_species(Species::Goblin);
        p.hunger = 95.0;
        assert_eq!(p.feed(Food::Fruit).1, Reaction::Refused);
        assert_eq!(p.feed(Food::Sweets).1, Reaction::Ate);
    }

    #[test]
    fn too_many_sweets_give_a_tummy_ache() {
        let mut p = as_species(Species::Goblin);
        p.feed(Food::Sweets);
        p.feed(Food::Sweets);
        assert!(!p.sick);
        p.feed(Food::Sweets);
        assert!(p.sick, "third sweet in a row");

        // Spaced out, they're fine.
        let mut p = as_species(Species::Goblin);
        let mut ev = Vec::new();
        for _ in 0..5 {
            p.feed(Food::Sweets);
            p.tick(SUGAR_WEAR_OFF, &mut ev);
            p.asleep = false;
            p.clean();
        }
        assert!(!p.sick);

        // Dragons never get sick, even from sweets.
        let mut d = as_species(Species::Dragon);
        for _ in 0..4 {
            d.feed(Food::Sweets);
        }
        assert!(!d.sick);
    }

    #[test]
    fn skeletons_only_drink_milk() {
        let mut p = as_species(Species::Skeleton);
        p.happy = 50.0;
        assert_eq!(p.feed(Food::Meat).1, Reaction::Refused);
        assert_eq!(p.feed(Food::Treat).1, Reaction::Ate);
        assert_eq!(p.happy, 65.0);
        assert_eq!(p.weight, 0.0);
        assert_eq!(p.poop_in, None);
    }

    #[test]
    fn weight_burns_off_as_food_is_used() {
        let mut p = as_species(Species::Goblin);
        p.weight = CHUBBY + 1.0;
        assert!(p.chubby());
        let mut ev = Vec::new();
        for _ in 0..600 {
            p.tick(1.0, &mut ev);
        }
        assert!(p.weight < CHUBBY + 1.0);
        p.energy = 100.0;
        p.asleep = false;
        p.sick = false; // likely, from being chubby
        let before = p.weight;
        p.play();
        assert_eq!(p.weight, before - PLAY_BURN);
    }

    #[test]
    fn meals_keep_weight_steady_but_sweets_fatten() {
        // A few hours of meals whenever there's room, plus a sweet every
        // `sweets` seconds if given.
        let diet = |food, sweets: Option<u32>| {
            let mut p = as_species(Species::Goblin);
            let mut ev = Vec::new();
            for s in 1..=(4 * 3600) {
                p.tick(1.0, &mut ev);
                p.asleep = false;
                p.sick = false;
                p.clean();
                p.happy = 80.0;
                if s % 60 == 0 && p.hunger < 60.0 {
                    p.feed(food);
                }
                if sweets.is_some_and(|n| s % n == 0) {
                    p.feed(Food::Sweets);
                }
            }
            assert_eq!(p.phase, Phase::Alive);
            p
        };
        for food in [Food::Meat, Food::Fruit, Food::Treat] {
            let p = diet(food, None);
            assert!(p.weight < 10.0, "{food:?}: {}", p.weight);
        }
        let p = diet(Food::Meat, Some(600));
        assert!(p.chubby(), "a sweet every 10 minutes: {}", p.weight);
    }

    #[test]
    fn every_species_has_a_treat() {
        for s in Species::ALL {
            let (label, sprite) = s.info().treat;
            assert!(label != "TREAT" && sprite.starts_with("food_"), "{s:?}");
        }
    }
}
