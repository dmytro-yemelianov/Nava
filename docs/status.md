# Status

**In flight: M11, what five agents met when they played v1.3.0** (branch `feat/m11`). A new variant of the rules is planned after it.

| Card | What | State |
|---|---|---|
| J1 | `nethacked-jsonrpc` goes | merged |
| D1 | F130, F184, T7; the seven other old findings closed | merged |
| W1 | the page is built for size | merged |
| P1 | remembered doors and engravings, a count with a boulder, a journey that goes nowhere | merged |
| P2 | the server's answers: whole turns, questions, shorter state | merged |
| U1 | Ukrainian names in the right case | merged |
| G2 | agents play again on the repaired server | done: three games, one of them in Ukrainian |
| U2 | the Ukrainian wording of that game, and GR48-6 to GR48-24 | merged |
| N1 | the game reads the Ukrainian names it shows | merged |
| G8 | gate: reviews GR48 (24 findings) and GR49 (9), all repaired; F260, the starting items of a rule pack; smokes, full check | done, [PR #112](https://github.com/dmytro-yemelianov/NetHackED/pull/112) |

Latest release: [v1.3.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v1.3.0) (M10, [PR #110](https://github.com/dmytro-yemelianov/NetHackED/pull/110); [plan](superpowers/plans/2026-12-30-m10-agent-api.md)). The board of M10 is in the git history (`6d74f79f7`).

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
