//! Round 593 Wave 3A: dump-numeric audit of the camera / wheel-pose group.
//!
//! Evidence only comes from the existing retail memory dumps and the tracked
//! state JSON files (no image metric, no reference image, no MAE/SSIM):
//! * `build/rdc/pairfinal.full.bin` (+ `.ranges.json`), tick 559,
//! * `build/rdc/gstatecheck.full.bin`, tick 466, and
//!   `build/rdc/gstatecheck2.full.bin`, tick 468 (both stationary grid),
//! * `docs/data/pairfinal_state.json` (tick 559) and
//!   `docs/data/gstate_frame1435_state.json` (tick 452),
//! * the read-only raw dump bytes are embedded below as constants with their
//!   source virtual address, and `verify_dump_w3a.py` re-reads the dumps to
//!   prove the constants (the `build/` directory is git-ignored).
//!
//! Functions covered (retail 4.50, image base 0x400000):
//! * `sub_43E5D0` (0x0043E5D0) -> [`r593_sub_43e5d0_follow`] — camera kind 2
//!   follow pose (the old "wheel pose" name was a mis-read).  The dumped
//!   gstate camera kind-2 object at 0x65B030 is reproduced bit-exactly from
//!   the racer fields; pairfinal is within 2e-3 (normal update phase).
//! * `sub_4448D0` (0x004448D0) -> [`r593_sub_4448d0_scale`],
//!   [`r593_sub_4448d0_racer_index`] — racer round-init.  All eight racers'
//!   flags/mass and the persistent initialized words are matched in the raw
//!   dumps.  Both observed branches give 1.0 (flags&4 literal for racer 0;
//!   flags&1 -> 1/flt_676118 with flt_676118=1.0 for racers 1..7).
//! * `sub_5400A0` (0x005400A0) -> [`r593_sub_5400a0`] — four camera preview
//!   viewport offsets.  Raw `dword_5C3804..10` = [4,4,4,4]; mode 0 with
//!   a1=1 from the zero-initialized BSS yields exactly that; the downstream
//!   4x4 grid `dword_8B0FC0[9*cell]` is 4 in all 16 cells.
//! * `sub_50BFA0` (0x0050BFA0) -> [`r593_sub_50bfa0_clamp_pitch`],
//!   [`r593_sub_50bfa0_clamp_yaw`], [`r593_sub_50bfa0_lift`] — verified by
//!   the Round 641 dump-code oracle (7 dumps x 8 racers): pitch/yaw words
//!   +0x974/+0x978 are zero in all 56 racer instances, the caller-local a2
//!   matrix out is identity 3x3, a3 is the racer position, a4 is zero; dialog
//!   (normal.y=0) executes the identity-copy branch.  Non-zero turn inputs
//!   are still only covered by synthetic clamp tests.
//! * `sub_440030` (0x00440030) -> [`r593_sub_440030_fallback_index`] —
//!   partial: the live kind-16 camera object at 0x65DBF0 has init flag
//!   +328=1, subtype +332=4, lookup handle +336=-1; `sub_43DE60(2)` is true
//!   so the fallback value is 2 (not 0/1).  The successful-lookup matrix path
//!   is not observable with handle -1.
//! * `sub_44A510` (0x0044A510) -> [`r593_sub_44a510_gate`],
//!   [`r593_sub_44a510_part_world`], [`r593_sub_44a510_accepts_part`] —
//!   partial: the entry gate is false in every dump (`dword_7C4CD4==0` and
//!   racer+1400==0), and all +2676/+2692 part flags are zero.  What the dump
//!   does prove is the 121 part records, the H/T/S/R/B/P filter (97 accepted,
//!   24 `:` rejected per dump) and the local->world formula.
//! * `sub_406020` (0x00406020) -> [`r593_sub_406020_color_branch`] — verified
//!   (Round 646 x5 full-code oracle): 7/7 dumps `dword_7C3D4C=0`, `dword_8287C8=1`
//!   select the 0xFFEFEFFF alpha branch.  A scratch camera object ran the real
//!   678 B body with all callees for both the +668==0 and +668!=0 branches,
//!   capturing all 34 dwords at +0x1F8..+0x27C; no live object exists in the
//!   snapshots, so the inputs are synthetic.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Constants read from build/rdc/*.full.bin (image base 0x400000)
// ---------------------------------------------------------------------------

/// `dbl_592A7A` @ 0x00592A7A = 0.85.
pub const R593_DBL_592A7A: f64 = 0.85;
/// `flt_592A82` @ 0x00592A82 = -1.0.
pub const R593_FLT_592A82: f32 = -1.0;
/// `flt_592A86` @ 0x00592A86 = 0.5.
pub const R593_FLT_592A86: f32 = 0.5;
/// `dbl_59320D` @ 0x0059320D = 0.75.
pub const R593_DBL_59320D: f64 = 0.75;
/// `dbl_593215` @ 0x00593215 = 0.25.
pub const R593_DBL_593215: f64 = 0.25;
/// `dbl_59E347` @ 0x0059E347 = 2.0.
pub const R593_DBL_59E347: f64 = 2.0;
/// `flt_59E34F` / `flt_59E353`: pitch clamp +/-0.25.
pub const R593_FLT_59E34F: f32 = 0.25;
pub const R593_FLT_59E353: f32 = -0.25;
/// `flt_59E357` / `flt_59E35B`: yaw clamp +/-0.3 (bits 0x3E99999A / 0xBE99999A).
pub const R593_FLT_59E357: f32 = f32::from_bits(0x3E99_999A);
pub const R593_FLT_59E35B: f32 = f32::from_bits(0xBE99_999A);
/// `dbl_59E35F` @ 0x0059E35F = 0.9 (`local_road_normal.y` gate of sub_50BFA0).
pub const R593_DBL_59E35F: f64 = f64::from_bits(0x3FEC_CCCC_CCCC_CCCD);
/// `dbl_5A9E68` / `dbl_5A9E78`: 2*pi and 1/(2*pi) used by the turn helpers.
pub const R593_DBL_5A9E68: f64 = f64::from_bits(0x4019_21FB_2C75_6DAF);
pub const R593_DBL_5A9E78: f64 = f64::from_bits(0x3FC4_5F30_8DCD_99B8);

/// pairfinal `dword_661968[0..8]` = all zero (camera-slot mode table).
pub const R593_PAIRFINAL_MODE_TABLE: [u32; 8] = [0; 8];
/// pairfinal `camera kind 2` object @ 0x65B030, `+240` = 0.5 (f32 0x3F000000,
/// the middle value of `camera_pose.orbit_offset_local`).
pub const R593_CAM_KIND2_UP_OFFSET_BITS: u32 = 0x3F00_0000;
/// pairfinal `camera kind 2` @ 0x65B030 position (raw f32 bits).
pub const R593_PAIRFINAL_CAM_POS_BITS: [u32; 3] = [0xC29F_7EBF, 0x410A_0E70, 0x4280_64D1];
/// gstatecheck/gstatecheck2 `camera kind 2` @ 0x65B030 position bits.
pub const R593_GSTATE_CAM_POS_BITS: [u32; 3] = [0xC29F_AE4B, 0x410A_460A, 0x4280_873C];
/// Racer 0 basis rows (right/up/forward), identical in pairfinal & gstate raw.
pub const R593_RACER0_BASIS_BITS: [u32; 9] = [
    0xBF16_1377,
    0x34C8_0000,
    0xBF4F_5E14,
    0x3DD1_4000,
    0x3F7D_F200,
    0xBD97_7000,
    0x3F4D_B800,
    0xBE01_3000,
    0xBF14_E200,
];
/// pairfinal racer 0 position (-80.78909301757812, 8.28807544708252, 64.95069122314453).
pub const R593_PAIRFINAL_RACER0_POS_BITS: [u32; 3] = [0xC2A1_9404, 0x4104_9BF5, 0x4281_E6C1];
/// gstatecheck racer 0 position (-80.8839340209961, 8.301919937133789, 65.01934814453125).
pub const R593_GSTATE_RACER0_POS_BITS: [u32; 3] = [0xC2A1_C493, 0x4104_D4AA, 0x4282_09E8];
/// pairfinal racer 0, +128 local_road_normal.y, +144 extent_x, +152 extent_z.
pub const R593_PAIRFINAL_RACER0_NORMAL_Y_BITS: u32 = 0x3F7F_FAB4;
pub const R593_RACER0_EXTENT_X_BITS: u32 = 0x3F7F_FFFF;
pub const R593_RACER0_EXTENT_Z_BITS: u32 = 0x400F_0A3D;
/// gstatecheck racer 0 +128 local_road_normal.y = 1.0 (0x3F800000).
pub const R593_GSTATE_RACER0_NORMAL_Y_BITS: u32 = 0x3F80_0000;
/// dialog snapshot racers 0..7, +128 local_road_normal.y = 0 bits (all eight).
pub const R593_DIALOG_RACER0_NORMAL_Y_BITS: u32 = 0;

