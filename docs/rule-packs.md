# Nava Rule Packs Guide

Rule packs allow modders, tournament organizers, and researchers to modify game data—such as monster stats and attacks, item attributes and costs, and role starting inventories—without recompiling the engine or breaking replay determinism.

---

## Overview

A **Rule Pack** is a self-contained bundle that describes modifications relative to the canonical **vanilla ruleset**.
Packs can:
- **Patch** existing entities (e.g. increase monster HP, change item cost or damage dice).
- **Add** new monsters or items (with unique names and valid attributes).
- **Remove** non-engine-required entities from generation and catalogs.
- **Provide localized names** for new entities in supported languages (English and Ukrainian).

Packs **cannot**:
- Introduce arbitrary code execution. Nava rule packs are pure data (declarative TOML or JSON).
- Break replay determinism. Given the same ruleset and seed, simulation execution is 100% reproducible bit-for-bit across platforms.
- Add new roles or attack types in P1 (roles may only be patched; new roles arrive in P2).

---

## Directory Layout

A rule pack source directory has the following structure:

```
my-pack/
├── pack.toml          # Required: pack metadata (id, name, version, base = "vanilla", description)
├── monsters.toml      # Optional: monster patches, new monsters, monster removals
├── items.toml         # Optional: item patches, new items, item removals
├── roles.toml         # Optional: role starting inventory patches
├── mechanics.toml     # Optional: numbers of play (prices, generation, durations, prayer)
└── i18n/              # Optional: localized entity name translations
    └── uk.toml        # Key-value mappings: "english name" = "українська назва"
```

### 1. `pack.toml`
Defines the pack identifier, human-readable name, semantic version, and base:
```toml
id = "hard-mode"
name = "Hard Mode"
version = "0.1.0"
base = "vanilla"
description = "A harder Nava challenge pack with buffed jackals and a new dire jackal"
```
> [!NOTE]
> In Phase 1, `base` must be `"vanilla"`. Deriving from other packs is reserved for future extensions.

### 2. `monsters.toml`
Contains a list of `[[monster]]` tables.

#### Patching an existing monster:
Specify the target monster's `name` and only the fields you wish to override. Unspecified fields retain their vanilla values.

Vanilla monsters sample HP from their level using the NetHack formulas, including special rules for golems, Riders, adult dragons and endgame elementals. Patching `base_hp` or `max_hp` selects fixed HP, so existing HP overrides keep their meaning. New monsters also use fixed HP by default. Set `sample_hp = true` to opt into sampling, or `sample_hp = false` to use the declared `base_hp` and `max_hp`; an explicit `sample_hp` value takes precedence over HP fields in the same patch. Sampling uses the simulation's seeded RNG.

Sampling currently uses the definition's `level`; NetHack's depth- and hero-based `adj_lev` adjustment is not yet modelled. The simulation supplies Astral-plane context; the sampler also supports other elemental-plane contexts for future level integration.

Resolved definitions loaded without `sample_hp` default to fixed HP. Current vanilla definitions explicitly enable sampling. Pack hashes include this policy, so a save must be loaded with its matching ruleset.
```toml
[[monster]]
name = "jackal"
attacks = [{ at = "Bite", ad = "Phys", n = 1, d = 4 }]
```

#### Adding a new monster:
Set `new = true` and provide all required monster fields:
```toml
[[monster]]
name = "dire jackal"
new = true
glyph = "d"
base_hp = 12
max_hp = 12
ac = 6
level = 2
speed = 14
alignment = "Neutral"
intrinsics = {}
attacks = [{ at = "Bite", ad = "Phys", n = 2, d = 4 }]
size = "Medium"
peaceful_by_default = false
always_hostile = true
maligntyp = 0
msound = "Other"
is_human = false
is_unique = false
mindless = false
ai_behavior = "MeleeHunter"
abilities = []
```

#### The flags and the facts of C

