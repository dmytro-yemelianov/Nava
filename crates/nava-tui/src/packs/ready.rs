//! The sources of the packs that come with the game.

use nava_pack::PackFiles;

type Files = &'static [(&'static str, &'static str)];

macro_rules! pack {
    ($id:literal: $($file:literal),+) => {
        ($id, &[$(($file, include_str!(concat!("../../../../packs/examples/", $id, "/", $file)))),+])
    };
}

const PACKS: [(&str, Files); 6] = [
    pack!("comfort": "mechanics.toml", "pack.toml"),
    pack!("gentle": "mechanics.toml", "pack.toml"),
    pack!("treasure": "mechanics.toml", "pack.toml"),
    pack!("crowded": "mechanics.toml", "pack.toml"),
    pack!("austere": "mechanics.toml", "pack.toml"),
    pack!("hard-mode": "i18n/uk.toml", "items.toml", "mechanics.toml", "monsters.toml", "pack.toml", "roles.toml"),
];

/// The ids of the packs and their files.
pub(super) fn ready() -> impl Iterator<Item = (&'static str, PackFiles)> {
    let owned = |(name, text): &(&str, &str)| (name.to_string(), text.to_string());
    let files = move |files: Files| PackFiles(files.iter().map(owned).collect());
    PACKS.into_iter().map(move |(id, of)| (id, files(of)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nava_pack::read_pack_files_from_dir;
    use std::path::Path;

    #[test]
    fn the_ready_packs_are_those_of_the_repository() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/examples");
        let there = std::fs::read_dir(&dir).unwrap().count();
        assert_eq!(ready().count(), there);
        for (id, files) in ready() {
            let of = read_pack_files_from_dir(&dir.join(id)).unwrap();
            assert_eq!(files, of, "{id}");
        }
    }
}