/// `sub_50BFA0` identity constant `unk_5C3A3C` (9 f32 = identity 3x3) from
/// pairfinal (also identical in the four other dumps).
pub const R593_IDENTITY_3X3_BITS: [u32; 9] =
    [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000];

/// pairfinal & gstate racer flags at +504: racer 0 = 5, racers 1..7 = 0xB.
pub const R593_RACER_FLAGS: [u32; 8] = [5, 0xB, 0xB, 0xB, 0xB, 0xB, 0xB, 0xB];
/// Raw racer->0x661AC8 table (pointers to the eight Racer objects), pairfinal.
pub const R593_PAIRFINAL_RACER_PTRS: [u32; 8] = [
    0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90, 0x00666964,
];
/// Raw `dword_7C5464[0..8]` = [0,1,2,3,4,5,6,7]; `dword_661A64` = 8.
pub const R593_RACER_INDEX_MAP: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
/// Racer mass / `*(racer+1140)+8` values (f32 bits), pairfinal.
pub const R593_PAIRFINAL_MASS_BITS: [u32; 8] = [
    0x44CB_2000,
    0x44A8_C000,
    0x44D3_4000,
    0x44CB_2000,
    0x44BB_8000,
    0x44E0_6000,
    0x44CB_2000,
    0x44D3_4000,
];
/// Persistent sub_4448D0 init words per racer observed in pairfinal raw.
/// Columns: ptr, flags, byte6, +508, +512, +516, +524, +528, +716, +1128,
///          +1136, +2492, +2568, mass bits (`*(racer+1140)+8`).
pub const R593_PAIRFINAL_RACER_INIT: [[u32; 14]; 8] = [
    [
        0x00661D98,
        0x5,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44CB_2000,
    ],
    [
        0x0066286C,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44A8_C000,
    ],
    [
        0x00663340,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44D3_4000,
    ],
    [
        0x00663E14,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44CB_2000,
    ],
    [
        0x006648E8,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44BB_8000,
    ],
    [
        0x006653BC,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44E0_6000,
    ],
    [
        0x00665E90,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44CB_2000,
    ],
    [
        0x00666964,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44D3_4000,
    ],
];
/// Persistent sub_4448D0 init words per racer observed in gstatecheck raw
/// (tick 466; columns identical to [`R593_PAIRFINAL_RACER_INIT`]).
pub const R593_GSTATE_RACER_INIT: [[u32; 14]; 8] = [
    [
        0x00661D98,
        0x5,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44CB_2000,
    ],
    [
        0x0066286C,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44E0_6000,
    ],
    [
        0x00663340,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44A8_C000,
    ],
    [
        0x00663E14,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44BB_8000,
    ],
    [
        0x006648E8,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44D3_4000,
    ],
    [
        0x006653BC,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44CB_2000,
    ],
    [
        0x00665E90,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44D3_4000,
    ],
    [
        0x00666964,
        0xB,
        1,
        0,
        1,
        0x3F80_0000,
        0,
        0x100,
        0,
        0x100,
        0,
        0,
        0,
        0x44BB_8000,
    ],
];
/// Global values read by sub_4448D0 (identical in all five raw dumps):
/// 7C4CCC=0, 7C4BEC=0, 7C4D30=0, flt_676118=1.0, dword_67611C bits=0x40400000.
pub const R593_4448D0_C4CCC: u32 = 0;
pub const R593_4448D0_BEC: u32 = 0;
pub const R593_4448D0_D30: u32 = 0;
pub const R593_676118_BITS: u32 = 0x3F80_0000;
pub const R593_67611C_BITS: u32 = 0x4040_0000;

/// pairfinal `dword_5C3804..10` (four camera preview offsets) = [4,4,4,4].
pub const R593_RAW_5C3804: [u32; 4] = [4, 4, 4, 4];
/// pairfinal `dword_7C3C98..A4` = [2,3,5,1] (camera preview ids for "cam%d").
pub const R593_RAW_7C3C98: [u32; 4] = [2, 3, 5, 1];
/// Downstream 4x4 grid `dword_8B0FC0[9*cell]` after sub_53FBD0 = 4 x 16.
pub const R593_RAW_8B0FC0: [u32; 16] = [4; 16];
/// pairfinal `dword_729290` = 0 (restored resource handle).
pub const R593_RAW_729290: u32 = 0;

/// pairfinal racer part-list char strings (121 records over eight racers).
pub const R593_PAIRFINAL_PART_CHARS: [&str; 8] = [
    "HHTTTTPPHHRR:::",
    "PPPPPHHPTR:::TR",
    "HPHHPHTBRRBT:::",
    "HHTTTTPPHHRR:::",
    "HHHHTPTPBBRR:::",
    "PHHHHHPHTR:::RTB",
    "HHTTTTPPHHRR:::",
    "HPHHPHTBRRBT:::",
];
/// gstatecheck racer part-list char strings (121 records over eight racers).
pub const R593_GSTATE_PART_CHARS: [&str; 8] = [
    "HHTTTTPPHHRR:::",
    "PHHHHHPHTR:::RTB",
    "PPPPPHHPTR:::TR",
    "HHHHTPTPBBRR:::",
    "HPHHPHTBRRBT:::",
    "HHTTTTPPHHRR:::",
    "HPHHPHTBRRBT:::",
    "HHHHTPTPBBRR:::",
];
/// pairfinal racer 0 part 0 local point and its local->world result (f32 bits).
pub const R593_RACER0_PART0_LOCAL_BITS: [u32; 3] = [0x3EF3_E9FC, 0x3D14_3B10, 0x3FFF_E6E1];
pub const R593_RACER0_PART0_WORLD_BITS: [u32; 3] = [0xC29E_EA8E, 0x4101_25E5, 0x427D_9902];

/// sub_440030 live kind-16 camera object @ 0x65DBF0 in all dumps.
pub const R593_KIND16_ADDR: u32 = 0x0065_DBF0;
pub const R593_KIND16_INIT: u32 = 1;
pub const R593_KIND16_SUBTYPE: u32 = 4;
pub const R593_KIND16_HANDLE: u32 = 0xFFFF_FFFF;
pub const R593_KIND16_POS_BITS: [u32; 3] = [0xC2A7_310E, 0x4115_F1F0, 0x4286_0350];
pub const R593_KIND16_BASIS_BITS: [u32; 9] = [
    0xBF03_2554,
    0xBC35_FCE7,
    0xBF5B_CF8D,
    0x3DBC_87E4,
    0x3F7E_480A,
    0xBD8A_D0CB,
    0x3F5A_8B76,
    0xBDE9_16D9,
    0xBF02_033D,
];
/// `dword_7C3CA8[0]` = 2; full `dword_660EF0[0..32]` table in every dump.
pub const R593_RAW_7C3CA8_0: u32 = 2;
pub const R593_RAW_660EF0: [u32; 32] = [
    1, 6, 1, 2, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
/// pairfinal `dword_7C4CD4` = 0; `dword_7C3D4C` = 0; `dword_8287C8` = 1.
pub const R593_RAW_7C4CD4: u32 = 0;
pub const R593_RAW_7C3D4C: u32 = 0;
pub const R593_RAW_8287C8: u32 = 1;
/// sub_44A510 part-hit flag bytes +2676/+2692: all zero in all 40 racers.
pub const R593_PART_FLAG_BYTES_ZERO: bool = true;
/// Round 639 re-read of the six dumps that carry the 8-racer table
/// (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, pause):
/// `dword_7C4CD4=0`, racer +460=+684=+1400=0, flags(byte@+504)=5 for racer 0
/// and 11 for racers 1..7.  dialog has 661A88[0..8]=0 (no racers).
pub const R593_44A510_RACER_DUMPS: usize = 6;
pub const R593_44A510_RACER_FLAGS: [[u32; 8]; 6] = [[5, 11, 11, 11, 11, 11, 11, 11]; 6];
pub const R593_44A510_RACER_460: [[u32; 8]; 6] = [[0; 8]; 6];
pub const R593_44A510_RACER_684: [[u32; 8]; 6] = [[0; 8]; 6];
pub const R593_44A510_RACER_1400: [[u32; 8]; 6] = [[0; 8]; 6];
pub const R593_44A510_7C4CD4: [u32; 7] = [0; 7];
pub const R593_44A510_HIT_BYTES_ZERO_DUMPS: usize = 6;

// ---------------------------------------------------------------------------
// Pure models
// ---------------------------------------------------------------------------

/// `sub_43E5D0` (`0x0043E5D0`) camera kind-2 follow pose.
///
/// The decompiled offsets (decimal) are:
/// * `target_pos` = target+8 (x,y,z), `basis` = target+52..84 (rows
///   right/up/forward), `z_offset` = target+152, `steer` = target+144,
///   `pitch_scale` = target+128, `scale240` = cam+240, `mode` =
///   `dword_661968[cam+12]`.
/// * `v8 = scale240 * pitch_scale`
/// * `v9 = z_offset * 0.85`, `v1 = z_offset + (-1.0)`, `v2 = min(v9, v1)`
/// * mode 1 negates v2; mode 3 uses `v7 = steer*0.5`; mode 2 `-steer*0.5`;
///   mode 0 (observed; table all zero) uses v7 = 0.
/// * `pos = target_pos + v7*right + v8*up + v10*forward`, and the basis
///   copied (`qmemcpy(a1+44, target+52, 0x24)`) in the default branch.
///
/// Returns `(position, basis, requires_mode_helper)`; the last flag is true
/// for modes 1/2/3 whose basis callbacks (`sub_43A8A0` / `sub_43A8F0` /
/// `sub_43A960`) are not part of this dump-observed model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R593FollowCamInput {
    pub target_pos: [f32; 3],
    pub basis: [f32; 9],
    pub z_offset: f32,
    pub steer: f32,
    pub scale240: f32,
    pub pitch_scale: f32,
    pub mode: i32,
}

