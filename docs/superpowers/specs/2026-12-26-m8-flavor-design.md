# M8: text, flavor and meta

Status: approved by the owner, 2026-12-26, from v0.16.0 (`35154e8d2`). Plan of part A: [M8a](../plans/2026-12-26-m8a-visions.md).
Roadmap: [M8 — Text, flavor and meta](../../roadmap.md#m8--text-flavor-and-meta--m).

## Intent

The rules of the game are C's. What is left is what the hero sees and is told:
hallucination, the Oracle, enlightenment, the options, the last commands, the
end of the game and the levels of dead heroes.

## What was measured (2026-12-26)

- **C functions with mechanics and no port: 198, 11,670 lines.** Most of them belong
  to the options, the status line's highlights, the debug commands and the
  window menus.
- **Markers in `crates/` that name M8: 684 lines, 447 observable in play.** The
  other 237 are hooks of the sound library, lines of the debug log and redraws
  that our frontends do not need. By theme: hallucination 97, options with the
  named fruit and the roleplay starts 77, display effects 96, bones 28.
- **The parity tables undercount.** Of their 292 rows that are not ✅, 154 look
  done by the code of today, 110 are partial, 24 missing, and 4 make no sense
  here. 84 of the 154 rest on names and searches; the function was not read.

## Parts and releases

| Part | Release | What it holds |
|---|---|---|
| A: visions and texts | v0.17.0 | hallucinated names, colours, liquids, traps and gods; the Oracle, rumors, tributes in novels; achievements, conducts and the chronicle; enlightenment and `^X`; the named fruit |
| B: options and commands | v0.18.0 | the store of options and the `O` menu; autopickup, autodig, autounlock, the order of the inventory, `mention_walls`; `D`, `#wipe`, `#terrain`, help, item menus, the rings a sink eats |
| C: the end and the bones | v0.19.0 | C's bones; the end's pages, score and disclosure; the explore mode; what is left of the monsters' turn and of the map's memory |

## Calls made in this design

The owner may change any of them.

1. **The parity rows are audited first.** Each of the 154 rows gets its evidence
   or stays open. The figure of v0.17.0 is then not comparable with v0.16.0's,
   and the release says so.
2. **Wave 0 lays the ground for all parts**: a random stream for the display apart
   from the game's, a store of options, the mode of play, an event for a brief
   effect on squares, the lists of achievements and of the chronicle.
3. **Hallucination draws only from the display's stream**, as in C, so that a
   recorded game does not move by what the hero imagines.
4. **C's bones replace ours** (`nethacked-sim/src/bones.rs`, `nethacked-agent/src/bones/`).
5. **Not ported, with the reason in the tables**: shell, suspend and bug report,
   `^R`, the mouse's context menu, the Unix mail daemon, the hooks of the sound
   library, the highlights of C's status line, the debug-mode commands that
   only the C developers need.

## The ground: wave 0

Every part rests on it, whatever the cut into releases. Each item is one card.

1. **The display's random stream.** C keeps two generators, and 19 of its files
   besides `rnd.c` draw from the second. The world gets a second generator,
   seeded and saved like the first. The two places that now draw from a copy of
   the game's (`naming/floor.rs`, `naming/oname.rs`) move to it. A name asked for
   by a read-only caller must still draw, so the stream needs an interior of its
   own or a draw handed in by the caller; the card decides by the count of callers.
2. **The helpers of hallucinated names on that stream**: `hcolor`, `hliquid`,
   `rndmonnam` with the bogus names, `halu_gname`, `trapname`. The tables of
   words are extracted from C, never typed.
3. **The store of options.** One struct in the world with C's defaults, saved
   with the game. Wave 0 holds only the fields that the markers of parts A and B read.
4. **The mode of play**: normal, explore or debug. Today `wizard()` is false
   outside the `oracle` feature.
5. **A brief effect on squares** as an event, for the shield's flash, beams and
   the marks of a target. A frontend may leave it out.
6. **The achievements and the chronicle** as lists in the world.

Exit of wave 0: no golden moves, since no rule of the game reads any of it yet.

## Decided by the owner (2026-12-26)

- The cut into three releases.
- The list of what is not ported.
- The reviews of a gate run on Opus, the final review on Fable.

## Changed since

- 2026-12-26: the chronicle moved from part C to part A. An achievement writes its own line into it, and the 38 calls belong to functions that are ported already.
