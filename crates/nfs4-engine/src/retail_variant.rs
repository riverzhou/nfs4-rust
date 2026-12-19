//! Pure numeric rules recovered from the Round-309 journal/RVX/FRD diagnosis.
//!
//! The retail FRD texture field is not a direct index into the TR0 FSH entry
//! list. Four FSH entries have `misc[0] == 64` (the "d>" text attachment) and
//! are skipped by the runtime texture-index space:
//!
//! ```text
//! FSH index 77  MU11   misc=(64,0,0,0)  text "d>"
//! FSH index 127 SS50   misc=(64,0,0,0)  text "d>"
//! FSH index 128 SS80   misc=(64,0,0,0)  text "d>"
//! FSH index 131 SSMX   misc=(64,0,0,0)  text "d>"
//! ```
//!
//! Therefore the FSH content used by a normal FRD polygon with texture field
//! `raw` is `raw + count(skip <= raw)`.  This single rule explains MU11->OVR1
//! (77->78), OVR3->OVR4 (80->81), RCS5->RN01 (86->87), SHDB->SHDD (113->114),
//! SHDN->SN05 (121->122), SN05->SN5A (122->123), STBK->STRF (132->136),
//! STR2->TRB1 (134->138), STRF->TRB3 (136->140), TRF object 140/141 ->
//! 144/145, and raw 151 -> ZR05 (155), etc.  It is independent of polygon
//! chunk, texflags, animflags and UV; all 1,055 clean ordinary-polygon journal
//! draws in `build/recon/agent_round309/variants_match_draws.json` obey it
//! except two special FLG1 (raw 59, animflags 43) draws, which select FLG3 (61)
//! by an animation path not modelled here.
//!
//! The journal `SetState` key 1 at every one of the 252 Round-310 interior top points is
//! exactly `0x1000 | (texture_slot + 1)` (for example slot 122 OVR1 -> 0x107B,
//! slot 158 SHDD -> 0x109F).  That holds for 7,147 of 7,177 textured journal
//! draws; the 30 exceptions are all texture slot 0 (key1 0x10DC), which is not
//! used by the 252 scene-top points, so slot 0 returns `None`.
//!
//! Round 310: in the retail Vulkan driver (`re/decompiled/vulkana/all`,
//! `sub_100202A0`) state 1 is named `TEXTURE_HANDLE` and state 106 (`0x6A`) is
//! named `Z_WRITE_ENABLE` (alias of state 57/0x39).  `_THRASH_setstate(1, h)`
//! and `_THRASH_settexture(h)` share the same handle cache `dword_1008BD0C`;
//! the value is the runtime texture handle `0x1000 | (slot + 1)`, not a
//! colour/material key.  State 106 drives a real depth-write switch through
//! `sub_10034B50`; at the 252 Round-310 interior top points every FSH-content
//! top (`tr:<content>`) has 106=1 while the 18 procedural marking/shadow tops
//! (`slot1`, `slot7`, `slot11`) have 106=0.

pub use nfs4_assets::frd::{frd_texture_to_content_index, FRD_TEXTURE_SKIPS};

/// The inverse of [`frd_texture_to_content_index`] for content indices that are
/// reachable from an FRD texture field.  Used only by diagnostics/tests.
pub fn content_index_to_frd_texture(content: u32) -> Option<u32> {
    (0..=content)
        .rev()
        .find(|&raw| frd_texture_to_content_index(raw) == content)
}

/// Journal/retail THRASH `SetState(key=1, bits)` value for a scene texture
/// slot >= 1.  Slot 0 follows a different observed value (`0x10DC`) and is not
/// covered by the top-scene measurements, so it returns `None`.
pub fn texture_stage_key1(texture_slot: u32) -> Option<u32> {
    (texture_slot >= 1).then_some(0x1000 | (texture_slot + 1))
}

/// THRASH `SELECT_TEXTURE` / state 1: the currently selected texture handle.
pub const SCENE_TEXTURE_HANDLE_STATE: u32 = 1;

/// THRASH `Z_WRITE_ENABLE` / state 106 (`0x6A`), the in-race alias of state 57.
pub const SCENE_Z_WRITE_STATE: u32 = 0x6A;

/// HILLS `pairfinal` journal runtime texture-cache slot for an FRD/FSH content
/// index (the `<content>` in the engine's `tr:<content>` batch key).
///
/// Scope: **HILLS TR0.QFS + the pairfinal journal snapshot only**.  TR0's
/// runtime cache has 54 slots before the first track texture, and content
/// indices 9..=155 are loaded in order into slots 54..=196, except the four
/// `misc[0] == 64` `"d>"` attachments (77, 127, 128, 131) which are never
/// allocated.  Verified against the 141/143 exact pixel matches in
/// `build/recon/agent_round309/variants_slots.json`; the two remaining 8x8 slots
/// (178/191) still follow the same load order.  This is a capture/cache-order
/// rule, not a general track-independent slot assignment.
pub fn hills_journal_slot_for_fsh_content(content: u32) -> Option<u32> {
    if !(9..=155).contains(&content) || FRD_TEXTURE_SKIPS.contains(&content) {
        return None;
    }
    let skipped = FRD_TEXTURE_SKIPS
        .iter()
        .filter(|&&skip| skip < content)
        .count() as u32;
    Some(54 + (content - 9) - skipped)
}

