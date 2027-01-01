# Agent, LLM & Model Context Protocol (MCP) Integration Guide

Nava provides first-class support for autonomous agents, Reinforcement Learning (RL) environments, and Large Language Models (LLMs) through multiple programmatic interfaces without requiring a graphical or terminal display.

---

## 1. Architectural Overview

Nava decouples the game engine into pure state transitions and presentation adapters:

```
                          ┌───────────────────────────┐
                          │    SimulationWorld        │
                          │ (Deterministic, Seeded)   │
                          └─────────────┬─────────────┘
                                        │
                         ActionAst In   │   GameEvent Out
                                        │
                        ┌───────────────┴───────────────┐
                        │                               │
                        ▼                               ▼
             [crates/nava-mcp]          [crates/nava-tui]
                  (MCP Server)                   (Terminal UI)
               stdio or HTTP, JSON-RPC 2.0       crossterm/curses
               LLMs, Subagents, IDEs              Human players
```

---

## 2. Model Context Protocol (MCP) Server (`nava-mcp`)

`nava-mcp` is a [Model Context Protocol](https://modelcontextprotocol.io/) server from which a model plays the game from the player's seat: the commands a player types, the questions the game asks, and what the hero sees and knows. It speaks over the standard streams, or over HTTP with `--http`.

### Add the server to a client

A client that starts the server itself needs its path. With a downloaded program (the releases page, see the [README](../README.md)):
```bash
claude mcp add nava -- /path/to/nava-mcp
```
Built from the sources:
```bash
cargo build --release --bin nava-mcp
claude mcp add nava -- "$PWD/target/release/nava-mcp"
```
Other clients take the same path as the `command` of a stdio server:
```json
{ "mcpServers": { "nava": { "command": "/path/to/nava-mcp" } } }
```
On macOS the programs are not signed or notarized; if the system refuses one, run `xattr -d com.apple.quarantine nava-mcp`, or choose Open Anyway in System Settings, Privacy & Security.

### Tools

`game` is the id that `new_game` gives.

| Tool | Arguments | What it does |
| :--- | :--- | :--- |
| `new_game` | `name`, `role`, `race`, `gender`, `alignment`, `pet`, `fruit`, `seed`, `options`, `language` (`en`, `uk`), `pack`; none is required | Begins a game. Gives its id, the greeting and the first state, with the whole map. The server turns on C's option `mention_walls`, so that a blocked move says what blocks it (`!mention_walls` turns it off). |
| `command` | `game`, `command`, `count`, `menu`, `answers`, `why` | Runs one command of the player: C's name of it (`search`, `eat`, `pray`, `save`) or a direction, which moves. `count` repeats it; `menu` is the `m` prefix. The map and `things` are told when they changed. `why` is for those who watch: a sentence, in any language and of at most 500 characters, on what the player is about. It is kept in the recording and changes nothing in the game. |
| `answer` | `game`, `answers`, `why` | Answers the question that is open, and those that follow. Replies as `command` does. |
| `observe` | `game` | The state again, whole: all the map and all the things, with the open question. Takes no time. |
| `look_at` | `game`, `x`, `y` | What `;` says of the square. |
| `inventory` | `game` | The rows of the pack, as `i` shows them; the charges of a wand or a tool are `charges`. |
| `discoveries` | `game` | The rows of `\`. |
| `messages` | `game` | The last messages, as `^P` recalls them. |
| `set_option` | `game`, `option` | Sets an option: a line of NetHack's config file (`!autopickup`, `pickup_types:$`). |
| `branch_game` | `game`, `turn` | Begins a new game that is the game up to that turn; see [Recording, replay and branches](#recording-replay-and-branches). |
| `list_games` | none | Each game's id, name, role, turn, place, pack, whether it is over and, of a branch, the game and turn it was made from. |

An argument that a tool does not have is an error that names it. Each tool has an input schema and an output schema; the input schema of `command` names every command, and the resource `nava://commands.json` says what each does.

### A turn

`new_game`, `command`, `answer` and `observe` give one shape, as `structuredContent` and as the same JSON in a text block:

* `game`: the id;
* `outcome`: `done`, `ask`, `refused`, `saved` or `ended`;
* `messages`: what the game said, in its words, each line once;
* `at`, when the game places a line on a square: `{message, x, y}` for it (a trap found, a door seen);
* `windows`: the texts it showed, each with a `title`, its `lines`, and `after`, the number of messages said before it;
* `ask`, only while a question is open: its `text` (the question alone), its `kind` (`item`, `direction`, `position`, `yes_no`, `text`, `menu`, `menu_any`) and the `choices`;
* `used`, when answers were given: `{question, answer}` in the order taken; `unused`: the answers no question took;
* `turns`, after a `command` or an `answer` that took time: how many turns passed;
* `moved`, after a command that moves: `squares` (0 when she did not move), and for a journey that ended elsewhere than asked `short_of: "x,y"` with `why`: the target is a wall or rock, it has not been seen, no way is known, or else something interrupted it (both are absent when she left the level);
* `state`: the `turn`, the `status` lines (`attrs` is `{St, Dx, Co, In, Wi, Ch}`), the `hero`'s square, `here`, `map` and `things`;
* `end`, only once the game is over: how it ended, the points and the lines.

`here` is what lies or stands under the hero, as `look` says it; it is absent when there is nothing or she cannot see. The `map` is a list of rows, each with its number before it and no spaces at its end, under two lines of column numbers, the tens over the units; empty rows are left out. It is `"same"` when it did not change since the last reply that carried it. `things` have a square, a symbol, the exact name (`what`) and whether it is only remembered; a reply of `command` or `answer` lists the new and the changed ones and, in `gone`, the squares where nothing is shown any more (a thing that moved is listed at its new square). On another level than the last reply's, `things` is the whole list and there is no `gone`. `new_game` and `observe` give the whole map and every thing, and so does the first reply after a restart of the server. No reply tells what the hero does not know.

A call returns when the game would read a key again: the turns in which the hero is busy or helpless (armor put on or taken off, a prayer, `#turn`, sleep) are played in the call that began them. It stops at a question and at the end of the game.

The reply of `command` `travel` with the answers `21,15` and `.`, a square of the west wall, in a new game of a Valkyrie with seed 1 (from a run; laid out by hand):

```json
{"game": "ed40d154b5a9e6921e4480a2290628d7", "outcome": "done", "windows": [],
 "messages": ["It's a wall."], "at": [{"message": "It's a wall.", "x": 21, "y": 15}],
 "used": [{"question": "Where do you want to travel to?", "answer": "21,15"},
          {"question": "Where do you want to travel to?", "answer": "."}],
 "turns": 4,
 "moved": {"squares": 4, "short_of": "21,15", "why": "the target is a wall"},
 "state": {"turn": 5, "hero": {"x": 22, "y": 15},
   "map": ["   00000000001111111111222222222233333333334444444444555555555566666666667777777777",
           "   01234567890123456789012345678901234567890123456789012345678901234567890123456789",
           "13                      --------",
           "14                      ........",
           "15                      |@f..<.|",
           "16                      |.......",
           "17                      |......|",
           "18                      --------"],
   "things": [{"x": 23, "y": 15, "ch": "f", "what": "tame kitten", "remembered": false},
              {"x": 26, "y": 15, "ch": "<", "what": "staircase up", "remembered": false}],
   "gone": [{"x": 26, "y": 14}],
   "status": {"title": "Hero the Stripling", "attrs": {"St": "18/03", "Dx": "11", "Co": "18",
     "In": "7", "Wi": "8", "Ch": "10"}, "align": "Neutral", "dlvl": "Dlvl:1", "gold": 0,
     "hp": 16, "hpmax": 16, "pw": 2, "pwmax": 2, "ac": 6, "xl": 1, "exp": 0, "turn": 5,
     "hunger": "", "encumbrance": "", "conditions": []}}}
```

### Questions

An answer is a text, or `null` for Escape: a letter of the pack with an optional count (`b`, `5b`), a direction (`east`), a square `x,y` or a key by which C's cursor jumps (`<`, `>`, `_`, `m`, `d`, ...; a `.` or `,` after it confirms it), a key of a yes-or-no question, a line of text, or the rows of a menu (`a,c`, `2:5`). `answers` of `command` answers ahead; the answers are used in order. One that a question does not take is said so, with what it takes.

While a question is open, `command` is refused with the question and runs nothing: answer it, or leave it with `answer [null]`. A window that only shows (the inventory of `inventory` or `seeall`, the list of known spells) is no such question: the next `command` leaves it and runs, and `used` has an entry for it with a `null` answer. Leaving a question or saying no is `done`.

### Games

* A game is kept in `NAVA_GAMES`, else in `mcp` in the data folder of the terminal game. A call with its id opens it again, after a restart too, and the open question is asked again.
* A game is written after each command, as long as a write takes under 20 ms; a slower one (a very long game) every 10 turns, and whenever it asks, ends or is saved. The end of the input, the stop of the server and more than 16 open games write the rest. A server that died goes on from the last write: the calls its recording has after it are played once more on that save.
* `save` keeps the game and closes it; the next call goes on. A game that is over keeps its last reply.
* The record of scores, `xlogfile`, the dumplogs and the bones are the directory's, shared by its games. A game under a rule pack has its record, `xlogfile` and dumplogs in `scores/<pack id>-<hash>/` of the directory, one folder for each ruleset. A dumplog is `dumplog/<name>-<turn>.txt`; a later one of the same name and turn takes `-2`, `-3` and so on.
* One server serves a directory: a second one refuses to start. Clients that run at once share one server with `--http`, or each server gets a directory of its own.
* `--pack PATH` offers the rule pack at `PATH` beside the installed ones; `pack` of `new_game` is its id. A game played under a pack opens under the same pack only.
* A game runs on the host's clock, for C's night, moon and Friday the 13th. `NAVA_TIME` (local seconds since 1970) fixes it.

### Recording, replay and branches

Beside each game, `<id>.record` is its recording, written as it runs: one JSON line each.

* The header: the format, the engine (version and commit), the rule pack, the arguments of `new_game` with the seed (the character, the options, the language), the host's time and zone, the bones the game was given.
* A line for each call that may change the game (`command`, `answer`, `set_option`, `discoveries`, `stage`): its time, its arguments, its `why`, the bones given before it, the record of scores if it ended the game, the turn it reached and a hash of its reply. `observe`, `look_at`, `inventory` and `messages` change nothing and are not written.
* A line for each time the save is opened again (after a stop or `save`), and a mark with the hash of the save for each write of the game. A game's recording ends with the write of its end.

```bash
nava-mcp replay /path/to/games/<id>.record [--pack PATH]...
```
plays it again and compares each reply and each mark. It prints the turn, the end, the points and the hash of the save, or the first line of the file that differs, and it writes nothing. A game under a pack needs that pack, installed or given with `--pack`.

A game cannot be repeated by another build of the program, without its pack, or when a line of its recording could not be written (the game goes on, and the reply says so). A call that stops the engine with a panic is not in the recording. The text of the greetings is not compared.

`branch_game` plays the recording of a game up to `turn` into a new game: the calls that reached no later turn, without the one that ended the game. The old game stays as it is. The new one is a branch, and its reply, its recording and `list_games` say so: its score does not go into the record or `xlogfile`, and, as in C's explore mode, it takes and leaves no bones. A recording that stopped has branches up to its last turn only.

### Watching a game

`nava-watch` is a native window over the recordings. It plays a recording again on an engine of its own while the file grows, so the server and the agent notice nothing of it. Without an argument it shows the newest game of `NAVA_GAMES` (or the data folder) and goes over to each new one when the last has been seen to its end (End goes at once); another game played beside it takes the window only when this one has not been played for two minutes. With the path of a recording, or the id of a game, it shows that one. A game played in the last ten minutes opens at its end and goes on live, an older or ended one from its beginning.

| Key | Does |
|---|---|
| Space | stops and goes on |
| Left, Right; Page Up, Page Down | one moment, or 20, back or on |
| Tab, Shift+Tab | to the next or the last `why` |
| Up, Down | faster, slower |
| Home, End | the first moment; the newest one, live |
| `[`, `]` | turns the view |
| Esc | closes the window |

A click on the line at the bottom goes to that moment; the marks on it are the moments with a `why`, which also stay longer. `--lang en` or `--lang uk` sets the words of the window, else they are in the game's language. `--pack PATH` is as for the server. `--shot FILE.png` draws one moment into a file and opens no window (`--at N`, `--size WIDTHxHEIGHT`).

### Protocol

* The revision `2026-07-28`: a request names it in `_meta`; `server/discover` tells the rest.
* The older revisions `2025-11-25`, `2025-06-18`, `2025-03-26` (stdio also `2024-11-05`), with `initialize`.
* What a tool refuses is a result with `isError: true` and a text that says what to do. An unknown tool and a malformed request are JSON-RPC errors.

### Over HTTP
```bash
nava-mcp --http
```
The server answers at `http://127.0.0.1:4001/mcp`. Add it to Claude Code while it runs:
```bash
claude mcp add --transport http nava http://127.0.0.1:4001/mcp
# if the server was started with NAVA_TOKEN set (Claude Code stores the header in its configuration):
claude mcp add --transport http nava http://127.0.0.1:4001/mcp --header "Authorization: Bearer $NAVA_TOKEN"
```
* A POST takes one JSON-RPC message of at most 64 KiB. A request is answered with JSON (no SSE), a notification or a response with 202; GET and DELETE are 405. No session id is given out.
* With `2026-07-28`, the headers `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` must say what the body says.
* At most 64 connections are served at once (the next waits), and one the server has sent nothing to for 30 seconds is closed.
* `--bind <addr>` or `NAVA_BIND` changes the address (the flag wins). With `NAVA_TOKEN` set, every request needs `Authorization: Bearer <token>`; without it, the server refuses to start on an address that is not loopback.
* A request whose `Origin` header names neither a loopback host nor the host of the bind address is refused (403), against DNS rebinding. The server speaks plain HTTP: beyond localhost, put it behind a TLS proxy or a tunnel with time limits.
* Whoever can call the server can play any game of its directory.

### Resources

`resources/list` and `resources/read` give `nava://commands.json` and the handbook's data (spoilers): `nava://handbook/items.json`, `monsters.json`, `artifacts.json`, `words.json` (the English and Ukrainian words for the codes), `ways.json` (branches and special levels) and `counts.json` (how often monsters and items turned up, by depth).

### Dev mode

`NAVA_DEV=1` adds `stage`, which sets up a scene from a JSON object (see `docs/workflow.md`), and `inspect_tile`, which tells a square as the engine has it. Nothing else changes.

---

## 3. Programmatic Rust API ([crates/nava-agent](../crates/nava-agent))

You can also embed the agent session directly in Rust binaries:

```rust
use nava_agent::AgentSession;
use nava_sim::ActionAst;

fn main() -> Result<(), String> {
    let mut session = AgentSession::new(12345)?;
    let obs = session.get_observation();
    println!("Turn: {}, Player HP: {}", obs.turn, obs.player_hp);

    // Execute an action
    let next_obs = session.step(ActionAst::Wait)?;
    println!("New Turn: {}", next_obs.turn);
    Ok(())
}
```

---

## 4. Networked Bones Server (`nava-bones-server`)

A standalone HTTP daemon that stores and serves bones files and gravestone records (`/api/v1/bones`, `/api/v1/graves`, `/api/v1/stats`, `/api/v1/reset`).
```bash
cargo run --bin nava-bones-server
```
It binds to `127.0.0.1:7777` by default (`NAVA_BONES_HOST` / `NAVA_BONES_PORT` adjust the default). Override the full address with `--bind <addr>` or `NAVA_BIND`. If `NAVA_TOKEN` is set, `POST /api/v1/bones` and `POST /api/v1/reset` require `Authorization: Bearer <token>`; read-only `GET` endpoints stay open.

---

## 5. Runnable Agent Examples

Nava provides turnkey example clients demonstrating how AI agents connect and explore:

### Python MCP Client (`examples/mcp_agent_client.py`)
Starts `nava-mcp`, lists the tools, begins a game as a Wizard, plays a few commands, answers a question and reads the pack. It takes the server to start as its arguments, else it builds one:
```bash
python3 examples/mcp_agent_client.py
python3 examples/mcp_agent_client.py /path/to/nava-mcp
```

### Rust Autonomous Agent (`crates/nava-agent/examples/autonomous_bot.rs`)
An autonomous bot loop inspecting tiles, detecting monsters in FOV, and executing actions:
```bash
cargo run --example autonomous_bot -p nava-agent
```


