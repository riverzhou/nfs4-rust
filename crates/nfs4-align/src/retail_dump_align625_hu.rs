//! Round 625 Batch HU -- dump-numeric alignment of 26 functions (70-73 B).
//!
//! Evidence: every code pin and global value below was read through
//! `tools/research/dump_align_kit.py` (ranges-mapped sparse dumps; never raw VA
//! indexing). All 26 bodies are byte-identical in 7/7 dumps. Most of them are
//! only reached indirectly (vtable slot, callback table, immediate address);
//! the table addresses and record fields quoted by the tests were read from the
//! same seven dumps. The seven 70-byte line-layout helpers are a callback family
//! selected by setter functions at 0x57A414/0x57A808/0x57AB7C/0x57AFC0/0x57B680/
//! 0x57B7D0/0x57BC1C/0x57BFE0.

#![allow(dead_code)]

pub const R625HU_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R625HU_NAMES: [&str; 26] = [
    "sub_493D90",
    "sub_4A13C0",
    "sub_4A1480",
    "sub_53CA50",
    "sub_55B700",
    "sub_56FC80",
    "sub_57A1B0",
    "sub_57A500",
    "sub_57A8F0",
    "sub_57AC70",
    "sub_57B6D5",
    "sub_57B825",
    "sub_57B950",
    "sub_57BD80",
    "sub_492690",
    "sub_56B5E0",
    "sub_5854AC",
    "sub_452F80",
    "sub_47C270",
    "sub_48E0A0",
    "sub_49D4D0",
    "sub_4A1180",
    "sub_4A1410",
    "sub_51B1C0",
    "sub_550860",
    "sub_587E70",
];

pub const R625HU_EAS: [u32; 26] = [
    0x0049_3D90,
    0x004A_13C0,
    0x004A_1480,
    0x0053_CA50,
    0x0055_B700,
    0x0056_FC80,
    0x0057_A1B0,
    0x0057_A500,
    0x0057_A8F0,
    0x0057_AC70,
    0x0057_B6D5,
    0x0057_B825,
    0x0057_B950,
    0x0057_BD80,
    0x0049_2690,
    0x0056_B5E0,
    0x0058_54AC,
    0x0045_2F80,
    0x0047_C270,
    0x0048_E0A0,
    0x0049_D4D0,
    0x004A_1180,
    0x004A_1410,
    0x0051_B1C0,
    0x0055_0860,
    0x0058_7E70,
];

pub const R625HU_SIZES: [u16; 26] = [
    70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 71, 71, 71, 72, 72, 72, 73, 73, 73, 73,
    73, 73,
];

pub const R625HU_CODE_SHA256: [&str; 26] = [
    "413105d311d0621fa15a1b546e6c5cce96769ee7ecd59e6eb60ca496934368f5",
    "75ce800bf94399b6202296a830a4dbec80871f11169b113dbf32f6f056727718",
    "6980276c1650d596ed4d1449371c0e8adf09fc4cc9862f8afac889405840566c",
    "345b69b8ef24ec2e23a4555a5d5b51e89c580d57f0bb49806517704549ac8ce5",
    "b0e04136547afcecea3a85817ae380dae8347aa073a1baaf535e26a151735753",
    "e97a99a901d572313a9a931c67863a7a6656f42ad5b0d61aaf341123064134b3",
    "96699c2938bdb8676b21cc2123ec6280cde7d91685a8563e55919216680bbf5c",
    "d5e9c7bd04bc88cf3a3f28d05dca8c1d07fb9c811dc186793d54d74862a4425c",
    "d5e9c7bd04bc88cf3a3f28d05dca8c1d07fb9c811dc186793d54d74862a4425c",
    "00a50c4981beaaec75dc73e0026da11d13288f3785123e8ea790affd0e75000b",
    "3b288e5e8d095c63ecce368c1367695d36a9705180ed30981451ee15ef401bbb",
    "e31196bcd1f5b65880725a87eba09d02c43f8bbef4e87b6dfd9f9ebe18335fc1",
    "35b12107c4bcb3ae753761fc14a4f490c7149b0ed1cadbc6797382d72e682dda",
    "00a50c4981beaaec75dc73e0026da11d13288f3785123e8ea790affd0e75000b",
    "30523ea22033a145220e6788ee9d627355eecb7029e5400fc09a95dab7a65270",
    "94cad7b28152ade8e1fe70e81867d36f7b3476593e81b74cd3dbde029d1ef8aa",
    "b64781f2bb2ee989e3398d44da6559073042ced81b7bc667c289ae4969465575",
    "9842aa3bad8c44cc992e962037f79877eab842faba6e6e75826bfead3339e3ad",
    "b9c56e03ac66f44c421d6b9edefb058a9296c688904a61220be1c40924572eaa",
    "19cc5d64cd914d76df484138f56f9be0901d87c96e191068674b3bc1a444a4c3",
    "97ebc2b19ec47d97ab6913362125b073b36c60b73e742c562b44f2aae1b335e4",
    "2efee4b79c679769b82407c30d337c652e1d2e6622b51f5283dbbfee80e2776b",
    "ef261198597179b1438d58f25beec463f2157eb19e9fce9a8b4ccda31285adab",
    "a706221a8f93e9bd431b23710fafeecc2abffb96df8cc72a6066a0d306245cd3",
    "a8aaf063a29147c5eea260907be01c34d6ca1f67a1e07d720629be0b36cc23bf",
    "8f814d0a86ae74960dab12225bfab6248f53ea4e713d33c85ff52ae9ea4803c3",
];

pub const R625HU_CODE_FNV64: [u64; 26] = [
    0xBECE_FEFE_6B66_F473,
    0x0935_E21E_A03F_199B,
    0xB923_933A_1AFC_7604,
    0xA138_BE13_2431_C4FE,
    0x50B1_6E3B_9B6D_6981,
    0x2C52_6854_7CAF_42A3,
    0x26D2_80F7_F1DF_AED3,
    0x9875_6858_CEF9_5F31,
    0x9875_6858_CEF9_5F31,
    0xEB4F_1D6C_1BA0_3965,
    0xB933_259E_5079_3550,
    0xAABC_2D60_C2A1_DBB8,
    0x3AE1_BDFC_7D82_A33D,
    0xEB4F_1D6C_1BA0_3965,
    0x625F_799B_DC60_0670,
    0xB1FC_C6C1_9B81_07A4,
    0x3625_FF20_6CEF_99D3,
    0xE857_C91B_AF81_A2D0,
    0xCBD7_2D0A_673D_A574,
    0x4EBC_0D38_F1B4_C91C,
    0x4818_A099_EF14_A629,
    0x37AE_6821_066E_356C,
    0x42EE_4607_B1BD_99F4,
    0x0BCB_D9BF_46A4_796D,
    0x76AE_2B09_7969_66D4,
    0x3116_2846_C6F5_8DE8,
];

// ---------------------------------------------------------------------------
// sub_493D90: vtable slot 3 of the 9-entry table at 0x5B645C; destructor body.
// ---------------------------------------------------------------------------
pub const R625HU_493D90_VTABLE_BASE: u32 = 0x005B_645C;
pub const R625HU_493D90_VTABLE: [u32; 9] = [
    0x0049_3DE0,
    0x0049_3F60,
    0x0049_3CE0,
    0x0049_3D90,
    0x0049_3FB0,
    0x0049_40B0,
    0x0049_43E0,
    0x0049_45B0,
    0x0049_45E0,
];
pub const R625HU_493D90_SLOT: usize = 3;
pub const R625HU_493D90_SLOT_ADDR: u32 = 0x005B_6468;
pub const R625HU_493D90_FIRST_HEAP: u32 = 0x0068_E9AC;
pub const R625HU_493D90_OFF_FLAGS: usize = 8;
pub const R625HU_493D90_OFF_OBJ: usize = 0x78;
pub const R625HU_493D90_OFF_CB: usize = 0x0C;

