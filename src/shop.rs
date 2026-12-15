//! Coins and the shop: what can be bought, for how much, and what each egg
//! can hatch into. See `SHOP-PLAN.md`. The shop screen is drawn in
//! `screens.rs`, and its input is in `input.rs`.
//!
//! Coins are for egg luck and unlocks, never for care, and they belong to the
//! player: they live in the journal, so they outlast any one pet.

use crate::journal::Journal;
use crate::pet::Species;
use crate::species::{Nest, Unlock};
use crate::weather::Weather;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// Extra cost of gilding an egg...
pub const GILD_PRICE: u32 = 40;
/// ...which makes a shiny 1 in this many, instead of 1 in `SHINY_ODDS`.
pub const GILDED_SHINY_ODDS: u32 = 8;
/// Coins for evolving or mastering a stat.
pub const EVOLVE_PAY: u32 = 10;
/// Coins for each achievement.
pub const ACHIEVEMENT_PAY: u32 = 15;
/// Game-time seconds a happy, awake pet takes to earn a coin.
pub const HAPPY_COIN_SECS: f32 = 300.0;
/// Purchases that cost more than this ask first. (Eggs always ask, about
/// gilding.)
pub const CONFIRM_OVER: u32 = 50;

/// Coins for a game from the Play menu: 1 to 5 by score, and 3 more for a
/// perfect game.
pub fn game_pay(hits: usize, of: usize) -> u32 {
    let score = if of == 0 { 0.0 } else { hits.min(of) as f32 / of as f32 };
    let perfect = if of > 0 && hits >= of { 3 } else { 0 };
    1 + (4.0 * score).round() as u32 + perfect
}

/// Coins for a training drill: 2 for winning at least half its rounds, else 1.
pub fn drill_pay(hits: usize, rounds: usize) -> u32 {
    if hits * 2 >= rounds { 2 } else { 1 }
}

/// "1 coin", "4 coins".
pub fn coins(n: u32) -> String {
    if n == 1 { "1 coin".into() } else { format!("{n} coins") }
}

/// The kinds of egg. Only the Plain egg is free.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EggKind {
    /// Today's odds.
    #[default]
    Plain,
    /// Half as many Commons, twice as many Uncommons.
    Speckled,
    /// No Commons; Rare and rarer three times as likely.
    Glowing,
    /// Rare and rarer only, and Legendaries five times as likely.
    Ancient,
    /// Certain to hatch this species, which has hatched before.
    Kindred(Species),
    /// A secret monster that has hatched before, in any weather.
    Secret,
}

impl EggKind {
    /// The shop's egg rows, in order. The Kindred row's species is a
    /// stand-in: the player picks one after choosing the row.
    pub const ROWS: [EggKind; 6] = [
        EggKind::Plain,
        EggKind::Speckled,
        EggKind::Glowing,
        EggKind::Ancient,
        EggKind::Kindred(Species::FIRST),
        EggKind::Secret,
    ];

