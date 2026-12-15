//! The monster journal: everything discovered across all pets (the bestiary)
//! and a record of every pet that has died (the graveyard).
//!
//! Stored in `journal.json` next to `save.json`, with its own version number.
//! Recording is idempotent: `observe` can be called as often as you like and
//! reports whether anything new was learned.

use crate::pet::{look_of, now_secs, title_of, DeathCause, Form, Pet, Phase, Species, Speed, Trait};
use crate::training::Stat;
use crate::save::{back_up, data_file, write_json};
use crate::achievements::{Achievement, Counts};
use crate::audio::Volume;
use std::collections::BTreeMap;
use crate::scenery::Scene;
use crate::shop::{Egg, EggKind, Item};
use crate::species::{self, Nest, Tally, Unlock};
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// The journal format version this build writes.
///
/// 2: unlocks. Loading an older journal unlocks every species it has hatched.
pub const JOURNAL_VERSION: u32 = 2;

/// A pet that has passed on.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Grave {
    pub id: u64,
    pub name: String,
    pub species: Species,
    pub form: Option<Form>,
    /// Stat mastered, if it evolved again through training.
    #[serde(default)]
    pub mastery: Option<Stat>,
    pub shiny: bool,
    pub personality: Option<Trait>,
    /// Age at death, in seconds.
    pub age: f64,
    pub cause: Option<DeathCause>,
    /// Unix time of death.
    pub died_at: u64,
}

impl Grave {
    pub fn title(&self) -> &'static str {
        title_of(self.species, self.form, self.mastery)
    }

    /// Look key in `sprites.txt` for how it looked when it died.
    pub fn look_key(&self) -> Option<String> {
        look_of(self.species, self.form, self.mastery)
    }
}

/// Summary figures for the stats screen.
#[derive(Default, Debug, PartialEq)]
pub struct Stats {
    pub raised: usize,
    /// Combined lifetime of all dead pets, in seconds.
    pub total_age: f64,
    pub shiny: usize,
    /// Deaths per cause, indexed by `DeathCause as usize`.
    pub causes: [usize; DeathCause::ALL.len()],
}

impl Stats {
    pub fn average_age(&self) -> f64 {
        if self.raised == 0 { 0.0 } else { self.total_age / self.raised as f64 }
    }
}

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Journal {
    pub version: u32,
    /// Species that have hatched.
    #[serde(deserialize_with = "known")]
    pub species: BTreeSet<Species>,
    /// Adult forms reached.
    #[serde(deserialize_with = "known")]
    pub forms: BTreeSet<(Species, Form)>,
    /// Mastery forms reached.
    #[serde(deserialize_with = "known")]
    pub masteries: BTreeSet<(Species, Stat)>,
    /// Species seen as shinies.
    #[serde(deserialize_with = "known")]
    pub shinies: BTreeSet<Species>,
    /// Every pet that has died, oldest first.
    #[serde(deserialize_with = "known")]
    pub graves: Vec<Grave>,
    /// Species whose unlock has been earned.
    #[serde(deserialize_with = "known")]
    pub unlocked: BTreeSet<Species>,
    /// Whether any egg has hatched at night.
    pub night_hatch: bool,
    /// Unlocked achievements, with the Unix time each was earned.
    pub achievements: BTreeMap<Achievement, u64>,
    /// Lifetime care counters.
    pub counts: Counts,
    /// Chosen play-area background (`None` is the Meadow).
    #[serde(deserialize_with = "known_or_meadow")]
    pub background: Scene,
    /// Game speed setting.
    pub speed: Speed,
    /// Sound setting.
    pub volume: Volume,
    /// Desktop notifications turned off in Settings (they're on by default).
    pub notifications_off: bool,
    /// Coins to spend in the shop.
    pub coins: u32,
    /// What has been bought from the shop, other than eggs.
    #[serde(deserialize_with = "known")]
    pub owned: BTreeSet<Item>,
    /// An egg bought from the shop, waiting to be laid. See `take_egg`.
    #[serde(deserialize_with = "crate::shop::or_default")]
    pub next_egg: Option<Egg>,
}

