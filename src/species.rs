//! Species data, read from `assets/species.txt` (see the top of that file for
//! the format) and, for mods, from `mods/species.txt` in the data folder.
//!
//! A `Species` is a small handle into the loaded list. Saves store its id
//! ("Goblin"), so the list can grow and reorder freely.

use crate::art::Art;
use crate::pet::Form;
use crate::shop::{Egg, EggKind};
use crate::training::Stat;
use crate::weather::Weather;
use macroquad::rand::gen_range;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeSet;
use std::fmt;
use std::sync::OnceLock;

const BUILTIN: &str = include_str!("../assets/species.txt");

/// Scenery kinds a species' `scene` can name; drawn by `scenery.rs`.
pub const SCENE_KINDS: [&str; 14] = [
    "meadow", "cave", "swamp", "mine", "war_camp", "crypt", "inferno", "grove", "bridge", "vault",
    "peak", "ruin", "quarry", "cliff",
];

/// A lifetime care count kept in the journal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tally {
    Fed,
    Played,
    Cured,
    Cleaned,
    Trained,
}

/// What a species needs before it can hatch. Once met, an unlock is kept
/// for good (except `Weather`, which is checked at every hatch).
#[derive(Clone, Debug, PartialEq)]
pub enum Unlock {
    /// At least this many monsters in the graveyard.
    Graves(usize),
    /// At least this many different species hatched.
    Species(usize),
    /// At least this many forms reached, counted as the bestiary counts them.
    Forms(usize),
    /// At least this many achievements earned.
    Achievements(usize),
    /// A lifetime care count of at least this much.
    Tally(Tally, u32),
    /// Any pet has grown into this adult form.
    Form(Form),
    /// A pet of this species (by id) has mastered this stat.
    Mastery(String, Stat),
    /// An egg has hatched at night.
    NightHatch,
    /// Only hatches in this weather.
    Weather(Weather),
    /// Sold in the shop, as an item with this name and price.
    Bought { price: u32, name: String },
}

impl Unlock {
    /// How to unlock it, for the bestiary: "bury 5 monsters".
    pub fn hint(&self) -> String {
        match self {
            Unlock::Graves(1) => "bury a monster".into(),
            Unlock::Graves(n) => format!("bury {n} monsters"),
            Unlock::Species(n) => format!("hatch {n} kinds of monster"),
            Unlock::Forms(n) => format!("reach {n} forms"),
            Unlock::Achievements(n) => format!("earn {n} achievements"),
            Unlock::Tally(tally, n) => match tally {
                Tally::Fed => format!("feed your pets {n} times"),
                Tally::Played => format!("play with your pets {n} times"),
                Tally::Cured => format!("cure {n} sicknesses"),
                Tally::Cleaned => format!("clean up {n} messes"),
                Tally::Trained => format!("finish {n} training drills"),
            },
            Unlock::Form(f) => match f {
                Form::Neglected => "raise a neglected adult".into(),
                Form::Playful => "raise a playful adult".into(),
                Form::Common | Form::Good => "raise a pet to adulthood".into(),
            },
            Unlock::Mastery(id, stat) => match Species::find(id).and_then(|s| s.info().masters.as_ref()) {
                Some(names) => format!("raise a {}", names[*stat as usize]),
                None => format!("master a {id}'s {}", stat.key()),
            },
            Unlock::NightHatch => "hatch an egg at night".into(),
            Unlock::Weather(w) => format!(
                "hatch an egg {}",
                match w {
                    Weather::Clear => "on a clear day",
                    Weather::Cloudy => "on a cloudy day",
                    Weather::Rain => "in the rain",
                    Weather::Storm => "in a storm",
                    Weather::Snow => "in the snow",
                }
            ),
            Unlock::Bought { .. } => "sold in the shop".into(),
        }
    }

