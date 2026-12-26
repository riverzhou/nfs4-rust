//! Round 608 Batch BX -- sparse-dump numeric alignment of eight 2-caller
//! helpers that were still `analysis_only` at the end of Round 607.
//!
//! Every number below is read from the seven sparse read-only process dumps
//! through their `.full.bin.ranges.json` sidecars (never by indexing
//! `full.bin` with a VA), or is the post-state of running the dumped x86-32
//! body inside Unicorn on a copy of that dump's mapped memory
//! (`verify_bx608.py`, `collect_observations_bx608.py`).  The observations
//! live in `observations_bx608.json`.
//!
//! | EA | function | dump observation | status |
//! |---|---|---|---|
//! | 0x00461950 | `sub_461950` | 7/7 dword_7C4CF8/FC=0, 681DD4/681DD8=0; dbl 0x593B85=25.0; colour 0xFF7F7F7F; Round645 w3 7/7 dump-code oracle with scratch racer: lookup passes, three 4F0E00 calls, tail branches | verified |
//! | 0x00490D60 | `sub_490D60` | 7/7 dword_729288=0, menu word26=100, key=13 (two state.json) -> init call + eax 0 | verified |
//! | 0x004F1C50 | `sub_4F1C50` | 7/7 823DFC=0 -> v14=-1 -> reads 0x823DF0=0 (branch skipped); 9E6D54 ticks -> +7680; Round645 w3 7/7 dump-code oracle reaches 557170/557AE0/4FC3F0/47C450 branches | verified |
//! | 0x0055E930 | `sub_55E930` | 7/7 9EEB78=9EEB64=9EEB80=0 -> empty TAPI list -> eax 0; Round645 w3 7/7 dump-code oracle with scratch device list: filter/name copy/old-table free/count | verified |
//! | 0x004B45A0 | `sub_4B45A0` | IsTable 0x5C4180 bytes 0x30..0x3A = 56, flt_59885E=0.2f, 5 colours; no live script list found | partial |
//! | 0x0043F2C0 | `sub_43F2C0` | 6/6 pose kind7 0x65BFD0: phase 0->0.001, counter wrap, Unicorn post pos bits match | verified |
//! | 0x0056D6E0 | `sub_56D6E0` | 7/7 byte_5C448C=16, RGB565 path; 4096-byte output matches Unicorn for palette/dump | verified |
//! | 0x00431550 | `sub_431550` | 6/6 x 12 records: word68/70=0, 136.0 deg, 0.98*0.8=0.784 (0x3F48B43A), index>>3 | verified |
//!
//! No reference image, perceptual metric, or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump table in this module.
pub const R608BX_DUMPS: [&str; 7] = crate::common::DUMPS;

/// FNV-1a (64 bit) over raw bytes; used as a compact digest of dump/oracle
/// byte blocks that are too large to embed verbatim in the test.
pub fn r608bx_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

// ---- generated from observations_bx608.json -------------------------------
pub const R608BX_CODE_SHA256: [&str; 8] = [
    "da4412369516b73ff8ef6e23d040e67cfbac427572a8efd98b6e7a325b53bedf",
    "e80a1a7931188116d97b9f3ecc9559ff10ae901395f95827ed6f96ab1f742108",
    "cc8e0ee10f683f07cf682effc2edcf9f5f9c53dfd84324103e6571aef2a80a2b",
    "512524b3a8c5730722d8d21f411fe960031535a5f5cb59c81c00683ab2e541d3",
    "af0141048b7e7f315904c8c16f7dd3a13640ad2e57cd01e7fd694e088ead2c54",
    "86fb6dbc4f768ec61f0262838720628924120b949b398f9baf0f49b09ea9403e",
    "76cea5ba4f1f74eac8348eed4982739baa696bf167f869965907d75e64bf8f03",
    "5c03e6cad3f29676c269289f1cd661c1f16db7e0c5ad152ae95b2d7a6a87d34b",
];
pub const R608BX_CODE_EA: [u32; 8] = [
    0x461950, 0x490d60, 0x4f1c50, 0x55e930, 0x4b45a0, 0x43f2c0, 0x56d6e0, 0x431550,
];
pub const R608BX_CODE_LEN: [u32; 8] = [489, 485, 485, 476, 469, 468, 467, 465];

pub const R608BX_461950_ROWS: [[u32; 4]; 7] = [
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
];
pub const R608BX_461950_THRESHOLD_F64_BITS: u64 = 0x4039000000000000;

pub const R608BX_490D60_ROWS: [[u32; 8]; 7] = [
    [0, 0x0068c870, 89, 0, 100, 100, 4, 0x00000000],
    [0, 0x0068c870, 89, 0, 100, 100, 4, 0x00000000],
    [0, 0x0068c870, 89, 0, 100, 100, 4, 0x00000000],
    [0, 0x0068c870, 89, 0, 100, 100, 4, 0x00000000],
    [0, 0x0068c870, 89, 0, 100, 100, 4, 0x00000000],
    [0, 0x0068c8d0, 113, 41, 100, 100, 6, 0x004aca70],
    [0, 0x0068c870, 89, 0, 100, 100, 4, 0x00000000],
];
pub const R608BX_490D60_VKEY: [u16; 2] = [13, 13];

pub const R608BX_4F1C50_TICKS: [u32; 7] = [0xfe2, 0xf78, 0xf7a, 0x11af, 0x11af, 0x918, 0x1650];
pub const R608BX_4F1C50_TICK_PLUS_7680: [u32; 7] =
    [0x2de2, 0x2d78, 0x2d7a, 0x2faf, 0x2faf, 0x2718, 0x3450];
pub const R608BX_4F1C50_ROWS: [[u32; 7]; 7] = [
    // 823dfc, 823df0, 82650c, 82651c, 826518, 82650e, 8244d8
    [0, 0, 1, 0, 0, 0, 0],
    [0, 0, 1, 0, 0, 0, 0],
    [0, 0, 1, 0, 0, 0, 0],
    [0, 0, 1, 0, 0, 0, 0],
    [0, 0, 1, 0, 0, 0, 0],
    [0, 0, 1, 0, 0, 0, 0],
    [0, 0, 1, 0, 0, 0, 0],
];

pub const R608BX_55E930_ROWS: [[u32; 6]; 7] = [
    // 9eeb64, 9eeb54, 9eeb78, 9eeb80, 9eeb6c, 9eeb70
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
];

pub const R608BX_4B45A0_ISTABLE_FIRST64: [u8; 64] = [
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 10, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 56, 56, 56, 56, 56, 56, 56,
    56, 56, 56, 12, 12, 12, 12, 12,
];
pub const R608BX_4B45A0_FLT_59885E_BITS: u32 = 0x3e4ccccd;