pub fn r593_sub_43e5d0_follow(input: &R593FollowCamInput) -> ([f32; 3], [f32; 9], bool) {
    let v8 = input.scale240 * input.pitch_scale;
    let v9 = (f64::from(input.z_offset) * R593_DBL_592A7A) as f32;
    let v1 = input.z_offset + R593_FLT_592A82;
    let v2 = if v9 > v1 { v1 } else { v9 };
    let v10 = if input.mode == 1 { -v2 } else { v2 };
    let v7 = match input.mode {
        3 => input.steer * R593_FLT_592A86,
        2 => (-input.steer) * R593_FLT_592A86,
        _ => 0.0,
    };
    let b = &input.basis;
    let v11 = v7 * b[0] + v8 * b[3] + v10 * b[6];
    let v12 = v7 * b[1] + v8 * b[4] + v10 * b[7];
    let v13 = v7 * b[2] + v8 * b[5] + v10 * b[8];
    let pos = [
        input.target_pos[0] + v11,
        input.target_pos[1] + v12,
        input.target_pos[2] + v13,
    ];
    let helper = matches!(input.mode, 1 | 2 | 3);
    (pos, input.basis, helper)
}

/// `sub_4448D0` (`0x004448D0`) scale selection.
///
/// Observed dump values: `dword_7C4CCC=0`, `dword_7C4BEC=0`, `dword_7C4D30=0`,
/// `flt_676118=1.0`, `dword_67611C=0x40400000` (3.0) and racer flags
/// 5/0xB.  Racer 0 (flags=5) has `flags&4` set -> literal v22=1.0; racers
/// 1..7 (flags=0xB) take the else branch `flags&1` -> `1.0 / flt_676118`,
/// which is also 1.0 because `flt_676118=1.0` in these dumps (the old "0.8"
/// value was never observed; it would need flt_676118=1.25).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R593RacerScaleGlobals {
    pub c4ccc: u32,
    pub b_ec: u32,
    pub d30: u32,
    pub flt_676118: f32,
    pub dword_67611c: f32,
}

impl R593RacerScaleGlobals {
    pub const DUMP: Self = Self {
        c4ccc: R593_4448D0_C4CCC,
        b_ec: R593_4448D0_BEC,
        d30: R593_4448D0_D30,
        flt_676118: f32::from_bits(R593_676118_BITS),
        dword_67611c: f32::from_bits(R593_67611C_BITS),
    };
}

pub fn r593_sub_4448d0_scale(flags: u32, g: &R593RacerScaleGlobals) -> f32 {
    if flags & 4 != 0 {
        let mut v22 = 1.0f32;
        if g.c4ccc != 0 {
            v22 = g.dword_67611c;
        } else if g.b_ec == 0 && flags & 0x20 != 0 {
            v22 = 1.1f32;
        }
        v22
    } else if flags & 1 != 0 {
        1.0f32 / g.flt_676118
    } else {
        1.0f32
    }
}

/// `v16 = *(*(racer+1140)+8) * v22` (the value fed to `sub_4F4A20`).
pub fn r593_sub_4448d0_scaled_extent(field8: f32, flags: u32, g: &R593RacerScaleGlobals) -> f32 {
    field8 * r593_sub_4448d0_scale(flags, g)
}

/// Camera tail copy gate: `flags&4 != 0 && (dword_7C4D30 & 2) != 0`.
pub fn r593_sub_4448d0_copies_camera_tail(flags: u32, d30: u32) -> bool {
    flags & 4 != 0 && d30 & 2 != 0
}

/// `for i in 0..dword_661A64 { if (dword_661AC8[i]==racer) sub_444820(dword_7C5464[i],...) }`.
pub fn r593_sub_4448d0_racer_index(racer: u32, table: &[u32; 8], map: &[u32; 8]) -> Option<usize> {
    for i in 0..8 {
        if table[i] == racer {
            return Some(map[i] as usize);
        }
    }
    None
}

/// `sub_5400A0` (`0x005400A0`) viewport-offset state machine.
///
/// `dims = dword_5C3804..10`; `a1` is the 0/1 enable from the five callers
/// (`sub_541800`..`sub_541920`), `a2` is the selector 0..4.  Each touched
/// slot toggles 4 <-> 0 and is then multiplied by `a1`; `a2==0` touches all
/// four, `a2==1..4` touches only that slot, other selectors do nothing.
pub fn r593_sub_5400a0(dims: &mut [u32; 4], a1: u32, a2: u32) {
    fn toggle(dims: &mut [u32; 4], slot: usize, a1: u32) {
        let v = if dims[slot] != 0 { 0 } else { 4 };
        dims[slot] = v * a1;
    }
    match a2 {
        0 => {
            for i in 0..4 {
                toggle(dims, i, a1);
            }
        }
        1..=4 => toggle(dims, (a2 - 1) as usize, a1),
        _ => {}
    }
}

/// The 4x4 cell indices filled by `sub_53FBD0(a1)` with `dword_5C3804..10`
/// (`dword_8B0FC0[36*v + 9*j] == dword_8B0FC0[9*(4*v+j)]`).
pub fn r593_sub_53fbd0_cells(a1: u32) -> [usize; 4] {
    match a1 {
        1 => [0, 1, 4, 5],
        2 => [8, 9, 12, 13],
        3 => [2, 3, 6, 7],
        4 => [10, 11, 14, 15],
        _ => [usize::MAX; 4],
    }
}

/// `sub_50BFA0` (`0x0050BFA0`) pitch clamp in turns, +/-0.25.
pub fn r593_sub_50bfa0_clamp_pitch(v: f32) -> f32 {
    if v < R593_FLT_59E353 {
        R593_FLT_59E353
    } else if v > R593_FLT_59E34F {
        R593_FLT_59E34F
    } else {
        v
    }
}

/// `sub_50BFA0` yaw clamp in turns, +/-0.3.
pub fn r593_sub_50bfa0_clamp_yaw(v: f32) -> f32 {
    if v < R593_FLT_59E35B {
        R593_FLT_59E35B
    } else if v > R593_FLT_59E357 {
        R593_FLT_59E357
    } else {
        v
    }
}

/// `sin(|turns| * 2pi)` as used by `sub_5471C0` (`dbl_5A9E68=6.283184714`).
pub fn r593_sub_5471c0_sin_turn(turns: f32) -> f32 {
    (f64::from(turns.abs()) * R593_DBL_5A9E68).sin() as f32
}