    fn parse(value: &str) -> Result<Unlock, String> {
        let toks: Vec<&str> = value.split_whitespace().collect();
        let count = |n: &str| n.parse::<u32>().map_err(|_| "expected a whole number".to_string());
        let tally = |t, n: &str| count(n).map(|n| Unlock::Tally(t, n));
        match toks.as_slice() {
            ["graves", n] => count(n).map(|n| Unlock::Graves(n as usize)),
            ["species", n] => count(n).map(|n| Unlock::Species(n as usize)),
            ["forms", n] => count(n).map(|n| Unlock::Forms(n as usize)),
            ["achievements", n] => count(n).map(|n| Unlock::Achievements(n as usize)),
            ["fed", n] => tally(Tally::Fed, n),
            ["played", n] => tally(Tally::Played, n),
            ["cured", n] => tally(Tally::Cured, n),
            ["cleaned", n] => tally(Tally::Cleaned, n),
            ["trained", n] => tally(Tally::Trained, n),
            ["form", f] => match *f {
                "common" => Ok(Unlock::Form(Form::Common)),
                "neglected" => Ok(Unlock::Form(Form::Neglected)),
                "playful" => Ok(Unlock::Form(Form::Playful)),
                other => Err(format!("unknown form '{other}'")),
            },
            ["mastery", id, stat] => {
                let stat = Stat::parse(stat).ok_or_else(|| format!("unknown stat '{stat}'"))?;
                Ok(Unlock::Mastery(id.to_string(), stat))
            }
            ["hatch", "night"] => Ok(Unlock::NightHatch),
            ["weather", w] => {
                let w = match *w {
                    "clear" => Weather::Clear,
                    "cloudy" => Weather::Cloudy,
                    "rain" => Weather::Rain,
                    "storm" => Weather::Storm,
                    "snow" => Weather::Snow,
                    other => return Err(format!("unknown weather '{other}'")),
                };
                Ok(Unlock::Weather(w))
            }
            ["bought", n, name @ ..] => {
                let price = count(n)?;
                let name = if name.is_empty() { "Mystery Egg".to_string() } else { name.join(" ") };
                Ok(Unlock::Bought { price, name })
            }
            _ => Err("unknown condition; see the top of species.txt".into()),
        }
    }
}

/// What to say when `fresh` species have just unlocked.
pub fn unlock_message(fresh: &[Species]) -> &'static str {
    if fresh.iter().any(|s| s.rarity() == "Legendary") {
        "Something legendary stirs..."
    } else if fresh.iter().any(|s| s.info().secret) {
        "Something stirs... a secret egg!"
    } else {
        "A new monster can hatch now!"
    }
}

/// Which species an egg can hatch into, worked out from the journal.
#[derive(Clone, Debug, Default)]
pub struct Nest {
    /// Species whose unlock has been earned.
    pub open: BTreeSet<Species>,
    /// Secret species that have never hatched. An egg that can hatch one of
    /// these always does, so a secret unlock is never left to chance. Other
    /// species just join the pool at their usual odds.
    pub new: Vec<Species>,
}

impl Nest {
    /// Whether `s` can hatch from an egg that hatches in `weather`.
    pub fn can_hatch(&self, s: Species, weather: Weather) -> bool {
        match &s.info().unlock {
            None => true,
            Some(Unlock::Weather(w)) => *w == weather,
            Some(_) => self.open.contains(&s),
        }
    }

    /// The species an egg of `kind` is certain to hatch into in `weather`,
    /// if any: a secret that has unlocked but never hatched. Only a Plain egg
    /// does this; a bought egg keeps to its own odds, and the secret waits.
    pub fn first(&self, weather: Weather, kind: EggKind) -> Option<Species> {
        if kind != EggKind::Plain {
            return None;
        }
        self.new.iter().copied().find(|&s| self.can_hatch(s, weather))
    }

