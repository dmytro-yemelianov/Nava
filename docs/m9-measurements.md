# Measurements before M9

Taken on 2026-12-29 at v0.20.0, on an Apple M5 with 10 cores and 24 GB. No code of the game was changed for them. M9's plan starts from this page, and the same figures are taken again at its end.

## Speed of the game

| What | Figure |
|---|---|
| 200 bot games, 151,500 turns in all (`nethacked-benchmark`, release) | 1.55 s on the clock, 13.3 s of CPU |
| A turn of a bot, its own planning included | about 88 µs of CPU |
| The page: compile and start the wasm (15.7 MB), in node | 12 ms |
| The page: a new game | 3 ms |
| The page: one search command, with its JSON | 0.1 to 0.4 ms |

Where a turn goes, by samples of the benchmark (a function's share includes what it calls):

| Part | Share |
|---|---:|
| the monsters' moves (`movemon_pass`) | 42% |
| what the hero remembers of the map (`update_memory`) | 30% |
| sight (`sight::view`) | 16% |
| level creation (`makelevel`) | 7% |
| `monster_for_species`, a lookup of a species by its C name | 5% |

Hashing takes about a sixth of the samples by itself and building short lists about an eighth.

**So:** the game is fast enough, and M9 is not about speed. Three things are cheap to take on the way: the species and object kinds looked up by name, the maps keyed by a square, and the memory of the map made again at each step.

## Saves

| Save | Size | gzip | Write | Read |
|---|---:|---:|---:|---:|
| level 1 | 0.32 MB | 0.02 MB | 3 ms | 8 ms |
| 9 levels visited | 1.49 MB | 0.10 MB | 13 ms | 47 ms |
| 10 levels visited | 1.79 MB | 0.11 MB | 16 ms | 42 ms |

A level takes about 160 KB. Of the 1.79 MB save, what is kept per square about rooms (`sq`) is 641 KB, the terrain (`tiles`) 174 KB, `lit` 99 KB and `last_seen` 90 KB, all written square by square, most with the names of their fields. A copy of the first level (`levels`, which nothing reads) is another 97 KB.

## Build and tests

| What | Time |
|---|---:|
| Clean build of the workspace (dev) | 35 s |
| All test binaries on top of it | 71 s |
| `cargo check` of the engine after a touch | 3 s |
| The engine's test binary after a touch: incremental / not | 9 s / 22 s |
| The same at opt-level 1: incremental / not | 8 s / 36 s |
| Run of the engine's 3733 tests at opt-level 0 | 293 s |
| The same at opt-level 1 | **67 s** |

A touch changes a file's time and not its text, so an incremental build after a real edit takes longer. In the last full check (`check-all.sh`, steps run side by side) the Rust tests took 853 s, `check-code-shape.py` 186 s, `check-test-weakening.py` 172 s, `test_brief.py` 139 s and `test_c_rust_map.py` 101 s.

**So:** opt-level 1 is on for the dev profile since this page. The Python checks grow with the size of a release's diff and run beside the Rust tests, which stay the longest step.

## Shape of the code

| Crate | Source lines | Test lines |
|---|---:|---:|
| nethacked-sim | 240,419 | 129,846 |
| nethacked-i18n | 65,415 | 3,322 |
| nethacked-data | 43,661 | 4,837 |
| nethacked-agent | 21,001 | 20,604 |
| the ten others | 30,836 | 11,499 |

- **The engine is one crate and one type.** 988 of its 1153 source files add methods to `SimulationWorld`, and it has about 10,200 functions. A crate cannot be split off while its functions are methods of that type.
- **Its largest parts:** `oracle` 13,362 lines (the replay of C's traces, no part of the game), `actions` 13,294, `splev` 10,653, `shk` 8,328, `question` 6,290, `trap` 6,202.
- **Files are small:** 49 are over 450 lines, and none over 500.
- **Little is repeated:** 1.5% of the lines stand in a run of six equal ones, 2.9% in a run of eight with the same shape. The repeats that a reader sees are sequences with different words, which this count misses.
- **Numbers in code:** about 1,850 dice rolls carry their numbers in the call.

**So:** the oracle can leave the engine first. The one type is what M9's plan has to answer; repeats by themselves are not worth a milestone.

## After part A (v1.1.0)

Taken on 2026-12-30 on the same Mac, v1.0.0 beside v1.1.0: both built from exported trees with sccache off, runs alternating, medians unless a range is given. Other work ran on the machine the whole time, so the load average stands beside each group. The first figures above are of v0.20.0 and were taken on a quieter machine: compare the two columns here with each other, not with them.

### Speed of the game

| What | v1.0.0 | v1.1.0 | Load |
|---|---:|---:|---|
| 200 bot games, 151,620 turns, on the clock (10 runs) | 2.14 s | 1.71 s | 22 to 25 |
| The same, CPU | 11.8 s | 9.6 s | |
| A turn of a bot, CPU | 78 µs | 63 µs | |
| The page: wasm size / gzip -9 | 16.44 / 5.83 MB | 16.38 / 5.83 MB | |
| The page: compile and start the wasm (7 runs) | 14.0 ms | 12.6 ms | 21 to 25 |
| The page: a new game | 3.3 ms | 3.2 ms | |
| The page: one search command, with its JSON | 0.37 ms | 0.32 ms | |

Both versions play the same games: the benchmark's table of results is the same. The page's compile time has the same minimum in both (12.4 and 12.5 ms).

Where a turn goes (three sampled runs each; shares of the samples that are not waiting):

| Part | v1.0.0 | v1.1.0 |
|---|---:|---:|
| the monsters' moves (`movemon_pass`) | 38% | 44% |
| what the hero remembers of the map (`update_memory`) | 32% | 22% |
| sight (`view`) | 15% | 18% |
| level creation (`makelevel`) | 7% | 9% |
| lookups of a monster's species | 6% | 3% |
| hashing | 17% | 8% |
| the allocator | 8% | 10% |

A share that rose is a part of a shorter turn; these figures do not say that any part got slower.

### Saves

The page's wasm in node, a wizard, seeds 7, 8 and 9, 7 runs; load 21 to 25.

| Save | Size | gzip | Write | Read |
|---|---:|---:|---:|---:|
| level 1 | 0.32 to 0.15 MB | 0.02 to 0.01 MB | 2.8 to 1.6 ms | 9.4 to 5.4 ms |
| 9 levels visited | 1.49 to 0.68 MB | 0.10 to 0.06 MB | 15 to 8 ms | 44 to 21 ms |
| 10 levels visited | 1.79 to 0.88 MB | 0.11 to 0.07 MB | 20 to 10 ms | 49 to 26 ms |

### Build and tests

A changed line is one number in `nethacked-sim/src/hunger.rs`, changed and put back, six times each (load 6 to 29, median 11).

| What | v1.0.0 | v1.1.0 |
|---|---:|---:|
| After a changed line: `cargo check -p nethacked-sim` | 3.1 s (2.5 to 4.1) | 3.1 s (2.1 to 3.7) |
| After a changed line: the engine's test binary, incremental | 56 s (48 to 93) | 55 s (50 to 74) |
| The same, not incremental (4 times each; load 8 to 72) | 84 s (82 to 206) | 90 s (84 to 100) |
| After a changed line: `cargo build` | 48 s (44 to 70) | 57 s (42 to 71) |
| Clean build of the workspace (dev), two runs | 108, 220 s | 210, 235 s |
| All test binaries on top of it, two runs | 452, 244 s | 242, 181 s |
| Run of the engine's tests (opt-level 1), two runs | 53, 66 s (3771 tests) | 51, 61 s (3772 tests) |

**So:** part A did not make the build after a changed line faster or slower in a way these figures can show: the ranges lie on one another, the higher median of `cargo build` included (the new tree was the faster one in four of its six pairs). The clean builds ran at loads from 6 to 62 and support no comparison.

### The frontends' uses of the world

Lines of shipped code (comments and `#[cfg(test)]` items left out) that call `world()` or `world_mut()`, name `SimulationWorld` or read `world.`:

| Crate | v1.0.0 | v1.1.0 |
|---|---:|---:|
| nethacked-tui | 22 lines in 6 files | 0 |
| nethacked-wasm | 72 lines in 8 files | 0 |
| nethacked-py | 81 lines in 6 files | gone |
| nethacked-pack | 0 | 0 |
| nethacked-handbook (builds its tables from the engine) | 48 lines in 6 files | 48 lines in 6 files |
| `world()` calls in the agent's JSON-RPC, MCP and GraphQL sources | 7 | 2 |

The agent crate holds the session and stays on the world inside.

### Shape of the code

| What | v1.0.0 | v1.1.0 |
|---|---:|---:|
| Source lines of all crates | 407,423 | 407,561 |
| Test lines | 173,980 | 174,698 |
| `nethacked-sim`, source lines | 243,272 | 230,580 |
| `nethacked-replay`, source lines | – | 13,074 |
| Engine files / of them adding methods to `SimulationWorld` | 1203 / 998 | 1155 / 998 |
| Functions in the engine's sources | about 10,700 | about 10,200 |
| Product files over 450 / over 500 lines, exempt ones left out | 92 / 5 | 89 / 5 |

The repeated lines and the dice rolls with numbers were not counted again: part A did not set out to change them.

## After part B (v1.2.0)

Taken on 2026-12-30 on the same Mac, v1.1.0 beside 1.2.0 (not released yet), in the same way as above: both built from exported trees with sccache off, runs alternating, medians unless a range is given. No other heavy job of this project ran; other work on the machine did, so the load average stands beside each group. It was lower than for the second figures: compare the two columns here with each other.

### The trial of the rings, in lines

Part B first tried to write what a ring does as data. The count is of added and removed lines in the sources of the engine, the data and the words, without files of tests, blank lines and lines that are only a comment (the command is in the [M9b plan](superpowers/plans/2026-12-30-m9b-data.md)). The trial's code is on the branch `trial/rings` and is not merged.

| From, to | Added | Removed | Net |
|---|---:|---:|---:|
| The base to R0 (a pack's item is whole; merged) | 316 | 212 | +104 |
| R0 to R1 (the rings' table): this decided the trial | 222 | 197 | +25 |
| The base to R1 | 519 | 390 | +129 |

The same count for the other crates: +38 for R0 (127 added, 89 removed), +1 for R1, +39 from the base. The table had to remove more than it added and did not, so the effects of objects stay in code.

### Speed of the game

| What | v1.1.0 | 1.2.0 | Load |
|---|---:|---:|---|
| 200 bot games, 151,620 turns, on the clock (10 runs) | 1.59 s | 1.58 s | 12 to 16 |
| The same, CPU | 9.65 s | 9.60 s | |
| A turn of a bot, CPU | 64 µs | 63 µs | |
| The page: wasm size / gzip -9 | 16.38 / 5.83 MB | 16.58 / 5.90 MB | |
| The page: compile and start the wasm (7 runs) | 12.9 ms | 12.2 ms | 15 to 16 |
| The page: a new game | 2.6 ms | 2.6 ms | |
| The page: one search command, with its JSON | 0.29 ms | 0.29 ms | |

The benchmark's table of results is the same in all 20 runs of both versions. The page's wasm grew by 205 KB (70 KB after gzip); what takes the room was not measured.

Where a turn goes (three sampled runs each; shares of the samples that are not waiting; the runs caught unequal parts of the benchmark, so only the shares are compared):

| Part | v1.1.0 | 1.2.0 |
|---|---:|---:|
| the monsters' moves (`movemon_pass`) | 45% | 44% |
| what the hero remembers of the map (`update_memory`) | 23% | 24% |
| sight (`view`) | 19% | 20% |
| level creation (`makelevel`) | 9% | 9% |
| lookups of a monster's species | 3% | 3% |
| hashing | 8% | 8% |
| the allocator | 11% | 9% |

### Saves

The page's wasm in node, a wizard, seeds 7, 8 and 9, 7 runs; load 15 to 16. The sizes are the same in both versions.

| Save | Size | gzip | Write | Read |
|---|---:|---:|---:|---:|
| level 1 | 0.15 MB | 0.01 MB | 1.3 and 1.4 ms | 4.8 and 3.8 ms |
| 9 levels visited | 0.68 MB | 0.06 MB | 7.0 and 7.2 ms | 18 and 19 ms |
| 10 levels visited | 0.88 MB | 0.07 MB | 8.7 and 8.5 ms | 24 and 22 ms |

A pair of times is v1.1.0 and 1.2.0.

### Build and tests

A changed line is the same one as above, six times each (load 3 to 10, median about 5).

| What | v1.1.0 | 1.2.0 |
|---|---:|---:|
| After a changed line: `cargo check -p nethacked-sim` | 2.7 s (2.1 to 2.8) | 2.9 s (2.1 to 3.2) |
| After a changed line: the engine's test binary, incremental | 45 s (42 to 55) | 49 s (42 to 51) |
| The same, not incremental (5 times each; load 7 to 19) | 94 s (84 to 103) | 92 s (90 to 95) |
| After a changed line: `cargo build` | 41 s (39 to 47) | 43 s (38 to 49) |
| Clean build of the workspace (dev), two runs (load 6 to 25) | 150, 97 s | 111, 108 s |
| All test binaries on top of it, two runs | 158, 151 s | 159, 158 s |
| Run of the engine's tests (opt-level 1), two runs (load 13 to 14) | 60, 53 s (3772 tests) | 54, 48 s (3803 tests) |

The engine's incremental test binary has a higher median in 1.2.0, and the new tree was the faster one in two of six pairs. The ranges lie on one another; the test sources also grew by about 800 lines in the engine.

### Shape of the code

| What | v1.1.0 | 1.2.0 |
|---|---:|---:|
| Source lines of all crates | 407,609 | 408,344 |
| Test lines | 174,698 | 175,829 |
| `nethacked-sim`, source lines | 230,580 | 230,730 |
| `nethacked-replay`, source lines | 13,074 | 13,074 |
| Engine files / of them adding methods to `SimulationWorld` | 1155 / 998 | 1155 / 998 |
| Functions in the engine's sources | about 10,200 | about 10,200 |
| Product files over 450 / over 500 lines, exempt ones left out | 89 / 5 | 89 / 5 |

The frontends' uses of the world are as in v1.1.0: none in the terminal, the page and the packs, 48 lines in the handbook, 2 calls in the agent's three protocols. The repeated lines and the dice rolls with numbers were not counted again.