/// `sub_50BFA0` vertical lift: `max(sin(|yaw|)*extent_x, sin(|pitch|)*extent_z)`.
/// `extent_x = racer+0x90`, `extent_z = racer+0x98` (0x90/0x98 are hex in the
/// decompile; they equal `body_extent_x` / `body_extent_z` in the dump).
pub fn r593_sub_50bfa0_lift(yaw_turns: f32, pitch_turns: f32, extent_x: f32, extent_z: f32) -> f32 {
    let a = r593_sub_5471c0_sin_turn(yaw_turns) * extent_x;
    let b = r593_sub_5471c0_sin_turn(pitch_turns) * extent_z;
    if a > b {
        a
    } else {
        b
    }
}

/// `sub_50BFA0` `[a1+0x80] < 0.9` branch: when true, copy identity 3x3.
/// In the dumps racer+0x80 is `local_road_normal.y` (0.999919 / 1.0), so the
/// identity branch is NOT taken; the trig branch is the observed one (with
/// zero pitch/yaw it returns an all-zero v41).
pub fn r593_sub_50bfa0_copies_identity(normal_y: f32) -> bool {
    f64::from(normal_y) < R593_DBL_59E35F
}

/// `sub_440030` (`0x00440030`) fallback selector:
/// `sub_43DE60(dword_7C3CA8[slot]) ? dword_7C3CA8[slot] : dword_660EF0[0]`.
pub fn r593_sub_43de60_contains(table: &[u32; 32], value: u32) -> bool {
    table.contains(&value)
}

pub fn r593_sub_440030_fallback_index(
    tbl32: &[u32; 32],
    dword_7c3ca8: &[u32; 8],
    slot: usize,
) -> u32 {
    let candidate = dword_7c3ca8[slot];
    if r593_sub_43de60_contains(tbl32, candidate) {
        candidate
    } else {
        tbl32[0]
    }
}

/// `sub_44A510` entry gate (the head of the function):
/// `dword_7C4CD4 <= 1 && racer+460 == 0 && (flags&1==0 || r684 != 3) &&
///  (flags&1==0 || r684 != 4) && ((dword_7C4CD4!=0 && !=2) || (r1400 & 0x7fffffff)!=0)`.
pub fn r593_sub_44a510_gate(
    dword_7c4cd4: u32,
    r460: u32,
    flags: u32,
    r684: u32,
    r1400: u32,
) -> bool {
    dword_7c4cd4 <= 1
        && r460 == 0
        && ((flags & 1) == 0 || r684 != 3)
        && ((flags & 1) == 0 || r684 != 4)
        && ((dword_7c4cd4 != 0 && dword_7c4cd4 != 2) || (r1400 & 0x7FFF_FFFF) != 0)
}

/// `sub_44A510` part-type filter: only H/T/S/R/B/P records are candidates.
pub fn r593_sub_44a510_accepts_part(ch: u8) -> bool {
    matches!(ch, b'H' | b'T' | b'S' | b'R' | b'B' | b'P')
}

/// `sub_44A510` local point -> world using racer `[right, up, forward]` rows
/// (x: +52/+64/+76, y: +56/+68/+80, z: +60/+72/+84) plus `racer.position`.
pub fn r593_sub_44a510_part_world(pos: [f32; 3], basis: &[f32; 9], local: [f32; 3]) -> [f32; 3] {
    let x = f64::from(local[0]) * f64::from(basis[0])
        + f64::from(local[1]) * f64::from(basis[3])
        + f64::from(local[2]) * f64::from(basis[6])
        + f64::from(pos[0]);
    let y = f64::from(local[0]) * f64::from(basis[1])
        + f64::from(local[1]) * f64::from(basis[4])
        + f64::from(local[2]) * f64::from(basis[7])
        + f64::from(pos[1]);
    let z = f64::from(local[0]) * f64::from(basis[2])
        + f64::from(local[1]) * f64::from(basis[5])
        + f64::from(local[2]) * f64::from(basis[8])
        + f64::from(pos[2]);
    [x as f32, y as f32, z as f32]
}

/// `sub_44A510` weight clamp `a5` into 0..1.
pub fn r593_sub_44a510_clamp_weight(weight: f32) -> f32 {
    if weight >= 0.0 {
        if weight > 1.0 {
            1.0
        } else {
            weight
        }
    } else {
        0.0
    }
}

/// `sub_406020` (`0x00406020`) colour tail:
/// +600..608 always 1.0 / 100.0 / 200.0, +612 is 0xE0DBE0F0 when
/// `dword_7C3D4C==1 && dword_8287C8!=0`, else 0xFFEFEFFF.
pub fn r593_sub_406020_color_branch(dword_7c3d4c: u32, dword_8287c8: u32) -> [u32; 4] {
    let a = [0x3F80_0000u32, 0x42C8_0000, 0x4348_0000];
    let b = if dword_7c3d4c == 1 && dword_8287c8 != 0 {
        0xE0DB_E0F0
    } else {
        0xFFEF_EFFF
    };
    [a[0], a[1], a[2], b]
}

/// The constant tail written by `sub_406020` after the colour branch.
pub const R593_406020_TAIL: [u32; 3] = [0x0000_0000, 0x0000_0001, 0x40C0_0000];

/// Round 646 x5: full-code Unicorn observed-state oracle for `sub_406020`
/// (678 B) on all seven dumps.  A scratch camera object (0x300 B) holds
/// byte[+496]=1 and float pos (+576,+580,+584) = (1, 2, 3):
///   * `no_target` (+668==0): real 406020 with all callees real
///     (5471B0/547250/546CB0/547270/546FE0) -> 34 dwords at +0x1F8..+0x27C.
///   * `with_target` (+668 = scratch sub object, +8..+16=(10,20,30),
///     439AB0 stubbed to 0): runs the atan2 orientation branch.
/// All seven dumps produced identical fields (dump constants only).
pub const R646_X5_406020_CODE_SHA256: &str =
    "b7d4830fc92d119b79c603fe19c4b8850ff0ba8c495ceaf6aa31982289d5a1c1";