    /// What an egg of `kind` can hatch into in `weather`, each with its
    /// weight scaled by the egg (in tenths, so it stays a whole number).
    /// Paid eggs leave secrets out; the Secret Egg hatches only secrets that
    /// have hatched before, whatever the weather; a Kindred Egg only its own.
    pub fn pool(&self, weather: Weather, kind: EggKind) -> Vec<(Species, u32)> {
        Species::all()
            .filter(|&s| match kind {
                EggKind::Plain => self.can_hatch(s, weather),
                EggKind::Kindred(k) => s == k,
                EggKind::Secret => s.info().secret && !self.new.contains(&s),
                _ => !s.info().secret && self.can_hatch(s, weather),
            })
            .map(|s| {
                let w = s.info().weight;
                // An egg for one species (or a few) still hatches them if a
                // mod gave them no weight.
                let w = if matches!(kind, EggKind::Kindred(_) | EggKind::Secret) { w.max(1) } else { w };
                (s, w * kind.factor(s))
            })
            .filter(|(_, w)| *w > 0)
            .collect()
    }

    /// The species for `egg`, hatching in `weather`.
    pub fn pick(&self, weather: Weather, egg: Egg) -> Species {
        if let Some(s) = self.first(weather, egg.kind) {
            return s;
        }
        pick_weighted(&self.pool(weather, egg.kind)).unwrap_or_else(|| Species::random_where(|s| self.can_hatch(s, weather)))
    }
}

/// One of `pool`, picked by weight; None if there's nothing to pick.
fn pick_weighted(pool: &[(Species, u32)]) -> Option<Species> {
    let total: u32 = pool.iter().map(|(_, w)| w).sum();
    if total == 0 {
        return None;
    }
    let mut roll = gen_range(0, total);
    for &(s, w) in pool {
        if roll < w {
            return Some(s);
        }
        roll -= w;
    }
    None
}