// ---------------------------------------------------------------------------
// State globals for the menu-mode handlers (all seven dumps).
// ---------------------------------------------------------------------------
pub const R625HU_7C4BEC: [u32; 7] = [0; 7];
pub const R625HU_7C4D40: [u32; 7] = [0; 7];
pub const R625HU_82650C: [u16; 7] = [1; 7];
pub const R625HU_826518: [u32; 7] = [0; 7];
pub const R625HU_7C4BF4: [u32; 7] = [0; 7];
pub const R625HU_825D6C: [u32; 7] = [0; 7];
pub const R625HU_8287C0: [u32; 7] = [8; 7];

// Records at 0x5B866C / 0x5B8688 (stride 0x1C): obj, name, 0, handler, 0, 0x4A06B0, 0.
pub const R625HU_4A13C0_RECORD: [u32; 7] =
    [0x0068_DC4C, 0x0059_7AC6, 0, 0x004A_13C0, 0, 0x004A_06B0, 0];
pub const R625HU_4A1410_RECORD: [u32; 7] =
    [0x0068_DD64, 0x0059_7ACA, 0, 0x004A_1410, 0, 0x004A_06B0, 0];
// Record at 0x5B41A0: id 0x21, name "setup", callbacks 0x4A1460 / 0x4A1480 / 0x4A14D0.
pub const R625HU_4A1480_RECORD: [u32; 7] = [
    0x0000_0021,
    0x0059_529E,
    0x004A_1460,
    0,
    0x004A_1480,
    0,
    0x004A_14D0,
];

// ---------------------------------------------------------------------------
// sub_53CA50: 104-byte (0x68) block copy into a2+4; called from 0x53C960.
// ---------------------------------------------------------------------------
pub const R625HU_53CA50_LEN: usize = 0x68;
pub const R625HU_53CA50_CALLSITES: [u32; 2] = [0x0053_C98E, 0x0053_C9C3];

// ---------------------------------------------------------------------------
// sub_55B700: 20-byte factory record; table at 0x5C59F0, indirect call 0x9E8008.
// ---------------------------------------------------------------------------
pub const R625HU_55B700_TABLE: [u32; 8] = [
    4,
    0x0055_B700,
    0x0055_B4F0,
    0x0055_B750,
    0x0055_B760,
    0x0055_B780,
    0x0055_B820,
    0x0055_B750,
];
pub const R625HU_55B700_ALLOC: usize = 0x14;
pub const R625HU_55B700_9E8008: [u32; 7] = [
    0x7129_1A60,
    0x734E_21D0,
    0x734E_21D0,
    0x734E_21D0,
    0x734E_21D0,
    0x7320_17D0,
    0x7320_17D0,
];

// ---------------------------------------------------------------------------
// sub_56FC80: comparator passed to 0x56E3A0 from 0x570310 (two call sites).
// ---------------------------------------------------------------------------
pub const R625HU_56FC80_SITES: [u32; 2] = [0x0057_0331, 0x0057_034F];

// ---------------------------------------------------------------------------
// 70-byte fixed-point line-layout family.
//   layout offsets: (height dword off, flag byte off, output byte off)
//   0x57A1B0 -> 0x0D/0x0F/0x10   0x57A500 -> 0x0F/0x11/0x12
//   0x57A8F0 -> 0x0F/0x11/0x12   0x57AC70 -> 0x13/0x15/0x16
//   0x57B950 -> 0x1B/0x1D/0x1E   0x57BD80 -> 0x13/0x15/0x16
// ---------------------------------------------------------------------------
pub const R625HU_LAYOUT_OFFSETS: [(usize, usize, usize); 6] = [
    (0x0D, 0x0F, 0x10),
    (0x0F, 0x11, 0x12),
    (0x0F, 0x11, 0x12),
    (0x13, 0x15, 0x16),
    (0x1B, 0x1D, 0x1E),
    (0x13, 0x15, 0x16),
];
pub const R625HU_57A1B0_SETTER_SITE: u32 = 0x0057_A445;
pub const R625HU_57A500_SETTER_SITE: u32 = 0x0057_A839;
pub const R625HU_57A8F0_SETTER_SITE: u32 = 0x0057_ABAD;
pub const R625HU_57AC70_SETTER_SITE: u32 = 0x0057_AFF1;
pub const R625HU_57B950_SETTER_SITE: u32 = 0x0057_BC4D;
pub const R625HU_57BD80_SETTER_SITE: u32 = 0x0057_C011;