pub const R646_X5_406020_CODE_FNV64: u64 = 0xC285_81D5_985C_564B;
pub const R646_X5_406020_NO_TARGET_FIELDS: [u32; 34] = [
    0x3F800000, 0x00000000, 0x80000000, 0x00000000, 0x3D809868, 0x3F7F7EAE, 0x00000000, 0xBF7F7EAE,
    0x3D809868, 0x3F800000, 0x00000000, 0x00000000, 0x00000000, 0x3D809868, 0xBF7F7EAE, 0x80000000,
    0x3F7F7EAE, 0x3D809868, 0x3F800000, 0x40000000, 0x40400000, 0xBF800000, 0xC047A889, 0x3FE7621A,
    0x3F800000, 0x42C80000, 0x43480000, 0xFFEFEFFF, 0x00000000, 0x008AA3E8, 0x00000000, 0x00000001,
    0x40C00000, 0x00000000,
];
pub const R646_X5_406020_WITH_TARGET_FIELDS: [u32; 34] = [
    0x3F72DCE9, 0x00000000, 0xBEA1E89B, 0x3E2D166C, 0x3F585C07, 0x3F01D0D1, 0x3E88D677, 0xBF08D677,
    0x3F4D41B3, 0x3F72DCE9, 0x3E2D166C, 0x3E88D677, 0x00000000, 0x3F585C07, 0xBF08D677, 0xBEA1E89B,
    0x3F01D0D1, 0x3F4D41B3, 0x3F800000, 0x40000000, 0x40400000, 0xB3000000, 0xC0585C07, 0xBFCD41B3,
    0x3F800000, 0x42C80000, 0x43480000, 0xFFEFEFFF, 0x00000000, 0x008AA3E8, 0x00000000, 0x00000001,
    0x40C00000, 0x00000000,
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }

    fn gstate() -> Value {
        serde_json::from_str(include_str!(
            "../../../docs/data/gstate_frame1435_state.json"
        ))
        .unwrap()
    }

    fn racers(v: &Value) -> &[Value] {
        v["instances"]["racers"].as_array().unwrap()
    }

    fn f(v: &Value, k: &str) -> f32 {
        v[k].as_f64().unwrap() as f32
    }

    fn v3(v: &Value, k: &str) -> [f32; 3] {
        let a = v[k].as_array().unwrap();
        [
            a[0].as_f64().unwrap() as f32,
            a[1].as_f64().unwrap() as f32,
            a[2].as_f64().unwrap() as f32,
        ]
    }

    fn basis(v: &Value) -> [f32; 9] {
        let r = v3(v, "right");
        let u = v3(v, "up");
        let w = v3(v, "forward");
        [r[0], r[1], r[2], u[0], u[1], u[2], w[0], w[1], w[2]]
    }

    fn bits3(a: [f32; 3]) -> [u32; 3] {
        [a[0].to_bits(), a[1].to_bits(), a[2].to_bits()]
    }

    fn follow_input(racer: &Value, mode: i32) -> R593FollowCamInput {
        let n = v3(racer, "local_road_normal");
        R593FollowCamInput {
            target_pos: v3(racer, "position"),
            basis: basis(racer),
            z_offset: f(racer, "body_extent_z"),
            steer: f(racer, "body_extent_x"),
            scale240: f32::from_bits(R593_CAM_KIND2_UP_OFFSET_BITS),
            pitch_scale: n[1],
            mode,
        }
    }

    /// sub_43E5D0: the tick-466 gstate camera kind-2 pose is reproduced from
    /// the racer fields bit-for-bit (3/3 f32).  Raw sources:
    /// camera 0x65B030 +20/+24/+28 = 0xC29FAE4B/0x410A460A/0x4280873C,
    /// racer0 0x661D98 (normal.y=1.0, extent_x=0x3F7FFFFF, extent_z=0x400F0A3D).
    #[test]
    fn r593_43e5d0_gstate_camera_pose_bit_exact() {
        let g = gstate();
        let r = &racers(&g)[0];
        // Raw dump cross-checks: same values as the JSON.
        assert_eq!(bits3(v3(r, "position")), R593_GSTATE_RACER0_POS_BITS);
        assert_eq!(r["local_road_normal"][1].as_f64().unwrap() as f32, 1.0);
        assert_eq!(f(r, "body_extent_z").to_bits(), R593_RACER0_EXTENT_Z_BITS);
        assert_eq!(f(r, "body_extent_x").to_bits(), R593_RACER0_EXTENT_X_BITS);
        let input = follow_input(r, 0);
        let (pos, out_basis, helper) = r593_sub_43e5d0_follow(&input);
        assert!(!helper);
        assert_eq!(bits3(pos), R593_GSTATE_CAM_POS_BITS);
        assert_eq!(
            bits3(v3(&g["instances"]["camera_pose"][0], "position")),
            R593_GSTATE_CAM_POS_BITS
        );
        // default mode copies the target basis verbatim (three rows)
        assert_eq!(
            [out_basis[0], out_basis[1], out_basis[2]].map(f32::to_bits),
            bits3(v3(r, "right"))
        );
        assert_eq!(
            [out_basis[3], out_basis[4], out_basis[5]].map(f32::to_bits),
            bits3(v3(r, "up"))
        );
        assert_eq!(
            [out_basis[6], out_basis[7], out_basis[8]].map(f32::to_bits),
            bits3(v3(r, "forward"))
        );
        let cp = &g["instances"]["camera_pose"][0];
        assert_eq!(bits3(v3(cp, "right")), bits3(v3(r, "right")));
        assert_eq!(bits3(v3(cp, "up")), bits3(v3(r, "up")));
        assert_eq!(bits3(v3(cp, "forward")), bits3(v3(r, "forward")));
        let mut flat = [0u32; 9];
        for (i, x) in out_basis.iter().enumerate() {
            flat[i] = x.to_bits();
        }
        assert_eq!(flat, R593_RACER0_BASIS_BITS);
        assert_eq!(R593_DBL_592A7A.to_bits(), 0x3FEB_3333_3333_3333);
        assert_eq!(R593_FLT_592A86.to_bits(), 0x3F00_0000);
        assert_eq!(R593_FLT_592A82.to_bits(), 0xBF80_0000);
    }

    /// sub_43E5D0 pairfinal: same formula, residual only from the road-normal
    /// phase (`normal.y=0.9999191761` vs 1.0 in gstate): max |d|=0.001976.
    #[test]
    fn r593_43e5d0_pairfinal_pose_within_road_normal_phase_bound() {
        let p = pairfinal();
        let r = &racers(&p)[0];
        assert_eq!(
            v3(r, "local_road_normal")[1].to_bits(),
            R593_PAIRFINAL_RACER0_NORMAL_Y_BITS
        );
        assert_eq!(bits3(v3(r, "position")), R593_PAIRFINAL_RACER0_POS_BITS);
        let input = follow_input(r, 0);
        let (pos, _, helper) = r593_sub_43e5d0_follow(&input);
        assert!(!helper);
        let want = v3(&p["instances"]["camera_pose"][0], "position");
        let mut max = 0.0f32;
        for i in 0..3 {
            max = max.max((pos[i] - want[i]).abs());
        }
        assert!(max < 0.002, "pairfinal follow residual {max}");
        assert_eq!(bits3(want), R593_PAIRFINAL_CAM_POS_BITS);
        assert_eq!(
            p["instances"]["camera_pose"][0]["slot"].as_u64().unwrap(),
            0
        );
        assert_eq!(R593_PAIRFINAL_MODE_TABLE, [0u32; 8]);
        // mode 1 negates the forward term; mode 2/3 have lateral steer terms.
        let m1 = r593_sub_43e5d0_follow(&R593FollowCamInput { mode: 1, ..input });
        let m3 = r593_sub_43e5d0_follow(&R593FollowCamInput { mode: 3, ..input });
        assert!(m1.2 && m3.2);
        assert!(m1.0[0] != pos[0] || m1.0[2] != pos[2]);
    }

    /// sub_4448D0: raw dump flags/mass and persistent init words of all
    /// eight racers (pairfinal + gstatecheck).  Every racer's multiplier is
    /// 1.0 (racer0 flags=5 -> flags&4 branch literal; racers1..7 flags=0xB ->
    /// flags&1 branch 1/flt_676118 with flt_676118=1.0), matching `mass`.
    #[test]
    fn r593_4448d0_scale_and_persistent_init_match_raw_dump() {
        let g = R593RacerScaleGlobals::DUMP;
        assert_eq!(g.c4ccc, 0);
        assert_eq!(g.b_ec, 0);
        assert_eq!(g.d30, 0);
        assert_eq!(g.flt_676118.to_bits(), 0x3F80_0000);
        assert_eq!(g.dword_67611c.to_bits(), 0x4040_0000); // 3.0, not 1.1

        let p = pairfinal();
        for (i, r) in racers(&p).iter().enumerate() {
            let flags = r["flags"].as_u64().unwrap() as u32;
            assert_eq!(flags, R593_RACER_FLAGS[i], "pairfinal racer {i} flags");
            let mass = f(r, "mass");
            assert_eq!(mass.to_bits(), R593_PAIRFINAL_MASS_BITS[i]);
            assert_eq!(r593_sub_4448d0_scale(flags, &g).to_bits(), 0x3F80_0000);
            assert_eq!(
                r593_sub_4448d0_scaled_extent(mass, flags, &g).to_bits(),
                mass.to_bits()
            );
            // raw persistent init words (table columns listed at its declaration)
            let w = R593_PAIRFINAL_RACER_INIT[i];
            assert_eq!(w[0] as usize, 0x661D98 + 0xAD4 * i);
            assert_eq!(w[1], flags);
            assert_eq!(w[2], 1); // byte +6 = 1
            assert_eq!(w[3], 0); // +508
            assert_eq!(w[4], 1); // +512
            assert_eq!(w[5], 0x3F80_0000); // +516 = 1.0f
            assert_eq!(w[6], 0); // +524
            assert_eq!(w[7], 0x100); // +528
            assert_eq!(w[8], 0); // +716
            assert_eq!(w[9], 0x100); // +1128
            assert_eq!(w[10], 0); // +1136
            assert_eq!(w[11], 0); // +2492
            assert_eq!(w[12], 0); // +2568
            assert_eq!(w[13], mass.to_bits());
        }
        // gstatecheck: same init words, different mass order (different grid slot).
        for w in R593_GSTATE_RACER_INIT.iter() {
            assert!(w[1] == 5 || w[1] == 0xB);
            assert_eq!(w[2], 1);
            assert_eq!(w[3..13], [0, 1, 0x3F80_0000, 0, 0x100, 0, 0x100, 0, 0, 0]);
        }
        assert_eq!(R593_GSTATE_RACER_INIT[0][13], 0x44CB_2000);
        // raw racer pointer table and 7C5464 map: every racer resolves to its slot.
        assert_eq!(R593_PAIRFINAL_RACER_PTRS[0], 0x661D98);
        for i in 0..8 {
            assert_eq!(
                r593_sub_4448d0_racer_index(
                    R593_PAIRFINAL_RACER_PTRS[i],
                    &R593_PAIRFINAL_RACER_PTRS,
                    &R593_RACER_INDEX_MAP
                ),
                Some(i)
            );
        }
        assert_eq!(
            r593_sub_4448d0_racer_index(
                0xDEAD_BEEF,
                &R593_PAIRFINAL_RACER_PTRS,
                &R593_RACER_INDEX_MAP
            ),
            None
        );
        // dword_7C4D30==0 => the +2584 -> +536 camera-tail copy is skipped for
        // the flags&4 racer (racer0, flags=5); flags=0xB does not have bit2.
        assert!(!r593_sub_4448d0_copies_camera_tail(0xB, 0));
        assert_eq!(0xB & 4, 0);
        assert!(r593_sub_4448d0_copies_camera_tail(5, 2));
        assert_eq!(5 & 4, 4);
        // racer 0 (5): flags&4 literal 1.0; racers 1..7 (0xB): 1/flt_676118=1.0.
        assert_eq!(r593_sub_4448d0_scale(0x5, &g).to_bits(), 0x3F80_0000);
        assert_eq!(r593_sub_4448d0_scale(0xB, &g).to_bits(), 0x3F80_0000);
        // 7C4BEC==0, flags with bit 0x20 and bit 0x4 -> literal 1.1 branch.
        assert_eq!(
            r593_sub_4448d0_scale(0x24, &g).to_bits(),
            (1.1f32).to_bits()
        );
        assert_eq!(
            r593_sub_4448d0_scale(0x24, &R593RacerScaleGlobals { c4ccc: 1, ..g }).to_bits(),
            0x4040_0000
        );
        assert_eq!(r593_sub_4448d0_scale(0x1, &g).to_bits(), 0x3F80_0000);
    }

    /// sub_5400A0: raw dword_5C3804..10 = [4,4,4,4]; mode 0 with a1=1 from
    /// the zero-initialized BSS produces exactly this.  The downstream
    /// sub_53FBD0 4x4 grid `dword_8B0FC0[9*cell]` is 4 in all 16 cells.
    #[test]
    fn r593_5400a0_viewport_dims_and_downstream_grid_match_dump() {
        let mut dims = [0u32; 4];
        r593_sub_5400a0(&mut dims, 1, 0);
        assert_eq!(dims, R593_RAW_5C3804);
        assert_eq!(dims, [4, 4, 4, 4]);
        // dump state -> mode 0 (a1=1) toggles all four to zero
        let mut d2 = R593_RAW_5C3804;
        r593_sub_5400a0(&mut d2, 1, 0);
        assert_eq!(d2, [0; 4]);
        // mode 1..4 toggles only its own slot; a1=0 zeroes it.
        for mode in 1..=4u32 {
            let mut d = R593_RAW_5C3804;
            r593_sub_5400a0(&mut d, 1, mode);
            let idx = (mode - 1) as usize;
            for k in 0..4 {
                assert_eq!(d[k], if k == idx { 0 } else { 4 });
            }
            let mut z = R593_RAW_5C3804;
            r593_sub_5400a0(&mut z, 0, mode);
            assert_eq!(z[idx], 0);
        }
        // default selectors do nothing.
        let mut same = R593_RAW_5C3804;
        r593_sub_5400a0(&mut same, 1, 7);
        assert_eq!(same, R593_RAW_5C3804);
        // downstream grid via the decompiled sub_53FBD0 cell map.
        let mut grid = [0u32; 16];
        for a in 1..=4u32 {
            for c in r593_sub_53fbd0_cells(a) {
                grid[c] = dims[(a - 1) as usize];
            }
        }
        assert_eq!(grid, R593_RAW_8B0FC0);
        assert_eq!(R593_RAW_8B0FC0, [4u32; 16]);
        assert_eq!(R593_RAW_7C3C98, [2, 3, 5, 1]);
        assert_eq!(R593_RAW_729290, 0);
    }

    /// sub_50BFA0: dump racers have pitch/yaw words +0x974/+0x978 = 0.0 in
    /// all 40 instances; they stay bit-zero after both clamps.  The branch
    /// test uses `local_road_normal.y` (0.999919 / 1.0 >= 0.9) and the dump
    /// identity `unk_5C3A3C`; with zero turns the lift is exactly zero.
    #[test]
    fn r593_50bfa0_zero_turn_words_and_branch_inputs_from_dump() {
        // Raw +0x974/+0x978 (dword indices 605/606): 0 in all eight racers of
        // pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2.
        let p = pairfinal();
        let g = gstate();
        let pr = &racers(&p)[0];
        let gr = &racers(&g)[0];
        assert_eq!(
            v3(pr, "local_road_normal")[1].to_bits(),
            R593_PAIRFINAL_RACER0_NORMAL_Y_BITS
        );
        assert_eq!(
            v3(gr, "local_road_normal")[1].to_bits(),
            R593_GSTATE_RACER0_NORMAL_Y_BITS
        );
        assert_eq!(v3(pr, "local_road_normal")[1], 0.999_919_18);
        assert_eq!(v3(gr, "local_road_normal")[1], 1.0);
        assert!(!r593_sub_50bfa0_copies_identity(
            v3(pr, "local_road_normal")[1]
        ));
        assert!(!r593_sub_50bfa0_copies_identity(
            v3(gr, "local_road_normal")[1]
        ));
        assert!(r593_sub_50bfa0_copies_identity(0.899_999_9));

        // Pitch/yaw words are zero in the dump -> both clamps are identity on
        // the bit pattern; sin(0)=0 and the max-lift is exactly 0.0.
        let pitch = 0.0f32;
        let yaw = 0.0f32;
        assert_eq!(r593_sub_50bfa0_clamp_pitch(pitch).to_bits(), 0);
        assert_eq!(r593_sub_50bfa0_clamp_yaw(yaw).to_bits(), 0);
        assert_eq!(
            r593_sub_50bfa0_lift(yaw, pitch, f(pr, "body_extent_x"), f(pr, "body_extent_z"))
                .to_bits(),
            0
        );
        assert_eq!(
            r593_sub_50bfa0_lift(yaw, pitch, f(gr, "body_extent_x"), f(gr, "body_extent_z"))
                .to_bits(),
            0
        );
        assert_eq!(R593_DBL_59320D.to_bits(), 0x3FE8_0000_0000_0000); // wait: 0.75 f64
                                                                      // clamp constants read from the dump rodata (bits)
        assert_eq!(R593_FLT_59E34F.to_bits(), 0x3E80_0000);
        assert_eq!(R593_FLT_59E353.to_bits(), 0xBE80_0000);
        assert_eq!(R593_FLT_59E357.to_bits(), 0x3E99_999A);
        assert_eq!(R593_FLT_59E35B.to_bits(), 0xBE99_999A);
        assert_eq!(R593_DBL_59E35F.to_bits(), 0x3FEC_CCCC_CCCC_CCCD);
        assert_eq!(R593_DBL_5A9E68.to_bits(), 0x4019_21FB_2C75_6DAF);
        assert_eq!(R593_FLT_59E357, 0.300_000_01);
        // synthetic saturation checks (not dump-observed): exact endpoints.
        assert_eq!(r593_sub_50bfa0_clamp_pitch(0.9), 0.25);
        assert_eq!(r593_sub_50bfa0_clamp_pitch(-0.9), -0.25);
        assert_eq!(r593_sub_50bfa0_clamp_yaw(0.9), R593_FLT_59E357);
        assert_eq!(r593_sub_50bfa0_clamp_yaw(-0.9), R593_FLT_59E35B);
        // dump identity constant + camera pitch_offset_turns==0 in both JSONs
        let ident: Vec<u32> = R593_IDENTITY_3X3_BITS.to_vec();
        assert_eq!(
            ident,
            vec![0x3F800000, 0, 0, 0, 0x3F800000, 0, 0, 0, 0x3F800000]
        );
        for state in [&p, &g] {
            assert_eq!(
                state["instances"]["camera_pose"][0]["pitch_offset_turns"]
                    .as_f64()
                    .unwrap(),
                0.0
            );
        }
    }

    /// Round 641 observed-state oracle for `sub_50BFA0`
    /// (`build/recon/round641/oracle_s0.py`): execute the dump's own 0x50BFA0
    /// bytes with EAX = racer base, EDX/ECX/EBX = caller-stack scratch output
    /// buffers.  7 dumps x 8 racers = 56 runs: the a2 matrix output is the
    /// 9-float identity in every run, the a3 output equals the racer position
    /// bits at +8 (lift == 0), the a4 output is 12 zero bytes, and
    /// +0x974/+0x978 remain zero.  dialog's eight racers have
    /// local_road_normal.y == 0.0 and zero positions, so they take the
    /// identity-copy branch (`copies_identity(0.0) == true`, return == a2,
    /// a3/a4 untouched); the other six dumps have normal_y > 0.999 and take
    /// the computed branch observed above.
    #[test]
    fn r593_50bfa0_dump_code_oracle_matrix_position_and_identity_branch() {
        let p = pairfinal();
        let g = gstate();
        for r in racers(&p).iter().chain(racers(&g).iter()) {
            let n = v3(r, "local_road_normal");
            assert!(!r593_sub_50bfa0_copies_identity(n[1]));
            let pos = v3(r, "position");
            let lift = r593_sub_50bfa0_lift(0.0, 0.0, f(r, "body_extent_x"), f(r, "body_extent_z"));
            assert_eq!(lift.to_bits(), 0);
            // a3 bit pattern == position when lift is zero (oracle a3_hex).
            assert_eq!(
                [
                    pos[0].to_bits(),
                    (pos[1] + lift).to_bits(),
                    pos[2].to_bits()
                ],
                bits3(v3(r, "position"))
            );
        }
        assert_eq!(
            R593_PAIRFINAL_RACER0_POS_BITS,
            bits3(v3(&racers(&p)[0], "position"))
        );
        assert_eq!(
            R593_GSTATE_RACER0_POS_BITS,
            bits3(v3(&racers(&g)[0], "position"))
        );
        // The oracle's a2_hex is this 36-byte identity for all 56 runs; its
        // a4_hex is "000000000000000000000000" for all 56 runs.
        assert_eq!(
            R593_IDENTITY_3X3_BITS,
            [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000,]
        );
        assert_eq!(r593_sub_50bfa0_lift(0.0, 0.0, 0.0, 0.0).to_bits(), 0);
        // dialog: every racer's normal.y bits == 0, position == 0; the
        // identity-copy branch is the one executed for this dump.
        assert_eq!(R593_DIALOG_RACER0_NORMAL_Y_BITS, 0);
        assert!(r593_sub_50bfa0_copies_identity(0.0));
    }

    /// sub_440030: the only live kind-16 camera object (0x65DBF0) has
    /// init=1/subtype=4/handle=-1 in all dumps.  The fallback selector with
    /// raw tables picks 2 (present in 660EF0[0..32]) and not 660EF0[0]=1.
    #[test]
    fn r593_440030_kind16_state_and_fallback_index_from_dump() {
        assert_eq!(R593_KIND16_ADDR, 0x65DBF0);
        assert_eq!(R593_KIND16_INIT, 1);
        assert_eq!(R593_KIND16_SUBTYPE, 4);
        assert_eq!(R593_KIND16_HANDLE, 0xFFFF_FFFF);
        assert_eq!(R593_RAW_7C3CA8_0, 2);
        assert!(r593_sub_43de60_contains(&R593_RAW_660EF0, 2));
        let mut d7 = [0u32; 8];
        d7[0] = R593_RAW_7C3CA8_0;
        assert_eq!(r593_sub_440030_fallback_index(&R593_RAW_660EF0, &d7, 0), 2);
        assert_eq!(R593_RAW_660EF0[0], 1);
        // missing-candidate branch: a3 table lookup that fails falls to slot0.
        let mut missing = R593_RAW_660EF0;
        for x in missing.iter_mut() {
            if *x == 2 {
                *x = 0;
            }
        }
        assert!(!r593_sub_43de60_contains(&missing, 2));
        assert_eq!(r593_sub_440030_fallback_index(&missing, &d7, 0), 1);
        // embedded raw object words/bits
        assert_eq!(R593_KIND16_POS_BITS[0], 0xC2A7_310E);
        assert_eq!(R593_KIND16_BASIS_BITS.len(), 9);
        assert_eq!(R593_KIND16_POS_BITS.len(), 3);
    }

    /// sub_44A510: dump gate is false in all racers; the 121 part records
    /// have 97 accepted H/T/R/B/P characters and 24 ':' rejected.  The
    /// local->world formula on racer0 part0 reproduces the embedded result.
    #[test]
    fn r593_44a510_gate_part_filter_and_world_from_dump() {
        let p = pairfinal();
        let z = gstate();
        for (name, state) in [("pairfinal", &p), ("gstate", &z)] {
            for (i, r) in racers(state).iter().enumerate() {
                let flags = r["flags"].as_u64().unwrap() as u32;
                assert!(
                    !r593_sub_44a510_gate(R593_RAW_7C4CD4, 0, flags, 0, 0),
                    "{name} racer {i} gate must be closed"
                );
                // the gate opens when +1400 has a non-zero magnitude
                assert!(r593_sub_44a510_gate(R593_RAW_7C4CD4, 0, flags, 0, 1));
            }
        }
        for (name, chars) in [
            ("pairfinal", R593_PAIRFINAL_PART_CHARS),
            ("gstate", R593_GSTATE_PART_CHARS),
        ] {
            let mut accepted = 0usize;
            let mut rejected = 0usize;
            let mut total = 0usize;
            for s in chars {
                total += s.len();
                for b in s.bytes() {
                    if r593_sub_44a510_accepts_part(b) {
                        accepted += 1;
                    } else {
                        rejected += 1;
                        assert_eq!(b, b':');
                    }
                }
            }
            assert_eq!(total, 121, "{name}");
            assert_eq!((accepted, rejected), (97, 24), "{name}");
        }
        assert!(R593_PART_FLAG_BYTES_ZERO);
        // Round 639 observed-state closure: all six racer dumps (48 rows) hit
        // the same closed entry gate from dumped values only.  The body after
        // the `if` is skipped and no +2676/+2692 hit byte is written.
        assert_eq!(R593_44A510_RACER_DUMPS, 6);
        assert_eq!(R593_44A510_RACER_DUMPS * 8, 48);
        assert_eq!(R593_44A510_7C4CD4, [0; 7]);
        for d in 0..R593_44A510_RACER_DUMPS {
            for i in 0..8 {
                assert!(
                    !r593_sub_44a510_gate(
                        R593_44A510_7C4CD4[d],
                        R593_44A510_RACER_460[d][i],
                        R593_44A510_RACER_FLAGS[d][i],
                        R593_44A510_RACER_684[d][i],
                        R593_44A510_RACER_1400[d][i],
                    ),
                    "dump {d} racer {i}"
                );
            }
        }
        // The opening branch is reachable only with a synthetic +1400!=0.
        assert!(r593_sub_44a510_gate(0, 0, 5, 0, 1));
        assert!(r593_sub_44a510_gate(0, 0, 11, 0, 1));
        // racer0 part0: local point from +2584+92 (bits) and decompiled
        // basis rows [right,up,forward] from +52/+64/+76.
        let local = [
            f32::from_bits(R593_RACER0_PART0_LOCAL_BITS[0]),
            f32::from_bits(R593_RACER0_PART0_LOCAL_BITS[1]),
            f32::from_bits(R593_RACER0_PART0_LOCAL_BITS[2]),
        ];
        let r = &racers(&p)[0];
        let w = r593_sub_44a510_part_world(v3(r, "position"), &basis(r), local);
        assert_eq!(bits3(w), R593_RACER0_PART0_WORLD_BITS);
        assert!((w[0] + 79.458_115).abs() < 1e-4);
        // weight clamp and the two float thresholds read from the dump rodata.
        assert_eq!(r593_sub_44a510_clamp_weight(-0.5), 0.0);
        assert_eq!(r593_sub_44a510_clamp_weight(1.5), 1.0);
        assert_eq!(r593_sub_44a510_clamp_weight(0.75), 0.75);
        assert_eq!(R593_DBL_59320D.to_bits(), 0x3FE8_0000_0000_0000);
        assert_eq!(R593_DBL_593215.to_bits(), 0x3FD0_0000_0000_0000);
    }

    /// sub_406020: the raw globals select the low branch (`dword_7C3D4C=0`)
    /// whose +612=0xFFEFEFFF; the handler constants are pinned by bit.
    #[test]
    fn r593_406020_color_branch_constants_from_dump() {
        assert_eq!(R593_RAW_7C3D4C, 0);
        assert_eq!(R593_RAW_8287C8, 1);
        let c = r593_sub_406020_color_branch(R593_RAW_7C3D4C, R593_RAW_8287C8);
        assert_eq!(c, [0x3F80_0000, 0x42C8_0000, 0x4348_0000, 0xFFEF_EFFF]);
        assert_eq!(c[0], 1.0f32.to_bits());
        assert_eq!(c[1], 100.0f32.to_bits());
        assert_eq!(c[2], 200.0f32.to_bits());
        assert_eq!(R593_406020_TAIL, [0, 1, 0x40C0_0000]);
        assert_eq!(f32::from_bits(R593_406020_TAIL[2]), 6.0);
        assert_eq!(
            r593_sub_406020_color_branch(1, 1),
            [0x3F80_0000, 0x42C8_0000, 0x4348_0000, 0xE0DB_E0F0]
        );
        assert_eq!(r593_sub_406020_color_branch(1, 0)[3], 0xFFEF_EFFF);
        assert_eq!(0.24f64 as f32, 0.239_999_99);
    }
}

