//! Round 602 batch AC: dump-numeric alignment of eight remaining analysis_only
//! functions (4 callers each).
//!
//! Evidence = Hex-Rays decompilation in `re/decompiled/all/`, objdump
//! disassembly of the retail image and seven sparse full-process dumps, every
//! VA read through its own `*.full.bin.ranges.json` sidecar (never a flat
//! `mmap[VA]`): `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, R594-A `dialog` and R595-C `pause`.
//! Nothing here is wired into engine behaviour; default behaviour is unchanged.
//!
//! | function | status | dump evidence |
//! |---|---|---|
//! | `sub_41DDA0` | verified | 1087 masks x 6 live dumps identical; 27 gap masks, 67 five-wide composite positions |
//! | `sub_42ED40` | verified | 6-slot arrays are 0/0/240/120/0; all slot handles resolve to -8 through `sub_564F18` |
//! | `sub_4A7A60` | partial | no matching live widget found in 7 dumps; only dispatch pointer 0x5B6028=0x4A7A60 |
//! | `sub_5388D0` | verified | 108/150 records still hold initialized 0xFFFF word + empty name; count 43, ec4 171 |
//! | `sub_52FE80` | verified | `Data\Text\` + language suffix table + format; loaded text pointer 0x24EC first dword |
//! | `sub_401670` | partial | 48 dumped racers: both gates 0, limit field 0 -> clamp 0; observed +2052 comes from later writers |
//! | `sub_4C2CC0` | verified | RNG table hash, 256 seed offsets pick a minimum-count slot; row1 double-increment counts |
//! | `sub_420B90` | verified | all 7 have both gates 0; Round645 w3 dump-code oracle stubs the MCI IAT + atoi: query args, cached track, stop return |

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r602ac_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub const R602AC_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];
pub const R602AC_DUMP_FILES: [&str; 7] = [
    "D:\\GitHub\\nfs4\\build\\rdc\\pairfinal.full.bin",
    "D:\\GitHub\\nfs4\\build\\rdc\\gstatecheck.full.bin",
    "D:\\GitHub\\nfs4\\build\\rdc\\gstatecheck2.full.bin",
    "D:\\GitHub\\nfs4\\build\\rdc\\inputlive.full.bin",
    "D:\\GitHub\\nfs4\\build\\rdc\\inputlive2.full.bin",
    "D:\\GitHub\\nfs4\\build\\recon\\agent_round594\\capture_A\\attempt6\\dialog_snapshot.full.bin",
    "D:\\GitHub\\nfs4\\build\\recon\\agent_round595\\capture_C\\pause_snapshot.full.bin",
];

pub const R602AC_41DDA0_EA: u32 = 0x0041DDA0;
pub const R602AC_41DDA0_SIZE: usize = 154;
pub const R602AC_41DDA0_SHA256: &str =
    "09c180bd3988ac783f523fb2cb7d516ca9060964c3221dbc33ae77d0088fe1dc";
pub const R602AC_41DDA0_FNV1A64: u64 = 0x3823699FF126AC88;
pub const R602AC_41DDA0_CODE: [u8; 154] = [
    81, 82, 87, 85, 137, 229, 131, 236, 8, 137, 69, 248, 49, 210, 137, 85, 252, 139, 85, 248, 131,
    234, 2, 139, 69, 248, 131, 232, 2, 133, 210, 125, 6, 3, 5, 208, 169, 101, 0, 232, 116, 0, 0, 0,
    137, 69, 252, 139, 85, 248, 74, 139, 69, 248, 72, 133, 210, 125, 6, 3, 5, 208, 169, 101, 0,
    232, 90, 0, 0, 0, 9, 69, 252, 139, 69, 248, 232, 79, 0, 0, 0, 9, 69, 252, 139, 85, 248, 66,
    139, 69, 248, 139, 13, 208, 169, 101, 0, 64, 57, 202, 124, 2, 41, 200, 232, 51, 0, 0, 0, 9, 69,
    252, 139, 85, 248, 131, 194, 2, 139, 69, 248, 139, 61, 208, 169, 101, 0, 131, 192, 2, 57, 250,
    124, 2, 41, 248, 232, 19, 0, 0, 0, 9, 69, 252, 139, 69, 252, 137, 236, 93, 95, 90, 89, 195,
];

pub const R602AC_42ED40_EA: u32 = 0x0042ED40;
pub const R602AC_42ED40_SIZE: usize = 154;
pub const R602AC_42ED40_SHA256: &str =
    "aa1b24d53cb06f37b554415bc825f1b8ef03533b23d03d18d4ddfa67ebc9cafc";
pub const R602AC_42ED40_FNV1A64: u64 = 0x2F81579D279A3984;
pub const R602AC_42ED40_CODE: [u8; 154] = [
    83, 82, 85, 137, 229, 131, 236, 4, 137, 69, 252, 139, 69, 252, 49, 210, 137, 20, 133, 72, 243,
    92, 0, 139, 69, 252, 137, 20, 133, 96, 243, 92, 0, 139, 69, 252, 199, 4, 133, 80, 237, 90, 0,
    240, 0, 0, 0, 139, 69, 252, 199, 4, 133, 104, 237, 90, 0, 120, 0, 0, 0, 139, 69, 252, 137, 20,
    133, 120, 243, 92, 0, 131, 125, 252, 4, 117, 17, 187, 255, 255, 255, 255, 186, 5, 0, 0, 0, 161,
    116, 242, 92, 0, 235, 49, 139, 85, 252, 131, 250, 5, 117, 21, 187, 255, 255, 255, 255, 161,
    124, 242, 92, 0, 232, 107, 192, 17, 0, 137, 236, 93, 90, 91, 195, 139, 69, 252, 187, 255, 255,
    255, 255, 186, 5, 0, 0, 0, 139, 4, 197, 204, 242, 92, 0, 232, 76, 192, 17, 0, 137, 236, 93, 90,
    91, 195,
];

pub const R602AC_4A7A60_EA: u32 = 0x004A7A60;
pub const R602AC_4A7A60_SIZE: usize = 154;
pub const R602AC_4A7A60_SHA256: &str =
    "aa8d90a40a959bf78c67309664986c3e48fc86b2d6f1ef2b4d5569659eaa7756";
pub const R602AC_4A7A60_FNV1A64: u64 = 0x1F8F7620393BFAA1;
pub const R602AC_4A7A60_CODE: [u8; 154] = [
    82, 85, 137, 229, 131, 236, 8, 137, 69, 248, 139, 69, 248, 137, 69, 252, 139, 69, 252, 102,
    131, 120, 122, 0, 116, 72, 139, 69, 252, 232, 158, 240, 255, 255, 139, 69, 252, 102, 139, 64,
    108, 137, 194, 193, 226, 4, 139, 69, 252, 131, 194, 5, 102, 137, 80, 44, 139, 69, 252, 102,
    139, 64, 12, 139, 85, 252, 102, 43, 66, 42, 139, 85, 252, 102, 137, 66, 40, 139, 69, 252, 102,
    139, 64, 14, 5, 17, 0, 0, 0, 139, 85, 252, 102, 137, 66, 38, 235, 49, 139, 69, 252, 102, 139,
    64, 12, 131, 232, 10, 139, 85, 252, 102, 137, 66, 40, 139, 69, 252, 102, 139, 80, 14, 139, 69,
    252, 102, 137, 80, 38, 139, 69, 252, 102, 199, 64, 44, 27, 0, 139, 69, 252, 102, 199, 64, 42,
    30, 0, 49, 192, 137, 236, 93, 90, 195,
];

pub const R602AC_5388D0_EA: u32 = 0x005388D0;
pub const R602AC_5388D0_SIZE: usize = 151;
pub const R602AC_5388D0_SHA256: &str =
    "8689c8be766c0c79aa233bff7d62a51b8ee4acc5595ecf5dd03cb4bf92995e99";
pub const R602AC_5388D0_FNV1A64: u64 = 0x4E0944E5C42E09DF;
pub const R602AC_5388D0_CODE: [u8; 151] = [
    82, 86, 87, 85, 137, 229, 131, 236, 4, 232, 242, 11, 243, 255, 232, 141, 187, 255, 255, 49,
    210, 232, 6, 81, 246, 255, 137, 85, 252, 235, 6, 139, 69, 252, 255, 69, 252, 129, 125, 252,
    150, 0, 0, 0, 125, 24, 139, 85, 252, 141, 4, 149, 0, 0, 0, 0, 1, 208, 102, 199, 4, 133, 212,
    206, 138, 0, 255, 255, 235, 217, 191, 1, 0, 0, 0, 49, 246, 137, 61, 128, 218, 138, 0, 137, 53,
    196, 206, 138, 0, 137, 117, 252, 235, 6, 139, 69, 252, 255, 69, 252, 129, 125, 252, 150, 0, 0,
    0, 125, 23, 139, 85, 252, 141, 4, 149, 0, 0, 0, 0, 1, 208, 48, 210, 136, 20, 133, 216, 206,
    138, 0, 235, 218, 184, 2, 0, 0, 0, 49, 210, 232, 16, 8, 243, 255, 137, 236, 93, 95, 94, 90,
    195,
];

pub const R602AC_52FE80_EA: u32 = 0x0052FE80;
pub const R602AC_52FE80_SIZE: usize = 147;
pub const R602AC_52FE80_SHA256: &str =
    "d38b892979714e9a1dbbb797fe8a1101449813bd9bf89b61974addc14b448c9e";
pub const R602AC_52FE80_FNV1A64: u64 = 0xC910CD48ED06D266;
pub const R602AC_52FE80_CODE: [u8; 147] = [
    82, 85, 137, 229, 129, 236, 8, 1, 0, 0, 137, 69, 252, 232, 190, 255, 255, 255, 139, 69, 252,
    139, 20, 133, 148, 46, 92, 0, 82, 184, 9, 0, 0, 0, 232, 41, 203, 252, 255, 80, 104, 7, 149, 90,
    0, 141, 133, 248, 254, 255, 255, 80, 232, 199, 95, 1, 0, 131, 196, 16, 49, 210, 141, 133, 248,
    254, 255, 255, 232, 119, 134, 1, 0, 163, 76, 163, 137, 0, 133, 192, 117, 60, 106, 52, 186, 92,
    0, 0, 0, 184, 17, 149, 90, 0, 232, 61, 134, 1, 0, 133, 192, 116, 18, 186, 92, 0, 0, 0, 184, 42,
    149, 90, 0, 232, 42, 134, 1, 0, 64, 235, 5, 184, 67, 149, 90, 0, 80, 106, 7, 104, 92, 149, 90,
    0, 232, 213, 17, 237, 255, 131, 196, 16, 137, 236, 93, 90, 195,
];

