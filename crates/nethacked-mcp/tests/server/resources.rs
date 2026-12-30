//! The resources: the handbook's data and the commands.

use serde_json::{json, Value};

use crate::client::{Client, Dir};

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/handbook/data");
const ITEMS: &str = "nethacked://handbook/items.json";

#[test]
fn the_resources_are_listed_and_read_in_both_revisions() {
    for (modern, missing) in [(false, -32002), (true, -32602)] {
        let dir = Dir::new();
        let mut c = Client::stdio(&dir, modern);
        let listed = c.result("resources/list", json!({}));
        let listed = listed["resources"].as_array().unwrap();
        let names: Vec<&str> = listed.iter().filter_map(|r| r["name"].as_str()).collect();
        let files = ["items", "monsters", "artifacts", "words", "ways", "counts"];
        assert_eq!(names[0], "commands.json");
        assert_eq!(names[1..], files.map(|f| format!("{f}.json")));
        let items = std::fs::read_to_string(format!("{DATA}/items.json")).unwrap();
        assert_eq!(listed[1]["uri"], ITEMS);
        assert_eq!(listed[1]["size"], items.len());
        let read = c.result("resources/read", json!({"uri": ITEMS}));
        let read = &read["contents"][0];
        assert_eq!(read["uri"], ITEMS);
        assert_eq!(read["mimeType"], "application/json");
        assert_eq!(read["text"], items);
        for (params, code) in [
            (json!({"uri": "nethacked://handbook/no.json"}), missing),
            (json!({}), -32602),
        ] {
            let request = c.request("resources/read", params);
            assert_eq!(c.exchange(&request)["error"]["code"], code);
        }
    }
}

#[test]
fn the_commands_resource_says_what_each_command_does() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let uri = "nethacked://commands.json";
    let read = c.result("resources/read", json!({"uri": uri}));
    let text = read["contents"][0]["text"].as_str().unwrap();
    let commands: Vec<Value> = serde_json::from_str(text).unwrap();
    let of = |name: &str| commands.iter().find(|c| c["name"] == name).unwrap();
    // C: cmd.c extcmdlist[]
    assert_eq!(of("pray")["description"], "pray to the gods for help");
    assert!(commands.len() > 80, "{}", commands.len());
}
