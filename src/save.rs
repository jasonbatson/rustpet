//! Save file handling.
//!
//! The pet is stored as JSON in `$XDG_DATA_HOME/rustpet/save.json`
//! (normally `~/.local/share/rustpet/save.json`). Every save carries a
//! `"version"` number so later releases can read older files.
//!
//! ## Changing the save format
//!
//! 1. **Adding a field** with a sensible starting value: just add it to `Pet`.
//!    `#[serde(default)]` fills it in from `Pet::new_egg()` when loading an
//!    older file. No version bump is needed.
//! 2. **Renaming, removing, or reinterpreting a field**, or a new field whose
//!    value depends on old data: bump `SAVE_VERSION` and add a step to
//!    `migrate()` that rewrites the JSON from the previous version.
//!
//! Version history:
//! - 0: first release, no `"version"` field.
//! - 1: adds the `"version"` field. No other changes.
//! - 2: life stages, evolution, traits, shiny pets and new species. New fields
//!   with defaults: `lifespan`, `shiny`, `form`, `neglect`, `plays`,
//!   `messes`, `old_age`. Migrated: `growth` starts at the pet's `age`, and
//!   hatched pets get a random `personality`. Pets already old enough evolve
//!   on their first tick.
//! - 3: `old_age: bool` replaced by `death: Option<DeathCause>`, and pets get
//!   a random `id` (a default). The bestiary and graveyard are stored
//!   separately, in `journal.json` (see `journal.rs`).

use crate::pet::{now_secs, Nest, Pet, Speed, Trait, MAX_OFFLINE};
use serde_json::Value;
use std::fmt;
use std::path::{Path, PathBuf};

/// The save format version this build writes.
pub const SAVE_VERSION: u32 = 3;

#[derive(Debug)]
pub enum LoadError {
    /// No save file yet: a first run.
    Missing,
    /// The file exists but can't be read or parsed.
    Corrupt(String),
    /// The file was written by a newer version of the game.
    TooNew(u32),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoadError::Missing => write!(f, "no save file"),
            LoadError::Corrupt(e) => write!(f, "save file is damaged: {e}"),
            LoadError::TooNew(v) => write!(
                f,
                "save file is version {v}, but this build only understands up to {SAVE_VERSION}"
            ),
        }
    }
}

/// A file in the game's data folder, normally `~/.local/share/rustpet/`.
pub fn data_file(name: &str) -> PathBuf {
    crate::platform::data_dir().join(name)
}

pub fn save_path() -> PathBuf {
    data_file("save.json")
}

/// Write JSON to `path` atomically (write a temp file, then rename), logging
/// any failure.
pub fn write_json<T: serde::Serialize>(path: &Path, value: &T) {
    let result = std::fs::create_dir_all(path.parent().unwrap()).and_then(|_| {
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(value).unwrap())?;
        std::fs::rename(tmp, path)
    });
    if let Err(e) = result {
        eprintln!("rustpet: could not save to {}: {e}", path.display());
    }
}

/// Upgrade a save's JSON from version `from` to `SAVE_VERSION`, one step at a time.
fn migrate(mut v: Value, from: u32) -> Result<Value, LoadError> {
    let obj = v
        .as_object_mut()
        .ok_or_else(|| LoadError::Corrupt("not a JSON object".into()))?;
    for version in from..SAVE_VERSION {
        match version {
            // 0 -> 1: only the version field was added.
            0 => {}
            // 1 -> 2: growth is tracked separately from age, and pets have traits.
            1 => {
                let age = obj.get("age").cloned().unwrap_or(Value::from(0.0));
                obj.insert("growth".into(), age);
                if obj.get("phase").and_then(Value::as_str) != Some("Egg") {
                    let t = serde_json::to_value(Trait::random()).expect("trait serializes");
                    obj.insert("personality".into(), t);
                }
            }
            // 2 -> 3: the old-age flag becomes a cause of death.
            2 => {
                if obj.remove("old_age").and_then(|v| v.as_bool()) == Some(true) {
                    obj.insert("death".into(), Value::from("OldAge"));
                }
            }
            // Add future steps here, e.g.
            // 3 => { obj.insert("weight".into(), Value::from(50)); }
            _ => unreachable!("missing migration from save version {version}"),
        }
    }
    obj.insert("version".into(), Value::from(SAVE_VERSION));
    Ok(v)
}

