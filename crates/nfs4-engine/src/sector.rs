//! Round 653 — retail static-sector rule pieces, decompiled and dump-verified.
//!
//! `sub_437770` walks `block[current_sector].nbdData[0..300]`
//! (`sub_4338F0`: sector = `sub_43ADC0() >> 3`), and for every valid block it
//! applies the distance² gate and the `sub_435280` bbox gate. Inside that gate
//! it calls `sub_434690` for a *per-block* set of static chunks chosen from the
//! LOD (`v51 -> v50`) and from the fixed layers 7/8/9/10, plus chunk 6 when
//! `v50 == 4`. The captured Round 590 `NFS4_FRD_SECTOR_VISIBLE_SET=union` /
//! `NFS4_FRD_SECTOR_LAYER_MASK=1` sets are therefore not arbitrary capture
//! data: they are what this rule produces for tick451 when the current sector
//! is 133 and both views (0 = main, 1 = mirror) are taken into account.
//!
//! The functions below are the rule-only part. They are *not* wired into the
//! default render path yet: doing so also needs the camera road-node state
//! (`sub_43ADC0`), the `sub_435280` bbox gate and per-view handling, none of
//! which the engine currently has (see build/recon/round653/s4_sector_REPORT.md).

/// `sub_433890`: distance LOD class (`0`, `1` or `2`).
///
/// `inner2` / `outer2` are the squares of the view thresholds at
/// `*(dword_655B94 + 0x3c)` / `+ 0x40` (both 500.0 for pairfinal view0, so
/// every block inside the 500 m gate is class 2). A mirror view (`view_index
/// == 1`) always returns 0.
pub fn distance_lod(view_index: u32, dist2: f32, inner2: f32, outer2: f32) -> u8 {
    if view_index == 1 {
        return 0;
    }
    if outer2 < dist2 {
        return 0;
    }
    if inner2 >= dist2 {
        return 2;
    }
    1
}

/// `unk_5AEF48[12 * lod].second`: the first chunk of the LOD pair (`v50`).
///
/// The three 12-byte entries are `[1, 0, 600]`, `[2, 2, 500]`, `[3, 4, 400]`,
/// so `v50` is 0, 2 or 4 for LOD 0, 1 or 2.
pub fn static_layer_pair(lod: u8) -> Option<u8> {
    match lod {
        0 => Some(0),
        1 => Some(2),
        2 => Some(4),
        _ => None,
    }
}

/// Resolve `v51` exactly as `sub_437770` does for one `nbdData` entry:
/// an explicit entry LOD wins, `-1` falls back to `sub_433890`, and a mirror
/// view forces 0 afterwards. Returns `None` for an out-of-range entry LOD.
pub fn block_lod(
    view_index: u32,
    entry_lod: i16,
    dist2: f32,
    inner2: f32,
    outer2: f32,
) -> Option<u8> {
    if view_index == 1 {
        return Some(0);
    }
    if entry_lod >= 0 {
        return u8::try_from(entry_lod).ok().filter(|lod| *lod <= 2);
    }
    Some(distance_lod(view_index, dist2, inner2, outer2))
}

