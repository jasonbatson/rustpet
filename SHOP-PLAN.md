# Shop plan: coins, eggs, cosmetics and unlocks

This plan adds coins and a shop to RustPet. It follows on from "Coins and a
shop" in `AI_SUGGESTIONS.md` and takes in a few related ideas from there:
the Mimic's coin unlock, hats, toys, the unbuilt background mock-ups and the
secret egg sprite.

## Principles

1. **Coins are for cosmetics, unlocks and egg luck, never for care.** Food,
   medicine and cleaning stay free. A player who never spends a coin can still
   raise any pet well.
2. **Coins belong to the player, not the pet.** They live in the journal, so
   they carry over when a pet dies and a new egg is laid.
3. **Coins never get around an unlock.** An egg only changes the odds among
   species the player has already unlocked. Unlock-gated items (the secret
   backgrounds, the Secret Egg) only go on sale once their unlock is earned.
4. **Prices are shown honestly.** Each egg's shop row shows the real hatch
   chances for the player's current pool.

---

## 1. Earning coins

| Source | Coins | Hook |
|---|---|---|
| Mini-game (Play) | 1–5 by score, +3 for a perfect game | `tick_game` in `ui.rs`, next to `counts.played` |
| Training drill | 1–2 by score | `tick_drill` in `ui.rs` |
| A happy pet | 1 about every 5 game-minutes while it's awake and every need is above 50% | `Pet::tick`, a new `Event::Coin` |
| Evolution or mastery | 10 | the existing evolution events |
| Achievement | 15 each | where achievements unlock |

- **No coins for time away.** Offline catch-up runs `Pet::tick` too, so the
  code that turns `Event::Coin` into coins ignores events from catch-up.
  Coins should come from playing, not from leaving the game closed.
- **Energy limits how fast coins come in.** Games and drills cost Energy, so
  no daily cap is needed. If testing shows farming is a problem, a soft cap
  could halve payouts after a set number of games per game-day.
- **Feedback.** A burst of `coin` particles and a short two-note chime in
  `audio.rs` (a new `Sound::Coin`), and the message bar says "+4 coins".

---

## 2. Eggs

### How it works today
When an egg is laid it gets a `Nest` from `Journal::nest()`. `Nest::pick`
hatches a newly unlocked secret first, if there is one; otherwise
`Species::random_where` picks by `weight` among species that can hatch.
`Species::rarity()` already sorts species into tiers by weight:

| Tier | Weight | Species today |
|---|---|---|
| Common | 15 or more | Goblin, Slime |
| Uncommon | 8–14 | Kobold (14), Orc, Skeleton, Imp |
| Rare | 4–7 | Myconid, Troll |
| Very rare | 2–3 | Mimic |
| Legendary | 0–1 | Baby Dragon |
| Secret | (flag) | Wraith, Golem, Storm Elemental |

Shininess is a separate roll in `Pet::hatch`: 1 in `SHINY_ODDS` (50).

### Egg types

| Egg | Price | Effect |
|---|---|---|
| **Plain** | free | today's odds |
| **Speckled** | 25 | Common ×0.5, Uncommon ×2 |
| **Glowing** | 60 | no Commons; Rare and up ×3 |
| **Ancient** | 150 | Rare and up only; Legendary ×5 |
| **Kindred** | by rarity: 30 / 50 / 80 / 120 / 200 | a chosen species the player has hatched before (not secrets) |
| **Secret** | 120 | only secret monsters already hatched, at their normal weights against each other |
| **Gilded** (add-on) | +40 | shiny odds become 1 in 8 instead of 1 in 50; works with any egg |

Rules:

- **Paid eggs leave secrets out, except the Secret Egg.** Plain eggs keep
  today's behaviour, where a secret monster that has hatched once joins the
  normal pool. Speckled, Glowing and Ancient eggs never hatch secrets, so the
  Secret Egg is the only way to pay for one. Kindred eggs don't list secrets.
- **The Secret Egg goes on sale after the first secret monster hatches.**
  Until then its row shows as `???` with "Unlock a secret monster first".
