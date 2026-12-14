//! Desktop notifications: tell the player when the pet needs them while the
//! game window is in the background (minimised or not focused).

use crate::pet::Pet;
use crate::platform;
use crate::scene::need;

/// Remembers the pet's last need, so a notification goes out only when a
/// new one comes up: a need already there when the window was left has
/// been seen.
#[derive(Default)]
pub struct Notices {
    last: Option<&'static str>,
}

impl Notices {
    /// Notify about a new need, if the window is `away` and notifications
    /// are `on`. Called once a frame.
    pub fn update(&mut self, pet: &Pet, away: bool, on: bool) {
        if let Some(body) = self.check(pet, away) {
            if on {
                platform::notify(&pet.name, &body);
            }
        }
    }

    /// The notification for the pet's need, if it is new and the window is away.
    fn check(&mut self, pet: &Pet, away: bool) -> Option<String> {
        let now = need(pet);
        let was = std::mem::replace(&mut self.last, now);
        if !away || now == was {
            return None;
        }
        now.map(|n| describe(n, &pet.name))
    }

    /// Notify about something that happened (a death, an evolution) if the
    /// window is `away` and notifications are `on`.
    pub fn event(&self, name: &str, body: &str, away: bool, on: bool) {
        if away && on {
            platform::notify(name, body);
        }
    }
}

/// What a need (as the thought bubble shows it) means, for a notification.
fn describe(need: &str, name: &str) -> String {
    match need {
        "skull" => format!("{name} is sick! Give meds."),
        "meat" => format!("{name} is hungry."),
        "poop" => format!("{name} needs cleaning up."),
        "sweat" => format!("{name} is bored and wants to play."),
        _ => format!("{name} needs you."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Phase;

    fn hatched() -> Pet {
        let mut pet = Pet::new_egg();
        pet.phase = Phase::Alive;
        pet.name = "Grub".into();
        (pet.hunger, pet.happy, pet.hygiene, pet.poops) = (80.0, 80.0, 80.0, 0);
        pet
    }

    #[test]
    fn only_new_needs_while_away() {
        let mut pet = hatched();
        let mut n = Notices::default();
        assert_eq!(n.check(&pet, true), None);

        // A need that comes up while you're watching isn't sent later.
        pet.hunger = 10.0;
        assert_eq!(n.check(&pet, false), None);
        assert_eq!(n.check(&pet, true), None);

        // A new, more pressing one is.
        pet.sick = true;
        assert_eq!(n.check(&pet, true).as_deref(), Some("Grub is sick! Give meds."));
        assert_eq!(n.check(&pet, true), None);

        // Cured but still hungry: hunger is new again.
        pet.sick = false;
        assert_eq!(n.check(&pet, true).as_deref(), Some("Grub is hungry."));
    }

    #[test]
    fn asleep_pets_need_nothing() {
        let mut pet = hatched();
        let mut n = Notices::default();
        pet.asleep = true;
        pet.hunger = 10.0;
        assert_eq!(n.check(&pet, true), None);
        pet.asleep = false;
        assert_eq!(n.check(&pet, true).as_deref(), Some("Grub is hungry."));
    }
}
