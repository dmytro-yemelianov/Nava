//! The words of the valuables an escape or an ascension counted (C `end.c
//! really_done`'s list): the engine counts them, this only words them.

use nethacked_data::ItemKindId as K;
use nethacked_i18n::Messages;
use nethacked_sim::{GameEnd, SimulationWorld};
use nethacked_types::ItemClass;

/// C `objnam.c GemStone`: a gem C names with " stone" after it. C tests
/// `oc_material == GEMSTONE`; in `objects.h` that is exactly the 22 real gems,
/// dilithium crystal through jade, so the range stands for the material.
fn gem_stone(typ: K) -> bool {
    const BARE: [K; 7] = [
        K::DILITHIUM_CRYSTAL,
        K::RUBY,
        K::DIAMOND,
        K::SAPPHIRE,
        K::BLACK_OPAL,
        K::EMERALD,
        K::OPAL,
    ];
    typ == K::FLINT || ((K::DILITHIUM_CRYSTAL..=K::JADE).contains(&typ) && !BARE.contains(&typ))
}

// C: end.c really_done (the lists of artifacts and valuables after an escape or an
// ascension)
pub(crate) fn valuables_lines(w: &SimulationWorld, end: &GameEnd) -> Vec<String> {
    let loc = w.locale;
    let line = |v: &nethacked_sim::EndValuable| {
        let def = w.ruleset.item_by_id(v.typ);
        let is_gem = def.is_some_and(|d| d.class == ItemClass::Gem);
        if is_gem && v.typ > K::JADE {
            return Messages::glass_pieces(v.count, loc);
        }
        let name = def.map_or("", |d| d.name.as_str());
        let stone = is_gem && gem_stone(v.typ);
        Messages::valuable_worth(v.count, name, stone, (v.worth, &v.unit), loc)
    };
    let artifact = |a: &nethacked_sim::EndArtifact| {
        Messages::artifact_worth((a.the, &a.name), (a.value, &a.unit), a.points, loc)
    };
    let artifacts = end.artifacts.iter().map(artifact);
    artifacts.chain(end.valuables.iter().map(line)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // C objnam.c GemStone: flint and the GEMSTONE gems other than the seven
    // with bare names; glass and gray stones are neither.
    #[test]
    fn gem_stone_follows_c() {
        assert!(gem_stone(K::JACINTH));
        assert!(gem_stone(K::JADE));
        assert!(gem_stone(K::FLINT));
        for bare in [K::DILITHIUM_CRYSTAL, K::RUBY, K::DIAMOND, K::OPAL] {
            assert!(!gem_stone(bare));
        }
        assert!(!gem_stone(K(K::JADE.0 + 1)));
        assert!(!gem_stone(K::LUCKSTONE));
    }
}
