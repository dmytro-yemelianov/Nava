# Status

**M8a — visions and texts** (v0.17.0): [design of M8](superpowers/specs/2026-12-26-m8-flavor-design.md) and [plan](superpowers/plans/2026-12-26-m8a-visions.md).
Latest release: [v0.16.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v0.16.0) (M7c, [PR #92](https://github.com/dmytro-yemelianov/NetHackED/pull/92)).
The board of M7c is in the git history (`897b6836`); its reports are in `~/.cache/nethacked-m7c/reports/`.

| Task | Lane | Model | State | Commit | Note |
|---|---|---|---|---|---|
| P | orchestrator | Opus | done | | 8 port cards; `--owners`, `--seams-check` and `--calls` 0 |
| P review | orchestrator | Opus | done | 41 findings, 40 confirmed and put into the plan | |
| X1 | sim | Sonnet | done | the display's stream, `fa8344010` | |
| X2 | sim | Sonnet | done | the options and the mode of play | |
| X3 | sim | Sonnet | done | the state of the pages | |
| O1 | oracle | Sonnet | done | 635 scenes, `ddb786079` | F226 |
| O2 | oracle | Sonnet | done | 653 scenes played, 54 whole at the start; `339684f9c` | F226 fixed; F227, F228 |
| V1 | vision | Opus | done | 81 of 85 scenes whole; `cf93a6cd4` | F228 fixed; draws at a death (bones, M8c) |
| V2 | vision | Opus | done | 54 of 67 scenes whole; `cf93a6cd4` | F215 fixed; 11 scenes stop at `do_look`, the client's cursor (M8c) |
| R1 | lore | Opus | done | 43 of 43 scenes whole; `9a30aca3f` |  |
| R2 | lore | Opus | done | 28 of 40 scenes whole; `9a30aca3f` | the other 12 stop at `do_look`, the client's cursor (M8c) |
| A1 | deeds | Opus | done | 94 of 94 scenes whole; `71f61a6f2` | the pages are drawn by F1; blind, nude and ascended at the end M8c |
| A2 | deeds | Opus | done | 23 of 28 scenes whole, the other five played by the agent's test; `71f61a6f2` | the order in use has no mark in the menu (M8c) |
| E1 | insight | Opus | done | 119 of 121 scenes whole; `80d270432` | the end waits for `disclose` (A2) |
| E2 | insight | Opus | done | 175 of 175 scenes whole | F227 and F229 fixed |
| U1 | surface | Sonnet | done | 701 words in six tables; `bb328b218` | role gods and real monsters have no cases (F1) |
| Gate 1 review | orchestrator | Opus | done | 9 findings, 7 confirmed and 2 in part | GR34-1 to GR34-9 |
| Y1 | vision | Opus | done | GR34-1 to GR34-9 without GR34-7 (F1), F229; `143f94be5` | C's draws for bones after a death (M8c) |
| Y2 | oracle | Sonnet | done | five more scenes whole, `r1-delphi` cut at a whole command | `water-freeze` keeps its old cut |
| F1 | surface | Sonnet | done | GR34-7 fixed; `b1cd1133e` | brief effects have no sender in the engine (M8c); two gaps in Z1 |
| Z1 | sim | Sonnet | done | version 0.17.0, wasm 13.6 MB; `lane/sim` c366e75d9 | quest texts are English in Ukrainian |
| Y3 | sim | Opus | done | GR35-1 to GR35-3, and `vamp_stone`'s name; `lane/sim` 980247dcc | the greeting's changed alignment and sex (F230) |
| F2 | surface | Sonnet | done | GR35-4 to GR35-16; `lane/surface` 3f10c0e3a | the time played on the page counts from the zone read at the start |

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
