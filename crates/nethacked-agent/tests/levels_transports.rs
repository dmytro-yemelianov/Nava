//! The overview and a level's name by the text actions: the question comes
//! with the observation, and the `answer` action gives the name.

use nethacked_agent::AgentSession;

const ASKS: &str = "What do you want to call this dungeon level?";

/// Names the level and reads the overview through `step`, which returns the
/// whole reply of one action as text.
fn name_and_read(mut step: impl FnMut(&str, Option<&str>) -> String) {
    let asked = step("annotate", None);
    assert!(asked.contains(ASKS), "{asked}");
    step("answer", Some("home"));
    let overview = step("overview", None);
    assert!(overview.contains("home"), "{overview}");
}

fn session() -> AgentSession {
    AgentSession::new(1).expect("session")
}

#[test]
fn over_the_text_actions() {
    let mut s = session();
    name_and_read(|name, text| {
        let args = nethacked_agent::commands::ActionArgs {
            text: text.map(String::from),
            ..Default::default()
        };
        let obs = s.step_named(name, &args).expect(name);
        serde_json::to_string(&obs).unwrap()
    });
}
