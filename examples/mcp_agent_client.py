#!/usr/bin/env python3
"""Play a little of NetHackED over MCP, on the standard streams.

usage: mcp_agent_client.py [SERVER [ARG ...]]

SERVER is the `nethacked-mcp` to start; by default cargo builds and runs it. The
games go to NETHACKED_GAMES, else to the data folder, and are still there after
the client has gone.
"""

import json
import subprocess
import sys

VERSION = "2026-07-28"
BUILD = ["cargo", "run", "-q", "-p", "nethacked-mcp"]


class Client:
    def __init__(self, command):
        self.server = subprocess.Popen(
            command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            text=True, encoding="utf-8",
        )
        self.sent = 0

    def request(self, method, params):
        self.sent += 1
        params["_meta"] = {
            "io.modelcontextprotocol/protocolVersion": VERSION,
            "io.modelcontextprotocol/clientCapabilities": {},
        }
        message = {"jsonrpc": "2.0", "id": self.sent, "method": method, "params": params}
        self.server.stdin.write(json.dumps(message) + "\n")
        self.server.stdin.flush()
        line = self.server.stdout.readline()
        if not line:
            sys.exit("the server ended")
        reply = json.loads(line)
        if "error" in reply:
            sys.exit(f"{method}: {reply['error']['message']}")
        return reply["result"]

    def call(self, tool, **arguments):
        result = self.request("tools/call", {"name": tool, "arguments": arguments})
        if result["isError"]:
            sys.exit(f"{tool}: {result['content'][0]['text']}")
        return result["structuredContent"]

    def close(self):
        # the end of the input makes the server write its games
        self.server.stdin.close()
        return self.server.wait()


def show(turn):
    for message in turn["messages"]:
        print(" ", message)
    state = turn["state"]
    status, hero = state["status"], state["hero"]
    print(f"  turn {state['turn']}, {status['dlvl']}, HP {status['hp']}/{status['hpmax']},"
          f" at {hero['x']},{hero['y']}")


def play(client):
    info = client.request("server/discover", {})["_meta"]["io.modelcontextprotocol/serverInfo"]
    print(f"{info['name']} {info['version']}")
    tools = client.request("tools/list", {})["tools"]
    print("tools:", " ".join(tool["name"] for tool in tools))

    new = client.call("new_game", name="Gandalf", role="wizard", race="elf", seed=9999)
    game = new["game"]
    for window in new["windows"]:
        print("\n".join(window["lines"]))
    show(new)
    print("\n".join(new["state"]["map"]))

    for command in ["search", "east", "south"]:
        print(f"> {command}")
        show(client.call("command", game=game, command=command))

    # a command that asks: the question stays open until it is answered
    turn = client.call("command", game=game, command="drop")
    print("> drop:", turn["ask"]["text"])
    show(client.call("answer", game=game, answers=[None]))

    rows = client.call("inventory", game=game)["rows"]
    print("pack:", "; ".join(row["text"] for row in rows if not row["heading"]))
    print(f"game {game} is kept: observe it again to go on")


def main():
    client = Client(sys.argv[1:] or BUILD)
    try:
        play(client)
    finally:
        status = client.close()
    sys.exit(status)


if __name__ == "__main__":
    main()
