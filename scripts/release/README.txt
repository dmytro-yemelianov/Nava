Nava - a Rust reimplementation of NetHack 5.0
https://github.com/dmytro-yemelianov/Nava

nava           the game, in a terminal
nava-mcp       the Model Context Protocol (MCP) server, over standard input and output
packs/         other rules than the original's, each in its own folder:
  comfort      less walking by hand
  gentle       for a first game: patient gods, fewer monsters, short bad effects
  treasure     gold in every room, more things, dear shops
  crowded      monsters come more than twice as often
  austere      few things, little gold, strict gods
  hard-mode    stronger jackals and a dire jackal, more monsters, mean shops, strict gods

Play: run ./nava (Windows: .\nava.exe).
With other rules: ./nava --pack packs/comfort; there the key ' explores.

Add the server to Claude Code, with the full path of the program:

    claude mcp add nava -- /path/to/nava-mcp

Other MCP clients take the same path as the "command" of a stdio server.

One server at a time uses a directory of games. For clients that run at once, start
one server with --http and add http://127.0.0.1:4001/mcp to each, or give each server
a directory of its own in the variable NAVA_GAMES.

macOS: the programs are not signed by an Apple developer and not notarized. If macOS
says that it cannot check them for malicious software, or that the developer cannot be
verified, and you trust this archive (compare its sum with SHA256SUMS of the release),
remove the mark of the download:

    xattr -d com.apple.quarantine nava nava-mcp

or choose "Open Anyway" in System Settings, Privacy & Security, after the first try.

Windows: the games, saves and scores are kept in %LOCALAPPDATA%\nava, the rule
packs in its folder packs.

The licence is in LICENSE (NetHack General Public License).
The notices of the other software in the programs are in THIRD-PARTY-LICENSES.txt.