/// Whether a deserialization error is only about a species that isn't loaded.
fn unknown_species(e: &serde_json::Error) -> bool {
    e.to_string().starts_with(species::UNKNOWN)
}

/// A list of entries, leaving out those for species that aren't loaded (from
/// a mod that has since been removed). Any other problem is still an error.
fn known<'de, D, C, T>(d: D) -> Result<C, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
    C: FromIterator<T>,
{
    let mut out = Vec::new();
    for v in Vec::<Value>::deserialize(d)? {
        match serde_json::from_value(v) {
            Ok(t) => out.push(t),
            Err(e) if unknown_species(&e) => eprintln!("rustpet: journal: {e}; left out"),
            Err(e) => return Err(D::Error::custom(e)),
        }
    }
    Ok(out.into_iter().collect())
}

/// The chosen background, or the Meadow if its species isn't loaded.
fn known_or_meadow<'de, D: Deserializer<'de>>(d: D) -> Result<Scene, D::Error> {
    match serde_json::from_value(Value::deserialize(d)?) {
        Ok(s) => Ok(s),
        Err(e) if unknown_species(&e) => Ok(None),
        Err(e) => Err(D::Error::custom(e)),
    }
}

impl Journal {
    /// Record what this pet shows us. Returns true if anything was new.
    pub fn observe(&mut self, pet: &Pet) -> bool {
        if pet.phase == Phase::Egg {
            return false;
        }
        let mut changed = self.species.insert(pet.species);
        if let Some(f) = pet.form {
            changed |= self.forms.insert((pet.species, f));
        }
        if let Some(s) = pet.mastery {
            changed |= self.masteries.insert((pet.species, s));
        }
        if pet.shiny {
            changed |= self.shinies.insert(pet.species);
        }
        if pet.night_hatch && !self.night_hatch {
            self.night_hatch = true;
            changed = true;
        }
        if pet.phase == Phase::Dead && !self.graves.iter().any(|g| g.id == pet.id) {
            self.graves.push(Grave {
                id: pet.id,
                name: pet.name.clone(),
                species: pet.species,
                form: pet.form,
                mastery: pet.mastery,
                shiny: pet.shiny,
                personality: pet.personality,
                age: pet.age,
                cause: pet.death,
                died_at: now_secs(),
            });
            changed = true;
        }
        changed
    }

    /// Forms reached, as the bestiary counts them: adult forms and mastery
    /// forms.
    pub fn forms_seen(&self) -> usize {
        self.forms.iter().filter(|(_, f)| Form::ALL.contains(f)).count()
            + self.masteries.iter().filter(|(s, _)| s.info().masters.is_some()).count()
    }

    /// Whether the journal meets `u`, the unlock of `s`. A weather unlock is
    /// never met here: it is checked as each egg hatches.
    fn meets(&self, s: Species, u: &Unlock) -> bool {
        match u {
            Unlock::Graves(n) => self.graves.len() >= *n,
            Unlock::Species(n) => self.species.len() >= *n,
            Unlock::Forms(n) => self.forms_seen() >= *n,
            Unlock::Achievements(n) => self.achievements.len() >= *n,
            Unlock::Tally(tally, n) => {
                let c = &self.counts;
                let have = match tally {
                    Tally::Fed => c.fed,
                    Tally::Played => c.played,
                    Tally::Cured => c.cured,
                    Tally::Cleaned => c.cleaned,
                    Tally::Trained => c.trained,
                };
                have >= *n
            }
            Unlock::Form(form) => self.forms.iter().any(|(_, f)| f == form),
            Unlock::Mastery(id, stat) => self.masteries.iter().any(|(s, st)| s.info().id == *id && st == stat),
            Unlock::NightHatch => self.night_hatch,
            Unlock::Weather(_) => false,
            Unlock::Bought { .. } => self.owned.contains(&Item::Monster(s)),
        }
    }

    /// Record species whose unlock has just been earned, and return them.
    /// An unlock is kept for good, even if its condition stops holding.
    pub fn unlock(&mut self) -> Vec<Species> {
        let fresh: Vec<Species> = Species::all()
            .filter(|s| !self.unlocked.contains(s))
            .filter(|&s| s.info().unlock.as_ref().is_some_and(|u| self.meets(s, u)))
            .collect();
        self.unlocked.extend(&fresh);
        fresh
    }

