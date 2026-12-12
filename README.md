# RustPet

A small virtual pet game in the spirit of Tamagotchi and Digimon, written in Rust
with [macroquad](https://macroquad.rs). Warm a mysterious egg, find out which RPG
monster hatches, and keep it fed, happy, clean and healthy.

## Running

    make run        # or: cargo run --release

| Command        | What it does                                                         |
|----------------|----------------------------------------------------------------------|
| `make build`   | Build the release binary                                             |
| `make test`    | Run the tests                                                        |
| `make run`     | Build and start the game                                             |
| `make publish` | Run the tests, then package a stripped binary into `dist/rustpet-<version>-<arch>-linux.tar.gz` |
| `make clean`   | Delete build output and `dist/`                                      |

## The monsters

Every egg hatches into one of five monsters, picked at random. Each species has
its own look, a pool of names, and a temperament that changes how fast its needs
drop.

| Monster | Hatch chance | Rarity   | Temperament             |
|---------|--------------|----------|-------------------------|
| Goblin  | 30%          | Common   | Gets bored fast         |
| Slime   | 30%          | Common   | Stays squeaky clean     |
| Kobold  | 20%          | Uncommon | Hyper but tires out     |
| Orc     | 12%          | Rare     | Tough but always hungry |
| Troll   | 8%           | Rare     | Heals fast, eats lots   |

### Goblin
A scrawny green imp with huge pointed ears and a toothy grin, dressed in a
ragged loincloth. Goblins need to play **40% more often** than other monsters;
leave one alone and its Fun bar empties quickly.
*Names: Snik, Grib, Nogg, Zit, Skabb, Wort*

### Slime
A wobbly blue blob with a cheerful face. Slimes get dirty at **half** the normal
rate and eat and tire slightly slower, which makes them the easiest monster for
a first pet.
*Names: Gloop, Blorb, Jiggle, Oozy, Squish, Plip*

### Kobold
A small red-orange lizard with horns, a long snout and a tail. Kobolds rarely
get bored, but their Energy drains **40% faster**, so they need more naps.
*Names: Yip, Skree, Kip, Tazzle, Rikket, Mik*

### Orc
An olive-skinned brute with red eyes, tusks and a black topknot. Orcs get
hungry **40% faster** and get dirty sooner, but they have plenty of stamina and
recover health 30% faster.
*Names: Grukk, Mog, Thrak, Uzga, Borg, Durz*

### Troll
A hulking blue-grey creature with mossy hair and a huge nose. Trolls eat a lot
and get filthy fast, but they heal at **twice** the normal rate, so they can
shrug off the occasional mistake.
*Names: Bonk, Ugg, Moss, Lunk, Krag, Gronk*

## Gameplay loop

### 1. Hatch the egg
A new game starts with a speckled egg that hatches on its own after about
20 seconds. Each click on the egg warms it and takes a second off the timer.
It starts to shake and crack just before it hatches. Then the screen flashes
and your monster appears.

### 2. Watch the meters
Your pet has five meters at the top of the screen. They turn yellow below 50%
and red below 25%.

| Meter      | Drops over time                         | Restored by                    |
|------------|-----------------------------------------|--------------------------------|
| **Food**   | Empty after ~40 min                     | Feed                           |
| **Fun**    | Empty after ~50 min                     | Play, petting                  |
| **Energy** | Empty after ~60 min awake               | Sleeping (~10 min to full)     |
| **Clean**  | Empty after ~80 min, faster with poop   | Clean                          |
| **Health** | Only when something is wrong            | Recovers on its own when well  |

Food and Fun drain more slowly while the pet sleeps. The times above are for an
average monster; each species' temperament speeds some of them up or slows them
down.

### 3. Take care of it
| Key       | Button | Effect                                                                 |
|-----------|--------|------------------------------------------------------------------------|
| 1 / F     | Feed   | +30 Food. Refused if it's already full. A poop follows a few minutes later |
| 2 / P     | Play   | +25 Fun, costs some Energy, Food and Clean. Needs Energy and good health |
| 3 / C     | Clean  | Removes all poop and restores Clean to full                            |
| 4 / L     | Light  | Toggles the lights. A tired pet only falls asleep in the dark          |
| 5 / M     | Meds   | Cures sickness. Giving meds to a healthy pet just upsets it            |
| Click pet |        | Pet it for a small Fun boost                                           |
| Esc       |        | Save and quit                                                          |

When your pet needs something, a **thought bubble** pops up over its head,
showing the most urgent problem: a skull (sick), meat (hungry), poop (dirty),
or a sweat drop (sad or tired).

### 4. Day and night
When Energy falls below 20, turn the lights off and your pet will curl up and
sleep. If it hits zero it will pass out wherever it is. A sleeping pet wakes up
when it's fully rested, or early if you turn the lights back on after it has
recovered enough. Leaving the lights on while it sleeps makes it grumpy. You
can't feed or play with a sleeping pet.

### 5. Watch for trouble
- **Poop** builds up after meals (up to four piles) and makes the pet dirty
  faster.
- **Sickness** can strike when the pet is filthy, starving, or surrounded by
  three or more poops. Use Meds to cure it.
- **Health** drains for each of these problems: being sick, starving, filthy,
  or miserable (Fun at zero). Each extra problem makes it drain faster. When
  none of them apply, health recovers.

### 6. Grow up
After 15 minutes your baby grows into a full-size adult.

### 7. Goodbye, and a new egg
If Health reaches zero, your monster passes on and leaves a gravestone. Press
any button and a new egg appears, maybe holding a different monster.

## Saving and time away

The game saves to `~/.local/share/rustpet/save.json` every 15 seconds, after
every action, and when you quit. **Time keeps passing while the game is
closed**, up to 12 hours, so a neglected pet may be hungry, dirty, or worse
when you come back.

Save files carry a version number, so saves from older releases load in newer
ones. If a save is damaged, or was written by a newer release, the game
renames it to `save.json.bak-<time>` and starts a fresh egg instead of
overwriting it. See `src/save.rs` for how to change the save format safely.

## Modding the art

All sprites are plain-text pixel grids in `assets/sprites.txt`, compiled into
the binary. Each letter stands for a color in that monster's palette (`!pal`
lines), and `.` is transparent. To add a new monster, draw a 16×16 grid, give it
a palette, and add an entry to `Species` in `src/pet.rs`.
