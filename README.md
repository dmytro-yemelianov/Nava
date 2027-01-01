# Nava: NetHack Mechanics in Rust, with Lean 4 Models

*Nava — from Yemelianov (Emelyanov Dmytro)*

Nava is a Rust reimplementation of **NetHack** 5.0.1 (derived from its source), accompanied by **Lean 4** models of those mechanics in `NetMechanics/`.

**Play now:** [nava.yemelianov.dev](https://nava.yemelianov.dev/) (clean keyboard terminal) · [developer web client](https://dmytro-yemelianov.github.io/Nava/) · [pack manager](https://nava.yemelianov.dev/packs.html) · terminal and SSH: see [Playing Nava](docs/playing-nava.md)

**Handbook (spoilers):** [items, monsters, levels, shop prices, spell failure and prayer calculators](https://nava.yemelianov.dev/handbook/) · [Ukrainian](https://nava.yemelianov.dev/handbook/?lang=uk) — it tells what the game leaves you to find out.

![Nava in the browser](docs/images/play-pixel.png)


**Version 2.2.0.** Of 544 player-visible NetHack 5.0 features audited against the C source, 540 work as in C and 4 are left out by decision. It has all 383 NetHack monster species as data (generated from the C source), all 440 object types and 33 artifacts. See the [parity tables](docs/parity/README.md) and the [roadmap](docs/roadmap.md). This is an independent port: a difference that no test or trace has met can still be in it.

**Version 2.2.0 (watch an agent play).** `nava-watch` is a window of its own, no browser, in which you [watch an agent play](#watch-an-agent-play): all that is round the hero, the map, the messages, and what the agent does. An agent can now say why with each command, and the window shows its reasons and lets you go back through the game. No rule of the game changed.

**Version 2.1.0 (the terminal).** What only the page had is now in the terminal too. `F2` opens the [handbook](docs/playing-nava.md): every monster, item, artifact and level, and the calculators. `F3` on the start screen, or `nava --packs`, opens the [rule packs](docs/rule-packs.md#using-rule-packs-in-the-tui): choose a ready one or make your own with forms, in English or Ukrainian. A saved game finds the pack it was begun with by itself. On the page, the small first-person window under the map now shows all that is round the hero, so there is no need to turn. No rule of the game changed.

**Version 2.0.0 (the name).** NetHackED is now called **Nava**, in Ukrainian «Нава». The programs are `nava` and `nava-mcp`, the crates `nava-*`, the environment variables `NAVA_*`, and the site is [nava.yemelianov.dev](https://nava.yemelianov.dev/); the old `yemelianov.dev` addresses lead there, and the developer page moved to `github.io/Nava/`. No rule of the game changed.

**Version 1.7.0.** The [pack editor](https://nava.yemelianov.dev/packs.html?lang=uk) speaks Ukrainian: its words, the descriptions of the 38 numbers and switches, what it says of a mistake, and the names of monsters, items and roles. A link in its header changes the language.

**Version 1.6.0 (M13, rule packs without an editor of texts).** Make rules of your own in the browser: the [pack editor](https://nava.yemelianov.dev/packs.html) has a form for the 38 numbers and switches of the game's mechanics, with the original's value beside each, and a pack saved there is chosen on the start screen of the page. Four packs more are ready: Gentle, Treasure Hunt, Crowded Dungeon and Lean Times. The original rules stay the default and their mechanics did not change. Of 4281 scenes recorded from the original C, 4280 replay whole; the last differs by decision.

**Version 1.5.1.** Of 4286 scenes recorded from the original C, 4272 now replay whole (4234 in v1.5.0). What they showed is repaired: Sunsword turned on herself no longer says that nothing happens, a potion or a meal that changes her form stays in the pack until the form is chosen, the tutorial names the right keys under `number_pad`, and the debug mode is asked which monster to create.

**Version 1.5.0 (M12, the comfort rules).** A second set of rules to choose before a game, with less walking by hand: the command `explore` walks the hero to what she has not seen and stops where a choice is needed; a count pushes a boulder on; a journey takes the gold it ends on, and one that finds no way costs no turn. The original rules stay the default and their mechanics did not change. Games under the comfort rules have saves and scores of their own. Choose them on the start screen of the page, with `--pack packs/comfort` for the [downloaded programs](#download-the-programs) (`packs/examples/comfort` in the repository), the game and [the MCP server](docs/agent-and-mcp-integration.md). A trap that carries the hero away now stays on the map, as in C.

[All releases](https://github.com/dmytro-yemelianov/Nava/releases)

**What of NetHack 1.5 leaves out:**

- The encyclopedia and the rumors are English in the Ukrainian game.
- Shell escape, suspending the game, the bug report, mail and its scroll.
- `^R` (the frontends redraw by themselves), the mouse's menu of actions, and `altmeta` as a way to type Meta keys (Alt does that).
- Sound hooks and the status line's highlights.
- The debug-mode commands that are tools for NetHack's developers.
- C's other menu styles: there is only the full one.
- The symbol sets (`symset`, `roguesymset`) and the options `runmode`, `msghistory` and `use_inverse`.

**[v1.0.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v1.0.0) (M8e, release 1.0).** `number_pad` and the inventory window that stays open (`perm_invent`) work in the terminal and the page, and `O` has the options that change the status line, the colours of menus and the message types. A tap or click on the map does what C's mouse does. `^A` and `^P` behave as C's, `nava -s` lists the scores, and the Ukrainian game has the quest, the Wizard's insults and the arrival messages in Ukrainian.

**[v0.20.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v0.20.0) (M8d, NetHack 5.0.1).** The port follows NetHack 5.0.1 in place of 5.0.0 with 30 of its later fixes, and nothing else is new. Among what a player meets: a thrown or swung aklys on its tether, explosions of bags, wands destroyed while they are zapped, wishes counted with the refused ones, questions that name the container, monsters that change shape over water or lava, and three wands that are rarer or commoner.

**[v0.19.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v0.19.0) (M8c, the end and the bones).** A death or a quit asks what to disclose, draws the tombstone and writes the list of scores (`#` on the start screen). A dead hero's level stays as bones, as in C, for a later hero to find, in the terminal, the page and the APIs. A new player is offered the tutorial, and `!` on the start screen (`-X` in the terminal) begins the explore mode. Blows, rays and explosions show briefly on the map (less motion in the browser turns them off), the cursor takes the keys of C's, `O` has more options of the screen (`color`, `dark_room`, `hilite_pile`, `lit_corridor`, `showdamage`), and the page asks for the hero's name.

**[v0.18.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v0.18.0) (M8b, options, interface and help).** `O` opens C's menu of options and `@` turns autopickup on and off. The options rule what is picked up and what is left (exceptions by pattern included), the order of the pack and its letters, the paranoid questions, what `f` fires with (fire-assist), what a locked door or box asks (autounlock) and what is said on the way, and they are kept for the next game. A hero can start blind, deaf, nudist or pauper, or be rerolled. An object, a square and a class of things each have their menu, `D` drops by kind, `^A` repeats the last command and the prefix `m` asks first. `/` and `;` tell what is on the map and look it up in C's encyclopedia, and `?`, `&`, `#history`, `#version` and `#lookaround` work.

Not in it: only the full menu style (C's `menustyle`); `runmode`, `number_pad`, `color`, `statuslines`, `symset` and the other options of C's own screen are not obeyed; the encyclopedia is English.

**[v0.17.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v0.17.0) (M8a, visions and texts).** A hallucinating hero sees imagined monsters, objects, traps, colors, liquids and gods, drawn from a random stream of the display's own, so that the game goes as it would have gone. The Oracle gives consultations for gold, novels open on a passage and Death quotes them, and the hero's fruit can be named. Achievements and conducts are counted and shown (`#conduct`), with `#chronicle`, `#vanquished` and `#genocided`. Enlightenment answers `^X`, the wand and the potion, the helm of opposite alignment turns her, and the quest's texts are windows. All of it speaks Ukrainian too.

**[v0.16.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v0.16.0) (M7c, forms, riding and tools).** In another form the hero fights with every attack of that form, and `#monster` (`M-m`) runs its power: breath, spit, gaze, summoning, webs, hiding and the rest. A form wears, wields, throws, lifts, eats and walks through what C lets it. `#ride` (`M-R`) mounts a saddled steed. The leash, both whistles, the stethoscope and a tipped hat work, and so do the tools in the hand: towel, grease, stones, figurines, the traps you set, the unicorn horn, the whip, pole-arms and the grappling hook. Glass armor cracks.

**[v0.15.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v0.15.0) (M7b, characters).** All thirteen roles of NetHack are there. The terminal and the page ask for role, race, gender and alignment as C does, offering only what fits, and any of them can be left to chance. Food is eaten as in C, off the floor first: corpses give what their species conveys, rotten and tainted food harms, a sated hero can choke, and tins are opened by hand, tool or opener, or made with a tinning kit. Lamps, lanterns and candles burn their fuel and go out, and a potion of oil can be lit. A wand of digging digs walls, rock, trees and doors, a hole or a pit downward and a falling rock upward. Artifacts strike by C's rules, give what they give when carried, refuse who may not hold them, and `#invoke` (`M-i`) runs their powers. Every scroll does what C's does, genocide included (`M-g` lists the dead kinds), and detection and `#terrain` are drawn on the map.

Not in it: the page asks for no name.

**Before it, [v0.14.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v0.14.0) (M7a)** brought magic: spells, prayer and sacrifice, wands, potions, engraving and the change of form, with spell failure and prayer calculators in the handbook. The game can be won since v0.13.0.

It follows NetHack 5.0.1. That release holds the fixes of six C bugs we found and reported while porting 5.0.0 (the list is in [docs/findings.md](docs/findings.md#upstream-candidates-nethack-50-c)).

What is and is not claimed:

* The Lean 4 models of selected mechanics are machine-checked (`lake build`). They are simplified abstractions, not a transcription of NetHack 5.0.
* The Rust engine is an **independent, hand-written implementation**, tested against those models with property tests (`proptest`). The Lean models and the Rust code are **not formally linked**; nothing machine-checks that the Rust code satisfies the Lean theorems.
* Fidelity to the NetHack C source is **tested, not proven**; known divergences are listed in [docs/formal-mechanics-spec.md](docs/formal-mechanics-spec.md).

Frontends: a **WebAssembly (WASM)** browser terminal, a human **terminal TUI**, and a **Model Context Protocol (MCP)** server.

> `NetHack-5.0.1/` is a local, git-ignored reference copy of the NetHack source; obtain it from nethack.org. Paths into it in this repository are plain code paths, not links.

---

## Documentation Suite & Knowledge Base

The repository includes a comprehensive, formal architectural reference suite in [docs/](docs/):

1. **[docs/ontology-and-taxonomy.md](docs/ontology-and-taxonomy.md)**:
   * **Domain Ontology**: Spatial, Dynamic, and Abstract entity graphs.
   * **Taxonomies**: Complete 17-class item classification, 4-tier epistemic/identification states, intrinsic/extrinsic sources, combat modalities, damage types, dungeon branches, and turn action costs.

2. **[docs/formal-mechanics-spec.md](docs/formal-mechanics-spec.md)**:
   * **Mathematical Specifications**: Exact formulas and state machine recurrences for BUC transitions, Acyclic container hierarchies, Bag of Holding weight scaling, Encumbrance tiers, Turn speed scheduler, Grid/Door DFAs, and AD&D descending AC combat formulas.
   * **Legacy C Cross-References**: Mapping of formulas to legacy routines in `NetHack-5.0.1/src/`, and a list of known divergences from C.

3. **[docs/c-to-rust-migration-architecture.md](docs/c-to-rust-migration-architecture.md)**:
   * **Architectural Blueprint**: Eliminating global ambient state (`ga`..`gz`, `sv*`, `u`), transitioning from intrusive pointers (`union vptrs`) to generational handle arenas (`slotmap`), event-driven presentation decoupling, and a single seeded ChaCha8 RNG (cross-platform replay not yet tested).
   * **Crate Graph**: Multi-crate workspace organization (`nava-types`, `nava-core`, `nava-arena`, `nava-data`, `nava-dungeon`, `nava-lua`, `nava-sim`, `nava-agent`, `nava-mcp`, `nava-watch`, `nava-tui`, `nava-wasm`, plus `nava-i18n`, `nava-pack`, `nava-handbook` and the tests' `nava-replay`).

4. **[docs/lean4-verification-guide.md](docs/lean4-verification-guide.md)**:
   * **Verification Reference**: Formal catalog of machine-checked theorems in Lean 4.
   * **Property Bridge**: Hand-maintained mapping of selected Lean 4 theorems to Rust property-based tests (`proptest`), plus known limitations of the Lean models.

5. **[docs/agent-and-mcp-integration.md](docs/agent-and-mcp-integration.md)**:
   * **AI Agent & LLM Guide**: Connecting autonomous agents and subagents via the Model Context Protocol (MCP) and JSON line streaming.
   * **Tools**: `new_game`, `command`, `answer`, `observe`, `look_at`, `inventory`, `discoveries`, `messages`, `set_option`, `list_games`, `branch_game`.

6. **[docs/architecture.md](docs/architecture.md)**:
   * **Architecture Article**: How Nava is built today compared with the original NetHack 5.0 C architecture: crate layering, entity arenas, action/event model, deterministic RNG, level persistence, measured performance, reliability measures, NetHack fidelity status, and known limitations.

7. **[docs/rule-packs.md](docs/rule-packs.md)**:
   * **Rule Pack Author Guide**: Declarative monster, item, and role modding, format specification, validation rules, CLI tool, and replay-deterministic execution.

8. **[docs/roadmap.md](docs/roadmap.md)** and **[docs/parity/](docs/parity/README.md)**:
   * **Roadmap & Parity Tables**: Milestones ordered by player impact, with exit criteria tied to a feature-by-feature comparison with NetHack 5.0 C. Each row has a status, the C reference, Rust evidence and player impact, and the summary is regenerated by `scripts/parity-summary.py`.

9. **[docs/playing-nava.md](docs/playing-nava.md)**:
   * **Player Guide**: Playing in the browser (clean terminal and developer client), in a terminal, and over SSH, with keys, URL options, and a hardened `ssh play@host` setup.

10. **[docs/web-and-wasm.md](docs/web-and-wasm.md)**:
   * **Web & WebAssembly Article**: How the browser builds work, the shared CLI/browser rule pack pipeline (byte-identical builds), the pack editor's lossless TOML handling, GitHub Pages and Cloudflare deploys, and wasm size.

---

## Repository Structure

```
Nava/
├── LICENSE                                # NetHack General Public License (NGPL)
├── docs/                                  # Specifications, ontologies, guides
│   ├── ontology-and-taxonomy.md
│   ├── formal-mechanics-spec.md           # Mathematical rules + known divergences from C
│   ├── c-to-rust-migration-architecture.md
│   ├── lean4-verification-guide.md        # Lean theorem catalog, proptest bridge, limitations
│   ├── agent-and-mcp-integration.md       # MCP, JSON stream, bones server
│   ├── roadmap.md                         # Milestones toward NetHack 5.0 parity
│   ├── parity/                            # Feature-by-feature comparison with NetHack C
│   └── superpowers/                       # Design specs and implementation plans
├── NetMechanics/                          # 44 Lean modules (BUC, Inventory, Combat, FOV, Raycast, Polymorph, Nutrition, Religion, Traps, ...)
├── NetMechanics.lean                      # Lean 4 root module
├── Main.lean                              # Demo executable (prints example evaluations; not a verification harness)
├── lakefile.toml                          # Lake build definition
├── crates/
│   ├── nava-types/                     # Coordinates, tiles, ontology enums
│   ├── nava-arena/                     # Generational handles (SlotMap) for actors/items
│   ├── nava-dungeon/                   # Grid level, rooms, FOV, raycasting
│   ├── nava-data/                      # Bestiary, item catalog, roles & races, C's level files
│   ├── nava-lua/                       # Lua 5.4 interpreter for the level files
│   ├── nava-sim/                       # Seeded simulation world, AI, containers, altars
│   ├── nava-core/                      # Rust mirror of modeled mechanics + proptests
│   ├── nava-mcp/                       # MCP server: a game from the player's seat
│   ├── nava-agent/                     # Agent session, arena, bones server
│   │   └── src/bin/                       # nava-benchmark, nava-batch,
│   │                                      # nava-demo, nava-bones-server
│   ├── nava-watch/                     # Window to watch an agent play (binary: nava-watch)
│   ├── nava-tui/                       # Terminal UI (binary: nava)
│   ├── nava-wasm/                      # WebAssembly bindings and browser simulation runner
│   ├── nava-pack/                      # Rule pack format and CLI
│   ├── nava-handbook/                  # Makes the handbook's data from the engine's tables
│   ├── nava-replay/                    # Replays C oracle traces; tests only
│   └── nava-i18n/                      # Localized strings (English, Ukrainian)
├── web/                                   # Browser client
│   ├── index.html                         # Playable client + agent telemetry inspector
│   ├── handbook/                          # The handbook page and its generated data
│   ├── benchmark_report.json              # Generated by nava-benchmark
│   ├── policy_weights.json                # Weights of the page's RL bot; no longer made here
│   └── pkg/                               # wasm-pack output (generated; see below)
├── examples/                              # Agent integration examples (mcp_agent_client.py)
├── scripts/                               # Repository tooling (check-doc-links.sh)
├── Cargo.toml                             # Rust workspace manifest
└── NetHack-5.0.1/                         # Local, git-ignored copy of the NetHack source (reference only)
```

---

## Verification & Execution

### 1. Build the Lean 4 Models
```bash
lake build
./.lake/build/bin/netmechanics   # demo executable (Main.lean)
```
`lake build` type-checks every theorem in `NetMechanics/`. See [docs/lean4-verification-guide.md](docs/lean4-verification-guide.md) for what the theorems do and do not establish.

### 2. Run Rust Unit & Property-Based Tests
```bash
cargo test --workspace
```
The `proptest` suite in `crates/nava-core/tests/proptest_mechanics.rs` checks the Rust code against properties mirrored by hand from selected Lean theorems.

### 3. Regenerate Generated Data
```bash
cargo run --release --bin nava-benchmark   # writes web/benchmark_report.json (run from the repo root)
```
`web/policy_weights.json`, the weights of the page's RL bot, is no longer made here: its trainer left with the Python environment.

### 4. Check Documentation Links
```bash
scripts/check-doc-links.sh
```

### 5. Run the CI Checks Locally
```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build -p nava-wasm --target wasm32-unknown-unknown --locked   # needs: rustup target add wasm32-unknown-unknown
bash scripts/check-doc-links.sh
```

---

## Frontends & Interaction Options

### Download the Programs
Releases from 2.0.0 on carry `nava` (the game, in a terminal) and `nava-mcp` (the MCP server), and from 2.2.0 on `nava-watch` (a window to [watch an agent play](#watch-an-agent-play); macOS and Windows), on [the releases page](https://github.com/dmytro-yemelianov/Nava/releases): an archive for macOS (`aarch64-apple-darwin` for Apple silicon, `x86_64-apple-darwin` for Intel), Linux (`x86_64` and `aarch64`, static: any distribution) and Windows (`x86_64-pc-windows-msvc`, a `.zip`), with their SHA-256 sums in `SHA256SUMS`. No Rust and no data files are needed: unpack and run. In the releases from 1.3.0 to 1.7.0 the programs have the old name, `nethacked` and `nethacked-mcp`.

**macOS** does not know who made these programs: they are not signed by an Apple developer and not notarized. If it says that it cannot check them for malicious software, or that the developer cannot be verified, and you trust the archive (compare its sum), run `xattr -d com.apple.quarantine nava nava-mcp nava-watch` in its folder, or choose "Open Anyway" in System Settings, Privacy & Security, after the first try.

**Windows:** the games, saves and scores are kept in `%LOCALAPPDATA%\nava`.

### 1. Play in Web Browser (WebAssembly Terminal)
**Play online:** https://dmytro-yemelianov.github.io/Nava/ — rule pack manager: https://nava.yemelianov.dev/packs.html

No backend server required. Nava compiles to a WebAssembly module that the page loads from `web/pkg/`. Build it first (requires [`wasm-pack`](https://rustwasm.github.io/wasm-pack/)):
```bash
# Build the web client: wasm package, bundled rule packs and pack schemas
scripts/build-web.sh            # add --release for an optimized build

# Serve the web/ directory locally
scripts/serve-web.py 8080
```
Then visit **`http://localhost:8080`** in your browser:
* Retro CRT terminal aesthetic with green glow and scanlines.
* The clean terminal (`web/play/`) asks for role, race, gender and alignment, with all thirteen roles. The developer client (`web/index.html`) has a creator with a button for each of the thirteen, each with one race.
* Keyboard controls (Vi-keys `h/j/k/l/y/u/b/n`, arrows, `.`, `,`, `p` to pay, `P` to pray, `S` to sacrifice, `x` to cast). The clean terminal (`web/play/`) has C's keys, among them `Z` to cast, `+` for the spell list, `M-p` to pray, `M-t` to turn the undead, `M-j` to jump, `M-m` for the power of a form and `M-R` to ride.
* Live JSON Telemetry pane for autonomous agent inspection.

**Rule packs in the browser.** Pick a ruleset (vanilla, a bundled example pack, or one you uploaded) in the character dialog. The pack manager (`packs.html`) lists packs; shows monsters, items and roles, validation diagnostics and a diff against vanilla; accepts `.nhpack` files, pack `.toml` files or a pack folder; and edits patches in a form or as raw TOML, then downloads the built `.nhpack`. Uploaded packs stay in your browser (IndexedDB).

**Rule packs on the command line.**
```bash
nava-pack install packs/examples/hard-mode   # build + copy into ~/.nava/packs (Windows: %LOCALAPPDATA%\nava\packs; or $NAVA_PACKS_DIR)
nava-pack list                               # id, version, hash, path of installed packs
nava-pack info hard-mode                     # manifest, hash, counts, diff size vs vanilla
nava-tui --pack hard-mode                    # play an installed pack by id (or pass a path)
```

### 2. Play in Terminal (Human Interactive TUI)
```bash
cargo run --bin nava
# Or load a custom rule pack (.nhpack or directory)
cargo run --bin nava -- --pack packs/examples/hard-mode
# Or choose or make one in the terminal (also F3 on the start screen)
cargo run --bin nava -- --packs
```
* Asks for role, race, gender and alignment upon boot, as C does. The name is the login name or `-u`, which takes C's suffixes (`-u Ann-Wiz-Elf`).
* Standard NetHack keyboard controls: Vi-keys, arrows, `o` (open), `c` (close), `Ctrl+D` (kick), `z` (zap wand), `Z` (cast), `+` (spell list), `E` (engrave), `M-t` (turn the undead), `M-j` (jump), `M-d` (dip), `M-m` (`#monster`), `M-R` (`#ride`), `,` (pick up), `p` (pay shopkeeper), `P` (put on a ring or an amulet), `M-p` (pray), `M-o` (sacrifice), `M-c` (chat), `e` (eat, the floor first), `M-i` (`#invoke`), `M-g` (`#genocided`), `#terrain`, `_` (travel), a capital walk key (run that way), `S` (save and quit), `d` (drop), `w` (wield), `<` (ascend), `>` (descend), `.` (wait), `Esc` (quit), `q` (quaff), `a` (apply), `r` (read), `M-l` (loot a box).

### 3. Model Context Protocol (MCP) Server for LLMs
For LLM pair programming and autonomous game agents (compatible with Claude Desktop, Cursor, and Antigravity):
```bash
cargo run --bin nava-mcp
```
Add it to a client that starts the server itself, such as Claude Code, in one line. With a [downloaded program](#download-the-programs):
```bash
claude mcp add nava -- /path/to/nava-mcp
```
With one built from the sources (after `cargo build --release --bin nava-mcp`, in the repository):
```bash
claude mcp add nava -- "$PWD/target/release/nava-mcp"
```
Other clients take the same path as the `command` of a stdio server.

One server at a time uses a directory of games. For clients that run at once, start one server with `--http` and add its address to each (below), or give each server a directory of its own in `NAVA_GAMES`.

* A model plays from the player's seat: the commands a player types, the questions the game asks, and only what the hero sees and knows. Tools: `new_game`, `command`, `answer`, `observe`, `look_at`, `inventory`, `discoveries`, `messages`, `set_option`, `list_games`, `branch_game`.
* Each game has an id and is kept on disk: it goes on after the server stops. `new_game` takes a seed, a character, options and a rule pack.
* Each game is recorded: `branch_game` goes on from an earlier turn as a new game, and `nava-mcp replay FILE` plays a recording again and says whether it comes out the same.
* The handbook's data (spoilers) are MCP resources, `nava://handbook/...`; `nava://commands.json` says what each command does.

The [guide](docs/agent-and-mcp-integration.md) tells the tools and their replies.

#### Watch an agent play
`nava-watch` is a window of its own, no browser. It shows the newest game of `nava-mcp` as it is played: all that is round the hero, the map, the messages, what the agent does and why it says it does so.
```bash
cargo run --release --bin nava-watch                 # the newest game, live
cargo run --release --bin nava-watch -- FILE.record  # a recorded game, from its beginning
```
An agent gives its reasons in `why` of `command` and `answer`: ask it to, for example "play Nava and explain each decision". The window only reads the recordings. Its keys are in the [guide](docs/agent-and-mcp-integration.md#watching-a-game). The archives for Linux do not have it, as their programs are static; build it there from the sources.

**Over HTTP.** Stdio is the default. `--http` serves MCP's Streamable HTTP transport instead, at `http://127.0.0.1:4001/mcp`:
```bash
cargo run --bin nava-mcp -- --http
```
Add it to Claude Code while it runs:
```bash
claude mcp add --transport http nava http://127.0.0.1:4001/mcp
# if the server was started with NAVA_TOKEN set (Claude Code stores the header in its configuration):
claude mcp add --transport http nava http://127.0.0.1:4001/mcp --header "Authorization: Bearer $NAVA_TOKEN"
```
* Clients share the games of the server: who gives the id of a game plays it.
* At most 64 connections are served at once (the next waits), and one the server has sent nothing to for 30 seconds is closed: a request that does not end, a reply nobody reads, an idle client.
* A POST takes one JSON-RPC message of at most 64 KiB. A request is answered with JSON (no SSE), a notification or a response with 202; GET and DELETE are 405.
* Protocol versions `2026-07-28`, `2025-11-25`, `2025-06-18` and `2025-03-26` (stdio also `2024-11-05`).
* `--bind <addr>` or `NAVA_BIND` changes the address (the flag wins). With `NAVA_TOKEN` set, every request needs `Authorization: Bearer <token>`; without it, the server refuses to start on an address that is not loopback.
* A request whose `Origin` header names neither a loopback host nor the host of the bind address is refused (403), against DNS rebinding. The server speaks plain HTTP: beyond localhost, put it behind a TLS proxy or a tunnel.

Run the bundled Python MCP client example:
```bash
python3 examples/mcp_agent_client.py
```

### 4. Autonomous Agent Loop Example (Rust)
Demonstrates an agent perceiving structured FOV state and navigating the generated dungeon:
```bash
cargo run --example autonomous_bot -p nava-agent
```

### 5. Networked Bones Server
```bash
cargo run --bin nava-bones-server   # default 127.0.0.1:7777
```
Stores and serves bones files and gravestone records over HTTP; see [docs/agent-and-mcp-integration.md](docs/agent-and-mcp-integration.md).

**Binding and authentication.** The bones server binds to `127.0.0.1` by default. Override the address with `--bind <addr>` or the `NAVA_BIND` environment variable (the flag wins). If `NAVA_TOKEN` is set, its `POST /api/v1/bones` and `POST /api/v1/reset` require the header `Authorization: Bearer <token>`. Set a token before exposing it beyond localhost.

---

## License & Credits

Nava is distributed under the **NetHack General Public License (NGPL)**; see [LICENSE](LICENSE). Third-party components (the pixel-ssh renderer, MIT, and its CC BY-SA 4.0 bitmap fonts) are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). It is derived from **NetHack** by the NetHack DevTeam, and Nava is not affiliated with or endorsed by the NetHack DevTeam.
