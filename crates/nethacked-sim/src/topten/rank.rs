//! The place a new entry takes in the record (C `topten.c topten`'s pass over the file).

use super::{TopTenEntry, ENTRYMAX, PERSMAX, POINTSMIN};

/// The outcome of C `topten`'s pass over the record.
pub(crate) struct Ranking {
    /// The new record.
    pub list: Vec<TopTenEntry>,
    /// C `rank0` as `topten` leaves it for display.
    pub rank0: usize,
    /// C `rank1`: the place of the entry the new one did not beat.
    pub rank1: usize,
    /// Whether the new entry went in (C `t0_used`).
    pub placed: bool,
    /// C `flg`: the record is rewritten.
    pub rewrite: bool,
    /// The score the new entry did not beat.
    pub not_beaten: Option<i64>,
}

fn same_player(a: &TopTenEntry, b: &TopTenEntry) -> bool {
    a.uid == b.uid && a.plrole == b.plrole
}

// C: topten.c topten (the read loop, PERS_IS_UID)
pub(crate) fn rank(old: &[TopTenEntry], t0: &TopTenEntry) -> Ranking {
    let mut t0 = t0.clone();
    if t0.points < POINTSMIN {
        t0.points = 0;
    }
    let (mut list, mut occ) = (Vec::new(), PERSMAX as i64);
    let (mut rank, mut rank0, mut rank1) = (1usize, None::<usize>, 0usize);
    let (mut rewrite, mut placed, mut not_beaten) = (false, false, None);
    for t1 in old.iter().map(Some).chain(std::iter::once(None)) {
        let points = t1.map_or(0, |t| t.points);
        if rank0.is_none() && points < t0.points {
            rank0 = Some(rank);
            rank += 1;
            list.push(t0.clone());
            (occ, placed, rewrite) = (occ - 1, true, true);
        }
        let Some(t1) = t1 else { break };
        if same_player(t1, &t0) {
            occ -= 1;
            if occ <= 0 {
                if rank0.is_none() {
                    (rank0, rank1, not_beaten) = (Some(0), rank, Some(t1.points));
                }
                if occ < 0 {
                    rewrite = true;
                    continue;
                }
            }
        }
        if rank > ENTRYMAX {
            break;
        }
        list.push(t1.clone());
        rank += 1;
        if rank > ENTRYMAX {
            break;
        }
    }
    let rank0 = match rank0 {
        Some(0) => rank1,
        Some(r) => r,
        None => rank,
    };
    Ranking {
        list,
        rank0,
        rank1,
        placed,
        rewrite,
        not_beaten,
    }
}

/// Insert `e` into `list` by C `topten`'s rule (descending points, at most
/// `PERSMAX` entries per uid and role, at most `ENTRYMAX` in all).
/// Returns the new entry's place, or `None` when it did not make the list.
pub fn insert_entry(list: &mut Vec<TopTenEntry>, e: TopTenEntry) -> Option<usize> {
    let r = rank(list, &e);
    if r.rewrite {
        *list = r.list;
    }
    r.placed.then_some(r.rank0)
}