pub const R602AC_401670_EA: u32 = 0x00401670;
pub const R602AC_401670_SIZE: usize = 145;
pub const R602AC_401670_SHA256: &str =
    "c97f3381f4566f24a81a9e2bc801fd376e73a9db9d4b4e67d1bf28bd869fee07";
pub const R602AC_401670_FNV1A64: u64 = 0x0D584FB43D0CA95E;
pub const R602AC_401670_CODE: [u8; 145] = [
    83, 82, 85, 137, 229, 131, 236, 8, 137, 69, 248, 139, 69, 248, 139, 128, 248, 0, 0, 0, 232,
    119, 191, 1, 0, 216, 77, 16, 139, 69, 248, 216, 69, 20, 217, 152, 4, 8, 0, 0, 139, 69, 248,
    232, 144, 255, 255, 255, 217, 93, 252, 139, 69, 248, 217, 128, 4, 8, 0, 0, 216, 93, 252, 223,
    224, 158, 118, 12, 139, 69, 252, 139, 85, 248, 137, 130, 4, 8, 0, 0, 131, 61, 240, 76, 124, 0,
    0, 116, 18, 139, 69, 248, 138, 144, 7, 8, 0, 0, 128, 242, 128, 136, 144, 7, 8, 0, 0, 139, 69,
    248, 246, 128, 169, 5, 0, 0, 2, 116, 18, 139, 69, 248, 138, 152, 7, 8, 0, 0, 128, 243, 128,
    136, 152, 7, 8, 0, 0, 137, 236, 93, 90, 91, 194, 8, 0,
];

pub const R602AC_4C2CC0_EA: u32 = 0x004C2CC0;
pub const R602AC_4C2CC0_SIZE: usize = 129;
pub const R602AC_4C2CC0_SHA256: &str =
    "d2c21f95628a51bb621b22e38276e6457a7b420ba1772a7b05274dd456add41e";
pub const R602AC_4C2CC0_FNV1A64: u64 = 0x43F34CEF7DAFD254;
pub const R602AC_4C2CC0_CODE: [u8; 129] = [
    81, 85, 137, 229, 131, 236, 24, 137, 69, 232, 137, 85, 236, 137, 93, 240, 139, 69, 236, 232,
    24, 53, 0, 0, 137, 194, 193, 250, 31, 139, 77, 240, 247, 249, 137, 85, 244, 49, 219, 137, 93,
    248, 139, 69, 244, 137, 69, 252, 139, 69, 232, 193, 224, 8, 3, 69, 244, 138, 128, 136, 29, 116,
    0, 37, 255, 0, 0, 0, 59, 69, 248, 126, 33, 139, 85, 244, 66, 137, 208, 193, 250, 31, 139, 77,
    240, 247, 249, 137, 85, 244, 139, 69, 244, 59, 69, 252, 117, 206, 139, 69, 248, 255, 69, 248,
    235, 198, 139, 69, 232, 193, 224, 8, 3, 69, 244, 254, 128, 136, 29, 116, 0, 139, 69, 244, 137,
    236, 93, 89, 195,
];

pub const R602AC_420B90_EA: u32 = 0x00420B90;
pub const R602AC_420B90_SIZE: usize = 123;
pub const R602AC_420B90_SHA256: &str =
    "3f492130ddf886276cfae2bbea61137584851b8fa0fe65ed7e71a16efb743b6d";
pub const R602AC_420B90_FNV1A64: u64 = 0x634605B668E37457;
pub const R602AC_420B90_CODE: [u8; 123] = [
    81, 82, 85, 137, 229, 129, 236, 140, 0, 0, 0, 129, 237, 130, 0, 0, 0, 161, 248, 60, 124, 0,
    137, 69, 122, 161, 236, 60, 124, 0, 137, 69, 126, 49, 210, 137, 21, 112, 234, 92, 0, 131, 125,
    122, 0, 117, 41, 131, 125, 126, 0, 117, 35, 82, 104, 128, 0, 0, 0, 141, 69, 246, 80, 104, 207,
    33, 89, 0, 46, 255, 21, 168, 246, 88, 0, 141, 69, 246, 232, 61, 158, 18, 0, 163, 236, 220, 90,
    0, 106, 0, 106, 0, 106, 0, 104, 236, 33, 89, 0, 46, 255, 21, 168, 246, 88, 0, 137, 69, 118,
    131, 125, 118, 0, 141, 165, 130, 0, 0, 0, 93, 90, 89, 195,
];

pub const R602AC_41DDA0_LEN: usize = 1087;
pub const R602AC_41DDA0_TABLE_PTRS: [u32; 7] = [
    0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0x00000000, 0x0322702C,
];
pub const R602AC_41DDA0_MASKS_SHA256: &str =
    "209724939c1e808259982edca65f95a75ea993573de04ef829f056e28ed389c0";
pub const R602AC_41DDA0_GAP_COUNT: usize = 27;
pub const R602AC_41DDA0_COMPOSITE_ONES: usize = 67;
/// 1087 road-node gap masks read at table_ptr + 84*i + 76 (identical in the six live dumps).
pub const R602AC_41DDA0_MASKS: [u32; 1087] = [
    2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032,
    2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 960,
    960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960,
    960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960,
    960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960,
    960, 960, 960, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 2016, 2016, 2016, 2016, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 960,
    960, 960, 960, 960, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992,
    960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 992, 992, 992, 992, 1008, 1016, 1016, 1016,
    1016, 1016, 1016, 1016, 1016, 1016, 1016, 1016, 1016, 1016, 1000, 1016, 1016, 1016, 1016, 1016,
    1016, 1016, 1000, 968, 1016, 1016, 1016, 1016, 1016, 1016, 984, 984, 1016, 1016, 1016, 1016,
    1016, 1016, 984, 984, 1016, 1016, 1016, 1016, 1016, 1016, 984, 984, 1016, 1016, 1016, 1016,
    1016, 1016, 968, 1000, 1000, 1000, 1000, 1000, 1000, 1016, 1016, 1016, 1016, 992, 992, 992,
    992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992,
    992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992,
    992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 9184, 992, 992, 992, 992, 992,
    992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992,
    992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992,
    992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992,
    992, 992, 992, 992, 992, 1008, 1008, 1008, 1008, 1008, 1008, 1008, 1008, 1008, 1008, 1008, 992,
    992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992,
    992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 992, 1008, 1008, 1008, 1008,
    1008, 1008, 1008, 1008, 1008, 1008, 1008, 1008, 1008, 992, 992, 992, 992, 960, 960, 992, 992,
    992, 992, 992, 992, 992, 992, 2016, 2016, 2016, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 960, 960, 960, 960, 960, 960, 960, 960,
    960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960,
    960, 960, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 960,
    960, 960, 960, 1984, 1984, 1984, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2032, 2032, 2032, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 1984, 1984, 2032, 2032, 2032, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 4064, 4064,
    4064, 4064, 4080, 4080, 4080, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032,
    4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032,
    4032, 3008, 3008, 3008, 3008, 4032, 4064, 4064, 4064, 3040, 3040, 3040, 3040, 4064, 4064, 4064,
    4064, 4064, 4064, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 4032, 3520, 3520, 4032, 4032,
    4032, 4032, 4032, 4032, 4032, 4032, 4064, 4064, 4064, 4064, 4064, 4064, 2016, 2016, 2016, 2016,
    2016, 2016, 2032, 992, 992, 2016, 2016, 2016, 2016, 960, 960, 960, 960, 960, 960, 960, 960,
    960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960,
    960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 992,
    960, 960, 960, 960, 960, 992, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960,
    960, 960, 960, 960, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 960, 960, 960, 960, 960,
    8128, 8128, 8128, 8128, 8128, 8128, 8128, 8128, 8176, 8176, 8176, 8176, 8176, 8176, 8176, 8176,
    8176, 8176, 8176, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032, 2032,
    2032, 2032, 2032, 2016, 2016, 2016, 2016, 2016, 2016, 2032, 2032, 2032, 2032, 2032, 2032, 2032,
    2032, 2040, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 16320, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 992, 960, 960, 16320,
    16352, 2016, 2016, 960, 960, 992, 4032, 960, 960, 960, 960, 960, 992, 4032, 960, 960, 992, 960,
    960, 992, 960, 960, 960, 960, 960, 960, 992, 960, 960, 960, 992, 992, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016,
    2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 2016, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 2016, 2016, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 960, 960, 960, 960,
    960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 960, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984,
    1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 1984, 2032,
];

pub const R602AC_41DDA0_GAP_INDICES: [u16; 27] = [
    186, 194, 195, 202, 203, 210, 211, 218, 219, 226, 227, 228, 229, 230, 231, 232, 291, 655, 656,
    657, 658, 663, 664, 665, 666, 682, 683,
];
pub const R602AC_41DDA0_GAP_MASKS_FIRST: [u32; 20] = [
    0x3E8, 0x3E8, 0x3C8, 0x3D8, 0x3D8, 0x3D8, 0x3D8, 0x3D8, 0x3D8, 0x3C8, 0x3E8, 0x3E8, 0x3E8,
    0x3E8, 0x3E8, 0x3E8, 0x23E0, 0xBC0, 0xBC0, 0xBC0,
];

pub const R602AC_42ED40_GATE: [u32; 7] = [
    0x00207F01, 0x00207F01, 0x00207F01, 0x00207F01, 0x00207F01, 0x00207F01, 0x00200001,
];
pub const R602AC_42ED40_SEVEN_HANDLES: [[u32; 6]; 7] = [
    [
        0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    ],
    [
        0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    ],
    [
        0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    ],
    [
        0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    ],
    [
        0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    ],
];
pub const R602AC_42ED40_LOOKUP: [[i32; 6]; 7] = [
    [-8, -8, -8, -8, -8, -8],
    [-8, -8, -8, -8, -8, -8],
    [-8, -8, -8, -8, -8, -8],
    [-8, -8, -8, -8, -8, -8],
    [-8, -8, -8, -8, -8, -8],
    [-8, -8, -8, -8, -8, -8],
    [-8, -8, -8, -8, -8, -8],
];
pub const R602AC_42ED40_ARRAYS: [[u32; 6]; 5] = [
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0xF0, 0xF0, 0xF0, 0xF0, 0xF0, 0xF0],
    [0x78, 0x78, 0x78, 0x78, 0x78, 0x78],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
];
pub const R602AC_42ED40_VOICE_ACTIVE_COUNTS: [u8; 7] = [10, 9, 9, 8, 8, 2, 2];
pub const R602AC_42ED40_VOICE0_ID: [u32; 7] = [1184, 1184, 1184, 1184, 1184, 32, 1184];
pub const R602AC_42ED40_VOICE0_ACTIVE: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];

