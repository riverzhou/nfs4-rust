//! Round 609 Batch BZ -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every number below is read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog, pause) or produced by the
//! Unicorn oracle (`build/recon/agent_round609/batch_bz/`) executing the
//! dumped x86-32 body against that same dump's memory.  Sparse VAs are never
//! indexed as `mmap[VA]`.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x0053A9F0 | `sub_53A9F0` | 7/7 dumps mode=0, table[0]=0, word_82650C=1, 7C4BEC=0, 82651C=0 -> text ids [557,123,88,124], enabled [1,0,0,0] |
//! | 0x00464200 | `sub_464200` | 7/7 dumps 7C4B40=10, 5B251C=0x69891C (+8=0x40), 7C4CDC=0, 7C4B4C=0; option strings 0x593D30/40/55/65 |
//! | 0x004A3E20 | `sub_4A3E20` | 7/7 dumps 741404=0, 82651C=0, 7C4C9C=0, 7C4C3A word=0; tables 5B8868=[10,8,...], 5B87F8=[30,25,20,16,12,8,4,0] |
//! | 0x00528200 | `sub_528200` | 5BF314 counts [0,1,1,30,5,1,1,1,1,1,1,1,2,3,15,1]; 8287C0=8; flt_59EF71=0.5f; dbl_59EF75=0.2, dbl_59EF7D=-0.1 |
//! | 0x004AD680 | `sub_4AD680` | strings "opcars"/"owned"/"(AAA)"/"(AA)"/"(A)"/"(B)"; dword_679588 32B all zero; text ids 0x2F4..0x2F7 |
//! | 0x0054A150 | `sub_54A150` | 7/7 dumps byte_9EF370=1, 9E6FC4[0]!=0 and 9E6FC4[1..31]=0 -> slot 1, byte_9E7044[1]=1 |
//! | 0x0054F6F0 | `sub_54F6F0` | 7/7 dumps 9ED650 +0x14=640, +0x18=480, +0x1C=0, +0x460=0, +0x461=1, +0x464=0, +0x10=0; 5C4374=0 |
//! | 0x00420C30 | `sub_420C30` | 729284=[1,1,1,1,1,0,1], 5CEA60=0, 5CEB94=0, 5CEA54=0, 5CEA68=0, 5CEA6C=0, 5CEA70=[2,2,2,2,2,1,2], 5ADCEC=1, 5ADCF0=0xFFFFFFFF |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump constant in this module.
pub const R609BZ_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R609BZ_CODE_EA: [u32; 8] = [
    0x0053_A9F0,
    0x0046_4200,
    0x004A_3E20,
    0x0052_8200,
    0x004A_D680,
    0x0054_A150,
    0x0054_F6F0,
    0x0042_0C30,
];
pub const R609BZ_CODE_LEN: [u32; 8] = [414, 413, 413, 406, 402, 400, 399, 395];
pub const R609BZ_CODE_SHA256: [&str; 8] = [
    "119d63eab858fc8880255d96847cec7b667a2d9320b2c64cb4f58385f2a95e5c",
    "4724f365e0136e14ce4bb087051c86f032d38484626bf7d68605d8a4c5feaec8",
    "39c927ba3d0553f216942731de3c525694a3bf76f3844dd7ad300488ac76d1d1",
    "16261c2aacb7b1789097d0382700b99af5754be329d2f63add6da603ea956389",
    "36cae422561e23edbc3430be32ad86371ac87ddbfa4f2412d3e215785fb6b173",
    "045b4d27e8c293de6fe050da446fa9cd612ef72e63662b80478b63c27a90b328",
    "abdae700d9eef28c9845325a6118402fe8c8e75dfb84b1c4da517bcd83e39f9b",
    "fea191ee3ad3a31ae08aa60686901cea030333bf247523aca1c405f06b537092",
];

#[inline]
pub fn r609bz_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

