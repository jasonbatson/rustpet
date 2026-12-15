//! Achievements: milestones unlocked over many pets and kept in the journal.
//!
//! Each achievement is checked from the journal (lifetime records and counters)
//! and the current pet. Unlocking is idempotent and remembers when it happened.

use crate::journal::Journal;
use crate::pet::{DeathCause, Form, Pet, Phase, Species, Stage};
use crate::training::{Stat, MAX_STAT};
use serde::{Deserialize, Serialize};

/// Game-time seconds without a care mistake for "Spotless Day".
pub const CLEAN_DAY: f64 = 86400.0;

/// Lifetime care counters, kept in the journal.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Counts {
    pub fed: u32,
    pub played: u32,
    pub cured: u32,
    /// Poop and messes cleaned up.
    pub cleaned: u32,
    /// Training drills finished.
    pub trained: u32,
    /// Coins earned and spent.
    pub earned: u32,
    pub spent: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Achievement {
    FirstSteps,
    Shiny,
    Dragon,
    TrollKeeper,
    ShapeShifter,
    MonsterMaster,
    Gourmet,
    Playmate,
    Nurse,
    Sweeper,
    SpotlessDay,
    Elder,
    GoodInnings,
    Veteran,
    Trainer,
    Champion,
    Master,
    GrandMaster,
}

impl Achievement {
    pub const ALL: [Achievement; 18] = [
        Achievement::FirstSteps,
        Achievement::Shiny,
        Achievement::Dragon,
        Achievement::TrollKeeper,
        Achievement::ShapeShifter,
        Achievement::MonsterMaster,
        Achievement::Gourmet,
        Achievement::Playmate,
        Achievement::Nurse,
        Achievement::Sweeper,
        Achievement::SpotlessDay,
        Achievement::Elder,
        Achievement::GoodInnings,
        Achievement::Veteran,
        Achievement::Trainer,
        Achievement::Champion,
        Achievement::Master,
        Achievement::GrandMaster,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Achievement::FirstSteps => "First Steps",
            Achievement::Shiny => "Gold Rush",
            Achievement::Dragon => "Here Be Dragons",
            Achievement::TrollKeeper => "Bridge Keeper",
            Achievement::ShapeShifter => "Shapeshifter",
            Achievement::MonsterMaster => "Monster Master",
            Achievement::Gourmet => "Gourmet",
            Achievement::Playmate => "Playmate",
            Achievement::Nurse => "Nurse",
            Achievement::Sweeper => "Sweeper",
            Achievement::SpotlessDay => "Spotless Day",
            Achievement::Elder => "Wise Elder",
            Achievement::GoodInnings => "Full Life",
            Achievement::Veteran => "Veteran",
            Achievement::Trainer => "Personal Trainer",
            Achievement::Champion => "Champion",
            Achievement::Master => "Master",
            Achievement::GrandMaster => "Grand Master",
        }
    }

    /// How to earn it. Only shown once unlocked.
    pub fn condition(self) -> &'static str {
        match self {
            Achievement::FirstSteps => "Hatch your first egg",
            Achievement::Shiny => "Hatch a shiny monster",
            Achievement::Dragon => "Hatch a Baby Dragon",
            Achievement::TrollKeeper => "Raise a Troll to adulthood",
            Achievement::ShapeShifter => "See all 3 forms of one species",
            Achievement::MonsterMaster => "Hatch every species",
            Achievement::Gourmet => "Feed your pets 100 times",
            Achievement::Playmate => "Play with your pets 100 times",
            Achievement::Nurse => "Cure sickness 10 times",
            Achievement::Sweeper => "Clean up 100 poops",
            Achievement::SpotlessDay => "A full day with no care mistakes",
            Achievement::Elder => "Have a pet grow old",
            Achievement::GoodInnings => "A pet dies of old age",
            Achievement::Veteran => "Raise 10 pets",
            Achievement::Trainer => "Finish 50 training drills",
            Achievement::Champion => "Train a stat to 100",
            Achievement::Master => "Evolve a pet through training",
            Achievement::GrandMaster => "See all 3 masteries of one species",
        }
    }

    fn earned(self, j: &Journal, pet: &Pet) -> bool {
        let c = &j.counts;
        match self {
            Achievement::FirstSteps => !j.species.is_empty(),
            Achievement::Shiny => !j.shinies.is_empty(),
            Achievement::Dragon => Species::find("Dragon").is_some_and(|d| j.species.contains(&d)),
            Achievement::TrollKeeper => j.forms.iter().any(|(s, _)| s.info().id == "Troll"),
            Achievement::ShapeShifter => {
                Species::all().any(|s| Form::ALL.iter().all(|f| j.has_form(s, *f)))
            }
            Achievement::MonsterMaster => j.species.len() >= Species::count(),
            Achievement::Gourmet => c.fed >= 100,
            Achievement::Playmate => c.played >= 100,
            Achievement::Nurse => c.cured >= 10,
            Achievement::Sweeper => c.cleaned >= 100,
            Achievement::SpotlessDay => pet.phase == Phase::Alive && pet.clean_streak >= CLEAN_DAY,
            Achievement::Elder => {
                (pet.phase != Phase::Egg && pet.stage() == Stage::Elder)
                    || j.graves.iter().any(|g| g.cause == Some(DeathCause::OldAge))
            }
            Achievement::GoodInnings => j.graves.iter().any(|g| g.cause == Some(DeathCause::OldAge)),
            Achievement::Veteran => j.graves.len() >= 10,
            Achievement::Trainer => c.trained >= 50,
            Achievement::Champion => pet.phase != Phase::Egg && pet.stats.best() >= MAX_STAT,
            Achievement::Master => !j.masteries.is_empty(),
            Achievement::GrandMaster => {
                Species::all().any(|s| Stat::ALL.iter().all(|stat| j.has_mastery(s, *stat)))
            }
        }
    }
}

