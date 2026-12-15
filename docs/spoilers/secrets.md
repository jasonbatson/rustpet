# RustPet secrets

**Spoilers!** This page lists RustPet's secret monsters and how to find them.
The game keeps them hidden: a secret monster has no bestiary row, background
or shop item until you've unlocked or hatched it. The [README](../../README.md)
covers everything else.

## Secret monsters

Besides the ten everyday monsters, three extra monsters are rarer prizes.
Until you unlock one, the game doesn't mention it at all. When you do, the
game says "Something stirs... a secret egg!", the monster appears in the
bestiary, and the **next egg to hatch is certain to hold it**. After that it
joins the others and can hatch again at its usual odds. Their rarity shows as
"Secret".

| Monster         | Unlocked by                          | Temperament                         | Talent   |
|-----------------|--------------------------------------|-------------------------------------|----------|
| Wraith          | Burying 5 monsters                   | Lonely, and grows faster at night   | Magic    |
| Golem           | Reaching 15 forms in the bestiary    | Never sick, but slow to heal        | Strength |
| Storm Elemental | An egg hatching during a storm       | Loves rain and thunder, tires fast  | Speed    |

The Storm Elemental needs no unlock, only the weather: the first egg that
hatches during a storm is certain to be one. After that, an egg hatching in a
storm has about a 1 in 6 chance once most monsters are unlocked (none in any
other weather).

### Wraith
A hooded ghost with glowing eyes and a wisp of a tail. Wraiths eat and dirty
little, but get lonely (bored) **40% faster**, and like Myconids they **grow up
twice as fast at night**. Favourite food: a candle.
*Forms: Wraith · Shade (sickly green, flies) · Poltergeist (white sheet, top hat) · reserved: Wraith King (crown and staff)*
*Mastery: Revenant (Strength, chained armour) · Phantom (Speed, trailing wisps) · Lantern Wraith (Magic)*
*Names: Wisp, Hollow, Gloam, Murk, Shiver, Vesper*

### Golem
A stone block with a glowing rune on its chest. Golems **never get sick** and
tire slowly, but they heal at only 70% of the usual rate and get bored when
left idle. Favourite food: ore.
*Forms: Golem · Rubble Golem (crumbling, flies) · Clay Golem (terracotta, flower crown) · reserved: Ancient Golem (gold, cape and crown)*
*Mastery: Siege Golem (Strength, molten core) · Clockwork Golem (Speed, brass and a wind-up key) · Crystal Golem (Magic)*
*Names: Cobble, Flint, Basalt, Pebble, Tor, Slab*

### Storm Elemental
A little thundercloud with a lightning-bolt tail. It **loves rain**, isn't
scared of thunder, and tires a little faster. Favourite food: hail.
*Forms: Storm Elemental · Smog (murky brown, flies) · Sunshower (pink, with a bow) · reserved: Tempest King (crowned)*
*Mastery: Thunderhead (Strength, anvil cloud) · Cyclone (Speed, a twisting funnel) · Aurora (Magic, shimmering ribbons)*
*Names: Zap, Gust, Nimbus, Bolt, Squall, Flash*

## Backgrounds

Each secret monster unlocks a background when it first hatches. Until the
monster is revealed, its background isn't shown in the picker, even as `???`.

| Background     | Unlocked by     | Scene                                                     |
|----------------|-----------------|-----------------------------------------------------------|
| Haunted Ruin   | Wraith          | A moonlit abbey ruin, leaning graves, wisps and mist      |
| Stone Quarry   | Golem           | Terraced cliffs, cut blocks with a glowing rune, a crane  |
| Storm Cliff    | Storm Elemental | A stormy sea with lightning, a lighthouse sweeping its beam |

## The bestiary

Once revealed, the secret monsters are listed after the ten everyday ones, so
the bestiary scrolls to show them on the smallest window. The header's
counts (`SPECIES 6/13`) only include the monsters you can see, so they grow
as secrets are revealed.

## The shop

The Plain egg can hatch secret monsters at the usual odds; paid eggs never do,
except the **Secret Egg**. The Secret Egg's row only appears in the shop once
a secret monster has been revealed:

| Egg    | Price | What hatches                                                          |
|--------|-------|-----------------------------------------------------------------------|
| Secret | 120   | A secret monster you've hatched before, in any weather. On sale once one has hatched |

Secret monsters can't go in a Kindred Egg. An egg's odds line leaves out
secret monsters you haven't revealed yet.

When a secret monster has just unlocked, the next egg is still the plain one
that hatches it, and an egg bought from the shop comes after.

## Modding

`flags secret` in a species' entry makes it a secret monster: hidden until
its `unlock` condition is met (or it hatches), and certain to hatch from the
next Plain egg once it unlocks. `unlock weather storm` (or any other weather)
makes a monster that needs no unlock, only the right weather when its egg
hatches.
