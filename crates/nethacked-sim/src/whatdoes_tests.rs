//! The key of a command under `number_pad`.

use super::cmd_from_ecname;

#[test]
fn a_command_is_named_by_the_key_that_number_pad_gives_it() {
    let keys = |pad| {
        [
            "movewest",
            "movenorth",
            "kick",
            "loot",
            "fight",
            "eat",
            "pray",
        ]
        .map(|name| cmd_from_ecname(pad, name))
    };
    assert_eq!(keys(0), ["h", "k", "^D", "M-l", "F", "e", "M-p"]);
    assert_eq!(keys(1), ["4", "8", "k", "l", "-", "e", "M-p"]);
    let corner = |pad| cmd_from_ecname(pad, "movenorthwest");
    assert_eq!([-1, 0, 1, 3].map(corner), ["z", "y", "7", "1"]);
    assert_eq!(cmd_from_ecname(1, "no such"), "");
}