impl Journal {
    pub fn has_achievement(&self, a: Achievement) -> bool {
        self.achievements.contains_key(&a)
    }

    /// Unlock whatever the journal and pet now qualify for. Returns the newly
    /// unlocked achievements, if any.
    pub fn award(&mut self, pet: &Pet) -> Vec<Achievement> {
        let now = crate::pet::now_secs();
        let mut new = Vec::new();
        for a in Achievement::ALL {
            if !self.has_achievement(a) && a.earned(self, pet) {
                self.achievements.insert(a, now);
                new.push(a);
            }
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alive(species: Species) -> Pet {
        let mut p = Pet::new_egg();
        p.phase = Phase::Alive;
        p.species = species;
        p
    }

    #[test]
    fn all_lists_every_variant_once() {
        let mut v = Achievement::ALL.to_vec();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), Achievement::ALL.len());
    }

    #[test]
    fn unlocks_once() {
        let mut j = Journal::default();
        let p = alive(Species::named("Troll"));
        j.observe(&p);
        assert_eq!(j.award(&p), vec![Achievement::FirstSteps]);
        assert!(j.award(&p).is_empty());
        assert!(j.has_achievement(Achievement::FirstSteps));
    }

    #[test]
    fn counters_unlock() {
        let mut j = Journal::default();
        let p = Pet::new_egg();
        j.counts.cleaned = 99;
        assert!(j.award(&p).is_empty());
        j.counts.cleaned = 100;
        assert_eq!(j.award(&p), vec![Achievement::Sweeper]);
    }

    #[test]
    fn training_unlocks() {
        let mut j = Journal::default();
        let mut p = Pet::new_egg();
        j.counts.trained = 50;
        assert_eq!(j.award(&p), vec![Achievement::Trainer]);
        p.stats.magic = MAX_STAT;
        assert!(j.award(&p).is_empty(), "an egg's stats don't count");
        p.phase = Phase::Alive;
        assert_eq!(j.award(&p), vec![Achievement::Champion]);
    }

    #[test]
    fn mastery_unlocks() {
        let mut j = Journal::default();
        let mut p = alive(Species::named("Imp"));
        p.form = Some(Form::Common);
        p.mastery = Some(Stat::Magic);
        j.observe(&p);
        assert!(j.award(&p).contains(&Achievement::Master));
        j.masteries.insert((Species::named("Imp"), Stat::Strength));
        assert!(!j.award(&p).contains(&Achievement::GrandMaster));
        j.masteries.insert((Species::named("Imp"), Stat::Speed));
        assert!(j.award(&p).contains(&Achievement::GrandMaster));
    }

    #[test]
    fn troll_adulthood_and_shapeshifter() {
        let mut j = Journal::default();
        let mut p = alive(Species::named("Troll"));
        p.form = Some(Form::Good);
        j.observe(&p);
        let got = j.award(&p);
        assert!(got.contains(&Achievement::TrollKeeper));
        assert!(!got.contains(&Achievement::ShapeShifter));
        for f in Form::ALL {
            j.forms.insert((Species::named("Troll"), f));
        }
        assert!(j.award(&p).contains(&Achievement::ShapeShifter));
    }

    #[test]
    fn spotless_day_needs_a_full_day() {
        let mut j = Journal::default();
        let mut p = alive(Species::named("Goblin"));
        p.clean_streak = CLEAN_DAY - 1.0;
        assert!(!j.award(&p).contains(&Achievement::SpotlessDay));
        p.clean_streak = CLEAN_DAY;
        assert!(j.award(&p).contains(&Achievement::SpotlessDay));
    }
}
