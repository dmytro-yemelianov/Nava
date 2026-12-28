//! The order in use in the menu of `m #genocided` and `m #vanquished`.

use nethacked_agent::{AgentSession, Command, PromptKind, Reply};

fn marked(s: &mut AgentSession) -> Vec<String> {
    s.command(Command::Reqmenu, &[]);
    s.command(Command::Vanquished, &[]);
    let Reply::Ask(prompt) = s.command(Command::Answer, &[]) else {
        panic!("no menu of the orders");
    };
    let PromptKind::Menu { items, .. } = prompt.kind else {
        panic!("not a menu");
    };
    let on = items.into_iter().filter(|i| i.preselected);
    on.map(|i| i.text).collect()
}

// C: insight.c set_vanq_order (MENU_ITEMFLAGS_SELECTED on flags.vanq_sortmode)
#[test]
fn the_order_in_use_is_marked() {
    for (mode, text) in [(0, "traditional"), (3, ""), (6, "by count")] {
        let mut s = AgentSession::new(42).unwrap();
        s.world_mut().options.vanq_sortmode = mode;
        let on = marked(&mut s);
        match text {
            // the mixed alphabetic order has no row in this menu
            "" => assert!(on.is_empty(), "{on:?}"),
            _ => assert!(on.len() == 1 && on[0].starts_with(text), "{on:?}"),
        }
    }
}
