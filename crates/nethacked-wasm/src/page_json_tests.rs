//! The page's JSON over a played game, byte for byte what it was before the frontends
//! read the view (M9a W2). The stored file has a hash of each reader after each command
//! and the whole text of each at the checkpoints. `PAGE_JSON_WRITE=1` writes it.

use crate::WasmGameSession;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/page_json.txt");

/// The keys played in turn, with the answers given to what a command asks.
const KEYS: [(&str, &str); 30] = [
    ("h", "[]"),
    ("j", "[]"),
    ("k", "[]"),
    ("l", "[]"),
    ("y", "[]"),
    ("u", "[]"),
    ("b", "[]"),
    ("n", "[]"),
    ("s", "[]"),
    (".", "[]"),
    (",", "[]"),
    (":", "[]"),
    ("i", "[]"),
    ("d", r#"[{"Item":"b"}]"#),
    (",", "[]"),
    ("w", r#"[{"Item":"a"}]"#),
    ("e", r#"[{"Item":"d"}]"#),
    ("q", r#"["Cancel"]"#),
    ("E", r#"[{"Item":"-"},{"Text":"Elbereth"}]"#),
    ("t", r#"[{"Item":"b"},{"Direction":"West"}]"#),
    ("o", r#"[{"Direction":"East"}]"#),
    ("c", r#"[{"Direction":"West"}]"#),
    ("\u{4}", r#"[{"Direction":"North"}]"#),
    ("z", r#"["Cancel"]"#),
    ("a", r#"["Cancel"]"#),
    ("$", "[]"),
    ("^", r#"[{"Direction":"South"}]"#),
    ("\\", "[]"),
    ("x", "[]"),
    ("p", "[]"),
];

fn fnv(text: &str) -> u64 {
    let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
    text.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

/// Every JSON the page reads of the game, named.
fn read_all(s: &mut WasmGameSession) -> Vec<(&'static str, String)> {
    vec![
        ("status", s.status_json(true, true)),
        ("inventory", s.get_inventory_json()),
        ("letters", s.inventory_json()),
        ("screen", s.screen_json()),
        ("effects", s.effects_json()),
        ("observation", s.get_observation_json()),
        ("ascii", s.render_ascii()),
        ("scene", s.scene_json(true, false)),
        ("actions", s.actions_json()),
        ("standing", s.standing_json()),
        ("messages", s.messages_json()),
        ("question", s.pending_question_json()),
        ("options", format!("{:?}", s.changed_options())),
        ("save", format!("{:?}", s.keep_save_question())),
        ("bones", s.bones_changes_json()),
        ("rules", format!("{} {}", s.ruleset_id(), s.ruleset_hash())),
        ("locale", s.get_locale()),
        ("discoveries", s.get_discoveries_json(None)),
        ("farlook", s.farlook(40, 10)),
    ]
}

#[derive(Default)]
struct Record {
    text: String,
    done: usize,
}

impl Record {
    fn add(&mut self, s: &mut WasmGameSession, what: &str, reply: &str) {
        self.done += 1;
        let read = read_all(s);
        let hashes: Vec<String> = read
            .iter()
            .map(|(n, t)| format!("{n}={:016x}", fnv(t)))
            .collect();
        let line = format!("{} {what} reply={:016x} ", self.done, fnv(reply));
        self.text += &(line + &hashes.join(" ") + "\n");
        if self.done.is_multiple_of(100) {
            self.text += &format!("reply\t{reply}\n");
            for (name, json) in read {
                self.text += &format!("{name}\t{json}\n");
            }
        }
    }

    /// Answers what the game still waits on, so that the next key is a command.
    fn settle(&mut self, s: &mut WasmGameSession) {
        for answer in [r#"[{"YesNo":"n"}]"#, r#"["Cancel"]"#] {
            if s.pending_question_json() != "null" {
                let reply = s.command_json(r#""answer""#, answer, 80);
                self.add(s, "answer", &reply);
            }
        }
    }

    fn keys(&mut self, s: &mut WasmGameSession, count: usize) {
        for i in 0..count {
            // the walks come in an order that does not only retrace its steps
            let (key, answers) = KEYS[(i + i / KEYS.len() * 7) % KEYS.len()];
            let command = crate::command::command_for_key_json(key);
            let mut reply = s.command_json(&command, "[]", 80);
            if reply.contains(r#""reply":{"Ask""#) {
                reply = s.command_json(&command, answers, 80);
            }
            if reply.contains(r#""reply":{"Ask""#) {
                reply = s.command_json(&command, r#"["Cancel"]"#, 80);
            }
            self.add(s, &format!("key {key:?}"), &reply);
            self.settle(s);
        }
    }

    /// Zaps the staged wand to each side, so that a ray is drawn.
    fn zap(&mut self, s: &mut WasmGameSession) {
        let rows: serde_json::Value = serde_json::from_str(&s.get_inventory_json()).unwrap();
        let wand = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["class"] == "Wand");
        let letter = wand.expect("the staged wand")["letter"]
            .as_str()
            .unwrap()
            .to_owned();
        let command = crate::command::command_for_key_json("z");
        for side in ["West", "East", "North"] {
            let answers = format!(r#"[{{"Item":"{letter}"}},{{"Direction":"{side}"}}]"#);
            let reply = s.command_json(&command, &answers, 80);
            self.add(s, &format!("zap {side}"), &reply);
        }
    }

    fn stage(&mut self, s: &mut WasmGameSession, stage: &str) {
        let reply = s.step("stage", Some(stage.into()), None, None);
        assert!(!reply.starts_with(r#"{"error""#), "{reply}");
        self.add(s, "stage", &reply);
    }
}

fn played() -> String {
    let mut s = WasmGameSession::new_with_character(42, "valkyrie", "human", "Brynhild").unwrap();
    let mut record = Record::default();
    let started = s.start_clock_json(1_797_336_000.0);
    record.add(&mut s, "start", &started);
    record.keys(&mut s, 150);
    s.set_option("statuslines:3");
    s.set_option("showexp");
    s.set_option("time");
    record.keys(&mut s, 60);
    s.set_locale("uk").unwrap();
    record.keys(&mut s, 60);
    s.set_dev(true);
    // a shop with an unpaid thing, then blind, then hallucinating
    record.stage(
        &mut s,
        r#"{"room":{"shop":{"type":"delicatessen","unpaid":"dagger"}},
        "items":[{"name":"food ration"},{"name":"gold piece","qty":500}],"hp":200}"#,
    );
    record.keys(&mut s, 30);
    record.stage(
        &mut s,
        r#"{"intrinsics":[{"prop":"Blinded","timeout":40}]}"#,
    );
    record.keys(&mut s, 30);
    record.stage(&mut s, r#"{"intrinsics":[{"prop":"Halluc","timeout":40}]}"#);
    record.keys(&mut s, 30);
    record.stage(&mut s, r#"{"items":[{"name":"wand of cold","spe":5}]}"#);
    record.zap(&mut s);
    record.text
}

fn calculators() -> String {
    let price = crate::price::price_candidates(
        r#"{"price":133,"keeper":"sells","charisma":8,"level":3,"role":"TOURIST","shirt":true}"#,
    );
    let sold = crate::price::price_candidates(
        r#"{"price":50,"keeper":"buys","quantity":2,"charisma":12,"level":14,"role":"WIZARD"}"#,
    );
    let spells = crate::spell_calc::spell_failures(
        r#"{"role":"WIZARD","level":5,"int":18,"wis":12,"skill":"basic","suit":"LEATHER_ARMOR","quarterstaff":true}"#,
    );
    let prayer = crate::prayer_calc::prayer_forecast(
        r#"{"alignment":"lawful","altar":"chaotic","record":10,"luck":11,"anger":0,"timeout":0,"trouble":"major","water":true}"#,
    );
    let limits = [
        crate::price::price_limits(),
        crate::spell_calc::spell_limits(),
        crate::prayer_calc::prayer_limits(),
    ];
    let answers = [price, sold, spells, prayer].map(|a| a.expect("a good query"));
    format!("{}\n{}\n", answers.join("\n"), limits.join("\n"))
}

#[test]
fn the_pages_json_is_what_it_was() {
    let now = played() + &calculators();
    if std::env::var_os("PAGE_JSON_WRITE").is_some() {
        std::fs::write(FIXTURE, &now).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(FIXTURE).expect("the stored file");
    let different = stored.lines().zip(now.lines()).position(|(a, b)| a != b);
    if let Some(at) = different {
        let cut = |t: &str| {
            t.lines()
                .nth(at)
                .unwrap_or_default()
                .chars()
                .take(400)
                .collect::<String>()
        };
        panic!(
            "line {}:\nstored {}\nnow    {}",
            at + 1,
            cut(&stored),
            cut(&now)
        );
    }
    assert_eq!(stored, now);
}