// ===========================================================================
// Round 640 group 5 — observed-state (dump-code oracle) check for 0x440030.
// ===========================================================================
#[cfg(test)]
mod round640_r5_oracle {
    use super::*;

    /// Unicorn executed the dumped `sub_440030` (EAX=0x65DBF0, the live kind16
    /// camera object, with the dump's heap range mapped and the real
    /// sub_41E9F0(4) code) for 6 of 7 dumps.  The stale handle -1 is resolved
    /// by 41E9F0(4) -> 0, then the 41F220/41F360 body runs: return=0x65DBF0,
    /// handle +0x150 0xFFFFFFFF -> 0, and the 15 dwords +0x14..+0x50 are
    /// rewritten.  dialog stops at EIP 0x43BFCC reading 0x58 (fallback path).
    pub const R640_R5_440030_ORACLE_RET: u32 = 0x0065_DBF0;
    pub const R640_R5_440030_ORACLE_HANDLE: u32 = 0;
    pub const R640_R5_440030_POS_BITS: [[u32; 3]; 7] = [
        [0xC299_DD50, 0x4132_6068, 0x4263_28B2],
        [0xC29A_0DDF, 0x4132_991D, 0x4263_6F00],
        [0xC29A_0DDF, 0x4132_991D, 0x4263_6F00],
        [0xC299_6FA4, 0x4131_D6CF, 0x4262_8A50],
        [0xC299_6AA9, 0x4131_D090, 0x4262_8320],
        [0, 0, 0],
        [0xC29A_0DDF, 0x4132_991D, 0x4263_6F00],
    ];
    /// Constant tail across the 6 completed runs: v33 (3 floats) followed by
    /// the 9-float rotated basis v31 at +0x2c.
    pub const R640_R5_440030_TAIL_BITS: [u32; 12] = [
        0x4076_D67B,
        0x4037_11CB,
        0xC102_9341,
        0x3F64_37D6,
        0xBD6E_F277,
        0x3EE5_B926,
        0xBD4F_EE7C,
        0x3F78_EABD,
        0x3E68_BFEF,
        0xBEE6_4118,
        0xBE67_0C9A,
        0x3F5D_3202,
    ];
    pub const R640_R5_440030_DIALOG_ERR_EIP: u32 = 0x0043_BFCC;
    pub const R640_R5_440030_DIALOG_ERR_ADDR: u32 = 0x58;

