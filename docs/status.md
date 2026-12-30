# Status

**In flight: M9b, effects and balance as data**, for v1.2.0 ([plan](superpowers/plans/2026-12-30-m9b-data.md), [design of M9](superpowers/specs/2026-12-29-m9-shape-design.md)).

| Wave | Cards | Lane | State |
|---|---|---|---|
| 1 | R0 a pack's item is whole, R1 the rings' table, R2 a ring of a pack | `sim` | R0 merged, R1 in work |
| 2 | B1 numbers with names | `sim` | waits for the judgement of the rings |
| 3 | Z1 version 1.2.0 | `sim` | waits for the gate |

Latest release: [v1.1.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v1.1.0) (M9a, [PR #105](https://github.com/dmytro-yemelianov/NetHackED/pull/105); [plan](superpowers/plans/2026-12-29-m9a-api.md)). The board of M9a is in the git history (`c251d65fa`).

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