A species has one answer to every question of C's `mondata.h`. C keeps the answers in words: the flags `M1_*`, `M2_*` and `M3_*`, the resistances `mresists` and `mconveys`, `mr` and `mcolor`. A pack names them in text:

- `flags`: the flags without the prefix and in lowercase (`fly`, `nohands`, `hostile`, `mindless`, `see_invis`, `human`, ...). Giving `flags` replaces the whole list.
- `gen_flags`: the `G_*` flags (`uniq`, `nogen`, `genocide`, ...).
- `mr`: magic resistance in percent, a number as in C.
- `resists` and `conveys`: lists of `MR_*`/`MR2_*` names without the prefix: `fire`, `cold`, `sleep`, `disint`, `elec`, `poison`, `acid`, `stone`, `see_invis`, `levitate`, `waterwalk`, `magbreath`, `displaced`, `strength`, `fumbling`.
- `color`: the name of a `CLR_*` colour without the prefix: `black`, `red`, `green`, `brown`, `blue`, `magenta`, `cyan`, `gray`, `no_color`, `orange`, `bright_green`, `yellow`, `bright_blue`, `bright_magenta`, `bright_cyan`, `white`.

The booleans (`mindless`, `always_hostile`, `peaceful_by_default`, `is_human`, `is_unique`, `m2_race`) and `intrinsics` are other ways to write the same bits: `mindless` is the flag `mindless`, `always_hostile` is `hostile`, `peaceful_by_default` is `peaceful`, `is_human` is `human`, `m2_race` is one of `human`, `elf`, `dwarf`, `gnome`, `orc`, `is_unique` is the G flag `uniq`, `intrinsics.see_invisible` is `see_invis`, and the resistances of `intrinsics` (`fire_resistance`, `cold_resistance`, `shock_resistance`, `sleep_resistance`, `poison_resistance`, `acid_resistance`, `disintegration_resistance`) and `levitation` are the bits of `resists`. Whatever a pack writes ends up in the words, for a patch and for a new species, and a field that is taken away takes its bit away (a patch with `intrinsics = {}` removes the fire resistance of a red dragon). If a pack writes two fields that contradict each other, such as `flags = ["hostile"]` with `always_hostile = false`, the build fails with an error that names the species and both fields. `export-vanilla` writes all of these, so a species copied from the export under a new name (`new = true`) equals its model in every field but the name.

<!-- test: species_facts.rs builds the block below -->
```toml
[[monster]]
name = "ember wolf"
new = true
glyph = "d"
base_hp = 20
max_hp = 20
ac = 4
level = 4
speed = 14
alignment = "Neutral"
intrinsics = { fire_resistance = true }
attacks = [{ at = "Bite", ad = "Fire", n = 2, d = 6 }]
size = "Medium"
peaceful_by_default = false
always_hostile = true
maligntyp = 0
msound = "Other"
is_human = false
is_unique = false
mindless = false
ai_behavior = "MeleeHunter"
abilities = []
flags = ["animal", "carnivore", "hostile", "nohands"]
mr = 20
resists = ["fire"]
conveys = ["fire"]
color = "orange"

[[monster]]
name = "red dragon"
intrinsics = {}
```

#### Removing a monster:
Set `remove = true`:
```toml
[[monster]]
name = "newt"
remove = true
```
> [!WARNING]
> Engine-required monsters (such as quest leaders, quest guardians, quest nemeses, and `shopkeeper`) cannot be removed. Attempting to remove an engine-required monster fails validation.

### 3. `items.toml`
Contains a list of `[[item]]` tables for patching, adding (`new = true`), or removing (`remove = true`) items.
```toml
[[item]]
name = "leather armor"
cost = 2
```