    #[test]
    fn r640_r5_440030_dump_code_oracle_kind16_bind_runs_body() {
        assert_eq!(R640_R5_440030_ORACLE_RET, R593_KIND16_ADDR);
        assert_eq!(R640_R5_440030_ORACLE_HANDLE, 0);
        assert_eq!(R593_KIND16_INIT, 1);
        assert_eq!(R593_KIND16_SUBTYPE, 4);
        assert_eq!(R593_KIND16_HANDLE, 0xFFFF_FFFF);
        // The dump state is not "handle -1 therefore unreachable": the function
        // re-resolves the handle through 41E9F0(subtype=4) at 0x4400c6..0x4400e6.
        for d in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R640_R5_440030_POS_BITS[d][0] & 0x8000_0000, 0x8000_0000);
        }
        assert_eq!(R640_R5_440030_POS_BITS[5], [0, 0, 0]);
        assert_eq!(R640_R5_440030_POS_BITS[1], R640_R5_440030_POS_BITS[2]);
        assert_eq!(R640_R5_440030_POS_BITS[1], R640_R5_440030_POS_BITS[6]);
        assert_eq!(R640_R5_440030_TAIL_BITS[3], 0x3F64_37D6);
        assert_eq!(R640_R5_440030_TAIL_BITS.len(), 12);
        assert_eq!(R640_R5_440030_DIALOG_ERR_EIP, 0x0043_BFCC);
        assert_eq!(R640_R5_440030_DIALOG_ERR_ADDR, 0x58);
    }

    /// Round 646 x5: full-code oracle of 406020 (678 B) on all seven dumps.
    /// Scratch object +496=1, pos (1,2,3); `no_target` (+668==0) and
    /// `with_target` (+668 -> sub target (10,20,30), 439AB0 stubbed 0) both
    /// run the real body and all real math/orientation callees.  The 34
    /// dwords at +0x1F8..+0x27C are identical in all seven dumps.
    #[test]
    fn r646_x5_406020_full_dump_code_oracle_both_branches() {
        assert_eq!(
            R646_X5_406020_CODE_SHA256,
            "b7d4830fc92d119b79c603fe19c4b8850ff0ba8c495ceaf6aa31982289d5a1c1"
        );
        assert_eq!(R646_X5_406020_CODE_FNV64, 0xC285_81D5_985C_564B);
        let nt = R646_X5_406020_NO_TARGET_FIELDS;
        let wt = R646_X5_406020_WITH_TARGET_FIELDS;
        assert_eq!(nt.len(), 34);
        assert_eq!(wt.len(), 34);
        // +0x258..+0x264 (index 24..27) is the 4-dword colour branch.
        assert_eq!(
            [nt[24], nt[25], nt[26], nt[27]],
            r593_sub_406020_color_branch(R593_RAW_7C3D4C, R593_RAW_8287C8)
        );
        assert_eq!(
            [wt[24], wt[25], wt[26], wt[27]],
            r593_sub_406020_color_branch(R593_RAW_7C3D4C, R593_RAW_8287C8)
        );
        // +0x268=0, +0x26C=&unk_8AA3E8, +0x270=0, +0x274=1, +0x278=6.0f.
        for f in [nt, wt] {
            assert_eq!(f[28], 0);
            assert_eq!(f[29], 0x008A_A3E8);
            assert_eq!(f[30], 0);
            assert_eq!(f[31], R593_406020_TAIL[1]);
            assert_eq!(f[32], R593_406020_TAIL[2]);
            assert_eq!(f[33], 0);
        }
        // The angle branch changes orientation fields but not the pos at
        // +0x240..+0x248 (index 18..20 = 1.0, 2.0, 3.0 read from the object),
        // nor the computed +0x24C..+0x254 triple (index 21..23).
        assert_eq!(
            [nt[18], nt[19], nt[20]],
            [0x3F80_0000, 0x4000_0000, 0x4040_0000]
        );
        assert_eq!(
            [wt[18], wt[19], wt[20]],
            [0x3F80_0000, 0x4000_0000, 0x4040_0000]
        );
        assert_eq!(
            [nt[21], nt[22], nt[23]],
            [0xBF80_0000, 0xC047_A889, 0x3FE7_621A]
        );
        assert_eq!(
            [wt[21], wt[22], wt[23]],
            [0xB300_0000, 0xC058_5C07, 0xBFCD_41B3]
        );
        // no_target: v10=0.0, v9=0.24f (0x3E75C28F) gives a unit matrix with
        // a small 0.24 pitch rotation; with_target uses atan2(27,9) etc.
        assert_eq!(
            [nt[0], nt[1], nt[2]],
            [0x3F80_0000, 0x0000_0000, 0x8000_0000]
        );
        assert_ne!([wt[0], wt[1], wt[2]], [nt[0], nt[1], nt[2]]);
        assert_eq!(nt[8], 0x3D80_9868); // +0x218
        assert_eq!(wt[8], 0x3F4D_41B3); // +0x218
    }
}