/// The background a species unlocks.
#[derive(Clone, Debug)]
pub struct SceneInfo {
    /// Which built-in scenery to draw, one of `SCENE_KINDS`.
    pub kind: String,
    pub name: String,
    /// Short label for the picker thumbnails.
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct SpeciesInfo {
    /// Stored in saves; never changes.
    pub id: String,
    pub name: String,
    /// Sprite, palette and anchor name in `sprites.txt`.
    pub sprite: String,
    /// Relative chance of hatching.
    pub weight: u32,
    pub blurb: String,
    pub names: Vec<String>,
    /// Adult form names, indexed by `Form`: good, neglected, playful, common.
    pub forms: [String; 4],
    /// Mastery form names, indexed by `Stat`: strength, speed, magic. A
    /// species without them never masters.
    pub masters: Option<[String; 3]>,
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
    /// Rain is fun rather than muddy, and thunder isn't scary.
    pub loves_rain: bool,
    /// Snow is extra tiring, and it shivers.
    pub feels_cold: bool,
    /// Stays in one spot, sometimes hiding as this sprite.
    pub disguise: Option<String>,
    /// Favourite food: the button label and its sprite in `sprites.txt`.
    pub treat: (String, String),
    pub scene: Option<SceneInfo>,
    /// Stats it trains faster.
    pub talents: Vec<Stat>,
    /// What it takes before it can hatch, if anything.
    pub unlock: Option<Unlock>,
    /// One of the extra, secret monsters: its first hatch is certain once
    /// unlocked, and its rarity shows as "Secret".
    pub secret: bool,
}

impl SpeciesInfo {
    /// Stays in one spot instead of wandering.
    pub fn stationary(&self) -> bool {
        self.disguise.is_some()
    }
}

/// Parse a species file. Errors name the line.
pub fn parse(src: &str) -> Result<Vec<SpeciesInfo>, String> {
    let mut out: Vec<SpeciesInfo> = Vec::new();
    let mut cur: Option<(usize, SpeciesInfo, Vec<&str>)> = None;

    fn finish(cur: Option<(usize, SpeciesInfo, Vec<&str>)>, out: &mut Vec<SpeciesInfo>) -> Result<(), String> {
        let Some((line, info, seen)) = cur else { return Ok(()) };
        for key in ["name", "weight", "blurb", "names", "forms", "treat"] {
            if !seen.contains(&key) {
                return Err(format!("line {line}: @{} has no {key}", info.id));
            }
        }
        let mut info = info;
        if info.forms[3].is_empty() {
            info.forms[3] = info.name.clone();
        }
        if out.iter().any(|s| s.id == info.id) {
            return Err(format!("line {line}: @{} is defined twice", info.id));
        }
        out.push(info);
        Ok(())
    }

    for (n, raw) in src.lines().enumerate() {
        let n = n + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(id) = line.strip_prefix('@') {
            finish(cur.take(), &mut out)?;
            let id = id.trim();
            if id.is_empty() || id.contains(char::is_whitespace) {
                return Err(format!("line {n}: bad species id '{id}'"));
            }
            cur = Some((n, blank(id), Vec::new()));
            continue;
        }
        let Some((_, info, seen)) = cur.as_mut() else {
            return Err(format!("line {n}: '{line}' comes before any @species"));
        };
        let (key, value) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let value = value.trim();
        let err = |what: &str| format!("line {n}: {key}: {what}");
        let num = |v: &str| v.parse::<f32>().ok().filter(|x| x.is_finite() && *x >= 0.0);
        match key {
            "name" => info.name = value.to_string(),
            "sprite" => info.sprite = value.to_string(),
            "blurb" => info.blurb = value.to_string(),
            "weight" => info.weight = value.parse().map_err(|_| err("expected a whole number"))?,
            "names" => {
                info.names = value.split_whitespace().map(str::to_string).collect();
                if info.names.is_empty() {
                    return Err(err("expected at least one name"));
                }
            }
            "forms" => {
                let parts: Vec<String> = value.split('|').map(|s| s.trim().to_string()).collect();
                let [good, neglected, playful]: [String; 3] =
                    parts.try_into().map_err(|_| err("expected three names split by |"))?;
                [info.forms[0], info.forms[1], info.forms[2]] = [good, neglected, playful];
            }
            "common" => info.forms[3] = value.to_string(),
            "masters" => {
                let parts: Vec<String> = value.split('|').map(|s| s.trim().to_string()).collect();
                info.masters = Some(parts.try_into().map_err(|_| err("expected three names split by |"))?);
            }
            "treat" => {
                let mut it = value.split_whitespace();
                match (it.next(), it.next(), it.next()) {
                    (Some(label), Some(sprite), None) => info.treat = (label.to_string(), sprite.to_string()),
                    _ => return Err(err("expected a label and a sprite")),
                }
            }
            "hunger" | "boredom" | "dirt" | "tire" | "regen" => {
                let x = num(value).ok_or_else(|| err("expected a number"))?;
                *match key {
                    "hunger" => &mut info.hunger,
                    "boredom" => &mut info.boredom,
                    "dirt" => &mut info.dirt,
                    "tire" => &mut info.tire,
                    _ => &mut info.regen,
                } = x;
            }
            "talent" => {
                info.talents = value
                    .split_whitespace()
                    .map(|t| Stat::parse(t).ok_or_else(|| err(&format!("unknown stat '{t}'"))))
                    .collect::<Result<_, _>>()?;
            }
            "disguise" => info.disguise = Some(value.to_string()),
            "unlock" => info.unlock = Some(Unlock::parse(value).map_err(|e| err(&e))?),
            "scene" => {
                let (kind, rest) = value.split_once(char::is_whitespace).ok_or_else(|| err("expected a kind and a name"))?;
                let (name, label) = rest.split_once('|').ok_or_else(|| err("expected 'name | label'"))?;
                if !SCENE_KINDS.contains(&kind) {
                    return Err(err(&format!("unknown scenery kind '{kind}'")));
                }
                info.scene = Some(SceneInfo {
                    kind: kind.to_string(),
                    name: name.trim().to_string(),
                    label: label.trim().to_string(),
                });
            }
            "flags" => {
                for flag in value.split_whitespace() {
                    match flag {
                        "never_eats" => info.eats = false,
                        "pranks" => info.pranks = true,
                        "night_growth" => info.night_growth = true,
                        "never_sick" => info.never_sick = true,
                        "loves_rain" => info.loves_rain = true,
                        "feels_cold" => info.feels_cold = true,
                        "secret" => info.secret = true,
                        other => return Err(err(&format!("unknown flag '{other}'"))),
                    }
                }
            }
            _ => return Err(format!("line {n}: unknown key '{key}'")),
        }
        seen.push(key);
    }
    finish(cur, &mut out)?;
    if out.is_empty() {
        return Err("no species".into());
    }
    Ok(out)
}

fn blank(id: &str) -> SpeciesInfo {
    SpeciesInfo {
        id: id.to_string(),
        name: String::new(),
        sprite: id.to_lowercase(),
        weight: 0,
        blurb: String::new(),
        names: Vec::new(),
        forms: Default::default(),
        masters: None,
        hunger: 1.0,
        boredom: 1.0,
        dirt: 1.0,
        tire: 1.0,
        regen: 1.0,
        eats: true,
        pranks: false,
        night_growth: false,
        never_sick: false,
        loves_rain: false,
        feels_cold: false,
        disguise: None,
        treat: (String::new(), String::new()),
        scene: None,
        talents: Vec::new(),
        unlock: None,
        secret: false,
    }
}

/// Why `info` can't be drawn with `art`, if it can't.
fn check_sprites(info: &SpeciesInfo, art: &Art) -> Result<(), String> {
    let sprites = [Some(&info.sprite), Some(&info.treat.1), info.disguise.as_ref()];
    match sprites.into_iter().flatten().find(|s| !art.has_sprite(s)) {
        Some(s) => Err(format!("@{}: no sprite '{s}' in sprites.txt", info.id)),
        None => Ok(()),
    }
}

/// Add the species of a mod file to `base`: a species with the id of one
/// already there replaces it, others go on the end. Species that can't be
/// drawn with `art` are left out, with a message.
fn merge(base: &mut Vec<SpeciesInfo>, extra: Vec<SpeciesInfo>, art: &Art) {
    for info in extra {
        if let Err(e) = check_sprites(&info, art) {
            eprintln!("rustpet: mods/species.txt: {e}; skipped");
            continue;
        }
        match base.iter_mut().find(|s| s.id == info.id) {
            Some(slot) => *slot = info,
            None => base.push(info),
        }
    }
}

static REGISTRY: OnceLock<Vec<SpeciesInfo>> = OnceLock::new();

fn builtin() -> Vec<SpeciesInfo> {
    parse(BUILTIN).unwrap_or_else(|e| panic!("assets/species.txt: {e}"))
}

fn registry() -> &'static [SpeciesInfo] {
    REGISTRY.get_or_init(builtin)
}

