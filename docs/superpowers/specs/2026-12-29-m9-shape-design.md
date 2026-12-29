# M9: the shape of the engine and its data

Status: approved by the owner with its three calls, 2026-12-29. From v1.0.0 (`0f1e95497`).
Roadmap: [M9 — Shape of the engine and its data](../../roadmap.md#m9--shape-of-the-engine-and-its-data--after-10-owner-2026-12-26). Figures before: [m9-measurements.md](../../m9-measurements.md).

## Intent

Someone who wants to change a number or add a common object edits data. Someone
who wants to write a frontend reads one small API. The game plays as before.

## What was measured (2026-12-29)

- **The rules are one knot.** A count of calls by name between the engine's 174
  top modules (tests and the replay left out) puts 148 of them, 222,699 of
  227,597 lines (97.8%), in one cycle: each reaches each other. It is C's own
  shape. A Rust crate cannot depend on itself through another, so no rule
  module can leave the engine alone.
- **A split would buy little.** `cargo check` after a touch takes 3 s, the
  engine's test binary 9 s.
- **What can leave:** the replay of C's traces (`oracle`, 13,362 lines), the only
  large part that is no part of the game.
- **Frontends read the engine's insides.** `world()` is called 59 times in the
  terminal, 20 in the page's crate, 54 in the Python module and 180 in the
  agent crate, which is itself the layer meant to hide it.
- **A ring's facts are in 26 files.** The property a ring gives is in the tables
  already (`oprop`). What putting it on, taking it off, eating it, dropping it
  down a sink and charging it do is in `match` arms by its name.
- **434 object kinds are named in the engine's code, on about 3,000 lines.** The
  most named are those with rules of their own: boulders, corpses, statues.
  They stay code.
- **Rule packs exist** (`nethacked-pack`, `packs/examples/hard-mode`): they can
  change the fields of the tables. They cannot give an object an effect, and
  their section for balance (`MechanicsSection`) is empty.

## Parts and releases

| Part | Release | What it holds |
|---|---|---|
| A: the API and the replay | v1.1.0 | One read-only view of the game for every frontend, and commands as the only way to change it. `world()` is no longer public outside the agent crate. The replay moves to a crate of its own. Lookups by a name's text become lookups by id, the maps keyed by a square become arrays, and a save writes a level once and without field names for each square. |
| B: effects and balance as data | v1.2.0 | The rings' effects in a table beside C's, then a stop to judge. If the test below is passed: amulets, potions, wands and worn armor, one group at a time. Balance numbers in `MechanicsSection`. |

### Part B's first group: the rings

One row for each of the 28 rings, in a table written by us and checked against C's
order. C's extracted tables keep their form. A row has: what the ring adds to
while worn (an attribute, to-hit, damage, protection), the named handler of its
on and off messages if it has one, what eating it gives, and its line at a sink.
Handlers stay Rust functions: the table names them and holds no language of its own.

**The test of the rings.** Both must hold, or the other groups are not done:

1. A rule pack adds a new ring that gives a property and a bonus, with no line of Rust.
2. The engine has fewer lines about rings than before, the table counted.

### Balance numbers

Only a number that someone would tune: prices and their factors, chances of
random objects and monsters, durations of potions and spells, prayer's timeout.
Each gets a name, C's value and its place in C. The others of about 2,000 dice rolls stay
beside their rule.

## What does not change

- No golden moves, and every recorded scene that replays whole at v1.0.0 (4234 of 4286) still does.
- The order of the random draws, the words and the keys.
- A save of 1.0 is not read by 1.1 (owner: no backward compatibility).
- New rules are a rule pack, never an edit of the original's values.

## Calls of the owner (approved 2026-12-29)

1. **The engine is not cut into smaller crates.** The approved outline said "in
   smaller crates". The knot above makes that a rewrite of the rules, with a high
   risk to the match with C, for a build that is already fast. Proposed: the
   replay leaves, the API narrows, and the rules stay one crate.
2. **`nethacked-py` and the Gym environment are removed.** 1,280 lines with 12 tests that no
   check of ours runs. An agent can play through MCP, JSON, GraphQL.
   The other way is to keep it and move it to the new API in part A.
3. **The rings decide.** If their test fails, part B keeps the balance numbers and
   ends there.

## Order of work in part A

1. The replay's crate, and the ids in place of names: small and separate.
2. The view: list what the four frontends read today, group it, write it once in the agent crate.
3. The frontends move to it one at a time: page, then terminal, then `world()` closes. MCP and GraphQL live inside the agent crate and keep it as a private part.
4. The save's form, last, since every test of saves reads it.
5. The same measurements again, written beside the first.
