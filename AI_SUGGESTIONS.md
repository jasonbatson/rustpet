# AI Suggestions for RustPet

Ideas for features and improvements. They're grouped by theme, and each one has
a rough size estimate:
**S** = an evening, **M** = a weekend, **L** = a bigger project.

The "Where to start" section at the end lists a few good first picks.

---

## 1. Monsters and growth

### ~~Evolution branches based on care (M)~~ ✅ Done
Right now a baby simply grows into an adult. Digimon-style branching would make
how you care for the pet matter:
- A well-cared-for Goblin becomes a **Goblin Chieftain** (crown, cape).
- A neglected Goblin becomes a **Gremlin** (scruffy, mischievous).
- A Goblin that plays a lot becomes a **Goblin Shaman** (staff, war paint).

Track a few hidden counters such as care mistakes, total play, and time spent
dirty or hungry, then choose the form when the pet grows up. Each species needs
2–3 extra sprites.

### ~~More life stages (S–M)~~ ✅ Done
Add a **Teen** stage between Baby and Adult, and maybe an **Elder** stage after
a few days. Elders could move more slowly and sleep more. That gives a natural
end to a life besides neglect.

### ~~More species (S each)~~ ✅ Done
The sprite format makes new monsters cheap to add. Good candidates:
- **Skeleton**: doesn't need food, but gets "dusty" quickly
- **Imp**: mischievous, sometimes knocks things over
- **Mimic**: disguised as a chest, a very rare hatch
- **Mushroom-folk (Myconid)**: grows faster in the dark
- **Baby Dragon**: legendary, about 1% chance, with special needs

### ~~Shiny and colour variants (S)~~ ✅ Done
Give each hatch a small chance (say 1 in 50) of using an alternate palette,
such as a golden Goblin or a pink Slime. Show a sparkle when it hatches. The
palette system already supports this.

### ~~Personality traits (M)~~ ✅ Done
Roll one trait at hatch time, such as Glutton, Lazy, Playful or Neat, on top of
the species temperament. Two Goblins would then behave differently.

### ~~Secret monsters (M)~~ ✅ Done
Some monsters only hatch after an unlock condition, which gives long-term
players new goals. Locked species show as `???` in the bestiary with a hint
on how to unlock them. When a secret one unlocks, the game says so and the
next egg is certain to hold it.

*Done: **Wraith** (bury 5 monsters), **Golem** (reach 15 forms) and **Storm
Elemental** (hatch an egg during a storm), each with four adult forms, three
mastery forms, a shiny palette and a favourite food. `flags secret` in
`species.txt` marks them.*

### ~~Unlocks for the original monsters (M)~~ ✅ Done
Only Goblins, Slimes and Kobolds hatch at first; the rest unlock through
different parts of the game. The `unlock` key (also for mods) takes graves,
species, forms, achievements, care counts, a form, a mastery, a night hatch
or the weather.

*Done: Skeleton (bury a monster), Orc (10 drills), Imp (a neglected adult),
Myconid (an egg hatching at night), Troll (cure 10 sicknesses), Mimic (8
achievements), Baby Dragon (raise a Wyrmcaller, then its usual 1%). Unlike
secret monsters, an unlocked original joins the pool at its normal odds:
guaranteed hatches are kept for secrets. The journal (version 2) keeps every
monster a player had already hatched unlocked. Not done: a "NEW" marker in the
bestiary for a fresh unlock, besides the flashing book icon, and moving the
Mimic's unlock to coins once the shop exists.*

### More secret monsters (S each)
The `unlock` key makes more of these cheap. Ideas, by kind of condition:
- **Collection**: a **Gem Sprite** for seeing 3 shinies (needs a
  `shinies <n>` condition), a **Doppelganger** for reaching 40 forms
  (`forms 40` works today; the Golem takes 15).
- **Graveyard and legacy**: a **Phoenix** for a pet that dies of old age at
  full Health (rebirth), a clingy ghost for a pet that died of loneliness.
  These need a condition on how a pet died (`death old_age` and so on).
