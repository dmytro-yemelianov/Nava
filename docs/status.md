# Status

**M8 is complete with v0.19.0.** Next is 1.0: [what it still needs](roadmap.md#what-10-still-needs), not cut into cards yet.
M8c, the end and the bones: [design of M8](superpowers/specs/2026-12-26-m8-flavor-design.md) and [plan](superpowers/plans/2026-12-27-m8c-ending.md).
Latest release: [v0.19.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v0.19.0) (M8c, [PR #99](https://github.com/dmytro-yemelianov/NetHackED/pull/99)).
The board of M8b is in the git history (`d5ba8e75c`); its reports are in `~/.cache/nethacked-m8b/reports/`.

| Task | Lane | Model | State | Commit | Note |
|---|---|---|---|---|---|
| P | orchestrator | Opus | done | | |
| P review | orchestrator | Opus | done | | 44 findings, 41 confirmed and put into the plan |
| X1 | sim | Sonnet | done | `91f809093` | only `legacy` moved the goldens |
| X2 | sim | Sonnet | done | `91f809093` |  |
| S1 | sim | Sonnet | done | `91f809093` | 204 of 420 markers closed; two combat goldens moved by the new events |
| O1 | oracle | Sonnet | done | `328d36d1f` | 162 scenes |
| O2 | oracle | Sonnet | done | `e8d5f916c` | 31 of 167 scenes whole at the start |
| B1 | bones | Opus | done | `7ead2e246` | its scenes wait for E1's questions and for level 1 in the overview |
| B2 | bones | Opus | done | `7ead2e246` | 15 of 24 scenes whole |
| E1 | end | Opus | done | `e7a391408` | 49 of its 50 scenes whole; `v1-choke` is left |
| E2 | end | Opus | done | `e7a391408` | 15 of 18 scenes whole; no frontend calls `prscore` yet |
| T1 | mode | Opus | done | `ccc19b496` | the way back at a quit is wired by E1 |
| M1 | mode | Opus | done | `ccc19b496` | with T1, 13 more scenes whole |
| R1 | rest | Opus | done | `e2150a545` | 144 markers down to 79 on its lane; F206, F225 closed |
| R2 | beasts | Opus | done | `7258b2ebf` | its 3 scenes whole; a monster's question ends its move after the answer |
| P1 | rest | Sonnet | done | `3db7348b0` | |
| A1 | rest | Sonnet | done | `6193315e1` | 508 of 543 rows present |
| F1 | surface | Sonnet | done | `48e0ee111` | |
| F2 | surface | Sonnet | done | `f33515b7d` | |
| OR | oracle | Sonnet | done | | the kit's repair: 15 more scenes whole; F231 to F233 |
| Y1 | end | Opus | done | `8907a8ef4` | GR38-1 to GR38-9 of gate 1's review |
| Y2 | beasts | Opus | done | `c615c6fc6` | GR38-10 to GR38-17 of gate 1's review |
| Y3 | surface | Opus | done | `3015fe639` | the rest of the cursor's keys |
| Y4 | end | Opus | done | `489362205` | the audit's differences |
| F3 | surface | Sonnet | done | `64a957f6a` | the hero's name on the page |
| F4 | rest | Sonnet | done | `359398189` | what the audit found in the interface |
| Y5 | end | Opus | done | `e371de9f5` | the final review's findings in the engine |
| F5 | surface | Sonnet | done | `f0aac7051` | the final review's findings in the frontends |
| Z1 | sim | Sonnet | done | `20985f56a` | |

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