- **The Secret Egg ignores the weather for the Storm Elemental.** Today the
  Storm Elemental can only hatch during a storm (`Unlock::Weather` in
  `Nest::can_hatch`), even after it has hatched once. Without this exception,
  a player whose only secret is the Storm Elemental could buy a Secret Egg
  that can't hatch anything on a clear day. Plain eggs keep the storm rule.
- **If more secret monsters are added**, the Secret Egg could split into
  themed eggs (Undead, Elemental, Construct). For now there is one.
- **An egg with nothing to hatch can't be bought.** For example, an Ancient
  Egg before any Rare species is unlocked. Its row is dimmed with the reason.
- **A newly unlocked secret still comes first.** When a secret has just
  unlocked, the next egg is the free guaranteed hatch, as it is today. A
  bought egg waits in `next_egg` until the one after, so a purchase is never
  lost.
- **When a bought egg arrives.** It replaces the next egg laid. If the
  current pet is still an egg that hasn't been tapped, the shop offers to
  swap the bought egg in straight away.
- **Each egg type has its own sprite**, so the player can see what is in the
  nest. This covers the "secret egg sprite" idea in `AI_SUGGESTIONS.md`.
- **The odds preview.** Each egg row shows the top hatch chances for the
  player's current pool, such as "Troll 22% · Myconid 26% · …", worked out
  with the same code as the real pick.

### Code

```rust
// shop.rs
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EggKind { #[default] Plain, Speckled, Glowing, Ancient, Kindred(Species), Secret }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Egg { pub kind: EggKind, pub gilded: bool }

impl EggKind {
    /// Weight multiplier for a species' rarity tier (0 leaves it out).
    pub fn factor(self, s: Species) -> f32;
}
```

- `Pet` gets `egg: Egg`, which defaults to Plain, so no save version bump is
  needed.
- `Nest::pick(weather)` becomes `Nest::pick(weather, egg)`. The weighted
  draw scales each weight by `egg.kind.factor(s)`, using whole numbers
  (weight × 10 × factor) so `gen_range` still works on `u32`.
- `Pet::hatch` uses 8 instead of `SHINY_ODDS` when `egg.gilded` is set.
- `Journal` gets `next_egg: Option<Egg>`, which is used up when the next egg
  is laid.

---

## 3. Backgrounds

### Backgrounds for secret monsters
Each one goes on sale only once its secret monster has been unlocked. Until
then it shows as a locked silhouette with the bestiary's unlock hint. These
are in addition to the free scene each secret monster already unlocks (the
Haunted Ruin, Stone Quarry and Storm Cliff).

| Background | Needs | Price | Notes |
|---|---|---|---|
| **Moonlit Chapel** | Wraith | 100 | Indoors. A stained-glass window throwing moonbeams over broken pews. Already mocked up. |
| **Rune Sanctum** | Golem | 100 | Indoors. Pillars with rune bands, a carved stone face and a glowing rune circle. Already mocked up. |
| **Eye of the Storm** | Storm Elemental | 100 | Outdoors. A calm patch of sky inside a ring of cloud, with lightning flickering at the edges. New. |

### Backgrounds anyone can buy

| Background | Inside or out | Price | Sketch |
|---|---|---|---|
| **Luxury Villa** | outdoors | 100 | A marble terrace with a pool, columns and potted palms |
| **Fancy Garden** | outdoors | 80 | Trimmed hedges, a fountain and a rose arch |
| **Beach** | outdoors | 80 | Moving waves, a palm tree and a sandcastle; snow in winter |
| **Cozy Cottage** | indoors | 60 | A fireplace that flickers, a rug and a window showing the sky |
| **Wizard's Library** | indoors | 80 | Tall shelves, floating candles and an open spellbook |
| **Treehouse** | outdoors | 80 | A plank platform in a canopy, with leaves that change with the seasons |
| **Hot Springs** | outdoors | 80 | Steaming pools and rocks, at their best in snow |
| **Castle Throne Room** | indoors | 100 | Banners, a red carpet and a big empty throne |
| **Floating Isle** | outdoors | 120 | A grassy island above the clouds, with a waterfall off the edge |

The first batch is the **Luxury Villa, Fancy Garden, Beach and Cozy Cottage**.
The rest can follow one at a time.