- **Mastery**: a **Minotaur** for Strength mastery on 3 species, a
  **Familiar** (floating cat or owl) for Magic mastery on 3, and a top-tier
  monster for the Grand Master achievement. `mastery <Id> <stat>` covers one
  species; these need counts across species.
- **More hatch conditions**: a **Yeti** for hatching in winter snow
  (`weather snow` works today), a **Will-o'-wisp** for hatching at dusk (only
  `hatch night` exists so far; other times of day, or seasons, would need
  adding).
- **Care counters**: a **Glutton** blob for 500 lifetime feeds (`fed 500`), a
  **Dust Bunny** for 200 clean-ups (`cleaned 200`). Both work today.

### Secret monster polish (S–M)
- **Egg hints**: while you warm an egg that could hatch a secret monster, show
  a sign ("The egg crackles with static..." during a storm), so a hatch
  condition doesn't feel random.
- **A secret egg sprite**: a different egg when the next hatch is certain to
  be a newly unlocked monster.
- ~~**Backgrounds** for the Wraith, Golem and Storm Elemental~~ ✅ Done: the
  Haunted Ruin, Stone Quarry and Storm Cliff, and the picker now shows four
  thumbnails a row. Two other mock-ups weren't built: a **Moonlit Chapel**
  (indoors, a stained-glass window throwing moonbeams over broken pews) and
  a **Rune Sanctum** (indoors, rune-banded pillars, a carved stone face and a
  glowing rune circle). They'd suit mastery forms or a future unlock.
- **Achievements**: "Hatch all three secret monsters", or one for each.
- **Legacy eggs** (see Breeding, Section 5): what the last pet became raises
  the odds of a related egg, such as more undead eggs after a Lich.
- **Storm Elemental**: it was meant to grow restless on long clear spells, but
  that needs a weather-streak mechanic, so it only loves the rain for now.

---

## 2. Gameplay depth

### ~~Food variety (M)~~ ✅ Done
Replace the single Feed button with a small menu:
- **Meat**: lots of Food
- **Fruit**: less Food, a little Health
- **Sweets**: lots of Fun, but feeding too many causes weight gain or a sick
  tummy
- **Species favourites**: Trolls love rocks, Slimes love jelly

Add a **Weight** stat so overfeeding has a cost, as in the original Tamagotchi.

*Done: Feed opens a menu of meat, fruit, sweets and a favourite for each species, and too much weight makes a pet chubby. Sweets give a tummy ache rather than weight gain alone.*

### ~~Mini-games for Play (M–L)~~ ✅ Done
Make Play an actual game instead of an instant boost:
- **Guess the direction**: will the pet go left or right? (the Tamagotchi classic)
- **Catch**: move the pet to catch falling food or coins
- **Rock-Paper-Club**: rock-paper-scissors with a fantasy twist
- **Whack-a-Rat**: tap rats that pop out of holes

Better scores give more Fun, and winning earns coins.

*Done: Play opens a menu of the four games (`games.rs`), and training moved
to its own Train button. Rock-Paper-Club is rock, scroll and club. Fun goes
from +10 to +25 with the score. Not done: coins, which wait for the shop.*

### Discipline and attention calls (M)
Sometimes the pet asks for attention when it doesn't really need anything
(a fake call). Scolding it then builds a **Discipline** stat. A
well-disciplined pet refuses food less often and is more likely to evolve into
a better form. Missing real calls counts as a care mistake.

### ~~Training and stats (L)~~ ✅ Done
Add RPG stats (Strength, Speed, Magic) that rise through training mini-games.
This sets up battles (see Section 5) and makes the RPG-monster theme matter.

*Done: Train opens a menu with three drills: Lift (timing), Dash (reaction) and Spell (memory). Each species has a talent in `species.txt`. Until battles exist, Strength makes effort cheaper, Speed makes the pet walk faster and Magic speeds healing. Two achievements reward training. Stats aren't kept in the graveyard yet.*

### ~~Mastery evolutions (L)~~ ✅ Done
A second evolution during adulthood: an adult that trains a stat to 60
evolves into that stat's specialist form, each with a body sprite of its own.

