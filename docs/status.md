# Status

**In flight: M10, the agent API**, for v1.3.0 ([plan](superpowers/plans/2026-12-30-m10-agent-api.md)).

| Wave | Cards | Lane | State |
|---|---|---|---|
| 1 | A1 the player's seat | `api` | merged |
| 1 | A2 GraphQL goes | `sim` | merged |
| 2 | A3 the server: games by id, both revisions of MCP | `api` | merged |
| 3 | A4 the recording | `api` | merged |
| 3 | A5 the programs in the release | `sim` | merged; trial run on GitHub |
| 4 | Z1 version 1.3.0 | `sim` | waits for the repairs of GR46 (lanes `api` and `sim`, running) |

Latest release: [v1.2.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v1.2.0) (M9b, [PR #107](https://github.com/dmytro-yemelianov/NetHackED/pull/107); [plan](superpowers/plans/2026-12-30-m9b-data.md)). The board of M9b is in the git history (`1abfc4b63`).

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
