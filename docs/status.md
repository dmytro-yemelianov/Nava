# Status

**M8d, the move to NetHack 5.0.1, runs** (v0.20.0, owner, 2026-12-28): [plan](superpowers/plans/2026-12-28-m8d-nh501.md). After it comes 1.0: [what it still needs](roadmap.md#what-10-still-needs).
Latest release: [v0.19.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v0.19.0) (M8c, [PR #99](https://github.com/dmytro-yemelianov/NetHackED/pull/99)).
The board of M8c is in the git history (`5058b6950`); its reports are in `~/.cache/nethacked-m8c/reports/`.

| Task | Lane | Model | State | Commit | Note |
|---|---|---|---|---|---|
| P | orchestrator | Opus | done | | |
| P review | orchestrator | Opus | done | | 55 findings, 54 confirmed and put into the plan |
| K1 | oracle | Sonnet | done | | 4897 scenes changed, 269 tests wait for the cards |
| X1 | sim | Opus | done | | |
| T1 | rest | Opus | running | | |
| T2 | rest | Opus | waits | | |
| W1 | beasts | Opus | running | | |
| W2 | beasts | Opus | waits | | |
| G1 | mode | Opus | running | | |
| G2 | mode | Opus | waits | | |
| F1 | surface | Sonnet | waits | | |
| Z1 | sim | Sonnet | waits | | |

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