    pub fn name(self) -> &'static str {
        match self {
            EggKind::Plain => "Plain Egg",
            EggKind::Speckled => "Speckled Egg",
            EggKind::Glowing => "Glowing Egg",
            EggKind::Ancient => "Ancient Egg",
            EggKind::Kindred(_) => "Kindred Egg",
            EggKind::Secret => "Secret Egg",
        }
    }

    /// What it does, for the shop's footer.
    pub fn blurb(self) -> &'static str {
        match self {
            EggKind::Plain => "Free. Gild one for a shiny",
            EggKind::Speckled => "Fewer commons, more uncommons",
            EggKind::Glowing => "No commons. Rares x3",
            EggKind::Ancient => "Rares and up. Legendary x5",
            EggKind::Kindred(_) => "A monster you've hatched",
            EggKind::Secret => "A secret monster, any weather",
        }
    }

    /// The price, without gilding. A Kindred Egg costs more for rarer
    /// monsters.
    pub fn price(self) -> u32 {
        match self {
            EggKind::Plain => 0,
            EggKind::Speckled => 25,
            EggKind::Glowing => 60,
            EggKind::Ancient => 150,
            EggKind::Secret => 120,
            EggKind::Kindred(s) => match s.rarity() {
                "Common" => 30,
                "Uncommon" => 50,
                "Rare" => 80,
                "Very rare" => 120,
                _ => 200,
            },
        }
    }

    /// Weight multiplier, in tenths, for a species this egg can hatch; 0
    /// leaves it out. Which species an egg can hatch at all is `Nest::pool`.
    pub fn factor(self, s: Species) -> u32 {
        match (self, s.rarity()) {
            (EggKind::Plain, _) => 10,
            (EggKind::Kindred(k), _) => if k == s { 10 } else { 0 },
            (EggKind::Secret, r) => if r == "Secret" { 10 } else { 0 },
            (_, "Secret") => 0,
            (EggKind::Speckled, "Common") => 5,
            (EggKind::Speckled, "Uncommon") => 20,
            (EggKind::Speckled, _) => 10,
            (EggKind::Glowing, "Common") => 0,
            (EggKind::Glowing, "Uncommon") => 10,
            (EggKind::Glowing, _) => 30,
            (EggKind::Ancient, "Common" | "Uncommon") => 0,
            (EggKind::Ancient, "Legendary") => 50,
            (EggKind::Ancient, _) => 10,
        }
    }

    /// Whether `s` can go in a Kindred Egg: a monster that has hatched, but
    /// not a secret (that's the Secret Egg) or a Legendary (that's luck).
    pub fn kindred_ok(j: &Journal, s: Species) -> bool {
        j.species.contains(&s) && !s.info().secret && s.rarity() != "Legendary"
    }

    /// The egg's palette in `sprites.txt`.
    pub fn palette(self) -> &'static str {
        match self {
            EggKind::Plain => "common",
            EggKind::Speckled => "egg_speckled",
            EggKind::Glowing => "egg_glowing",
            EggKind::Ancient => "egg_ancient",
            EggKind::Kindred(_) => "egg_kindred",
            EggKind::Secret => "egg_secret",
        }
    }

    /// Whether `self` is the same row of the shop as `other`.
    pub fn same_row(self, other: EggKind) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

/// An egg: its kind, and whether it's gilded (better shiny odds).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(default)]
pub struct Egg {
    pub kind: EggKind,
    pub gilded: bool,
}

impl Egg {
    pub fn price(self) -> u32 {
        self.kind.price() + if self.gilded { GILD_PRICE } else { 0 }
    }

    /// "Gilded Glowing Egg".
    pub fn name(self) -> String {
        if self.gilded { format!("Gilded {}", self.kind.name()) } else { self.kind.name().into() }
    }

    /// The palettes to draw it with.
    pub fn palettes(self) -> Vec<&'static str> {
        let mut chain = Vec::new();
        if self.gilded {
            chain.push("egg_gilded");
        }
        chain.push(self.kind.palette());
        chain
    }
}

/// Something that isn't an egg, kept once bought.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Item {
    /// The unlock of a species whose unlock is `bought`.
    Monster(Species),
}

/// Something the shop sells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ware {
    Egg(Egg),
    /// The unlock of a monster sold in the shop (the Strange Chest).
    Monster(Species),
}

impl Ware {
    pub fn price(self) -> u32 {
        match self {
            Ware::Egg(e) => e.price(),
            Ware::Monster(s) => match &s.info().unlock {
                Some(Unlock::Bought { price, .. }) => *price,
                _ => 0,
            },
        }
    }

    pub fn name(self) -> String {
        match self {
            Ware::Egg(e) => e.name(),
            Ware::Monster(s) => match &s.info().unlock {
                Some(Unlock::Bought { name, .. }) => name.clone(),
                _ => s.info().name.clone(),
            },
        }
    }
}

/// Species sold in the shop, in bestiary order. A secret one stays off the
/// shelf until it's been revealed.
pub fn monsters(j: &Journal) -> Vec<Species> {
    Species::all()
        .filter(|s| matches!(s.info().unlock, Some(Unlock::Bought { .. })))
        .filter(|&s| j.reveals(s))
        .collect()
}