/// Parse save file contents of any supported version.
pub fn parse(data: &[u8]) -> Result<Pet, LoadError> {
    let raw: Value = serde_json::from_slice(data).map_err(|e| LoadError::Corrupt(e.to_string()))?;
    let version = match raw.get("version") {
        None => 0,
        Some(v) => v
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .ok_or_else(|| LoadError::Corrupt("bad version field".into()))?,
    };
    if version > SAVE_VERSION {
        return Err(LoadError::TooNew(version));
    }
    let upgraded = migrate(raw, version)?;
    serde_json::from_value(upgraded).map_err(|e| LoadError::Corrupt(e.to_string()))
}

/// Move an unusable save out of the way so starting a new egg can't overwrite
/// it. Returns where it went.
pub fn back_up(path: &Path) -> Option<PathBuf> {
    let dest = path.with_extension(format!("json.bak-{}", now_secs()));
    std::fs::rename(path, &dest).ok().map(|_| dest)
}

/// Load the saved pet and catch it up on the time that passed while the game
/// was closed. Returns the pet and how many seconds were simulated.
///
/// If the file is damaged or from a newer version, it is renamed to
/// `save.json.bak-<time>` first, so it is never overwritten.
/// Load the pet and catch up on the time it was away. `sheltered`, `speed`
/// and `nest` come from the journal and apply while catching up.
pub fn load(sheltered: bool, speed: Speed, nest: Nest) -> Result<(Pet, u64), LoadError> {
    let path = save_path();
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(LoadError::Missing),
        Err(e) => return Err(LoadError::Corrupt(e.to_string())),
    };
    let mut pet = parse(&data).inspect_err(|e| {
        eprintln!("rustpet: {e}");
        match back_up(&path) {
            Some(dest) => eprintln!("rustpet: old save kept at {}", dest.display()),
            None => eprintln!("rustpet: could not back up {}", path.display()),
        }
    })?;

    pet.sheltered = sheltered;
    pet.speed = speed;
    pet.nest = nest;
    let away = pet.catch_up(pet.saved_at, now_secs());
    Ok((pet, away))
}

impl Pet {
    /// Apply the time between `from` and `to` (Unix seconds) at the slower
    /// offline pace, as if the game had been closed: after loading a save,
    /// or when the game wasn't running for a while (an Android app in the
    /// background, a laptop asleep). Caps the gap at `MAX_OFFLINE`, and
    /// ignores time going backwards. Returns the seconds applied.
    pub fn catch_up(&mut self, from: u64, to: u64) -> u64 {
        let away = to.saturating_sub(from).min(MAX_OFFLINE);
        // Debug speed only speeds up the running game, not time away.
        let speed = self.speed;
        if speed == Speed::Debug {
            self.speed = Speed::Normal;
        }
        let mut sink = Vec::new();
        self.offline = true;
        for i in 0..away {
            self.set_clock(from + i);
            self.tick(1.0, &mut sink);
            sink.clear();
        }
        self.offline = false;
        self.speed = speed;
        away
    }

    /// Write the pet to disk.
    pub fn save(&mut self) {
        self.saved_at = now_secs();
        self.version = SAVE_VERSION;
        write_json(&save_path(), self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Phase, Species};

    /// A save written by the first release (version 0, no "version" field).
    const V0_SAVE: &str = r#"{
        "phase": "Alive", "species": "Orc", "name": "Grukk", "egg_left": 0.0,
        "age": 1500.0, "hunger": 20.0, "happy": 60.0, "energy": 70.0,
        "hygiene": 40.0, "health": 80.0, "sick": true, "poops": 2,
        "poop_in": null, "asleep": false, "lights_on": true, "saved_at": 1700000000
    }"#;