*Done: 30 mastery forms (`masters` in `species.txt`, looks with `body` in
`sprites.txt`), a MASTERY tab in the bestiary, the graveyard shows mastery
forms, and two achievements (Master, Grand Master). Not done: a "Paragon"
form for all three stats at 60, and a mastery that changes anything in play;
battles could give each mastery a signature move.*

### Coins and a shop (M)
Earn coins from mini-games, or slowly over time while the pet is happy. Spend
them on food, toys, medicine, decorations, and hats. Limited Meds would make
sickness more serious.

### Toys and items (S–M)
Put items in the play area that the pet uses on its own: a ball it kicks
around, a bone it chews, a bed it naps in. These add life to idle moments.

---

## 3. Atmosphere and presentation

### ~~Sound and music (M)~~ ✅ Done
macroquad's audio feature is currently turned off. Possible additions:
- Short chiptune sounds for button presses, eating, hatching, poop, and alerts
- A gentle alert beep when the pet needs something (the classic Tamagotchi beep)
- An optional looping background tune, with a mute toggle

Sounds can be generated in code (square waves) to keep the "no asset files"
approach.

### ~~Real day/night cycle (S)~~ ✅ Done
Tie the sky colour to the computer's clock: dawn, day, dusk, and night. Pets
could get sleepy around their bedtime instead of only when Energy is low.

### ~~Weather and seasons (M)~~ ✅ Done
Rain, snow in winter, falling leaves in autumn. Monsters could react, for
example a Slime enjoying the rain or a Kobold shivering in snow.

### More animations (M)
- A proper 2-frame walk cycle (it's currently a bob)
- Expressions such as happy eyes, angry brows, and a sad mouth, swapped in by mood
- Species-specific idle animations: the Slime squishes, the Troll scratches its
  head, the Kobold wags its tail
- A hatching sequence where shell pieces fly off

### ~~Backgrounds per species (S)~~ ✅ Done
Goblins in a cave, Orcs in a war camp, Slimes in a swamp, Trolls under a
bridge, Kobolds in a mine. Alternatively, the player could choose the scenery
or buy it in the shop.

### Hats and cosmetics (S–M)
A 16×16 overlay sprite drawn on top of the pet. Cheap to add and very
charming.

---

## 4. Quality of life

### ~~Desktop notifications (S)~~ ✅ Done
Send a KDE notification (with `notify-send` or the `notify-rust` crate) when the
pet becomes hungry, sick, or poops while the window is minimised.

*Done with `notify-send`, for a new need (sick, hungry, dirty, bored), an
evolution or a death while the window is minimised or unfocused, with an on/off
row in Settings. Not done: Android notifications, which would need the
NotificationManager through JNI and wouldn't fire once the system pauses the app.*

### System tray / "desk pet" mode (M–L)
A tiny always-on-top window, or a tray icon that changes when the pet needs
care. This fits the "pet in your pocket" idea well.

### ~~Background caretaker / offline rules (S)~~ ✅ Done
Currently a pet can die while the game is closed. Possible options:
- A gentler mode where offline time can't reduce Health below 10%
- A **"Daycare"** button that pauses decay while you're away (perhaps at a coin
  cost)

*Done differently: time away now runs at 1/40th pace, so a cared-for pet survives a night away. There is no Health floor or Daycare button.*

### ~~Difficulty / speed settings (S)~~ ✅ Done
Relaxed (slow decay), Normal, and Hardcore (fast decay, deaths are permanent).
A **Debug speed** mode (10× time) would also make testing easier.

### ~~Settings menu (M)~~ ✅ Done
Volume, difficulty, window scale, and a confirm-before-new-egg option. Save it
next to the pet data.

*Done for sound, game speed and background; window scale and confirm-before-new-egg are not.*

### ~~Desktop integration (S)~~ ✅ Done
- An `install` Makefile target that copies the binary to `~/.local/bin`
- A `.desktop` file and a pixel-art app icon (generated from the egg sprite) so
  RustPet appears in the KDE application launcher
