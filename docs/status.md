# Status

**In flight: M10, the agent API**, for v1.3.0 ([plan](superpowers/plans/2026-12-30-m10-agent-api.md)).

| Wave | Cards | Lane | State |
|---|---|---|---|
| 1 | A1 the player's seat | `api` | running |
| 1 | A2 GraphQL goes | `sim` | running |
| 2 | A3 the server: games by id, both revisions of MCP | `api` | waits for A1 and A2 |
| 3 | A4 the recording | `api` | waits for A3 |
| 3 | A5 the programs in the release | `sim` | waits for A3 |
| 4 | Z1 version 1.3.0 | `sim` | waits for the gate |

M9b (v1.2.0) is merged on `feat/m9b` and waits for its release ([PR #107](https://github.com/dmytro-yemelianov/NetHackED/pull/107)).

Latest release: [v1.1.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v1.1.0) (M9a, [PR #105](https://github.com/dmytro-yemelianov/NetHackED/pull/105); [plan](superpowers/plans/2026-12-29-m9a-api.md)). The board of M9a is in the git history (`c251d65fa`).

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
