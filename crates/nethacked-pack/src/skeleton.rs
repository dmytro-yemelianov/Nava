//! The files of a new pack: every entry a comment, so that it changes nothing.

/// File name and text of each file beside `pack.toml`.
pub const STUBS: [(&str, &str); 4] = [
    (
        "monsters.toml",
        r#"# Monsters configuration for NetHackED
# Example: Patch an existing monster
# [[monster]]
# name = "jackal"
# level = 3

# Example: Add a new monster
# [[monster]]
# name = "dire jackal"
# new = true
# glyph = "d"
# base_hp = 10
# max_hp = 10
# ac = 5
# level = 2
# speed = 14
# alignment = "Neutral"
# intrinsics = {}
# attacks = [{ at = "Bite", ad = "Phys", n = 2, d = 4 }]
# size = "Medium"
# peaceful_by_default = false
# always_hostile = true
# maligntyp = 0
# msound = "Other"
# is_human = false
# is_unique = false
# mindless = false
# ai_behavior = "MeleeHunter"
# abilities = []
"#,
    ),
    (
        "items.toml",
        r#"# Items configuration for NetHackED
# Example: Patch an existing item
# [[item]]
# name = "leather armor"
# cost = 10
"#,
    ),
    (
        "roles.toml",
        r#"# Roles configuration for NetHackED
# Example: Patch an existing role
# [[role]]
# name = "Valkyrie"
# base_hp = 20
"#,
    ),
    (
        "mechanics.toml",
        r#"# Numbers of play (docs/rule-packs.md lists them). A name left out has the original's value.
# [prices]
# offered = { num = 1, den = 3 }

# [prayer]
# timeout_at_start = 600

# [comfort]
# explore = true
"#,
    ),
];
