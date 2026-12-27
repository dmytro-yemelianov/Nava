# Status

**M8b — options and commands** (v0.18.0): [design of M8](superpowers/specs/2026-12-26-m8-flavor-design.md) and [plan](superpowers/plans/2026-12-27-m8b-options.md).
Latest release: [v0.17.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v0.17.0) (M8a, [PR #95](https://github.com/dmytro-yemelianov/NetHackED/pull/95)).
The board of M8a is in the git history (`6bd87cc7c`); its reports are in `~/.cache/nethacked-m8a/reports/`.

| Task | Lane | Model | State | Commit | Note |
|---|---|---|---|---|---|
| P | orchestrator | Opus | done | | |
| P review | orchestrator | Opus | done | | 48 findings, 46 confirmed and put into the plan |
| X1 | sim | Sonnet | done | `ebea940d0` | |
| X2 | sim | Sonnet | done | `61f244054` | |
| O1 | oracle | Sonnet | done | `c53ee5b8c` | 488 scenes; 24 of M8a recorded again |
| O2 | oracle | Sonnet | done | `54aff1bbf` | 123 of 488 scenes whole at the start |
| P1 | pick | Opus | done | `29633df50` | |
| P2 | pick | Opus | done | `652d1067f` | |
| W1 | walk | Opus | done | `0e9400baf` | |
| W2 | walk | Opus | done | `ddaec8e94` | |
| I1 | pack | Opus | done | `eb6d6d2d9` | |
| I2 | pack | Opus | done | `9d0fd56ee` | |
| L1 | look | Opus | done | `9d7ac0a3e` | |
| L2 | look | Opus | done | `f8d69bfc5` | |
| L3 | look | Opus | done | `e15d12153` | |
| U1 | surface | Sonnet | done | `1905a5ddf` | |
| Y1 | pack | Opus | done | | 13 repairs of gate 1 |
| Y2 | look | Opus | done | | 14 repairs of gate 1 |
| Y3 | oracle | Sonnet | done | | 2 repairs of gate 1 |
| F1 | surface | Sonnet | done | | |
| F2 | surface | Sonnet | done | | |
| Z1 | sim | Sonnet | done | | |
| Final review | orchestrator | Fable | done | | 16 findings, 16 confirmed |
| Y4 | pack | Opus | running | | 11 repairs of the final review |
| F3 | surface | Sonnet | running | | 5 repairs of the final review |

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
