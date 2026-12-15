# RustPet

A small virtual pet game in the spirit of Tamagotchi and Digimon, written in Rust
with [macroquad](https://macroquad.rs). Warm a mysterious egg, find out which RPG
monster hatches, and keep it fed, happy, clean and healthy.

## Running

The source is on GitHub at <https://github.com/jasonbatson/rustpet>.

    git clone https://github.com/jasonbatson/rustpet.git
    cd rustpet
    make run        # or: cargo run --release

On Linux, sound needs ALSA (`alsa-lib` on Arch, `libasound2-dev` on Debian and
Ubuntu).

| Command        | What it does                                                         |
|----------------|----------------------------------------------------------------------|
| `make build`   | Build the release binary                                             |
| `make test`    | Run the tests                                                        |
| `make lint`    | Run Clippy with warnings as errors                                   |
| `make run`     | Build and start the game                                             |
| `make publish` | Run the tests, then package a stripped binary into `dist/rustpet-<version>-<arch>-linux.tar.gz` |
| `make android` | Build an Android APK into `target/android/rustpet.apk` (needs Docker or Podman) |
| `make android-install` | Build the APK and install it on a USB-connected phone (needs `adb`) |
| `make install` | Install the game, its app-menu entry and icons into `~/.local` (`PREFIX=/usr/local` for every user; `make uninstall` removes them) |
| `make icons`   | Redraw the app icons in `linux/icons` and `android/res` from the sprite sheet |
| `make clean`   | Delete build output and `dist/`                                      |

### App icon

The icon is the Baby Dragon sprite, drawn from `assets/sprites.txt` by
`tools/make_icons.py` (`make icons`) at whole-number scales so it stays crisp.
After `make install` it shows in the KDE or GNOME app menu and panel. The
window's app id, `io.github.jasonbatson.rustpet`, matches the desktop entry in
`linux/`, and the game also sets the dragon as its window icon. On Android it
is an adaptive icon: the dragon on a gold tile, which the launcher masks to
its own shape.

### Android

`make android` builds the APK inside a container based on the
`notfl3/cargo-apk` image, so no Android SDK or NDK is needed on the host. The
first build downloads the image and a current Rust toolchain; later builds
reuse them. The APK is signed with the debug key in `~/.android`, so each new
build installs over the last one without losing the save. To install it
without `adb`, copy the APK to the phone and open it (allow installing from
unknown sources when asked).

On Android, tap instead of clicking, the back button closes journal screens
(or puts the game in the background), and the save lives in the app's private
storage.

CI (GitHub Actions, `.github/workflows/ci.yml`) runs `make lint`, `make test`
and `make build` on every push to `main` and every pull request, and builds the
Android APK with `make android`. The Linux binary and the APK are attached to
each run as downloadable artifacts.

## The monsters

Every egg hatches into one of ten monsters, picked at random from those
you've [unlocked](#unlocking-monsters), or one of three
[secret monsters](#secret-monsters). Each species has its own look, a pool of
names, and a temperament that changes how fast its needs drop. A few have
special rules of their own.

| Monster     | Hatch chance | Rarity    | Temperament               | Talent    | Unlocked by                  |
|-------------|--------------|-----------|---------------------------|-----------|------------------------------|
| Goblin      | 21%          | Common    | Gets bored fast           | Speed     | Open from the start          |
| Slime       | 21%          | Common    | Stays squeaky clean       | Magic     | Open from the start          |
| Kobold      | 14%          | Uncommon  | Hyper but tires out       | Speed     | Open from the start          |
| Orc         | 9%           | Uncommon  | Tough but always hungry   | Strength  | Finishing 10 training drills |
| Skeleton    | 9%           | Uncommon  | Never eats, gets dusty    | Speed     | Burying a monster            |
| Imp         | 9%           | Uncommon  | Knocks things over        | Magic     | Raising a neglected adult    |
| Myconid     | 7%           | Rare      | Grows faster in the dark  | Magic     | An egg hatching at night     |
| Troll       | 6%           | Rare      | Heals fast, eats lots     | Strength  | Curing 10 sicknesses         |
| Mimic       | 3%           | Very rare | Pretends to be a chest    | Strength  | Buying the Strange Chest     |
| Baby Dragon | 1%           | Legendary | Huge appetite, never sick | All three | Raising a Wyrmcaller         |

The hatch chances are for when every monster is unlocked; until then, the
ones you have share the eggs at the same relative odds. The talent is the stat
a species trains fastest (see [Training](#training)).

### Unlocking monsters
A new player's eggs hatch only **Goblins, Slimes and Kobolds**. The other
seven unlock as you play, each through a different part of the game, and stay
unlocked for good. Monsters you haven't unlocked show in the bestiary as `???`
silhouettes; hover over one to see what it takes ("??? - Cure 10
sicknesses"). When one unlocks, the book icon flashes and the game says "A new
monster can hatch now!". It then joins the pool at its usual odds, so a rare
one may still take a while to turn up. The Baby Dragon's unlock gets a line
of its own, "Something legendary stirs...": a Kobold that masters Magic
becomes a Wyrmcaller, and calls the dragons. The Mimic is the one monster you
buy: the **Strange Chest** in the [shop](#coins-and-the-shop) lets it out.

If you played before unlocks existed, every monster you had already hatched
stays unlocked.

Each monster can grow into one of three adult forms depending on how you raise
it (see [Growing up](#growing-up)): a plain adult that keeps its teen look, a
neglected form or a playful form. An adult can then evolve again by training:
each species has a **mastery form** for each stat, with a body of its own (see
[Mastery](#mastery)). One more, grander form per species is reserved: no pet
reaches it yet, and it will become the ultimate unlock once battles exist.

### Goblin
A scrawny green imp with huge pointed ears and a toothy grin, dressed in a
ragged loincloth. Goblins need to play **40% more often** than other monsters;
leave one alone and its Fun bar empties quickly.
*Forms: Goblin Scrapper · Gremlin (eyepatch, flies) · Goblin Rascal (teal, with a slingshot) · reserved: Goblin Chieftain (crown and cape)*
*Mastery: Hobgoblin (Strength) · Goblin Skulker (Speed) · Goblin Shaman (Magic)*
*Names: Snik, Grib, Nogg, Zit, Skabb, Wort*

### Slime
A wobbly blue blob with a cheerful face. Slimes get dirty at **half** the normal
rate and eat and tire slightly slower, which makes them the easiest monster for
a first pet.
*Forms: Blob · Sludge (murky brown) · Bouncy Slime (pink, flower crown) · reserved: Royal Slime (purple, crowned)*
*Mastery: Boulder Slime (Strength) · Quicksilver Slime (Speed) · Mana Ooze (Magic)*
*Names: Gloop, Blorb, Jiggle, Oozy, Squish, Plip*

### Kobold
A small red-orange lizard with horns, a long snout and a tail. Kobolds rarely
get bored, but their Energy drains **40% faster**, so they need more naps.
*Forms: Kobold Miner · Tunnel Rat (dusty brown, eyepatch) · Kobold Trickster (golden, jester hat) · reserved: Dragonkin (deep red, wings)*
*Mastery: Kobold Foreman (Strength) · Kobold Scout (Speed) · Wyrmcaller (Magic)*
*Names: Yip, Skree, Kip, Tazzle, Rikket, Mik*

### Orc
An olive-skinned brute with red eyes, tusks and a black topknot. Orcs get
hungry **40% faster** and get dirty sooner, but they have plenty of stamina and
recover health 30% faster.
*Forms: Orc Grunt · Orc Brute (eyepatch, flies) · Orc Berserker (horned helm and axe) · reserved: Orc Warlord (cape and axe)*
*Mastery: Orc Juggernaut (Strength) · Orc Raider (Speed) · Orc Stormcaller (Magic)*
*Names: Grukk, Mog, Thrak, Uzga, Borg, Durz*

### Skeleton
A rattling pile of bones with glowing red eyes. Skeletons **never need food**:
the Food meter is switched off, they turn down every food except a glass of
**milk** (good for the bones: Fun and a little Health), and there's no poop. They do
get dusty **twice** as fast, so keep the Clean button handy.
*Forms: Bone Soldier · Ghoul (green and rotting) · Dancing Bones (top hat and bowtie) · reserved: Death Knight (helmet and shield)*
*Mastery: Bone Colossus (Strength) · Skeleton Duelist (Speed) · Lich (Magic)*
*Names: Rattle, Bonz, Clack, Femur, Skully, Tibby*

### Imp
A little red devil with horns, bat wings and a forked tail. Imps get bored a bit
faster, and every few minutes one will **knock something over**. The broken
pottery makes the pet dirty like poop does, until you Clean it up. The imp
enjoys the chaos, though.
*Forms: Imp Minion · Wretch (grey, flies) · Jester Imp (jester hat) · reserved: Imp Lord (crown and cape)*
*Mastery: Imp Bruiser (Strength) · Flitter Imp (Speed) · Imp Warlock (Magic)*
*Names: Pyx, Nib, Smudge, Cinder, Fizz, Tik*

### Myconid
A walking mushroom with a spotted red cap. Myconids eat a little less, and
**grow up twice as fast at night**, releasing spores into the night air.
*Forms: Toadstool · Blight Cap (withered purple) · Puffball (golden cap, always spreading spores) · reserved: Grandcap (blue cap, beard and walking stick)*
*Mastery: Stonecap (Strength) · Spore Dancer (Speed) · Dream Druid (Magic)*
*Names: Spore, Morel, Puff, Truffle, Chanty, Shroom*

### Troll
A hulking blue-grey creature with mossy hair and a huge nose. Trolls eat a lot
and get filthy fast, but they heal at **twice** the normal rate, so they can
shrug off the occasional mistake.
*Forms: Hill Troll · Bog Troll (swampy, flies) · Forest Troll (leafy green, flower crown) · reserved: Mountain Troll (stone grey, club)*
*Mastery: Cave Titan (Strength) · River Troll (Speed) · Rune Troll (Magic)*
*Names: Bonk, Ugg, Moss, Lunk, Krag, Gronk*

### Mimic
A treasure chest with a mouthful of teeth. Mimics stay in one spot and
**every so often disguise themselves** as an ordinary chest. Clicking or caring
for one makes it drop the act. They eat and tire slowly but get bored easily.
*Forms: Chest Mimic · Rusty Mimic (rotten wood, flies) · Gift Mimic (wrapped like a present) · reserved: Treasure Mimic (gold trim, pile of coins)*
*Mastery: Iron Mimic (Strength) · Satchel Mimic (Speed) · Grimoire Mimic (Magic)*
*Names: Chompy, Lid, Hinge, Loot, Snapper, Coffer*

### Baby Dragon
The legendary hatch: a purple dragon with stubby wings. Dragons **never get
sick**, and heal 50% faster, but they're hungry and bored far more often than
anything else.
*Forms: Wild Dragon · Shadow Dragon (black with red eyes, bat wings) · Sky Dragon (pale blue, feathered wings) · reserved: Gold Dragon (golden, crowned)*
*Mastery: Elder Wyrm (Strength) · Storm Drake (Speed) · Star Dragon (Magic)*
*Names: Ember, Scorch, Azure, Talon, Vyrm, Cinder*

### Secret monsters
Three extra monsters are rarer prizes. Like the others, they show as `???`
in the bestiary until you unlock them, but their unlock is special: the game
says "Something stirs... a secret egg!", and the **next egg to hatch is
certain to hold the new monster**. After that it joins the others and can
hatch again at its usual odds. Their rarity shows as "Secret".

| Monster         | Unlocked by                          | Temperament                         | Talent   |
|-----------------|--------------------------------------|-------------------------------------|----------|
| Wraith          | Burying 5 monsters                   | Lonely, and grows faster at night   | Magic    |
| Golem           | Reaching 15 forms in the bestiary    | Never sick, but slow to heal        | Strength |
| Storm Elemental | An egg hatching during a storm       | Loves rain and thunder, tires fast  | Speed    |

The Storm Elemental needs no unlock, only the weather: the first egg that
hatches during a storm is certain to be one. After that, an egg hatching in a
storm has about a 1 in 6 chance once most monsters are unlocked (none in any
other weather).

#### Wraith
A hooded ghost with glowing eyes and a wisp of a tail. Wraiths eat and dirty
little, but get lonely (bored) **40% faster**, and like Myconids they **grow up
twice as fast at night**. Favourite food: a candle.
*Forms: Wraith · Shade (sickly green, flies) · Poltergeist (white sheet, top hat) · reserved: Wraith King (crown and staff)*
*Mastery: Revenant (Strength, chained armour) · Phantom (Speed, trailing wisps) · Lantern Wraith (Magic)*
*Names: Wisp, Hollow, Gloam, Murk, Shiver, Vesper*

#### Golem
A stone block with a glowing rune on its chest. Golems **never get sick** and
tire slowly, but they heal at only 70% of the usual rate and get bored when
left idle. Favourite food: ore.
*Forms: Golem · Rubble Golem (crumbling, flies) · Clay Golem (terracotta, flower crown) · reserved: Ancient Golem (gold, cape and crown)*
*Mastery: Siege Golem (Strength, molten core) · Clockwork Golem (Speed, brass and a wind-up key) · Crystal Golem (Magic)*
*Names: Cobble, Flint, Basalt, Pebble, Tor, Slab*

#### Storm Elemental
A little thundercloud with a lightning-bolt tail. It **loves rain**, isn't
scared of thunder, and tires a little faster. Favourite food: hail.
*Forms: Storm Elemental · Smog (murky brown, flies) · Sunshower (pink, with a bow) · reserved: Tempest King (crowned)*
*Mastery: Thunderhead (Strength, anvil cloud) · Cyclone (Speed, a twisting funnel) · Aurora (Magic, shimmering ribbons)*
*Names: Zap, Gust, Nimbus, Bolt, Squall, Flash*

### Shiny monsters
About **1 in 50** eggs hatches a *shiny*: the same monster in rare alternate
colours (a golden Goblin, a pink Troll, a green Dragon...). Shinies sparkle,
and their name shows in gold with a star. Shiny colours carry over into every
form they grow into.

### Personality traits
Each pet also hatches with one of four traits, on top of its species'
temperament, so two Goblins can behave quite differently:

| Trait   | Effect                                                         |
|---------|----------------------------------------------------------------|
| Glutton | Gets hungry 30% faster, but meals fill it more and cheer it up |
| Lazy    | Tires 30% faster and playing costs more Energy, but bores slowly |
| Playful | Gets bored 30% faster, but playing is worth more Fun           |
| Neat    | Gets dirty more slowly, but poop and mess make it unhappy      |

The message bar under the play area cycles through the pet's temperament,
trait and rarity.

## Gameplay loop

### 1. Hatch the egg
A new game starts with a speckled egg that hatches on its own after about
20 seconds. Each click on the egg warms it and takes a second off the timer.
It starts to shake and crack just before it hatches. Then the screen flashes
and your monster appears.

### 2. Watch the meters
Your pet has five meters. Each care button shows the one it looks after: Food
on Feed, Fun on Play, Clean on Clean and Health on Meds (Train has no meter). Energy, which only sleep
restores, sits at the top right beside the pet's name. The meters turn yellow
below 50% and red below 25%, and a button gets a red edge and a blinking **!**
when its job wants doing now: the pet is hungry, bored, dirty (or has pooped) or
sick.

| Meter      | Drops over time                         | Restored by                    |
|------------|-----------------------------------------|--------------------------------|
| **Food**   | Empty after ~80 min                     | Feed                           |
| **Fun**    | Empty after ~50 min                     | Play, petting                  |
| **Energy** | Empty after ~2 hours awake              | Sleeping (~10 min to full)     |
| **Clean**  | Empty after ~80 min, faster with poop   | Clean                          |
| **Health** | Only when something is wrong            | Recovers on its own when well  |

Food and Fun drain more slowly while the pet sleeps. The times above are for an
average monster; each species' temperament speeds some of them up or slows them
down.

### 3. Take care of it
| Key       | Button | Effect                                                                 |
|-----------|--------|------------------------------------------------------------------------|
| 1 / F     | Feed   | Opens the food menu (see [Food](#food)). A poop follows a few minutes after eating |
| 2 / P     | Play   | Opens the games menu (see [Games](#games)). Needs Energy and good health |
| 3 / R     | Train  | Opens the training menu (see [Training](#training)). Needs Energy and good health |
| 4 / C     | Clean  | Removes all poop and mess, and restores Clean to full                  |
| 5 / M     | Meds   | Cures sickness. Giving meds to a healthy pet just upsets it            |
| Click pet |        | Pet it for a small Fun boost                                           |
| B         | 📖     | Open or close the Bestiary                                             |
| H         | 📊     | Open or close the Stats screen (totals, causes of death, recent pets) |
| A         | 🏆     | Open or close Achievements (unlock conditions stay hidden until earned) |
| O         | ⚙      | Open or close Settings (sound, speed, background, notifications)       |
| G         | 🪦     | Open or close the Graveyard                                            |
| S         | 🖼     | Open or close the background picker                                    |
| K         | 💰     | Open or close the [shop](#coins-and-the-shop)                          |
| T         |        | Change the game speed (see [Game speed](#game-speed))                  |
| V         |        | Cycle sound: sound and music on, music off, or everything off          |
| Esc       |        | Close a menu, stop a game or training drill, or close the open journal screen; otherwise save and quit |

**Mouse or touch only:** every button, icon and the pet can be clicked or
tapped. Tap the bar along the bottom of a journal screen to go back. On the
Graveyard and Achievements screens, the arrows at its right scroll the list.
They also appear on the Bestiary when it has more species than fit on screen.

**Arrow keys only:** Up/Down (or Left/Right) move a gold highlight over the
care buttons, the pet and the icons; Enter or Space picks the highlighted one.
On journal screens Up/Down move through the rows (or scroll), and Enter on
the bottom bar closes the screen. In the Bestiary, the list scrolls to keep
the highlighted row in view. The first key press just shows the
highlight, so a stray key never feeds or pats by accident.

The game saves every 15 seconds and whenever its window is minimised or loses
focus, so closing it any way at all loses very little.

### Food
Feed swaps the care buttons for four foods. Pick one with a tap, the
1–4 keys or the highlight; F, Esc or a tap anywhere else closes the menu
(it also closes by itself after 10 seconds).

| Food      | Food | Fun | Also                                                     |
|-----------|------|-----|----------------------------------------------------------|
| Meat      | +35  | +3  |                                                          |
| Fruit     | +20  | +2  | +5 Health, and slimming                                  |
| Sweets    | +10  | +20 | Fattening. Accepted even when full. Three in quick succession give a tummy ache (sickness) |
| Favourite | +25  | +12 | Each species has its own: Goblin bugs, Slime jelly, Kobold eggs, Orc roast, Skeleton milk, Imp chili, Myconid moss, Troll rocks, Mimic coins, Dragon gems |

Pets refuse everything but sweets when Food is above 90%. Gluttons get +10
Food and +3 Fun from every meal.

**Weight.** Every food adds a little weight, and it burns off as Food is
used up and with each game of Play. Meat and favourites burn off as fast as
they go on, fruit is slimming, and sweets pile it on. A pet that gets too
heavy shows a **CHUBBY** badge: it tires faster, can fall sick, and counts as
neglected while it's growing up.

### Games
Play swaps the care buttons for four mini-games. The menu works like the food
menu (1–4, a tap or the highlight; P, Esc or a tap elsewhere closes it).

| Game            | How to play                                                     |
|-----------------|-----------------------------------------------------------------|
| Guess           | Will the pet go left or right? Pick with the buttons or the Left/Right keys, then watch it choose. Five rounds |
| Catch           | Food falls from the sky. Run the pet under it: hold Left/Right, hold a button, or hold a finger on the play area where it should go. Twelve foods, falling faster as you go |
| Rock-Paper-Club | Pick ROCK, SCROLL or CLUB; the pet picks too. Rock breaks club, club tears scroll, scroll wraps rock. Ties are played again. Three rounds |
| Whack-a-Rat     | Rats pop out of five holes, one above each button. Tap the hole or its button (or press 1–5) before it ducks back. Whacking an empty hole counts as a miss. Fifteen rats, quicker as you go |

Every game is fun, and a better score is worth more: +10 Fun for a game with
no hits, up to +25 for a perfect one (Playful pets get more). A game costs some
Energy, Food and Clean, and burns off a little weight. Esc stops a game
without cost.

### Training
Train swaps the care buttons for a training drill for each of the pet's three
stats. Each drill button has a blue meter showing the stat, from 0 to 100. The
menu works like the food menu (1–3, a tap or the highlight; R, Esc or a tap
elsewhere closes it).

A drill has three quick rounds, with a pip for each one above the pet:

| Drill | Stat     | How to play                                                     |
|-------|----------|-----------------------------------------------------------------|
| Lift  | Strength | A power meter rises and falls beside the pet. Tap (or press Space) while it's in the gold zone at the top. It speeds up each round |
| Dash  | Speed    | Wait for **GO!**, then tap as fast as you can. Tapping early is a false start, and you have half a second once it shows |
| Spell | Magic    | Watch the runes light up on the buttons (Fire, Ice, Leaf, Star), then repeat them in order with taps, the 1–4 keys or the highlight. Three runes, then four, then five |

Every session raises the stat a little, and each round won adds more: a
perfect session gives about 7 points to a fresh teen or adult. Babies and
elders learn at half speed, a species' talent trains half as fast again, and
gains slow down as a stat nears 100. A session costs about as much Energy,
Food and Clean as a game (more for a Lazy pet), burns off the same
weight, and is worth a little Fun for each round won. A pet won't train when
it's tired or sick. Esc stops a drill without cost.

Stats already do a little, ahead of battles to come:

- **Strength**: play and training cost less Energy, up to a quarter less.
- **Speed**: the pet walks around faster, up to twice as fast.
- **Magic**: Health recovers faster, up to half as fast again.

The message bar shows the stats (`STR 23  SPD 61  MAG 8`) among its facts,
and they're kept in the save. Training a stat to 60 as an adult unlocks a
[mastery form](#mastery).

When your pet needs something, a **thought bubble** pops up over its head,
showing the most urgent problem: a skull (sick), meat (hungry), poop (dirty
or messy surroundings), or a sweat drop (sad).

### 4. Day and night
The sky follows the clock, cycling once an hour: the first 15 minutes of every
hour are **morning**, then **midday**, **dusk**, and finally **night**, with a
moon and stars. The light fades gently into each new period.

Pets look after their own sleep. They go to bed when night falls and sleep
until morning, and during the day a tired pet (Energy below 20) takes a nap
until Energy is back above 60. You can't feed or play with a sleeping pet, but you
can still clean up and give it meds.

### Seasons and weather
The seasons follow the clock too, each lasting four hours: **spring**,
**summer**, **autumn** and **winter**, so a full year passes every 16 hours.
The weather can change whenever the time of day does, with odds that suit
the season:

| Season | Weather                                   | Outdoors you'll see             |
|--------|-------------------------------------------|---------------------------------|
| Spring | Mostly clear, often rainy                 | Drifting blossom petals         |
| Summer | Mostly clear, the most thunderstorms      | Warm sunshine                   |
| Autumn | Often cloudy or rainy                     | Falling leaves                  |
| Winter | Snow, or cold and grey                    | Snow on the ground              |

Weather affects your pet:

- **Rain** and **storms** make pets muddy, so they get dirty faster.
- **Storms** frighten pets, so they get unhappy faster while awake.
- **Snow** is tiring, and kobolds shiver and tire faster still.
- **Winter** makes pets hungrier as they eat to keep warm.
- **Slimes love the rain**: instead of getting bored, they get happier.

The cave, mine, crypt, inferno and vault are **indoors**. A pet living there
is sheltered and feels only half of each effect (a slime enjoys the rain half
as much, too). You can still see what's going on outside: the sky shows
through a crack in the cave roof, an air shaft in the mine, a fissure in the
inferno's ceiling, and barred windows in the crypt and vault. Daylight and
moonlight stream in, rain drips into puddles, snow drifts in (or hisses into
steam in the inferno), and lightning flickers through.

### Game speed
Press **T** to cycle through the speeds. Your choice is kept in the journal,
and a badge in the play area shows it whenever it isn't Normal.

| Speed     | Effect                                                                |
|-----------|-----------------------------------------------------------------------|
| Relaxed   | Needs drain at half speed                                             |
| Normal    | As described above                                                    |
| Hardcore  | Needs drain twice as fast                                             |
| Debug 10x | Everything runs ten times as fast, including the clock that drives the time of day, weather and seasons. Meant for testing |

Debug speed only applies while the game is running; time away is caught up
at Normal speed, and the clock snaps back to real time when you leave Debug.

### 5. Watch for trouble
- **Poop** builds up after meals (up to four piles) and makes the pet dirty
  faster.
- **Sickness** can strike when the pet is filthy, starving, or surrounded by
  three or more poops. Use Meds to cure it.
- **Health** drains for each of these problems: being sick, starving, filthy,
  or miserable (Fun at zero). Each extra problem makes it drain faster. When
  none of them apply, health recovers.

### 6. Grow up
Your pet goes through four life stages:

| Stage | When                     | What changes                                      |
|-------|--------------------------|---------------------------------------------------|
| Baby  | Hatching                 | Small                                             |
| Teen  | After 10 minutes         | Full size                                         |
| Adult | After 30 minutes         | Evolves into one of three forms (see below), then maybe a mastery form |
| Elder | After 3 days of age      | Greying, walks with a cane, moves slowly, tires faster |

Stage timing goes by growth, which normally matches age. Myconids grow twice as
fast in the dark.

**Evolution.** While your pet is growing up, the game quietly keeps track of
how it's treated. When it becomes an adult, it evolves into one of three
forms:

- **Neglected form** if it spent more than a fifth of its childhood with Food,
  Fun or Clean in the red, sick, chubby, or next to two or more piles of poop
  or mess.
- Otherwise, the **playful form** if you played with it 8 or more times.
- Otherwise, the **plain adult form**, such as Goblin Scrapper. It keeps its
  teen look.

The grander forms (Goblin Chieftain, Death Knight and so on) are reserved for
a later update. A pet that reached one in an earlier version keeps it.

The screen flashes, sparkles fly, and your pet takes its new name and look.

#### Mastery
An adult evolves a second time when it trains a stat to **60**: Strength,
Speed or Magic each lead to their own form, with a new body rather than the
old one dressed up. A Goblin that masters Speed becomes a hooded Goblin
Skulker; one that masters Magic becomes a Goblin Shaman. The first stat to
reach 60 decides, and the change is for life; stats keep rising afterwards.

Any adult form can master, neglected ones included. Elders can't: by then it's
too late to change. With perfect drills a talented stat takes about 7
sessions to reach 60 and any other about 11, so it's a goal for a few evenings
of adulthood. Each species' mastery forms are listed under
[The monsters](#the-monsters).

### 7. Goodbye, and a new egg
If Health reaches zero, your monster passes on and leaves a gravestone. Even
with perfect care, every pet dies of **old age** at some point between 5 and 7
days old. Press any button and a new egg appears, maybe holding a different
monster.

## Sound and music

Every sound is a little chiptune made in code when the game starts, so there
are no audio files. There are sounds for warming the egg, hatching, eating,
playing, cleaning, meds, petting, poop, an imp's crashes, getting sick, falling
asleep and waking up, growing up, evolving, dying, and thunder in a storm. Like
a real Tamagotchi, the pet **beeps when it needs something** new.

A cheerful tune plays while your pet is awake and fades into a lullaby while
it sleeps. Press **V**, or change **SOUND** in Settings, to cycle through
sound and music on, music off, and everything off. The setting is kept in the
journal.

## Coins and the shop

Your pet earns **coins** as you play, shown in the top right of the play area:

| How                                  | Coins                       |
|--------------------------------------|-----------------------------|
| A game from the Play menu            | 1 to 5 by score, 3 more for a perfect game |
| A training drill                     | 1, or 2 for winning at least half its rounds |
| A happy pet                          | 1 about every 5 minutes while it's awake and every need is above half |
| Evolving, or mastering a stat        | 10                          |
| Each achievement                     | 15                          |

Coins come from playing, so time away with the game closed earns none. They
belong to you rather than your pet: they're kept in the journal and carry over
to every egg. Care is always free; coins only buy luck and unlocks.

The **shop** (moneybag icon, or **K**) has two tabs. **EGGS** sells the egg
your next pet hatches from. Each row shows its real hatch chances for the
monsters you've unlocked so far (`???` for ones you haven't hatched yet):

| Egg      | Price | What hatches                                                  |
|----------|-------|---------------------------------------------------------------|
| Plain    | free  | The usual odds, secret monsters included                     |
| Speckled | 25    | Half as many Commons, twice as many Uncommons                 |
| Glowing  | 60    | No Commons; Rare and rarer three times as likely              |
| Ancient  | 150   | Only Rare and rarer, and Legendaries five times as likely     |
| Kindred  | 30–120 | A monster you pick from those you've hatched, priced by rarity (no secrets or Legendaries) |
| Secret   | 120   | A secret monster you've hatched before, in any weather. On sale once one has hatched |

Paid eggs never hatch secret monsters, except the Secret Egg. After you choose
an egg the shop asks whether to **gild** it: for 40 more, a gilded egg is
shiny 1 in 8 instead of 1 in 50. (A gilded Plain egg costs just the 40.) An
egg can't be bought if it has nothing it could hatch yet, such as an Ancient
Egg before any rare monster is unlocked.

A bought egg waits for the next egg to be laid, and only one can wait at a
time. If the egg on screen hasn't been tapped yet, the bought egg takes its
place straight away. When a secret monster has just unlocked, the next egg is
still the plain one that hatches it, and the bought egg comes after.

**UNLOCKS** sells monsters that are unlocked by buying them: for now, the
**Strange Chest** (150 coins), which lets out the Mimic. A mod can sell its own
monster with `unlock bought <price> <name>`.

## Notifications

On the desktop, RustPet sends a **notification** while its window is minimised
or in the background, when your pet gets hungry, sick, dirty or bored, evolves,
or dies. You only hear about new needs, not ones that were already there when
you left the window. Notifications go through `notify-send` (from `libnotify`),
and they use the dragon icon once the game is installed with `make install`.
Turn them off or on under **NOTIFICATIONS** in Settings.

## Bestiary and Graveyard

Small icons in the top-left corner of the play area open your monster
journal. It's kept across every pet you raise.

**Bestiary** (book icon, or **B**) lists every species (thirteen, plus any
added by [mods](#adding-a-monster-without-recompiling)) with two tabs: **FORMS**
shows their three adult forms (ADULT, BAD and PLAY), and **MASTERY** their
three mastery forms (STR, SPD and MAG). Click a tab or press Left or Right to
switch. Monsters you haven't hatched, and forms you haven't reached, show as
dark silhouettes. Hover over one for a hint on how to unlock it ("raise it
with care", "neglect it", "play with it a lot", "train its speed"), or, for
a monster you haven't unlocked, what it takes ("bury 5 monsters"). A gold star marks species you've
seen as a shiny, and the header counts your progress, e.g. `SPECIES 6/13
FORMS 7/78`. The book icon flashes when you discover something new. The ten
everyday species fit on one page on the smallest window; scroll down for the
secret ones and any added by mods, with the mouse wheel or the arrows at the bottom right, or move the highlight with the
arrow keys.

**Graveyard** (gravestone icon, or **G**) remembers every pet that has died,
newest first: its name and form, how long it lived, and what it died of (old
age, sickness, starvation, filth or loneliness). The pet that lived longest is
shown at the top. Scroll with the arrow keys, the mouse wheel, or the arrows
at the bottom right.

Click the bar at the bottom of either screen, or press Esc, to go back to your
pet. Time keeps passing while the journal is open.

## Backgrounds

Your pet starts out in the **Meadow**. Every species you hatch unlocks a themed
background, which stays unlocked for good:

| Background     | Unlocked by | Scene                                               |
|----------------|-------------|-----------------------------------------------------|
| Meadow         | (always)    | Blue sky, drifting clouds, rolling hills            |
| Goblin Cave    | Goblin      | Stalactites, flickering torches, a pile of loot     |
| Slime Swamp    | Slime       | Dead trees, reeds, murky water with rising bubbles  |
| Kobold Mine    | Kobold      | Timber supports, a hanging lantern, glinting gems, rails |
| Orc War Camp   | Orc         | Sunset, red mountains, palisade, tents with banners |
| Skeleton Crypt | Skeleton    | Stone bricks, skull alcoves, candles, cobwebs       |
| Imp Inferno    | Imp         | Volcanoes, a lava river, drifting embers            |
| Mushroom Grove | Myconid     | Giant mushrooms and floating glowing motes          |
| Troll Bridge   | Troll       | Under a stone bridge, beside a flowing river        |
| Treasure Vault | Mimic       | Heaps of gold, a chest, torches and a banner        |
| Dragon's Peak  | Baby Dragon | A mountaintop above a sea of clouds at sunset       |
| Haunted Ruin   | Wraith      | A moonlit abbey ruin, leaning graves, wisps and mist |
| Stone Quarry   | Golem       | Terraced cliffs, cut blocks with a glowing rune, a crane |
| Storm Cliff    | Storm Elemental | A stormy sea with lightning, a lighthouse sweeping its beam |

Open the picker with the picture icon or **S**. It shows a live thumbnail of
each background you've unlocked; locked ones show as `???`, with a hint about
how rare the monster is that unlocks them. Click a thumbnail to move your pet
there. The picture icon flashes when a new background unlocks.

## Saving and time away

The game saves to `~/.local/share/rustpet/save.json` every 15 seconds, after
every action, when you quit, and when its window is minimised or the Android
app goes to the background. **Time keeps passing while the game is
closed**, up to 12 hours, but at a fortieth of the usual pace: a night away
counts for about as much as 18 minutes of play. Imps don't prank with nobody
watching, though an awake imp sometimes has one waiting when you open the game. A well-fed, clean pet will be hungry and grubby by morning but fine;
one left in a bad way may be sick, or worse, when you come back. The same
applies when the game was left open but not running, such as an Android app in
the background or a laptop that went to sleep.

The journal is stored separately in `~/.local/share/rustpet/journal.json`, so
starting a new egg never loses your discoveries, unlocked backgrounds, or the
background you chose.

Save files carry a version number, so saves from older releases load in newer
ones. If a save is damaged, or was written by a newer release, the game
renames it to `save.json.bak-<time>` and starts a fresh egg instead of
overwriting it. See `src/save.rs` for how to change the save format safely.

## Modding

The monsters are plain text, in two files compiled into the binary:
`assets/species.txt` for their stats and `assets/sprites.txt` for their art.

### Species

`assets/species.txt` gives every species its name, hatch chance, bestiary
blurb, pet names, adult form names (`forms`, plus `common` for the plain
adult, and `masters` for the mastery forms), favourite food, background, training
talents, and how fast each need drains. It also sets flags for the special rules, such as `never_eats`
for the Skeleton or `loves_rain` for the Slime. The top of the file lists every
key.

### Art

- **Sprites** (`@name` followed by rows) are pixel grids. Each letter is a
  colour, and `.` is transparent.
- **Palettes** (`!pal`) map letters to colours. Colours are looked up through a
  chain (shiny palette, then form palette, then species palette, then
  `common`), so a form or shiny palette only lists the colours it changes.
- **Anchors** (`!anchor`) mark each species' head, neck, hand, back, eye and
  side, so the same crown or cape fits every monster.
- **Accessories** (`!acc`) say which anchor an accessory attaches to and
  whether it's drawn behind the body.
- **Looks** (`!look`) define each adult and mastery form: a palette, a list of
  accessories, optional `flies` or `spores`, and optionally `body`, a sprite
  of the same size drawn in place of the species sprite. Mastery forms use it
  to get a body of their own.

### Adding a monster without recompiling

Put a `species.txt` and a `sprites.txt` in a `mods` folder next to the save
(`~/.local/share/rustpet/mods/` on Linux). They use the same formats as the
built-in files:

- `mods/sprites.txt` is read after the built-in sheet. It can add sprites,
  palettes, anchors and looks, or replace built-in ones by reusing their names.
- `mods/species.txt` adds species to the end of the bestiary. A species with
  the same id as a built-in one (such as `@Goblin`) replaces it.

For a new monster, draw a 16×16 sprite with a palette and anchors, add
`!look` lines (`<sprite>_neglected`, `_playful` and the reserved `_good`; a
plain adult with no `_common` look uses the base sprite) and a
`<sprite>_shiny` palette. For mastery forms, add a `masters` line and the
looks `<sprite>_strength`, `_speed` and `_magic`; a species without
`masters` never masters. Then give it an entry in `mods/species.txt`. Its
`scene` can reuse any built-in background. An `unlock` line (such as
`graves 5`, `cured 10`, `mastery Kobold magic` or `weather storm`; the full
list is at the top of `assets/species.txt`) makes it wait to be unlocked, and
`flags secret` makes it a secret monster.

Mistakes don't stop the game. It prints a message to the terminal and skips
the faulty file, or any species whose sprites are missing. If you remove a mod,
a pet of one of its species can't load. The save is backed up and you get a new
egg. The journal keeps everything else and drops only that species' entries.

To build a monster into the game instead, add it to the files in `assets/`.
Tests check that every built-in species and look refers to sprites, palettes
and anchors that exist.

## License

RustPet, including its sprites, is released under the [MIT License](LICENSE).