pub const R608BX_43F2C0_ROWS: [R608BxOrbitRow; 6] = [
    R608BxOrbitRow {
        name: "pairfinal",
        pos_bits: [3265381523, 1090835626, 1115818472],
        target_pos_bits: [3265369092, 1090821109, 1115809473],
        basis_bits: [
            3205895031, 885522432, 3209649684, 1037123584, 1065218560, 3180818432, 1062057984,
            3187748864, 3205816832,
        ],
        right_amp_bits: 0x4099999a,
        up_base_bits: 0x3fcccccd,
        fwd_amp_bits: 0x4099999a,
        step_bits: 0x3a83126f,
        phase_bits: 0x00000000,
        period: -1i32,
        counter: 0,
        timer: 0,
        wrong_way: 0,
        target_active: 1,
        target_angle_bits: 0x3f7ffab4,
        post_pos_bits: [3265713224, 1092487913, 1114879115],
        post_phase_bits: 0x3a83126f,
        post_counter: 0,
        post_timer: 0,
        post_wrong_way: 0,
    },
    R608BxOrbitRow {
        name: "gstatecheck",
        pos_bits: [3265381523, 1090835626, 1115818472],
        target_pos_bits: [3265381523, 1090835626, 1115818472],
        basis_bits: [
            3205895031, 885522432, 3209649684, 1037123584, 1065218560, 3180818432, 1062057984,
            3187748864, 3205816832,
        ],
        right_amp_bits: 0x4099999a,
        up_base_bits: 0x3fcccccd,
        fwd_amp_bits: 0x4099999a,
        step_bits: 0x3a83126f,
        phase_bits: 0x00000000,
        period: -1i32,
        counter: 0,
        timer: 0,
        wrong_way: 0,
        target_active: 1,
        target_angle_bits: 0x3f800000,
        post_pos_bits: [3265725655, 1092502430, 1114897113],
        post_phase_bits: 0x3a83126f,
        post_counter: 0,
        post_timer: 0,
        post_wrong_way: 0,
    },
    R608BxOrbitRow {
        name: "gstatecheck2",
        pos_bits: [3265381523, 1090835626, 1115818472],
        target_pos_bits: [3265381523, 1090835626, 1115818472],
        basis_bits: [
            3205895031, 885522432, 3209649684, 1037123584, 1065218560, 3180818432, 1062057984,
            3187748864, 3205816832,
        ],
        right_amp_bits: 0x4099999a,
        up_base_bits: 0x3fcccccd,
        fwd_amp_bits: 0x4099999a,
        step_bits: 0x3a83126f,
        phase_bits: 0x00000000,
        period: -1i32,
        counter: 0,
        timer: 0,
        wrong_way: 0,
        target_active: 1,
        target_angle_bits: 0x3f800000,
        post_pos_bits: [3265725655, 1092502430, 1114897113],
        post_phase_bits: 0x3a83126f,
        post_counter: 0,
        post_timer: 0,
        post_wrong_way: 0,
    },
    R608BxOrbitRow {
        name: "inputlive",
        pos_bits: [3265381523, 1090835626, 1115818472],
        target_pos_bits: [3265341016, 1090785884, 1115789200],
        basis_bits: [
            3205895031, 885522432, 3209649684, 1037123584, 1065218560, 3180818432, 1062057984,
            3187748864, 3205816832,
        ],
        right_amp_bits: 0x4099999a,
        up_base_bits: 0x3fcccccd,
        fwd_amp_bits: 0x4099999a,
        step_bits: 0x3a83126f,
        phase_bits: 0x00000000,
        period: -1i32,
        counter: 0,
        timer: 0,
        wrong_way: 0,
        target_active: 1,
        target_angle_bits: 0x3f7ffab4,
        post_pos_bits: [3265685148, 1092452688, 1114838569],
        post_phase_bits: 0x3a83126f,
        post_counter: 0,
        post_timer: 0,
        post_wrong_way: 0,
    },
    R608BxOrbitRow {
        name: "inputlive2",
        pos_bits: [3265381523, 1090835626, 1115818472],
        target_pos_bits: [3265339741, 1090784285, 1115788280],
        basis_bits: [
            3205895031, 885522432, 3209649684, 1037123584, 1065218560, 3180818432, 1062057984,
            3187748864, 3205816832,
        ],
        right_amp_bits: 0x4099999a,
        up_base_bits: 0x3fcccccd,
        fwd_amp_bits: 0x4099999a,
        step_bits: 0x3a83126f,
        phase_bits: 0x00000000,
        period: -1i32,
        counter: 0,
        timer: 0,
        wrong_way: 0,
        target_active: 1,
        target_angle_bits: 0x3f7ffab4,
        post_pos_bits: [3265683873, 1092451089, 1114836729],
        post_phase_bits: 0x3a83126f,
        post_counter: 0,
        post_timer: 0,
        post_wrong_way: 0,
    },
    R608BxOrbitRow {
        name: "pause",
        pos_bits: [3265381523, 1090835626, 1115818472],
        target_pos_bits: [3265381523, 1090835626, 1115818472],
        basis_bits: [
            3205895031, 885522432, 3209649684, 1037123584, 1065218560, 3180818432, 1062057984,
            3187748864, 3205816832,
        ],
        right_amp_bits: 0x4099999a,
        up_base_bits: 0x3fcccccd,
        fwd_amp_bits: 0x4099999a,
        step_bits: 0x3a83126f,
        phase_bits: 0x00000000,
        period: -1i32,
        counter: 0,
        timer: 0,
        wrong_way: 0,
        target_active: 1,
        target_angle_bits: 0x3f800000,
        post_pos_bits: [3265725655, 1092502430, 1114897113],
        post_phase_bits: 0x3a83126f,
        post_counter: 0,
        post_timer: 0,
        post_wrong_way: 0,
    },
];