Like the existing scenes, these are drawn in code at 160×100 in
`scenery.rs`. The outdoor ones show the sky for the time of day and the
weather; the indoor ones show the sky through a window, if they have one.

### Code
`Scene` is currently `Option<Species>`, where `None` is the Meadow. Shop
scenes need their own variant:

```rust
pub enum Scene { Meadow, Species(Species), Shop(ShopScene) }
pub enum ShopScene { MoonlitChapel, RuneSanctum, EyeOfTheStorm, LuxuryVilla, FancyGarden, Beach, CozyCottage, ... }
```

- `Journal::has_scene` returns true for the Meadow, for a species scene once
  that species has hatched, and for a shop scene once it has been bought.
- `ShopScene::needs() -> Option<Species>` gives the secret monster a scene
  waits for.
- This changes how `background` is stored, so bump `JOURNAL_VERSION` to 3 and
  add a migration step: `null` becomes `"Meadow"`, and a species id becomes
  `{"Species": id}`. Keep the `known_or_meadow` fallback for species from
  mods that are no longer installed.
- In the background picker, shop scenes the player hasn't bought are hidden,
  or shown with a "Shop" tag that opens the shop. I'd hide them to keep the
  picker short.

---

## 4. Other cosmetics and unlocks

- **Hats (20–60 coins).** A 16×16 overlay drawn over the pet: a party hat,
  crown, wizard hat, bow, top hat or flower crown. Each species body in
  `sprites.txt` gets a `hat x y` anchor, with a default when there's none, so
  modded monsters still work. The hat bobs and flips with the pet. One hat at
  a time, picked from the HATS tab, and it stays on across pets.
- **Toys (30–50 coins, Phase 3).** A ball, bone or bed placed in the play
  area that the pet uses when idle (kicks the ball, chews the bone, naps in
  the bed). Toys are cosmetic only and don't change any stats.
- **Strange Chest (150 coins).** Unlocks the Mimic, replacing its current
  unlock (`achievements 8`). Add `Unlock::Bought`, written `unlock bought` in
  `species.txt`, so mods can sell monsters too. Players who have already
  unlocked the Mimic keep it, since `journal.unlocked` is saved. The bestiary
  hint becomes "Sold in the shop".

---

## 5. Saving

New `Journal` fields. Every one has a default, so older journals load with
0 coins and nothing owned:

```rust
pub coins: u32,
pub owned: BTreeSet<Item>,     // Hat, ShopScene, Toy, Chest
pub next_egg: Option<Egg>,
pub hat: Option<Hat>,
// Counts gets `earned: u32` and `spent: u32`
```

- The only change that needs a migration is the `Scene` enum (journal
  version 3, see Section 3).
- `Pet` gets `egg: Egg` with a default, so `SAVE_VERSION` stays at 3.
- Save the journal straight after every purchase and every payout, as is
  already done after games.

---

## 6. UI

- **How to open it.** The icon row is full: seven 18px icons on a 22px
  step, in a 160px-wide column. A shop icon (`ico_shop`, a coin or a market
  stall) **replaces the music toggle**, since Settings already has volume.
  The `M` key keeps muting.
- **The header** always shows a coin sprite and the balance.
- **The shop screen** is a new `Screen::Shop` with tabs, like the bestiary's
  MASTERY tab: **EGGS · HATS · PLACES · TOYS**. The TOYS tab only appears
  once toys exist.
- **Each row** shows the item's sprite, its name, and its price, OWNED, or
  ON (for the hat being worn). Egg rows add a second line with the odds
  preview. Rows the player can't afford are dimmed. A locked row shows a
  silhouette and its unlock hint.
- **Buying.** Tap or press Enter. Items over 50 coins ask "Buy for N? Yes /
  No" first. Without enough coins, the message bar says "Not enough coins!".
  Buying a hat puts it on; tapping an owned hat takes it on or off.
- **Kindred Egg.** Selecting it opens a list of the species the player has
  hatched, each with its price.
- **Keyboard and controller.** The shop uses the same page cursor as the
  other screens (`page_items`, `page_focus`).