    /// Bring a journal from before unlocks up to date: every species it has
    /// already hatched stays unlocked, without any announcement.
    fn migrate(&mut self) {
        if self.version < 2 {
            self.unlocked.extend(self.species.iter().copied());
        }
    }

    /// Which species an egg can hatch into.
    pub fn nest(&self) -> Nest {
        Nest {
            open: self.unlocked.clone(),
            new: Species::all().filter(|s| s.info().secret && !self.species.contains(s)).collect(),
        }
    }

    /// Whether `s` may be shown anywhere. A secret monster stays hidden (no
    /// bestiary row, background or shop item) until it unlocks or hatches.
    pub fn reveals(&self, s: Species) -> bool {
        !s.info().secret || self.unlocked.contains(&s) || self.species.contains(&s)
    }

    /// Whether any secret monster has been revealed.
    pub fn knows_secrets(&self) -> bool {
        Species::all().any(|s| s.info().secret && self.reveals(s))
    }

    /// The species the bestiary lists, in order.
    pub fn bestiary(&self) -> Vec<Species> {
        Species::all().filter(|&s| self.reveals(s)).collect()
    }

    /// The backgrounds the picker shows, in order.
    pub fn scenes(&self) -> Vec<Scene> {
        crate::scenery::all().filter(|sc| sc.is_none_or(|s| self.reveals(s))).collect()
    }

    /// Add coins the player has earned.
    pub fn earn(&mut self, n: u32) {
        self.coins += n;
        self.counts.earned += n;
    }

    /// Whether a secret monster has unlocked but not hatched yet, so the next
    /// Plain egg is certain to hold it.
    fn secret_waiting(&self) -> bool {
        self.nest().new.iter().any(|s| self.unlocked.contains(s))
    }

    /// The egg to lay next: the one bought from the shop, if any, or a Plain
    /// egg. While a newly unlocked secret waits for its (Plain) egg, a bought
    /// egg waits for the one after, so it's never wasted.
    pub fn take_egg(&mut self) -> Egg {
        match self.next_egg {
            Some(e) if e.kind != EggKind::Plain && self.secret_waiting() => Egg::default(),
            _ => self.next_egg.take().unwrap_or_default(),
        }
    }

    /// How to unlock a species not hatched yet, for the bestiary: "Bury 5
    /// monsters", or a note that it can hatch now.
    pub fn unlock_hint(&self, s: Species) -> String {
        let info = s.info();
        match &info.unlock {
            None => "Not hatched yet".into(),
            Some(_) if self.unlocked.contains(&s) && info.secret => "Unlocked! Hatches soon".into(),
            Some(_) if self.unlocked.contains(&s) => "Unlocked! Can hatch now".into(),
            Some(u) => {
                let h = u.hint();
                let mut c = h.chars();
                c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
            }
        }
    }

    /// The Meadow is always unlocked; other scenes unlock when their species hatches.
    pub fn has_scene(&self, scene: Scene) -> bool {
        scene.is_none_or(|s| s.info().scene.is_some() && self.species.contains(&s))
    }

    /// The background to draw: the chosen one, if it's (still) unlocked.
    pub fn scene(&self) -> Scene {
        if self.has_scene(self.background) { self.background } else { None }
    }

    pub fn has_form(&self, s: Species, f: Form) -> bool {
        self.forms.contains(&(s, f))
    }

    pub fn has_mastery(&self, s: Species, stat: Stat) -> bool {
        self.masteries.contains(&(s, stat))
    }

    /// The longest-lived pet, if any.
    pub fn oldest(&self) -> Option<&Grave> {
        self.graves.iter().max_by(|a, b| a.age.total_cmp(&b.age))
    }

    /// Totals across every pet that has died.
    pub fn stats(&self) -> Stats {
        let mut st = Stats { raised: self.graves.len(), ..Stats::default() };
        for g in &self.graves {
            st.total_age += g.age;
            st.shiny += g.shiny as usize;
            if let Some(c) = g.cause {
                st.causes[c as usize] += 1;
            }
        }
        st
    }

