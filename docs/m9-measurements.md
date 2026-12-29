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