    #[test]
    fn loads_version_0_save() {
        let pet = parse(V0_SAVE.as_bytes()).unwrap();
        assert_eq!(pet.version, SAVE_VERSION);
        assert_eq!(pet.species, Species::named("Orc"));
        assert_eq!(pet.name, "Grukk");
        assert_eq!(pet.poops, 2);
        assert!(pet.sick);
    }

    #[test]
    fn migrates_version_1_to_2() {
        let v1 = V0_SAVE.replacen('{', r#"{"version": 1,"#, 1);
        let pet = parse(v1.as_bytes()).unwrap();
        assert_eq!(pet.version, SAVE_VERSION);
        assert_eq!(pet.growth, 1500.0);
        assert!(pet.personality.is_some());
        assert_eq!(pet.form, None);
        assert_eq!(pet.messes, 0);
        assert!(!pet.shiny);
    }

    #[test]
    fn old_adult_evolves_after_migration() {
        let old = V0_SAVE.replace(r#""age": 1500.0"#, r#""age": 5000.0"#);
        let mut pet = parse(old.as_bytes()).unwrap();
        let mut ev = Vec::new();
        pet.tick(1.0, &mut ev);
        assert_eq!(pet.form, Some(crate::pet::Form::Common));
        assert_eq!(pet.title(), "Orc Grunt");
    }

    #[test]
    fn migrates_old_age_flag() {
        let v2 = br#"{"version": 2, "phase": "Dead", "species": "Troll", "old_age": true}"#;
        let pet = parse(v2).unwrap();
        assert_eq!(pet.death, Some(crate::pet::DeathCause::OldAge));
        let v2 = br#"{"version": 2, "phase": "Dead", "species": "Troll", "old_age": false}"#;
        assert_eq!(parse(v2).unwrap().death, None);
    }

    #[test]
    fn egg_gets_no_trait_on_migration() {
        let pet = parse(br#"{"version": 1, "phase": "Egg", "egg_left": 5.0}"#).unwrap();
        assert_eq!(pet.personality, None);
    }

    #[test]
    fn round_trip() {
        let mut pet = parse(V0_SAVE.as_bytes()).unwrap();
        pet.version = SAVE_VERSION;
        let json = serde_json::to_vec(&pet).unwrap();
        let back = parse(&json).unwrap();
        assert_eq!(back.version, SAVE_VERSION);
        assert_eq!(back.name, pet.name);
        assert_eq!(back.hunger, pet.hunger);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let pet = parse(br#"{"version": 1, "phase": "Alive", "species": "Slime", "name": "Plip"}"#).unwrap();
        assert_eq!(pet.phase, Phase::Alive);
        assert_eq!(pet.name, "Plip");
        assert_eq!(pet.health, 100.0);
    }

    #[test]
    fn rejects_newer_version() {
        let data = format!(r#"{{"version": {}, "phase": "Egg"}}"#, SAVE_VERSION + 1);
        assert!(matches!(parse(data.as_bytes()), Err(LoadError::TooNew(_))));
    }

    #[test]
    fn rejects_garbage() {
        assert!(matches!(parse(b"not json"), Err(LoadError::Corrupt(_))));
        assert!(matches!(parse(b"[1, 2]"), Err(LoadError::Corrupt(_))));
        assert!(matches!(parse(br#"{"version": "one"}"#), Err(LoadError::Corrupt(_))));
        assert!(matches!(parse(br#"{"species": "Wyvern"}"#), Err(LoadError::Corrupt(_))));
    }

    #[test]
    fn catch_up_ignores_time_going_backwards_and_caps_long_gaps() {
        let mut pet = Pet::new_egg();
        let start = 1_700_000_000;
        assert_eq!(pet.catch_up(start, start - 600), 0);
        assert_eq!(pet.catch_up(start, start + 90), 90);
        assert_eq!(pet.catch_up(start, start + 10 * MAX_OFFLINE), MAX_OFFLINE);
        assert!(!pet.offline);
    }

    #[test]
    fn catch_up_restores_debug_speed() {
        let mut pet = Pet::new_egg();
        pet.speed = Speed::Debug;
        pet.catch_up(1_700_000_000, 1_700_000_010);
        assert_eq!(pet.speed, Speed::Debug);
    }
}
