//! Species data, read from `assets/species.txt` (see the top of that file for
//! the format) and, for mods, from `mods/species.txt` in the data folder.
//!
//! A `Species` is a small handle into the loaded list. Saves store its id
//! ("Goblin"), so the list can grow and reorder freely.

use crate::art::Art;
use crate::training::Stat;
use crate::weather::Weather;
use macroquad::rand::gen_range;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeSet;
use std::fmt;
use std::sync::OnceLock;

const BUILTIN: &str = include_str!("../assets/species.txt");

/// Scenery kinds a species' `scene` can name; drawn by `scenery.rs`.
pub const SCENE_KINDS: [&str; 11] = [
    "meadow", "cave", "swamp", "mine", "war_camp", "crypt", "inferno", "grove", "bridge", "vault",
    "peak",
];

/// What a secret species needs before it can hatch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unlock {
    /// At least this many monsters in the graveyard.
    Graves(usize),
    /// At least this many different species hatched.
    Species(usize),
    /// Only hatches in this weather; the first such egg is certain to.
    Weather(Weather),
}

impl Unlock {
    /// How to unlock it, for the bestiary: "bury 5 monsters".
    pub fn hint(self) -> String {
        match self {
            Unlock::Graves(n) => format!("bury {n} monsters"),
            Unlock::Species(n) => format!("hatch {n} kinds of monster"),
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
        }
    }

    fn parse(value: &str) -> Result<Unlock, String> {
        let toks: Vec<&str> = value.split_whitespace().collect();
        let count = |n: &str| n.parse::<usize>().map_err(|_| "expected a whole number".to_string());
        match toks.as_slice() {
            ["graves", n] => count(n).map(Unlock::Graves),
            ["species", n] => count(n).map(Unlock::Species),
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
            _ => Err("expected 'graves <n>', 'species <n>' or 'weather <kind>'".into()),
        }
    }
}

/// Which species an egg can hatch into, worked out from the journal.
#[derive(Clone, Debug, Default)]
pub struct Nest {
    /// Secret species whose unlock has been earned.
    pub open: BTreeSet<Species>,
    /// Secret species that have never hatched. An egg that can hatch one of
    /// these always does, so an unlock is never left to chance.
    pub new: Vec<Species>,
}

impl Nest {
    /// Whether `s` can hatch from an egg that hatches in `weather`.
    pub fn can_hatch(&self, s: Species, weather: Weather) -> bool {
        match s.info().unlock {
            None => true,
            Some(Unlock::Weather(w)) => w == weather,
            Some(_) => self.open.contains(&s),
        }
    }

    /// The species for an egg hatching in `weather`.
    pub fn pick(&self, weather: Weather) -> Species {
        if let Some(&s) = self.new.iter().find(|&&s| self.can_hatch(s, weather)) {
            return s;
        }
        Species::random_where(|s| self.can_hatch(s, weather))
    }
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
    /// A secret species: what it takes before it can hatch.
    pub unlock: Option<Unlock>,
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
        if self.info().unlock.is_some() {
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
        let pool: Vec<Species> = Species::all().filter(|&s| ok(s)).collect();
        let total: u32 = pool.iter().map(|s| s.info().weight).sum();
        let mut roll = gen_range(0, total.max(1));
        for s in pool {
            let w = s.info().weight;
            if roll < w {
                return s;
            }
            roll -= w;
        }
        Species::default()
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
        let secret: Vec<_> = list.iter().filter_map(|s| s.unlock.map(|u| (s.id.as_str(), u))).collect();
        assert_eq!(
            secret,
            [("Wraith", Unlock::Graves(5)), ("Golem", Unlock::Species(9)), ("Storm", Unlock::Weather(Weather::Storm))]
        );
    }

    #[test]
    fn species_weights_add_to_100() {
        let open = builtin().into_iter().filter(|s| s.unlock.is_none());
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
        let w = parse(&format!("{WYVERN}unlock weather snow\n")).unwrap();
        assert_eq!(w[0].unlock, Some(Unlock::Weather(Weather::Snow)));
        assert_eq!(Unlock::Graves(5).hint(), "bury 5 monsters");
        assert_eq!(Unlock::Weather(Weather::Storm).hint(), "hatch an egg in a storm");
    }

    #[test]
    fn eggs_hatch_only_what_is_unlocked() {
        let (wraith, golem, storm) = (Species::named("Wraith"), Species::named("Golem"), Species::named("Storm"));
        let fresh = Nest { open: BTreeSet::new(), new: vec![wraith, golem, storm] };
        for _ in 0..500 {
            assert!(fresh.pick(Weather::Clear).info().unlock.is_none());
        }
        // The first storm hatch is certain to be a Storm Elemental.
        assert_eq!(fresh.pick(Weather::Storm), storm);
        // An earned unlock that hasn't hatched yet comes next, in any weather.
        let earned = Nest { open: BTreeSet::from([golem]), new: vec![wraith, golem, storm] };
        assert_eq!(earned.pick(Weather::Clear), golem);
        // Once hatched it joins the pool by weight; still-locked ones stay out.
        let later = Nest { open: BTreeSet::from([golem]), new: vec![wraith] };
        for _ in 0..500 {
            let s = later.pick(Weather::Rain);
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
        assert!(bad(&format!("{WYVERN}unlock luck")).contains("expected 'graves <n>'"));
        assert!(bad(&format!("{WYVERN}\n{WYVERN}")).contains("defined twice"));
    }
}