/// Load the species, with any from `mods/species.txt` in the data folder.
/// Call once at startup, before anything uses a `Species`; without it only the
/// built-in species exist.
pub fn install(art: &Art) {
    let mut list = builtin();
    let path = crate::platform::data_dir().join("mods/species.txt");
    if let Ok(src) = std::fs::read_to_string(&path) {
        match parse(&src) {
            Ok(extra) => merge(&mut list, extra, art),
            Err(e) => eprintln!("rustpet: {}: {e}; ignored", path.display()),
        }
    }
    if REGISTRY.set(list).is_err() {
        eprintln!("rustpet: species were used before they were loaded; mods ignored");
    }
}

/// A kind of monster: an index into the loaded species list.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Species(u16);

impl Species {
    /// The first species in the list, which always exists.
    pub const FIRST: Species = Species(0);

    /// Every species, in bestiary order.
    pub fn all() -> impl Iterator<Item = Species> + Clone {
        (0..registry().len()).map(|i| Species(i as u16))
    }

    pub fn count() -> usize {
        registry().len()
    }

    /// The species with this id, if it's loaded.
    pub fn find(id: &str) -> Option<Species> {
        registry().iter().position(|s| s.id == id).map(|i| Species(i as u16))
    }

    /// The species with this id, which must exist.
    #[cfg(test)]
    pub fn named(id: &str) -> Species {
        Species::find(id).unwrap_or_else(|| panic!("no species {id}"))
    }