- **Code.** A new `shop.rs` holds the catalogue (items, prices, availability,
  `buy()`, egg odds). The drawing goes in `screens.rs` and the input in
  `input.rs`.

---

## 7. Achievements and stats

- New achievements: **Piggy Bank** (hold 500 coins), **Big Spender** (spend
  1,000), **Egg Collector** (hatch from every egg type) and **Fashionista**
  (own 5 hats).
- The Stats screen adds lifetime coins earned and spent.

---

## 8. Tests

- Earning: games and drills pay by score, and offline catch-up earns nothing.
- `buy()`: succeeds and takes the coins; fails without enough coins or for
  something already owned; and the Secret Egg and secret backgrounds can't be
  bought before their unlock.
- Egg odds, with a fixed seed: each tier factor, secrets left out of paid
  eggs, the Secret Egg hatching only secrets that have hatched before and
  ignoring the weather, an empty pool blocking a sale, and Gilded shiny odds.
- A pending new secret pushes `next_egg` to the egg after.
- Journal migration from version 2 to 3 for `background` (Meadow, a species
  scene, and a species from a removed mod).
- An old journal loads with 0 coins, nothing owned and no egg waiting.
- `unlock bought` parses, and the Mimic unlocks when the chest is bought.

---

## 9. Build order

| Phase | Size | Contents |
|---|---|---|
| 1 | M | Coins and earning, `Item` and `shop.rs`, the shop screen with the EGGS tab, every egg type, the Strange Chest and `Unlock::Bought`, the coin header and sound, tests |
| 2 | S–M | Hats: anchors in `sprites.txt`, the overlay, the HATS tab, the first 4–6 hats |
| 3 | M | The `Scene` enum and journal migration, the PLACES tab, the three secret backgrounds and the first four shop backgrounds |
| 4 | M | Toys and idle behaviour, the rest of the backgrounds, the new achievements |

## 10. Decisions made in phase 1

- **Kindred Eggs leave out Legendaries** as well as secrets, so the Ancient
  Egg stays the only paid route to a Baby Dragon.
- **Gilding is asked after picking an egg**: "Gild the Glowing Egg?" with
  YES (price + 40), NO (price) and BACK. This prompt is also the purchase
  confirmation for eggs. The Plain egg is only sold gilded (40).
- **The Strange Chest has its own UNLOCKS tab**, next to EGGS. A mod sells a
  monster with `unlock bought <price> <name>`; the name is the shop item's
  ("Strange Chest"), and the row shows the monster's disguise sprite, if it
  has one, until it's bought.
- **One bought egg waits at a time.** Egg rows say "An egg is already
  waiting" until it's laid. If the egg on screen hasn't been tapped
  (`Pet::tapped`), a bought egg replaces it at once, without asking.
- **A newly unlocked secret only overrides a Plain egg** (`Nest::first`). A
  bought egg is laid after the secret's egg (`Journal::take_egg`), and if a
  secret unlocks while a bought egg is in the nest, the bought egg keeps its
  own odds and the secret waits for the next Plain egg.
- **The coin balance sits under the icon row**, at the top right of the play
  area, rather than in the header: there's no room in the header beside a
  long name such as "TRUFFLE THE QUICKSILVER SLIME" and the energy meter.
  CHUBBY moved down a row to make room.
- **The shop's key is K.** The music icon's place went to the shop, and music
  is still in Settings and on the V key. (The `M` key was never mute: it's
  Meds.)
- **Happy-pet coins** need every need above half (Food only for monsters that
  eat), no sickness and an awake pet, and never accrue during catch-up.
  Drills pay 2 for winning at least half their rounds, else 1.
- Lifetime coins earned and spent are counted (`Counts::earned`, `spent`)
  but not shown yet: the Stats screen line comes with phase 4.

## 11. Open questions

- **Prices.** The numbers above are first guesses. Play a few days on Normal
  speed and check how long the 150-coin items take to earn.
- **Paid eggs and secrets.** This plan keeps secrets out of Speckled,
  Glowing and Ancient eggs so the Secret Egg is the only paid route. The
  alternative is to let them in at their rarity weight.
- **Android.** Nothing here is desktop-only, but the shop screen needs
  checking on a tall phone layout.