/// The rows of the EGGS tab. The Secret Egg stays hidden until a secret
/// monster has been revealed.
pub fn egg_rows(j: &Journal) -> Vec<EggKind> {
    EggKind::ROWS.into_iter().filter(|&k| k != EggKind::Secret || j.knows_secrets()).collect()
}

/// Species the player can put in a Kindred Egg, in bestiary order.
pub fn kindred(j: &Journal) -> Vec<Species> {
    Species::all().filter(|&s| EggKind::kindred_ok(j, s)).collect()
}

/// Why `ware` can't be bought right now, if it can't, leaving coins aside.
/// `weather` is the weather now, which a few eggs depend on.
pub fn unavailable(j: &Journal, ware: Ware, weather: Weather) -> Option<&'static str> {
    match ware {
        Ware::Egg(egg) => {
            let kind = egg.kind;
            if kind == EggKind::Plain && !egg.gilded {
                return Some("Plain eggs are free");
            }
            if kind == EggKind::Secret && !j.species.iter().any(|s| s.info().secret) {
                return Some("Hatch a secret monster first");
            }
            if let EggKind::Kindred(s) = kind {
                if !EggKind::kindred_ok(j, s) {
                    return Some("Hatch one of those first");
                }
            }
            if j.nest().pool(weather, kind).is_empty() {
                return Some(match kind {
                    EggKind::Ancient => "Unlock a rare monster first",
                    _ => "Nothing to hatch yet",
                });
            }
            if j.next_egg.is_some() {
                return Some("An egg is already waiting");
            }
            None
        }
        Ware::Monster(s) => {
            if !matches!(s.info().unlock, Some(Unlock::Bought { .. })) {
                Some("Not for sale")
            } else if j.unlocked.contains(&s) || j.owned.contains(&Item::Monster(s)) {
                Some("Already unlocked")
            } else {
                None
            }
        }
    }
}

/// Buy `ware`: take the coins and keep it. A bought egg waits in the journal
/// for the next egg to be laid (see `Journal::take_egg`); a bought monster
/// unlocks the next time `Journal::unlock` runs. Says why not on failure.
pub fn buy(j: &mut Journal, ware: Ware, weather: Weather) -> Result<(), &'static str> {
    if let Some(why) = unavailable(j, ware, weather) {
        return Err(why);
    }
    let price = ware.price();
    if j.coins < price {
        return Err("Not enough coins!");
    }
    j.coins -= price;
    j.counts.spent += price;
    match ware {
        Ware::Egg(egg) => j.next_egg = Some(egg),
        Ware::Monster(s) => {
            j.owned.insert(Item::Monster(s));
        }
    }
    Ok(())
}

/// A question the shop asks before a purchase.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prompt {
    /// Gild an egg of this kind, or not.
    Gild(EggKind),
    /// Buy this, which costs more than `CONFIRM_OVER`.
    Confirm(Ware),
}

impl Prompt {
    /// The question, on two lines.
    pub fn lines(self) -> [String; 2] {
        match self {
            Prompt::Gild(kind) => [
                format!("GILD THE {}?", kind.name().to_uppercase()),
                format!("+{GILD_PRICE}: SHINY 1 IN {GILDED_SHINY_ODDS}"),
            ],
            Prompt::Confirm(ware) => [ware.name().to_uppercase(), format!("BUY FOR {}?", ware.price())],
        }
    }

    /// Its buttons: a label, and what that button buys (None backs out).
    pub fn choices(self) -> Vec<(String, Option<Ware>)> {
        match self {
            Prompt::Gild(EggKind::Plain) => {
                let gilded = Egg { kind: EggKind::Plain, gilded: true };
                vec![(format!("YES {}", gilded.price()), Some(Ware::Egg(gilded))), ("NO".into(), None)]
            }
            Prompt::Gild(kind) => {
                let (gilded, plain) = (Egg { kind, gilded: true }, Egg { kind, gilded: false });
                vec![
                    (format!("YES {}", gilded.price()), Some(Ware::Egg(gilded))),
                    (format!("NO {}", plain.price()), Some(Ware::Egg(plain))),
                    ("BACK".into(), None),
                ]
            }
            Prompt::Confirm(ware) => vec![("YES".into(), Some(ware)), ("NO".into(), None)],
        }
    }
}

