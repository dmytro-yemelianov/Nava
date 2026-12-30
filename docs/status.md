# Status

**In flight: M12, the comfort rules** ([PR #115](https://github.com/dmytro-yemelianov/NetHackED/pull/115) merged, repairs on `feat/comfort-2`, [plan](superpowers/plans/2026-12-30-m12-comfort.md)). A rule pack with less walking by hand; the original stays the default.

| Card | What | State |
|---|---|---|
| C1 | the engine: the switches, `explore`, the pack | done |
| C2 | scores of a ruleset of its own | done |
| C3 | `explore` in the terminal, on the page and on the server | done |
| C4 | gate and review GR50 | done, 15 findings fixed |
| C5 | agents replay the eight games | done; what they met is repaired on `feat/comfort-2` |

Latest release: [v1.4.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v1.4.0) (M11, [PR #112](https://github.com/dmytro-yemelianov/NetHackED/pull/112)). The board of M11 is in the git history (`142c742a7`).

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