    /// Load the journal. A missing file gives an empty journal; a damaged or
    /// newer one is backed up (never overwritten) and replaced by an empty one.
    pub fn load() -> Journal {
        let path = data_file("journal.json");
        let Ok(data) = std::fs::read(&path) else {
            return Journal::default();
        };
        match serde_json::from_slice::<Journal>(&data) {
            Ok(mut j) if j.version <= JOURNAL_VERSION => {
                j.migrate();
                j
            }
            result => {
                match result {
                    Ok(j) => eprintln!("rustpet: journal is version {}, newer than this build", j.version),
                    Err(e) => eprintln!("rustpet: journal is damaged: {e}"),
                }
                if let Some(dest) = back_up(&path) {
                    eprintln!("rustpet: old journal kept at {}", dest.display());
                }
                Journal::default()
            }
        }
    }

    pub fn save(&mut self) {
        self.version = JOURNAL_VERSION;
        write_json(&data_file("journal.json"), self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pet(species: Species) -> Pet {
        let mut p = Pet::new_egg();
        p.phase = Phase::Alive;
        p.species = species;
        p.name = "Test".into();
        p
    }

    #[test]
    fn unlocks_are_earned_once_and_kept() {
        let wraith = Species::named("Wraith");
        let mut j = Journal::default();
        assert!(j.unlock().is_empty());
        assert_eq!(j.unlock_hint(wraith), "Bury 5 monsters");
        for id in 0..5 {
            let mut p = pet(Species::named("Goblin"));
            p.id = id;
            p.phase = Phase::Dead;
            j.observe(&p);
        }
        assert_eq!(j.unlock(), vec![Species::named("Skeleton"), wraith], "the first grave unlocked the Skeleton too");
        assert!(j.unlock().is_empty(), "announced only once");
        assert_eq!(j.unlock_hint(wraith), "Unlocked! Hatches soon");
        assert!(j.nest().open.contains(&wraith) && j.nest().new.contains(&wraith));

        // Hatching it takes it off the list of new species, and the unlock
        // survives a save and load.
        j.observe(&pet(wraith));
        assert!(!j.nest().new.contains(&wraith));
        let back: Journal = serde_json::from_str(&serde_json::to_string(&j).unwrap()).unwrap();
        assert!(back.unlocked.contains(&wraith));
    }

    #[test]
    fn each_kind_of_unlock_is_met() {
        let named = Species::named;
        let unlocked = |j: &mut Journal| j.unlock();
        let mut j = Journal::default();
        assert!(unlocked(&mut j).is_empty(), "a new player has only the starters");

        let mut dead = pet(named("Goblin"));
        dead.phase = Phase::Dead;
        j.observe(&dead);
        assert_eq!(unlocked(&mut j), [named("Skeleton")]);

        j.counts.trained = 10;
        j.counts.cured = 9;
        assert_eq!(unlocked(&mut j), [named("Orc")]);
        j.counts.cured = 10;
        assert_eq!(unlocked(&mut j), [named("Troll")]);

        let mut gremlin = pet(named("Goblin"));
        gremlin.form = Some(Form::Neglected);
        j.observe(&gremlin);
        assert_eq!(unlocked(&mut j), [named("Imp")]);

        let mut owl = pet(named("Slime"));
        owl.night_hatch = true;
        j.observe(&owl);
        assert_eq!(unlocked(&mut j), [named("Myconid")]);

        j.owned.insert(Item::Monster(named("Mimic")));
        assert_eq!(unlocked(&mut j), [named("Mimic")]);

        // Only a Kobold's magic mastery (a Wyrmcaller) calls the dragon.
        let mut scout = pet(named("Kobold"));
        scout.form = Some(Form::Common);
        scout.mastery = Some(Stat::Speed);
        j.observe(&scout);
        assert!(unlocked(&mut j).is_empty());
        let mut caller = scout.clone();
        caller.mastery = Some(Stat::Magic);
        j.observe(&caller);
        assert_eq!(unlocked(&mut j), [named("Dragon")]);
        assert_eq!(j.unlock_hint(named("Dragon")), "Unlocked! Can hatch now");
        assert!(j.nest().new.is_empty() || j.nest().new.iter().all(|s| s.info().secret));
    }

    #[test]
    fn secrets_stay_hidden_until_revealed() {
        let mut j = Journal::default();
        let (wraith, storm) = (Species::named("Wraith"), Species::named("Storm"));
        let hidden = |j: &Journal, s| !j.bestiary().contains(&s) && !j.scenes().contains(&Some(s));
        assert!(hidden(&j, wraith) && hidden(&j, storm));
        assert!(!j.knows_secrets());
        assert!(!crate::shop::egg_rows(&j).contains(&EggKind::Secret));
        assert!(j.bestiary().contains(&Species::named("Dragon")), "only secrets hide");

        // Unlocking shows it before it hatches; hatching shows one with no unlock.
        j.unlocked.insert(wraith);
        assert!(!hidden(&j, wraith) && hidden(&j, storm));
        assert!(j.knows_secrets());
        assert!(crate::shop::egg_rows(&j).contains(&EggKind::Secret));
        j.species.insert(storm);
        assert!(!hidden(&j, storm));
    }

    #[test]
    fn golem_counts_forms_like_the_bestiary() {
        let mut j = Journal::default();
        for s in Species::all().take(5) {
            for f in Form::ALL {
                j.forms.insert((s, f));
            }
        }
        assert_eq!(j.forms_seen(), 15);
        assert!(j.unlock().contains(&Species::named("Golem")));
    }

    #[test]
    fn old_journals_keep_what_they_hatched() {
        let old = r#"{"version": 1, "species": ["Goblin", "Orc", "Dragon"]}"#;
        let mut j: Journal = serde_json::from_str(old).unwrap();
        j.migrate();
        let named = Species::named;
        assert_eq!(j.unlocked, BTreeSet::from([named("Goblin"), named("Orc"), named("Dragon")]));
        assert!(j.unlock().is_empty(), "nothing to announce");
        assert!(j.nest().can_hatch(named("Orc"), crate::weather::Weather::Clear));
        assert!(!j.nest().can_hatch(named("Troll"), crate::weather::Weather::Clear));

        // A current journal isn't migrated again.
        let mut new = Journal { version: JOURNAL_VERSION, ..Journal::default() };
        new.species.insert(named("Troll"));
        new.migrate();
        assert!(new.unlocked.is_empty());
    }

    #[test]
    fn old_journals_have_no_coins_or_purchases() {
        let j: Journal = serde_json::from_str(r#"{"version": 2, "species": ["Goblin"]}"#).unwrap();
        assert_eq!((j.coins, j.counts.earned, j.counts.spent), (0, 0, 0));
        assert!(j.owned.is_empty() && j.next_egg.is_none());

        // Purchases naming a species from a removed mod are forgotten.
        let json = r#"{"owned": [{"Monster": "Wyvern"}, {"Monster": "Mimic"}],
                       "next_egg": {"kind": {"Kindred": "Wyvern"}, "gilded": false}, "coins": 7}"#;
        let j: Journal = serde_json::from_str(json).unwrap();
        assert_eq!(j.owned, BTreeSet::from([Item::Monster(Species::named("Mimic"))]));
        assert_eq!((j.next_egg, j.coins), (None, 7));
    }

    #[test]
    fn coins_and_eggs_round_trip() {
        let mut j = Journal::default();
        j.earn(12);
        j.next_egg = Some(Egg { kind: EggKind::Kindred(Species::named("Orc")), gilded: true });
        let back: Journal = serde_json::from_str(&serde_json::to_string(&j).unwrap()).unwrap();
        assert_eq!((back.coins, back.counts.earned), (12, 12));
        assert_eq!(back.next_egg, j.next_egg);
    }

    #[test]
    fn eggs_teach_nothing() {
        let mut j = Journal::default();
        assert!(!j.observe(&Pet::new_egg()));
        assert!(j.species.is_empty());
    }

    #[test]
    fn records_species_forms_and_shinies_once() {
        let mut j = Journal::default();
        let mut p = pet(Species::named("Imp"));
        assert!(j.observe(&p));
        assert!(!j.observe(&p));
        p.form = Some(Form::Playful);
        p.shiny = true;
        assert!(j.observe(&p));
        assert!(!j.observe(&p));
        assert!(j.species.contains(&Species::named("Imp")));
        assert!(j.has_form(Species::named("Imp"), Form::Playful));
        assert!(!j.has_form(Species::named("Imp"), Form::Good));
        assert!(j.shinies.contains(&Species::named("Imp")));
    }

    #[test]
    fn each_death_gets_one_grave() {
        let mut j = Journal::default();
        let mut p = pet(Species::named("Troll"));
        p.age = 5000.0;
        p.phase = Phase::Dead;
        p.death = Some(DeathCause::Sickness);
        assert!(j.observe(&p));
        assert!(!j.observe(&p));
        assert_eq!(j.graves.len(), 1);
        assert_eq!(j.graves[0].cause, Some(DeathCause::Sickness));

        let mut q = pet(Species::named("Slime"));
        q.age = 9000.0;
        q.phase = Phase::Dead;
        j.observe(&q);
        assert_eq!(j.graves.len(), 2);
        assert_eq!(j.oldest().unwrap().species, Species::named("Slime"));
    }

    #[test]
    fn stats_add_up() {
        let mut j = Journal::default();
        assert_eq!(j.stats().average_age(), 0.0);
        for (age, cause, shiny) in [(100.0, DeathCause::Filth, false), (300.0, DeathCause::OldAge, true)] {
            let mut p = pet(Species::named("Imp"));
            p.id = age as u64;
            p.age = age;
            p.shiny = shiny;
            p.phase = Phase::Dead;
            p.death = Some(cause);
            j.observe(&p);
        }
        let st = j.stats();
        assert_eq!((st.raised, st.shiny), (2, 1));
        assert_eq!(st.average_age(), 200.0);
        assert_eq!(st.causes[DeathCause::Filth as usize], 1);
        assert_eq!(st.causes[DeathCause::OldAge as usize], 1);
    }

    #[test]
    fn scenes_unlock_with_species() {
        let mut j = Journal::default();
        assert!(j.has_scene(None));
        assert!(!j.has_scene(Some(Species::named("Troll"))));
        j.background = Some(Species::named("Troll"));
        assert_eq!(j.scene(), None, "locked scene falls back to the Meadow");
        j.observe(&pet(Species::named("Troll")));
        assert!(j.has_scene(Some(Species::named("Troll"))));
        assert_eq!(j.scene(), Some(Species::named("Troll")));
    }

    #[test]
    fn journal_round_trips() {
        let mut j = Journal::default();
        let mut p = pet(Species::named("Dragon"));
        p.form = Some(Form::Good);
        p.phase = Phase::Dead;
        j.observe(&p);
        let json = serde_json::to_string(&j).unwrap();
        let back: Journal = serde_json::from_str(&json).unwrap();
        assert!(back.has_form(Species::named("Dragon"), Form::Good));
        assert_eq!(back.graves.len(), 1);
    }

    #[test]
    fn species_from_a_removed_mod_are_left_out() {
        let json = r#"{
            "version": 1,
            "species": ["Wyvern", "Imp"],
            "forms": [["Wyvern", "Good"], ["Imp", "Playful"]],
            "shinies": ["Wyvern"],
            "graves": [
                {"id": 1, "name": "Wing", "species": "Wyvern", "form": null, "shiny": false,
                 "personality": null, "age": 5.0, "cause": null, "died_at": 0},
                {"id": 2, "name": "Pyx", "species": "Imp", "form": null, "shiny": false,
                 "personality": null, "age": 5.0, "cause": null, "died_at": 0}
            ],
            "background": "Wyvern"
        }"#;
        let j: Journal = serde_json::from_str(json).unwrap();
        assert_eq!(j.species.iter().collect::<Vec<_>>(), [&Species::named("Imp")]);
        assert!(j.has_form(Species::named("Imp"), Form::Playful));
        assert_eq!(j.forms.len(), 1);
        assert!(j.shinies.is_empty());
        assert_eq!(j.graves.len(), 1);
        assert_eq!(j.graves[0].name, "Pyx");
        assert_eq!(j.background, None);

        // Other damage still counts as damage.
        assert!(serde_json::from_str::<Journal>(r#"{"species": [3]}"#).is_err());
    }
}