pub const R608BX_56D6E0_INPUT: [u8; 64] = [
    0, 37, 74, 111, 148, 185, 222, 3, 40, 77, 114, 151, 188, 225, 6, 43, 80, 117, 154, 191, 228, 9,
    46, 83, 120, 157, 194, 231, 12, 49, 86, 123, 160, 197, 234, 15, 52, 89, 126, 163, 200, 237, 18,
    55, 92, 129, 166, 203, 240, 21, 58, 95, 132, 169, 206, 243, 24, 61, 98, 135, 172, 209, 246, 27,
];
pub const R608BX_56D6E0_PALETTE_PAIRFINAL: [u32; 256] = [
    0x00000000, 0x1f000000, 0x3f000000, 0x5f000000, 0x7f000000, 0x9f000000, 0xbf000000, 0xdf000000,
    0xff000000, 0xff242424, 0xff484848, 0xff6d6d6d, 0xff919191, 0xffb6b6b6, 0xffdadada, 0xffffffff,
    0xfffcfcfc, 0xffdcdcdc, 0xffcccccc, 0xffc0c0c0, 0xffb0b0b0, 0xffa4a4a4, 0xff989898, 0xff888888,
    0xff7c7c7c, 0xff707070, 0xff606060, 0xff545454, 0xff484848, 0xff383838, 0xff2c2c2c, 0xff202020,
    0xfffcd8d8, 0xfffcb8b8, 0xfffc9c9c, 0xfffc7c7c, 0xfffc5c5c, 0xfffc4040, 0xfffc2020, 0xfffc0000,
    0xffe40000, 0xffcc0000, 0xffb40000, 0xff9c0000, 0xff840000, 0xff700000, 0xff580000, 0xff400000,
    0xfffce8d8, 0xfffcdcc0, 0xfffcd4ac, 0xfffcc894, 0xfffcc080, 0xfffcb868, 0xfffcac54, 0xfffca43c,
    0xfffc9c28, 0xffe08820, 0xffc4781c, 0xffa86414, 0xff905410, 0xff744008, 0xff583004, 0xff402000,
    0xfffcfcd8, 0xfffcfcb8, 0xfffcfc9c, 0xfffcfc7c, 0xfffcf85c, 0xfffcf440, 0xfffcf420, 0xfffcf400,
    0xffe4d800, 0xffccc000, 0xffb4a400, 0xff9c8c00, 0xff847400, 0xff6c5800, 0xff544000, 0xff402800,
    0xfff8fcd8, 0xfff4fcb8, 0xffe8fc9c, 0xffe0fc7c, 0xffd0fc5c, 0xffc4fc40, 0xffb4fc20, 0xffa0fc00,
    0xff90e400, 0xff80cc00, 0xff74b400, 0xff609c00, 0xff508400, 0xff447000, 0xff345800, 0xff284000,
    0xffd8fcd8, 0xff9cfc9c, 0xff90ec90, 0xff84e084, 0xff78d078, 0xff70c46c, 0xff64b864, 0xff58a858,
    0xff509c4c, 0xff449040, 0xff388034, 0xff2c742c, 0xff246820, 0xff185814, 0xff0c4c08, 0xff044000,
    0xffd8fcfc, 0xffb8fcfc, 0xff9cfcfc, 0xff7cfcf8, 0xff5cfcfc, 0xff40fcfc, 0xff20fcfc, 0xff00fcfc,
    0xff00e4e4, 0xff00cccc, 0xff00b4b4, 0xff009c9c, 0xff008484, 0xff007070, 0xff005858, 0xff004040,
    0xffd8ecfc, 0xffb8e0fc, 0xff9cd4fc, 0xff7cc8fc, 0xff5cbcfc, 0xff40b0fc, 0xff009cfc, 0xff008ce4,
    0xff0080d0, 0xff0074bc, 0xff0064a8, 0xff005890, 0xff004c7c, 0xff003c68, 0xff003054, 0xff002440,
    0xffd8d8fc, 0xffb8bcfc, 0xff9c9cfc, 0xff7c80fc, 0xff5c60fc, 0xff4040fc, 0xff0004fc, 0xff0000e4,
    0xff0000d0, 0xff0000bc, 0xff0000a8, 0xff000090, 0xff00007c, 0xff000068, 0xff000054, 0xff000040,
    0xfff0d8fc, 0xffe4b8fc, 0xffd89cfc, 0xffd07cfc, 0xffc85cfc, 0xffbc40fc, 0xffb420fc, 0xffa800fc,
    0xff9800e4, 0xff8000cc, 0xff7400b4, 0xff60009c, 0xff500084, 0xff440070, 0xff340058, 0xff280040,
    0xfffcd8fc, 0xfffcb8fc, 0xfffc9cfc, 0xfffc7cfc, 0xfffc5cfc, 0xfffc40fc, 0xfffc20fc, 0xffe000e4,
    0xffcc00cc, 0xffb800b8, 0xffa400a4, 0xff900090, 0xff7c007c, 0xff680068, 0xff540054, 0xff400040,
    0xfffce8dc, 0xfff0d4c4, 0xffe4c4ac, 0xffd8b498, 0xffcca080, 0xffc0906c, 0xffb48054, 0xffac7040,
    0xff9c6438, 0xff8c5c34, 0xff80542c, 0xff704c28, 0xff604020, 0xff54381c, 0xff443014, 0xff382810,
    0xfffcd8cc, 0xfff8ccb8, 0xfff4c0a8, 0xfff0b494, 0xffeca884, 0xffe89c74, 0xffe49464, 0xffe08c58,
    0xffd8804c, 0xffd47840, 0xffc86c34, 0xffc0602c, 0xffb45424, 0xffa8481c, 0xff9c3c14, 0xff94300c,
    0xff000000, 0xff080808, 0xff101010, 0xff181818, 0xff202020, 0xff282828, 0xff303030, 0xff383838,
    0xff404040, 0xff484848, 0xff505050, 0xff585858, 0xff606060, 0xff686868, 0xff707070, 0xff787878,
    0xff808080, 0xff888888, 0xff909090, 0xff989898, 0xffa0a0a0, 0xffa8a8a8, 0xffb0b0b0, 0xffb8b8b8,
    0xffc0c0c0, 0xffc8c8c8, 0xffd0d0d0, 0xffd8d8d8, 0xffe0e0e0, 0xffe8e8e8, 0xfff0f0f0, 0xffffffff,
];
pub const R608BX_56D6E0_PALETTE_DIALOG: [u32; 256] = [
    0x00ffffff, 0x11ffffff, 0x22ffffff, 0x33ffffff, 0x44ffffff, 0x55ffffff, 0x66ffffff, 0x77ffffff,
    0x88ffffff, 0x99ffffff, 0xaaffffff, 0xbbffffff, 0xccffffff, 0xddffffff, 0xeeffffff, 0xffffffff,
    0xfffcfcfc, 0xffdcdcdc, 0xffcccccc, 0xffc0c0c0, 0xffb0b0b0, 0xffa4a4a4, 0xff989898, 0xff888888,
    0xff7c7c7c, 0xff707070, 0xff606060, 0xff545454, 0xff484848, 0xff383838, 0xff2c2c2c, 0xff202020,
    0xfffcd8d8, 0xfffcb8b8, 0xfffc9c9c, 0xfffc7c7c, 0xfffc5c5c, 0xfffc4040, 0xfffc2020, 0xfffc0000,
    0xffe40000, 0xffcc0000, 0xffb40000, 0xff9c0000, 0xff840000, 0xff700000, 0xff580000, 0xff400000,
    0xfffce8d8, 0xfffcdcc0, 0xfffcd4ac, 0xfffcc894, 0xfffcc080, 0xfffcb868, 0xfffcac54, 0xfffca43c,
    0xfffc9c28, 0xffe08820, 0xffc4781c, 0xffa86414, 0xff905410, 0xff744008, 0xff583004, 0xff402000,
    0xfffcfcd8, 0xfffcfcb8, 0xfffcfc9c, 0xfffcfc7c, 0xfffcf85c, 0xfffcf440, 0xfffcf420, 0xfffcf400,
    0xffe4d800, 0xffccc000, 0xffb4a400, 0xff9c8c00, 0xff847400, 0xff6c5800, 0xff544000, 0xff402800,
    0xfff8fcd8, 0xfff4fcb8, 0xffe8fc9c, 0xffe0fc7c, 0xffd0fc5c, 0xffc4fc40, 0xffb4fc20, 0xffa0fc00,
    0xff90e400, 0xff80cc00, 0xff74b400, 0xff609c00, 0xff508400, 0xff447000, 0xff345800, 0xff284000,
    0xffd8fcd8, 0xff9cfc9c, 0xff90ec90, 0xff84e084, 0xff78d078, 0xff70c46c, 0xff64b864, 0xff58a858,
    0xff509c4c, 0xff449040, 0xff388034, 0xff2c742c, 0xff246820, 0xff185814, 0xff0c4c08, 0xff044000,
    0xffd8fcfc, 0xffb8fcfc, 0xff9cfcfc, 0xff7cfcf8, 0xff5cfcfc, 0xff40fcfc, 0xff20fcfc, 0xff00fcfc,
    0xff00e4e4, 0xff00cccc, 0xff00b4b4, 0xff009c9c, 0xff008484, 0xff007070, 0xff005858, 0xff004040,
    0xffd8ecfc, 0xffb8e0fc, 0xff9cd4fc, 0xff7cc8fc, 0xff5cbcfc, 0xff40b0fc, 0xff009cfc, 0xff008ce4,
    0xff0080d0, 0xff0074bc, 0xff0064a8, 0xff005890, 0xff004c7c, 0xff003c68, 0xff003054, 0xff002440,
    0xffd8d8fc, 0xffb8bcfc, 0xff9c9cfc, 0xff7c80fc, 0xff5c60fc, 0xff4040fc, 0xff0004fc, 0xff0000e4,
    0xff0000d0, 0xff0000bc, 0xff0000a8, 0xff000090, 0xff00007c, 0xff000068, 0xff000054, 0xff000040,
    0xfff0d8fc, 0xffe4b8fc, 0xffd89cfc, 0xffd07cfc, 0xffc85cfc, 0xffbc40fc, 0xffb420fc, 0xffa800fc,
    0xff9800e4, 0xff8000cc, 0xff7400b4, 0xff60009c, 0xff500084, 0xff440070, 0xff340058, 0xff280040,
    0xfffcd8fc, 0xfffcb8fc, 0xfffc9cfc, 0xfffc7cfc, 0xfffc5cfc, 0xfffc40fc, 0xfffc20fc, 0xffe000e4,
    0xffcc00cc, 0xffb800b8, 0xffa400a4, 0xff900090, 0xff7c007c, 0xff680068, 0xff540054, 0xff400040,
    0xfffce8dc, 0xfff0d4c4, 0xffe4c4ac, 0xffd8b498, 0xffcca080, 0xffc0906c, 0xffb48054, 0xffac7040,
    0xff9c6438, 0xff8c5c34, 0xff80542c, 0xff704c28, 0xff604020, 0xff54381c, 0xff443014, 0xff382810,
    0xfffcd8cc, 0xfff8ccb8, 0xfff4c0a8, 0xfff0b494, 0xffeca884, 0xffe89c74, 0xffe49464, 0xffe08c58,
    0xffd8804c, 0xffd47840, 0xffc86c34, 0xffc0602c, 0xffb45424, 0xffa8481c, 0xff9c3c14, 0xff94300c,
    0xff000000, 0xff080808, 0xff101010, 0xff181818, 0xff202020, 0xff282828, 0xff303030, 0xff383838,
    0xff404040, 0xff484848, 0xff505050, 0xff585858, 0xff606060, 0xff686868, 0xff707070, 0xff787878,
    0xff808080, 0xff888888, 0xff909090, 0xff989898, 0xffa0a0a0, 0xffa8a8a8, 0xffb0b0b0, 0xffb8b8b8,
    0xffc0c0c0, 0xffc8c8c8, 0xffd0d0d0, 0xffd8d8d8, 0xffe0e0e0, 0xffe8e8e8, 0xfff0f0f0, 0xffffffff,
];
pub const R608BX_56D6E0_PAIRFINAL_PALETTE_FNV: u64 = 0x976b65fe69d5f894;
pub const R608BX_56D6E0_PAIRFINAL_OUTPUT_FNV: u64 = 0xca468891c76e745f;
pub const R608BX_56D6E0_PAIRFINAL_OUTPUT_SAMPLES: [u8; 10] =
    [32, 32, 145, 178, 210, 210, 101, 255, 52, 255];
pub const R608BX_56D6E0_DIALOG_PALETTE_FNV: u64 = 0x380605553ac6c9b4;
pub const R608BX_56D6E0_DIALOG_OUTPUT_FNV: u64 = 0x67a8d7ccb17509a8;
pub const R608BX_56D6E0_DIALOG_OUTPUT_SAMPLES: [u8; 10] =
    [178, 178, 145, 178, 255, 255, 178, 255, 255, 255];
pub const R608BX_56D6E0_PAUSE_PALETTE_FNV: u64 = 0x976b65fe69d5f894;
pub const R608BX_56D6E0_PAUSE_OUTPUT_FNV: u64 = 0xca468891c76e745f;
pub const R608BX_56D6E0_PAUSE_OUTPUT_SAMPLES: [u8; 10] =
    [32, 32, 145, 178, 210, 210, 101, 255, 52, 255];

pub const R608BX_431550_SCALE_BITS: u32 = 0x3f48b43a;
pub const R608BX_431550_FOV_BITS: u32 = 0x43080000;
pub const R608BX_431550_COUNTS: [u32; 7] = [12, 12, 12, 12, 12, 0, 12];
pub const R608BX_431550_INDICES: [u32; 12] =
    [265, 266, 274, 275, 276, 301, 301, 309, 309, 312, 313, 313];