/// Static `sub_434690` chunk call set (`437770`) for one block and one view.
///
/// Order: `v50`, `v50 + 1`, 7, 8, 9, 10, plus 6 when `v50 == 4`.
/// `chunk10_enabled` is `dword_7C4CF8 == 0 && dword_7C4CFC == 0` (both 0 in
/// the tick451 capture). The caller still applies the per-quad `sub_434690`
/// decision; this is only which chunk arrays are visited at all.
pub fn static_chunk_call_mask(v50: u8, chunk10_enabled: bool) -> u16 {
    if v50 > 4 {
        return 0;
    }
    let mut mask = (1u16 << v50) | (1u16 << (v50 + 1)) | (1 << 7) | (1 << 8) | (1 << 9);
    if chunk10_enabled {
        mask |= 1 << 10;
    }
    if v50 == 4 {
        mask |= 1 << 6;
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `437770` block-gate PASS sets at tick451 recorded by the Round 561 p1
    /// hook (view0 main / view1 mirror).
    const VIEW0_PASS: &[u16] = &[0, 1, 2, 3, 4, 5, 6, 7, 133, 134, 135];
    const VIEW1_PASS: &[u16] = &[130, 131, 132, 133];

    /// HILLS block 133 `nbdData` (TR.FRD header +180, 300 slots; valid entries
    /// in table order). All 16 LOD fields are `-1`.
    const SECTOR_133_NBD: &[(u16, i16)] = &[
        (0, -1),
        (1, -1),
        (2, -1),
        (3, -1),
        (4, -1),
        (5, -1),
        (6, -1),
        (128, -1),
        (129, -1),
        (130, -1),
        (131, -1),
        (132, -1),
        (133, -1),
        (134, -1),
        (135, -1),
        (7, -1),
    ];

    /// Per-block `sz[0..11]` from the same TR.FRD headers (non-empty = > 0).
    const HILLS_SZ: &[(u16, [u32; 11])] = &[
        (0, [35, 4, 56, 5, 101, 8, 24, 47, 0, 32, 0]),
        (1, [50, 6, 64, 6, 105, 7, 24, 23, 0, 4, 0]),
        (2, [38, 0, 61, 0, 110, 0, 24, 9, 0, 33, 0]),
        (3, [43, 0, 60, 0, 101, 0, 24, 13, 0, 4, 0]),
        (4, [28, 0, 56, 0, 112, 0, 24, 30, 0, 13, 0]),
        (5, [50, 0, 68, 0, 112, 0, 24, 13, 0, 6, 0]),
        (6, [29, 0, 58, 0, 115, 0, 24, 51, 0, 9, 0]),
        (7, [54, 0, 73, 0, 120, 0, 24, 0, 0, 0, 0]),
        (128, [24, 6, 44, 6, 88, 8, 24, 67, 0, 36, 0]),
        (129, [33, 2, 53, 2, 96, 3, 24, 16, 0, 2, 0]),
        (130, [26, 0, 52, 0, 104, 0, 24, 0, 0, 0, 0]),
        (131, [43, 0, 61, 0, 102, 0, 24, 5, 0, 2, 0]),
        (132, [40, 0, 57, 0, 98, 0, 24, 0, 0, 0, 0]),
        (133, [29, 0, 40, 0, 63, 0, 24, 82, 0, 52, 0]),
        (134, [40, 0, 62, 0, 112, 0, 24, 7, 0, 0, 0]),
        (135, [42, 1, 58, 1, 95, 1, 21, 18, 0, 7, 0]),
    ];

    /// Round 566 `NFS4_FRD_SECTOR_LAYER_MASK` matrix: the captured per-block
    /// "nonempty allowed chunk" set that the gate used (REPORT §1).
    const OBSERVED_LAYER_MATRIX: &[(u16, &[u8])] = &[
        (0, &[4, 5, 6, 7, 9]),
        (1, &[4, 5, 6, 7, 9]),
        (2, &[4, 6, 7, 9]),
        (3, &[4, 6, 7, 9]),
        (4, &[4, 6, 7, 9]),
        (5, &[4, 6, 7, 9]),
        (6, &[4, 6, 7, 9]),
        (7, &[4, 6]),
        (130, &[0]),
        (131, &[0, 7, 9]),
        (132, &[0]),
        (133, &[0, 4, 6, 7, 9]),
        (134, &[4, 6, 7]),
        (135, &[4, 5, 6, 7, 9]),
    ];

    #[test]
    fn distance_lod_thresholds_and_mirror_override_match_433890() {
        let (inner2, outer2) = (500.0f32 * 500.0, 500.0f32 * 500.0);
        assert_eq!(distance_lod(0, 0.0, inner2, outer2), 2);
        assert_eq!(distance_lod(0, outer2, inner2, outer2), 2);
        assert_eq!(distance_lod(0, outer2 + 1.0, inner2, outer2), 0);
        // gstatecheck2's 40/80 radii: 2000 is between the two squares -> 1.
        assert_eq!(distance_lod(0, 2000.0, 40.0 * 40.0, 80.0 * 80.0), 1);
        assert_eq!(distance_lod(0, 200.0, 40.0 * 40.0, 80.0 * 80.0), 2);
        assert_eq!(distance_lod(0, 9000.0, 40.0 * 40.0, 80.0 * 80.0), 0);
        assert_eq!(distance_lod(1, 0.0, inner2, outer2), 0);
        // View 1 forces LOD 0 even for an explicit nbdData override (437770).
        assert_eq!(block_lod(1, 2, 0.0, inner2, outer2), Some(0));
        assert_eq!(block_lod(0, 2, 0.0, inner2, outer2), Some(2));
        assert_eq!(block_lod(0, -1, 0.0, inner2, outer2), Some(2));
        assert_eq!(block_lod(0, 3, 0.0, inner2, outer2), None);
    }

    #[test]
    fn static_chunk_call_mask_is_437770s_layer_list() {
        // LOD0 (v50=0): chunks 0,1,7,8,9,10.
        assert_eq!(static_chunk_call_mask(0, true), 0x783);
        // LOD1 (v50=2): chunks 2,3,7,8,9,10.
        assert_eq!(static_chunk_call_mask(2, true), 0x78C);
        // LOD2 (v50=4): chunks 4,5,6,7,8,9,10 (chunk 6 needs v50==4).
        assert_eq!(static_chunk_call_mask(4, true), 0x7F0);
        // 7C4CF8/7C4CFC != 0: chunk 10 is not visited.
        assert_eq!(static_chunk_call_mask(4, false), 0x3F0);
        assert_eq!(static_chunk_call_mask(5, true), 0);
    }

    #[test]
    fn tick451_sector133_rule_reproduces_round566_layer_matrix_for_all_16_candidates() {
        let sz_of = |b: u16| HILLS_SZ.iter().find(|(x, _)| *x == b).unwrap().1;
        let (inner2, outer2) = (500.0f32 * 500.0, 500.0f32 * 500.0);
        // Every candidate is within the 500 m gate, so view0 resolves to LOD2
        // (v50=4) and view1 to LOD0 (v50=0) for all entries with lod == -1.
        let mut predicted: Vec<(u16, Vec<u8>)> = Vec::new();
        for &(block, entry_lod) in SECTOR_133_NBD {
            let mut mask = 0u16;
            if VIEW0_PASS.contains(&block) {
                let lod = block_lod(0, entry_lod, 0.0, inner2, outer2).unwrap();
                mask |= static_chunk_call_mask(static_layer_pair(lod).unwrap(), true);
            }
            if VIEW1_PASS.contains(&block) {
                let lod = block_lod(1, entry_lod, 0.0, inner2, outer2).unwrap();
                mask |= static_chunk_call_mask(static_layer_pair(lod).unwrap(), true);
            }
            let sz = sz_of(block);
            let chunks: Vec<u8> = (0..11u8)
                .filter(|c| mask & (1 << c) != 0 && sz[*c as usize] > 0)
                .collect();
            predicted.push((block, chunks));
        }
        // 128/129 are nbdData candidates that 435280 rejects in both views at
        // tick451: the rule derives the empty set for them, and the captured
        // matrix has no row for them (they never enter the gate body).
        for b in [128u16, 129] {
            let row = predicted.iter().find(|(x, _)| *x == b).unwrap();
            assert!(row.1.is_empty(), "block {b} must not pass either view");
        }
        for &(block, expected) in OBSERVED_LAYER_MATRIX {
            let row = predicted.iter().find(|(x, _)| *x == block).unwrap();
            assert_eq!(row.1, expected, "block {block} layer call set");
        }
    }
}
