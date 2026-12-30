//! A client of either revision over any transport, and the check of a reply's schema.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use nethacked_mcp::protocol::{handle, MODERN};
use nethacked_mcp::{Config, Games, Packs};
use serde_json::{json, Value};

/// A new directory of its own, removed when dropped.
pub struct Dir(pub PathBuf);

impl Dir {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("nethacked-mcp-test-{}-{n}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn games(&self) -> PathBuf {
        self.0.join("games")
    }

    /// The file of the game `id`, of a server whose directory this is.
    pub fn file(&self, id: &str) -> PathBuf {
        self.games().join(format!("{id}.game"))
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn config(dir: &Dir, dev: bool) -> Config {
    Config {
        dir: dir.0.clone(),
        packs: Packs::new(None, &[]).unwrap(),
        dev,
        live: false,
        // whatever the disk, as on a fast one
        costly: Duration::MAX,
    }
}

pub enum Transport {
    /// The games in this process.
    Direct(Box<Games>),
    /// The binary over its standard streams.
    Stdio(Child, Option<ChildStdin>, BufReader<ChildStdout>),
    /// A server on a port.
    Http(String),
}

pub struct Client {
    transport: Transport,
    pub modern: bool,
    next: u32,
}

/// The binary with none of the caller's settings, on the games of `dir`.
pub fn binary(dir: &Dir, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_nethacked-mcp"));
    c.args(args)
        .env_remove("NETHACKED_TOKEN")
        .env_remove("NETHACKED_BIND")
        .env_remove("NETHACKED_DEV")
        .env("NETHACKED_GAMES", &dir.0)
        .env("NETHACKED_PACKS_DIR", dir.0.join("packs"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}

/// One HTTP request to `/mcp`: the status and the body.
pub fn send(addr: &str, method: &str, headers: &str, body: &str) -> (u16, String) {
    let mut s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let req = format!(
        "{method} /mcp HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    let code = out.split_whitespace().nth(1).unwrap().parse().unwrap();
    (code, out.split_once("\r\n\r\n").map_or("", |p| p.1).into())
}

/// The headers of 2026-07-28 for `request`.
pub fn headers_of(request: &Value) -> String {
    let method = request["method"].as_str().unwrap();
    let mut headers = format!("MCP-Protocol-Version: {MODERN}\r\nMcp-Method: {method}\r\n");
    let params = &request["params"];
    if let Some(name) = params["name"].as_str().or(params["uri"].as_str()) {
        headers.push_str(&format!("Mcp-Name: {name}\r\n"));
    }
    headers
}

impl Client {
    pub fn new(transport: Transport, modern: bool) -> Self {
        Self {
            transport,
            modern,
            next: 0,
        }
    }

    pub fn direct(dir: &Dir, modern: bool) -> Self {
        let games = Games::new(config(dir, false)).unwrap();
        Self::new(Transport::Direct(Box::new(games)), modern)
    }

    pub fn dev(dir: &Dir) -> Self {
        let games = Games::new(config(dir, true)).unwrap();
        Self::new(Transport::Direct(Box::new(games)), true)
    }

    pub fn stdio(dir: &Dir, modern: bool) -> Self {
        let mut child = binary(dir, &[]).stderr(Stdio::null()).spawn().unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Self::new(Transport::Stdio(child, Some(input), output), modern)
    }

    /// The request of `method`, in the client's revision.
    pub fn request(&mut self, method: &str, mut params: Value) -> Value {
        self.next += 1;
        if self.modern {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": MODERN,
                "io.modelcontextprotocol/clientCapabilities": {},
            });
        }
        json!({"jsonrpc": "2.0", "id": self.next, "method": method, "params": params})
    }

    /// The whole reply to `request`.
    pub fn exchange(&mut self, request: &Value) -> Value {
        let line = request.to_string();
        match &mut self.transport {
            Transport::Direct(games) => handle(games, Ok(&line)).expect("a reply"),
            Transport::Stdio(_, input, output) => {
                writeln!(input.as_mut().unwrap(), "{line}").unwrap();
                let mut reply = String::new();
                output.read_line(&mut reply).unwrap();
                serde_json::from_str(&reply).unwrap()
            }
            Transport::Http(addr) => {
                let headers = match request["params"]["_meta"].is_object() {
                    true => headers_of(request),
                    false => "MCP-Protocol-Version: 2025-11-25\r\n".to_string(),
                };
                let (_, body) = send(addr, "POST", &headers, &line);
                serde_json::from_str(&body).unwrap_or_else(|_| panic!("{body}"))
            }
        }
    }

    pub fn result(&mut self, method: &str, params: Value) -> Value {
        let request = self.request(method, params);
        let reply = self.exchange(&request);
        assert!(reply.get("error").is_none(), "{reply}");
        let result = reply["result"].clone();
        assert_eq!(result["resultType"] == "complete", self.modern, "{result}");
        result
    }

    /// The result of a tool: `Ok` is its structured content, which fits the tool's
    /// output schema and is the text too; `Err` is the text of `isError`.
    pub fn call(&mut self, name: &str, arguments: Value) -> Result<Value, String> {
        let params = json!({"name": name, "arguments": arguments});
        let result = self.result("tools/call", params);
        let text = result["content"][0]["text"].as_str().unwrap().to_string();
        if result["isError"] == true {
            return Err(text);
        }
        let structured = result["structuredContent"].clone();
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), structured);
        let list = self.result("tools/list", json!({}));
        let tools = list["tools"].as_array().unwrap();
        let tool = tools.iter().find(|t| t["name"] == name).unwrap();
        if let Err(why) = fits(&tool["outputSchema"], &structured, name) {
            panic!("{why}\n{structured}");
        }
        Ok(structured)
    }

    pub fn ok(&mut self, name: &str, arguments: Value) -> Value {
        self.call(name, arguments)
            .unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    /// A new game of a Valkyrie with `seed`: its id.
    pub fn begin(&mut self, seed: u64) -> String {
        let game = self.ok("new_game", json!({"seed": seed, "role": "valkyrie"}));
        game["game"].as_str().unwrap().to_string()
    }
}

impl Drop for Client {
    /// The end of the input ends the binary, after it has written its games.
    fn drop(&mut self) {
        if let Transport::Stdio(child, input, _) = &mut self.transport {
            drop(input.take());
            let _ = child.wait();
        }
    }
}

/// Whether `value` fits `schema`: the keywords the server's schemas use.
pub fn fits(schema: &Value, value: &Value, at: &str) -> Result<(), String> {
    let is = |kind: &Value| match kind.as_str().unwrap() {
        "string" => value.is_string(),
        "integer" => value.is_i64() || value.is_u64(),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "null" => value.is_null(),
        other => panic!("a type {other}"),
    };
    let typed = match schema["type"].as_array() {
        Some(kinds) => kinds.iter().any(is),
        None => is(&schema["type"]),
    };
    if !typed {
        return Err(format!("{at}: not {}: {value}", schema["type"]));
    }
    if let Some(words) = schema["enum"].as_array() {
        if !words.contains(value) {
            return Err(format!("{at}: not one of the enum: {value}"));
        }
    }
    for (i, item) in value.as_array().into_iter().flatten().enumerate() {
        fits(&schema["items"], item, &format!("{at}[{i}]"))?;
    }
    let Some(object) = value.as_object() else {
        return Ok(());
    };
    for wanted in schema["required"].as_array().into_iter().flatten() {
        let name = wanted.as_str().unwrap();
        if !object.contains_key(name) {
            return Err(format!("{at}: lacks {name}"));
        }
    }
    for (name, member) in object {
        match schema["properties"].get(name) {
            Some(of) => fits(of, member, &format!("{at}.{name}"))?,
            None if schema["additionalProperties"] == false => {
                return Err(format!("{at}: has {name}"))
            }
            None => {}
        }
    }
    Ok(())
}