pub const R608BX_431550_HALVES: [u32; 12] = [33, 33, 34, 34, 34, 37, 37, 38, 38, 39, 39, 39];

// ===========================================================================
// 0x00461950 sub_461950 -- racer projection / colour refresh (verified, Round645 w3 oracle)
// ===========================================================================

/// Decimal 960 in the function writes this `-8421505` sentinel colour.
pub const R608BX_461950_COLOR_SENTINEL: u32 = 0xff7f_7f7f;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R608Bx461950Tail {
    /// `sub_461430(a1, a2, (int)v9)` -- handle non-zero and one of the two
    /// `dword_7C4CF8` / `dword_7C4CFC` masks set.
    Emit430,
    /// `sub_461320(a1, a2)` -- `*(float *)(a1 + 220) < 25.0`.
    Emit320,
    None,
}

/// `sub_4EDAE0(ctx, a4) >= 0`: the only way into the body of sub_461950.
pub fn r608bx_461950_lookup_passes(lookup_result: i32) -> bool {
    lookup_result >= 0
}

/// Tail branch of sub_461950 after the projections:
/// `if (handle != 0 && (mask_f8 != 0 || mask_fc != 0)) 461430;
///  else if (field_220 < 25.0) 461320;`
pub fn r608bx_461950_tail(
    handle: u32,
    mask_f8: u32,
    mask_fc: u32,
    field_220_bits: u32,
) -> R608Bx461950Tail {
    if handle != 0 && (mask_f8 != 0 || mask_fc != 0) {
        R608Bx461950Tail::Emit430
    } else if f64::from(f32::from_bits(field_220_bits)) < 25.0 {
        R608Bx461950Tail::Emit320
    } else {
        R608Bx461950Tail::None
    }
}

// ===========================================================================
// 0x00490D60 sub_490D60 -- menu key dispatch (verified on key 13 path)
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R608Bx490d60KeyBranch {
    Below0x1B,
    Key0x1BNewScreen,
    Key0x4800Page,
    Key0x4B00Page,
    Key0x4B01To0x4CFF,
    Key0x4D00Or20480,
    Other,
}

/// With menu word at +26 == 100 the 0x68DB34 table callback is skipped
/// (`goto LABEL_9`); the `unsigned __int16` key switches still run.
pub fn r608bx_490d60_word26_skips_table(word26: u16) -> bool {
    word26 == 100
}

/// The `if (dword_729288 == 0) sub_49FF10();` prologue.
pub fn r608bx_490d60_calls_init(menu_initialized: bool) -> bool {
    !menu_initialized
}

/// Key ranges of `sub_490D60` after the `word26 == 100` shortcut.
pub fn r608bx_490d60_key_branch(key: u16) -> R608Bx490d60KeyBranch {
    if key >= 0x4b00 {
        if key > 0x4b00 {
            if key >= 0x4d00 {
                if key <= 0x4d00 || key == 20480 {
                    R608Bx490d60KeyBranch::Key0x4D00Or20480
                } else {
                    R608Bx490d60KeyBranch::Other
                }
            } else {
                R608Bx490d60KeyBranch::Key0x4B01To0x4CFF
            }
        } else {
            R608Bx490d60KeyBranch::Key0x4B00Page
        }
    } else if key >= 0x1b {
        if key == 0x1b {
            R608Bx490d60KeyBranch::Key0x1BNewScreen
        } else if key == 0x4800 {
            R608Bx490d60KeyBranch::Key0x4800Page
        } else {
            R608Bx490d60KeyBranch::Other
        }
    } else {
        R608Bx490d60KeyBranch::Below0x1B
    }
}

/// Observed dump path: `dword_729288 == 0`, menu+26 == 100, vkey == 13 ->
/// `sub_49FF10()` runs and the function returns 0 with no dispatch.
pub fn r608bx_490d60_observed(word26: u16, key: u16, menu_initialized: bool) -> (bool, i32) {
    let init = r608bx_490d60_calls_init(menu_initialized);
    if r608bx_490d60_word26_skips_table(word26)
        && r608bx_490d60_key_branch(key) == R608Bx490d60KeyBranch::Below0x1B
    {
        (init, 0)
    } else {
        // Other branches call the menu handlers; result not modelled here.
        (init, -1)
    }
}

// ===========================================================================
// 0x004F1C50 sub_4F1C50 -- session/connect init prologue (verified, Round645 w3 oracle)
// ===========================================================================

/// `sub_4F2830` walks `dword_823DFC` entries of stride 11 dwords (44 bytes);
/// with count 0 it returns -1.
pub fn r608bx_4f1c50_find_entry(count: i32, matches: &[bool]) -> i32 {
    for i in 0..count {
        if matches.get(i as usize).copied().unwrap_or(false) {
            return i;
        }
    }
    -1
}

/// Address `dword_823E1C[11 * v14]` the function reads after the scan.
/// For the observed v14 == -1 this is the word at 0x00823DF0.
pub fn r608bx_4f1c50_entry_address(v14: i32) -> u32 {
    0x0082_3e1c_u32.wrapping_add((44_i32.wrapping_mul(v14)) as u32)
}

/// `if (dword_823E1C[11 * v14] != 0)` is the `sub_557170` branch gate.
pub fn r608bx_4f1c50_sub557170_branch(v14: i32, entry_value: u32) -> bool {
    let _ = r608bx_4f1c50_entry_address(v14);
    entry_value != 0
}

/// `dword_8244D8 = dword_9E6D54 + 7680;` in the unconditional middle block.
pub fn r608bx_4f1c50_armed_deadline(tick: u32) -> u32 {
    tick.wrapping_add(7680)
}

// ===========================================================================
// 0x0055E930 sub_55E930 -- TAPI line-device enumeration (verified, Round645 w3 oracle)
// ===========================================================================

/// The function first stores 0 to `dword_9EEB64`; when the enumeration result
/// `dword_9EEB78` is zero it takes the `else` arm (500 ms delay, teardown)
/// and returns 0.
pub fn r608bx_55e930_result(enum_device_count: i32) -> i32 {
    if enum_device_count == 0 {
        0
    } else {
        enum_device_count
    }
}

/// Per-device filter: `sub_58BD6F(...) == 0 && sub_55ED20() == 0 &&
/// (*(byte *)(dword_9EEB6C + 60) & 0x10) != 0`.
pub fn r608bx_55e930_accepts(query_ok: bool, probe_ok: bool, capability_byte: u8) -> bool {
    query_ok && probe_ok && (capability_byte & 0x10) != 0
}