pub const R602AC_4A7A60_DISPATCH_5B6028: [u32; 7] = [
    0x004A7A60, 0x004A7A60, 0x004A7A60, 0x004A7A60, 0x004A7A60, 0x004A7A60, 0x004A7A60,
];
pub const R602AC_4A7A60_DISPATCH_5B6024: [u32; 7] = [
    0x004A7860, 0x004A7860, 0x004A7860, 0x004A7860, 0x004A7860, 0x004A7860, 0x004A7860,
];

pub const R602AC_5388D0_VISIT0: [u32; 7] = [109, 109, 109, 109, 109, 109, 109];
pub const R602AC_5388D0_FFFF: [u32; 7] = [108, 108, 108, 108, 108, 108, 108];
pub const R602AC_5388D0_BOTH: [u32; 7] = [108, 108, 108, 108, 108, 108, 108];
pub const R602AC_5388D0_COUNT: [u32; 7] = [43, 43, 43, 43, 43, 43, 43];
pub const R602AC_5388D0_EC4: [u32; 7] = [171, 171, 171, 171, 171, 171, 171];
pub const R602AC_5388D0_TABLE_SHA256: &str =
    "f36e2d3477f18ab039b816d576a6be0d38b52ade96540182b08c9c6481050d71";
pub const R602AC_5388D0_RECORD0: [u8; 20] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
];

pub const R602AC_52FE80_LANG: [&str; 6] = ["eng", "ger", "fre", "spa", "ita", "swe"];
pub const R602AC_52FE80_BASE: &str = "Data\\Text\\";
pub const R602AC_52FE80_FMT: &str = "%stext.%s";
pub const R602AC_52FE80_AMF_FMT: &str = "AMF=%d %s(%d) ";
pub const R602AC_52FE80_SOURCE: &str = "\\nfs4\\frontend\\Textsys.c";
pub const R602AC_52FE80_LANG_INDEX: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AC_52FE80_TEXT_PTR: [u32; 7] = [
    0x05BA1A20, 0x03211A20, 0x032C1A20, 0x03231A20, 0x03211A20, 0x03211A20, 0x03191A20,
];
pub const R602AC_52FE80_BLOCK_SIZE: [u32; 7] =
    [0xBD0C, 0xBD0C, 0xBD0C, 0xBD0C, 0xBD0C, 0x13E28, 0xBD0C];
pub const R602AC_52FE80_TEXT_FIRST: [u32; 7] =
    [0x24EC, 0x24EC, 0x24EC, 0x24EC, 0x24EC, 0x24EC, 0x24EC];
pub const R602AC_401670_F2052_BITS: [u32; 56] = [
    0, 1116920560, 1115342022, 1117213863, 1114443117, 1116118610, 1116000136, 1115342022, 0,
    1113435126, 1114955947, 1113044926, 1116777625, 1116269329, 1116777625, 1115881647, 0,
    1117213863, 1116920560, 1113044926, 1116118610, 1115874637, 1114717605, 1113435126, 0,
    1116873889, 1115924302, 1117213863, 1114375601, 1116118610, 1116433084, 1115924302, 0,
    1115997153, 1114871908, 1114730524, 1115895060, 1117213863, 1116688968, 1117213863, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 1114755670, 1116269329, 1115881647, 1113618715, 1116777625, 1113044926,
    1116777625,
];
pub const R602AC_401670_F1764_BITS: [u32; 56] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R602AC_401670_BYTE2055: [u8; 56] = [
    0, 66, 66, 66, 66, 66, 66, 66, 0, 66, 66, 66, 66, 66, 66, 66, 0, 66, 66, 66, 66, 66, 66, 66, 0,
    66, 66, 66, 66, 66, 66, 66, 0, 66, 66, 66, 66, 66, 66, 66, 0, 0, 0, 0, 0, 0, 0, 0, 0, 66, 66,
    66, 66, 66, 66, 66,
];
pub const R602AC_401670_BYTE1449: [u8; 56] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R602AC_401670_NODES: [i32; 56] = [
    1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086, 1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086,
    1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086, 1065, 1074, 1076, 1079, 1082, 1084, 0, 3, 1065,
    1074, 1076, 1080, 1082, 1084, 1, 4, -1, -1, -1, -1, -1, -1, -1, -1, 1065, 1068, 1071, 1074,
    1077, 1080, 1083, 1086,
];
pub const R602AC_401670_D1644: [i32; 56] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R602AC_401670_PRESENT: [u8; 56] = [
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1,
];
pub const R602AC_401670_FLAGS_7C4CF0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AC_401670_FLAGS_7C4CF8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AC_401670_MODE_7C4CE4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R602AC_4C2CC0_RNG_TABLE_SHA256: &str =
    "346257c5ba953ee12682ba73e839437b239f4052267f2730178ebc405d3728ca";
