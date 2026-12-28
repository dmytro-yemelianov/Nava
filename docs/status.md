# Status

**v0.20.0 is released** (2026-12-28). Next: the measurements for M9, which change no code of the game, then the plan of 1.0: [what it still needs](roadmap.md#what-10-still-needs).
Latest release: [v0.20.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v0.20.0) (M8d, [PR #101](https://github.com/dmytro-yemelianov/NetHackED/pull/101); [plan](superpowers/plans/2026-12-28-m8d-nh501.md)). The board below is M8d's.
The board of M8c is in the git history (`5058b6950`); its reports are in `~/.cache/nethacked-m8c/reports/`.

| Task | Lane | Model | State | Commit | Note |
|---|---|---|---|---|---|
| P | orchestrator | Opus | done | | |
| P review | orchestrator | Opus | done | | 55 findings, 54 confirmed and put into the plan |
| K1 | oracle | Sonnet | done | | 4897 scenes changed, 269 tests wait for the cards |
| X1 | sim | Opus | done | | |
| T1 | rest | Opus | done | | |
| T2 | rest | Opus | done | | |
| W1 | beasts | Opus | done | | |
| W2 | beasts | Opus | done | | |
| G1 | mode | Opus | done | | |
| G2 | mode | Opus | done | | |
| Y1 | beasts | Opus | done | | |
| Y2 | rest | Sonnet | done | | |
| F1 | surface | Sonnet | done | | |
| Z1 | sim | Sonnet | done | | |

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
