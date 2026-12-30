NetHackED - a Rust reimplementation of NetHack 5.0
https://github.com/dmytro-yemelianov/NetHackED

nethacked      the game, in a terminal
nethacked-mcp  the Model Context Protocol (MCP) server, over standard input and output

Play: run ./nethacked (Windows: .\nethacked.exe).

Add the server to Claude Code, with the full path of the program:

    claude mcp add nethacked -- /path/to/nethacked-mcp

Other MCP clients take the same path as the "command" of a stdio server.

macOS: the programs are not signed by an Apple developer and not notarized. If macOS
says that it cannot check them for malicious software, or that the developer cannot be
verified, and you trust this archive (compare its sum with SHA256SUMS of the release),
remove the mark of the download:

    xattr -d com.apple.quarantine nethacked nethacked-mcp

or choose "Open Anyway" in System Settings, Privacy & Security, after the first try.

Windows: without HOME or XDG_DATA_HOME set, the game keeps its saves in
.local\share\nethacked under the folder you start it from.

The licence is in LICENSE (NetHack General Public License).
The notices of the other software in the programs are in THIRD-PARTY-LICENSES.txt.
