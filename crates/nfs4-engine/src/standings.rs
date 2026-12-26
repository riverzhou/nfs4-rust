//! Retail 4.50 race standings (IDA image base 0x00400000).
//!
//! * `sub_52AE40` — qsort comparator for the gathered racer pointers
//! * `sub_52AF70` — clear ranks, filter eligible racers, sort, assign ranks 1..N
//!
//! Field offsets from the Racer layout: `flags` +0x1F8 (504), `grid_slot`
//! +0x1E8 (488), `progress_nodes` +0x21C (540), `last_node_tick` +0x220 (544),
//! `lap_start_tick` +0x230 (560), `state` +0x2AC (684), `rank` +0x2A4 (676).
//! The retail qsort callback never returns Equal; Rust's `sort_by` requires a
//! total order, so exact key ties return `Equal` here and the stable sort keeps
//! the original entry order.  pairfinal has distinct progress values so the
//! order still matches racer7..racer0 -> ranks 1..8.

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StandingEntry {
    pub flags: u32,
    pub grid_slot: u32,
    pub progress_nodes: i32,
    pub last_node_tick: u32,
    pub lap_start_tick: u32,
    pub state: u32,
    pub rank: u32,
}

impl StandingEntry {
    fn finished_marker(&self) -> bool {
        self.flags & 1 != 0 && self.state == 3
    }
}

/// `sub_52AE40`: comparator used by the original qsort.
///
/// Ordering convention: `Less` places `a` before `b` (better rank).
pub fn compare_standings(a: &StandingEntry, b: &StandingEntry) -> Ordering {
    let a_done = a.finished_marker();
    let b_done = b.finished_marker();
    if a_done && b_done {
        return a.lap_start_tick.cmp(&b.lap_start_tick);
    }
    if a_done {
        return Ordering::Less;
    }
    if !b_done {
        if a.progress_nodes > b.progress_nodes {
            return Ordering::Less;
        }
        if a.progress_nodes == b.progress_nodes {
            return a.last_node_tick.cmp(&b.last_node_tick);
        }
    }
    Ordering::Greater
}

/// `sub_52AF70` eligibility filter (first three conditions in the decompile).
/// `word_8264FC[grid_slot]` is represented by `grid_slot_blocked`.
pub fn is_standing_eligible(
    entry: &StandingEntry,
    two_player: bool,
    grid_slot_blocked: &[bool; 8],
) -> bool {
    if (entry.flags & 0x80) != 0 {
        return false; // *(signed char*)(racer+504) < 0
    }
    if entry.flags & 1 != 0 && entry.state == 4 {
        return false;
    }
    if entry.flags & 4 != 0
        && two_player
        && *grid_slot_blocked
            .get(entry.grid_slot as usize)
            .unwrap_or(&false)
    {
        return false;
    }
    true
}