/// HILLS `pairfinal` journal runtime slot for an engine scene batch texture
/// key.  `tr:<content>` goes through the TR0 cache order above; the procedural
/// marking/shadow layers are deliberately named after their journal runtime
/// slots (`slot1`, `slot7`, `slot11`).  Returns `None` outside this capture's
/// verified key set.
pub fn hills_journal_slot_for_scene_texture(texture: &str) -> Option<u32> {
    if let Some(content) = texture.strip_prefix("tr:") {
        return content
            .parse::<u32>()
            .ok()
            .and_then(hills_journal_slot_for_fsh_content);
    }
    match texture {
        "slot1" => Some(1),
        "slot7" => Some(7),
        "slot11" => Some(11),
        _ => None,
    }
}

/// Journal state key 1 value (`TEXTURE_HANDLE`) for a HILLS scene batch.
pub fn hills_journal_key1_for_scene_texture(texture: &str) -> Option<u32> {
    hills_journal_slot_for_scene_texture(texture).and_then(texture_stage_key1)
}

/// Scene-batch `Z_WRITE_ENABLE` (key 106) measured in the journal: every
/// FSH-content batch (`tr:*`) has 1; the procedural marking/shadow layers
/// (`slot1`, `slot7`, `slot11`) have 0.  Unknown keys return `None` so a caller
/// leaves the driver state untouched.
pub fn scene_texture_key106(texture: &str) -> Option<u32> {
    if matches!(texture, "slot1" | "slot7" | "slot11") {
        Some(0)
    } else if texture.starts_with("tr:") {
        Some(1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remap_skips_the_four_d_attachment_fsh_entries() {
        assert_eq!(FRD_TEXTURE_SKIPS, [77, 127, 128, 131]);
        // raw index -> TR0 FSH content index (journal pixel match)
        let verified = [
            (62, 62),   // FNC1
            (65, 65),   // GRB1
            (66, 66),   // GRC1
            (67, 67),   // GRD1
            (69, 69),   // INF2
            (71, 71),   // LMP4
            (77, 78),   // MU11 -> OVR1
            (80, 81),   // OVR3 -> OVR4
            (86, 87),   // RCS5 -> RN01
            (104, 105), // RN23 -> RN24
            (105, 106), // RN24 -> RN25
            (113, 114), // SHDB -> SHDD
            (116, 117), // SHDI -> SHDJ
            (117, 118), // SHDJ -> SHDK
            (119, 120), // SHDL -> SHDM
            (121, 122), // SHDN -> SN05
            (122, 123), // SN05 -> SN5A
            (123, 124), // SNGP
            (132, 136), // STBK -> STRF
            (134, 138), // STR2 -> TRB1
            (135, 139), // STR3 -> TRB2
            (136, 140), // STRF -> TRB3
            (137, 141), // TRAN -> TRB4
            (140, 144), // TRB3 object -> TRF1
            (141, 145), // TRB4 object -> TRF2
            (151, 155), // ZR01 field -> ZR05
        ];
        for (raw, content) in verified {
            assert_eq!(frd_texture_to_content_index(raw), content, "raw {raw}");
        }
    }

    #[test]
    fn remap_is_monotone_and_inserts_exactly_at_skipped_indices() {
        let mut prev = frd_texture_to_content_index(0);
        for raw in 1..=151 {
            let now = frd_texture_to_content_index(raw);
            assert!(now > prev, "raw {raw} must advance the content index");
            assert_eq!(
                now - prev,
                if FRD_TEXTURE_SKIPS.contains(&raw) {
                    2
                } else {
                    1
                }
            );
            prev = now;
        }
        // No skipped content index is reachable; the previous raw maps over it.
        assert_eq!(frd_texture_to_content_index(76), 76);
        assert_eq!(frd_texture_to_content_index(77), 78);
        assert_eq!(frd_texture_to_content_index(126), 127);
        assert_eq!(frd_texture_to_content_index(127), 129);
        assert_eq!(frd_texture_to_content_index(128), 131);
        assert_eq!(frd_texture_to_content_index(131), 135);
        assert_eq!(frd_texture_to_content_index(132), 136);
        assert_eq!(frd_texture_to_content_index(132) - 132, 4);
    }

    #[test]
    fn inverse_roundtrips_reachable_content_indices() {
        for raw in 0..=151 {
            let content = frd_texture_to_content_index(raw);
            assert_eq!(content_index_to_frd_texture(content), Some(raw));
        }
        // Content entries skipped by the remap are not reachable outputs.
        assert_eq!(content_index_to_frd_texture(128), None);
        assert_eq!(content_index_to_frd_texture(130), None);
        assert_eq!(content_index_to_frd_texture(131), Some(128));
    }

    #[test]
    fn scene_texture_stage_key1_is_0x1000_or_slot_plus_one() {
        // Journal drawlist states measured at the 251 interior both points.
        for (slot, key1) in [
            (1, 0x1002),
            (7, 0x1008),
            (11, 0x100C),
            (122, 0x107B), // OVR1
            (110, 0x106F), // GRB1
            (131, 0x1084), // RN01
            (158, 0x109F), // SHDD
            (192, 0x10C1), // ZR01
        ] {
            assert_eq!(texture_stage_key1(slot), Some(key1));
        }
        // Slot 0 has a non-formula value in the journal (0x10DC).
        assert_eq!(texture_stage_key1(0), None);
    }

    #[test]
    fn hills_journal_slots_cover_the_tr0_cache_order() {
        // Round-309 `variants_slots.json`: exact content->slot identities at
        // the HILLS pairfinal interior top points.
        let verified = [
            (45, 90),   // CAS4
            (65, 110),  // GRB1
            (66, 111),  // GRC1
            (69, 114),  // INF2
            (78, 122),  // OVR1
            (81, 125),  // OVR4
            (87, 131),  // RN01
            (114, 158), // SHDD
            (123, 167), // SN5A
            (138, 179), // TRB1
            (139, 180), // TRB2
            (140, 181), // TRB3
            (141, 182), // TRB4
            (144, 185), // TRF1
            (145, 186), // TRF2
            (151, 192), // ZR01
        ];
        for (content, slot) in verified {
            assert_eq!(hills_journal_slot_for_fsh_content(content), Some(slot));
        }
        // The four "d>" entries are skipped by the runtime cache and the
        // mapping is a bijection onto the 143 track slots 54..=196.
        for skipped in FRD_TEXTURE_SKIPS {
            assert_eq!(hills_journal_slot_for_fsh_content(skipped), None);
        }
        let mut slots: Vec<u32> = (9..=155)
            .filter_map(hills_journal_slot_for_fsh_content)
            .collect();
        slots.sort_unstable();
        assert_eq!(slots, (54..=196).collect::<Vec<_>>());
        // Boundary contents outside the TR0 track-texture range are not mapped.
        assert_eq!(hills_journal_slot_for_fsh_content(8), None);
        assert_eq!(hills_journal_slot_for_fsh_content(156), None);
    }

    #[test]
    fn hills_scene_batch_state_matches_journal_top_keys() {
        // Observed at the Round-310 interior both points: key1 =
        // 0x1000|(slot+1); key106=1 for 234 FSH-content tops and 0 for the 18
        // marking/shadow tops.
        for (texture, slot, key1, key106) in [
            ("tr:78", 122, 0x107B, 1),  // OVR1
            ("tr:114", 158, 0x109F, 1), // SHDD
            ("tr:151", 192, 0x10C1, 1), // ZR01
            ("tr:65", 110, 0x106F, 1),  // GRB1
            ("tr:81", 125, 0x107E, 1),  // OVR4
            ("tr:138", 179, 0x10B4, 1), // TRB1
            ("tr:140", 181, 0x10B6, 1), // TRB3
            ("tr:144", 185, 0x10BA, 1), // TRF1
            ("tr:145", 186, 0x10BB, 1), // TRF2
            ("slot1", 1, 0x1002, 0),
            ("slot7", 7, 0x1008, 0),
            ("slot11", 11, 0x100C, 0),
        ] {
            assert_eq!(
                hills_journal_slot_for_scene_texture(texture),
                Some(slot),
                "{texture}"
            );
            assert_eq!(
                hills_journal_key1_for_scene_texture(texture),
                Some(key1),
                "{texture}"
            );
            assert_eq!(scene_texture_key106(texture), Some(key106), "{texture}");
        }
        assert_eq!(scene_texture_key106("checker"), None);
        assert_eq!(hills_journal_slot_for_scene_texture("tr:77"), None);
        assert_eq!(hills_journal_key1_for_scene_texture("tr:151"), Some(0x10C1));
        assert_eq!(SCENE_TEXTURE_HANDLE_STATE, 1);
        assert_eq!(SCENE_Z_WRITE_STATE, 0x6A);
        assert_eq!(SCENE_Z_WRITE_STATE, 106);
    }
}