A new item names its `material` (C's `oc_material`): `Liquid`, `Wax`, `Veggy`, `Flesh`, `Paper`, `Cloth`, `Leather`, `Wood`, `Bone`, `DragonHide`, `Iron`, `Metal`, `Copper`, `Silver`, `Gold`, `Platinum`, `Mithril`, `Plastic`, `Glass`, `Gemstone` or `Mineral`. It decides what rusts, burns, rots or corrodes the item and who can eat it. Without it the item is built with a warning and none of that damages it.
```toml
[[item]]
name = "moon blade"
new = true
class = "Weapon"
material = "Iron"
# and the other fields of a new item: weight, cost, damage_small, ...
```
The material of one of C's own items cannot be changed: validation refuses it.

### 4. `roles.toml`
Contains a list of `[[role]]` tables. Roles cannot be added or removed in P1, only patched:
```toml
[[role]]
name = "Valkyrie"
starting_items = [
    { item = "long sword", spe = 1 },
    { item = "potion of healing" },
    { item = "food ration" },
]
```
The list stands in place of the role's fixed items. An item that the role has in the original too comes in the original's number and blessing; another one comes alone and uncursed. Without `spe` an item has the enchantment it was made with. What the original draws at random stays: a Wizard's rings and potions, a Monk's spellbook, the chance of a lamp.

### 5. `i18n/<lang>.toml`
Flat key-value mappings of English names to translations:
```toml
"dire jackal" = "лютий шакал"
```

The Ukrainian file (`uk`) names the items that the pack adds in play: the name is the whole name, as the player reads it (`"wand of rime" = "жезл паморозі"`). Translations are part of the bundle but not of the ruleset hash. C's own items keep the engine's names.

---

### 6. `mechanics.toml`

Numbers of play, in five groups; those of `comfort` are switches. A name left out has the original's value; a value is given whole (a duration with `base` and `spread`, and no step if `per_blessing` is left out).

```toml
[prices]
offered = { num = 1, den = 3 }

[prayer]
timeout_at_start = 600
```

- A factor is `num` over `den`; the engine multiplies, divides and rounds in the original's order.
- A duration lasts `base` to `base + spread - 1` turns, with `per_blessing` more for a blessed potion and fewer for a cursed one (the other way round when it is negative). Where the original has no step, none may be given.
- The timeouts after a prayer, a god's anger and a gift are scaled at random, as the original does.
- A value that would draw from nothing, divide by zero, last a negative time or overflow is refused, with its key and range.
- A price factor's `num` is 0 to 100 and its `den` 1 to 100; `price_per_enchantment` is 0 to 1000.

The calculators of the handbook show the original's rules, not a pack's.

A game under a pack keeps bones, a record of scores, `xlogfile` and end files of its own, apart from the original's: in the data folder `scores/<pack>-<hash>/`, on the page in keys of their own. `nava --pack <pack> -s` lists such a record. The `--pack` stands before `-s`.

| Name | The original's | What it is |
|---|---|---|
| `prices.asked_from_dunce_or_tourist` | `{ num = 4, den = 3 }` | factor on what is asked of a dunce or a tourist |
| `prices.asked_for_unidentified` | `{ num = 4, den = 3 }` | factor on what is asked, at times, for a thing the hero does not know |
| `prices.anger_surcharge` | `{ num = 1, den = 3 }` | what an angry shopkeeper adds; taken back when he is pacified |
| `prices.offered` | `{ num = 1, den = 2 }` | the share of the price a shopkeeper offers |
| `prices.offered_to_dunce_or_tourist` | `{ num = 1, den = 3 }` | the same, to a dunce or a tourist |
| `prices.price_per_enchantment` | `10` | added to the price of a weapon or armor for each point |
| `generation.new_monster_one_in` | `70` | a random monster each turn, one chance in so many |
| `generation.new_monster_below_castle_one_in` | `50` | the same, below the Castle |
| `generation.new_monster_demigod_one_in` | `25` | the same, for a demigod |
| `generation.room_sleeper_one_in` | `3` | a sleeping monster in a new room |
| `generation.room_gold_one_in` | `3` | gold in a new room |
| `generation.room_object_one_in` | `3` | a first object in a new room |
| `generation.room_another_object_one_in` | `5` | each further object; at least 2 |
| `generation.room_box_one_in_per_room` | `{ num = 5, den = 2 }` | a box, one chance in this many times the rooms of the level |
| `durations.hallucination` | `{ base = 600, spread = 200, per_blessing = -300 }` | hallucination from a potion |
| `durations.see_invisible` | `{ base = 750, spread = 100 }` | see invisible |
| `durations.paralysis` | `{ base = 25, spread = 10, per_blessing = -12 }` | paralysis from a potion |
| `durations.sleeping` | `{ base = 25, spread = 10, per_blessing = -12 }` | sleep from a potion |
| `durations.confusion` | `{ base = 16, spread = 7, per_blessing = -8 }` | confusion from a potion |
| `durations.speed` | `{ base = 100, spread = 10, per_blessing = 60 }` | speed from a potion or the spell of haste self |
| `durations.blindness` | `{ base = 250, spread = 200, per_blessing = -125 }` | blindness from a potion |
| `durations.levitation_blessed` | `{ base = 250, spread = 50 }` | levitation from a blessed potion, or from the spell of a skilled caster |
| `durations.levitation_uncursed` | `{ base = 10, spread = 140 }` | levitation from an uncursed potion, or from the spell of an unskilled caster |
| `durations.monster_detection` | `{ base = 100, spread = 100 }` | monster detection from a potion |
| `durations.detect_monsters_spell` | `{ base = 21, spread = 40 }` | the spell of detect monsters |
| `durations.protection_layer_turns` | `10` | turns a layer of the spell of protection holds, 1 to 255 |
| `durations.protection_layer_turns_expert` | `20` | the same, for an expert |
| `prayer.timeout_at_start` | `300` | the timeout of a new hero |
| `prayer.timeout_after_answered_prayer` | `350` | after an answered prayer |
| `prayer.timeout_added_for_praying_too_soon` | `250` | added for praying too soon |
| `prayer.timeout_after_god_is_angered` | `300` | after a god is angered; never shortens |
| `prayer.timeout_after_gift` | `{ base = 300, per_artifact = 50 }` | after a gift, more for each artifact made |
| `prayer.safe_timeout_major_trouble` | `200` | the longest timeout still heard in major trouble |
| `prayer.safe_timeout_minor_trouble` | `100` | the same, in minor trouble |
| `comfort.explore` | `false` | the command `explore`: the hero walks by herself to what she has not seen, and stops at a new danger, a thing, a place or a message that matters |
| `comfort.free_journey_to_nowhere` | `false` | a journey that finds no way takes no turn |
| `comfort.push_boulders_by_count` | `false` | a count goes on after a boulder has moved |
| `comfort.gold_at_journeys_end` | `false` | a journey, and `explore`, picks up the gold it comes to, but none in a shop |

### The packs in the repository

They are in `packs/examples`, on the start screen of the page and in the archives of a release.

| Pack | What it changes |
|---|---|
| `comfort` | the switches of `comfort`, all on |
| `gentle` | patient gods, fewer monsters on the way, bad potions that wear off soon, and `comfort` |
| `treasure` | gold in every room, more things and boxes; shops charge double where the original adds a third (a dunce, a low Tourist, some unknown things) and offer a third |
| `crowded` | monsters come more than twice as often, and every other room has a sleeper |
| `austere` | half the gold and things, a quarter of the price offered, a longer wait between prayers |
| `hard-mode` | stronger jackals and a new monster, more monsters, a third offered, a longer wait between prayers: an example of every file |

## Validation Rules

When a pack is validated (`nava-pack validate`) or built (`nava-pack build`), the engine verifies:
1. **Unique Names**: Monster and item names must be unique within their catalogs.
2. **Target Existence**: Patches and removals must reference existing entities.
3. **Engine-Required Invariants**: Engine-required monsters (`shopkeeper`, `priest`, quest leaders/guardians/nemeses) and engine-required items (`amulet of yendor`, quest artifacts) cannot be removed.
4. **Valid References**: Starting items in `roles.toml` and quest monsters must exist in the resolved ruleset.
5. **Numerical Ranges**:
   - `level`: 0 to 127 (C `schar`; Demogorgon is level 106)
   - `speed`: 0 to 60
   - `ac`: -20 to 20
   - `base_hp` / `max_hp`: 1 to 10,000 (with `base_hp <= max_hp`)
   - `attacks`: `n` and `d` in 0..=255; `N`d0 with `N > 0` is invalid. C uses 0d0 for special attacks (engulf, gaze, seduction) and 0dN for "monster level + 1 dice"
   - `weight`: 0 to 10,000
   - `cost`: 0 to 100,000
   - `corpse_nutrition`: 0 to 100,000
   - `glyph`: single printable ASCII character
6. **Materials**: `material` on one of C's items is an error; a new item without it is a warning.
7. **Unknown Fields**: Unknown fields in TOML files are rejected immediately with file and field diagnostics.
8. **i18n Coverage**: Added entities without corresponding translations in present i18n files trigger warnings; an empty translation is an error.

---

## Pack Distribution: `.nhpack` Files

While pack authors edit human-readable TOML directories, packs can be compiled into `.nhpack` files:
```bash
cargo run -p nava-pack -- build packs/examples/hard-mode -o hard-mode.nhpack
```

An `.nhpack` file is a deterministic, canonical JSON file containing:
- `format`: Pack format version (`3`). A file of another version is refused with the instruction to build the pack again from its directory; older files are not converted.
- `manifest`: Pack metadata (`id`, `name`, `version`, `base`, `description`).
- `ruleset`: Complete resolved ruleset data.
- `hash`: Cryptographic SHA-256 digest (`sha256:<hex>`) of the canonical ruleset JSON.

If an `.nhpack` file is tampered with or corrupted, `load_nhpack` detects the hash mismatch and refuses to load it.

---

## `nava-pack` CLI Reference

The workspace includes a command-line tool `nava-pack`:

### `new`
Scaffold a new rule pack directory with commented template files:
```bash
cargo run -p nava-pack -- new packs/my-pack --id my-pack --name "My Pack"
```

### `validate`
Check a pack directory or `.nhpack` file for syntax errors, missing fields, range violations, or broken references:
```bash
cargo run -p nava-pack -- validate packs/examples/hard-mode
```

### `build`
Compile and validate a pack directory into a distribution `.nhpack` file and print its SHA-256 hash:
```bash
cargo run -p nava-pack -- build packs/examples/hard-mode -o hard-mode.nhpack
```

### `diff`
Display deterministic, field-by-field differences between two rulesets (supports `vanilla`, directory, or `.nhpack`):
```bash
cargo run -p nava-pack -- diff vanilla hard-mode.nhpack
```

### `export-vanilla`
Export the built-in vanilla ruleset as a clean directory of TOML files:
```bash
cargo run -p nava-pack -- export-vanilla packs/vanilla-exported
```

### `schema`
Generate JSON Schema files (`pack.schema.json`, `monsters.schema.json`, `items.schema.json`, `roles.schema.json`, `mechanics.schema.json`) for IDE auto-completion and linting:
```bash
cargo run -p nava-pack -- schema -o schemas/
```

### `simulate`
Run autonomous agent simulations across roles and seeds to stress-test game balance and check for panics or crashes:
```bash
cargo run -p nava-pack -- simulate hard-mode.nhpack --seeds 5 --turns 500
```

### `install`, `list`, `info`
Install packs into a local packs directory (`$NAVA_PACKS_DIR`, else `~/.nava/packs`, on Windows `%LOCALAPPDATA%\nava\packs`) so tools can refer to them by id:
```bash
cargo run -p nava-pack -- install packs/examples/hard-mode   # validates, builds, copies <id>-<version>.nhpack
cargo run -p nava-pack -- list                               # id, version, hash, path
cargo run -p nava-pack -- info hard-mode                     # manifest, hash, counts, diff size vs vanilla
```
`install` refuses to overwrite an installed pack that has the same id and version but a different hash, unless you pass `--force`. Pack `id` and `version` must be safe slugs (`[A-Za-z0-9][A-Za-z0-9._-]*` and `[A-Za-z0-9][A-Za-z0-9.+-]*`), because they become file names.

---

## Rule Packs in the Browser

The game's page has a pack manager, linked under the game as **Rule packs**: [`packs.html`](https://nava.yemelianov.dev/packs.html) (the developer web client has [the same](https://dmytro-yemelianov.github.io/Nava/packs.html)). It runs the same Rust pack library compiled to WebAssembly, so a pack it builds is byte-identical to the CLI's. The page speaks English and, with `?lang=uk` (the link from the Ukrainian game has it), Ukrainian; what is written in a pack's files, such as the names of its entries and fields, is English in both. It can:
- load vanilla, the bundled example packs, or your own uploads (`.nhpack`, pack `.toml` files, or a pack folder);
- show monsters, items and roles, validation diagnostics, and a field-level diff against vanilla;
- edit patches in a form (typed from the pack JSON schemas) or as raw TOML; the form `mechanics` lists every number and switch with the original's value beside it, and writes only what differs. The pack is rebuilt live; then save it or download the `.nhpack`.

![Pack manager: Hard Mode vs vanilla](images/pack-manager-diff.png)

To play on a pack in the browser, use **Play with this pack** in the manager, or `+` on the start screen: it goes through the original's rules, the bundled packs and your own (of each id the one saved last). The URL names one too: `https://nava.yemelianov.dev/?pack=hard-mode`.

A saved game of a pack is continued with that pack, whatever `?pack=` says: the page looks for it among the bundled and the stored packs. When it is not there, the page says which pack and version the save needs and keeps the save.

---

## Using Rule Packs in the TUI

To launch the Nava Terminal User Interface with a rule pack:

```bash
# Using a compiled .nhpack file
cargo run --bin nava -- --pack hard-mode.nhpack

# Using a pack directory directly
cargo run --bin nava -- --pack packs/examples/hard-mode

# Using an installed pack by id (highest installed version wins)
cargo run --bin nava -- --pack hard-mode
```

### Choosing and making a pack in the terminal

`F3` on the start screen, or `nava --packs`, opens the rule packs: the original's rules, your own packs and the ready ones that come with the game. It speaks English and Ukrainian, like the game.

- **New pack…** asks for a name; **Make your own from it…** in a ready pack copies that pack. The ready ones are not changed.
- The numbers and switches of the mechanics, the monsters, items and roles each have a form, with the original's value beside what differs. Type to search the lists; `Enter` changes a value, the arrows choose among the known ones, `Del` gives the original's back, `Ctrl+Z` undoes, `Ctrl+N` in a list makes a new entry like the chosen one.
- **Check** lists the errors and warnings of the validation, **Differences from the original** what the pack changes. A pack with errors is not played.
- **Play with this pack** builds the `.nhpack` and goes to the start screen with it. A changed pack is built as the next version, so that a game saved under the one before can still be continued.

The sources of your packs are plain TOML in `~/.nava/packs/src/<id>/`, written at every change; comments and what you wrote by hand stay. The built packs are in `~/.nava/packs/`, the folder of `nava-pack install`.

A saved game is continued with the pack it was begun with, without `--pack`, when that pack is installed.

When a custom pack is active, its name is displayed in the bottom status line:
```
Hero:Neu Dlvl:1  $:0  HP:12(12) Pw:1(1) AC:10  T:1    Wield:none [Hard Mode]
```

---

## Save File Compatibility & Determinism

Every Nava save file records a `ruleset_ref` containing:
- `id`: The pack identifier.
- `version`: The pack version string.
- `hash`: The cryptographic SHA-256 ruleset hash (or `"vanilla"` for vanilla).

When restoring a saved game, the engine checks that the active ruleset matches the save file's `ruleset_ref`. If there is a mismatch, the engine refuses to load the save with a `RulesetMismatch` error, preventing corrupted game state or replay divergence.