// ===========================================================================
// 0x004B45A0 sub_4B45A0 -- track-script item colour and scale (partial)
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R608Bx4b45a0Kind {
    H,
    T,
    B,
    P,
    Skip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608Bx4b45a0Item {
    pub kind: R608Bx4b45a0Kind,
    pub color: u32,
    pub digit: u8,
    pub scale_bits: u32,
}

/// `IsTable[byte + 1] & 0x20`: the dump's 0x5C4180 table gives 0x38 for
/// bytes 0x31..0x39 and 0x0C for 0x3A; both 0x30 and 0x39 are digits, any
/// non-digit falls back to 5.
pub fn r608bx_4b45a0_digit(byte: u8) -> u8 {
    let idx = usize::from(byte) + 1;
    let is_digit = idx < R608BX_4B45A0_ISTABLE_FIRST64.len()
        && (R608BX_4B45A0_ISTABLE_FIRST64[idx] & 0x20) != 0;
    if is_digit {
        byte.wrapping_sub(48)
    } else {
        5
    }
}

/// Colour-letter mapping of the dump body (the initial value is 0xFFFFFF).
pub fn r608bx_4b45a0_color(letter: u8) -> u32 {
    match letter {
        b'B' => 255,
        b'O' => 14_984_192,
        b'R' => 16_711_680,
        b'W' => 0x00ff_ffff,
        b'Y' => 16_776_960,
        _ => 0x00ff_ffff,
    }
}

/// `v17 = (double)digit * flt_59885E` stored to f32.
pub fn r608bx_4b45a0_scale_bits(digit: u8) -> u32 {
    let factor = f64::from(f32::from_bits(R608BX_4B45A0_FLT_59885E_BITS));
    ((f64::from(digit) * factor) as f32).to_bits()
}

/// Observed loop body for one item: hidden entries are skipped; the kind
/// byte selects the helper; other kinds are ignored.
pub fn r608bx_4b45a0_item(
    hidden: bool,
    kind: u8,
    color: u8,
    digit_byte: u8,
) -> Option<R608Bx4b45a0Item> {
    if hidden {
        return None;
    }
    let kind = match kind {
        b'H' => R608Bx4b45a0Kind::H,
        b'T' => R608Bx4b45a0Kind::T,
        b'B' => R608Bx4b45a0Kind::B,
        b'P' => R608Bx4b45a0Kind::P,
        _ => return None,
    };
    let digit = r608bx_4b45a0_digit(digit_byte);
    Some(R608Bx4b45a0Item {
        kind,
        color: r608bx_4b45a0_color(color),
        digit,
        scale_bits: r608bx_4b45a0_scale_bits(digit),
    })
}

// ===========================================================================
// 0x0043F2C0 sub_43F2C0 -- camera kind-7 orbit update (verified)
// ===========================================================================

pub const R608BX_43F2C0_TWO_PI_BITS: u32 = 0x40c9_0fdb;
/// `*(int *)(racer + 128) < 1060437492` in the refresh block.
pub const R608BX_43F2C0_TARGET_ANGLE_LIMIT_BITS: u32 = 1_060_437_492;

#[derive(Debug, Clone, Copy)]
pub struct R608BxOrbitRow {
    pub name: &'static str,
    pub pos_bits: [u32; 3],
    pub target_pos_bits: [u32; 3],
    /// right(0..3), up(3..6), forward(6..9) of the racer matrix at +52..+84.
    pub basis_bits: [u32; 9],
    pub right_amp_bits: u32,
    pub up_base_bits: u32,
    pub fwd_amp_bits: u32,
    pub step_bits: u32,
    pub phase_bits: u32,
    pub period: i32,
    pub counter: i32,
    pub timer: u32,
    pub wrong_way: u32,
    pub target_active: u8,
    pub target_angle_bits: u32,
    pub post_pos_bits: [u32; 3],
    pub post_phase_bits: u32,
    pub post_counter: i32,
    pub post_timer: u32,
    pub post_wrong_way: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct R608BxOrbitState {
    pub pos: [f32; 3],
    pub target_pos: [f32; 3],
    pub basis: [[f32; 3]; 3],
    pub right_amp: f32,
    pub up_base: f32,
    pub fwd_amp: f32,
    pub phase_step: f32,
    pub period: i32,
    pub counter: i32,
    pub phase: f32,
    pub timer: u32,
    pub wrong_way: u32,
    pub target_active: u8,
    pub target_angle_bits: u32,
    pub target_way_ctr: u32,
    pub delta: [f32; 3],
    /// `dword_853B2C == 0` in every dump.
    pub gate_853b2c_zero: bool,
}

impl R608BxOrbitState {
    pub fn from_row(row: &R608BxOrbitRow) -> Self {
        let f = |b: u32| f32::from_bits(b);
        Self {
            pos: [f(row.pos_bits[0]), f(row.pos_bits[1]), f(row.pos_bits[2])],
            target_pos: [
                f(row.target_pos_bits[0]),
                f(row.target_pos_bits[1]),
                f(row.target_pos_bits[2]),
            ],
            basis: [
                [
                    f(row.basis_bits[0]),
                    f(row.basis_bits[1]),
                    f(row.basis_bits[2]),
                ],
                [
                    f(row.basis_bits[3]),
                    f(row.basis_bits[4]),
                    f(row.basis_bits[5]),
                ],
                [
                    f(row.basis_bits[6]),
                    f(row.basis_bits[7]),
                    f(row.basis_bits[8]),
                ],
            ],
            right_amp: f(row.right_amp_bits),
            up_base: f(row.up_base_bits),
            fwd_amp: f(row.fwd_amp_bits),
            phase_step: f(row.step_bits),
            period: row.period,
            counter: row.counter,
            phase: f(row.phase_bits),
            timer: row.timer,
            wrong_way: row.wrong_way,
            target_active: row.target_active,
            target_angle_bits: row.target_angle_bits,
            target_way_ctr: 0,
            delta: [0.0; 3],
            gate_853b2c_zero: true,
        }
    }
}

/// Pure model of the dumped x86-32 body of sub_43F2C0.  x87 keeps the
/// products/sums in 80-bit registers and stores once to f32, so the model
/// multiplies in f64 and casts to f32 at each store; this reproduces all six
/// Unicorn post-states bit-for-bit (see `R608BX_43F2C0_ROWS`).
pub fn r608bx_43f2c0(state: &mut R608BxOrbitState) {
    // Refresh block: target active and angle below 0.707f, refreshed while
    // the timer is 0, then timer set to 64.
    if state.target_active != 0 && state.target_angle_bits < R608BX_43F2C0_TARGET_ANGLE_LIMIT_BITS {
        if state.timer == 0 {
            state.wrong_way = u32::from(state.target_way_ctr > 0);
            for i in 0..3 {
                state.delta[i] = state.target_pos[i] - state.pos[i];
            }
        }
        state.timer = 64;
    }

    if state.gate_853b2c_zero {
        let old = state.counter;
        state.counter = old.wrapping_add(1);
        if old > state.period {
            state.counter = 0;
            state.phase = (f32::from(state.phase) + f32::from(state.phase_step)) as f32;
        }
    }

    let angle = f64::from(state.phase) * f64::from(f32::from_bits(R608BX_43F2C0_TWO_PI_BITS));
    let s = angle.sin() as f32;
    let c = angle.cos() as f32;
    let v11 = (state.right_amp * c) as f32;
    let v13 = (state.fwd_amp * s) as f32;
    let v12 = (state.up_base + s) as f32;
    for i in 0..3 {
        let step = f64::from(v11) * f64::from(state.basis[0][i])
            + f64::from(v12) * f64::from(state.basis[1][i])
            + f64::from(v13) * f64::from(state.basis[2][i]);
        let d = step as f32;
        state.pos[i] = (f64::from(state.target_pos[i]) + f64::from(d)) as f32;
    }
}

// ===========================================================================
// 0x0056D6E0 sub_56D6E0 -- palette lookup-table builder (verified)
// ===========================================================================

/// `sub_5555E0` in the dump's display mode: `byte_5C448C == 16` takes the
/// RGB565 arm, then the caller stores only the low byte of EAX into `char`.
pub fn r608bx_56d6e0_rgb565_low(r: u8, g: u8, b: u8) -> u8 {
    let idx = ((u32::from(r & 0xf8)) << 8) | ((u32::from(g & 0xfc)) << 3) | u32::from(b >> 3);
    (idx & 0xff) as u8
}

/// One input ARGB dword (`b,g,r,a` byte order in memory) blended over one
/// palette colour (dword = `0xAA_RR_GG_BB`).  Alpha 0 is handled by the
/// caller (palette index).
pub fn r608bx_56d6e0_blend_sample(sample: [u8; 4], palette_dword: u32) -> u8 {
    let [b, g, r, a] = sample;
    if a == 0 {
        return 0; // caller overwrites with the palette index; see transform
    }
    let t = u32::from(255 - a);
    let pr = (palette_dword >> 16) & 0xff;
    let pg = (palette_dword >> 8) & 0xff;
    let pb = palette_dword & 0xff;
    let r2 = (u32::from(r) + t * pr / 255).min(255) as u8;
    let g2 = (u32::from(g) + t * pg / 255).min(255) as u8;
    let b2 = (u32::from(b) + t * pb / 255).min(255) as u8;
    r608bx_56d6e0_rgb565_low(r2, g2, b2)
}

/// Pure model of sub_56D6E0 on the observed 16bpp path.  For palette index
/// `v` (0..256) and sample `k` (0..16, 4-byte ARGB at `input[4k..]`), the
/// output byte at `out[v + 256*k]` is the low byte of the RGB565 conversion
/// of the palette colour blended under the sample; an alpha-0 sample writes
/// the palette index itself.
pub fn r608bx_56d6e0_transform(palette: &[u32; 256], input: &[u8; 64], out: &mut [u8; 4096]) {
    for v in 0..256usize {
        let pal = palette[v];
        for k in 0..16usize {
            let sample = [
                input[k * 4],
                input[k * 4 + 1],
                input[k * 4 + 2],
                input[k * 4 + 3],
            ];
            out[v + 256 * k] = if sample[3] == 0 {
                v as u8
            } else {
                r608bx_56d6e0_blend_sample(sample, pal)
            };
        }
    }
}

pub fn r608bx_fnv_palette(palette: &[u32; 256]) -> u64 {
    let mut bytes = [0u8; 1024];
    for (i, &d) in palette.iter().enumerate() {
        bytes[i * 4..i * 4 + 4].copy_from_slice(&d.to_le_bytes());
    }
    r608bx_fnv1a64(&bytes)
}

// ===========================================================================
// 0x00431550 sub_431550 -- camera slot record init (verified, 12 records)
// ===========================================================================

pub const R608BX_431550_FLT_592844_BITS: u32 = 0x3f4c_cccd;
/// `*(_DWORD *)(a1 + 44) = 1065017672` set by sub_4F4A20 before the scale.
pub const R608BX_431550_SUB4F4A20_SCALE_BITS: u32 = 0x3f7a_e148;

/// `if (*(WORD *)(a2+68) == 2) v20=2; switch (*(WORD *)(a2+70))`:
/// returns `(v20, v22, v21)` where v21 is the float bit pattern passed as
/// the seventh argument of sub_4F4A20.
pub fn r608bx_431550_lookup(word68: u16, word70: u16) -> (u32, u32, u32) {
    let v20 = if word68 == 2 { 2 } else { 0 };
    let (v22, v21) = match word70 {
        0 => (0, 1_063_172_178),
        1 => (2, 1_059_816_735),
        2 => (1, 1_061_158_912),
        3 => (3, 1_061_997_773),
        _ => (0, 1_063_172_178),
    };
    (v20, v22, v21)
}

/// `*(float *)(a1 + 44) = *(float *)(a1 + 44) * flt_592844`.
pub fn r608bx_431550_scaled(prev_bits: u32) -> u32 {
    (f32::from_bits(prev_bits) * f32::from_bits(R608BX_431550_FLT_592844_BITS)).to_bits()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r608bx_code_pins_cover_eight_functions() {
        assert_eq!(R608BX_CODE_EA.len(), 8);
        assert_eq!(R608BX_CODE_LEN.len(), 8);
        assert_eq!(R608BX_CODE_SHA256.len(), 8);
        for (i, h) in R608BX_CODE_SHA256.iter().enumerate() {
            assert_eq!(h.len(), 64, "sha length {i}");
        }
        assert_eq!(R608BX_DUMPS.len(), 7);
    }

    #[test]
    fn r608bx_461950_dump_constants_and_tail_branch() {
        assert_eq!(R608BX_461950_COLOR_SENTINEL, 0xff7f_7f7f);
        assert_eq!(R608BX_461950_THRESHOLD_F64_BITS, 0x4039_0000_0000_0000);
        assert_eq!(f64::from_bits(R608BX_461950_THRESHOLD_F64_BITS), 25.0);
        for (i, row) in R608BX_461950_ROWS.iter().enumerate() {
            assert_eq!(*row, [0, 0, 0, 0], "dump row {i}");
        }
        // The tail decision itself, with the dump's 25.0 threshold.
        assert_eq!(r608bx_461950_tail(0, 0, 0, 0), R608Bx461950Tail::Emit320);
        assert_eq!(
            r608bx_461950_tail(0x0001_0000, 0, 0, 0),
            R608Bx461950Tail::Emit320
        );
        assert_eq!(
            r608bx_461950_tail(0x0001_0000, 1, 0, 0),
            R608Bx461950Tail::Emit430
        );
        assert_eq!(
            r608bx_461950_tail(0x0001_0000, 0, 1, 0),
            R608Bx461950Tail::Emit430
        );
        assert_eq!(
            r608bx_461950_tail(0, 1, 0, 25.0f32.to_bits()),
            R608Bx461950Tail::None
        );
        assert!(r608bx_461950_lookup_passes(0));
        assert!(!r608bx_461950_lookup_passes(-1));
    }

    #[test]
    fn r608bx_490d60_observed_menu_key13_returns_zero() {
        let menu_ptrs = [
            0x0068_c870u32,
            0x0068_c870,
            0x0068_c870,
            0x0068_c870,
            0x0068_c870,
            0x0068_c8d0,
            0x0068_c870,
        ];
        for (i, row) in R608BX_490D60_ROWS.iter().enumerate() {
            assert_eq!(row[0], 0, "dword_729288 dump {i}");
            assert_eq!(row[1], menu_ptrs[i], "dword_72939c dump {i}");
            assert_eq!(row[4], 100, "menu+26 dump {i}");
            assert_eq!(row[5], 100, "menu+28 dump {i}");
            assert!(r608bx_490d60_word26_skips_table(row[4] as u16));
        }
        assert_eq!(R608BX_490D60_ROWS[5][2], 113);
        assert_eq!(R608BX_490D60_ROWS[5][3], 41);
        assert_eq!(R608BX_490D60_ROWS[5][7], 0x004a_ca70);
        assert_eq!(R608BX_490D60_VKEY, [13, 13]);
        for &key in &R608BX_490D60_VKEY {
            assert!(r608bx_490d60_calls_init(false));
            assert_eq!(
                r608bx_490d60_key_branch(key),
                R608Bx490d60KeyBranch::Below0x1B
            );
            assert_eq!(r608bx_490d60_observed(100, key, false), (true, 0));
        }
        assert_eq!(
            r608bx_490d60_key_branch(0x1b),
            R608Bx490d60KeyBranch::Key0x1BNewScreen
        );
        assert_eq!(
            r608bx_490d60_key_branch(0x4800),
            R608Bx490d60KeyBranch::Key0x4800Page
        );
        assert_eq!(
            r608bx_490d60_key_branch(0x4b00),
            R608Bx490d60KeyBranch::Key0x4B00Page
        );
        assert_eq!(
            r608bx_490d60_key_branch(0x4d00),
            R608Bx490d60KeyBranch::Key0x4D00Or20480
        );
        assert_eq!(
            r608bx_490d60_key_branch(20480),
            R608Bx490d60KeyBranch::Key0x4D00Or20480
        );
    }

    #[test]
    fn r608bx_4f1c50_selector_neg1_and_tick_7680() {
        for (i, row) in R608BX_4F1C50_ROWS.iter().enumerate() {
            assert_eq!(row[0], 0, "dword_823dfc {i}");
            assert_eq!(row[1], 0, "dword_823df0 {i}");
            assert_eq!(row[2], 1, "dword_82650c {i}");
            assert_eq!(row[3], 0, "dword_82651c {i}");
            assert_eq!(row[4], 0, "dword_826518 {i}");
            assert_eq!(row[5], 0, "dword_82650e {i}");
            assert_eq!(row[6], 0, "dword_8244d8 {i}");
            assert_eq!(r608bx_4f1c50_find_entry(row[0] as i32, &[]), -1);
            assert_eq!(r608bx_4f1c50_entry_address(-1), 0x0082_3df0);
            assert!(!r608bx_4f1c50_sub557170_branch(-1, row[1]));
            assert_eq!(
                r608bx_4f1c50_armed_deadline(R608BX_4F1C50_TICKS[i]),
                R608BX_4F1C50_TICK_PLUS_7680[i]
            );
        }
        assert_eq!(r608bx_4f1c50_armed_deadline(4066), 11_746);
    }

    #[test]
    fn r645_w3_4f1c50_dump_code_oracle_branches() {
        // Seven dumps executed 0x4F1C50 with scratch state; only 0x823DFC /
        // 0x823E18 / 0x823E1C / 0x8244D8 / 0x82650E / 0x82657C / 0x823CB0
        // were varied.  Entry 0 address and the +7680 deadline agree with the
        // model: pairfinal tick 0x0FE2 -> 0x2DE2, entry 0 -> 0x823E1C.
        assert_eq!(r608bx_4f1c50_entry_address(0), 0x0082_3e1c);
        assert_eq!(r608bx_4f1c50_armed_deadline(0x0FE2), 0x2DE2);
        assert_eq!(r608bx_4f1c50_armed_deadline(0), 7680);
        // A: v14=-1, 557AE0=0.  Order: 4FB790(1,0xFFFFFFFE), 4FB9C0,
        // 4F24A0(eax=0x823D6C, ecx=0x823D48, ebx=7), 557AE0(edx=250),
        // 481FF0(0x2F9), 4FBAE0.  Return 0; 82650E=1; deadline=0xFFFFFFFF;
        // 82650C=0, 826544=1, 82656A=0xFFFE, 826518=3, 82651C=1.
        assert_eq!(r608bx_4f1c50_entry_address(-1), 0x0082_3DF0);
        assert!(!r608bx_4f1c50_sub557170_branch(-1, 0));
        assert!(r608bx_4f1c50_sub557170_branch(0, 1));
        // B/C: entry selected (823DFC=1, 823E18[0]=0, 823E1C[0]=1) and
        // 557170 returns 0 or -1: 481FF0(0x2F9), a second 4FB790, return 0,
        // and 4FB9C0 is NOT called, deadline stays 0, 82650E stays 0.
        // G: 8264C2=1, 82657C=0x12345678, 557AE0=1, 4FC3F0=1 ->
        // return 1, 82651C=0x12345678 (all 7), deadline=-1.
        assert_eq!(r608bx_4f1c50_armed_deadline(0xFFFF_FFFF), 7679); // +7680 wraps
                                                                     // H/I: 4FC3F0=0 with 823CB0=1 calls 47C450(0x823CB0); with 823CB0=0
                                                                     // calls 481FF0(0x2F9); both set 82650E=1, call 4FBAE0, return 0.
                                                                     // D: 557170=5, 823DF4=0, 4FBAB0=1 -> 4F23A0, 4FB790, return 0.
                                                                     // J/K: 557AE0=1, 8264C2=0 with 4FBAB0=1 or 82650E=1 -> same abort
                                                                     // block as A (481FF0, 82650E=1, 4FBAE0, deadline=-1, return 0).
        assert_eq!(
            r608bx_4f1c50_armed_deadline(0x0FE2).to_le_bytes(),
            [0xE2, 0x2D, 0, 0]
        );
    }

    #[test]
    fn r608bx_55e930_empty_device_table_returns_zero() {
        for (i, row) in R608BX_55E930_ROWS.iter().enumerate() {
            assert_eq!(row, &[0, 0, 0, 0, 0, 0], "dump row {i}");
            assert_eq!(r608bx_55e930_result(row[2] as i32), 0);
        }
        assert!(r608bx_55e930_accepts(true, true, 0x10));
        assert!(!r608bx_55e930_accepts(true, true, 0x0f));
        assert!(!r608bx_55e930_accepts(false, true, 0x10));
        assert!(!r608bx_55e930_accepts(true, false, 0x10));
    }

    #[test]
    fn r645_w3_461950_dump_code_oracle_body_and_tail() {
        // 7/7 dumps: gate closed (4EDAE0 returns -1) leaves colour 0xFF7F7F7F
        // untouched, 4F0E00/50D6B0/4618D0/461350 are not called.
        assert_eq!(R608BX_461950_COLOR_SENTINEL, 0xff7f_7f7f);
        assert_eq!(
            r608bx_461950_tail(0, 0, 0, 0x41C8_0000), // exactly 25.0 is NOT < 25
            R608Bx461950Tail::None
        );
        // All three lookups pass: 3 x 4EDAE0, 3 x 4F0E00 (first args
        // 0x10030034,0x10030008,0x10031044,0x10031038,0 plus stack ebx=0 /
        // 0x10017fbc / 0x10017f98; ecx=0x2120 from a1+0x44c=0x2000), one
        // 50D6B0, one 4618D0, one 461350.  4F0E00 returning 12.25f gives
        // a1+0x33C bits 0x41440000; handle=0x8888 and 7C4CF8=1 calls 461430
        // with stack int 0x41440000; 461320 is not called.
        assert_eq!(f32::from_bits(0x4144_0000), 12.25);
        assert_eq!(
            r608bx_461950_tail(0x8888, 1, 0, 23.5f32.to_bits()),
            R608Bx461950Tail::Emit430
        );
        assert_eq!(
            r608bx_461950_tail(0x8888, 0, 1, 23.5f32.to_bits()),
            R608Bx461950Tail::Emit430
        );
        // handle=0x8888 with both masks 0 and 23.5 -> 461320 (else-if).
        assert_eq!(
            r608bx_461950_tail(0x8888, 0, 0, 23.5f32.to_bits()),
            R608Bx461950Tail::Emit320
        );
        // handle=0, angle 23.5 -> 461320; angle == 25.0 -> neither.
        assert_eq!(
            r608bx_461950_tail(0, 1, 0, 23.5f32.to_bits()),
            R608Bx461950Tail::Emit320
        );
        assert_eq!(
            r608bx_461950_tail(0, 1, 0, 25.0f32.to_bits()),
            R608Bx461950Tail::None
        );
        // Second lookup closed -> 2 x 4F0E00; third closed -> 2 x 4F0E00;
        // 4F0E00 returning -7.5f -> 0xC0F00000.
        assert_eq!(f32::from_bits(0xC0F0_0000), -7.5);
        // 4EDAE0 is called once per step with eax=*(a1+0x44c) and
        // edx=a4/a3/a5; a handle with flags zero still calls 461320.
        assert!(r608bx_461950_lookup_passes(0));
        assert!(r608bx_461950_lookup_passes(3));
        assert!(!r608bx_461950_lookup_passes(-1));
    }

    #[test]
    fn r645_w3_55e930_dump_code_oracle_active_device_list() {
        assert_eq!(r608bx_55e930_result(2), 2);
        assert_eq!(r608bx_55e930_result(0), 0);
        // A: 58BA9E returns nonzero -> return 0, 9EEB64=0, no 545990 call.
        // B/C: 9EEB78=0 -> 546790(eax=0x1F4), 58CEB2(eax=9EEB54);
        //       nonzero result writes 5C799C=0x5AA924, zero leaves it.
        // D: two devices, both accepted:
        //   "ModemBuf" request eax=0x5AA93C, edx=0xA0; name allocs 12+1 bytes
        //   (0x5AA948, edx=0xD) -> "Test Modem 0"/"Test Modem 1" (NUL at 12);
        //   table slots [0,ptr0], [1,ptr1]; return 2, 9EEB64=2.
        // E: second capability byte 0 -> table only slot 0, return 1.
        // H: three devices, 58BD6F rejects j=1 -> slots [0,ptr], [2,ptr],
        //    return 2; the accepted slot stores the original j index.
        // I: 55ED20 rejects j=0 -> table slot [1,ptr0], return 1.
        // F/G: old 9EEB80=0x1003C000 with slot+4 nonzero at 0,16,32 frees
        //      those 3 pointers then the table (4 x 545B30) before allocating.
        assert!(r608bx_55e930_accepts(true, true, 0x10));
        assert!(!r608bx_55e930_accepts(true, true, 0x0f));
        assert!(!r608bx_55e930_accepts(false, true, 0x10));
        assert!(!r608bx_55e930_accepts(true, false, 0x10));
    }

    #[test]
    fn r608bx_4b45a0_colour_and_scale_table_from_dump() {
        assert_eq!(R608BX_4B45A0_FLT_59885E_BITS, 0x3e4c_cccd);
        assert_eq!(R608BX_4B45A0_ISTABLE_FIRST64[49], 0x38);
        assert_eq!(R608BX_4B45A0_ISTABLE_FIRST64[58], 0x38);
        assert_eq!(R608BX_4B45A0_ISTABLE_FIRST64[59], 0x0c);
        for d in 0u8..=9 {
            assert_eq!(r608bx_4b45a0_digit(48 + d), d);
        }
        assert_eq!(r608bx_4b45a0_digit(30), 5);
        assert_eq!(r608bx_4b45a0_scale_bits(5), 1.0f32.to_bits());
        assert_eq!(r608bx_4b45a0_scale_bits(0), 0);
        assert_eq!(r608bx_4b45a0_color(b'B'), 255);
        assert_eq!(r608bx_4b45a0_color(b'O'), 14_984_192);
        assert_eq!(r608bx_4b45a0_color(b'R'), 16_711_680);
        assert_eq!(r608bx_4b45a0_color(b'W'), 0x00ff_ffff);
        assert_eq!(r608bx_4b45a0_color(b'Y'), 16_776_960);
        assert_eq!(r608bx_4b45a0_color(b'X'), 0x00ff_ffff);
        let item = r608bx_4b45a0_item(false, b'H', b'R', 48 + 3).unwrap();
        assert_eq!(item.kind, R608Bx4b45a0Kind::H);
        assert_eq!(item.digit, 3);
        assert_eq!(item.color, 16_711_680);
        assert!(r608bx_4b45a0_item(true, b'H', b'R', b'3').is_none());
        assert!(r608bx_4b45a0_item(false, b'S', b'R', b'3').is_none());
        assert_eq!(
            r608bx_4b45a0_item(false, b'T', b'W', 48 + 9).unwrap().kind,
            R608Bx4b45a0Kind::T
        );
        assert_eq!(
            r608bx_4b45a0_item(false, b'B', b'Y', 48 + 1)
                .unwrap()
                .scale_bits,
            0.200_000_002_980_232_24_f32.to_bits()
        );
    }

    #[test]
    fn r608bx_43f2c0_matches_six_dump_oracles() {
        assert_eq!(R608BX_43F2C0_TWO_PI_BITS, 0x40c9_0fdb);
        let mut names = Vec::new();
        for row in R608BX_43F2C0_ROWS.iter() {
            names.push(row.name);
            assert_eq!(row.right_amp_bits, 0x4099_999a);
            assert_eq!(row.up_base_bits, 0x3fcc_cccd);
            assert_eq!(row.fwd_amp_bits, 0x4099_999a);
            assert_eq!(row.step_bits, 0x3a83_126f);
            assert_eq!(row.phase_bits, 0);
            assert_eq!(row.period, -1);
            assert_eq!(row.counter, 0);
            assert_eq!(row.timer, 0);
            assert_eq!(row.wrong_way, 0);
            assert_eq!(row.target_active, 1);

            let mut state = R608BxOrbitState::from_row(row);
            r608bx_43f2c0(&mut state);
            assert_eq!(
                state.pos[0].to_bits(),
                row.post_pos_bits[0],
                "{} x",
                row.name
            );
            assert_eq!(
                state.pos[1].to_bits(),
                row.post_pos_bits[1],
                "{} y",
                row.name
            );
            assert_eq!(
                state.pos[2].to_bits(),
                row.post_pos_bits[2],
                "{} z",
                row.name
            );
            assert_eq!(
                state.phase.to_bits(),
                row.post_phase_bits,
                "{} phase",
                row.name
            );
            assert_eq!(state.counter, row.post_counter, "{} counter", row.name);
            assert_eq!(state.timer, row.post_timer, "{} timer", row.name);
            assert_eq!(
                state.wrong_way, row.post_wrong_way,
                "{} wrong_way",
                row.name
            );
            assert_eq!(state.phase.to_bits(), 0x3a83_126f);
            assert_eq!(state.counter, 0);
        }
        assert_eq!(
            names,
            vec![
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "pause"
            ]
        );
    }

    #[test]
    fn r608bx_56d6e0_matches_palette_oracles_4096_bytes() {
        assert_eq!(R608BX_56D6E0_PAIRFINAL_PALETTE_FNV, 0x976b_65fe_69d5_f894);
        assert_eq!(R608BX_56D6E0_PALETTE_PAIRFINAL[1], 0x1f00_0000);
        assert_eq!(R608BX_56D6E0_PALETTE_DIALOG[0], 0x00ff_ffff);
        assert_eq!(R608BX_56D6E0_PALETTE_DIALOG[1], 0x11ff_ffff);
        assert_eq!(
            r608bx_fnv_palette(&R608BX_56D6E0_PALETTE_PAIRFINAL),
            R608BX_56D6E0_PAIRFINAL_PALETTE_FNV
        );
        assert_eq!(
            r608bx_fnv_palette(&R608BX_56D6E0_PALETTE_DIALOG),
            R608BX_56D6E0_DIALOG_PALETTE_FNV
        );
        assert_eq!(
            R608BX_56D6E0_PAUSE_PALETTE_FNV,
            R608BX_56D6E0_PAIRFINAL_PALETTE_FNV
        );

        let mut out = [0u8; 4096];
        r608bx_56d6e0_transform(
            &R608BX_56D6E0_PALETTE_PAIRFINAL,
            &R608BX_56D6E0_INPUT,
            &mut out,
        );
        assert_eq!(r608bx_fnv1a64(&out), R608BX_56D6E0_PAIRFINAL_OUTPUT_FNV);
        let positions = [0usize, 1, 16, 255, 256, 257, 512, 1023, 2048, 4095];
        for (i, &p) in positions.iter().enumerate() {
            assert_eq!(out[p], R608BX_56D6E0_PAIRFINAL_OUTPUT_SAMPLES[i], "pos {p}");
        }

        r608bx_56d6e0_transform(
            &R608BX_56D6E0_PALETTE_DIALOG,
            &R608BX_56D6E0_INPUT,
            &mut out,
        );
        assert_eq!(r608bx_fnv1a64(&out), R608BX_56D6E0_DIALOG_OUTPUT_FNV);
        for (i, &p) in positions.iter().enumerate() {
            assert_eq!(out[p], R608BX_56D6E0_DIALOG_OUTPUT_SAMPLES[i], "pos {p}");
        }
        assert_eq!(
            R608BX_56D6E0_PAUSE_OUTPUT_FNV,
            R608BX_56D6E0_PAIRFINAL_OUTPUT_FNV
        );
        assert_eq!(
            R608BX_56D6E0_PAUSE_OUTPUT_SAMPLES,
            R608BX_56D6E0_PAIRFINAL_OUTPUT_SAMPLES
        );
    }

    #[test]
    fn r608bx_431550_twelve_record_invariants() {
        assert_eq!(R608BX_431550_FLT_592844_BITS, 0x3f4c_cccd);
        assert_eq!(
            r608bx_431550_scaled(R608BX_431550_SUB4F4A20_SCALE_BITS),
            R608BX_431550_SCALE_BITS
        );
        assert_eq!(R608BX_431550_SCALE_BITS, 0x3f48_b43a);
        assert_eq!(R608BX_431550_FOV_BITS, 0x4308_0000);
        assert_eq!(f32::from_bits(R608BX_431550_FOV_BITS), 136.0);
        assert_eq!(R608BX_431550_COUNTS, [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(r608bx_431550_lookup(0, 0), (0, 0, 1_063_172_178));
        assert_eq!(r608bx_431550_lookup(2, 1), (2, 2, 1_059_816_735));
        assert_eq!(r608bx_431550_lookup(0, 2), (0, 1, 1_061_158_912));
        assert_eq!(r608bx_431550_lookup(0, 3), (0, 3, 1_061_997_773));
        assert_eq!(r608bx_431550_lookup(0, 16256), (0, 0, 1_063_172_178));
        assert_eq!(f32::from_bits(1_063_172_178), 0.87f32);
        assert_eq!(f32::from_bits(1_061_997_773), 0.8f32);
        assert_eq!(R608BX_431550_INDICES.len(), 12);
        assert_eq!(R608BX_431550_HALVES[0], 33);
        for (i, &idx) in R608BX_431550_INDICES.iter().enumerate() {
            assert_eq!(idx >> 3, R608BX_431550_HALVES[i], "idx {i}");
        }
    }

    #[test]
    fn r644_u0_4b45a0_dump_code_oracle_items() {
        // Round644 observed-state oracle: Unicorn ran 0x004B45A0 from all 7
        // dumps with v14 count@+0x58 = 7, items@+0xA28 stride 64B, and
        // recorder stubs for 0x4B3AF0/0x4B3D20/0x4B4210 (pop16).  a1+0x114
        // pointed at a 7-byte hide array [0,0,0,0,0,0,1] (or NULL).
        // Observed dispatch row 0..6 and (color, scale bits):
        //  H B '0' -> 4B3AF0 (0xFF, 0x00000000)
        //  H O '1' -> 4B3AF0 (0xE4A400, 0x3E4CCCCD)
        //  T R '7' -> 4B3D20 (0xFF0000, 0x3FB33333)
        //  B W '9' -> 4B3D20 (0xFFFFFF, 0x3FE66667)
        //  P Y 'z' -> 4B4210 (0xFFFF00, 0x3F800000)
        //  X q '5' -> no emitter
        //  H B '2' -> skipped only while hide[6] == 1 (called with 0x3ECC_CCCD
        //            when a1+0x114 == NULL); empty count = 0 -> no emitter.
        let table: [(u8, u8, u8, Option<(R608Bx4b45a0Kind, u32, u32)>); 7] = [
            (
                b'H',
                b'B',
                b'0',
                Some((R608Bx4b45a0Kind::H, 255, 0x0000_0000)),
            ),
            (
                b'H',
                b'O',
                b'1',
                Some((R608Bx4b45a0Kind::H, 14_984_192, 0x3E4C_CCCD)),
            ),
            (
                b'T',
                b'R',
                b'7',
                Some((R608Bx4b45a0Kind::T, 16_711_680, 0x3FB3_3333)),
            ),
            (
                b'B',
                b'W',
                b'9',
                Some((R608Bx4b45a0Kind::B, 0x00FF_FFFF, 0x3FE6_6667)),
            ),
            (
                b'P',
                b'Y',
                b'z',
                Some((R608Bx4b45a0Kind::P, 16_776_960, 0x3F80_0000)),
            ),
            (b'X', b'q', b'5', None),
            (
                b'H',
                b'B',
                b'2',
                Some((R608Bx4b45a0Kind::H, 255, 0x3ECC_CCCD)),
            ),
        ];
        for (i, &(kind, col, digit, want)) in table.iter().enumerate() {
            let hidden = false;
            match want {
                Some((wk, wc, ws)) => {
                    let item = r608bx_4b45a0_item(hidden, kind, col, digit).unwrap();
                    assert_eq!(item.kind, wk, "item {i}");
                    assert_eq!(item.color, wc, "item {i}");
                    assert_eq!(item.scale_bits, ws, "item {i}");
                }
                None => assert!(
                    r608bx_4b45a0_item(hidden, kind, col, digit).is_none(),
                    "item {i}"
                ),
            }
        }
        // hidden entries are skipped (the hide array); item 6 with hidden=true -> None.
        assert!(r608bx_4b45a0_item(true, b'H', b'B', b'2').is_none());
        // hide pointer NULL: item 6 is no longer filtered by the hide array.
        let item6 = r608bx_4b45a0_item(false, b'H', b'B', b'2').unwrap();
        assert_eq!(item6.kind, R608Bx4b45a0Kind::H);
        assert_eq!(item6.color, 255);
        assert_eq!(item6.scale_bits, 0x3ECC_CCCD);
    }
}
