# Status

**In flight: M9a, the API and the replay** ([plan](superpowers/plans/2026-12-29-m9a-api.md)), for v1.1.0. The design of M9 is [here](superpowers/specs/2026-12-29-m9-shape-design.md).
Latest release: [v1.0.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v1.0.0) (M8e, [PR #103](https://github.com/dmytro-yemelianov/NetHackED/pull/103); [plan](superpowers/plans/2026-12-29-m8e-v1.md)). The board of M8e is in the git history (`1a36917e6`).

| Task | Lane | Model | State | Commit | Note |
|---|---|---|---|---|---|
| P | orchestrator | Opus | done | | |
| P review | orchestrator | Opus | done | | 15 findings, all put into the plan |
| P1 | book | Sonnet | done | `7a7531689` | the Python module and the Gym environment are gone |
| O1 | oracle | Sonnet | done | `6780b80e9` | the crate `nethacked-replay`; 4793 tests before and after, the replay tables unchanged |
| W1 | surface | Sonnet | done | `a53b8acce` | `Session::view()`, 149 lines, gives out no world and no engine id |
| W2 | surface | Sonnet | done | `3ca46043a` | the page and the terminal read the view; the page's JSON is byte for byte the same |
| I1 | sim | Sonnet | done | `51cc98232` | species are ids; 1560 batch games give the same save |
| I2 | sim | Sonnet | done | `2b10edfcb` | `Grid<T>`; the same 1560 games; 5732 tests; the benchmark takes about 17% less CPU |
| W3 | surface | Sonnet | done | `c396db1df` | the world is public only with `staging`; a CI step guards it; 1080 tests of the four crates |
| S1 | sim | Sonnet | done | `89ceeac36` | the squares as runs, `levels` gone; a 10-level save 1.79 -> 0.88 MB; 5749 tests, 1560 games end in the same world |
| Final review | orchestrator | Fable | done | `9dc69c9bd` | 1 finding, in the save's runs, repaired with tests |
| Z1 | sim | Sonnet | done | `2b6a05712` | version 1.1.0; a bot's turn 78 -> 63 µs of CPU; the build after a changed line is no faster |

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