// ===========================================================================
// 0x0053A9F0 -- four-entry race/menu option state update
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz53Inputs {
    pub mode: u32,
    pub mode_entry: u32,
    pub table0: u32,
    pub word_82650c: u16,
    pub dword_7c4bec: i32,
    pub dword_82651c: u32,
    pub unk_8af1b0_value: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz53Plan {
    pub ids: [u32; 4],
    pub enabled: [u8; 4],
    pub flags: [u8; 4],
}

/// Pure model of `sub_53A9F0`: emits four `sub_4609B0(slot, enabled, text, flag)`
/// calls whose text pointers come from `sub_530080(id)`.
pub fn r609bz_53a9f0_plan(s: &R609Bz53Inputs) -> R609Bz53Plan {
    let is_mode1 = s.mode == 1;
    let v11: u8 = if is_mode1 { 0 } else { 1 };
    let v15: u8 = v11;

    let mut ids = [0u32; 4];
    let mut enabled = [0u8; 4];
    let mut flags = [0u8; 4];

    ids[0] = 557;
    enabled[0] = v11;
    flags[0] = v15;

    ids[1] = 123;
    enabled[1] = u8::from(s.mode_entry != 0);
    flags[1] = 1;

    ids[2] = 88;
    let cond2 = s.mode == 0 && s.word_82650c != 0 && s.dword_7c4bec == 4;
    if cond2 {
        flags[2] = 1;
        enabled[2] = u8::from(s.table0 != 0);
    }

    if s.dword_82651c == 2 {
        let mut v14 = s.mode_entry != 0;
        if is_mode1 {
            ids[3] = 125;
            flags[3] = 1;
            enabled[3] = u8::from(v14);
        } else {
            ids[3] = 124;
            if s.unk_8af1b0_value > 40 {
                v14 = false;
            }
            flags[3] = 1;
            enabled[3] = u8::from(v14);
        }
    } else {
        ids[3] = 124;
    }

    R609Bz53Plan {
        ids,
        enabled,
        flags,
    }
}

/// 7/7 dump rows: mode=0, table[0]=0, word_82650C=1, 7C4BEC=0, 82651C=0.
pub const R609BZ_53_MODE: [u32; 7] = [0; 7];
pub const R609BZ_53_MODE_ENTRY: [u32; 7] = [0; 7];
pub const R609BZ_53_TABLE0: [u32; 7] = [0; 7];
pub const R609BZ_53_WORD_82650C: [u16; 7] = [1; 7];
pub const R609BZ_53_DWORD_7C4BEC: [i32; 7] = [0; 7];
pub const R609BZ_53_DWORD_82651C: [u32; 7] = [0; 7];
pub const R609BZ_53_EXPECT_IDS: [u32; 4] = [557, 123, 88, 124];
pub const R609BZ_53_EXPECT_ENABLED: [u8; 4] = [1, 0, 0, 0];
pub const R609BZ_53_EXPECT_FLAGS: [u8; 4] = [1, 1, 0, 0];

/// Oracle-patched branch scenarios: `(mode, mode_entry, table0, word, 7C4BEC, 82651C, 4E5530)`.
pub const R609BZ_53_SCENARIOS: [[i32; 7]; 6] = [
    [1, 1, 1, 1, 4, 2, 41],
    [0, 1, 1, 1, 4, 2, 40],
    [0, 1, 1, 1, 4, 2, 41],
    [0, 0, 0, 1, 4, 2, 0],
    [1, 0, 0, 0, 4, 0, 0],
    [0, 0, 0, 0, 0, 0, 0],
];
pub const R609BZ_53_SCENARIO_IDS: [[u32; 4]; 6] = [
    [557, 123, 88, 125],
    [557, 123, 88, 124],
    [557, 123, 88, 124],
    [557, 123, 88, 124],
    [557, 123, 88, 124],
    [557, 123, 88, 124],
];
pub const R609BZ_53_SCENARIO_ENABLED: [[u8; 4]; 6] = [
    [0, 1, 0, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 0],
    [1, 0, 0, 0],
    [0, 0, 0, 0],
    [1, 0, 0, 0],
];
pub const R609BZ_53_SCENARIO_FLAGS: [[u8; 4]; 6] = [
    [0, 1, 0, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [0, 1, 0, 0],
    [1, 1, 0, 0],
];

// ===========================================================================
// 0x00464200 -- options screen label / toggle state
// ===========================================================================

pub const R609BZ_464200_7C4B40: [u32; 7] = [10; 7];
pub const R609BZ_464200_5B251C: [u32; 7] = [0x0069_891C; 7];
pub const R609BZ_464200_5B251C_BYTE8: [u8; 7] = [0x40; 7];
pub const R609BZ_464200_7C4CDC: [u32; 7] = [0; 7];
pub const R609BZ_464200_7C4B4C: [u32; 7] = [0; 7];
pub const R609BZ_464200_OPT_9_STR: u32 = 0x0059_3D55;
pub const R609BZ_464200_OPT_10_STR: u32 = 0x0059_3D65;
pub const R609BZ_464200_OPT_7_STR: u32 = 0x0059_3D30;
pub const R609BZ_464200_OPT_8_STR: u32 = 0x0059_3D40;
pub const R609BZ_464200_FMT_COUNT: u32 = 0x0059_3D29; // "%s: %d"
pub const R609BZ_464200_FMT_FLOAT: u32 = 0x0059_3D7A; // "%s: %s"
pub const R609BZ_464200_TEXT_V12: u32 = 0x157;
pub const R609BZ_464200_TEXT_FINAL: u32 = 0x4E;
pub const R609BZ_464200_BUF_COUNT: u32 = 0x0068_21E0;
pub const R609BZ_464200_BUF_FINAL: u32 = 0x0068_21A0;
/// `*(dword_68A094[10] + 0x380)` read from all seven dumps (object 10 is
/// `dword_7C4B40=10`).  The three gate helpers of `sub_464200` are plain bit
/// tests on this word.
pub const R609BZ_464200_OBJ10_FLAGS_888: [u32; 7] = [0x3802; 7];
/// Four outputs of the real `sub_49C670(0x7C4B40=10, ...)` code executed on
/// each dump state (Unicorn): all four f32 bit patterns are zero in 7/7 dumps.
pub const R609BZ_464200_OUT49_REAL: [u32; 4] = [0; 4];

/// Round648 observed-state oracle (dialog dump, the only one of the seven with
/// the Cr_show screen live): `sub_4643a0` gets its `this` from the framework
/// and calls `sub_47EE80(this, "CAR_SELECT_OBJ3DP1")` before `sub_464200`.
/// 0x0068C9F0 is that real screen object: `[+0x2c]=0x005B2490` (written by the
/// Cr_show creator `sub_4641D0`, and 0x5B2490's slot list includes 0x4641D0 /
/// 0x4643A0 / 0x464410 / 0x464450) and `*(u32*)(+0x16)>>16 = 151`.
/// The 0x68DB34 table is 280-byte-stride and has holes: scanning its first
/// 576 slots (552 non-zero type dwords in dialog, 98 in the race/pause dumps)
/// finds CONVERTIBLE_OPT / CONVERTIBLE_OPT_LIST at 162/163, 306/307 and
/// 416/417.  0x47EE80 starts at 151 and returns 0x698C64 / 0x698D7C in the
/// real dialog dump; those are the same pointers held by the two globals
/// 0x5B24C8 / 0x5B24E4 used by the toggle handler 0x4643A0.
pub const R648_464200_DIALOG_SCREEN_OBJ: u32 = 0x0068_C9F0;
pub const R648_464200_DIALOG_SCREEN_VTABLE_2C: u32 = 0x005B_2490;
pub const R648_464200_DIALOG_START_INDEX: u32 = 151;
pub const R648_464200_DIALOG_OPT_SLOT: usize = 162;
pub const R648_464200_DIALOG_LIST_SLOT: usize = 163;
pub const R648_464200_DIALOG_OPT_ADDR: u32 = 0x0069_8C64;
pub const R648_464200_DIALOG_LIST_ADDR: u32 = 0x0069_8D7C;
pub const R648_464200_DIALOG_WIDGET_SLOTS: usize = 576;
pub const R648_464200_DIALOG_WIDGET_NONZERO: usize = 552;
pub const R648_464200_DIALOG_OPT_FLAGS_BEFORE: u32 = 0x0000_0040;
pub const R648_464200_DIALOG_LIST_FLAGS_BEFORE: u32 = 0x8000_0000;
pub const R648_464200_DIALOG_OPT_FLAGS_AFTER: u32 = 0x0000_0041;
pub const R648_464200_DIALOG_LIST_FLAGS_AFTER: u32 = 0x8000_0001;
pub const R648_464200_DIALOG_4B4C_AFTER: u32 = 0;
pub const R648_464200_DIALOG_5B251C_BYTE8_AFTER: u8 = 0x40;
pub const R648_464200_DIALOG_RET: u32 = 14;
pub const R648_464200_FMT_DOLLARS: u32 = 0x0059_79D8; // "$%0.0f"
pub const R648_464200_DIALOG_TEXT_4E: &str = "Sell Price";
pub const R648_464200_DIALOG_FINAL_TEXT: &str = "Sell Price: $2";

/// `sub_472BE0`: `*(sub_4734F0(10) + 888) & 0x100`.
pub fn r609bz_472be0(flags_888: u32) -> u32 {
    flags_888 & 0x100
}

/// `sub_472C30`: `*(sub_4734F0(10) + 888) & 0x200`.
pub fn r609bz_472c30(flags_888: u32) -> u32 {
    flags_888 & 0x200
}

/// `sub_472A50`: `*(sub_4734F0(10) + 888) & 0x800`.
pub fn r609bz_472a50(flags_888: u32) -> u32 {
    flags_888 & 0x800
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz464200Plan {
    pub count_text_id: Option<u32>,
    pub option_ids: [u32; 2],
    pub option_and: [u8; 2],
    pub option_or: [u8; 2],
    pub any_nonzero: u32,
    pub byte_5b251c8: u8,
    pub final_text_id: u32,
}

/// Pure model of the option-state part of `sub_464200` (the 4 string writes are
/// not part of this plan).  `out49` are the four dwords written by `sub_49C670`.
pub fn r609bz_464200_plan(
    v12: i32,
    r472be0: i32,
    r472c30: i32,
    out49: [u32; 4],
    r472a50: i32,
    byte_5b251c8: u8,
) -> R609Bz464200Plan {
    let count_text_id = if v12 > 0 {
        Some(R609BZ_464200_TEXT_V12)
    } else {
        None
    };
    let branch_a = r472be0 == 0 || r472c30 != 0;
    let (option_ids, option_and, option_or) = if branch_a {
        (
            [R609BZ_464200_OPT_9_STR, R609BZ_464200_OPT_10_STR],
            [0xFF, 0xFF],
            [0x01, 0x01],
        )
    } else {
        (
            [R609BZ_464200_OPT_7_STR, R609BZ_464200_OPT_8_STR],
            [0xFE, 0x7E],
            [0x00, 0x00],
        )
    };
    let any_nonzero = if out49.iter().any(|w| (w & 0x7FFF_FFFF) != 0) {
        1
    } else {
        0
    };
    let byte_5b251c8 = (byte_5b251c8 & !1) | u8::from(r472a50 == 0);
    R609Bz464200Plan {
        count_text_id,
        option_ids,
        option_and,
        option_or,
        any_nonzero,
        byte_5b251c8,
        final_text_id: R609BZ_464200_TEXT_FINAL,
    }
}

// ===========================================================================
// 0x004A3E20 -- per-racer score table accumulation
// ===========================================================================

pub const R609BZ_741404: [u32; 7] = [0; 7];
pub const R609BZ_4A_82651C: [u32; 7] = [0; 7];
pub const R609BZ_4A_7C4C9C: [u32; 7] = [0; 7];
pub const R609BZ_7C4C3A_WORD: [u16; 7] = [0; 7];
pub const R609BZ_5B8868: [u16; 24] = [
    10, 8, 6, 5, 4, 3, 2, 1, 12, 9, 7, 6, 4, 3, 2, 1, 14, 10, 8, 7, 6, 5, 3, 2,
];
pub const R609BZ_5B87F8: [u16; 8] = [30, 25, 20, 16, 12, 8, 4, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz4a3e20Out {
    pub rank_value: [u16; 16],
    pub rank_sum: [u16; 16],
    pub ordinal: [u16; 16],
    pub counter_inc: bool,
}

/// Value written to `0x7C4C3A + 2*rank + 34` for racer loop index `i`.
pub fn r609bz_4a3e20_value(
    dword_82651c: u32,
    dword_7c4c9c: u32,
    i: usize,
    table_5b8868: &[u16; 24],
    table_5b87f8: &[u16; 8],
) -> u16 {
    if dword_82651c == 2 {
        let v11: usize = if dword_7c4c9c == 2 {
            2
        } else if dword_7c4c9c == 1 {
            1
        } else {
            0
        };
        table_5b8868[8 * v11 + i]
    } else {
        table_5b87f8[i]
    }
}

/// Pure model of the two loops of `sub_4A3E20`.
/// `active` is the ascending list of `(loop_i, rank_index)` whose `sub_4A5850`
/// lookup returned non-null.
pub fn r609bz_4a3e20_run(
    active: &[(usize, usize)],
    ordinal_ranks: &[usize],
    dword_82651c: u32,
    dword_7c4c9c: u32,
    table_5b8868: &[u16; 24],
    table_5b87f8: &[u16; 8],
    r52c4f0: bool,
) -> R609Bz4a3e20Out {
    let mut out = R609Bz4a3e20Out {
        rank_value: [0; 16],
        rank_sum: [0; 16],
        ordinal: [0; 16],
        counter_inc: r52c4f0,
    };
    for &(i, rank) in active {
        let v = r609bz_4a3e20_value(dword_82651c, dword_7c4c9c, i, table_5b8868, table_5b87f8);
        out.rank_value[rank] = v;
        out.rank_sum[rank] = out.rank_sum[rank].wrapping_add(v);
    }
    // sub_547C8C(0x7C4C3C, 0x20, 0) zeroes the 16-word ordinal table.
    // Round644 oracle: the second sub_4A5700 sort reorders the list, so the
    // ordinal loop iterates rank indexes `ordinal_ranks` (observed [5,2,7] when
    // the value loop order was [(0,7),(1,2),(2,5)]).
    for (ord, &rank) in ordinal_ranks.iter().enumerate() {
        out.ordinal[rank] = ord as u16;
    }
    out
}

// ===========================================================================
// 0x00528200 -- audio emitter loop (3D voice fan-out)
// ===========================================================================

pub const R609BZ_5BF314_COUNTS: [i32; 16] = [0, 1, 1, 30, 5, 1, 1, 1, 1, 1, 1, 1, 2, 3, 15, 1];
pub const R609BZ_8287C0: [u32; 7] = [8; 7];
pub const R609BZ_FLT_59EF71_BITS: u32 = 0x3F00_0000; // 0.5f
pub const R609BZ_DBL_59EF75_BITS: u64 = 0x3FC9_9999_9999_999A; // 0.2
pub const R609BZ_DBL_59EF7D_BITS: u64 = 0xBFB9_9999_9999_999A; // -0.1
pub const R609BZ_5C3A68_BEFORE: [[u32; 6]; 7] = [
    [
        0xa3a26d33, 0x769b4b7a, 0x2abc21f6, 0x87a77371, 0x65bcae5a, 0x74bed075,
    ],
    [
        0xeaf24b6f, 0x6162612d, 0x195ba0a1, 0x41ece524, 0x15f4bacd, 0x74e09d2a,
    ],
    [
        0x1b3142c1, 0xc7681e2c, 0x804fdcc1, 0x0ad7afe3, 0xbff6e029, 0x74e1b86b,
    ],
    [
        0x57597c70, 0x9bac8eb2, 0xef3a6f70, 0xccf3a3d8, 0xdb7201ff, 0x76913396,
    ],
    [
        0x88cce849, 0xa492d0bb, 0x673d6386, 0xff7ad04e, 0xe2932786, 0x76922050,
    ],
    [
        0x7d4c5dce, 0x62353636, 0xb22dcb46, 0xe8dd5cdd, 0xb960df63, 0x7a761ccf,
    ],
    [
        0x66782a0b, 0x3c4ecefc, 0xe2a3dc60, 0x466d0fa7, 0x2af5e392, 0x7a92bf48,
    ],
];
pub const R609BZ_5474D8_RET: [u32; 7] = [
    0xa71ccce5, 0x32728a59, 0xa2998627, 0x01375402, 0xed3d34b1, 0xae63b85c, 0x716087ea,
];
pub const R609BZ_5474D8_AFTER: [[u32; 6]; 7] = [
    [
        0xa71ccce5, 0x037a5fb1, 0x8cdf1437, 0x6222f240, 0xda7b7ecf, 0x74bed076,
    ],
    [
        0x32728a59, 0x47803ee9, 0xe61dddbc, 0xccc23d1b, 0x8ad557f7, 0x74e09d2b,
    ],
    [
        0xa2998627, 0x87684365, 0xc0002539, 0x3fb04878, 0x34d89894, 0x74e1b86c,
    ],
    [
        0x01375402, 0xa9ddd792, 0x0e3148df, 0x1ef6d96e, 0x52033595, 0x76913397,
    ],
    [
        0xed3d34b1, 0x64704c67, 0xbfdd7bac, 0x58a01825, 0x592547d6, 0x76922051,
    ],
    [
        0xae63b85c, 0x31175a8d, 0xcee22457, 0x1cb45910, 0x33d6fc32, 0x7a761cd0,
    ],
    [
        0x716087ea, 0x0ae85dde, 0xce998ee1, 0xebf5b281, 0xa588a2da, 0x7a92bf49,
    ],
];
pub const R609BZ_5474D8_SIGN: [f32; 7] = [1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0];
/// pairfinal index-14 path: initial sign step + 2 RNG steps per iteration (15).
pub const R609BZ_528200_IDX14_RNG31: [u32; 6] = [
    0x4cffc58a, 0xe44e8619, 0xd850495c, 0x0b348675, 0x88d7ee56, 0x74bed094,
];

/// `sub_5474D8`: six-dword mixed-radix accumulator, returns the new top word.
/// State order is `[dword_5C3A68, 6C, 70, 74, 78, 7C]`.
pub fn r609bz_5474d8_step(state: [u32; 6]) -> (u32, [u32; 6]) {
    let mut n = state;
    let t = n[4] as u64 + n[5] as u64;
    let c1 = (t >> 32) as u32;
    n[4] = t as u32;
    let t = n[3] as u64 + c1 as u64 + n[4] as u64;
    let c2 = (t >> 32) as u32;
    n[3] = t as u32;
    let t = n[2] as u64 + c2 as u64 + n[3] as u64;
    let c3 = (t >> 32) as u32;
    n[2] = t as u32;
    let t = n[1] as u64 + c3 as u64 + n[2] as u64;
    let c4 = (t >> 32) as u32;
    n[1] = t as u32;
    let mut res = n[0].wrapping_add(c4).wrapping_add(n[1]);
    // Short-circuit `&&` chain: increment the lowest word, propagate only on wrap.
    let mut carry = true;
    for i in (1..=5).rev() {
        if carry {
            let (v, o) = n[i].overflowing_add(1);
            n[i] = v;
            carry = o;
        }
    }
    if carry {
        res = res.wrapping_add(1);
    }
    n[0] = res;
    (res, n)
}

/// `sub_5474D8() & 1` chooses the sign applied to `*(v32 + 13)`.
pub fn r609bz_5474d8_sign(result: u32) -> f32 {
    if result & 1 != 0 {
        1.0
    } else {
        -1.0
    }
}

/// Guard at the top of `sub_528200`: index 0 never emits, and index 10 is
/// skipped only when bit 0 of dword_8287C0 is set.
pub fn r609bz_528200_gate(index: i32, dword_8287c0: u32) -> bool {
    if index == 0 {
        return false;
    }
    if index == 10 && (dword_8287c0 & 1) != 0 {
        return false;
    }
    true
}

/// `fild count; fmul scale; fistp` uses round-to-nearest-even.
pub fn r609bz_528200_iterations(count: i32, scale: f32) -> i32 {
    (count as f64 * scale as f64).round_ties_even() as i32
}

/// `sub_4E9C80`: in-place float normalization; returns the input on zero length.
pub fn r609bz_528200_normalize(v: [f32; 3]) -> [f32; 3] {
    let len2 = v[1] * v[1] + v[0] * v[0] + v[2] * v[2];
    let len = len2.sqrt();
    if len.abs() != 0.0 {
        let inv = 1.0f32 / len;
        [v[0] * inv, v[1] * inv, v[2] * inv]
    } else {
        v
    }
}

/// `v19 = v33[5..7] * flt_59EF71` (0.5f).
pub fn r609bz_528200_scaled(v: [f32; 3], scale: f32) -> [f32; 3] {
    [v[0] * scale, v[1] * scale, v[2] * scale]
}

// ===========================================================================
// 0x004AD680 -- car class label selection
// ===========================================================================

pub const R609BZ_679588: [i32; 8] = [0; 8];
pub const R609BZ_4AD_OPCARS: &[u8] = b"opcars";
pub const R609BZ_4AD_OWNED: &[u8] = b"owned";
pub const R609BZ_4AD_LABELS: [&[u8]; 4] = [b"(AAA)", b"(AA)", b"(A)", b"(B)"];
pub const R609BZ_4AD_TEXT_BASE: u32 = 0x2F4; // sub_530080 id 756..759
pub const R609BZ_4AD_FADE_IN_BITS: u32 = 0x3E99_999A; // 0.3f
pub const R609BZ_4AD_COLOR: u32 = 0xFF0B_5BC8;
/// Output of the real `sub_473030(i)` for the 23 cached rows of
/// `dword_68A094` (`*(dword_68A094[i] + 0x380)`): identical in all seven
/// dumps.  Rows 23..49 are not cached (no entry).
pub const R609BZ_4AD_CLASS_BY_CAR: [i32; 23] = [
    1, 3, 2, 1, 2, 2, 1, 1, 2, 0, 1, 0, 0, 3, 2, 1, 1, 2, 2, 1, 0, 1, 255,
];
/// Strings returned by `sub_530080(0x2F4 + class)` in the dump text table
/// (ids 0x2F4..0x2F7, e.g. pairfinal 0x5BA761B..0x5BA7636).
pub const R609BZ_4AD_TEXT_BY_CLASS: [&str; 4] = ["Class AAA", "Class AA", "Class A", "Class B"];
/// `dword_729284` gate read by `sub_49DBA0`: dialog=0 (also calls 552550),
/// the other six dumps are 1.
pub const R609BZ_4AD_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// `dword_5C3998`: the value returned by both `sub_49DBA0` calls in 7/7 dumps.
pub const R609BZ_4AD_5C3998: [u32; 7] = [0; 7];
/// EAX after the full `sub_4AD680` run (the last call is `sub_49DBA0(0.0)`).
pub const R609BZ_4AD_RETURN: [u32; 7] = [0; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R609Bz4adNameKind {
    Opcars,
    Owned,
    Other,
}

/// Resolves the car index before `sub_473030` (returns a signed index).
pub fn r609bz_4ad680_resolve(
    a2_is_null: bool,
    kind: R609Bz4adNameKind,
    a1: i32,
    owned_table: &[i32],
) -> i32 {
    if a2_is_null {
        return a1;
    }
    match kind {
        R609Bz4adNameKind::Opcars => a1 - 5,
        R609Bz4adNameKind::Owned => owned_table[a1 as usize],
        R609Bz4adNameKind::Other => a1,
    }
}

pub fn r609bz_4ad680_label(class: i32) -> Option<&'static [u8]> {
    if (0..4).contains(&class) {
        Some(R609BZ_4AD_LABELS[class as usize])
    } else {
        None
    }
}

pub fn r609bz_4ad680_text_id(class: i32) -> Option<u32> {
    if (0..4).contains(&class) {
        Some(R609BZ_4AD_TEXT_BASE + class as u32)
    } else {
        None
    }
}

// ===========================================================================
// 0x0054A150 -- audio stream table registration
// ===========================================================================

pub const R609BZ_54A150_ENABLED: [u8; 7] = [1; 7];
pub const R609BZ_9E6FC4_FIRST: [u32; 7] = [
    0x0536_e760,
    0x029d_e760,
    0x02a8_e760,
    0x029f_e760,
    0x029d_e760,
    0x029d_e760,
    0x0295_e760,
];
/// First dword of the live record at `9E6FC4[0]` in the seven dumps:
/// always `R609BZ_9E6FC4_FIRST[i] + 80` (the record's self pointer written by
/// `*(DWORD*)a3 = a3 + 80`).  Its `+12` index word is 0 in all seven dumps and
/// matches `byte_9E7044[0]=0`, the registration slot byte.  Other record
/// fields (e.g. `+8`: 0x4E7/0x508/0x41/0x5AD) were overwritten after
/// registration and do not retain the init-time values, so this remains only
/// a linkage observation and the row stays partial.
pub const R609BZ_9E6FC4_FIRST_HEAD: [u32; 7] = [
    0x0536_e7b0,
    0x029d_e7b0,
    0x02a8_e7b0,
    0x029f_e7b0,
    0x029d_e7b0,
    0x029d_e7b0,
    0x0295_e7b0,
];
pub const R609BZ_9E6FC4_FIRST_INDEX: [u32; 7] = [0; 7];
pub const R609BZ_9E7044_SLOT0: [u8; 7] = [0; 7];
pub const R609BZ_54A150_VEC: [u32; 5] = [
    0x1111_1111,
    0x2222_2222,
    0x3333_3333,
    0x4444_4444,
    0x5555_5555,
];
pub const R609BZ_54A150_STRUCT_A6_1: [u32; 20] = [
    0x1001_c150,
    0x1122_3344,
    0xFFFF_FFFF,
    3,
    0,
    0x0000_0300,
    1,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0x1111_1111,
    0x2222_2222,
    0x3333_3333,
    0x4444_4444,
    0x5555_5555,
];
pub const R609BZ_54A150_STRUCT_A6_0: [u32; 20] = [
    0x1001_c150,
    0x1001_9000,
    0xFFFF_FFFF,
    3,
    0,
    0x0000_0300,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0x1111_1111,
    0x2222_2222,
    0x3333_3333,
    0x4444_4444,
    0x5555_5555,
];

/// First free slot of `dword_9E6FC4[0..32]`; -10 when disabled, -9 when full.
pub fn r609bz_54a150_slot(enabled: u8, table: &[u32; 32]) -> i32 {
    if enabled == 0 {
        return -10;
    }
    let mut idx = 0usize;
    if table[0] != 0 {
        loop {
            idx += 1;
            if idx >= 32 {
                return -9;
            }
            if table[idx] == 0 {
                break;
            }
        }
    }
    idx as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz54a150Init {
    pub f0: u32,
    pub f4: u32,
    pub f8: i32,
    pub f12: i32,
    pub f16: u32,
    pub b21: u8,
    pub b24: u8,
    pub vec: [u32; 5],
}

/// Field placement of the 80-byte stream record at `a3`.
pub fn r609bz_54a150_init(
    a3_addr: u32,
    a2: u32,
    a5: u32,
    a6: bool,
    alloc_result: u32,
    alloc_idx: i32,
    a1: &[u32; 5],
) -> R609Bz54a150Init {
    R609Bz54a150Init {
        f0: a3_addr.wrapping_add(80),
        f4: if a6 { a5 } else { alloc_result },
        f8: -1,
        f12: alloc_idx,
        f16: 0,
        b21: a2 as u8,
        b24: u8::from(a6),
        vec: *a1,
    }
}

/// Expands the field struct into the 20 little-endian words the oracle read back.
pub fn r609bz_54a150_words(init: &R609Bz54a150Init) -> [u32; 20] {
    let mut w = [0u32; 20];
    w[0] = init.f0;
    w[1] = init.f4;
    w[2] = init.f8 as u32;
    w[3] = init.f12 as u32;
    w[4] = init.f16;
    w[5] = (init.b21 as u32) << 8;
    w[6] = init.b24 as u32;
    for i in 0..5 {
        w[15 + i] = init.vec[i];
    }
    w
}

// ===========================================================================
// 0x0054F6F0 -- 20-byte display-mode queue entry
// ===========================================================================

pub const R609BZ_9ED650_W16: [u32; 7] = [0; 7];
pub const R609BZ_9ED650_W20: [u32; 7] = [640; 7];
pub const R609BZ_9ED650_W24: [u32; 7] = [480; 7];
pub const R609BZ_9ED650_W28: [u32; 7] = [0; 7];
pub const R609BZ_9ED650_B1120: [u8; 7] = [0; 7];
pub const R609BZ_9ED650_B1121: [u8; 7] = [1; 7];
pub const R609BZ_9ED650_B1124: [u8; 7] = [0; 7];
pub const R609BZ_9ED650_B460: [u8; 7] = [0; 7];
pub const R609BZ_9ED650_B461: [u8; 7] = [1; 7];
pub const R609BZ_9ED650_B464: [u8; 7] = [0; 7];
pub const R609BZ_5C4374: [u32; 7] = [0; 7];
pub const R609BZ_54F6_SCENARIO_A: [u32; 5] = [640, 480, 0, 0, 1];
pub const R609BZ_54F6_SCENARIO_B: [u32; 5] = [
    0x5566_7788,
    0x1122_3344,
    0x99AA_BBCC,
    0x0000_0017,
    0x2020_0006,
];
pub const R609BZ_54F6_SCENARIO_D: [u32; 5] = [9, 7, 0xAA, 2, 0x0610_0001];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz54f6Mode {
    pub f4: u8,
    pub f5: u8,
    pub f6: u8,
    pub w8: u32,
    pub w12: u32,
    pub b20: u8,
    pub w24: u32,
    pub w84: u32,
    pub w88: u32,
    pub w92: u32,
    pub w96: u32,
    pub b106: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz54f6Mgr {
    pub w20: u32,
    pub w24: u32,
    pub w28: u32,
    pub b1120: u8,
    pub b1121: u8,
    pub b1124: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz54f6Out {
    pub v11: u8,
    pub entry: Option<[u32; 5]>,
    pub mgr: R609Bz54f6Mgr,
}

/// Pure model of `sub_54F6F0`; `entry` is the five-dword record written at
/// `*(a1 + 16) + 20 * index`.
pub fn r609bz_54f6f0(
    mode: &R609Bz54f6Mode,
    mgr: &R609Bz54f6Mgr,
    index: i32,
    a3: bool,
    dword_5c4374: u32,
) -> R609Bz54f6Out {
    let pop = mode.w88.count_ones() + mode.w92.count_ones() + mode.w96.count_ones();
    let v11: u8 = if (mode.f5 & 0x10) == 0 || mode.w84 == 16 {
        pop as u8
    } else {
        mode.w84 as u8
    };
    let mut out_mgr = *mgr;
    let entry = if index >= 0 {
        let mut e = [0u32; 5];
        e[0] = mode.w12;
        e[1] = mode.w8;
        if (mode.f6 & 4) != 0 {
            e[2] = mode.w24;
        }
        e[3] = dword_5c4374;
        if (mode.f4 & 0x80) != 0 {
            e[3] |= 1;
        }
        if (mode.f4 & 0x40) != 0 {
            e[3] |= 2;
        }
        if (mode.f4 & 1) != 0 && (mode.b106 & 0x20) != 0 {
            e[3] |= 4;
        }
        let mut low: u16 = 1;
        if (mode.f4 & 0x20) != 0 {
            low = low.wrapping_add(mode.b20 as u16);
        }
        e[4] = (low as u32) | (((mode.w84 as u8) as u32) << 16) | ((v11 as u32) << 24);
        if a3 {
            if mgr.b1124 != 0 {
                e[3] |= 0x10;
            } else {
                e[3] &= !0x10;
            }
        }
        Some(e)
    } else {
        None
    };
    if a3 {
        if mgr.b1121 != 0 {
            out_mgr.w20 = mode.w12;
            out_mgr.w24 = mode.w8;
        }
        out_mgr.w28 = mode.w84;
        out_mgr.b1120 = v11;
    }
    R609Bz54f6Out {
        v11,
        entry,
        mgr: out_mgr,
    }
}

// ===========================================================================
// 0x00420C30 -- CD-audio MCI polling state machine
// ===========================================================================

pub const R609BZ_420C30_5CEA60: [u32; 7] = [0; 7];
pub const R609BZ_420C30_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R609BZ_420C30_5CEB94: [u32; 7] = [0; 7];
pub const R609BZ_420C30_5CEA54: [u32; 7] = [0; 7];
pub const R609BZ_420C30_5CEA68: [u32; 7] = [0; 7];
pub const R609BZ_420C30_5CEA6C: [u32; 7] = [0; 7];
pub const R609BZ_420C30_5CEA70: [u32; 7] = [2, 2, 2, 2, 2, 1, 2];
pub const R609BZ_420C30_5ADCEC: [u32; 7] = [1; 7];
pub const R609BZ_420C30_5ADCF0: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R609BZ_420C30_CMD_READY: u32 = 0x0059_21F9; // "status cdaudio ready"
pub const R609BZ_420C30_CMD_MODE: u32 = 0x0059_2213; // "status cdaudio mode"
pub const R609BZ_420C30_TRUE: u32 = 0x0059_220E; // "true"
pub const R609BZ_420C30_STOPPED: u32 = 0x0059_2227; // "stopped"

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz420c30State {
    pub s5cea60: u32,
    pub s729284: u32,
    pub s5ceb94: u32,
    pub s5cea54: u32,
    pub s5cea68: u32,
    pub s5cea6c: u32,
    pub s5cea70: u32,
    pub s5adcec: u32,
    pub s5adcf0: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Bz420c30Result {
    pub ret: i32,
    pub state: R609Bz420c30State,
    pub called_4213c0: bool,
    pub called_4209d0: Option<u32>,
}

/// `v6 = (GetTickCount() << 6) / 1000` as executed by the x86 body.
pub fn r609bz_420c30_tick(ticks: u32) -> i32 {
    (ticks.wrapping_shl(6) / 1000) as i32
}

/// Pure model of `sub_420C30`.  `ready_cmp` is `strcmp_("true", ready)` and
/// `mode_cmp` is `strcmp_(mode, "stopped")`; zero means equal.
pub fn r609bz_420c30_step(
    tick_scaled: i32,
    ready_cmp: i32,
    mode_cmp: i32,
    ret4213c0: i32,
    ret4209d0: i32,
    state: &R609Bz420c30State,
) -> R609Bz420c30Result {
    let mut s = *state;
    let mut called_4213c0 = false;
    let mut called_4209d0 = None;
    let done =
        |ret: i32, state: R609Bz420c30State, c4213: bool, c4209: Option<u32>| R609Bz420c30Result {
            ret,
            state,
            called_4213c0: c4213,
            called_4209d0: c4209,
        };

    if s.s5cea60 != 0 {
        return done(tick_scaled, s, false, None);
    }
    if s.s729284 != 0 {
        if s.s5ceb94 != 0 {
            let v = (s.s5ceb94 as i32).wrapping_add(1);
            let q = v / 128;
            s.s5ceb94 = (v % 128) as u32;
            return done(q, s, false, None);
        }
        s.s5ceb94 = 1;
    } else {
        let next = (s.s5cea54 as i32).wrapping_add(128);
        if next > tick_scaled {
            return done(next, s, false, None);
        }
        s.s5cea54 = tick_scaled as u32;
    }

    // mciSendStringA("status cdaudio ready") + strcmp_("true", buf)
    if ready_cmp != 0 {
        if s.s5cea68 == 0 && s.s729284 != 0 {
            s.s5cea68 = 1;
            return done(ready_cmp, s, false, None);
        }
        if s.s729284 == 0 && s.s5cea6c == 0 {
            s.s5cea6c = 1;
            called_4213c0 = true;
            return done(ret4213c0, s, called_4213c0, None);
        }
    } else if s.s729284 == 0 {
        s.s5cea6c = 0;
    }

    // mciSendStringA("status cdaudio mode") + strcmp_(buf, "stopped")
    if mode_cmp == 0 {
        s.s5cea70 = 0;
        s.s5adcec = 1;
        called_4209d0 = Some(s.s5adcf0);
        return done(ret4209d0, s, called_4213c0, called_4209d0);
    }
    done(mode_cmp, s, called_4213c0, called_4209d0)
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r609bz_code_hashes_pin_all_seven_dumps() {
        assert_eq!(R609BZ_CODE_EA.len(), 8);
        assert_eq!(R609BZ_CODE_LEN, [414, 413, 413, 406, 402, 400, 399, 395]);
        for h in R609BZ_CODE_SHA256 {
            assert_eq!(h.len(), 64);
        }
        assert_ne!(R609BZ_CODE_SHA256[0], R609BZ_CODE_SHA256[1]);
        assert_eq!(R609BZ_DUMPS.len(), 7);
    }

    #[test]
    fn r609bz_53a9f0_matches_dump_oracle_all_seven() {
        for i in 0..7 {
            let s = R609Bz53Inputs {
                mode: R609BZ_53_MODE[i],
                mode_entry: R609BZ_53_MODE_ENTRY[i],
                table0: R609BZ_53_TABLE0[i],
                word_82650c: R609BZ_53_WORD_82650C[i],
                dword_7c4bec: R609BZ_53_DWORD_7C4BEC[i],
                dword_82651c: R609BZ_53_DWORD_82651C[i],
                unk_8af1b0_value: 0,
            };
            let p = r609bz_53a9f0_plan(&s);
            assert_eq!(p.ids, R609BZ_53_EXPECT_IDS, "dump {i}");
            assert_eq!(p.enabled, R609BZ_53_EXPECT_ENABLED, "dump {i}");
            assert_eq!(p.flags, R609BZ_53_EXPECT_FLAGS, "dump {i}");
        }
        assert_eq!(R609BZ_53_WORD_82650C, [1; 7]);
        assert_eq!(R609BZ_53_DWORD_82651C, [0; 7]);
    }

    #[test]
    fn r609bz_53a9f0_matches_oracle_patched_branches() {
        for (k, sc) in R609BZ_53_SCENARIOS.iter().enumerate() {
            let s = R609Bz53Inputs {
                mode: sc[0] as u32,
                mode_entry: sc[1] as u32,
                table0: sc[2] as u32,
                word_82650c: sc[3] as u16,
                dword_7c4bec: sc[4],
                dword_82651c: sc[5] as u32,
                unk_8af1b0_value: sc[6],
            };
            let p = r609bz_53a9f0_plan(&s);
            assert_eq!(p.ids, R609BZ_53_SCENARIO_IDS[k], "scenario {k} ids");
            assert_eq!(
                p.enabled, R609BZ_53_SCENARIO_ENABLED[k],
                "scenario {k} enabled"
            );
            assert_eq!(p.flags, R609BZ_53_SCENARIO_FLAGS[k], "scenario {k} flags");
        }
        // 4E5530 > 40 disables slot 3 only when mode != 1.
        let base = R609Bz53Inputs {
            mode: 0,
            mode_entry: 1,
            table0: 1,
            word_82650c: 1,
            dword_7c4bec: 4,
            dword_82651c: 2,
            unk_8af1b0_value: 40,
        };
        assert_eq!(r609bz_53a9f0_plan(&base).enabled[3], 1);
        let mut hi = base;
        hi.unk_8af1b0_value = 41;
        assert_eq!(r609bz_53a9f0_plan(&hi).enabled[3], 0);
    }

    #[test]
    fn r609bz_464200_matches_dump_globals_and_oracle_branches() {
        // 7/7 dumps: 7C4B40=10, 5B251C=0x69891C, byte[+8]=0x40, 7C4CDC=0,
        // 7C4B4C=0, 6821E0/6821A0 empty.
        assert_eq!(R609BZ_464200_7C4B40, [10; 7]);
        assert_eq!(R609BZ_464200_5B251C, [0x0069_891C; 7]);
        assert_eq!(R609BZ_464200_5B251C_BYTE8, [0x40; 7]);
        assert_eq!(R609BZ_464200_7C4CDC, [0; 7]);
        assert_eq!(R609BZ_464200_7C4B4C, [0; 7]);

        // Synthetic branch B (chosen return values, not the pairfinal state):
        // 472BE0=1, 472C30=0, v12=0, out49 all zero,
        // 472A50=1 -> options 7/8 cleared, byte stays 0x40.
        let b = r609bz_464200_plan(0, 1, 0, [0; 4], 1, 0x40);
        assert_eq!(b.count_text_id, None);
        assert_eq!(
            b.option_ids,
            [R609BZ_464200_OPT_7_STR, R609BZ_464200_OPT_8_STR]
        );
        assert_eq!(b.option_and, [0xFE, 0x7E]);
        assert_eq!(b.option_or, [0, 0]);
        assert_eq!((b.any_nonzero, b.byte_5b251c8), (0, 0x40));
        assert_eq!(b.final_text_id, R609BZ_464200_TEXT_FINAL);
        let opt_b: [u8; 2] = [0xFF, 0xFF];
        let applied_b = [
            (opt_b[0] & b.option_and[0]) | b.option_or[0],
            (opt_b[1] & b.option_and[1]) | b.option_or[1],
        ];
        assert_eq!(applied_b, [0xFE, 0x7E]);

        // Oracle branch A: v12=7, 472BE0=0 -> options 9/10 set, byte 0x41,
        // out49=[0,0,1,0] makes the nonzero flag 1.
        let a = r609bz_464200_plan(7, 0, 0, [0, 0, 1, 0], 0, 0x40);
        assert_eq!(a.count_text_id, Some(R609BZ_464200_TEXT_V12));
        assert_eq!(
            a.option_ids,
            [R609BZ_464200_OPT_9_STR, R609BZ_464200_OPT_10_STR]
        );
        assert_eq!(a.option_and, [0xFF, 0xFF]);
        assert_eq!(a.option_or, [1, 1]);
        assert_eq!((a.any_nonzero, a.byte_5b251c8), (1, 0x41));
        let applied_a = [
            (opt_b[0] & a.option_and[0]) | a.option_or[0],
            (opt_b[1] & a.option_and[1]) | a.option_or[1],
        ];
        assert_eq!(applied_a, [0xFF, 0xFF]);
        // 472C30 != 0 also takes branch A.
        let a2 = r609bz_464200_plan(7, 1, 1, [0, 0, 0, 0], 0, 0x40);
        assert_eq!(
            a2.option_ids,
            [R609BZ_464200_OPT_9_STR, R609BZ_464200_OPT_10_STR]
        );
        // The sign-bit-only value does not count as nonzero (0x80000000 & 0x7fffffff).
        assert_eq!(
            r609bz_464200_plan(0, 1, 0, [0x8000_0000, 0, 0, 0], 1, 0x40).any_nonzero,
            0
        );
    }

    #[test]
    fn r647_464200_real_gate_values_from_dump_flags_888() {
        // Every dump has dword_7C4B40=10 and *(dword_68A094[10]+0x380)=0x3802.
        for &flags in &R609BZ_464200_OBJ10_FLAGS_888 {
            assert_eq!(flags, 0x3802);
            // 0x3802 = 0x2000|0x1000|0x800|0x2: bit 0x100 and 0x200 clear,
            // bit 0x800 set.
            assert_eq!(r609bz_472be0(flags), 0);
            assert_eq!(r609bz_472c30(flags), 0);
            assert_eq!(r609bz_472a50(flags), 0x800);
        }
        assert_eq!(R609BZ_464200_7C4B40, [10; 7]);
        // Execute the real 472BE0/472C30/472A50 code on the dump memory:
        // (0, 0, 0x800).  472BE0==0 therefore takes the options 9/10 arm
        // (0x593D55/0x593D65), and 472A50!=0 leaves the bit-0 clear.
        let p = r609bz_464200_plan(0, 0, 0, R609BZ_464200_OUT49_REAL, 0x800, 0x40);
        assert_eq!(
            p.option_ids,
            [R609BZ_464200_OPT_9_STR, R609BZ_464200_OPT_10_STR]
        );
        assert_eq!(p.option_and, [0xFF, 0xFF]);
        assert_eq!(p.option_or, [1, 1]);
        assert_eq!(p.byte_5b251c8, 0x40);
        assert_eq!(p.any_nonzero, 0);
        assert_eq!(p.count_text_id, None); // v12 from the unobservable record
                                           // Real 49C670 run on all seven dumps (eax=10, edx=&record+0x64,
                                           // ecx/ebx/stack = the four output cell pointers) gives four f32 zeros.
        assert_eq!(R609BZ_464200_OUT49_REAL, [0u32; 4]);
    }

    #[test]
    fn r648_464200_dump_code_oracle_dialog_screen_widgets() {
        // Real 0x68DB34 table arithmetic: the two live dialog widgets returned
        // by 0x47EE80(0x68C9F0, 0x593D55 / 0x593D65) are table slots 162/163.
        assert_eq!(R648_464200_DIALOG_OPT_SLOT, 162);
        assert_eq!(R648_464200_DIALOG_LIST_SLOT, 163);
        assert_eq!(
            R648_464200_DIALOG_OPT_ADDR,
            0x0068_DB34 + 280 * R648_464200_DIALOG_OPT_SLOT as u32
        );
        assert_eq!(
            R648_464200_DIALOG_LIST_ADDR,
            0x0068_DB34 + 280 * R648_464200_DIALOG_LIST_SLOT as u32
        );
        assert_eq!(R648_464200_DIALOG_SCREEN_OBJ, 0x0068_C9F0);
        assert_eq!(R648_464200_DIALOG_SCREEN_VTABLE_2C, 0x005B_2490);
        assert_eq!(R648_464200_DIALOG_START_INDEX, 151);
        assert!(R648_464200_DIALOG_START_INDEX < R648_464200_DIALOG_OPT_SLOT as u32);
        assert!(R648_464200_DIALOG_WIDGET_NONZERO <= R648_464200_DIALOG_WIDGET_SLOTS);
        assert_eq!(R648_464200_DIALOG_WIDGET_SLOTS, 576);
        assert_eq!(R648_464200_DIALOG_WIDGET_NONZERO, 552);

        // Real 47EE80 lookup plus the two OR-1 stores (branch 472BE0=0):
        // CONVERTIBLE_OPT 0x40 -> 0x41, CONVERTIBLE_OPT_LIST 0x80000000 ->
        // 0x80000001, 7C4B4C=0.  The other option branch (7/8) never ran.
        assert_eq!(
            R648_464200_DIALOG_OPT_FLAGS_BEFORE | 1,
            R648_464200_DIALOG_OPT_FLAGS_AFTER
        );
        assert_eq!(
            R648_464200_DIALOG_LIST_FLAGS_BEFORE | 1,
            R648_464200_DIALOG_LIST_FLAGS_AFTER
        );
        assert_eq!(R648_464200_DIALOG_OPT_FLAGS_AFTER, 0x41);
        assert_eq!(R648_464200_DIALOG_LIST_FLAGS_AFTER, 0x8000_0001);
        let p = r609bz_464200_plan(
            0,
            0,
            0,
            R609BZ_464200_OUT49_REAL,
            0x800,
            R648_464200_DIALOG_5B251C_BYTE8_AFTER,
        );
        assert_eq!(
            p.option_ids,
            [R609BZ_464200_OPT_9_STR, R609BZ_464200_OPT_10_STR]
        );
        assert_eq!((p.option_and, p.option_or), ([0xFF, 0xFF], [1, 1]));
        assert_eq!(p.any_nonzero, 0);
        assert_eq!(p.byte_5b251c8, 0x40);
        assert_eq!(p.count_text_id, None);
        assert_eq!(R648_464200_DIALOG_4B4C_AFTER, 0);
        assert_eq!(R648_464200_DIALOG_5B251C_BYTE8_AFTER, 0x40);

        // String tail (real 49F820 / 530080 / 464200 buf addresses):
        // dword_7C3C10=0 -> "$%0.0f" of 4520F0(0)=2.0 -> "$2",
        // 530080(0x4E) = "Sell Price", final sprintf "%s: %s" returns 14.
        assert_eq!(R609BZ_464200_TEXT_FINAL, 0x4E);
        assert_eq!(R648_464200_FMT_DOLLARS, 0x0059_79D8);
        assert_eq!(R609BZ_464200_FMT_FLOAT, 0x0059_3D7A);
        assert_eq!(R648_464200_DIALOG_TEXT_4E, "Sell Price");
        assert_eq!(R648_464200_DIALOG_FINAL_TEXT, "Sell Price: $2");
        assert_eq!(
            R648_464200_DIALOG_FINAL_TEXT.len() as u32,
            R648_464200_DIALOG_RET
        );
        assert_eq!(R648_464200_DIALOG_RET, 14);
    }

    #[test]
    fn r609bz_4a3e20_matches_dump_tables_and_oracle() {
        assert_eq!(R609BZ_741404, [0; 7]);
        assert_eq!(R609BZ_4A_82651C, [0; 7]);
        assert_eq!(R609BZ_7C4C3A_WORD, [0; 7]);
        assert_eq!(R609BZ_5B87F8, [30, 25, 20, 16, 12, 8, 4, 0]);
        assert_eq!(&R609BZ_5B8868[..8], &[10, 8, 6, 5, 4, 3, 2, 1]);

        // Observed dump branch (82651C=0) uses the 5B87F8 word table.
        let active = [(0usize, 5usize), (1, 2), (2, 7)];
        let out = r609bz_4a3e20_run(
            &active,
            &[5, 2, 7],
            0,
            0,
            &R609BZ_5B8868,
            &R609BZ_5B87F8,
            true,
        );
        assert_eq!(out.rank_value[5], 30);
        assert_eq!(out.rank_value[2], 25);
        assert_eq!(out.rank_value[7], 20);
        assert_eq!(out.rank_sum, out.rank_value);
        assert_eq!(out.ordinal[5], 0);
        assert_eq!(out.ordinal[2], 1);
        assert_eq!(out.ordinal[7], 2);
        assert!(out.counter_inc);

        // Oracle mode2 branches: 7C4C9C==2 -> table[16..], ==1 -> table[8..],
        // else table[0..]; values 14/10/8, 12/9/7, 10/8/6 for ranks 5/2/7.
        for (c9c, expect) in [(2u32, [14u16, 10, 8]), (1, [12, 9, 7]), (0, [10, 8, 6])] {
            let o = r609bz_4a3e20_run(
                &active,
                &[5, 2, 7],
                2,
                c9c,
                &R609BZ_5B8868,
                &R609BZ_5B87F8,
                true,
            );
            assert_eq!(
                [o.rank_value[5], o.rank_value[2], o.rank_value[7]],
                expect,
                "7C4C9C={c9c}"
            );
            assert_eq!(o.rank_sum, o.rank_value);
        }
        // Empty dump state: no racers -> all zero, counter still follows 52C4F0.
        let empty = r609bz_4a3e20_run(&[], &[], 0, 0, &R609BZ_5B8868, &R609BZ_5B87F8, false);
        assert_eq!(empty.rank_value, [0; 16]);
        assert_eq!(empty.rank_sum, [0; 16]);
        assert_eq!(empty.ordinal, [0; 16]);
        assert!(!empty.counter_inc);
    }

    #[test]
    fn r609bz_5474d8_matches_dump_state_step() {
        for i in 0..7 {
            let (ret, after) = r609bz_5474d8_step(R609BZ_5C3A68_BEFORE[i]);
            assert_eq!(ret, R609BZ_5474D8_RET[i], "dump {i}");
            assert_eq!(after, R609BZ_5474D8_AFTER[i], "dump {i}");
            assert_eq!(r609bz_5474d8_sign(ret), R609BZ_5474D8_SIGN[i], "dump {i}");
        }
        // pairfinal index-14 path: one initial sign step + 15*2 RNG steps.
        let mut s = R609BZ_5C3A68_BEFORE[0];
        for _ in 0..31 {
            let (_, n) = r609bz_5474d8_step(s);
            s = n;
        }
        assert_eq!(s, R609BZ_528200_IDX14_RNG31);
        assert_eq!(R609BZ_5474D8_SIGN, [1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0]);
    }

    #[test]
    fn r609bz_528200_matches_dump_counts_gate_rounding_and_vectors() {
        assert_eq!(R609BZ_8287C0, [8; 7]);
        assert_eq!(R609BZ_FLT_59EF71_BITS, 0x3F00_0000);
        assert_eq!(R609BZ_DBL_59EF75_BITS, 0.2f64.to_bits());
        assert_eq!(R609BZ_DBL_59EF7D_BITS, (-0.1f64).to_bits());
        // a6=1.0: iteration count equals the dumped table count for every index.
        for i in 0..16 {
            let count = R609BZ_5BF314_COUNTS[i];
            assert_eq!(r609bz_528200_iterations(count, 1.0), count, "index {i}");
            assert_eq!(r609bz_528200_gate(i as i32, R609BZ_8287C0[0]), i != 0);
        }
        // 8287C0=8 has bit0 clear, so index 10 is not skipped; bit0 set skips it.
        assert!(r609bz_528200_gate(10, 8));
        assert!(!r609bz_528200_gate(10, 9));
        assert!(!r609bz_528200_gate(0, 8));
        assert!(r609bz_528200_gate(1, 8));
        // Oracle scale=0.5 runs: 2->1, 3->2, 5->2, 15->8, 1->0.
        assert_eq!(r609bz_528200_iterations(2, 0.5), 1);
        assert_eq!(r609bz_528200_iterations(3, 0.5), 2);
        assert_eq!(r609bz_528200_iterations(5, 0.5), 2);
        assert_eq!(r609bz_528200_iterations(15, 0.5), 8);
        assert_eq!(r609bz_528200_iterations(1, 0.5), 0);
        // Oracle scale=1/3 runs: 3->1, 30->10.
        let third = 1.0f32 / 3.0f32;
        assert_eq!(r609bz_528200_iterations(3, third), 1);
        assert_eq!(r609bz_528200_iterations(30, third), 10);
        // sub_4E9C80 on the pairfinal oracle input (0,3,4).
        let n = r609bz_528200_normalize([0.0, 3.0, 4.0]);
        assert_eq!(n[0].to_bits(), 0);
        assert_eq!(n[1].to_bits(), 0x3F19_999A);
        assert_eq!(n[2].to_bits(), 0x3F4C_CCCD);
        let scaled = r609bz_528200_scaled([0.0, 3.0, 4.0], r609bz_f32(R609BZ_FLT_59EF71_BITS));
        assert_eq!(scaled[1].to_bits(), 0x3FC0_0000);
        assert_eq!(scaled[2].to_bits(), 0x4000_0000);
        let zero = r609bz_528200_normalize([0.0, 0.0, 0.0]);
        assert_eq!(zero, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn r609bz_4ad680_matches_dump_strings_and_oracle_classes() {
        assert_eq!(R609BZ_4AD_OPCARS, b"opcars");
        assert_eq!(R609BZ_4AD_OWNED, b"owned");
        assert_eq!(
            R609BZ_4AD_LABELS,
            [b"(AAA)" as &[u8], b"(AA)", b"(A)", b"(B)"]
        );
        assert_eq!(R609BZ_679588, [0; 8]);
        // Oracle: a1=2, "opcars" -> -3; "owned" -> table[2]=0; other -> 2;
        // null a2 -> a1=2 unchanged.
        assert_eq!(
            r609bz_4ad680_resolve(false, R609Bz4adNameKind::Opcars, 2, &R609BZ_679588),
            -3
        );
        assert_eq!(
            r609bz_4ad680_resolve(false, R609Bz4adNameKind::Owned, 2, &R609BZ_679588),
            0
        );
        assert_eq!(
            r609bz_4ad680_resolve(false, R609Bz4adNameKind::Other, 2, &R609BZ_679588),
            2
        );
        assert_eq!(
            r609bz_4ad680_resolve(true, R609Bz4adNameKind::Opcars, 2, &R609BZ_679588),
            2
        );
        for class in 0..4i32 {
            assert_eq!(
                r609bz_4ad680_label(class),
                Some(R609BZ_4AD_LABELS[class as usize])
            );
            assert_eq!(r609bz_4ad680_text_id(class), Some(0x2F4 + class as u32));
        }
        assert_eq!(r609bz_4ad680_label(-1), None);
        assert_eq!(r609bz_4ad680_label(4), None);
        assert_eq!(R609BZ_4AD_FADE_IN_BITS, 0.3f32.to_bits());
        assert_eq!(R609BZ_4AD_COLOR, 0xFF0B_5BC8);
    }

    #[test]
    fn r647_4ad680_real_callees_and_dump_classes() {
        // Real sub_473030(i) on dump memory (7/7 identical): class per cached
        // dword_68A094 row.
        assert_eq!(R609BZ_4AD_CLASS_BY_CAR.len(), 23);
        assert_eq!(R609BZ_4AD_CLASS_BY_CAR[0], 1);
        assert_eq!(R609BZ_4AD_CLASS_BY_CAR[2], 2);
        assert_eq!(R609BZ_4AD_CLASS_BY_CAR[22], 255);
        for &class in &R609BZ_4AD_CLASS_BY_CAR {
            if (0..4).contains(&class) {
                assert_eq!(
                    r609bz_4ad680_label(class),
                    Some(R609BZ_4AD_LABELS[class as usize])
                );
                assert_eq!(r609bz_4ad680_text_id(class), Some(0x2F4 + class as u32));
                assert!(!R609BZ_4AD_TEXT_BY_CLASS[class as usize].is_empty());
            } else {
                assert_eq!(class, 255);
                assert_eq!(r609bz_4ad680_label(class), None);
                assert_eq!(r609bz_4ad680_text_id(class), None);
            }
        }
        // Real sub_530080(756..759) returns these four strings from the dump
        // text table (identical text in all seven dumps, table base differs).
        assert_eq!(
            R609BZ_4AD_TEXT_BY_CLASS,
            ["Class AAA", "Class AA", "Class A", "Class B"]
        );
        // Real sub_49DBA0 in every dump: old dword_5C3998=0 is returned by both
        // calls; dword_729284 selects 552550 only in the dialog dump.
        assert_eq!(R609BZ_4AD_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R609BZ_4AD_5C3998, [0; 7]);
        assert_eq!(R609BZ_4AD_RETURN, [0; 7]);

        // Real-callee oracle outcomes (all seven dumps identical):
        // "owned", a1=2 -> dword_679588[2]=0 -> class=1 -> "(AA)" with a5=0
        // and text id 0x2F5="Class AA" with a5=1; other a1=2 -> class=2 ->
        // "(A)" / id 0x2F6="Class A"; "opcars", a1=7 -> 2 -> class=2.
        // 49F990 receives EDX=a4, ECX=0, EBX=a3, stack=[1,0xFF0B5BC8].
        assert_eq!(
            r609bz_4ad680_label(R609BZ_4AD_CLASS_BY_CAR[0]),
            Some(b"(AA)" as &[u8])
        );
        assert_eq!(r609bz_4ad680_label(2), Some(b"(A)" as &[u8]));
        assert_eq!(R609BZ_4AD_TEXT_BY_CLASS[2], "Class A");
        assert_eq!(
            r609bz_4ad680_resolve(false, R609Bz4adNameKind::Owned, 2, &R609BZ_679588),
            0
        );
    }

    #[test]
    fn r609bz_54a150_matches_dump_slot_and_oracle_struct() {
        for i in 0..7 {
            let mut table = [0u32; 32];
            table[0] = R609BZ_9E6FC4_FIRST[i];
            assert_ne!(table[0], 0);
            assert_eq!(r609bz_54a150_slot(R609BZ_54A150_ENABLED[i], &table), 1);
            assert_eq!(
                R609BZ_9E6FC4_FIRST[i].wrapping_add(80),
                R609BZ_9E6FC4_FIRST_HEAD[i]
            );
            assert_eq!(R609BZ_9E6FC4_FIRST_INDEX[i], 0);
            assert_eq!(R609BZ_9E7044_SLOT0[i], R609BZ_9E6FC4_FIRST_INDEX[i] as u8);
        }
        assert_eq!(r609bz_54a150_slot(0, &[0; 32]), -10);
        assert_eq!(r609bz_54a150_slot(1, &[0; 32]), 0);
        assert_eq!(r609bz_54a150_slot(1, &[1; 32]), -9);

        let init1 = r609bz_54a150_init(
            0x1001_c100,
            3,
            0x1122_3344,
            true,
            0x1001_9000,
            3,
            &R609BZ_54A150_VEC,
        );
        assert_eq!(r609bz_54a150_words(&init1), R609BZ_54A150_STRUCT_A6_1);
        let init0 = r609bz_54a150_init(
            0x1001_c100,
            3,
            0x1122_3344,
            false,
            0x1001_9000,
            3,
            &R609BZ_54A150_VEC,
        );
        assert_eq!(r609bz_54a150_words(&init0), R609BZ_54A150_STRUCT_A6_0);
        // Field offsets: +0 = a3+80, +21 = a2 byte, +24 = a6 flag, +60..+76 = a1[0..4].
        assert_eq!(R609BZ_54A150_STRUCT_A6_1[0], 0x1001_c150);
        assert_eq!(R609BZ_54A150_STRUCT_A6_1[5], 0x300);
        assert_eq!(R609BZ_54A150_STRUCT_A6_1[6], 1);
        assert_eq!(R609BZ_54A150_STRUCT_A6_0[6], 0);
        assert_eq!(&R609BZ_54A150_STRUCT_A6_1[15..20], &R609BZ_54A150_VEC);
    }

    #[test]
    fn r609bz_54f6f0_matches_dump_manager_and_oracle_entries() {
        assert_eq!(R609BZ_9ED650_W20, [640; 7]);
        assert_eq!(R609BZ_9ED650_W24, [480; 7]);
        assert_eq!(R609BZ_9ED650_W28, [0; 7]);
        assert_eq!(R609BZ_9ED650_B1120, [0; 7]);
        assert_eq!(R609BZ_9ED650_B1121, [1; 7]);
        assert_eq!(R609BZ_9ED650_B1124, [0; 7]);
        assert_eq!(R609BZ_9ED650_B460, [0; 7]);
        assert_eq!(R609BZ_9ED650_B461, [1; 7]);
        assert_eq!(R609BZ_9ED650_B464, [0; 7]);
        assert_eq!(R609BZ_5C4374, [0; 7]);

        let mgr = R609Bz54f6Mgr {
            w20: 640,
            w24: 480,
            w28: 0,
            b1120: 0,
            b1121: 1,
            b1124: 0,
        };
        // Scenario A: width/height from the dumped manager, bpp 0.
        let a = r609bz_54f6f0(
            &R609Bz54f6Mode {
                f4: 0,
                f5: 0,
                f6: 0,
                w8: 480,
                w12: 640,
                b20: 0,
                w24: 0,
                w84: 0,
                w88: 0,
                w92: 0,
                w96: 0,
                b106: 0,
            },
            &mgr,
            0,
            true,
            0,
        );
        assert_eq!(a.v11, 0);
        assert_eq!(a.entry, Some(R609BZ_54F6_SCENARIO_A));
        assert_eq!(
            (a.mgr.w20, a.mgr.w24, a.mgr.w28, a.mgr.b1120),
            (640, 480, 0, 0)
        );

        // Scenario B: all flag branches; bpp 32 != 16 -> v11 = byte(0x54) = 32.
        let b = r609bz_54f6f0(
            &R609Bz54f6Mode {
                f4: 0xE1,
                f5: 0x10,
                f6: 4,
                w8: 0x1122_3344,
                w12: 0x5566_7788,
                b20: 5,
                w24: 0x99AA_BBCC,
                w84: 32,
                w88: 0xF,
                w92: 0xF0,
                w96: 0xF00,
                b106: 0x20,
            },
            &R609Bz54f6Mgr { b1124: 1, ..mgr },
            2,
            true,
            0,
        );
        assert_eq!(b.v11, 32);
        assert_eq!(b.entry, Some(R609BZ_54F6_SCENARIO_B));
        assert_eq!(
            (b.mgr.w20, b.mgr.w24, b.mgr.w28, b.mgr.b1120),
            (0x5566_7788, 0x1122_3344, 32, 32)
        );

        // Scenario D: bpp==16 takes the popcount branch (2+2+2 = 6), a3=0.
        let d = r609bz_54f6f0(
            &R609Bz54f6Mode {
                f4: 0x41,
                f5: 0x10,
                f6: 4,
                w8: 7,
                w12: 9,
                b20: 1,
                w24: 0xAA,
                w84: 16,
                w88: 3,
                w92: 3,
                w96: 3,
                b106: 0,
            },
            &mgr,
            1,
            false,
            0,
        );
        assert_eq!(d.v11, 6);
        assert_eq!(d.entry, Some(R609BZ_54F6_SCENARIO_D));
        assert_eq!(d.mgr, mgr);

        // Index -1 with a3=0 writes no entry and leaves the manager unchanged.
        let c = r609bz_54f6f0(
            &R609Bz54f6Mode {
                f4: 0xFF,
                f5: 0x10,
                f6: 4,
                w8: 1,
                w12: 2,
                b20: 3,
                w24: 4,
                w84: 32,
                w88: 0xF,
                w92: 0xF0,
                w96: 0xF00,
                b106: 0x20,
            },
            &mgr,
            -1,
            false,
            0,
        );
        assert_eq!(c.entry, None);
        assert_eq!(c.mgr, mgr);
    }

    #[test]
    fn r609bz_420c30_matches_dump_state_and_oracle_branches() {
        assert_eq!(R609BZ_420C30_5CEA60, [0; 7]);
        assert_eq!(R609BZ_420C30_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R609BZ_420C30_5CEA70, [2, 2, 2, 2, 2, 1, 2]);
        assert_eq!(R609BZ_420C30_5ADCF0, [0xFFFF_FFFF; 7]);
        assert_eq!(R609BZ_420C30_CMD_READY, 0x0059_21F9);
        assert_eq!(R609BZ_420C30_CMD_MODE, 0x0059_2213);
        assert_eq!(r609bz_420c30_tick(1_562_500), 100_000);
        assert_eq!(r609bz_420c30_tick(0), 0);

        for i in 0..7 {
            let st = R609Bz420c30State {
                s5cea60: R609BZ_420C30_5CEA60[i],
                s729284: R609BZ_420C30_729284[i],
                s5ceb94: R609BZ_420C30_5CEB94[i],
                s5cea54: R609BZ_420C30_5CEA54[i],
                s5cea68: R609BZ_420C30_5CEA68[i],
                s5cea6c: R609BZ_420C30_5CEA6C[i],
                s5cea70: R609BZ_420C30_5CEA70[i],
                s5adcec: R609BZ_420C30_5ADCEC[i],
                s5adcf0: R609BZ_420C30_5ADCF0[i],
            };
            // ready == "true" (cmp 0), mode == "playing" (cmp -1), tick scaled 100000.
            let r = r609bz_420c30_step(100_000, 0, -1, 0x5555, 0x6666, &st);
            assert_eq!(r.ret, -1, "dump {i}");
            if st.s729284 != 0 {
                assert_eq!(r.state.s5ceb94, 1, "dump {i}");
                assert_eq!(r.state.s5cea54, 0, "dump {i}");
            } else {
                assert_eq!(r.state.s5ceb94, 0, "dump {i}");
                assert_eq!(r.state.s5cea54, 100_000, "dump {i}");
            }
            assert_eq!(r.state.s5cea68, 0);
            assert_eq!(r.state.s5cea6c, 0);
            assert_eq!(r.state.s5cea70, st.s5cea70);
            assert!(!r.called_4213c0);
            assert_eq!(r.called_4209d0, None);
        }

        let base = R609Bz420c30State {
            s5cea60: 0,
            s729284: 1,
            s5ceb94: 0,
            s5cea54: 0,
            s5cea68: 0,
            s5cea6c: 0,
            s5cea70: 2,
            s5adcec: 1,
            s5adcf0: 0xFFFF_FFFF,
        };
        // ready mismatch with 729284=1 -> 5CEA68=1, returns strcmp result 1.
        let rf = r609bz_420c30_step(100_000, 1, -1, 0x5555, 0x6666, &base);
        assert_eq!((rf.ret, rf.state.s5cea68), (1, 1));
        assert_eq!(rf.state.s5ceb94, 1);
        // mode == "stopped" -> 5CEA70=0, 5ADCEC=1, call 4209D0(5ADCF0=0xFFFFFFFF).
        let sp = r609bz_420c30_step(100_000, 0, 0, 0x5555, 0x6666, &base);
        assert_eq!(sp.ret, 0x6666);
        assert_eq!((sp.state.s5cea70, sp.state.s5adcec), (0, 1));
        assert_eq!(sp.called_4209d0, Some(0xFFFF_FFFF));
        // 5CEB94=5 and 729284=1 -> early return (5+1)/128 = 0, state becomes 6.
        let busy = r609bz_420c30_step(
            100_000,
            0,
            -1,
            0x5555,
            0x6666,
            &R609Bz420c30State { s5ceb94: 5, ..base },
        );
        assert_eq!((busy.ret, busy.state.s5ceb94), (0, 6));
        // 5CEA60 != 0 -> return tick_scaled immediately.
        let off = r609bz_420c30_step(
            100_000,
            0,
            -1,
            0x5555,
            0x6666,
            &R609Bz420c30State { s5cea60: 1, ..base },
        );
        assert_eq!(off.ret, 100_000);
        assert_eq!(off.state.s5ceb94, 0);
        // 729284=0 and tick 0 -> 5CEA54+128 > 0 -> early return 128.
        let d0 = R609Bz420c30State { s729284: 0, ..base };
        let early = r609bz_420c30_step(0, 0, -1, 0x5555, 0x6666, &d0);
        assert_eq!(early.ret, 128);
        assert_eq!(early.state.s5cea54, 0);
        // 729284=0, ready mismatch, 5CEA6C=0 -> 5CEA6C=1, call 4213C0.
        let df = r609bz_420c30_step(100_000, 1, -1, 0x5555, 0x6666, &d0);
        assert_eq!(df.ret, 0x5555);
        assert_eq!(df.state.s5cea6c, 1);
        assert!(df.called_4213c0);
        assert_eq!(df.state.s5cea54, 100_000);
    }

    #[test]
    fn r643_u1_528200_real_5277d0_loop_on_dump_state() {
        use serde_json::Value;
        let data: Value = serde_json::from_str(include_str!(
            "../../../docs/data/round643_528200_oracle.json"
        ))
        .unwrap();
        let mut rows_total = 0usize;
        let mut calls_total = 0usize;
        let mut nonnull_total = 0usize;
        let mut nodes_total = 0usize;
        let mut pos_sign = 0usize;
        let mut neg_sign = 0usize;
        for name in R609BZ_DUMPS {
            let rows = data["dumps"][name].as_array().unwrap();
            assert_eq!(rows.len(), 15, "{name}");
            for (pos, row) in rows.iter().enumerate() {
                let idx = row["index"].as_u64().unwrap() as usize;
                assert_eq!(idx, pos + 1, "{name}");
                let count = row["count"].as_u64().unwrap() as i64;
                assert_eq!(count as i32, R609BZ_5BF314_COUNTS[idx], "{name} {idx}");
                let calls = row["calls_5277d0"].as_u64().unwrap();
                assert_eq!(calls, count as u64, "{name} {idx}");
                assert_eq!(row["ret"].as_u64().unwrap(), count as u64);
                assert!(row["eip_ok"].as_bool().unwrap());
                let nonnull = row["nonnull"].as_u64().unwrap();
                let nodes = row["nodes"].as_array().unwrap();
                assert_eq!(nonnull as usize, nodes.len(), "{name} {idx}");
                assert!(nonnull == 0 || nonnull == calls, "{name} {idx}");
                let e8 = row["entry_f8"].as_u64().unwrap() as u32;
                let e52 = row["entry_52_bits"].as_u64().unwrap() as u32;
                let ret5474 = row["ret_5474d8"].as_u64().unwrap() as u32;
                let sign = r609bz_5474d8_sign(ret5474);
                assert_eq!(row["sign_5474d8"].as_f64().unwrap() as f32, sign);
                if sign > 0.0 {
                    pos_sign += 1;
                } else {
                    neg_sign += 1;
                }
                let expected = if sign > 0.0 { e52 } else { e52 ^ 0x8000_0000 };
                let rr = row["dword_853b5c"].as_u64().unwrap() >> 1;
                let v9 = row["entry_f12"].as_u64().unwrap();
                let kind = row["dword_7c3d44"].as_u64().unwrap();
                assert!(v9 < 1000, "{name} {idx}");
                let period2 = 2 * v9 + 2;
                let pred_null = kind == 2 || (kind == 1 && rr % period2 == 0) || rr % (v9 + 1) != 0;
                assert_eq!(nonnull == 0, pred_null, "{name} {idx}");
                let exp121 = u8::from(rr % period2 == 0);
                for n in nodes {
                    assert_eq!(n["w0"].as_u64().unwrap() as u32, e8, "{name} {idx}");
                    assert_eq!(n["w1"].as_u64().unwrap() as u32, e8, "{name} {idx}");
                    assert_eq!(
                        n["w13_bits"].as_u64().unwrap() as u32,
                        expected,
                        "{name} {idx}"
                    );
                    assert_eq!(n["b121"].as_u64().unwrap() as u8, exp121, "{name} {idx}");
                    nodes_total += 1;
                }
                // the live 600-node pool loses one free slot per distinct returned node
                let before = row["pool_free_before"].as_u64().unwrap();
                let after = row["pool_free_after"].as_u64().unwrap();
                let mut seen: Vec<u64> =
                    nodes.iter().map(|n| n["node"].as_u64().unwrap()).collect();
                seen.sort_unstable();
                seen.dedup();
                assert_eq!(before - after, seen.len() as u64, "{name} {idx}");
                rows_total += 1;
                calls_total += calls as usize;
                nonnull_total += nonnull as usize;
            }
        }
        assert_eq!(rows_total, 105);
        assert_eq!(calls_total, 455);
        assert_eq!(nonnull_total, 419);
        assert_eq!(nodes_total, 419);
        assert_eq!((pos_sign, neg_sign), (60, 45));
    }

    #[test]
    fn r643_u1_54a150_real_callee_chain_on_dump_state() {
        use serde_json::Value;
        let data: Value = serde_json::from_str(include_str!(
            "../../../docs/data/round643_54a150_oracle.json"
        ))
        .unwrap();
        for name in R609BZ_DUMPS {
            let row = &data["dumps"][name];
            assert_eq!(row["enabled_9ef370"].as_u64().unwrap(), 1, "{name}");
            assert_eq!(
                row["slot0"].as_u64().unwrap() as u32,
                row["live_slot0_record"].as_u64().unwrap() as u32,
                "{name}"
            );
            assert_eq!(row["slot1_after"].as_u64().unwrap() as u32, 0x1001_c100);
            assert_eq!(row["ret"].as_u64().unwrap() as u32, 1);
            assert_eq!(row["calls_565e00"].as_u64().unwrap(), 2, "{name}");
            assert_eq!(row["calls_565e18"].as_u64().unwrap(), 1, "{name}");
            let rets: Vec<u32> = row["rets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x["eax"].as_u64().unwrap() as u32)
                .collect();
            assert_eq!(rets, vec![0xc34, 0xc34, 1], "{name}");
            let a1v: [u32; 5] = row["a1_vec"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u32)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let a2 = row["slot0_byte21_a2"].as_u64().unwrap() as u32;
            let a5 = row["a5"].as_u64().unwrap() as u32;
            assert_eq!(a5, 0x1122_3344);
            assert_eq!(a2, 0x14, "{name}");
            let words: [u32; 20] = row["words"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u32)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let init = r609bz_54a150_init(0x1001_c100, a2, a5, true, 0, rets[2] as i32, &a1v);
            assert_eq!(r609bz_54a150_words(&init), words, "{name}");
            assert_eq!(words[0], 0x1001_c150);
            assert_eq!(words[2], 0xFFFF_FFFF);
            assert_eq!(words[3], 1);
            assert_eq!(words[5], 0x1400);
            assert_eq!(words[6], 1);
            assert_eq!(&words[15..20], &a1v);
            assert_eq!(row["byte_9e7044_0"].as_u64().unwrap(), 0);
            assert_eq!(row["byte_9e7044_1"].as_u64().unwrap(), 1);
        }
    }
    #[test]
    fn r644_u5_4a3e20_real_callee_chain_on_dump_state() {
        use serde_json::Value;
        let data: Value = serde_json::from_str(include_str!(
            "../../../docs/data/round644_4a3e20_oracle.json"
        ))
        .unwrap();
        let parse16 = |v: &Value| -> [u16; 16] {
            v.as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u16)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        };
        // After qsort_ (ascending +560 key 30/20/10) the active order is
        // record 2 (rank 7), record 1 (rank 2), record 0 (rank 5).
        let active = [(0usize, 7usize), (1, 2), (2, 5)];
        for name in R609BZ_DUMPS {
            let b = &data["baseline"][name];
            assert_eq!(b["before_741404"].as_u64().unwrap(), 0, "{name}");
            assert_eq!(b["before_82651c"].as_u64().unwrap(), 0, "{name}");
            assert_eq!(b["before_7c4c9c"].as_u64().unwrap(), 0, "{name}");
            assert_eq!(b["before_7c4c3a"].as_u64().unwrap(), 0, "{name}");
            assert_eq!(b["ret"].as_u64().unwrap(), 1, "{name}");
            assert_eq!(b["eip"].as_u64().unwrap(), 0x1000_f000, "{name}");
            assert_eq!(b["after_741404"].as_u64().unwrap(), 0, "{name}");
            // Untouched dump list: every real 4A5850 lookup is null, only the
            // 7C4C3A counter word changes (0 -> 1) via real sub_52C4F0.
            assert_eq!(b["after_7c4c3a"].as_u64().unwrap(), 1, "{name}");
            assert_eq!(
                b["after_7c4c3c_region"].as_str().unwrap(),
                "0".repeat(192),
                "{name}"
            );
            let counts = &b["counts"];
            assert_eq!(counts["4a5850"].as_u64().unwrap(), 10, "{name}");
            assert_eq!(counts["4a5700"].as_u64().unwrap(), 3, "{name}");
            assert_eq!(counts["52c380"].as_u64().unwrap(), 1, "{name}");
            assert_eq!(counts["52c4f0"].as_u64().unwrap(), 1, "{name}");
            assert_eq!(counts["qsort"].as_u64().unwrap(), 3, "{name}");
            let empty = r609bz_4a3e20_run(&[], &[], 0, 0, &R609BZ_5B8868, &R609BZ_5B87F8, true);
            assert_eq!(empty.rank_value, [0; 16]);
            assert_eq!(empty.ordinal, [0; 16]);
            assert!(empty.counter_inc);
            let a = &data["active"][name];
            for (key, mode, c9c) in [
                ("m0_c0", 0u32, 0u32),
                ("m2_c2", 2, 2),
                ("m2_c1", 2, 1),
                ("m2_c0", 2, 0),
            ] {
                let row = &a[key];
                assert_eq!(row["ret"].as_u64().unwrap(), 1, "{name} {key}");
                assert_eq!(row["counter_word"].as_u64().unwrap(), 1, "{name} {key}");
                let out = r609bz_4a3e20_run(
                    &active,
                    &[5, 2, 7],
                    mode,
                    c9c,
                    &R609BZ_5B8868,
                    &R609BZ_5B87F8,
                    true,
                );
                assert_eq!(parse16(&row["value"]), out.rank_value, "{name} {key}");
                assert_eq!(parse16(&row["sum"]), out.rank_sum, "{name} {key}");
                assert_eq!(parse16(&row["ordinal"]), out.ordinal, "{name} {key}");
                assert!(out.counter_inc);
            }
            // Spot values read back from the real-callee run (7C4C3A+34 table):
            // mode 0 -> 30/25/20 for i=0/1/2; mode 2 + 7C4C9C=2 -> 14/10/8.
            let v0 = parse16(&a["m0_c0"]["value"]);
            assert_eq!((v0[5], v0[2], v0[7]), (20, 25, 30), "{name}");
            assert_eq!(parse16(&a["m2_c2"]["value"])[7], 14, "{name}");
        }
    }
}