/// 15 live layout descriptors whose +0x18 cell holds 0x57A8F0 (pairfinal):
/// (base @+4, step @+8, bytes @+0x0C..+0x14).  All steps are > 0x10000.
pub const R625HU_57A8F0_STRUCTS: [(u32, u32, [u8; 8]); 15] = [
    (0x0000_6000, 0x0001_0200, [0, 0, 0, 0, 0, 1, 0, 0]),
    (0x0000_A000, 0x0001_0700, [0, 0, 141, 0, 0, 1, 0, 0]),
    (0x0000_C000, 0x0001_0300, [0, 0, 0, 0, 0, 1, 0, 0]),
    (0x0000_0000, 0x0001_3000, [0, 0, 24, 8, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
    (0x0000_0000, 0x0002_0000, [0, 0, 0, 0, 0, 1, 1, 0]),
];

/// 2 live layout descriptors whose +0x18 cell holds 0x57AC70 (pairfinal):
/// (base @+4, step @+8, bytes @+0x0C..+0x18).
pub const R625HU_57AC70_STRUCTS: [(u32, u32, [u8; 12]); 2] = [
    (0x0001_4D00, 0, [9, 72, 246, 21, 0, 1, 0, 0, 92, 99, 159, 0]),
    (0x0002_0000, 0, [0, 0, 0, 0, 0, 1, 1, 0, 48, 246, 160, 0]),
];

// ---------------------------------------------------------------------------
// sub_57B6D5 / sub_57B825: line position; step compared with 0x10000.
// ---------------------------------------------------------------------------
pub const R625HU_57B6D5_SETTER_SITE: u32 = 0x0057_B6A5;
pub const R625HU_57B825_SETTER_SITE: u32 = 0x0057_B7F5;
pub const R625HU_STEP_SPLIT: u32 = 0x0001_0000;

// ---------------------------------------------------------------------------
// sub_492690: name-table lookup loop (9 rows in six dumps, 47 in dialog).
// ---------------------------------------------------------------------------
pub const R625HU_492690_68DB30: [u32; 7] = [9, 9, 9, 9, 9, 47, 9];
pub const R625HU_492690_72939C: [u32; 7] = [
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C8D0,
    0x0068_C870,
];
pub const R625HU_492690_NAMES: [&str; 9] = [
    "pause", "psaudio", "pscntl1", "pscamera", "psgraph", "pshud1p", "pshud2p", "psdeadz",
    "psforce",
];
pub const R625HU_492690_ROW0: u32 = 0x0068_C870;
pub const R625HU_492690_ROW_STRIDE: u32 = 48;
pub const R625HU_492690_NAME0: u32 = 0x0059_73C8;

// ---------------------------------------------------------------------------
// sub_56B5E0: nibble unpack; 8 pointer-table slots hold 0x56B5E0 in pairfinal.
// ---------------------------------------------------------------------------
pub const R625HU_56B5E0_TABLE_HITS: [u32; 8] = [
    0x005C_6D90,
    0x005C_6D9C,
    0x005C_6DA0,
    0x005C_6DA4,
    0x005C_6E90,
    0x005C_6E9C,
    0x005C_6EA0,
    0x005C_6EA4,
];

// ---------------------------------------------------------------------------
// sub_5854AC: struct initializer; active table 0x9F03A4..0x9F03C0 (5C3958==1).
// ---------------------------------------------------------------------------
pub const R625HU_5854AC_TABLE: [u32; 8] = [
    0x0058_4984,
    0x0058_4DBC,
    0x0058_4FF8,
    0x0058_5274,
    0x0058_54AC,
    0x0058_59C4,
    0x0058_5BD4,
    0x0058_5E34,
];
pub const R625HU_5854AC_5C3958: [u32; 7] = [1; 7];
pub const R625HU_5854AC_CB1: u32 = 0x0058_52D4;
pub const R625HU_5854AC_CB2: u32 = 0x0058_52D0;
pub const R625HU_5854AC_RET: u32 = 0x90;
pub const R625HU_5854AC_STACK_ARGS: u32 = 4;

// ---------------------------------------------------------------------------
// sub_452F80: descending signed dword comparator, passed to qsort at 0x45301D.
// ---------------------------------------------------------------------------
pub const R625HU_452F80_QSORT_SITE: u32 = 0x0045_301D;
pub const R625HU_452F80_ELEM: u32 = 8;

// ---------------------------------------------------------------------------
// sub_47C270: six-call init callback registered by 0x47C2C0 via 0x4EC880.
// ---------------------------------------------------------------------------
pub const R625HU_47C270_SITE: u32 = 0x0047_C2D2;
pub const R625HU_47C270_CALLS: [u32; 6] = [
    0x0053_8150,
    0x0049_2550,
    0x0049_1390,
    0x004E_C810,
    0x0053_84D0,
    0x0053_8170,
];

// ---------------------------------------------------------------------------
// sub_48E0A0: flag byte 0x7E mask / 0x81 OR when 0x7C4BF4 == 4.
// ---------------------------------------------------------------------------
pub const R625HU_48E0A0_5B7E90: [u32; 7] = [0x006A_548C; 7];
pub const R625HU_48E0A0_5B7EAC: [u32; 7] = [0x006A_4BCC; 7];
pub const R625HU_48E0A0_BYTE8_A: [u8; 7] = [0x00; 7];
pub const R625HU_48E0A0_BYTE8_B: [u8; 7] = [0x40; 7];
pub const R625HU_48E0A0_TABLE_ENTRY: u32 = 0x005B_7EC0;

// ---------------------------------------------------------------------------
// sub_49D4D0: bit 0x80 moves between two display objects; 0x8287C0 & 1 swaps.
// ---------------------------------------------------------------------------
pub const R625HU_49D4D0_5B8360: [u32; 7] = [0x006B_B05C; 7];
pub const R625HU_49D4D0_5B837C: [u32; 7] = [0x006B_B174; 7];
pub const R625HU_49D4D0_BYTE8_A: [u8; 7] = [0x08; 7];
pub const R625HU_49D4D0_BYTE8_B: [u8; 7] = [0x88; 7];
pub const R625HU_49D4D0_RECORD: [u32; 7] = [
    0x0000_0013,
    0x0059_51D0,
    0x0049_D4B0,
    0,
    0x0049_D4D0,
    0x0049_D550,
    0x0049_D5A0,
];
pub const R625HU_49D4D0_HEAP_HIT: u32 = 0x0068_CD28;

// ---------------------------------------------------------------------------
// sub_4A1180: predicate over a1; valid modes {1, 3}; writes byte 1 to *a2.
// ---------------------------------------------------------------------------
pub const R625HU_4A1180_PUSH_SITE: u32 = 0x004A_1340;

// ---------------------------------------------------------------------------
// sub_51B1C0: 4 word copies inside a 0x60-byte struct; table at 0x5B5B38.
// ---------------------------------------------------------------------------
pub const R625HU_51B1C0_TABLE: [u32; 7] = [
    0x0051_A9A0,
    0x0051_A9C0,
    0x0051_A9D0,
    0x0051_ACE0,
    0x0051_ACF0,
    0x0051_AF50,
    0x0051_B1C0,
];
pub const R625HU_51B1C0_HEAP_HIT: u32 = 0x006D_3DB0;

// ---------------------------------------------------------------------------
// sub_550860: default this = 0x9ED650, +0x448 vtable chain, method +0x2C.
// ---------------------------------------------------------------------------
pub const R625HU_550860_DEFAULT_THIS: u32 = 0x009E_D650;
pub const R625HU_550860_OFF_VPTR: usize = 0x448;
pub const R625HU_550860_OFF_METHOD: usize = 0x2C;
pub const R625HU_550860_9EDA98: [u32; 7] = [0; 7];
pub const R625HU_550860_W: u32 = 0x280;
pub const R625HU_550860_H: u32 = 0x1E0;

// ---------------------------------------------------------------------------
// sub_587E70: 24-byte descriptor init; four call sites in the 0x582D30 table.
// ---------------------------------------------------------------------------
pub const R625HU_587E70_CALLS: [(u32, u8, u8); 4] = [
    (0x0058_2ED3, 0, 0),
    (0x0058_2F66, 0, 1),
    (0x0058_3126, 1, 0),
    (0x0058_31C6, 1, 1),
];
pub const R625HU_587E70_CALLBACK: u32 = 0x0058_7D70;
pub const R625HU_587E70_RET: u32 = 0x18;
pub const R625HU_587E70_TABLE0: u32 = 0x00A1_1230;
pub const R625HU_587E70_OBJ: u32 = 0x0536_EB20;
pub const R625HU_587E70_ID: u32 = 0x4E7;
pub const R625HU_587E70_INDEX: u32 = 7;
pub const R625HU_9EF3B8_ID7: u32 = 1255;
pub const R625HU_9EF3B8_STATE7: u8 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R625HU_CODE_SHA256[i].len(), 64);
        assert_ne!(R625HU_CODE_FNV64[i], 0);
        assert!(R625HU_EAS[i] >= 0x0040_0000);
        assert!((70..=73).contains(&R625HU_SIZES[i]));
    }

    fn layout_model(base: u32, step: u32, height: i32, flag: u8, line: u32) -> (u32, u8) {
        let before = base.wrapping_add(step.wrapping_mul(line - 1)) >> 16;
        let v2 = before.wrapping_add(1);
        let mut res = (height as u32).wrapping_add(v2);
        if flag == 0 {
            res = res.wrapping_add(1);
        }
        let after = base.wrapping_add(step.wrapping_mul(line)) >> 16;
        (res, after.wrapping_sub(v2) as u8)
    }

    fn height_at(tail: &[u8], word_off: usize) -> i32 {
        let i = word_off - 0x0C;
        i32::from_le_bytes(tail[i..i + 4].try_into().unwrap()) >> 24
    }

    fn flag_at(tail: &[u8], flag_off: usize) -> u8 {
        tail[flag_off - 0x0C]
    }

    #[test]
    fn r625hu_493d90_vtable_slot_destructor() {
        assert_pin(0);
        assert_eq!(R625HU_EAS[0], 0x0049_3D90);
        assert_eq!(R625HU_SIZES[0], 70);
        assert_eq!(R625HU_493D90_VTABLE[3], 0x0049_3D90);
        assert_eq!(R625HU_493D90_VTABLE.len(), 9);
        assert_eq!(
            R625HU_493D90_VTABLE_BASE + 4 * R625HU_493D90_SLOT as u32,
            R625HU_493D90_SLOT_ADDR
        );
        assert_eq!(R625HU_493D90_VTABLE[0], 0x0049_3DE0);
        assert_eq!(R625HU_493D90_VTABLE[8], 0x0049_45E0);

        fn model(flags: u8, obj: u32, cb: u32, log: &mut Vec<String>) -> u32 {
            if flags & 1 == 0 {
                if cb != 0 {
                    log.push(format!("call {cb:#x}"));
                }
                log.push(format!("491e60({obj:#x})"));
            }
            obj
        }

        let mut log = Vec::new();
        assert_eq!(model(1, 0x1234_0000, 0xAAAA, &mut log), 0x1234_0000);
        assert!(log.is_empty());

        let mut log = Vec::new();
        assert_eq!(model(0, 0x1234_0000, 0, &mut log), 0x1234_0000);
        assert_eq!(log, vec!["491e60(0x12340000)".to_string()]);

        let mut log = Vec::new();
        assert_eq!(model(0xFE, 0x2000, 0xABCD, &mut log), 0x2000);
        assert_eq!(
            log,
            vec!["call 0xabcd".to_string(), "491e60(0x2000)".to_string()]
        );
        assert_eq!(R625HU_493D90_OFF_FLAGS, 8);
        assert_eq!(R625HU_493D90_OFF_OBJ, 0x78);
        assert_eq!(R625HU_493D90_OFF_CB, 0x0C);
    }

    #[test]
    fn r625hu_4a13c0_reset_and_call() {
        assert_pin(1);
        assert_eq!(R625HU_EAS[1], 0x004A_13C0);
        assert_eq!(R625HU_SIZES[1], 70);
        assert_eq!(R625HU_7C4BEC, [0u32; 7]);
        assert_eq!(R625HU_7C4D40, [0u32; 7]);
        assert_eq!(R625HU_82650C, [1u16; 7]);
        assert_eq!(R625HU_826518, [0u32; 7]);
        assert_eq!(R625HU_4A13C0_RECORD[3], 0x004A_13C0);
        assert_eq!(R625HU_4A13C0_RECORD[1], 0x0059_7AC6);
        assert_eq!(R625HU_4A13C0_RECORD[5], 0x004A_06B0);

        fn model(
            bec: &mut u32,
            d40: &mut u32,
            w50c: &mut u16,
            x518: &mut u32,
            log: &mut Vec<String>,
        ) -> u32 {
            *bec = 0;
            *d40 = 0;
            *w50c = 1;
            *x518 = 0;
            log.push("4a10c0(this)".to_string());
            2
        }

        let mut log = Vec::new();
        let (mut bec, mut d40, mut w50c, mut x518) = (7u32, 9u32, 3u16, 5u32);
        assert_eq!(model(&mut bec, &mut d40, &mut w50c, &mut x518, &mut log), 2);
        assert_eq!((bec, d40, w50c, x518), (0, 0, 1, 0));
        assert_eq!(log, vec!["4a10c0(this)".to_string()]);
    }

    #[test]
    fn r625hu_4a1480_state_and_gate() {
        assert_pin(2);
        assert_eq!(R625HU_EAS[2], 0x004A_1480);
        assert_eq!(R625HU_SIZES[2], 70);
        assert_eq!(R625HU_825D6C, [0u32; 7]);
        assert_eq!(R625HU_7C4BF4, [0u32; 7]);
        assert_eq!(R625HU_7C4BEC, [0u32; 7]);
        assert_eq!(R625HU_4A1480_RECORD[4], 0x004A_1480);
        assert_eq!(R625HU_4A1480_RECORD[1], 0x0059_529E);

        fn model(gate: u32, bf4: &mut u32, bec: &mut u32, log: &mut Vec<&'static str>) -> u32 {
            *bf4 = 0;
            *bec = 0;
            if gate != 0 {
                *bf4 = 3;
            }
            log.push("4e95f0");
            0
        }

        let mut log = Vec::new();
        let (mut bf4, mut bec) = (9u32, 9u32);
        assert_eq!(model(0, &mut bf4, &mut bec, &mut log), 0);
        assert_eq!((bf4, bec), (0, 0));
        let mut log = Vec::new();
        let (mut bf4, mut bec) = (9u32, 9u32);
        assert_eq!(model(1, &mut bf4, &mut bec, &mut log), 0);
        assert_eq!((bf4, bec), (3, 0));
        assert_eq!(log, vec!["4e95f0"]);
    }

    #[test]
    fn r625hu_53ca50_copy_104_bytes() {
        assert_pin(3);
        assert_eq!(R625HU_EAS[3], 0x0053_CA50);
        assert_eq!(R625HU_SIZES[3], 70);
        assert_eq!(R625HU_53CA50_LEN, 104);
        assert_eq!(R625HU_53CA50_CALLSITES, [0x0053_C98E, 0x0053_C9C3]);

        fn model(dst: &mut [u8], src: &[u8]) -> usize {
            let n = R625HU_53CA50_LEN;
            dst[4..4 + n].copy_from_slice(&src[..n]);
            n
        }

        let src: Vec<u8> = (0..104u8).collect();
        let mut dst = vec![0xEEu8; 4 + 104];
        assert_eq!(model(&mut dst, &src), 104);
        assert_eq!(&dst[..4], &[0xEE; 4]);
        assert_eq!(&dst[4..], &src[..]);
        assert_eq!(dst.len(), 108);
    }

    #[test]
    fn r625hu_55b700_factory_record() {
        assert_pin(4);
        assert_eq!(R625HU_EAS[4], 0x0055_B700);
        assert_eq!(R625HU_SIZES[4], 70);
        assert_eq!(R625HU_55B700_TABLE[0], 4);
        assert_eq!(R625HU_55B700_TABLE[1], 0x0055_B700);
        assert_eq!(R625HU_55B700_TABLE[6], 0x0055_B820);
        assert_eq!(R625HU_55B700_9E8008.len(), 7);
        assert_eq!(R625HU_55B700_9E8008[0], 0x7129_1A60);
        assert_eq!(R625HU_55B700_9E8008[6], 0x7320_17D0);

        let mut log: Vec<String> = Vec::new();
        let a1 = 0x1111u32;
        let a2 = 0x2222u32;
        let a3 = 0x3333u32;
        let alloc = |n: usize, log: &mut Vec<String>| -> usize {
            log.push(format!("alloc {n:#x}"));
            0x5000
        };
        let obj = alloc(R625HU_55B700_ALLOC, &mut log);
        let mut mem = [0u32; 5];
        mem[0] = a1;
        mem[1] = a2;
        log.push(format!("55b130({a1:#x})"));
        mem[3] = 0x4444;
        log.push("55b1e0".to_string());
        mem[2] = 0x5555;
        log.push(format!("55b180({a3:#x})"));
        let arg = 0x6666u32;
        log.push(format!(
            "9e8008({:#x},{:#x},{:#x},{:#x},0)",
            mem[3], mem[3], mem[2], arg
        ));
        mem[4] = 0x7777;
        assert_eq!(obj, 0x5000);
        assert_eq!(mem, [0x1111, 0x2222, 0x5555, 0x4444, 0x7777]);
        assert_eq!(mem[4], 0x7777);
        assert_eq!(
            log,
            vec![
                "alloc 0x14".to_string(),
                "55b130(0x1111)".to_string(),
                "55b1e0".to_string(),
                "55b180(0x3333)".to_string(),
                "9e8008(0x4444,0x4444,0x5555,0x6666,0)".to_string(),
            ]
        );
    }

    #[test]
    fn r625hu_56fc80_predicate() {
        assert_pin(5);
        assert_eq!(R625HU_EAS[5], 0x0056_FC80);
        assert_eq!(R625HU_SIZES[5], 70);
        assert_eq!(R625HU_56FC80_SITES, [0x0057_0331, 0x0057_034F]);

        fn model(tag: u8, key: u8, _data_word: u32, name_word: u32, cmp: i32) -> bool {
            if name_word == 0 {
                tag == key
            } else {
                tag == key && cmp != 0
            }
        }

        assert!(model(7, 7, 0, 0, 0));
        assert!(!model(7, 8, 0, 0, 1));
        assert!(model(7, 7, 0x1234, 0x5678, 1));
        assert!(!model(7, 7, 0x1234, 0x5678, 0));
        assert!(!model(7, 8, 0x1234, 0x5678, 1));
        // name_word==0 never consults data_word or the comparator.
        assert!(model(3, 3, 0xDEAD, 0, -1));
    }

    #[test]
    fn r625hu_57a1b0_layout_high_step() {
        assert_pin(6);
        assert_eq!(R625HU_EAS[6], 0x0057_A1B0);
        assert_eq!(R625HU_SIZES[6], 70);
        assert_eq!(R625HU_LAYOUT_OFFSETS[0], (0x0D, 0x0F, 0x10));
        assert_eq!(R625HU_57A1B0_SETTER_SITE, 0x0057_A445);

        let tail = R625HU_57A8F0_STRUCTS[0].2;
        let (base, step) = (R625HU_57A8F0_STRUCTS[0].0, R625HU_57A8F0_STRUCTS[0].1);
        let h = height_at(&tail, 0x0D);
        let flag = flag_at(&tail, 0x0F);
        assert_eq!((h, flag), (0, 0));
        assert_eq!(layout_model(base, step, h, flag, 1), (2, 0));
        assert_eq!(layout_model(base, step, h, flag, 64), (65, 0));
        assert_eq!(layout_model(base, step, h, flag, 80), (81, 1));
        assert_eq!(layout_model(base, step, h, flag, 128), (130, 0));
        assert_eq!(layout_model(base, step, h, flag, 129), (131, 0));
        assert_eq!(layout_model(base, step, -5, 1, 2), (0xFFFF_FFFD, 0));
        assert_eq!(layout_model(base, step, -5, 0, 2), (0xFFFF_FFFE, 0));
    }

    #[test]
    fn r625hu_57a500_layout_alias_offsets() {
        assert_pin(7);
        assert_eq!(R625HU_EAS[7], 0x0057_A500);
        assert_eq!(R625HU_SIZES[7], 70);
        assert_eq!(R625HU_LAYOUT_OFFSETS[1], (0x0F, 0x11, 0x12));
        assert_eq!(R625HU_57A500_SETTER_SITE, 0x0057_A839);
        assert_eq!(R625HU_CODE_SHA256[7], R625HU_CODE_SHA256[8]);
        assert_eq!(R625HU_CODE_FNV64[7], R625HU_CODE_FNV64[8]);

        let tail = R625HU_57A8F0_STRUCTS[0].2;
        let (base, step) = (R625HU_57A8F0_STRUCTS[0].0, R625HU_57A8F0_STRUCTS[0].1);
        let h = height_at(&tail, 0x0F);
        let flag = flag_at(&tail, 0x11);
        assert_eq!((h, flag), (0, 1));
        assert_eq!(layout_model(base, step, h, flag, 1), (1, 0));
        assert_eq!(layout_model(base, step, h, flag, 2), (2, 0));
        // Same dump bytes read at the 57A1B0 offsets (0x0D/0x0F/0x10) differ.
        let h2 = height_at(&tail, 0x0D);
        let flag2 = flag_at(&tail, 0x0F);
        assert_eq!((h2, flag2), (0, 0));
        assert_eq!(layout_model(base, step, h2, flag2, 2), (3, 0));
    }

    #[test]
    fn r625hu_57a8f0_layout_dump_structs() {
        assert_pin(8);
        assert_eq!(R625HU_EAS[8], 0x0057_A8F0);
        assert_eq!(R625HU_SIZES[8], 70);
        assert_eq!(R625HU_LAYOUT_OFFSETS[2], (0x0F, 0x11, 0x12));
        assert_eq!(R625HU_57A8F0_SETTER_SITE, 0x0057_ABAD);
        assert_eq!(R625HU_57A8F0_STRUCTS.len(), 15);
        for (base, step, _) in R625HU_57A8F0_STRUCTS {
            assert!(step > R625HU_STEP_SPLIT, "{base:#x}/{step:#x}");
        }
        assert_eq!(R625HU_57A8F0_STRUCTS[0].0, 0x6000);
        assert_eq!(R625HU_57A8F0_STRUCTS[0].1, 0x10200);
        assert_eq!(R625HU_57A8F0_STRUCTS[1].0, 0xA000);
        assert_eq!(R625HU_57A8F0_STRUCTS[1].1, 0x10700);
        assert_eq!(R625HU_57A8F0_STRUCTS[2].1, 0x10300);
        assert_eq!(R625HU_57A8F0_STRUCTS[3].1, 0x13000);
        assert_eq!(R625HU_57A8F0_STRUCTS[4].1, 0x20000);

        let s = R625HU_57A8F0_STRUCTS[0];
        let (h, f) = (height_at(&s.2, 0x0F), flag_at(&s.2, 0x11));
        assert_eq!((h, f), (0, 1));
        assert_eq!(layout_model(s.0, s.1, h, f, 1), (1, 0));
        assert_eq!(layout_model(s.0, s.1, h, f, 64), (64, 0));
        assert_eq!(layout_model(s.0, s.1, h, f, 80), (80, 1));
        assert_eq!(layout_model(s.0, s.1, h, f, 128), (129, 0));
        assert_eq!(layout_model(s.0, s.1, h, f, 129), (130, 0));

        let s = R625HU_57A8F0_STRUCTS[1];
        let (h, f) = (height_at(&s.2, 0x0F), flag_at(&s.2, 0x11));
        assert_eq!(layout_model(s.0, s.1, h, f, 64), (66, 0));
        assert_eq!(layout_model(s.0, s.1, h, f, 128), (132, 0));
        assert_eq!(layout_model(s.0, s.1, h, f, 129), (133, 0));

        let s = R625HU_57A8F0_STRUCTS[3];
        let (h, f) = (height_at(&s.2, 0x0F), flag_at(&s.2, 0x11));
        assert_eq!(h, 1);
        assert_ne!(f, 0);
        assert_eq!(layout_model(s.0, s.1, h, f, 1), (2, 0));
        assert_eq!(layout_model(s.0, s.1, h, f, 64), (76, 1));
        assert_eq!(layout_model(s.0, s.1, h, f, 128), (152, 1));
    }

    #[test]
    fn r625hu_57ac70_layout_dump_structs() {
        assert_pin(9);
        assert_eq!(R625HU_EAS[9], 0x0057_AC70);
        assert_eq!(R625HU_SIZES[9], 70);
        assert_eq!(R625HU_LAYOUT_OFFSETS[3], (0x13, 0x15, 0x16));
        assert_eq!(R625HU_57AC70_SETTER_SITE, 0x0057_AFF1);
        assert_eq!(R625HU_CODE_SHA256[9], R625HU_CODE_SHA256[13]);
        assert_eq!(R625HU_CODE_FNV64[9], R625HU_CODE_FNV64[13]);
        assert_eq!(R625HU_57AC70_STRUCTS.len(), 2);
        assert_eq!(R625HU_57AC70_STRUCTS[0].0, 0x14D00);
        assert_eq!(R625HU_57AC70_STRUCTS[0].1, 0);
        assert_eq!(R625HU_57AC70_STRUCTS[1].0, 0x20000);

        let s = R625HU_57AC70_STRUCTS[0];
        let (h, f) = (height_at(&s.2, 0x13), flag_at(&s.2, 0x15));
        assert_eq!(h, -97);
        assert_ne!(f, 0);
        assert_eq!(layout_model(s.0, s.1, h, f, 1), (0xFFFF_FFA1, 0xFF));
        assert_eq!(layout_model(s.0, s.1, h, f, 200), (0xFFFF_FFA1, 0xFF));

        let s = R625HU_57AC70_STRUCTS[1];
        let (h, f) = (height_at(&s.2, 0x13), flag_at(&s.2, 0x15));
        assert_eq!(h, -96);
        assert_eq!(layout_model(s.0, s.1, h, f, 1), (0xFFFF_FFA3, 0xFF));
    }

    #[test]
    fn r625hu_57b6d5_line_position() {
        assert_pin(10);
        assert_eq!(R625HU_EAS[10], 0x0057_B6D5);
        assert_eq!(R625HU_SIZES[10], 70);
        assert_eq!(R625HU_57B6D5_SETTER_SITE, 0x0057_B6A5);
        assert_eq!(R625HU_STEP_SPLIT, 0x10000);

        fn model(a: &[u32; 7], line: u32) -> u32 {
            let step = a[1] as i32;
            if step < 0x10000 {
                ((a[0].wrapping_add((line - 1).wrapping_mul(a[1])) >> 16) + 1).wrapping_sub(a[3])
            } else if step > 0x10000 {
                (a[0].wrapping_add(line.wrapping_mul(a[1])) >> 16).wrapping_sub(a[3])
            } else {
                line
            }
        }

        let hi = [0x6000u32, 0x10200, 0, 0, 0, 0, 0];
        assert_eq!(model(&hi, 1), 1);
        assert_eq!(model(&hi, 2), 2);
        assert_eq!(model(&hi, 128), 129);
        let lo = [0x6000u32, 0x8000, 0, 0, 0, 0, 0];
        assert_eq!(model(&lo, 1), 1);
        assert_eq!(model(&lo, 2), 1);
        assert_eq!(model(&lo, 3), 2);
        assert_eq!(model(&lo, 5), 3);
        let eq = [0x6000u32, 0x10000, 0, 0, 0, 0, 0];
        assert_eq!(model(&eq, 5), 5);
        let off = [0x6000u32, 0x10200, 0, 2, 0, 0, 0];
        assert_eq!(model(&off, 1), 0xFFFF_FFFF);
        assert_eq!(model(&off, 2), 0);
    }

    #[test]
    fn r625hu_57b825_line_position() {
        assert_pin(11);
        assert_eq!(R625HU_EAS[11], 0x0057_B825);
        assert_eq!(R625HU_SIZES[11], 70);
        assert_eq!(R625HU_57B825_SETTER_SITE, 0x0057_B7F5);

        fn model(a: &[u32; 8], line: u32) -> u32 {
            let step = a[1] as i32;
            if step < 0x10000 {
                ((a[0].wrapping_add((line - 1).wrapping_mul(a[1])) >> 16) + 1).wrapping_sub(a[4])
            } else if step > 0x10000 {
                (a[0].wrapping_add(line.wrapping_mul(a[1])) >> 16).wrapping_sub(a[4])
            } else {
                line
            }
        }

        let mut a = [0u32; 8];
        a[0] = 0x6000;
        a[1] = 0x10200;
        assert_eq!(model(&a, 1), 1);
        assert_eq!(model(&a, 128), 129);
        a[4] = 3;
        assert_eq!(model(&a, 1), 0xFFFF_FFFE);
        a[1] = 0x8000;
        a[4] = 0;
        assert_eq!(model(&a, 2), 1);
        a[1] = 0x10000;
        assert_eq!(model(&a, 7), 7);
    }

    #[test]
    fn r625hu_57b950_layout_offsets() {
        assert_pin(12);
        assert_eq!(R625HU_EAS[12], 0x0057_B950);
        assert_eq!(R625HU_SIZES[12], 70);
        assert_eq!(R625HU_LAYOUT_OFFSETS[4], (0x1B, 0x1D, 0x1E));
        assert_eq!(R625HU_57B950_SETTER_SITE, 0x0057_BC4D);

        // Synthetic descriptor using the dump-derived base/step from 0x9FE014.
        let mut tail = vec![0u8; 0x20 - 0x0C];
        let h_off = 0x1B;
        let flag_off = 0x1D;
        tail[h_off - 0x0C..h_off - 0x0C + 4].copy_from_slice(&0x0100_0000u32.to_le_bytes());
        tail[flag_off - 0x0C] = 0;
        let h = height_at(&tail, h_off);
        let f = flag_at(&tail, flag_off);
        assert_eq!((h, f), (1, 0));
        assert_eq!(layout_model(0x6000, 0x10200, h, f, 1), (3, 0));
        assert_eq!(layout_model(0x6000, 0x10200, h, f, 64), (66, 0));
        tail[flag_off - 0x0C] = 7;
        let f = flag_at(&tail, flag_off);
        assert_eq!(layout_model(0x6000, 0x10200, h, f, 1), (2, 0));
    }

    #[test]
    fn r625hu_57bd80_layout_offsets() {
        assert_pin(13);
        assert_eq!(R625HU_EAS[13], 0x0057_BD80);
        assert_eq!(R625HU_SIZES[13], 70);
        assert_eq!(R625HU_LAYOUT_OFFSETS[5], (0x13, 0x15, 0x16));
        assert_eq!(R625HU_57BD80_SETTER_SITE, 0x0057_C011);
        assert_eq!(R625HU_CODE_SHA256[13], R625HU_CODE_SHA256[9]);

        for s in R625HU_57AC70_STRUCTS {
            let (h, f) = (height_at(&s.2, 0x13), flag_at(&s.2, 0x15));
            let a = layout_model(s.0, s.1, h, f, 1);
            assert_eq!(a.1, 0xFF);
            assert!(a.0 > 0x8000_0000);
        }
    }

    #[test]
    fn r625hu_492690_name_lookup_loop() {
        assert_pin(14);
        assert_eq!(R625HU_EAS[14], 0x0049_2690);
        assert_eq!(R625HU_SIZES[14], 71);
        assert_eq!(R625HU_492690_68DB30, [9, 9, 9, 9, 9, 47, 9]);
        assert_eq!(R625HU_492690_72939C[5], 0x0068_C8D0);
        assert_eq!(R625HU_492690_NAMES.len(), 9);
        assert_eq!(R625HU_492690_NAMES[0], "pause");
        assert_eq!(R625HU_492690_NAMES[8], "psforce");
        assert_eq!(R625HU_492690_NAME0, 0x0059_73C8);
        assert_eq!(R625HU_492690_ROW_STRIDE, 48);

        fn model(count: u32, names: &[&str], log: &mut Vec<String>) -> u32 {
            log.push("492620".to_string());
            let mut rows = [0u32; 19];
            let mut rows_prev = [0u32; 19];
            let mut last = 0u32;
            for i in 0..count as usize {
                let name = names[i];
                let row = R625HU_492690_NAMES.iter().position(|n| *n == name);
                let row_ptr = row.map(|r| R625HU_492690_ROW0 + R625HU_492690_ROW_STRIDE * r as u32);
                log.push(format!("492490({name})"));
                if let Some(p) = row_ptr {
                    log.push(format!("4925b0({p:#x})"));
                    if name == "ipx" || name == "rnethost" {
                        last = 0;
                    } else {
                        rows_prev = rows;
                        rows[0] = p;
                        last = p;
                    }
                } else {
                    log.push("4925b0(0)".to_string());
                    last = 0;
                }
            }
            let _ = rows_prev;
            last
        }

        let mut log = Vec::new();
        assert_eq!(model(2, &["pause", "psaudio"], &mut log), 0x0068_C8A0);
        assert_eq!(
            log,
            vec![
                "492620".to_string(),
                "492490(pause)".to_string(),
                "4925b0(0x68c870)".to_string(),
                "492490(psaudio)".to_string(),
                "4925b0(0x68c8a0)".to_string(),
            ]
        );
        let mut log = Vec::new();
        assert_eq!(model(1, &["ipx"], &mut log), 0);
        assert_eq!(model(1, &["rnethost"], &mut log), 0);
    }

    #[test]
    fn r625hu_56b5e0_nibble_unpack() {
        assert_pin(15);
        assert_eq!(R625HU_EAS[15], 0x0056_B5E0);
        assert_eq!(R625HU_SIZES[15], 71);
        assert_eq!(R625HU_56B5E0_TABLE_HITS.len(), 8);
        assert_eq!(R625HU_56B5E0_TABLE_HITS[0], 0x005C_6D90);
        assert_eq!(R625HU_56B5E0_TABLE_HITS[7], 0x005C_6EA4);

        fn model(src: &[u8], count: i32) -> (i32, Vec<u8>) {
            let mut out = Vec::new();
            let mut result = 0i32;
            while result < count {
                let b = src[(result >> 1) as usize];
                if result & 1 == 0 {
                    out.push(b & 0x0F);
                    result += 1;
                } else {
                    out.push(b >> 4);
                    result += 1;
                }
            }
            (result, out)
        }

        let (n, out) = model(&[0xAB, 0xCD, 0xEF], 5);
        assert_eq!(n, 5);
        assert_eq!(out, vec![0x0B, 0x0A, 0x0D, 0x0C, 0x0F]);
        let (n, out) = model(&[0x12, 0x34], 4);
        assert_eq!(n, 4);
        assert_eq!(out, vec![2, 1, 4, 3]);
        assert_eq!(model(&[0xFF], 0), (0, vec![]));
        assert_eq!(model(&[0xFF], -1), (0, vec![]));
    }

    #[test]
    fn r625hu_5854ac_init_struct() {
        assert_pin(16);
        assert_eq!(R625HU_EAS[16], 0x0058_54AC);
        assert_eq!(R625HU_SIZES[16], 71);
        assert_eq!(R625HU_5854AC_5C3958, [1u32; 7]);
        assert_eq!(R625HU_5854AC_TABLE[4], 0x0058_54AC);
        assert_eq!(R625HU_5854AC_TABLE[0], 0x0058_4984);
        assert_eq!(R625HU_5854AC_TABLE[7], 0x0058_5E34);
        assert_eq!(R625HU_5854AC_CB1, 0x0058_52D4);
        assert_eq!(R625HU_5854AC_CB2, 0x0058_52D0);
        assert_eq!(R625HU_5854AC_RET, 0x90);
        assert_eq!(R625HU_5854AC_STACK_ARGS, 4);

        let mut buf = [0xAAu8; 0x24];
        let a2 = 0x1122_3344u32;
        let a3 = 0x5566_7788u32;
        buf[0x1C..0x20].copy_from_slice(&0u32.to_le_bytes());
        buf[0x20..0x22].copy_from_slice(&0u16.to_le_bytes());
        for off in [0x06usize, 0x04, 0x0A, 0x08] {
            buf[off..off + 2].copy_from_slice(&0u16.to_le_bytes());
        }
        buf[0x14..0x18].copy_from_slice(&a3.to_le_bytes());
        buf[0x18..0x1C].copy_from_slice(&a2.to_le_bytes());
        let cb1 = 0x5852_D4u32;
        let cb2 = 0x5852_D0u32;
        assert_eq!(cb1, R625HU_5854AC_CB1);
        assert_eq!(cb2, R625HU_5854AC_CB2);
        assert_eq!(u32::from_le_bytes(buf[0x14..0x18].try_into().unwrap()), a3);
        assert_eq!(u32::from_le_bytes(buf[0x18..0x1C].try_into().unwrap()), a2);
        assert_eq!(u16::from_le_bytes(buf[4..6].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes(buf[6..8].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes(buf[8..10].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes(buf[10..12].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(buf[0x1C..0x20].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes(buf[0x20..0x22].try_into().unwrap()), 0);
        assert_eq!(buf[0x22], 0xAA);
    }

    #[test]
    fn r625hu_452f80_descending_comparator() {
        assert_pin(17);
        assert_eq!(R625HU_EAS[17], 0x0045_2F80);
        assert_eq!(R625HU_SIZES[17], 72);
        assert_eq!(R625HU_452F80_QSORT_SITE, 0x0045_301D);
        assert_eq!(R625HU_452F80_ELEM, 8);

        fn cmp(a: i32, b: i32) -> i32 {
            if a == b {
                0
            } else if a <= b {
                1
            } else {
                -1
            }
        }
        assert_eq!(cmp(5, 5), 0);
        assert_eq!(cmp(4, 5), 1);
        assert_eq!(cmp(6, 5), -1);
        // Signed comparison: -1 sorts after 0.
        assert_eq!(cmp(-1, 0), 1);
        assert_eq!(cmp(0, -1), -1);
        assert_eq!(cmp(i32::MIN, i32::MAX), 1);
        let mut v = [3, -1, 7, 0, 7, 2];
        v.sort_by(|a, b| {
            let r = cmp(*a, *b);
            if r < 0 {
                std::cmp::Ordering::Less
            } else if r > 0 {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        assert_eq!(v, [7, 7, 3, 2, 0, -1]);
    }

    #[test]
    fn r625hu_47c270_init_sequence() {
        assert_pin(18);
        assert_eq!(R625HU_EAS[18], 0x0047_C270);
        assert_eq!(R625HU_SIZES[18], 72);
        assert_eq!(R625HU_47C270_SITE, 0x0047_C2D2);
        assert_eq!(R625HU_47C270_CALLS[0], 0x0053_8150);
        assert_eq!(R625HU_47C270_CALLS[1], 0x0049_2550);
        assert_eq!(R625HU_47C270_CALLS[5], 0x0053_8170);

        fn model(a1: u32, log: &mut Vec<String>) -> i32 {
            log.push("538150".to_string());
            log.push(format!("492550({a1:#x})"));
            log.push("491390".to_string());
            log.push("4ec810".to_string());
            log.push("5384d0".to_string());
            log.push("538170".to_string());
            0
        }
        let mut log = Vec::new();
        assert_eq!(model(0x1234, &mut log), 0);
        assert_eq!(
            log,
            vec![
                "538150".to_string(),
                "492550(0x1234)".to_string(),
                "491390".to_string(),
                "4ec810".to_string(),
                "5384d0".to_string(),
                "538170".to_string(),
            ]
        );
    }

    #[test]
    fn r625hu_48e0a0_flag_mask() {
        assert_pin(19);
        assert_eq!(R625HU_EAS[19], 0x0048_E0A0);
        assert_eq!(R625HU_SIZES[19], 72);
        assert_eq!(R625HU_48E0A0_5B7E90, [0x006A_548C; 7]);
        assert_eq!(R625HU_48E0A0_5B7EAC, [0x006A_4BCC; 7]);
        assert_eq!(R625HU_48E0A0_BYTE8_A, [0u8; 7]);
        assert_eq!(R625HU_48E0A0_BYTE8_B, [0x40u8; 7]);
        assert_eq!(R625HU_7C4BF4, [0u32; 7]);

        fn model(state: u32, b0: u8, b1: u8, log: &mut Vec<&'static str>) -> (u8, u8, u32) {
            let mut a = b0 & 0x7E;
            let mut b = b1 & 0x7E;
            if state == 4 {
                a |= 0x81;
                b |= 0x81;
            }
            log.push("48e0f0");
            (a, b, 0)
        }
        let mut log = Vec::new();
        assert_eq!(model(0, 0x00, 0x40, &mut log), (0x00, 0x40, 0));
        let mut log = Vec::new();
        assert_eq!(model(4, 0x00, 0x40, &mut log), (0x81, 0xC1, 0));
        let mut log = Vec::new();
        assert_eq!(model(0, 0xFF, 0x81, &mut log), (0x7E, 0x00, 0));
        assert_eq!(R625HU_48E0A0_TABLE_ENTRY, 0x005B_7EC0);
    }

    #[test]
    fn r625hu_49d4d0_flag_swap() {
        assert_pin(20);
        assert_eq!(R625HU_EAS[20], 0x0049_D4D0);
        assert_eq!(R625HU_SIZES[20], 73);
        assert_eq!(R625HU_49D4D0_5B8360, [0x006B_B05C; 7]);
        assert_eq!(R625HU_49D4D0_5B837C, [0x006B_B174; 7]);
        assert_eq!(R625HU_49D4D0_BYTE8_A, [0x08u8; 7]);
        assert_eq!(R625HU_49D4D0_BYTE8_B, [0x88u8; 7]);
        assert_eq!(R625HU_8287C0, [8u32; 7]);
        assert_eq!(R625HU_49D4D0_RECORD[4], 0x0049_D4D0);
        assert_eq!(R625HU_49D4D0_HEAP_HIT, 0x0068_CD28);

        fn model(flag: u32, b0: u8, b1: u8) -> (u8, u8) {
            let mut a = b0 & !0x80;
            let mut b = b1 | 0x80;
            if flag & 1 != 0 {
                a |= 0x80;
                b &= !0x80;
            }
            (a, b)
        }
        assert_eq!(model(8, 0x08, 0x88), (0x08, 0x88));
        assert_eq!(model(9, 0x08, 0x88), (0x88, 0x08));
        assert_eq!(model(8, 0x88, 0x08), (0x08, 0x88));
    }

    #[test]
    fn r625hu_4a1180_mode_predicate() {
        assert_pin(21);
        assert_eq!(R625HU_EAS[21], 0x004A_1180);
        assert_eq!(R625HU_SIZES[21], 73);
        assert_eq!(R625HU_4A1180_PUSH_SITE, 0x004A_1340);

        fn model(a1: u32, a2: Option<&mut u8>, log: &mut Vec<&'static str>) -> u32 {
            if a1 == 0 || (a1 > 1 && a1 != 3) {
                return 0;
            }
            log.push("4819f0");
            if let Some(p) = a2 {
                *p = 1;
            }
            2
        }
        for a1 in 0..=5u32 {
            let mut log = Vec::new();
            let mut byte = 0u8;
            let r = model(a1, Some(&mut byte), &mut log);
            let valid = a1 == 1 || a1 == 3;
            assert_eq!(r, if valid { 2 } else { 0 });
            assert_eq!(byte, if valid { 1 } else { 0 });
            assert_eq!(log.len(), if valid { 1 } else { 0 });
        }
        let mut log = Vec::new();
        assert_eq!(model(1, None, &mut log), 2);
        assert_eq!(log, vec!["4819f0"]);
    }

    #[test]
    fn r625hu_4a1410_reset_variant() {
        assert_pin(22);
        assert_eq!(R625HU_EAS[22], 0x004A_1410);
        assert_eq!(R625HU_SIZES[22], 73);
        assert_eq!(R625HU_4A1410_RECORD[3], 0x004A_1410);
        assert_eq!(R625HU_4A1410_RECORD[1], 0x0059_7ACA);
        assert_eq!(R625HU_4A13C0_RECORD[0], 0x0068_DC4C);
        assert_eq!(R625HU_4A1410_RECORD[0], 0x0068_DD64);

        fn model(
            bec: &mut u32,
            d40: &mut u32,
            w50c: &mut u16,
            x518: &mut u32,
            log: &mut Vec<String>,
        ) -> u32 {
            *bec = 1;
            *d40 = 0;
            *w50c = 1;
            *x518 = 0;
            log.push("4a10c0(0)".to_string());
            2
        }
        let mut log = Vec::new();
        let (mut bec, mut d40, mut w50c, mut x518) = (0u32, 9u32, 0u16, 9u32);
        assert_eq!(model(&mut bec, &mut d40, &mut w50c, &mut x518, &mut log), 2);
        assert_eq!((bec, d40, w50c, x518), (1, 0, 1, 0));
        assert_eq!(log, vec!["4a10c0(0)".to_string()]);
    }

    #[test]
    fn r625hu_51b1c0_copy_words() {
        assert_pin(23);
        assert_eq!(R625HU_EAS[23], 0x0051_B1C0);
        assert_eq!(R625HU_SIZES[23], 73);
        assert_eq!(R625HU_51B1C0_TABLE[6], 0x0051_B1C0);
        assert_eq!(R625HU_51B1C0_TABLE[0], 0x0051_A9A0);
        assert_eq!(R625HU_51B1C0_HEAP_HIT, 0x006D_3DB0);

        let mut w = [0u16; 0x30];
        for (i, v) in w.iter_mut().enumerate() {
            *v = 0x1000 + i as u16;
        }
        let old = w;
        w[20] = w[6];
        w[19] = w[7];
        w[22] = w[45];
        w[21] = w[44];
        assert_eq!(w[20], old[6]);
        assert_eq!(w[19], old[7]);
        assert_eq!(w[22], old[45]);
        assert_eq!(w[21], old[44]);
        // Offsets in bytes: 0x28<-0x0C, 0x26<-0x0E, 0x2C<-0x5A, 0x2A<-0x58.
        assert_eq!((20 * 2, 6 * 2), (0x28, 0x0C));
        assert_eq!((19 * 2, 7 * 2), (0x26, 0x0E));
        assert_eq!((22 * 2, 45 * 2), (0x2C, 0x5A));
        assert_eq!((21 * 2, 44 * 2), (0x2A, 0x58));
    }

    #[test]
    fn r625hu_550860_display_vtable_probe() {
        assert_pin(24);
        assert_eq!(R625HU_EAS[24], 0x0055_0860);
        assert_eq!(R625HU_SIZES[24], 73);
        assert_eq!(R625HU_550860_DEFAULT_THIS, 0x009E_D650);
        assert_eq!(R625HU_550860_OFF_VPTR, 0x448);
        assert_eq!(R625HU_550860_OFF_METHOD, 0x2C);
        assert_eq!(R625HU_550860_9EDA98, [0u32; 7]);
        assert_eq!(R625HU_550860_W, 640);
        assert_eq!(R625HU_550860_H, 480);

        fn model(
            this: Option<u32>,
            edx: u32,
            vptr: Option<u32>,
            method_result: u16,
            log: &mut Vec<String>,
        ) -> i32 {
            let ecx = this.unwrap_or(R625HU_550860_DEFAULT_THIS);
            log.push(format!("550c30({ecx:#x})"));
            match vptr {
                None => {
                    log.push(format!("deref {:#x}+448", ecx));
                    0
                }
                Some(vp) => {
                    let obj = vp;
                    let vtable = 0x9000u32;
                    let arg = u32::from(edx != 0);
                    log.push(format!("call [{vtable:#x}+2c]({obj:#x},0,{arg})"));
                    i32::from(method_result == 0)
                }
            }
        }
        let mut log = Vec::new();
        assert_eq!(model(None, 0, Some(0x7000), 0, &mut log), 1);
        assert_eq!(log[0], "550c30(0x9ed650)");
        let mut log = Vec::new();
        assert_eq!(model(Some(0x1000), 5, Some(0x7000), 1, &mut log), 0);
        assert_eq!(log[0], "550c30(0x1000)");
        let mut log = Vec::new();
        assert_eq!(model(Some(0x1000), 0, None, 0, &mut log), 0);
        assert_eq!(log.len(), 2);
    }

    #[test]
    fn r625hu_587e70_alloc_init() {
        assert_pin(25);
        assert_eq!(R625HU_EAS[25], 0x0058_7E70);
        assert_eq!(R625HU_SIZES[25], 73);
        assert_eq!(R625HU_587E70_CALLBACK, 0x0058_7D70);
        assert_eq!(R625HU_587E70_RET, 24);
        assert_eq!(R625HU_587E70_TABLE0, 0x00A1_1230);
        assert_eq!(R625HU_587E70_OBJ, 0x0536_EB20);
        assert_eq!(R625HU_587E70_ID, 0x4E7);
        assert_eq!(R625HU_587E70_INDEX, 7);
        assert_eq!(R625HU_9EF3B8_ID7, 1255);
        assert_eq!(R625HU_9EF3B8_STATE7, 1);
        assert_eq!(R625HU_587E70_CALLS.len(), 4);

        fn model(bl: u8, cl: u8, eax: u32) -> ([u8; 24], u32, u32) {
            let mut b = [0u8; 24];
            b[0..4].copy_from_slice(&0u32.to_le_bytes());
            b[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            b[8..12].copy_from_slice(&0u32.to_le_bytes());
            b[12..16].copy_from_slice(&eax.to_le_bytes());
            b[16..20].copy_from_slice(&0u32.to_le_bytes());
            b[20] = bl.wrapping_add(cl);
            b[21] = cl.wrapping_add(2);
            b[22] = bl;
            b[23] = cl;
            (b, R625HU_587E70_CALLBACK, R625HU_587E70_RET)
        }
        for (site, bl, cl) in R625HU_587E70_CALLS {
            let (b, cb, ret) = model(bl, cl, 0x1234_5678);
            assert_eq!(cb, 0x0058_7D70);
            assert_eq!(ret, 24);
            assert_eq!(&b[0..4], &0u32.to_le_bytes());
            assert_eq!(&b[4..8], &0xFFFF_FFFFu32.to_le_bytes());
            assert_eq!(&b[8..12], &0u32.to_le_bytes());
            assert_eq!(&b[12..16], &0x1234_5678u32.to_le_bytes());
            assert_eq!(&b[16..20], &0u32.to_le_bytes());
            assert_eq!(
                &b[20..24],
                &[bl.wrapping_add(cl), cl.wrapping_add(2), bl, cl]
            );
            assert!(site >= 0x0058_2ED3 && site <= 0x0058_31C6);
        }
        assert_eq!(
            R625HU_587E70_CALLS,
            [
                (0x0058_2ED3, 0, 0),
                (0x0058_2F66, 0, 1),
                (0x0058_3126, 1, 0),
                (0x0058_31C6, 1, 1)
            ]
        );

        fn lookup_564f18(id: u32, table_id: u32, table_state: u8) -> i32 {
            let idx = id & 0x1F;
            if table_state != 0 && table_id == id {
                idx as i32
            } else {
                -8
            }
        }
        assert_eq!(lookup_564f18(0x4E7, 1255, 1), 7);
        assert_eq!(lookup_564f18(0x4E7, 1255, 0), -8);
        assert_eq!(lookup_564f18(0x4E7, 1254, 1), -8);
    }
}