- An Arch `PKGBUILD`, to install with `makepkg -si`

*Done for the `install` target (to `$(PREFIX)`), the `.desktop` file and the Baby Dragon icon; there is no `PKGBUILD` yet.*

### ~~Stats and history screen (S)~~ ✅ Done
Show the current pet's age, times fed, care mistakes, and favourite food.

*Done as lifetime totals, causes of death and recent pets; per-pet figures and favourite food are not.*

---

## 5. Long-term goals and collection

### ~~Monster Journal / Bestiary (M)~~ ✅ Done
Record every species and evolution you've raised, with silhouettes for ones you
haven't found yet. This gives players a reason to raise another egg.

### ~~Graveyard / Hall of Fame (S)~~ ✅ Done
Remember past pets with their name, species, age at death, and cause. It works
well with the existing gravestone sprite.

### ~~Achievements (S–M)~~ ✅ Done
"Raised a Troll to adulthood", "Hatched a shiny", "Zero care mistakes for a
day", "Cleaned 100 poops".

### Breeding / legacy eggs (L)
An elder pet can leave behind an egg that inherits part of its palette or a
trait, linking one generation to the next.

### Battles and adventures (L)
Use the trained RPG stats (Section 2) for:
- **Turn-based battles** against wild monsters
- **Expeditions**: send your pet on a timed adventure to bring back loot or
  coins, at some risk of injury
- **Local multiplayer**: share a pet file with a friend and battle each other's
  pets
- **Ultimate forms**: the grand "good" forms (Goblin Chieftain, Death Knight,
  Gold Dragon...) are kept back for this. No pet reaches them now: a pet raised
  without neglect or lots of play becomes a plain adult instead. Unlock them
  as the reward for winning battles, so they're the hardest forms to earn.

---

## 6. Technical improvements

### ~~Split up `main.rs` (S)~~ ✅ Done
Move drawing, input, and animation into separate modules such as `ui.rs`,
`scene.rs`, and `input.rs` before adding more features.

### ~~Data-driven species (M)~~ ✅ Done
Move species stats, names, and blurbs out of code and into a text file next to
`sprites.txt`. New monsters could then be added without recompiling, or by
mods.

*Done: `assets/species.txt` holds every species, and `mods/species.txt` and `mods/sprites.txt` in the data folder add or replace monsters without recompiling. Backgrounds are still drawn in code, so a modded monster reuses a built-in one.*

### ~~Versioned save format (S)~~ ✅ Done
Add a `version` field to `save.json` and use `#[serde(default)]` on new fields,
so adding features doesn't break existing saves. **Do this before changing the
save structure.**

### Faster offline catch-up (S)
The game currently simulates time away one second at a time (up to 43,200
steps). That's fine now, but a larger step such as 10 seconds would keep load
times fast once the simulation gets more complex.

### ~~More tests (S)~~ ✅ Done
Tests for evolution branches, the sleep/wake rules, sickness odds (with a fixed
random seed), and save/load round-trips.

*Done for evolution branches, sleep/wake, save round-trips and offline catch-up; sickness odds with a fixed seed are not tested.*

### ~~CI (S)~~ ✅ Done
A GitHub Actions workflow running `make test` and `cargo clippy` on each push.
`make publish` could also upload the tarball as a release.

*Done: GitHub Actions runs clippy, the tests and a release build, and also builds the Android APK. Builds are uploaded as workflow artifacts, not as releases.*

---

## Where to start

If you want the most improvement for the least effort, start here:

1. ~~**Versioned saves** (S): makes every later change safe.~~ ✅ Done
2. ~~**Sound effects** (M): the biggest boost to the "real Tamagotchi" feel.~~ ✅ Done
3. ~~**Evolution branches** (M): makes good care matter, and gives a reason to
   replay.~~ ✅ Done
4. ~~**Desktop notifications** (S): you won't miss a hungry pet.~~ ✅ Done
5. ~~**Shiny variants** (S): cheap, fun, and a reason to collect.~~ ✅ Done