/// The chances, highest first, of what an egg of `kind` would hatch into now,
/// worked out as `Nest::pick` picks. Each is a whole percentage, at least 1.
pub fn odds(nest: &Nest, weather: Weather, kind: EggKind) -> Vec<(Species, u32)> {
    if let Some(s) = nest.first(weather, kind) {
        return vec![(s, 100)];
    }
    let mut pool = nest.pool(weather, kind);
    let total: u32 = pool.iter().map(|(_, w)| w).sum();
    pool.sort_by_key(|(_, w)| std::cmp::Reverse(*w));
    pool.into_iter().map(|(s, w)| (s, ((w * 100 + total / 2) / total.max(1)).max(1))).collect()
}

/// A field that falls back to its default when it names a species that
/// isn't loaded (from a mod that has since been removed), so an egg of that
/// species doesn't make the whole save look damaged.
pub fn or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    match serde_json::from_value(Value::deserialize(d)?) {
        Ok(t) => Ok(t),
        Err(e) if e.to_string().starts_with(crate::species::UNKNOWN) => Ok(T::default()),
        Err(e) => Err(D::Error::custom(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Pet, Phase};
    use std::collections::BTreeSet;

    fn named(id: &str) -> Species {
        Species::named(id)
    }

    /// A journal that has hatched (and so unlocked) `ids`.
    fn journal(ids: &[&str], coins: u32) -> Journal {
        let mut j = Journal { coins, ..Journal::default() };
        for id in ids {
            j.species.insert(named(id));
            j.unlocked.insert(named(id));
        }
        j
    }

    fn hatches(nest: &Nest, weather: Weather, egg: Egg) -> BTreeSet<Species> {
        (0..2000).map(|_| nest.pick(weather, egg)).collect()
    }

    fn egg(kind: EggKind) -> Egg {
        Egg { kind, gilded: false }
    }

    #[test]
    fn games_and_drills_pay_by_score() {
        assert_eq!(game_pay(0, 5), 1);
        assert_eq!(game_pay(3, 5), 3);
        assert_eq!(game_pay(4, 5), 4);
        assert_eq!(game_pay(5, 5), 8, "5 and 3 more for a perfect game");
        assert_eq!(game_pay(0, 0), 1);
        assert_eq!((drill_pay(0, 3), drill_pay(1, 3), drill_pay(2, 3), drill_pay(3, 3)), (1, 1, 2, 2));
        assert_eq!((coins(1), coins(4)), ("1 coin".to_string(), "4 coins".to_string()));
    }

    #[test]
    fn buying_takes_the_coins_and_keeps_the_egg() {
        let mut j = journal(&["Goblin", "Slime", "Kobold", "Orc"], 100);
        let speckled = Ware::Egg(Egg { kind: EggKind::Speckled, gilded: true });
        assert_eq!(buy(&mut j, speckled, Weather::Clear), Ok(()));
        assert_eq!((j.coins, j.counts.spent), (35, 65));
        assert_eq!(j.next_egg, Some(Egg { kind: EggKind::Speckled, gilded: true }));

        // One waiting egg at a time.
        assert_eq!(buy(&mut j, Ware::Egg(egg(EggKind::Speckled)), Weather::Clear), Err("An egg is already waiting"));
        j.next_egg = None;
        assert_eq!(buy(&mut j, Ware::Egg(egg(EggKind::Glowing)), Weather::Clear), Err("Not enough coins!"));
        assert_eq!(j.coins, 35, "nothing taken");
        assert_eq!(buy(&mut j, Ware::Egg(egg(EggKind::Plain)), Weather::Clear), Err("Plain eggs are free"));
    }

    #[test]
    fn eggs_need_something_to_hatch() {
        let mut j = journal(&["Goblin", "Slime", "Kobold"], 1000);
        let try_egg = |j: &Journal, kind| unavailable(j, Ware::Egg(egg(kind)), Weather::Clear);
        assert_eq!(try_egg(&j, EggKind::Ancient), Some("Unlock a rare monster first"));
        assert_eq!(try_egg(&j, EggKind::Secret), Some("Hatch a secret monster first"));
        assert_eq!(try_egg(&j, EggKind::Kindred(named("Troll"))), Some("Hatch one of those first"));
        assert_eq!(try_egg(&j, EggKind::Glowing), None, "the Kobold is uncommon");
        j.unlocked.insert(named("Troll"));
        assert_eq!(try_egg(&j, EggKind::Ancient), None);
        // Neither secrets nor legendaries go in Kindred Eggs.
        for id in ["Wraith", "Dragon"] {
            j.species.insert(named(id));
            assert_eq!(try_egg(&j, EggKind::Kindred(named(id))), Some("Hatch one of those first"));
        }
        assert_eq!(try_egg(&j, EggKind::Secret), None, "a secret has hatched");
        assert_eq!(kindred(&j), [named("Goblin"), named("Slime"), named("Kobold")]);
    }

    #[test]
    fn the_strange_chest_unlocks_the_mimic() {
        let mimic = named("Mimic");
        assert_eq!(monsters(&Journal::default()), [mimic]);
        let chest = Ware::Monster(mimic);
        assert_eq!((chest.price(), chest.name()), (150, "Strange Chest".to_string()));
        let mut j = journal(&[], 149);
        assert_eq!(buy(&mut j, chest, Weather::Clear), Err("Not enough coins!"));
        j.coins = 150;
        assert_eq!(buy(&mut j, chest, Weather::Clear), Ok(()));
        assert_eq!(j.unlock(), [mimic]);
        assert_eq!(buy(&mut j, chest, Weather::Clear), Err("Already unlocked"));
        assert_eq!(buy(&mut j, Ware::Monster(named("Orc")), Weather::Clear), Err("Not for sale"));
    }

    #[test]
    fn each_egg_hatches_its_tiers() {
        let (gob, kob, troll, dragon, wraith) =
            (named("Goblin"), named("Kobold"), named("Troll"), named("Dragon"), named("Wraith"));
        let mut j = journal(&["Goblin", "Slime", "Kobold", "Troll", "Wraith"], 0);
        j.unlocked.insert(dragon);
        let nest = j.nest();
        let w = Weather::Clear;

        // Paid eggs leave secrets out; the Plain egg still hatches them.
        assert!(hatches(&nest, w, egg(EggKind::Plain)).contains(&wraith));
        for kind in [EggKind::Speckled, EggKind::Glowing, EggKind::Ancient] {
            assert!(!hatches(&nest, w, egg(kind)).contains(&wraith), "{kind:?}");
        }
        assert!(!hatches(&nest, w, egg(EggKind::Glowing)).contains(&gob), "no commons");
        assert_eq!(hatches(&nest, w, egg(EggKind::Ancient)), BTreeSet::from([troll, dragon]));
        assert_eq!(hatches(&nest, w, egg(EggKind::Kindred(kob))), BTreeSet::from([kob]));

        // The odds the shop shows: weights 21, 21, 14, 6, 1 scaled by
        // 0.5, 0.5, 2, 1, 1 make 10.5, 10.5, 28, 6, 1 of 56. Each is
        // rounded, so they add up to about 100.
        let speckled = odds(&nest, w, EggKind::Speckled);
        assert_eq!(speckled, [(kob, 50), (gob, 19), (named("Slime"), 19), (troll, 11), (dragon, 2)]);
        assert_eq!(odds(&nest, w, EggKind::Ancient), [(troll, 55), (dragon, 45)], "6 and 1 x 5");
    }

    #[test]
    fn the_secret_egg_hatches_secrets_seen_before_in_any_weather() {
        let storm = named("Storm");
        let mut j = journal(&["Goblin"], 0);
        j.species.insert(storm);
        let nest = j.nest();
        // Plain eggs only hatch a Storm Elemental in a storm...
        assert!(!hatches(&nest, Weather::Clear, egg(EggKind::Plain)).contains(&storm));
        // ...but the Secret Egg hatches one on a clear day, and nothing else.
        assert_eq!(hatches(&nest, Weather::Clear, egg(EggKind::Secret)), BTreeSet::from([storm]));
        assert_eq!(odds(&nest, Weather::Clear, EggKind::Secret), [(storm, 100)]);
    }

    #[test]
    fn a_new_secret_beats_only_a_plain_egg() {
        let wraith = named("Wraith");
        let mut j = journal(&["Goblin", "Slime", "Kobold"], 0);
        j.unlocked.insert(wraith);
        let nest = j.nest();
        assert_eq!(nest.pick(Weather::Clear, Egg { kind: EggKind::Plain, gilded: true }), wraith);
        assert_eq!(odds(&nest, Weather::Clear, EggKind::Plain), [(wraith, 100)]);
        assert!(!hatches(&nest, Weather::Clear, egg(EggKind::Speckled)).contains(&wraith));

        // So a bought egg waits until the secret has had its egg.
        j.next_egg = Some(egg(EggKind::Speckled));
        assert_eq!(j.take_egg(), Egg::default());
        assert!(j.next_egg.is_some());
        j.species.insert(wraith);
        assert_eq!(j.take_egg(), egg(EggKind::Speckled));
        assert_eq!(j.next_egg, None);
        assert_eq!(j.take_egg(), Egg::default());
    }

    #[test]
    fn gilded_eggs_are_often_shiny() {
        let mut nest = Nest::default();
        nest.open.insert(named("Goblin"));
        let shinies = |gilded| {
            (0..4000)
                .filter(|_| {
                    let mut p = Pet::new_egg();
                    p.nest = nest.clone();
                    p.egg.gilded = gilded;
                    p.egg_left = 0.0;
                    p.tick(0.1, &mut Vec::new());
                    assert_eq!(p.phase, Phase::Alive);
                    p.shiny
                })
                .count()
        };
        let (plain, gilded) = (shinies(false), shinies(true));
        assert!((20..=150).contains(&plain), "1 in 50: {plain}");
        assert!((350..=650).contains(&gilded), "1 in 8: {gilded}");
    }

    #[test]
    fn eggs_round_trip_and_forget_removed_species() {
        let e = Egg { kind: EggKind::Kindred(named("Troll")), gilded: true };
        let json = serde_json::to_string(&e).unwrap();
        assert_eq!(json, r#"{"kind":{"Kindred":"Troll"},"gilded":true}"#);
        assert_eq!(serde_json::from_str::<Egg>(&json).unwrap(), e);

        #[derive(Deserialize)]
        struct Holder {
            #[serde(deserialize_with = "or_default")]
            egg: Egg,
        }
        let h: Holder = serde_json::from_str(r#"{"egg": {"kind": {"Kindred": "Wyvern"}, "gilded": true}}"#).unwrap();
        assert_eq!(h.egg, Egg::default());
        assert!(serde_json::from_str::<Holder>(r#"{"egg": {"kind": 7}}"#).is_err(), "other damage is still damage");
    }

    #[test]
    fn prompts_offer_gilding() {
        let gild = Prompt::Gild(EggKind::Glowing).choices();
        assert_eq!(gild.len(), 3);
        assert_eq!(gild[0], ("YES 100".to_string(), Some(Ware::Egg(Egg { kind: EggKind::Glowing, gilded: true }))));
        assert_eq!(gild[1].0, "NO 60");
        assert_eq!(gild[2].1, None);
        assert_eq!(Prompt::Gild(EggKind::Plain).choices().len(), 2, "a plain egg is only worth buying gilded");
        // Every prompt line fits in the box.
        for kind in EggKind::ROWS {
            for line in Prompt::Gild(kind).lines() {
                assert!(crate::art::text_width(&line) <= crate::screens::PROMPT_RECT.w - 4.0, "{line}");
            }
        }
    }
}
