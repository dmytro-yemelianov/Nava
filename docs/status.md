# Status

**In flight: M8e, release 1.0** ([plan](superpowers/plans/2026-12-29-m8e-v1.md)): every recorded difference closed or decided, the quest in Ukrainian. The [measurements for M9](m9-measurements.md) are taken.
Latest release: [v0.20.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v0.20.0) (M8d, [PR #101](https://github.com/dmytro-yemelianov/NetHackED/pull/101); [plan](superpowers/plans/2026-12-28-m8d-nh501.md)).
The board of M8d is in the git history (`a0e839372`).

| Task | Lane | Model | State | Commit | Note |
|---|---|---|---|---|---|
| P | orchestrator | Opus | done | |  |
| P review | orchestrator | Opus | done | | 54 findings confirmed and put into the plan |
| R1 | bones | Sonnet | done | `6fc7e5c57` | two true gaps: F89 to U2, F224 to E2 |
| Q1 | lore | Sonnet | done | `a282f8dbd` | the section common, the legend, the curses and the arrivals are Ukrainian |
| E0 | rest | Opus | done | `dacaf1b03` | 15 settings, two lists of patterns, every question's default |
| E3 | beasts | Opus | done | `547424beb` | twelve functions against C, eight differences repaired |
| K1 | oracle | Opus | done | `a5fbf194f` | the replays see more; no slip of the engine found |
| Q2 | lore | Sonnet | done | `fd086a3e0` | six roles in Ukrainian, read by an Opus reviewer: 107 corrections |
| Q3 | book | Sonnet | done | `2cb89126c` | seven roles in Ukrainian, read by an Opus reviewer: about 230 corrections |
| E1 | rest | Opus | done | `fc0726a96` | names, coins, the hero's recorded sex, questions one after another |
| E2 | rest | Opus | done | `3f0eceaca` | `^A` and counts in the engine, the cursed book's charge, a game saved at "Die?" |
| U1 | surface | Sonnet | done | `49e427750` | status in two or three lines, menu colours and symbols, `force_invmenu`, `query_menu` |
| U2 | surface | Sonnet | done | `49e427750` | defaults, `--More--`, `number_pad`, `perm_invent`, `^A` in both frontends |
| U3 | surface | Sonnet | done | `49e427750` | the tap, `-s`, the extended log, limits of MCP over HTTP |
| Y1 | surface | Sonnet | done | | the review's repairs in the frontends |
| Y2 | rest | Opus | done | `8c0d4dd73` | the review's repairs in the engine |
| Z1 | sim | Sonnet | done | `c95ba67e4` | version 1.0.0, README, the last leftovers; old saves and bones are refused |
| V1 | surface | Sonnet | done | `7d2020a59` | the final review's repairs in the frontends |
| V2 | rest | Opus | done | `b880d9ea4` | the final review's repairs in the engine |
| V3 | sim | Sonnet | done | `a0cd9451e` | the final review's repairs in the documents |

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
