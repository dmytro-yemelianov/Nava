# Status

**In flight: M9b, effects and balance as data**, for v1.2.0 ([plan](superpowers/plans/2026-12-30-m9b-data.md), [design of M9](superpowers/specs/2026-12-29-m9-shape-design.md)).

| Wave | Cards | Lane | State |
|---|---|---|---|
| 1 | R0 a pack's item is whole | `sim` | merged |
| 1 | R1 the rings' table, R2 a ring of a pack | `sim` | the trial failed: R1 is not merged, R2 is not done |
| 2 | B1 numbers with names | `sim` | merged; the gate's nine findings are closed (GR44) |
| 3 | Z1 version 1.2.0 | `sim` | merged; the final review's five findings are closed (GR45); waits for the release |

Latest release: [v1.1.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v1.1.0) (M9a, [PR #105](https://github.com/dmytro-yemelianov/NetHackED/pull/105); [plan](superpowers/plans/2026-12-29-m9a-api.md)). The board of M9a is in the git history (`c251d65fa`).

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
