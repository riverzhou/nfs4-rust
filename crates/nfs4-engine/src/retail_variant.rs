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
//! The journal `SetState` key 1 at every one of the 251 interior top points is
//! exactly `0x1000 | (texture_slot + 1)` (for example slot 122 OVR1 -> 0x107B,
//! slot 158 SHDD -> 0x109F).  That holds for 7,147 of 7,177 textured journal
//! draws; the 30 exceptions are all texture slot 0 (key1 0x10DC), which is not
//! used by the 251 scene-top points, so slot 0 returns `None`.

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
}