/// `sub_52AF70`: clear all ranks, gather eligible entries, stable-sort with
/// `sub_52AE40`, assign rank = position + 1. Returns the best-first list of
/// original indices (useful for assertions / schedule order).
pub fn recompute_ranks(
    entries: &mut [StandingEntry],
    two_player: bool,
    grid_slot_blocked: &[bool; 8],
) -> Vec<usize> {
    for e in entries.iter_mut() {
        e.rank = 0;
    }
    let snapshot = entries.to_vec();
    let mut order: Vec<usize> = (0..entries.len())
        .filter(|&i| is_standing_eligible(&snapshot[i], two_player, grid_slot_blocked))
        .collect();
    order.sort_by(
        |&a, &b| match compare_standings(&snapshot[a], &snapshot[b]) {
            // The retail qsort callback never returns Equal; for identical sort
            // keys its partition step reverses the input order (this is what
            // puts racer7..racer0 -> ranks 1..8 on the all-tied start grid).
            // Keep that observable order while giving Rust's sort_by a total,
            // antisymmetric comparator.
            Ordering::Equal => b.cmp(&a),
            other => other,
        },
    );
    for (pos, &index) in order.iter().enumerate() {
        entries[index].rank = pos as u32 + 1;
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairfinal_entries() -> Vec<StandingEntry> {
        let progress = [-22, -19, -16, -13, -10, -7, -4, -1];
        progress
            .iter()
            .enumerate()
            .map(|(i, &p)| StandingEntry {
                flags: if i == 0 { 0x5 } else { 0xB },
                grid_slot: i as u32,
                progress_nodes: p,
                last_node_tick: 0,
                lap_start_tick: 512,
                state: 0,
                rank: 0,
            })
            .collect()
    }

    #[test]
    fn pairfinal_order_and_ranks_match_dump() {
        let mut entries = pairfinal_entries();
        let order = recompute_ranks(&mut entries, false, &[false; 8]);
        assert_eq!(order, [7, 6, 5, 4, 3, 2, 1, 0]);
        let ranks: Vec<_> = entries.iter().map(|e| e.rank).collect();
        assert_eq!(ranks, [8, 7, 6, 5, 4, 3, 2, 1]);
    }

    #[test]
    fn finished_racers_sort_before_unfinished_and_by_lap_tick() {
        let mut entries = pairfinal_entries();
        entries[3].flags |= 1;
        entries[3].state = 3;
        entries[3].lap_start_tick = 900;
        entries[5].flags |= 1;
        entries[5].state = 3;
        entries[5].lap_start_tick = 800;
        let order = recompute_ranks(&mut entries, false, &[false; 8]);
        assert_eq!(&order[..2], &[5, 3]);
        // both finished: smaller lap_start_tick sorts first; neither is Equal.
        assert_eq!(
            compare_standings(&entries[3], &entries[5]),
            Ordering::Greater
        );
        assert_eq!(compare_standings(&entries[5], &entries[3]), Ordering::Less);
    }

    #[test]
    fn equal_progress_tie_breaks_on_smaller_last_node_tick() {
        let mut a = pairfinal_entries()[0];
        let mut b = a;
        a.last_node_tick = 10;
        b.last_node_tick = 20;
        assert_eq!(compare_standings(&a, &b), Ordering::Less);
        assert_eq!(compare_standings(&b, &a), Ordering::Greater);
        let mut entries = pairfinal_entries();
        entries[0].progress_nodes = -1;
        entries[0].last_node_tick = 20;
        entries[7].progress_nodes = -1;
        entries[7].last_node_tick = 10;
        let order = recompute_ranks(&mut entries, false, &[false; 8]);
        assert_eq!(order[0], 7);
    }

    #[test]
    fn equal_keys_compare_equal_and_restore_retail_reverse_tie_order() {
        let entries = pairfinal_entries();
        assert_eq!(compare_standings(&entries[0], &entries[0]), Ordering::Equal);
        let mut tied: Vec<_> = (0..8)
            .map(|i| StandingEntry {
                progress_nodes: 0,
                last_node_tick: 0,
                lap_start_tick: 512,
                grid_slot: i,
                ..StandingEntry::default()
            })
            .collect();
        let order = recompute_ranks(&mut tied, false, &[false; 8]);
        assert_eq!(order, (0..8).rev().collect::<Vec<_>>());
    }

    #[test]
    fn eligibility_masks_and_two_player_grid_block() {
        let mut e = StandingEntry {
            flags: 0x1,
            grid_slot: 3,
            state: 4,
            ..StandingEntry::default()
        };
        assert!(!is_standing_eligible(&e, false, &[false; 8]));
        e.state = 3;
        e.flags = 0x80;
        assert!(!is_standing_eligible(&e, false, &[false; 8]));
        e.flags = 0x4;
        let mut blocked = [false; 8];
        blocked[3] = true;
        assert!(is_standing_eligible(&e, false, &blocked));
        assert!(!is_standing_eligible(&e, true, &blocked));
    }
}