    pub fn info(self) -> &'static SpeciesInfo {
        &registry()[self.0 as usize]
    }

    pub fn rarity(self) -> &'static str {
        if self.info().secret {
            return "Secret";
        }
        match self.info().weight {
            w if w >= 15 => "Common",
            w if w >= 8 => "Uncommon",
            w if w >= 4 => "Rare",
            w if w >= 2 => "Very rare",
            _ => "Legendary",
        }
    }

    /// A species picked by weight from those `ok` allows.
    pub fn random_where(ok: impl Fn(Species) -> bool) -> Species {
        let pool: Vec<(Species, u32)> = Species::all().filter(|&s| ok(s)).map(|s| (s, s.info().weight)).collect();
        pick_weighted(&pool).unwrap_or_default()
    }
}

impl fmt::Debug for Species {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.info().id)
    }
}

impl Serialize for Species {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.info().id)
    }
}

/// Start of the error for a species that isn't loaded (say, from a mod that
/// was removed), so the journal can skip those entries.
pub const UNKNOWN: &str = "unknown species";

impl<'de> Deserialize<'de> for Species {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Species, D::Error> {
        let id = String::deserialize(d)?;
        Species::find(&id).ok_or_else(|| serde::de::Error::custom(format!("{UNKNOWN} '{id}'")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_species_load() {
        let list = builtin();
        assert_eq!(list.len(), 13);
        let goblin = &list[0];
        assert_eq!((goblin.id.as_str(), goblin.name.as_str(), goblin.sprite.as_str()), ("Goblin", "Goblin", "goblin"));
        assert_eq!(goblin.boredom, 1.4);
        assert_eq!(goblin.forms[2], "Goblin Rascal");
        assert_eq!(goblin.forms[3], "Goblin Scrapper");
        assert_eq!(goblin.masters.as_ref().unwrap()[2], "Goblin Shaman");
        assert!(list.iter().all(|s| s.masters.is_some()), "every built-in species masters");
        let dragon = list.iter().find(|s| s.id == "Dragon").unwrap();
        assert_eq!(dragon.name, "Baby Dragon");
        assert!(dragon.never_sick && dragon.eats);
        assert_eq!(dragon.scene.as_ref().unwrap().name, "Dragon's Peak");
        let secret: Vec<_> = list.iter().filter(|s| s.secret).map(|s| (s.id.as_str(), s.unlock.clone())).collect();
        assert_eq!(
            secret,
            [
                ("Wraith", Some(Unlock::Graves(5))),
                ("Golem", Some(Unlock::Forms(15))),
                ("Storm", Some(Unlock::Weather(Weather::Storm))),
            ]
        );
        let starters: Vec<_> = list.iter().filter(|s| s.unlock.is_none()).map(|s| s.id.as_str()).collect();
        assert_eq!(starters, ["Goblin", "Slime", "Kobold"]);
        assert_eq!(dragon.unlock, Some(Unlock::Mastery("Kobold".into(), Stat::Magic)));
    }

    #[test]
    fn species_weights_add_to_100() {
        let open = builtin().into_iter().filter(|s| !s.secret);
        assert_eq!(open.map(|s| s.weight).sum::<u32>(), 100);
    }

    #[test]
    fn builtin_species_have_their_sprites() {
        let art = Art::builtin();
        for s in builtin() {
            check_sprites(&s, &art).unwrap();
            for f in ["good", "neglected", "playful"] {
                assert!(art.look(&format!("{}_{f}", s.sprite)).is_some(), "{} has no {f} look", s.id);
            }
        }
    }

    #[test]
    fn ids_round_trip_through_json() {
        for s in Species::all() {
            let json = serde_json::to_string(&s).unwrap();
            assert_eq!(json, format!("\"{}\"", s.info().id));
            assert_eq!(serde_json::from_str::<Species>(&json).unwrap(), s);
        }
        let err = serde_json::from_str::<Species>("\"Wyvern\"").unwrap_err();
        assert!(err.to_string().starts_with(UNKNOWN), "{err}");
    }

    const WYVERN: &str = "@Wyvern\nname Wyvern\nsprite dragon\nweight 5\nblurb Flaps\nnames Wing\n\
                          forms A | B | C\ntreat GEM food_gem\nflags pranks loves_rain\n";

    #[test]
    fn unlocks_parse_and_explain_themselves() {
        let unlock = |cond: &str| parse(&format!("{WYVERN}unlock {cond}\n")).unwrap()[0].unlock.clone().unwrap();
        assert_eq!(unlock("weather snow"), Unlock::Weather(Weather::Snow));
        assert_eq!(unlock("cured 10"), Unlock::Tally(Tally::Cured, 10));
        assert_eq!(unlock("form playful"), Unlock::Form(Form::Playful));
        assert_eq!(unlock("hatch night"), Unlock::NightHatch);
        assert_eq!(unlock("bought 150 Strange Chest"), Unlock::Bought { price: 150, name: "Strange Chest".into() });
        assert_eq!(unlock("bought 80"), Unlock::Bought { price: 80, name: "Mystery Egg".into() });
        assert!(!parse(&format!("{WYVERN}unlock forms 3\n")).unwrap()[0].secret);
        assert!(parse(&format!("{WYVERN}flags secret\n")).unwrap()[0].secret);

        // Every built-in unlock reads well and fits the bestiary footer.
        let hints: Vec<String> = Species::all().filter_map(|s| s.info().unlock.as_ref().map(|u| u.hint())).collect();
        assert_eq!(
            hints,
            [
                "finish 10 training drills",
                "bury a monster",
                "raise a neglected adult",
                "hatch an egg at night",
                "cure 10 sicknesses",
                "sold in the shop",
                "raise a Wyrmcaller",
                "bury 5 monsters",
                "reach 15 forms",
                "hatch an egg in a storm",
            ]
        );
        assert!(hints.iter().all(|h| crate::art::text_width(&format!("??? - {h}")) <= crate::art::VW - 4.0));
        assert_eq!(Unlock::Mastery("Wyvern".into(), Stat::Speed).hint(), "master a Wyvern's speed");
    }

    #[test]
    fn unlock_messages_match_what_unlocked() {
        let named = Species::named;
        assert_eq!(unlock_message(&[named("Orc")]), "A new monster can hatch now!");
        assert_eq!(unlock_message(&[named("Orc"), named("Wraith")]), "Something stirs... a secret egg!");
        assert_eq!(unlock_message(&[named("Wraith"), named("Dragon")]), "Something legendary stirs...");
        assert_eq!(named("Dragon").rarity(), "Legendary", "gated species keep their rarity");
        assert_eq!(named("Golem").rarity(), "Secret");
    }

    #[test]
    fn eggs_hatch_only_what_is_unlocked() {
        let (wraith, golem, storm) = (Species::named("Wraith"), Species::named("Golem"), Species::named("Storm"));
        let fresh = Nest { open: BTreeSet::new(), new: vec![wraith, golem, storm] };
        for _ in 0..500 {
            assert!(fresh.pick(Weather::Clear, Egg::default()).info().unlock.is_none(), "only the starters hatch");
        }
        // The first storm hatch is certain to be a Storm Elemental.
        assert_eq!(fresh.pick(Weather::Storm, Egg::default()), storm);
        // An earned unlock that hasn't hatched yet comes next, in any weather.
        let earned = Nest { open: BTreeSet::from([golem]), new: vec![wraith, golem, storm] };
        assert_eq!(earned.pick(Weather::Clear, Egg::default()), golem);
        // Once hatched it joins the pool by weight; still-locked ones stay out.
        let later = Nest { open: BTreeSet::from([golem]), new: vec![wraith] };
        for _ in 0..500 {
            let s = later.pick(Weather::Rain, Egg::default());
            assert!(s != wraith && s != storm);
        }
        assert!(later.can_hatch(golem, Weather::Clear) && later.can_hatch(storm, Weather::Storm));
    }

    #[test]
    fn every_mastery_form_has_its_own_body() {
        let art = Art::builtin();
        for info in builtin() {
            for stat in Stat::ALL {
                let key = format!("{}_{}", info.sprite, stat.key());
                let look = art.look(&key).unwrap_or_else(|| panic!("no look {key}"));
                assert_eq!(look.body.as_deref(), Some(key.as_str()), "{key} has no body of its own");
            }
        }
    }

    #[test]
    fn mods_add_and_replace_species() {
        let art = Art::builtin();
        let mut list = builtin();
        let mod_src = format!(
            "{WYVERN}\n@Goblin\nname Hobgoblin\nweight 21\nblurb Big\nnames Hob\nforms A | B | C\ntreat BUGS food_bugs\n\n\
             @Ghost\nname Ghost\nweight 5\nblurb Boo\nnames Casper\nforms A | B | C\ntreat GEM food_gem\n"
        );
        merge(&mut list, parse(&mod_src).unwrap(), &art);
        assert_eq!(list.len(), 14, "the Ghost has no sprite, so is left out");
        assert_eq!(list[0].name, "Hobgoblin", "replaced in place");
        let w = &list[13];
        assert_eq!((w.id.as_str(), w.sprite.as_str(), w.weight), ("Wyvern", "dragon", 5));
        assert!(w.pranks && w.loves_rain && !w.feels_cold && w.eats);
        assert!(w.scene.is_none());
        assert_eq!(w.forms[3], "Wyvern", "the plain adult defaults to the species name");
        let named = parse(&format!("{WYVERN}common Sky Wyvern\n")).unwrap();
        assert_eq!(named[0].forms[3], "Sky Wyvern");
        assert!(w.masters.is_none(), "masters is optional");
        let m = parse(&format!("{WYVERN}masters A | B | C\n")).unwrap();
        assert_eq!(m[0].masters.as_ref().unwrap()[1], "B");
        assert!(parse(&format!("{WYVERN}masters A | B\n")).unwrap_err().contains("three names"));
    }

    #[test]
    fn bad_files_are_refused() {
        let bad = |src: &str| parse(src).unwrap_err();
        assert!(bad("").contains("no species"));
        assert!(bad("name Orphan").contains("before any @species"));
        assert!(bad("@Wyvern\nname Wyvern").contains("has no weight"));
        assert_eq!(bad(&format!("{WYVERN}weight lots")), "line 10: weight: expected a whole number");
        assert!(bad(&format!("{WYVERN}forms A | B")).contains("three names"));
        assert!(bad(&format!("{WYVERN}flags flying")).contains("unknown flag 'flying'"));
        assert!(bad(&format!("{WYVERN}scene castle Castle | Keep")).contains("unknown scenery kind"));
        assert!(bad(&format!("{WYVERN}colour red")).contains("unknown key 'colour'"));
        assert!(bad(&format!("{WYVERN}unlock graves many")).contains("expected a whole number"));
        assert!(bad(&format!("{WYVERN}unlock weather fog")).contains("unknown weather 'fog'"));
        assert!(bad(&format!("{WYVERN}unlock luck")).contains("unknown condition"));
        assert!(bad(&format!("{WYVERN}unlock form good")).contains("unknown form 'good'"));
        assert!(bad(&format!("{WYVERN}unlock mastery Kobold charm")).contains("unknown stat 'charm'"));
        assert!(bad(&format!("{WYVERN}unlock hatch noon")).contains("unknown condition"));
        assert!(bad(&format!("{WYVERN}unlock bought")).contains("unknown condition"));
        assert!(bad(&format!("{WYVERN}unlock bought lots")).contains("expected a whole number"));
        assert!(bad(&format!("{WYVERN}\n{WYVERN}")).contains("defined twice"));
    }
}
