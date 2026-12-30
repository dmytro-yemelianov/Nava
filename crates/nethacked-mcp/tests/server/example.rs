//! `examples/mcp_agent_client.py` plays by the tools the server has.

use std::process::Command;

use crate::client::Dir;

#[test]
fn the_example_client_plays() {
    let dir = Dir::new();
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/mcp_agent_client.py"
    );
    let python = if cfg!(windows) { "python" } else { "python3" };
    let out = Command::new(python)
        .args(["-I", script, env!("CARGO_BIN_EXE_nethacked-mcp")])
        .env("NETHACKED_GAMES", &dir.0)
        .env("NETHACKED_PACKS_DIR", dir.0.join("packs"))
        .env("PYTHONIOENCODING", "utf-8")
        .env_remove("NETHACKED_DEV")
        .output()
        .expect("python");
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(said.contains("is kept"), "{said}");
    assert_eq!(std::fs::read_dir(dir.games()).unwrap().count(), 1);
}