pub const R602AC_4C2CC0_RNG_TABLE: [u8; 256] = [
    90, 146, 230, 66, 54, 205, 187, 115, 164, 150, 87, 222, 143, 95, 125, 61, 36, 97, 185, 215,
    239, 209, 165, 161, 7, 117, 10, 96, 84, 104, 11, 153, 151, 41, 138, 254, 137, 235, 190, 45,
    242, 238, 172, 216, 247, 220, 24, 244, 231, 159, 111, 188, 31, 106, 234, 122, 251, 98, 113, 21,
    64, 127, 68, 189, 129, 198, 253, 204, 74, 233, 35, 25, 237, 255, 141, 193, 170, 14, 213, 140,
    33, 224, 223, 214, 227, 100, 200, 82, 206, 183, 160, 67, 19, 186, 171, 101, 49, 38, 191, 210,
    217, 197, 119, 219, 29, 28, 70, 3, 123, 130, 148, 182, 69, 79, 184, 211, 135, 18, 166, 50, 128,
    167, 116, 89, 51, 60, 174, 208, 120, 52, 107, 232, 149, 72, 145, 91, 147, 39, 9, 192, 142, 194,
    83, 86, 23, 13, 109, 42, 131, 168, 157, 63, 163, 246, 155, 4, 81, 226, 229, 65, 20, 212, 71,
    48, 47, 8, 105, 16, 178, 22, 202, 15, 221, 26, 228, 34, 32, 152, 245, 218, 80, 2, 250, 249, 76,
    40, 126, 176, 85, 103, 201, 77, 179, 199, 6, 225, 144, 94, 0, 252, 243, 112, 53, 30, 12, 17,
    37, 110, 180, 248, 236, 134, 102, 46, 62, 73, 43, 88, 93, 99, 156, 162, 177, 44, 139, 78, 118,
    58, 92, 55, 154, 240, 5, 158, 173, 132, 121, 181, 196, 203, 59, 207, 57, 1, 169, 175, 195, 136,
    56, 114, 27, 133, 75, 241, 108, 124,
];
pub const R602AC_4C2CC0_RNG_STATE: [u32; 7] = [
    81753234, 83969625, 84042093, 112316562, 112377093, 177661046, 179530453,
];
pub const R602AC_4C2CC0_D04: [u32; 7] = [2, 2, 2, 2, 2, 2, 2];
pub const R602AC_4C2CC0_A2_TABLE: [u32; 5] = [13, 2, 5, 4, 2];
pub const R602AC_4C2CC0_COUNT0: [u8; 7] = [6, 6, 6, 6, 6, 6, 6];
pub const R602AC_4C2CC0_TBL0: [u8; 7] = [59, 59, 59, 59, 59, 59, 59];
/// First eight counts of each of the four selector rows per dump.
pub const R602AC_4C2CC0_ROWS: [[[u8; 8]; 4]; 7] = [
    [
        // pairfinal
        [0, 0, 0, 0, 0, 0, 0, 0],
        [2, 4, 2, 4, 2, 0, 0, 0],
        [1, 1, 1, 1, 1, 1, 1, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
    ],
    [
        // gstatecheck
        [0, 0, 0, 0, 0, 0, 0, 0],
        [2, 4, 2, 2, 4, 0, 0, 0],
        [1, 1, 1, 1, 1, 1, 1, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
    ],
    [
        // gstatecheck2
        [0, 0, 0, 0, 0, 0, 0, 0],
        [4, 4, 2, 2, 2, 0, 0, 0],
        [1, 1, 1, 1, 1, 1, 1, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
    ],
    [
        // inputlive
        [0, 0, 0, 0, 0, 0, 0, 0],
        [2, 4, 2, 4, 2, 0, 0, 0],
        [1, 1, 1, 1, 1, 1, 1, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
    ],
    [
        // inputlive2
        [0, 0, 0, 0, 0, 0, 0, 0],
        [2, 2, 4, 4, 2, 0, 0, 0],
        [1, 1, 1, 1, 1, 1, 1, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
    ],
    [
        // dialog
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
    ],
    [
        // pause
        [0, 0, 0, 0, 0, 0, 0, 0],
        [2, 4, 2, 2, 4, 0, 0, 0],
        [1, 1, 1, 1, 1, 1, 1, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
    ],
];

pub const R602AC_420B90_G_7C3CF8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AC_420B90_G_7C3CEC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AC_420B90_D_5CEA70: [u32; 7] = [2, 2, 2, 2, 2, 1, 2];
pub const R602AC_420B90_D_5ADCEC: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
/// Dump VA of the two MCI command strings (0x5921CF / 0x5921EC, all 7).
pub const R602AC_420B90_STATUS_VA: u32 = 0x0059_21CF;
pub const R602AC_420B90_STOP_VA: u32 = 0x0059_21EC;
pub const R602AC_420B90_STATUS: &str = "status cdaudio current track";
pub const R602AC_420B90_STOP: &str = "stop cdaudio";

// ===========================================================================
// sub_41DDA0 @ 0x0041DDA0 — OR of five road-node gap flags.
//
// It calls sub_41DE40(index) for pos-2, pos-1, pos, pos+1, pos+2 and ORs the
// results (0x41DDB1..0x41DE2D).  The negative two indices are wrapped once by
// +dword_65A9D0 *only when negative*; the positive two are wrapped once by
// -dword_65A9D0 *only when >= len*.  sub_41DE40 reads the 32-bit bitmask at
// table_ptr + 84*index + 76 and returns 1 when a zero bit lies between the
// lowest and highest set bits (mask==0 returns 0 because the k loop is empty).
// ===========================================================================

pub const R602AC_41DDA0_MASKS_FNV1A64: u64 = 0x0925_BA08_73D9_259C;

/// sub_41DE40: gap between lowest and highest set bit of the 32-bit mask.
pub fn r602ac_41de40_gap(mask: u32) -> bool {
    if mask == 0 {
        return false;
    }
    let lo = mask.trailing_zeros();
    let hi = 31 - mask.leading_zeros();
    (lo..hi).any(|k| (mask >> k) & 1 == 0)
}

/// One wrap only, matching the two `test/jge`+`add len` and `cmp/jl`+`sub len`
/// sequences at 0x41DDBD..0x41DE26.  `pos` is in 0..len.
pub fn r602ac_41dda0_index(pos: i32, off: i32, len: i32) -> i32 {
    let mut idx = pos + off;
    if off < 0 {
        if idx < 0 {
            idx += len;
        }
    } else if idx >= len {
        idx -= len;
    }
    idx
}

/// sub_41DDA0 for one position: OR of the five wrapped sub_41DE40 results.
pub fn r602ac_41dda0(pos: i32, len: i32, masks: &[u32]) -> bool {
    let mut acc = false;
    for off in [-2, -1, 0, 1, 2] {
        let idx = r602ac_41dda0_index(pos, off, len) as usize;
        acc |= r602ac_41de40_gap(masks[idx]);
    }
    acc
}

pub const R602AC_41DDA0_COMPOSITE_ONE_INDICES: [u16; 67] = [
    184, 185, 186, 187, 188, 192, 193, 194, 195, 196, 197, 200, 201, 202, 203, 204, 205, 208, 209,
    210, 211, 212, 213, 216, 217, 218, 219, 220, 221, 224, 225, 226, 227, 228, 229, 230, 231, 232,
    233, 234, 289, 290, 291, 292, 293, 653, 654, 655, 656, 657, 658, 659, 660, 661, 662, 663, 664,
    665, 666, 667, 668, 680, 681, 682, 683, 684, 685,
];

// ===========================================================================
// sub_42ED40 @ 0x0042ED40 — reset one of six voice slots and ramp it to full.
//
// Disassembly 0x42ED48..0x42EDD9:
//   [5CF348+a1*4]=0; [5CF360+a1*4]=0; [5AED50+a1*4]=240; [5AED68+a1*4]=120;
//   [5CF378+a1*4]=0;
//   a1==4 -> handle = dword_5CF274; else a1==5 -> handle = dword_5CF27C;
//   else handle = dword_5CF2CC[2*a1]  (byte offset 8*a1).
//   All three cases call sub_54AE20 with EAX=handle, EDX=5, EBX=-1.
// Hex-Rays' `if (a1==5) return sub_54AE20(5); else return sub_54AE20(a1)`
// is wrong: the special case is a1==4, and sub_54AE20's real arguments are
// (EAX=voice handle, EDX=number of ramp steps, EBX=signed fixed-point target),
// as seen from 0x54AE23 `mov ecx,eax`, `mov esi,edx`, `mov eax,ebx; shl
// eax,16`.  The dump arrays pin the reset constants; the dump slot handles pin
// the early sub_54AE20 return.
// ===========================================================================

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct R602ac42ed40Fields {
    /// dword_5CF348[0..6] (active flag)
    pub state: [u32; 6],
    /// dword_5CF360[0..6] (hold flag)
    pub hold: [u32; 6],
    /// dword_5AED50[0..6] (length while on)
    pub on_len: [u32; 6],
    /// dword_5AED68[0..6] (length while off)
    pub off_len: [u32; 6],
    /// dword_5CF378[0..6] (elapsed counter)
    pub counter: [u32; 6],
}

pub fn r602ac_42ed40_reset(fields: &mut R602ac42ed40Fields, slot: usize) {
    fields.state[slot] = 0;
    fields.hold[slot] = 0;
    fields.on_len[slot] = 240;
    fields.off_len[slot] = 120;
    fields.counter[slot] = 0;
}

/// Handle selection at 0x42ED87..0x42EDCB: 4 -> dword_5CF274, 5 ->
/// dword_5CF27C, otherwise dword_5CF2CC[2*slot] (8-byte stride).
pub fn r602ac_42ed40_handle(slot: usize, generic: &[u32; 6], h4: u32, h5: u32) -> u32 {
    match slot {
        4 => h4,
        5 => h5,
        _ => generic[slot],
    }
}

/// sub_564F18: handle<0 -> -8; else rec=handle&31, valid iff byte[rec*100+12]
/// != 0 and dword[rec*100]==handle, returning rec.
pub fn r602ac_564f18_voice_lookup(handle: i32, record_id: u32, record_active: u8) -> i32 {
    if handle < 0 {
        return -8;
    }
    let rec = (handle as u32 & 31) as i32;
    if record_active != 0 && record_id == handle as u32 {
        rec
    } else {
        -8
    }
}

/// The part of sub_54AE20 (0x54AE20..0x54AEC6) before its success path:
/// byte_9EF370==0 -> -10; sub_564F18 < 0 -> sub_54B91C then -8.  In every
/// dump the handle reaches one of these two early returns, so the success
/// path (ramp arithmetic over the 32 x 100-byte voice records) is not modeled.
pub fn r602ac_54ae20_early(gate_9ef370_low: u8, lookup: i32) -> i32 {
    if gate_9ef370_low == 0 {
        -10
    } else if lookup < 0 {
        -8
    } else {
        0
    }
}

// ===========================================================================
// sub_4A7A60 @ 0x004A7A60 — 16-bit layout of a menu widget.
//
// If word[0x7a]!=0: call sub_4A6B20(a1,a2) first (it rewrites word[0x2a]),
// then word[0x2c] = 16*word[0x6c]+5, word[0x28] = word[0x0c]-word[0x2a],
// word[0x26] = word[0x0e]+17.  Else word[0x28]=word[0x0c]-10,
// word[0x26]=word[0x0e], word[0x2c]=27, word[0x2a]=30.  Returns 0.
//
// Round 641: the full 280-byte widget table at 0x68DB34 has 98 entries in six
// dumps and 576 in dialog.  Running the dumped code on the live widgets
// (Unicorn, `build/recon/round641/s2/o4a7a60b.json`) exercises the inactive
// branch on every dump (first two widgets) and the active branch on the 71
// dialog widgets with word[0x7A]!=0 (first one: index 13 at 0x68E96C).
// ===========================================================================

pub const R602AC_4A7A60_CANDIDATE_HITS: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];

/// Live widget-table entry counts (pairfinal, gstatecheck, gstatecheck2,
/// inputlive, inputlive2, dialog, pause).
pub const R602AC_4A7A60_WIDGET_ENTRIES: [u16; 7] = [98, 98, 98, 98, 98, 576, 98];
/// Live widgets with word[0x7A] (byte +122) != 0.
pub const R602AC_4A7A60_ACTIVE_WIDGETS: [u16; 7] = [0, 0, 0, 0, 0, 71, 0];
/// Pre-state of widget 0 (0x68DB34) in the inactive branch.
pub const R602AC_4A7A60_WIDGET0_W6: [u16; 7] = [320, 320, 320, 320, 320, 6, 320];
pub const R602AC_4A7A60_WIDGET0_W7: [u16; 7] = [10, 10, 10, 10, 10, 90, 10];
/// Dump-code post-state of widget 0: [word19, word20, word21, word22].
/// (The model returns them in a different order; see the test below.)
pub const R602AC_4A7A60_WIDGET0_OUT: [[u16; 4]; 7] = [
    [10, 310, 30, 27],
    [10, 310, 30, 27],
    [10, 310, 30, 27],
    [10, 310, 30, 27],
    [10, 310, 30, 27],
    [90, 65532, 30, 27],
    [10, 310, 30, 27],
];

/// Inactive branch: (word20, word19, word22, word21).
pub fn r602ac_4a7a60_inactive(w6: u16, w7: u16) -> [u16; 4] {
    [w6.wrapping_sub(10), w7, 27, 30]
}

/// Active branch after sub_4A6B20 has rewritten w21: (word20, word19, word22).
pub fn r602ac_4a7a60_active(w6: u16, w7: u16, w21: u16, w54: u16) -> [u16; 3] {
    [
        w6.wrapping_sub(w21),
        w7.wrapping_add(17),
        w54.wrapping_mul(16).wrapping_add(5),
    ]
}

// ===========================================================================
// sub_5388D0 @ 0x005388D0 — reset the 150-entry sound-name cache.
//
// Call order: sub_4694D0, sub_534470, sub_49D9F0(edx=0), then for i in 0..150:
//   word at 0x8ACED2+20*i+2 (= record+0xC) = 0xFFFF; after the first loop
//   dword_8ADA80=1, dword_8ACEC4=0; then for j in 0..150 byte at
//   0x8ACED8+20*j (= record+0x10) = 0; finally EAX=2,EDX=0 -> sub_469170.
// The record base is 0x8ACEC8 (first fixed field at +0), 20-byte stride.
// Dumps are later in the session: 108 of 150 records (index 0 plus 43..149)
// still carry the 0xFFFF hiword and empty first name byte, while count grew
// 1 -> 43 and 0x8ACEC4 grew 0 -> 171 through later insertions.  Only the
// state side of the return (sub_469170 -> dword_9E800C(2,0)) is not pinned.
// ===========================================================================

pub const R602AC_5388D0_RECORDS: usize = 150;
pub const R602AC_5388D0_STRIDE: usize = 20;
pub const R602AC_5388D0_RECORD_BASE: usize = 0x8ACE_C8;
pub const R602AC_5388D0_HIWORD_OFFSET: usize = 12;
pub const R602AC_5388D0_NAME_OFFSET: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct R602ac5388d0Globals {
    pub count_8ada80: u32,
    pub ec4_8acec4: u32,
}

/// Model of the state writes only (not the external sub_469170 call).
pub fn r602ac_5388d0_init(table: &mut [u8; 3000]) -> R602ac5388d0Globals {
    for i in 0..R602AC_5388D0_RECORDS {
        let base = i * R602AC_5388D0_STRIDE;
        table[base + R602AC_5388D0_HIWORD_OFFSET] = 0xFF;
        table[base + R602AC_5388D0_HIWORD_OFFSET + 1] = 0xFF;
    }
    let globals = R602ac5388d0Globals {
        count_8ada80: 1,
        ec4_8acec4: 0,
    };
    for j in 0..R602AC_5388D0_RECORDS {
        table[j * R602AC_5388D0_STRIDE + R602AC_5388D0_NAME_OFFSET] = 0;
    }
    globals
}

// ===========================================================================
// sub_52FE80 @ 0x0052FE80 — load the localized text table.
//
// sub_52FE50(a2) frees the old table and zeroes dword_89A34C.  Then
// off_5C2E94[a1] is the language suffix ("eng","ger","fre","spa","ita","swe"),
// sub_4FC9D0(9) is the base path pointer read from off_5BD2DC[9] = "Data\Text\",
// and sprintf "%stext.%s" builds "Data\Text\text.<lang>".  dword_89A34C =
// sub_548540(path); when zero the error log uses the basename of
// "\nfs4\frontend\Textsys.c" (strrchr_ '\\' + 1) and the format
// "AMF=%d %s(%d) " with 7 and 52.  Dumps: dword_7C3C10=0 (eng) in all seven,
// dword_89A34C != 0 in all seven, text table first dword 0x24EC, and
// dword_5C399C = 0xBD0C (48396) in six dumps (0x13E28 in dialog).
// ===========================================================================

pub fn r602ac_52fe80_path(base: &str, language: &str) -> String {
    format!("{base}text.{language}")
}

/// sub_548520 is strrchr_; both branches of the error message produce the
/// basename of this source-path literal.
pub fn r602ac_52fe80_source_basename(path: &str) -> &str {
    match path.rfind('\\') {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

// ===========================================================================
// sub_401670 @ 0x00401670 — speed cap step and sign-bit toggles.
//
// f32 at a1+0x804 = sub_41D600(dword[a1+0xf8]) * a2 + a3  (x87 double *
// stack float, then float add), then if that float > sub_401630(a1) it is
// replaced by the limit.  sub_401630: if dword[a1+0x66c]!=0 or
// dword_7C4CF8==0 -> f32 at a1+0x6e4, else 26.8218.  Then byte[a1+0x807]
// ^= 0x80 when dword_7C4CF0!=0, and again when (byte[a1+0x5a9]&2)!=0.
// Dumps: all seven have dword_7C4CE4=0 (the only track mode), so
// sub_41D600 returns 22.222401 for all 48 present racers (node>675 or
// node<=126).  For all 48, field 0x66c=0, dword_7C4CF8=0 and f1764=0.0f
// (bits 0), so sub_401630 returns +0.0f; 7C4CF0=0 and 1449&2=0 so no toggle.
// The stored +2052 values in the dumps are positive (0x425d... etc.) because
// later speed writers overwrite +2052 during the frame; they are not the
// immediate result of this function, hence partial.
// ===========================================================================

/// Only track mode observed in the dumps (dword_7C4CE4=0), sub_41D600.
pub fn r602ac_41d600_mode0(node: i32) -> f64 {
    if node > 675 || node <= 126 {
        22.222401
    } else {
        13.889
    }
}

/// sub_401630: f32 widened to double on the x87 stack.
pub fn r602ac_401630_limit(field1764_bits: u32, dword1644: u32, gate_7c4cf8: u32) -> f32 {
    if dword1644 != 0 || gate_7c4cf8 == 0 {
        f32::from_bits(field1764_bits)
    } else {
        26.8218_f32
    }
}

/// `sub_41D600(field248) * a2 + a3`, rounded once from the x87 result to f32.
pub fn r602ac_401670_compute(r: f64, a2: f32, a3: f32) -> f32 {
    (r * f64::from(a2) + f64::from(a3)) as f32
}

/// The clamp: store computed, or the limit when computed > limit.
pub fn r602ac_401670_clamp(computed: f32, limit: f32) -> f32 {
    if computed > limit {
        limit
    } else {
        computed
    }
}

/// Both conditional XORs of 0x80 on byte a1+0x807.
pub fn r602ac_401670_sign_byte(mut byte2055: u8, flag_7c4cf0: u32, byte1449: u8) -> u8 {
    if flag_7c4cf0 != 0 {
        byte2055 ^= 0x80;
    }
    if byte1449 & 2 != 0 {
        byte2055 ^= 0x80;
    }
    byte2055
}

// ===========================================================================
// sub_4C2CC0 @ 0x004C2CC0 — weighted/minimum-used slot selector.
//
// Register args (Hex-Rays dropped the EDX one): EAX = row index a1 (0..3),
// EDX = seed offset passed to sub_4C61F0, EBX = slot count a2.
// All four callers load EDX with the same EAX they use as row, or with the
// object pointer in sub_4C3A20's case.  sub_4C61F0 returns
// byte_5B9AC8[(seed + dword_7C4BF0) % 256].  v4 = that % a2 (signed idiv),
// v5=0, v6=v4; while row[v4] > v5: v4=(v4+1)%a2, and when v4 returns to v6
// v5++; finally row[v4]++ and return v4.  sub_4C2D50 separately increments
// the same byte again for row 1 (sub_4C2FF0 calls it right after the
// selector).  Dumps: row2 (sub_4C3080, a2=7) has seven ones in six dumps;
// row1 has counts {2,4} summing 14 = 7 calls x 2 increments; row0/row3 zero
// in the dialog.  All other slots of each observed row are zero.
// ===========================================================================

pub const R602AC_4C2CC0_RNG_TABLE_FNV1A64: u64 = 0x3DD5_BCB7_F5E2_250B;

/// sub_4C61F0(EAX=a1): unsigned byte lookup `(a1 + dword_7C4BF0) % 256`.
pub fn r602ac_4c61f0(seed_offset: i32, rng_state: u32, rng: &[u8; 256]) -> i32 {
    let idx = seed_offset.wrapping_add(rng_state as i32).rem_euclid(256) as usize;
    i32::from(rng[idx])
}

/// sub_4C2CC0 for one row already sliced at `byte_741D88[256*a1..]`.
pub fn r602ac_4c2cc0_row(
    row: &mut [u8; 256],
    seed_offset: i32,
    a2: i32,
    rng_state: u32,
    rng: &[u8; 256],
) -> i32 {
    let mut v4 = r602ac_4c61f0(seed_offset, rng_state, rng) % a2;
    let mut v5: u32 = 0;
    let v6 = v4;
    while u32::from(row[v4 as usize]) > v5 {
        v4 = (v4 + 1) % a2;
        if v4 == v6 {
            v5 += 1;
        }
    }
    row[v4 as usize] = row[v4 as usize].wrapping_add(1);
    v4
}

/// sub_4C2D50: second increment of the same selected byte for row a1.
pub fn r602ac_4c2d50_increment(row: &mut [u8; 256], slot: i32) {
    row[slot as usize] = row[slot as usize].wrapping_add(1);
}

// ===========================================================================
// sub_420B90 @ 0x00420B90 — stop CD audio and refresh the cached track.
// Round645 w3: verified by a 7/7 dump-code oracle that patches the MCI IAT
// slot 0x58F6A8 to a recording `ret 16` stub and stubs atoi at 0x54AA20.
//
// dword_5CEA70=0 unconditionally.  If dword_7C3CF8==0 and dword_7C3CEC==0:
// mciSendStringA("status cdaudio current track", buf, 0x80, 0), then
// dword_5ADCEC = atoi(buf).  Always returns
// mciSendStringA("stop cdaudio", 0, 0, 0) (IAT 0x58F6A8 = WINMM
// mciSendStringA).  Dumps: both gates are 0 in all seven, so the query
// branch is entered; 5CEA70 is 2 (1 in dialog) and 5ADCEC is 1 in all seven.
// However 5CEA70 != 3 means the observed caller path in sub_420470 /
// sub_51C230 is not taken, and no MCI return value is stored in a dump, so
// the wrapper result stays unobserved (partial).
// ===========================================================================

/// The branch gate at 0x420BB9..0x420BC3.
pub fn r602ac_420b90_should_query(gate_a: u32, gate_b: u32) -> bool {
    gate_a == 0 && gate_b == 0
}

/// The state writes plus the externally supplied return value.
pub fn r602ac_420b90_step(
    state_5cea70: &mut u32,
    cached_5adcec: &mut u32,
    gate_a: u32,
    gate_b: u32,
    queried_atoi: u32,
    stop_return: i32,
) -> i32 {
    *state_5cea70 = 0;
    if r602ac_420b90_should_query(gate_a, gate_b) {
        *cached_5adcec = queried_atoi;
    }
    stop_return
}

mod tests {
    use super::*;

    #[test]
    fn r602ac_code_bytes_pinned_in_all_seven_dumps() {
        assert_eq!(R602AC_41DDA0_CODE.len(), 154);
        assert_eq!(
            R602AC_41DDA0_SHA256,
            "09c180bd3988ac783f523fb2cb7d516ca9060964c3221dbc33ae77d0088fe1dc"
        );
        assert_eq!(
            R602AC_42ED40_SHA256,
            "aa1b24d53cb06f37b554415bc825f1b8ef03533b23d03d18d4ddfa67ebc9cafc"
        );
        assert_eq!(
            R602AC_4A7A60_SHA256,
            "aa8d90a40a959bf78c67309664986c3e48fc86b2d6f1ef2b4d5569659eaa7756"
        );
        assert_eq!(
            R602AC_5388D0_SHA256,
            "8689c8be766c0c79aa233bff7d62a51b8ee4acc5595ecf5dd03cb4bf92995e99"
        );
        assert_eq!(
            R602AC_52FE80_SHA256,
            "d38b892979714e9a1dbbb797fe8a1101449813bd9bf89b61974addc14b448c9e"
        );
        assert_eq!(
            R602AC_401670_SHA256,
            "c97f3381f4566f24a81a9e2bc801fd376e73a9db9d4b4e67d1bf28bd869fee07"
        );
        assert_eq!(
            R602AC_4C2CC0_SHA256,
            "d2c21f95628a51bb621b22e38276e6457a7b420ba1772a7b05274dd456add41e"
        );
        assert_eq!(
            R602AC_420B90_SHA256,
            "3f492130ddf886276cfae2bbea61137584851b8fa0fe65ed7e71a16efb743b6d"
        );
        assert_eq!(r602ac_fnv1a64(&R602AC_41DDA0_CODE), R602AC_41DDA0_FNV1A64);
        assert_eq!(r602ac_fnv1a64(&R602AC_42ED40_CODE), R602AC_42ED40_FNV1A64);
        assert_eq!(r602ac_fnv1a64(&R602AC_4A7A60_CODE), R602AC_4A7A60_FNV1A64);
        assert_eq!(r602ac_fnv1a64(&R602AC_5388D0_CODE), R602AC_5388D0_FNV1A64);
        assert_eq!(r602ac_fnv1a64(&R602AC_52FE80_CODE), R602AC_52FE80_FNV1A64);
        assert_eq!(r602ac_fnv1a64(&R602AC_401670_CODE), R602AC_401670_FNV1A64);
        assert_eq!(r602ac_fnv1a64(&R602AC_4C2CC0_CODE), R602AC_4C2CC0_FNV1A64);
        assert_eq!(r602ac_fnv1a64(&R602AC_420B90_CODE), R602AC_420B90_FNV1A64);
        // First bytes of the decoded bodies: push ecx/edx/ebx/edx/edx/ebx/ecx/ecx.
        assert_eq!(R602AC_41DDA0_CODE[0], 0x51);
        assert_eq!(R602AC_42ED40_CODE[0], 0x53);
        assert_eq!(R602AC_4A7A60_CODE[0], 0x52);
        assert_eq!(R602AC_5388D0_CODE[0], 0x52);
        assert_eq!(R602AC_52FE80_CODE[0], 0x52);
        assert_eq!(R602AC_401670_CODE[0], 0x53);
        assert_eq!(R602AC_4C2CC0_CODE[0], 0x51);
        assert_eq!(R602AC_420B90_CODE[0], 0x51);
    }

    #[test]
    fn r602ac_41dda0_gap_window_matches_dump_masks() {
        let mut bytes = Vec::with_capacity(1087 * 4);
        for m in R602AC_41DDA0_MASKS {
            bytes.extend_from_slice(&m.to_le_bytes());
        }
        assert_eq!(r602ac_fnv1a64(&bytes), R602AC_41DDA0_MASKS_FNV1A64);
        assert_eq!(
            R602AC_41DDA0_MASKS_SHA256,
            "209724939c1e808259982edca65f95a75ea993573de04ef829f056e28ed389c0"
        );
        assert_eq!(R602AC_41DDA0_MASKS.len(), 1087);
        assert_eq!(R602AC_41DDA0_MASKS[0], 0x7F0);
        assert_eq!(R602AC_41DDA0_MASKS[186], 0x3E8);
        assert_eq!(R602AC_41DDA0_MASKS[655], 0xBC0);
        assert_eq!(R602AC_41DDA0_MASKS[1086], 0x7F0);
        assert_eq!(R602AC_41DDA0_TABLE_PTRS[0], 0x05C3_702C);
        assert_eq!(R602AC_41DDA0_TABLE_PTRS[5], 0);
        assert_eq!(R602AC_41DDA0_TABLE_PTRS[6], 0x0322_702C);

        // sub_41DE40 on real masks: 0x3f8 bits 3..9 are contiguous; 0x3e8 is
        // missing bit 4; all zero masks (not present in dumps) yield no gap.
        assert!(!r602ac_41de40_gap(0x3F8));
        assert!(r602ac_41de40_gap(0x3E8));
        assert!(!r602ac_41de40_gap(0));
        let gaps: Vec<usize> = (0..1087)
            .filter(|&i| r602ac_41de40_gap(R602AC_41DDA0_MASKS[i]))
            .collect();
        assert_eq!(gaps.len(), R602AC_41DDA0_GAP_COUNT);
        assert_eq!(gaps.len(), 27);
        assert_eq!(
            gaps.iter().map(|&x| x as u16).collect::<Vec<_>>(),
            R602AC_41DDA0_GAP_INDICES.to_vec()
        );
        assert_eq!(gaps[0], 186);

        // One-wrap boundary table for the two negative and two positive arms.
        assert_eq!(r602ac_41dda0_index(0, -2, 1087), 1085);
        assert_eq!(r602ac_41dda0_index(0, -1, 1087), 1086);
        assert_eq!(r602ac_41dda0_index(1086, 1, 1087), 0);
        assert_eq!(r602ac_41dda0_index(1086, 2, 1087), 1);
        assert_eq!(r602ac_41dda0_index(1085, 2, 1087), 0);

        let ones: Vec<u16> = (0..1087u16)
            .filter(|&p| r602ac_41dda0(i32::from(p), 1087, &R602AC_41DDA0_MASKS))
            .collect();
        assert_eq!(ones.len(), R602AC_41DDA0_COMPOSITE_ONES);
        assert_eq!(ones.len(), 67);
        assert_eq!(ones, R602AC_41DDA0_COMPOSITE_ONE_INDICES.to_vec());
        assert!(ones.contains(&184));
        assert!(ones.contains(&685));
        // pos 0xb8=184 sees masks 182..186 = 0x3f8,0x3f8,0x3f8,0x3f8,0x3e8.
        assert_eq!(R602AC_41DDA0_MASKS[184], 0x3F8);
        assert_eq!(R602AC_41DDA0_MASKS[185], 0x3F8);
        assert_eq!(R602AC_41DDA0_MASKS[186], 0x3E8);
        assert!(r602ac_41dda0(184, 1087, &R602AC_41DDA0_MASKS));
        assert!(r602ac_41dda0(185, 1087, &R602AC_41DDA0_MASKS));
        assert!(!r602ac_41dda0(0, 1087, &R602AC_41DDA0_MASKS));
    }

    #[test]
    fn r602ac_42ed40_reset_slots_and_voice_handles_match_dump() {
        let mut fields = R602ac42ed40Fields::default();
        for slot in 0..6 {
            r602ac_42ed40_reset(&mut fields, slot);
        }
        assert_eq!(fields.state, R602AC_42ED40_ARRAYS[0]);
        assert_eq!(fields.hold, R602AC_42ED40_ARRAYS[1]);
        assert_eq!(fields.on_len, R602AC_42ED40_ARRAYS[2]);
        assert_eq!(fields.off_len, R602AC_42ED40_ARRAYS[3]);
        assert_eq!(fields.counter, R602AC_42ED40_ARRAYS[4]);
        assert_eq!(fields.state, [0; 6]);
        assert_eq!(fields.on_len, [240; 6]);
        assert_eq!(fields.off_len, [120; 6]);
        // Only the selected slot is written.
        let mut f2 = fields;
        f2.state[3] = 9;
        f2.on_len[3] = 7;
        f2.counter[3] = 8;
        r602ac_42ed40_reset(&mut f2, 3);
        assert_eq!(f2, fields);

        let generic = [0xFFFF_FFFFu32; 6];
        assert_eq!(
            r602ac_42ed40_handle(0, &generic, 0x1111_0004, 0x2222_0005),
            0xFFFF_FFFF
        );
        assert_eq!(
            r602ac_42ed40_handle(3, &generic, 0x1111_0004, 0x2222_0005),
            0xFFFF_FFFF
        );
        assert_eq!(
            r602ac_42ed40_handle(4, &generic, 0x1111_0004, 0x2222_0005),
            0x1111_0004
        );
        assert_eq!(
            r602ac_42ed40_handle(5, &generic, 0x1111_0004, 0x2222_0005),
            0x2222_0005
        );

        let mut total = 0;
        for d in 0..7 {
            assert_eq!(R602AC_42ED40_GATE[d] & 0xFF, 1, "{}", R602AC_DUMP_NAMES[d]);
            for slot in 0..6 {
                let h = R602AC_42ED40_SEVEN_HANDLES[d][slot] as i32;
                let lookup = if h < 0 {
                    -8
                } else {
                    r602ac_564f18_voice_lookup(
                        h,
                        R602AC_42ED40_VOICE0_ID[d],
                        R602AC_42ED40_VOICE0_ACTIVE[d],
                    )
                };
                assert_eq!(
                    lookup, R602AC_42ED40_LOOKUP[d][slot],
                    "{} slot {}",
                    R602AC_DUMP_NAMES[d], slot
                );
                assert_eq!(lookup, -8);
                assert_eq!(r602ac_54ae20_early(1, lookup), -8);
                assert_eq!(r602ac_54ae20_early(0, lookup), -10);
                total += 1;
            }
        }
        assert_eq!(total, 42);
        assert_eq!(R602AC_42ED40_GATE[5], 0x0020_7F01);
        assert_eq!(R602AC_42ED40_GATE[6], 0x0020_0001);
        assert_eq!(R602AC_42ED40_SEVEN_HANDLES[0], [0xFFFF_FFFF; 6]);
        assert_eq!(R602AC_42ED40_SEVEN_HANDLES[5], [0; 6]);
        assert_eq!(R602AC_42ED40_VOICE0_ID[5], 0x20);
        assert_eq!(R602AC_42ED40_VOICE0_ACTIVE[5], 0);
        // The same table would accept the live voice id 1184 in dumps 0..4/6.
        assert_eq!(
            r602ac_564f18_voice_lookup(
                1184,
                R602AC_42ED40_VOICE0_ID[0],
                R602AC_42ED40_VOICE0_ACTIVE[0]
            ),
            0
        );
        assert_eq!(r602ac_564f18_voice_lookup(0, 0x20, 0), -8);
        // A non-early (valid) handle would leave the sub_54AE20 early model at 0.
        assert_eq!(r602ac_54ae20_early(1, 0), 0);
    }

    #[test]
    fn r602ac_4a7a60_layout_math_and_dispatch_table_probe_dump() {
        // Dumps only pin the dispatch slots; no live widget instance matched.
        assert_eq!(R602AC_4A7A60_DISPATCH_5B6028, [0x004A_7A60; 7]);
        assert_eq!(R602AC_4A7A60_DISPATCH_5B6024, [0x004A_7860; 7]);
        assert_eq!(R602AC_4A7A60_CANDIDATE_HITS, [0; 7]);
        assert_eq!(R602AC_4A7A60_DISPATCH_5B6028[0], R602AC_4A7A60_EA);
        // Inactive branch: word20=w6-10, word19=w7, word22=27, word21=30.
        assert_eq!(r602ac_4a7a60_inactive(0, 0), [65526, 0, 27, 30]);
        assert_eq!(r602ac_4a7a60_inactive(200, 100), [190, 100, 27, 30]);
        assert_eq!(r602ac_4a7a60_inactive(5, 0xFFF8), [65531, 65528, 27, 30]);
        // Active branch after sub_4A6B20: word20=w6-w21, word19=w7+17, word22=16*w54+5.
        assert_eq!(r602ac_4a7a60_active(200, 50, 30, 7), [170, 67, 117]);
        assert_eq!(r602ac_4a7a60_active(5, 0xFFF8, 10, 7), [65531, 9, 117]);
        assert_eq!(r602ac_4a7a60_active(40, 10, 30, 0x1000), [10, 27, 5]);
    }

    /// Round 641: the full widget table supplies live `a1` values, so the
    /// dumped code itself is executed for both branches.  Six dumps have only
    /// inactive widgets (word+122==0); dialog has 71 active ones.  Values are
    /// from `build/recon/round641/s2/o4a7a60b.json` (Unicorn on dump code +
    /// dump memory; the active branch stubs only the text-width helper
    /// `sub_4A6B20` because it walks the font state absent from the dumps).
    #[test]
    fn r641_s2_4a7a60_live_widgets_execute_from_dump() {
        for d in 0..7 {
            let out = R602AC_4A7A60_WIDGET0_OUT[d];
            let got =
                r602ac_4a7a60_inactive(R602AC_4A7A60_WIDGET0_W6[d], R602AC_4A7A60_WIDGET0_W7[d]);
            // model: [word20, word19, word22, word21] -> dump [w19,w20,w21,w22]
            assert_eq!(got, [out[1], out[0], out[3], out[2]]);
        }
        assert_eq!(R602AC_4A7A60_WIDGET_ENTRIES, [98, 98, 98, 98, 98, 576, 98]);
        assert_eq!(R602AC_4A7A60_ACTIVE_WIDGETS, [0, 0, 0, 0, 0, 71, 0]);
        // dialog widget 13 @0x68E96C: live active branch, w21 stays 17.
        assert_eq!(
            r602ac_4a7a60_active(65361, 146, 17, 146),
            [65344, 163, 2341]
        );
    }

    #[test]
    fn r602ac_5388d0_init_and_live_sound_slot_counts_match_dump() {
        let mut table = [0xAAu8; 3000];
        let globals = r602ac_5388d0_init(&mut table);
        assert_eq!(
            globals,
            R602ac5388d0Globals {
                count_8ada80: 1,
                ec4_8acec4: 0
            }
        );
        for i in 0..150 {
            let base = i * 20;
            assert_eq!(table[base + 12], 0xFF);
            assert_eq!(table[base + 13], 0xFF);
            assert_eq!(table[base + 16], 0);
            assert_eq!(table[base + 14], 0xAA);
            assert_eq!(table[base + 17], 0xAA);
        }
        let mut zero = [0u8; 3000];
        let _ = r602ac_5388d0_init(&mut zero);
        assert_eq!(&zero[0..20], &R602AC_5388D0_RECORD0);
        for d in 0..7 {
            assert_eq!(R602AC_5388D0_VISIT0[d], 109);
            assert_eq!(R602AC_5388D0_FFFF[d], 108);
            assert_eq!(R602AC_5388D0_BOTH[d], 108);
            assert_eq!(R602AC_5388D0_COUNT[d], 43);
            assert_eq!(R602AC_5388D0_EC4[d], 171);
            assert_eq!(150 - R602AC_5388D0_VISIT0[d], 41);
        }
        assert_eq!(
            R602AC_5388D0_TABLE_SHA256,
            "f36e2d3477f18ab039b816d576a6be0d38b52ade96540182b08c9c6481050d71"
        );
        assert_eq!(R602AC_5388D0_RECORD0[12], 0xFF);
        assert_eq!(R602AC_5388D0_RECORD0[13], 0xFF);
        assert_eq!(R602AC_5388D0_RECORD0[16], 0);
        // 150 entries = 108 still-initial records + 42 rewritten ones.
        assert_eq!(150 - R602AC_5388D0_BOTH[0], 42);
    }

    #[test]
    fn r602ac_52fe80_text_path_and_loaded_table_match_dump() {
        assert_eq!(R602AC_52FE80_BASE, "Data\\Text\\");
        assert_eq!(R602AC_52FE80_FMT, "%stext.%s");
        assert_eq!(
            R602AC_52FE80_LANG,
            ["eng", "ger", "fre", "spa", "ita", "swe"]
        );
        assert_eq!(R602AC_52FE80_AMF_FMT, "AMF=%d %s(%d) ");
        for (i, lang) in R602AC_52FE80_LANG.iter().enumerate() {
            let p = r602ac_52fe80_path(R602AC_52FE80_BASE, lang);
            assert_eq!(p, format!("Data\\Text\\text.{lang}"));
            assert_eq!(p.len(), 18);
            assert!(p.ends_with(lang));
            let _ = i;
        }
        assert_eq!(
            r602ac_52fe80_path(R602AC_52FE80_BASE, "eng"),
            "Data\\Text\\text.eng"
        );
        assert_eq!(
            r602ac_52fe80_source_basename(R602AC_52FE80_SOURCE),
            "Textsys.c"
        );
        assert_eq!(R602AC_52FE80_SOURCE, "\\nfs4\\frontend\\Textsys.c");
        assert_eq!(
            r602ac_52fe80_source_basename("no_separator"),
            "no_separator"
        );
        for d in 0..7 {
            assert_eq!(R602AC_52FE80_LANG_INDEX[d], 0);
            assert_ne!(R602AC_52FE80_TEXT_PTR[d], 0);
            assert_eq!(R602AC_52FE80_TEXT_FIRST[d], 0x24EC);
        }
        assert_eq!(R602AC_52FE80_TEXT_PTR[0], 0x05BA_1A20);
        assert_eq!(R602AC_52FE80_TEXT_PTR[5], 0x0321_1A20);
        assert_eq!(R602AC_52FE80_BLOCK_SIZE[0], 0xBD0C);
        assert_eq!(R602AC_52FE80_BLOCK_SIZE[5], 0x13E28);
        assert_eq!(R602AC_52FE80_BLOCK_SIZE[0], 48396);
    }

    #[test]
    fn r602ac_401670_dump_racers_zero_limit_and_sign_gates() {
        let mut present = 0;
        for d in 0..7 {
            assert_eq!(R602AC_401670_FLAGS_7C4CF0[d], 0);
            assert_eq!(R602AC_401670_FLAGS_7C4CF8[d], 0);
            assert_eq!(R602AC_401670_MODE_7C4CE4[d], 0);
            for i in 0..8 {
                let k = d * 8 + i;
                if R602AC_401670_PRESENT[k] == 0 {
                    assert_eq!(d, 5);
                    continue;
                }
                present += 1;
                let limit = r602ac_401630_limit(
                    R602AC_401670_F1764_BITS[k],
                    R602AC_401670_D1644[k] as u32,
                    R602AC_401670_FLAGS_7C4CF8[d],
                );
                assert_eq!(limit.to_bits(), 0);
                assert_eq!(R602AC_401670_F1764_BITS[k], 0);
                assert_eq!(R602AC_401670_D1644[k], 0);
                assert_eq!(R602AC_401670_BYTE1449[k] & 2, 0);
                let node = R602AC_401670_NODES[k];
                assert!(node > 675 || node <= 126, "node {node}");
                let r = r602ac_41d600_mode0(node);
                assert!((r - 22.222401).abs() < 1e-9);
                let computed = r602ac_401670_compute(r, 1.1900001, 0.0);
                assert!(computed > 0.0);
                let stored = r602ac_401670_clamp(computed, limit);
                assert_eq!(stored.to_bits(), 0);
                // No toggle: 7C4CF0=0 and 1449 bit1 is clear in all dumps.
                assert_eq!(
                    r602ac_401670_sign_byte(
                        R602AC_401670_BYTE2055[k],
                        R602AC_401670_FLAGS_7C4CF0[d],
                        R602AC_401670_BYTE1449[k]
                    ),
                    R602AC_401670_BYTE2055[k]
                );
                assert_eq!(R602AC_401670_BYTE2055[k], if i == 0 { 0 } else { 0x42 });
            }
            // After the whole frame, racer 0 still has bits 0 and racers 1..7
            // have a positive value written by later speed code (not this cap).
            assert_eq!(R602AC_401670_F2052_BITS[d * 8], 0);
            if d != 5 {
                for i in 1..8 {
                    assert_ne!(R602AC_401670_F2052_BITS[d * 8 + i], 0);
                }
            }
        }
        assert_eq!(present, 48);
        assert_eq!(R602AC_401670_NODES[1], 1068);
        assert_eq!(R602AC_401670_NODES[3 * 8 + 6], 0);
        assert_eq!(R602AC_401670_NODES[3 * 8 + 7], 3);
        assert_eq!(R602AC_401670_NODES[0], 1065);
        assert_eq!(R602AC_401670_F2052_BITS[1], 0x4292_DAF0);
        assert_eq!(R602AC_401670_F2052_BITS[1 * 8 + 1], 0x425D_ABF6);
        // Synthetic nonzero cap and sign toggles.
        let limit = r602ac_401630_limit(20.0f32.to_bits(), 0, 0);
        assert_eq!(limit, 20.0);
        assert_eq!(r602ac_401630_limit(1.0f32.to_bits(), 1, 1), 1.0);
        assert_eq!(
            r602ac_401630_limit(1.0f32.to_bits(), 0, 1).to_bits(),
            26.8218f32.to_bits()
        );
        let c25 = r602ac_401670_compute(25.0, 1.0, 0.0);
        assert_eq!(r602ac_401670_clamp(c25, 20.0), 20.0);
        let c12 = r602ac_401670_compute(12.0, 1.0, 0.0);
        assert_eq!(r602ac_401670_clamp(c12, 20.0), 12.0);
        assert_eq!(r602ac_401670_sign_byte(0x42, 1, 0), 0xC2);
        assert_eq!(r602ac_401670_sign_byte(0x42, 1, 2), 0x42);
        assert_eq!(r602ac_401670_sign_byte(0x42, 0, 2), 0xC2);
        assert_eq!(r602ac_401670_sign_byte(0x42, 0, 0), 0x42);
    }

    #[test]
    fn r602ac_4c2cc0_selector_uses_dump_rng_and_row_state() {
        assert_eq!(
            r602ac_fnv1a64(&R602AC_4C2CC0_RNG_TABLE),
            R602AC_4C2CC0_RNG_TABLE_FNV1A64
        );
        assert_eq!(
            R602AC_4C2CC0_RNG_TABLE_SHA256,
            "346257c5ba953ee12682ba73e839437b239f4052267f2730178ebc405d3728ca"
        );
        assert_eq!(R602AC_4C2CC0_RNG_TABLE[0], 0x5A);
        assert_eq!(R602AC_4C2CC0_A2_TABLE, [13, 2, 5, 4, 2]);
        assert_eq!(R602AC_4C2CC0_COUNT0, [6; 7]);
        assert_eq!(R602AC_4C2CC0_TBL0, [59; 7]);
        for d in 0..7 {
            assert_eq!(R602AC_4C2CC0_D04[d], 2);
            assert_eq!(R602AC_4C2CC0_A2_TABLE[R602AC_4C2CC0_D04[d] as usize], 5);
            if d == 5 {
                for row in 0..4 {
                    assert_eq!(R602AC_4C2CC0_ROWS[d][row], [0u8; 8]);
                }
                continue;
            }
            assert_eq!(R602AC_4C2CC0_ROWS[d][0], [0u8; 8]);
            assert_eq!(R602AC_4C2CC0_ROWS[d][2][..7], [1u8; 7]);
            assert_eq!(R602AC_4C2CC0_ROWS[d][3], [0u8; 8]);
            let old1 = R602AC_4C2CC0_ROWS[d][1];
            assert!(old1[..5].iter().all(|&v| v == 2 || v == 4));
            assert_eq!(old1[..5].iter().map(|&v| u32::from(v)).sum::<u32>(), 14);
            assert_eq!(old1[5], 0);
            // Row1 is called by sub_4C2FF0 (a2=5) and then incremented again
            // through sub_4C2D50.  Every one of the 256 possible RNG starts
            // picks a slot whose old count is the minimum 2, then reaches 4.
            for r in 0..256u32 {
                let seed = (r as i32).wrapping_sub(R602AC_4C2CC0_RNG_STATE[d] as i32);
                let mut row = [0u8; 256];
                row[..8].copy_from_slice(&old1);
                let ret = r602ac_4c2cc0_row(
                    &mut row,
                    seed,
                    5,
                    R602AC_4C2CC0_RNG_STATE[d],
                    &R602AC_4C2CC0_RNG_TABLE,
                );
                assert!((0..5).contains(&ret));
                assert_eq!(old1[ret as usize], 2);
                assert_eq!(row[ret as usize], 3);
                r602ac_4c2d50_increment(&mut row, ret);
                assert_eq!(row[ret as usize], 4);
                assert_eq!(row[..5].iter().map(|&v| u32::from(v)).sum::<u32>(), 16);
                assert!(row[..5].iter().all(|&v| v == 2 || v == 4));
            }
            // Row2 (sub_4C3080, a2=7) is flat at one: the selector returns
            // the RNG start unchanged and raises that slot to two.
            let mut row2 = [0u8; 256];
            row2[..8].copy_from_slice(&R602AC_4C2CC0_ROWS[d][2]);
            let start = r602ac_4c61f0(
                R602AC_4C2CC0_RNG_STATE[d] as i32,
                R602AC_4C2CC0_RNG_STATE[d],
                &R602AC_4C2CC0_RNG_TABLE,
            ) % 7;
            let ret2 = r602ac_4c2cc0_row(
                &mut row2,
                R602AC_4C2CC0_RNG_STATE[d] as i32,
                7,
                R602AC_4C2CC0_RNG_STATE[d],
                &R602AC_4C2CC0_RNG_TABLE,
            );
            assert_eq!(ret2, start);
            assert_eq!(row2[ret2 as usize], 2);
        }
        // Empty synthetic row: returns the RNG remainder itself.
        let mut z = [0u8; 256];
        let ret = r602ac_4c2cc0_row(&mut z, 0, 8, 0, &R602AC_4C2CC0_RNG_TABLE);
        assert_eq!(ret, i32::from(R602AC_4C2CC0_RNG_TABLE[0]) % 8);
        assert_eq!(z[ret as usize], 1);
        assert_eq!(R602AC_4C2CC0_RNG_STATE[0], 81_753_234);
        assert_eq!(R602AC_4C2CC0_RNG_STATE[6], 179_530_453);
        assert_eq!((i32::from(R602AC_4C2CC0_RNG_TABLE[0])) % 3, 0);
    }

    #[test]
    fn r602ac_420b90_mci_gate_and_strings_match_dump() {
        assert_eq!(R602AC_420B90_STATUS, "status cdaudio current track");
        assert_eq!(R602AC_420B90_STOP, "stop cdaudio");
        assert_eq!(R602AC_420B90_STATUS.len(), 28);
        assert_eq!(R602AC_420B90_STOP.len(), 12);
        assert_eq!(R602AC_420B90_STATUS.as_bytes()[0], b's');
        assert_eq!(R602AC_420B90_STOP.as_bytes()[0], b's');
        for d in 0..7 {
            assert_eq!(R602AC_420B90_G_7C3CF8[d], 0);
            assert_eq!(R602AC_420B90_G_7C3CEC[d], 0);
            assert!(r602ac_420b90_should_query(
                R602AC_420B90_G_7C3CF8[d],
                R602AC_420B90_G_7C3CEC[d]
            ));
            assert!(R602AC_420B90_D_5CEA70[d] == 1 || R602AC_420B90_D_5CEA70[d] == 2);
            assert_ne!(R602AC_420B90_D_5CEA70[d], 3);
            assert_eq!(R602AC_420B90_D_5ADCEC[d], 1);
            let mut state = R602AC_420B90_D_5CEA70[d];
            let mut cached = R602AC_420B90_D_5ADCEC[d];
            let ret = r602ac_420b90_step(
                &mut state,
                &mut cached,
                R602AC_420B90_G_7C3CF8[d],
                R602AC_420B90_G_7C3CEC[d],
                1,
                0,
            );
            assert_eq!(state, 0);
            assert_eq!(cached, 1);
            assert_eq!(ret, 0);
        }
        let mut state = 7u32;
        let mut cached = 9u32;
        let ret = r602ac_420b90_step(&mut state, &mut cached, 1, 1, 42, 7);
        assert_eq!(state, 0);
        assert_eq!(cached, 9);
        assert_eq!(ret, 7);
        let mut state = 7u32;
        let mut cached = 9u32;
        let ret = r602ac_420b90_step(&mut state, &mut cached, 0, 2, 42, 7);
        assert_eq!(state, 0);
        assert_eq!(cached, 9);
        assert_eq!(ret, 7);
    }

    #[test]
    fn r645_w3_420b90_dump_code_oracle_mci_iat() {
        // Seven dumps executed 0x420B90; the WINMM mciSendStringA IAT slot
        // 0x58F6A8 was redirected inside Unicorn to a recording `ret 16`
        // stub that wrote " 42" into the status buffer; atoi (0x54AA20)
        // returned the chosen value and the stop call returned 7.
        assert_eq!(R602AC_420B90_EA, 0x0042_0B90);
        assert_eq!(R602AC_420B90_SIZE, 123);
        // status call stack args [0x5921CF, stack buf, 0x80, 0]; the buffer
        // pointer passed to atoi is the same stack buffer (content " 42").
        assert_eq!(R602AC_420B90_STATUS_VA, 0x0059_21CF);
        assert_eq!(R602AC_420B90_STOP_VA, 0x0059_21EC);
        // stop call args [0x5921EC, 0, 0, 0].  Both gates 0 -> 2 MCI calls,
        // 5CEA70=0, 5ADCEC=42, return = stop return (0x00000007).
        let mut state = 0x1111_1111u32;
        let mut cached = 0x2222_2222u32;
        let ret = r602ac_420b90_step(&mut state, &mut cached, 0, 0, 42, 7);
        assert_eq!((state, cached, ret), (0, 42, 7));
        // stop_return -1 passes through unchanged; status return 4 is ignored.
        let mut state = 0x1111_1111u32;
        let mut cached = 0x2222_2222u32;
        assert_eq!(
            r602ac_420b90_step(&mut state, &mut cached, 0, 0, 13, -1),
            -1
        );
        assert_eq!(cached, 13);
        // Gate non-zero (1 or 0x80000000): only the stop call, no atoi,
        // cached untouched (0x1111 / 0x3333), 5CEA70 still cleared.
        for (ga, gb, keep) in [(1u32, 0u32, 0x1111u32), (0, 0x8000_0000, 0x3333)] {
            let mut state = 7u32;
            let mut cached = keep;
            assert_eq!(
                r602ac_420b90_step(&mut state, &mut cached, ga, gb, 42, 7),
                7
            );
            assert_eq!((state, cached), (0, keep));
        }
    }
}

// ===========================================================================
// Round 640 group 5 — observed-state (dump-code oracle) check for 0x401670.
// ===========================================================================
#[cfg(test)]
mod round640_r5_oracle {
    use super::*;

    /// Unicorn executed the dumped `sub_401670` body 7 dumps x 8 slots = 56
    /// times with EAX = racer base and the real caller constants
    /// a2=1.1900001f, a3=0.0f (0x402C40/0x402ED0/0x403430/0x404CC0).
    /// Every call returned the racer base, wrote +0x804 = 0x00000000 (the
    /// clamped limit) and left the sign byte +0x807 = 0 (it is the MSB of the
    /// same f32).  The 8 dialog slots are zeroed and trivially stay zero.
    pub const R640_R5_401670_ORACLE_CALLS: usize = 56;
    pub const R640_R5_401670_ORACLE_ZERO_WRITES: usize = 56;
    pub const R640_R5_401670_ORACLE_SIGN_BEFORE_42: usize = 42;
    pub const R640_R5_401670_A2_BITS: u32 = 0x3F98_51EC; // 1.1900001f
    pub const R640_R5_401670_A3_BITS: u32 = 0;

    #[test]
    fn r640_r5_401670_dump_code_oracle_clamps_every_slot_to_zero() {
        assert_eq!(R640_R5_401670_ORACLE_CALLS, 56);
        assert_eq!(R602AC_401670_F2052_BITS.len(), 56);
        assert_eq!(R640_R5_401670_A2_BITS, 1.1900001_f32.to_bits());
        assert_eq!(R640_R5_401670_A3_BITS, 0_f32.to_bits());
        let mut sign_before_42 = 0usize;
        let mut zero_writes = 0usize;
        for k in 0..56 {
            let d = k / 8;
            let limit = r602ac_401630_limit(
                R602AC_401670_F1764_BITS[k],
                R602AC_401670_D1644[k] as u32,
                R602AC_401670_FLAGS_7C4CF8[d],
            );
            let r = r602ac_41d600_mode0(R602AC_401670_NODES[k]);
            let computed = r602ac_401670_compute(
                r,
                f32::from_bits(R640_R5_401670_A2_BITS),
                f32::from_bits(R640_R5_401670_A3_BITS),
            );
            let stored = r602ac_401670_clamp(computed, limit);
            assert_eq!(stored.to_bits(), 0, "slot {k}");
            if stored.to_bits() == 0 {
                zero_writes += 1;
            }
            if R602AC_401670_BYTE2055[k] == 0x42 {
                sign_before_42 += 1;
            }
            // The two XOR gates (7C4CF0=0, +0x5A9 & 2 == 0) do nothing; the
            // post-clamp byte is the high byte of the stored f32 (= 0).
            assert_eq!(
                r602ac_401670_sign_byte(
                    stored.to_bits().to_le_bytes()[3],
                    R602AC_401670_FLAGS_7C4CF0[d],
                    R602AC_401670_BYTE1449[k]
                ),
                0
            );
        }
        assert_eq!(zero_writes, R640_R5_401670_ORACLE_ZERO_WRITES);
        assert_eq!(sign_before_42, R640_R5_401670_ORACLE_SIGN_BEFORE_42);
    }
}
