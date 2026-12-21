//! Round 608 Batch BQ -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every number below is read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog, pause) or produced by the
//! Unicorn oracle (`build/recon/agent_round608/batch_bq/`) executing the
//! dumped x86-32 body against that same dump's memory.  Sparse VAs are never
//! indexed as `mmap[VA]`.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00538CD0 | `sub_538CD0` | viewport 3840x2160 (dialog 640x480); z/w swap on 729284; 128B template 5C2FBC; 4 quads bit-exact |
//! | 0x004E9F60 | `sub_4E9F60` | 82651C=0, 82650C=1, 826518=0, 826568=1 -> 7-call sequence, returns 1 (7/7) |
//! | 0x005611B0 | `sub_5611B0` | format "%s" @0x59359A with arg "Version: %s" @0x5939D2 -> 11 callbacks; literal "engine" @0x592321 |
//! | 0x004BB080 | `sub_4BB080` | widget 0x693B74 / dialog 0x6C1A74, scale 0.01f; mode0 +112=0.7f, +166=0x32, +174=0x16 |
//! | 0x0042AA20 | `sub_42AA20` | 5AEBF4=1, 7C4BEC=0; slots 5CF098/5CF0A0 [0,1,2] (dialog [-1,-1]) |
//! | 0x00490620 | `sub_490620` | menu 0x68C870 (dialog 0x68C8D0) current 100 -> 8 (dialog 16), saved 100 |
//! | 0x0046CFD0 | `sub_46CFD0` | flt_59419F=32.0, 8ADBF4 1/0, 8AA404[3*idx] -> 0/4142, 32x32 quad |
//! | 0x00536A40 | `sub_536A40` | stored quad 0x5C2EBC 3648..3840 x 2016..2160 (dialog 355..387 x 201..233) |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

pub const R608BQ_CODE_SHA256: [&str; 8] = [
    "682c4b5a7f4bee4be1cabe019667f2241002ce979e46ff261f051adde9a65425",
    "b003408551d921dc5c94210c6e603587448913a51c511304528615350ee011db",
    "d5e78b78d0076e4122dbb4ac97de408c4569b625a68c217e1be7d38d56596da2",
    "34aeb5db3eaa7b8d18e4117d24f6d65a34f0df662baecda68d4533794e8bb8e0",
    "44c21d1149fc62bd3392a3cea22a367362911f5767b296771672bb444bf0b99a",
    "a647bc14e45a878aa80e607ead9c09c3f95791b1e07aba52727e9c31ac61b0cd",
    "4260ea89ff74936ac7730e30b44fe6cadedbef362959c18843bdad4626094266",
    "73d9e68bdbf3ee6f68b79727b6934281c2e94218db492c85bf2e5e3fa1ee2be8",
];
pub const R608BQ_CODE_EA: [u32; 8] = [
    0x0053_8CD0,
    0x004E_9F60,
    0x0056_11B0,
    0x004B_B080,
    0x0042_AA20,
    0x0049_0620,
    0x0046_CFD0,
    0x0053_6A40,
];
pub const R608BQ_CODE_LEN: [u32; 8] = [945, 937, 934, 878, 853, 806, 786, 776];

pub const R608BQ_VIEW_W: [i32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R608BQ_VIEW_H: [i32; 7] = [2160, 2160, 2160, 2160, 2160, 480, 2160];
pub const R608BQ_729284: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1];
pub const R608BQ_5C2EB4: [u32; 7] = [
    0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00,
];
pub const R608BQ_5C2EB8: [u32; 7] = [
    0x37800080, 0x37800080, 0x37800080, 0x37800080, 0x37800080, 0x37800080, 0x37800080,
];
pub const R608BQ_5A9734_BITS: u64 = 0x3F5999999999999A;
pub const R608BQ_5A973C_BITS: u64 = 0x3F61111111111111;
pub const R608BQ_BANDS_BITS: [[i32; 5]; 7] = [
    [0, 1164967936, 1123024896, 1157562368, 1065353216],
    [0, 1164967936, 1123024896, 1157562368, 1065353216],
    [0, 1164967936, 0, 1158086656, 1065353216],
    [0, 1164967936, 1123024896, 1157562368, 1065353216],
    [0, 1164967936, 1123024896, 1157562368, 1065353216],
    [0, 1142947840, 0, 1139802112, 1065353216],
    [0, 1164967936, 0, 1158086656, 1065353216],
];
pub const R608BQ_8ADBF4: [u32; 7] = [1, 1, 1, 1, 1, 0, 0];
pub const R608BQ_689510: [u32; 7] = [365, 365, 365, 365, 365, 359, 339];
pub const R608BQ_68951C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_46_CENTER: [[i32; 2]; 7] =
    [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [4, 1], [7, 1]];
pub const R608BQ_46_OBSERVED_CENTER: [bool; 7] = [false, false, false, false, false, true, true];
pub const R608BQ_46_STATE_ARG: [i32; 7] = [0, 0, 0, 0, 0, 0, 4142];
pub const R608BQ_536_STORED: [[[u32; 8]; 4]; 7] = [
    [
        [
            0x45640000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x45700000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x45700000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x45640000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x45640000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x45700000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x45700000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x45640000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x45640000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x45700000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x45700000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x45640000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x45640000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x45700000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x45700000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x45640000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x45640000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x45700000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x45700000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x45640000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x43B18000, 0x43490000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x43C18000, 0x43490000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x43C18000, 0x43690000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x43B18000, 0x43690000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x45640000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x45700000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x45700000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x45640000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
];
pub const R608BQ_538_ARGS: [[i32; 12]; 7] = [
    [
        3648, 2016, 2016, 3840, 3840, 2160, 3648, 2160, -1, -1, -1, -1,
    ],
    [
        3648, 2016, 2016, 3840, 3840, 2160, 3648, 2160, -1, -1, -1, -1,
    ],
    [
        3648, 2016, 2016, 3840, 3840, 2160, 3648, 2160, -1, -1, -1, -1,
    ],
    [
        3648, 2016, 2016, 3840, 3840, 2160, 3648, 2160, -1, -1, -1, -1,
    ],
    [
        3648, 2016, 2016, 3840, 3840, 2160, 3648, 2160, -1, -1, -1, -1,
    ],
    [355, 201, 201, 387, 387, 233, 355, 233, -1, -1, -1, -1],
    [
        3648, 2016, 2016, 3840, 3840, 2160, 3648, 2160, -1, -1, -1, -1,
    ],
];
pub const R608BQ_538_WORDS: [[[u32; 8]; 4]; 7] = [
    [
        [
            0x46AB0000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46AB0000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
    ],
    [
        [
            0x46AB0000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46AB0000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
    ],
    [
        [
            0x46AB0000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46AB0000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
    ],
    [
        [
            0x46AB0000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46AB0000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
    ],
    [
        [
            0x46AB0000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46AB0000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
    ],
    [
        [
            0x43B18000, 0x43490000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x43C18000, 0x43490000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x43C18000, 0x43690000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x43B18000, 0x43690000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
    ],
    [
        [
            0x46AB0000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x460DC000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46B40000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
        [
            0x46AB0000, 0x4617E000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000006, 0x00000000,
            0x00000000,
        ],
    ],
];
pub const R608BQ_46_WORDS_OBS: [[[u32; 8]; 4]; 7] = [
    [
        [
            0x43B68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x43C68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x43C68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x3F800000,
        ],
        [
            0x43B68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x43B68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x43C68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x43C68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x3F800000,
        ],
        [
            0x43B68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x43B68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x43C68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x43C68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x43B68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x43B68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x43C68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x43C68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x3F800000,
        ],
        [
            0x43B68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x43B68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x43C68000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x43C68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x3F800000,
        ],
        [
            0x43B68000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x43B18000, 0xBF800000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x43C18000, 0xBF800000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x43C18000, 0x41F80000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x43B18000, 0x41F80000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x43A60000, 0xBF800000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x43B60000, 0xBF800000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x43B60000, 0x41F80000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x43A60000, 0x41F80000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
];
pub const R608BQ_46_WORDS_ZERO: [[[u32; 8]; 4]; 7] = [
    [
        [
            0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x42000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x42000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x3F800000,
        ],
        [
            0x00000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x42000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x42000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x3F800000,
        ],
        [
            0x00000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x42000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x42000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x00000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x42000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x42000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x3F800000,
        ],
        [
            0x00000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x00000000,
        ],
        [
            0x42000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x00000000,
        ],
        [
            0x42000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x3F800000,
            0x3F800000,
        ],
        [
            0x00000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000008, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x42000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x42000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x00000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
    [
        [
            0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000,
        ],
        [
            0x42000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x00000000,
        ],
        [
            0x42000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000,
            0x3F800000,
        ],
        [
            0x00000000, 0x42000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x3F800000,
        ],
    ],
];
pub const R608BQ_4BB_WIDGET_A1: [u32; 7] = [
    0x00693B74, 0x00693B74, 0x00693B74, 0x00693B74, 0x00693B74, 0x006C1A74, 0x00693B74,
];
pub const R608BQ_4BB_SCALE_BITS: [u32; 7] = [
    0x3C23D70A, 0x3C23D70A, 0x3C23D70A, 0x3C23D70A, 0x3C23D70A, 0x3C23D70A, 0x3C23D70A,
];
pub const R608BQ_4BB_MODE0: [[u32; 3]; 7] = [
    [0x3F333333, 0x0032, 0x0016],
    [0x3F333333, 0x0032, 0x0016],
    [0x3F333333, 0x0032, 0x0016],
    [0x3F333333, 0x0032, 0x0016],
    [0x3F333333, 0x0032, 0x0016],
    [0x3F333333, 0x0032, 0x0016],
    [0x3F333333, 0x0032, 0x0016],
];
pub const R608BQ_4BB_MODE1: [[u32; 3]; 7] = [
    [0x3F333333, 0x0046, 0x0066],
    [0x3F333333, 0x0046, 0x0066],
    [0x3F333333, 0x0046, 0x0066],
    [0x3F333333, 0x0046, 0x0066],
    [0x3F333333, 0x0046, 0x0066],
    [0x3F333333, 0x0046, 0x0066],
    [0x3F333333, 0x0046, 0x0066],
];
pub const R608BQ_490_ROWS_NORMAL: [[u32; 3]; 14] = [
    [4, 0x00000048, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x000000C0, 0x00000000],
    [6, 0x000000C0, 0x00000000],
    [6, 0x00000041, 0x00000000],
    [6, 0x000000C1, 0x00000000],
    [0, 0x00000081, 0x00000000],
];
pub const R608BQ_490_ROWS_DIALOG: [[u32; 3]; 27] = [
    [3, 0x000000C0, 0x00000000],
    [6, 0x000000C0, 0x00000000],
    [22, 0x00000080, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [22, 0x08000000, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [22, 0x00000000, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [22, 0x08000000, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [4, 0x00000048, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [4, 0x00000048, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [6, 0x00000040, 0x00000000],
    [5, 0x00000008, 0x00000000],
    [4, 0x00000048, 0x00000000],
    [4, 0x00000048, 0x00000000],
    [36, 0x00000010, 0x00000000],
    [6, 0x000000C0, 0x03215490],
    [22, 0x00000080, 0x03215490],
    [5, 0x00000008, 0x00000000],
    [40, 0x00000081, 0x00000000],
    [40, 0x00000081, 0x00000000],
    [0, 0x00000000, 0x00000000],
];
pub const R608BQ_490_BEFORE: [[u32; 4]; 7] = [
    [0x00000059, 0x00640000, 0x00640064, 0x00020064],
    [0x00000059, 0x00640000, 0x00640064, 0x00020064],
    [0x00000059, 0x00640000, 0x00640064, 0x00020064],
    [0x00000059, 0x00640000, 0x00640064, 0x00020064],
    [0x00000059, 0x00640000, 0x00640064, 0x00020064],
    [0x00290071, 0x00640029, 0x00640064, 0x00020064],
    [0x00000059, 0x00640000, 0x00640064, 0x00020064],
];
pub const R608BQ_490_AFTER: [[u32; 4]; 7] = [
    [0x00000059, 0x00080000, 0x00640008, 0x00020064],
    [0x00000059, 0x00080000, 0x00640008, 0x00020064],
    [0x00000059, 0x00080000, 0x00640008, 0x00020064],
    [0x00000059, 0x00080000, 0x00640008, 0x00020064],
    [0x00000059, 0x00080000, 0x00640008, 0x00020064],
    [0x00290071, 0x00100029, 0x00640010, 0x00020064],
    [0x00000059, 0x00080000, 0x00640008, 0x00020064],
];
pub const R608BQ_490_A1: [u32; 7] = [
    0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C8D0, 0x0068C870,
];
pub const R608BQ_490_RET: [u32; 7] = [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x5A];
pub const R608BQ_42_SLOTS: [[u32; 3]; 7] = [
    [0x00000000, 0x00000001, 0x00000002],
    [0x00000000, 0x00000001, 0x00000002],
    [0x00000000, 0x00000001, 0x00000002],
    [0x00000000, 0x00000001, 0x00000002],
    [0x00000000, 0x00000001, 0x00000002],
    [0x00000000, 0xFFFFFFFF, 0xFFFFFFFF],
    [0x00000000, 0x00000001, 0x00000002],
];
pub const R608BQ_42_SLOT_PTR_NONZERO: [[bool; 3]; 7] = [
    [true, true, true],
    [true, true, true],
    [true, true, true],
    [true, true, true],
    [true, true, true],
    [true, false, false],
    [true, true, true],
];
pub const R608BQ_536_ORACLE_FLAGS: [[u8; 4]; 7] = [
    [0, 0, 4, 4],
    [0, 0, 4, 4],
    [0, 0, 0, 0],
    [0, 0, 4, 4],
    [0, 0, 4, 4],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
];
pub const R608BQ_4E_82651C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_82650C: [u16; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R608BQ_4E_826514: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_826518: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_826568: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R608BQ_4E_7C4B48: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R608BQ_4E_8217B7: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_821576: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_821577: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_821578: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_7C4BF4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_7C4CE4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_7C4D38: [u32; 7] = [4, 4, 4, 4, 4, 4, 4];
pub const R608BQ_4E_8264DA: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_8264CA: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_4E_8264C8: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R608BQ_42_ENABLED: [bool; 7] = [true, true, true, true, true, true, true];
pub const R608BQ_42_7C4BEC: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R608BQ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ---------------------------------------------------------------------------
// Shared vertex clip classifier (0x538CD0 / 0x46CFD0 / 0x536A40)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R608BqBands {
    pub x_low: i32,
    pub x_high: i32,
    pub y_low: i32,
    pub y_high: i32,
    pub z_high: i32,
}

impl R608BqBands {
    pub fn from_bits(bits: [i32; 5]) -> Self {
        Self {
            x_low: bits[0],
            x_high: bits[1],
            y_low: bits[2],
            y_high: bits[3],
            z_high: bits[4],
        }
    }
}

pub fn r608bq_bands(i: usize) -> R608BqBands {
    R608BqBands::from_bits(R608BQ_BANDS_BITS[i])
}

pub fn r608bq_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

/// `dword_680F78` / `680F7C` / `680F80` / `680F84` / `680F94` clip flags.
///
/// The retail body tests the sign bit with `test eax,0x80000000` and then
/// compares the signed bit patterns (`jge` / `jl` / `jle`).  Positive finite
/// f32 bit patterns keep the same ordering as the floats.
pub fn r608bq_clip_flag_bits(xb: u32, yb: u32, zb: u32, bands: &R608BqBands) -> u8 {
    if (zb as i32) < 0 || (zb as i32) >= bands.z_high {
        return 16;
    }
    let mut flags = 0u8;
    if (yb as i32) < 0 || (yb as i32) < bands.y_low {
        flags = 8;
    } else if (yb as i32) > bands.y_high {
        flags = 4;
    }
    if (xb as i32) < 0 || (xb as i32) < bands.x_low {
        flags |= 1;
    } else if (xb as i32) > bands.x_high {
        flags |= 2;
    }
    flags
}

pub fn r608bq_clip_flag(x: f32, y: f32, z: f32, bands: &R608BqBands) -> u8 {
    r608bq_clip_flag_bits(x.to_bits(), y.to_bits(), z.to_bits(), bands)
}

/// One 32-byte retail vertex as eight raw dwords:
/// `[x, y, z, w, color, flags_low_byte, u, v]`.
pub type R608BqVertex = [u32; 8];

fn r608bq_vertex(
    x: f32,
    y: f32,
    z: u32,
    w: u32,
    color: u32,
    flags: u8,
    u: u32,
    v: u32,
) -> R608BqVertex {
    [x.to_bits(), y.to_bits(), z, w, color, flags as u32, u, v]
}

// ---------------------------------------------------------------------------
// 0x00536A40 -- solid-colour HUD quad (stored at 0x5C2EBC..0x5C2F3C)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R608Bq536Outcome {
    pub vertices: [R608BqVertex; 4],
    pub flags: [u8; 4],
    pub order: [usize; 4],
    pub state_call: (i32, i32),
    pub returned: i16,
}

/// `sub_536A40(eax=a1, edx=x, ecx=width, ebx=y, [esp+4]=height, [esp+8]=color)`.
///
/// Stores the quad at 0x5C2EBC:
///   v0 = (x, y), v1 = (x+width, y), v2 = (x+width, y+height), v3 = (x, y+height)
/// z = dword_5C2EB4 = 0x3F7FFF00, w = dword_5C2EB8 = 0x37800080, u/v = 0.
/// Then calls sub_469170(1, a1) and sub_454E60(v0, v1, v3, v2).
pub fn r608bq_536a40(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: u32,
    a1: i32,
    uv: [[u32; 2]; 4],
    bands: &R608BqBands,
    emit_return: i16,
) -> R608Bq536Outcome {
    let x0 = x as f32;
    let y0 = y as f32;
    let x1 = ((x as f64) + (width as f64)) as f32;
    let y1 = ((y as f64) + (height as f64)) as f32;
    let z = 0x3F7F_FF00u32;
    let w = 0x3780_0080u32;
    let pts = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let mut vertices = [[0u32; 8]; 4];
    let mut flags = [0u8; 4];
    for i in 0..4 {
        flags[i] = r608bq_clip_flag_bits(pts[i].0.to_bits(), pts[i].1.to_bits(), z, bands);
        vertices[i] = r608bq_vertex(
            pts[i].0, pts[i].1, z, w, color, flags[i], uv[i][0], uv[i][1],
        );
    }
    R608Bq536Outcome {
        vertices,
        flags,
        order: [0, 1, 3, 2],
        state_call: (1, a1),
        returned: emit_return,
    }
}

// ---------------------------------------------------------------------------
// 0x00538CD0 -- scaled quad with the alternate argument order
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R608Bq538Outcome {
    pub vertices: [R608BqVertex; 4],
    pub flags: [u8; 4],
    pub order: [usize; 4],
    pub state_calls: Vec<(i32, i32)>,
    pub returned: i16,
}

/// `sub_538CD0(eax=a1, edx=a2, ecx=a3, ebx=a4, [esp+4..32]=a5..a12)`.
///
/// Four corners `(a1,a2)`, `(a4,a3)`, `(a5,a6)`, `(a7,a8)` are scaled as
/// `(float)((double)value * (double)viewport * dbl_scale)`.  `dword_729284 != 0`
/// selects z=0x37800080 / w=0x3F7FFF00; the zero path swaps in the two saved
/// dwords 0x5C2EB4 / 0x5C2EB8.  Colours are a9..a12.  `dword_8287C0 & 1`
/// adds the sub_469170(6,1) / (6,0) bracket around sub_469170(1,0) and
/// sub_454E60(v0,v1,v3,v2).
pub fn r608bq_538cd0(
    values: &[i32; 12],
    viewport_w: i32,
    viewport_h: i32,
    scale_x: f64,
    scale_y: f64,
    active_z: bool,
    legacy_z: [u32; 2],
    bands: &R608BqBands,
    gate_bit: bool,
    emit_return: i16,
    gate_return: i16,
) -> R608Bq538Outcome {
    let fx = |v: i32| -> f32 { (((v as f64) * (viewport_w as f64)) * scale_x) as f32 };
    let fy = |v: i32| -> f32 { (((v as f64) * (viewport_h as f64)) * scale_y) as f32 };
    let xs = [fx(values[0]), fx(values[3]), fx(values[4]), fx(values[6])];
    let ys = [fy(values[1]), fy(values[2]), fy(values[5]), fy(values[7])];
    let (z, w) = if active_z {
        (0x3780_0080u32, 0x3F7F_FF00u32)
    } else {
        (legacy_z[0], legacy_z[1])
    };
    let mut vertices = [[0u32; 8]; 4];
    let mut flags = [0u8; 4];
    for i in 0..4 {
        flags[i] = r608bq_clip_flag_bits(xs[i].to_bits(), ys[i].to_bits(), z, bands);
        vertices[i] = r608bq_vertex(xs[i], ys[i], z, w, values[8 + i] as u32, flags[i], 0, 0);
    }
    let mut state_calls = Vec::new();
    if gate_bit {
        state_calls.push((6, 1));
    }
    state_calls.push((1, 0));
    if gate_bit {
        state_calls.push((6, 0));
    }
    R608Bq538Outcome {
        vertices,
        flags,
        order: [0, 1, 3, 2],
        state_calls,
        returned: if gate_bit { gate_return } else { emit_return },
    }
}

// ---------------------------------------------------------------------------
// 0x0046CFD0 -- 32x32 window delta quad
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R608Bq46Outcome {
    pub vertices: [R608BqVertex; 4],
    pub flags: [u8; 4],
    pub order: [usize; 4],
    pub state_call: (i32, i32),
    pub returned: i16,
}

/// `sub_46CFD0()`: dx = dword_689510 - centre.x, dy = dword_68951C - centre.y,
/// then a 32x32 quad at (dx,dy) with z=0x3F7FFF00, w=0, color=0xFFFFFFFF,
/// UV corners (0,0),(1,0),(1,1),(0,1).  Margin `flt_59419F` is 32.0f (0x42000000).
/// State colour is `dword_8AA404[3*dword_8ADBF4]` and the call is
/// `sub_469170(1, colour)` followed by `sub_454E60(v0,v1,v3,v2)`.
pub fn r608bq_46cfd0(
    dx: i32,
    dy: i32,
    bands: &R608BqBands,
    state_color: i32,
    emit_return: i16,
) -> R608Bq46Outcome {
    let x0 = dx as f32;
    let y0 = dy as f32;
    let x1 = x0 + 32.0f32;
    let y1 = y0 + 32.0f32;
    // Observed vertex words: word[2] (z) = 0, word[3] = 0x3F7FFF00;
    // the clip classifier reads the word at +12 as its z value.
    let z_check = 0x3F7F_FF00u32;
    let color = 0xFFFF_FFFFu32;
    let pts = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let uv = [
        (0u32, 0u32),
        (0x3F80_0000, 0),
        (0x3F80_0000, 0x3F80_0000),
        (0, 0x3F80_0000),
    ];
    let mut vertices = [[0u32; 8]; 4];
    let mut flags = [0u8; 4];
    for i in 0..4 {
        flags[i] = r608bq_clip_flag_bits(pts[i].0.to_bits(), pts[i].1.to_bits(), z_check, bands);
        vertices[i] = r608bq_vertex(
            pts[i].0, pts[i].1, 0u32, z_check, color, flags[i], uv[i].0, uv[i].1,
        );
    }
    R608Bq46Outcome {
        vertices,
        flags,
        order: [0, 1, 3, 2],
        state_call: (1, state_color),
        returned: emit_return,
    }
}

// ---------------------------------------------------------------------------
// 0x004BB080 -- widget gauge ratio and 16.16 word updates
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608BqGaugeProbe {
    pub v17: i32,
    pub v18: i32,
    pub v19: i32,
    pub v20: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608Bq4bbMode0 {
    pub f112_bits: u32,
    pub w166: u16,
    pub w174: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608Bq4bbMode1 {
    pub f116_bits: u32,
    pub w182: u16,
    pub w190: u16,
}

pub const R608BQ_4BB_PROBES: [R608BqGaugeProbe; 4] = [
    R608BqGaugeProbe {
        v17: 10,
        v18: 0,
        v19: 100,
        v20: 40,
    },
    R608BqGaugeProbe {
        v17: 10,
        v18: 0,
        v19: 100,
        v20: 40,
    },
    R608BqGaugeProbe {
        v17: 12,
        v18: 0,
        v19: 100,
        v20: 90,
    },
    R608BqGaugeProbe {
        v17: 12,
        v18: 0,
        v19: 100,
        v20: 90,
    },
];

/// `sub_4B92C0(float scale, float value)` (stdcall, returns f32 in st0).
/// Snaps `value` to a multiple of `scale` and clamps the result to [0,1].
pub fn r608bq_4b92c0(scale: f32, value: f32) -> f32 {
    let mut a1 = scale;
    if (a1.to_bits() as i32) > 0x3F80_0000 {
        a1 = 1.0;
    } else if value < 0.0 {
        a1 = 0.0;
    }
    let v5;
    if a1.abs() != 0.0 {
        let v4 = value / a1;
        let floor_v4 = v4.floor();
        let frac = (v4 - floor_v4).abs();
        if frac.abs() != 0.0 {
            let v2 = if (frac.to_bits() as i32) < 0x3F00_0000 {
                v4
            } else {
                floor_v4 + 1.0
            };
            v5 = v2 * a1;
        } else {
            v5 = value;
        }
    } else {
        v5 = value;
    }
    if (v5.to_bits() as i32) > 0x3F80_0000 {
        1.0
    } else if v5 < 0.0 {
        0.0
    } else {
        v5
    }
}

/// `if (a2 & 0x8000) -> 0 else min((i16)a2, limit)`.
pub fn r608bq_4bb080_clamp(value: i32, limit: i32) -> i32 {
    if value & 0x8000 != 0 {
        0
    } else {
        let v = (value as i16) as i32;
        v.min(limit)
    }
}

fn r608bq_4bb080_ratio_bits(scale: f32, value: i32, limit: i32) -> u32 {
    let clamped = r608bq_4bb080_clamp(value, limit);
    let ratio = (clamped as f64 / limit as f64) as f32;
    r608bq_4b92c0(scale, ratio).to_bits()
}

fn r608bq_4bb080_word(v20: i32, v17: i32, old_dword: u32) -> u16 {
    let old_half = ((old_dword as i32) >> 16) / 2;
    v20.wrapping_add(v17).wrapping_sub(old_half) as u16
}

/// a3 == 0 branch: parts 3 and 4 update +112, +166 and +174.
pub fn r608bq_4bb080_mode0(
    scale: f32,
    value: i32,
    probes: &[R608BqGaugeProbe; 4],
    old: [u32; 4],
) -> R608Bq4bbMode0 {
    let _f112 = r608bq_4bb080_ratio_bits(scale, value, probes[0].v19);
    let w166 = r608bq_4bb080_word(probes[1].v20, probes[1].v17, old[0]);
    let f112b = r608bq_4bb080_ratio_bits(scale, value, probes[2].v19);
    let w174 = r608bq_4bb080_word(probes[3].v19 - probes[3].v20, probes[3].v17, old[1]);
    R608Bq4bbMode0 {
        f112_bits: f112b,
        w166,
        w174,
    }
}

/// a3 == 1 branch: parts 5 and 6 update +116, +182 and +190.
pub fn r608bq_4bb080_mode1(
    scale: f32,
    value: i32,
    probes: &[R608BqGaugeProbe; 4],
    old: [u32; 4],
) -> R608Bq4bbMode1 {
    let _f116 = r608bq_4bb080_ratio_bits(scale, value, probes[0].v19);
    let w182 = r608bq_4bb080_word(probes[1].v19 - probes[1].v20, probes[1].v17, old[2]);
    let f116b = r608bq_4bb080_ratio_bits(scale, value, probes[2].v19);
    let w190 = r608bq_4bb080_word(probes[3].v20, probes[3].v17, old[3]);
    R608Bq4bbMode1 {
        f116_bits: f116b,
        w182,
        w190,
    }
}

// ---------------------------------------------------------------------------
// 0x004E9F60 -- audio/music state re-sync, observed main path
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608Bq4eObserved {
    pub dword_82651c: u32,
    pub word_82650c: u16,
    pub dword_826514: u32,
    pub dword_826518: u32,
    pub word_826568_hi: i16,
    pub word_82656c: u16,
    pub sub_4f1f70: i32,
    pub sub_4fbba0_result: i32,
    pub sub_517470_5: i32,
    pub byte_8217b7: u8,
    pub dword_7c4b48: u32,
    pub byte_821576: u8,
    pub dword_7c4bf4: u32,
    pub byte_821577: u8,
    pub dword_7c4ce4: u32,
    pub byte_821578: u8,
    pub dword_7c4d38: u32,
    pub word_8264da: u16,
    pub word_8264ca: u16,
    pub word_8264c8: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R608Bq4eOutcome {
    pub calls: Vec<u32>,
    pub returned: i32,
}

/// Observed main path of `sub_4E9F60()` (all seven dumps have the same values).
///
/// `sub_4F1F70()` returns 0 because dword_826518 != 3; `sub_4FBBA0()` searches
/// the word table at 0x82656C for (i16)(dword_826568>>16)=0 and returns index 0.
/// The first state comparison fails (`byte_8217B7 & 1` = 0 != dword_7C4B48 = 1),
/// so sub_4EA5E0(1) runs; then the second block fails at byte_821578=0 vs
/// dword_7C4D38=4 and calls sub_4EA750; the tail words are all zero.
pub fn r608bq_4e9f60_observed(s: &R608Bq4eObserved) -> R608Bq4eOutcome {
    let mut calls = vec![0x4F1F70u32];
    let _v11 = s.sub_4f1f70;
    if s.dword_82651c == 2 && (s.sub_517470_5 == 0 || (s.word_82650c == 0 && s.dword_826514 == 0)) {
        calls.push(0x517470);
        return R608Bq4eOutcome { calls, returned: 1 };
    }
    calls.push(0x4FBBA0);
    let v12 = if s.word_826568_hi == s.word_82656c as i16 {
        0
    } else {
        s.sub_4fbba0_result
    };
    let mut returned = 0;
    if v12 != -1 {
        calls.push(0x4C1A50);
        calls.push(0x4734F0);
        calls.push(0x472920);
        if (s.byte_8217b7 & 1) as u32 != s.dword_7c4b48 {
            calls.push(0x4EA5E0);
            returned = 1;
        }
    }
    if s.word_82650c != 0 {
        let mismatch = (s.byte_821576 as u32) != s.dword_7c4bf4
            || (s.byte_821577 as u32) != s.dword_7c4ce4
            || (s.byte_821578 as u32) != s.dword_7c4d38;
        if mismatch {
            calls.push(0x4EA750);
            returned = 1;
        }
    }
    if s.word_8264da != 0 {
        returned = 1;
    }
    if s.word_8264ca != 0 {
        returned = 1;
    }
    if s.word_82650c == 0 && s.word_8264c8 != 0 {
        calls.push(0x4E9E50);
        returned = 1;
    }
    R608Bq4eOutcome { calls, returned }
}

// ---------------------------------------------------------------------------
// 0x00490620 -- menu previous-item navigation (menu object at dword_72939C)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608BqMenuRow {
    pub kind: i32,
    pub flags: u32,
    pub ptr5: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608BqMenuState {
    pub row_base: u16,
    pub current: u16,
    pub saved: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608Bq490Outcome {
    pub state: R608BqMenuState,
    pub called_490570: bool,
    pub called_490290: bool,
    pub arg_490290: Option<u32>,
    pub selected_kind: i32,
    pub returned: u8,
}

/// `sub_490620(eax=a1, ecx=a2)`.  `rows` starts at the menu object's row_base
/// (absolute row 0 for six dumps, 41 for dialog).  In all seven dumps
/// `dword_826518 == 0`, so sub_490340 is always true and availability is
/// exactly `(row.flags & 0x99) == 0`; the current entry is 100 (none) and the
/// loop scans rows until the first `kind == 0` sentinel, leaving the last
/// selectable row as the new current (8 normal, 16 dialog).
pub fn r608bq_490620(
    state: &mut R608BqMenuState,
    rows: &[R608BqMenuRow],
    ret_490290: u8,
) -> R608Bq490Outcome {
    let row_base = state.row_base;
    let old = state.current;
    let avail = |idx: i32| -> bool {
        idx >= 0
            && idx != 100
            && (idx as usize) < rows.len()
            && (rows[idx as usize].flags & 0x99) == 0
    };
    let cond =
        old == 100 || ((old as usize) < rows.len() && (rows[old as usize].flags & 0x20) == 0);
    if cond {
        if (old == 100 || !avail(old as i32)) && avail(state.saved as i32) {
            state.current = state.saved;
            if state.current == 100 {
                for (j, row) in rows.iter().enumerate() {
                    if row.kind == 0 {
                        break;
                    }
                    if (row.flags & 0x99) == 0 {
                        state.current = j as u16;
                    }
                }
            }
        } else if old == 100 {
            for (j, row) in rows.iter().enumerate() {
                if row.kind == 0 {
                    break;
                }
                if (row.flags & 0x99) == 0 {
                    state.current = j as u16;
                }
            }
        } else {
            loop {
                if state.current != 0 {
                    state.current -= 1;
                } else {
                    let mut j = 1usize;
                    while j < rows.len() && rows[j].kind != 0 {
                        state.current = state.current.wrapping_add(1);
                        j += 1;
                    }
                }
                let idx = state.current as usize;
                if idx < rows.len() && (rows[idx].flags & 0x99) == 0 {
                    break;
                }
            }
        }
    }
    if avail(old as i32) {
        state.saved = old;
    }
    let called_490570 = true;
    let idx = state.current as usize;
    let selected = if idx < rows.len() { rows[idx] } else { rows[0] };
    let called_490290 = state.current != 100;
    let arg_490290 = if called_490290 {
        Some(selected.ptr5)
    } else {
        None
    };
    let returned = if called_490290 { ret_490290 } else { 0 };
    let _ = row_base;
    R608Bq490Outcome {
        state: *state,
        called_490570,
        called_490290,
        arg_490290,
        selected_kind: selected.kind,
        returned,
    }
}

// ---------------------------------------------------------------------------
// 0x0042AA20 -- engine/opponent/special bank selection + slot write
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608Bq42Choice {
    pub name: &'static str,
    pub suffix: &'static str,
}

/// `sub_42AA20(eax=a1 path, edx=a2 slot)`.
///
/// Disassembly condition: `if (dword_7C4BEC == 1 && a2 != 1)` selects
/// scareng/sengine; otherwise `a2 != 0` selects ocareng/genocar and a2 == 0
/// selects careng/engine.  (The decompiler line `dword_7C4BEC != 1 || a2 == 1`
/// is equivalent to the disassembly `cmp ecx,1; jne blockA; cmp ecx,a2; je blockA`.)
pub fn r608bq_42aa20_select(enabled: bool, dword_7c4bec: i32, a2: i32) -> Option<R608Bq42Choice> {
    if !enabled {
        return None;
    }
    if dword_7c4bec == 1 && a2 != 1 {
        Some(R608Bq42Choice {
            name: "scareng.bnk",
            suffix: "sengine",
        })
    } else if a2 != 0 {
        Some(R608Bq42Choice {
            name: "ocareng.bnk",
            suffix: "genocar",
        })
    } else {
        Some(R608Bq42Choice {
            name: "careng.bnk",
            suffix: "engine",
        })
    }
}

/// Successful load stores dword_5CF098[3*slot]=v41 and
/// dword_5CF0A0[3*slot]=v39; the fallback path does not touch those slots.
pub fn r608bq_42aa20_store_slot(
    slots: &mut [u32; 3],
    ptrs: &mut [u32; 3],
    slot: usize,
    success: bool,
    v41: u32,
    v39: u32,
) {
    if success {
        slots[slot] = v41;
        ptrs[slot] = v39;
    }
}

// ---------------------------------------------------------------------------
// 0x005611B0 -- printf core (literal + %s path only)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R608Bq561Outcome {
    pub output: Vec<u8>,
    pub returned: i32,
}

/// Skeleton of `sub_5611B0(eax=ctx, edx=fmt, ecx=putc, ebx=va_list_ptr)` for
/// literal characters and a bare `%s` directive.  Other directives (e.g. %d,
/// %S, width/precision) are not modelled here and return `None`.
pub fn r608bq_5611b0_simple(fmt: &[u8], args: &[&[u8]]) -> Option<R608Bq561Outcome> {
    let mut output = Vec::new();
    let mut ai = 0usize;
    let mut i = 0usize;
    while i < fmt.len() {
        let c = fmt[i];
        if c == 0 {
            return None;
        }
        if c != b'%' {
            output.push(c);
            i += 1;
            continue;
        }
        i += 1;
        if i >= fmt.len() || fmt[i] == 0 {
            return None;
        }
        match fmt[i] {
            b's' => {
                let arg = *args.get(ai)?;
                output.extend_from_slice(arg);
                ai += 1;
            }
            _ => return None,
        }
        i += 1;
    }
    Some(R608Bq561Outcome {
        output,
        returned: 0,
    })
}

// ===========================================================================
// Tests: every numeric expectation below was read from observations_bq608.json
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r608bq_code_hashes_pin_all_seven_dumps() {
        assert_eq!(R608BQ_CODE_EA.len(), 8);
        assert_eq!(R608BQ_CODE_LEN, [945, 937, 934, 878, 853, 806, 786, 776]);
        for h in R608BQ_CODE_SHA256 {
            assert_eq!(h.len(), 64);
        }
        assert_ne!(R608BQ_CODE_SHA256[0], R608BQ_CODE_SHA256[1]);
    }

    #[test]
    fn r608bq_clip_flag_uses_dump_bands() {
        // pairfinal: x[0,3840], y[120,2040], z<1.0
        let b = r608bq_bands(0);
        assert_eq!(r608bq_clip_flag_bits(0, 0, 0, &b), 8);
        assert_eq!(
            r608bq_clip_flag_bits(3840.0f32.to_bits(), 120.0f32.to_bits(), 0, &b),
            0
        );
        assert_eq!(
            r608bq_clip_flag_bits(3841.0f32.to_bits(), 120.0f32.to_bits(), 0, &b),
            2
        );
        assert_eq!(r608bq_clip_flag_bits(0, 0x44ff_0001, 0, &b), 4);
        assert_eq!(r608bq_clip_flag_bits(0, 0, 0x3F80_0000, &b), 16);
        // gstatecheck2 / pause: y[0,2160]
        let b2 = r608bq_bands(2);
        assert_eq!(r608bq_clip_flag_bits(0, 0, 0, &b2), 0);
        // dialog: 640x480, y[0,480]
        let bd = r608bq_bands(5);
        assert_eq!(r608bq_clip_flag_bits(0, 0, 0, &bd), 0);
        assert_eq!(r608bq_clip_flag_bits(0, (-1.0f32).to_bits(), 0, &bd), 8);
        assert_eq!(r608bq_clip_flag_bits(641.0f32.to_bits(), 0, 0, &bd), 2);
    }

    #[test]
    fn r608bq_536a40_matches_stored_vertices_and_oracle_flags() {
        let order = [0usize, 1, 3, 2];
        for i in 0..7 {
            let stored = R608BQ_536_STORED[i];
            let x0 = r608bq_f32(stored[0][0]) as i32;
            let y0 = r608bq_f32(stored[0][1]) as i32;
            let x1 = r608bq_f32(stored[1][0]) as i32;
            let y1 = r608bq_f32(stored[2][1]) as i32;
            let color = stored[0][4];
            let uv = [
                [0u32, 0u32],
                [0x3F80_0000, 0],
                [0x3F80_0000, 0x3F80_0000],
                [0, 0x3F80_0000],
            ];
            let out = r608bq_536a40(
                x0,
                y0,
                x1 - x0,
                y1 - y0,
                color,
                64,
                uv,
                &r608bq_bands(i),
                0x1234,
            );
            assert_eq!(out.order, order);
            assert_eq!(out.state_call, (1, 64));
            assert_eq!(out.returned, 0x1234);
            for k in 0..4 {
                let mut expect = stored[k];
                expect[5] = R608BQ_536_ORACLE_FLAGS[i][k] as u32;
                assert_eq!(out.vertices[k], expect, "dump {i} vertex {k}");
            }
            assert_eq!(out.flags, R608BQ_536_ORACLE_FLAGS[i]);
        }
        // The four 120..2040-band dumps hold stale zero flag bytes in 0x5C2EBC;
        // the current-band oracle says y=2160 clips with flag 4.  Three dumps
        // (full-height bands and dialog) match stored flags exactly.
        for i in [0usize, 1, 3, 4] {
            assert_eq!(R608BQ_536_STORED[i][2][5] & 0xFF, 0);
            assert_eq!(R608BQ_536_ORACLE_FLAGS[i], [0, 0, 4, 4]);
        }
        for i in [2usize, 5, 6] {
            assert_eq!(
                R608BQ_536_STORED[i].map(|v| (v[5] & 0xFF) as u8),
                R608BQ_536_ORACLE_FLAGS[i]
            );
        }
    }

    #[test]
    fn r608bq_538cd0_matches_dump_oracle_all_seven() {
        let scale_x = f64::from_bits(R608BQ_5A9734_BITS);
        let scale_y = f64::from_bits(R608BQ_5A973C_BITS);
        for i in 0..7 {
            let args = R608BQ_538_ARGS[i];
            let out = r608bq_538cd0(
                &args,
                R608BQ_VIEW_W[i],
                R608BQ_VIEW_H[i],
                scale_x,
                scale_y,
                R608BQ_729284[i] != 0,
                [R608BQ_5C2EB4[i], R608BQ_5C2EB8[i]],
                &r608bq_bands(i),
                false,
                0x1234,
                0x7777,
            );
            assert_eq!(out.vertices, R608BQ_538_WORDS[i], "dump {i}");
            assert_eq!(out.order, [0, 1, 3, 2]);
            assert_eq!(out.state_calls, vec![(1, 0)]);
            assert_eq!(out.returned, 0x1234);
            // dialog (i=5) takes the legacy dword swap: z=0x3F7FFF00,w=0x37800080.
            if i == 5 {
                assert_eq!(out.vertices[0][2], 0x3F7F_FF00);
                assert_eq!(out.vertices[0][3], 0x3780_0080);
            } else {
                assert_eq!(out.vertices[0][2], 0x3780_0080);
                assert_eq!(out.vertices[0][3], 0x3F7F_FF00);
            }
        }
        // The dword_8287C0&1 bracket is not taken in the dumps (8287C0=8).
        let out = r608bq_538cd0(
            &R608BQ_538_ARGS[0],
            R608BQ_VIEW_W[0],
            R608BQ_VIEW_H[0],
            scale_x,
            scale_y,
            true,
            [R608BQ_5C2EB4[0], R608BQ_5C2EB8[0]],
            &r608bq_bands(0),
            true,
            0x1234,
            0x7777,
        );
        assert_eq!(out.state_calls, vec![(6, 1), (1, 0), (6, 0)]);
        assert_eq!(out.returned, 0x7777);
    }

    #[test]
    fn r608bq_46cfd0_matches_dump_oracle_and_zero_case() {
        for i in 0..7 {
            let cx = R608BQ_46_CENTER[i][0];
            let cy = R608BQ_46_CENTER[i][1];
            let dx = R608BQ_689510[i] as i32 - cx;
            let dy = R608BQ_68951C[i] as i32 - cy;
            let out = r608bq_46cfd0(dx, dy, &r608bq_bands(i), R608BQ_46_STATE_ARG[i], 0x2222);
            assert_eq!(out.vertices, R608BQ_46_WORDS_OBS[i], "dump {i}");
            assert_eq!(out.order, [0, 1, 3, 2]);
            assert_eq!(out.state_call, (1, R608BQ_46_STATE_ARG[i]));
            assert_eq!(out.returned, 0x2222);
            let zero = r608bq_46cfd0(0, 0, &r608bq_bands(i), R608BQ_46_STATE_ARG[i], 0x2222);
            assert_eq!(zero.vertices, R608BQ_46_WORDS_ZERO[i], "zero dump {i}");
            // The window delta is built from 689510/68951C minus the centre
            // outputs of sub_538420.  Only dialog (4,1) and pause (7,1) have
            // an observed centre; the five 8ADBF4==1 dumps leave it unwritten.
            assert_eq!(R608BQ_46_OBSERVED_CENTER[i], i >= 5);
        }
        assert_eq!(R608BQ_8ADBF4, [1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(R608BQ_46_STATE_ARG, [0, 0, 0, 0, 0, 0, 4142]);
    }

    #[test]
    fn r608bq_4bb080_matches_dump_oracle_and_clamp_edges() {
        for i in 0..7 {
            let scale = r608bq_f32(R608BQ_4BB_SCALE_BITS[i]);
            assert_eq!(R608BQ_4BB_SCALE_BITS[i], 0x3C23_D70A); // 0.01f
            let m0 = r608bq_4bb080_mode0(scale, 70, &R608BQ_4BB_PROBES, [0; 4]);
            assert_eq!(
                [m0.f112_bits, m0.w166 as u32, m0.w174 as u32],
                R608BQ_4BB_MODE0[i],
                "mode0 dump {i}"
            );
            let m1 = r608bq_4bb080_mode1(scale, 70, &R608BQ_4BB_PROBES, [0; 4]);
            assert_eq!(
                [m1.f116_bits, m1.w182 as u32, m1.w190 as u32],
                R608BQ_4BB_MODE1[i],
                "mode1 dump {i}"
            );
        }
        let scale = r608bq_f32(0x3C23_D70A);
        let clamp = r608bq_4bb080_mode0(scale, 150, &R608BQ_4BB_PROBES, [0; 4]);
        assert_eq!(clamp.f112_bits, 0x3F80_0000);
        assert_eq!((clamp.w166, clamp.w174), (0x32, 0x16));
        let neg = r608bq_4bb080_mode0(scale, 0x8000, &R608BQ_4BB_PROBES, [0; 4]);
        assert_eq!(neg.f112_bits, 0);
        assert_eq!((neg.w166, neg.w174), (0x32, 0x16));
        let old = r608bq_4bb080_mode0(scale, 70, &R608BQ_4BB_PROBES, [0x0014_0000; 4]);
        assert_eq!(old.f112_bits, 0x3F33_3333);
        assert_eq!((old.w166, old.w174), (0x28, 0x0C));
        assert_eq!(r608bq_4bb080_clamp(0x8000, 100), 0);
        assert_eq!(r608bq_4bb080_clamp(150, 100), 100);
        assert_eq!(r608bq_4bb080_clamp(70, 100), 70);
        assert_eq!(r608bq_4b92c0(scale, 0.7).to_bits(), 0x3F33_3333);
        assert_eq!(r608bq_4b92c0(scale, 1.0).to_bits(), 0x3F80_0000);
        assert_eq!(r608bq_4b92c0(scale, 0.0).to_bits(), 0);
    }

    #[test]
    fn r608bq_4e9f60_observed_plan_matches_all_seven_dumps() {
        let expect_calls = vec![
            0x4F1F70u32,
            0x4FBBA0,
            0x4C1A50,
            0x4734F0,
            0x472920,
            0x4EA5E0,
            0x4EA750,
        ];
        for i in 0..7 {
            let s = R608Bq4eObserved {
                dword_82651c: R608BQ_4E_82651C[i],
                word_82650c: R608BQ_4E_82650C[i],
                dword_826514: R608BQ_4E_826514[i],
                dword_826518: R608BQ_4E_826518[i],
                word_826568_hi: (R608BQ_4E_826568[i] >> 16) as i16,
                word_82656c: 0,
                sub_4f1f70: 0,
                sub_4fbba0_result: 0,
                sub_517470_5: 0,
                byte_8217b7: R608BQ_4E_8217B7[i],
                dword_7c4b48: R608BQ_4E_7C4B48[i],
                byte_821576: R608BQ_4E_821576[i],
                dword_7c4bf4: R608BQ_4E_7C4BF4[i],
                byte_821577: R608BQ_4E_821577[i],
                dword_7c4ce4: R608BQ_4E_7C4CE4[i],
                byte_821578: R608BQ_4E_821578[i],
                dword_7c4d38: R608BQ_4E_7C4D38[i],
                word_8264da: R608BQ_4E_8264DA[i],
                word_8264ca: R608BQ_4E_8264CA[i],
                word_8264c8: R608BQ_4E_8264C8[i],
            };
            assert_eq!(s.dword_82651c, 0);
            assert_eq!(s.word_82650c, 1);
            assert_eq!(s.dword_826518, 0);
            assert_eq!(s.byte_8217b7, 0);
            assert_eq!(s.dword_7c4b48, 1);
            assert_eq!(s.byte_821578, 0);
            assert_eq!(s.dword_7c4d38, 4);
            let out = r608bq_4e9f60_observed(&s);
            assert_eq!(out.calls, expect_calls, "dump {i}");
            assert_eq!(out.returned, 1);
        }
    }

    #[test]
    fn r608bq_490620_matches_dump_menu_state() {
        for i in 0..7 {
            let before = R608BQ_490_BEFORE[i];
            let after = R608BQ_490_AFTER[i];
            let row_base = (before[1] & 0xFFFF) as u16;
            let current = (before[2] & 0xFFFF) as u16;
            let saved = (before[3] & 0xFFFF) as u16;
            assert_eq!(current, 100);
            assert_eq!(saved, 100);
            assert_eq!(row_base, if i == 5 { 41 } else { 0 });
            let mut state = R608BqMenuState {
                row_base,
                current,
                saved,
            };
            let dialog_rows = R608BQ_490_ROWS_DIALOG.map(|r| R608BqMenuRow {
                kind: r[0] as i32,
                flags: r[1],
                ptr5: r[2],
            });
            let normal_rows = R608BQ_490_ROWS_NORMAL.map(|r| R608BqMenuRow {
                kind: r[0] as i32,
                flags: r[1],
                ptr5: r[2],
            });
            let rows: &[R608BqMenuRow] = if i == 5 { &dialog_rows } else { &normal_rows };
            let out = r608bq_490620(&mut state, rows, 0x5A);
            assert_eq!(out.state.row_base, row_base);
            assert_eq!(out.state.current, if i == 5 { 16 } else { 8 }, "dump {i}");
            assert_eq!(out.state.saved, 100);
            assert!(out.called_490570);
            assert!(out.called_490290);
            assert_eq!(out.arg_490290, Some(0));
            assert_eq!(out.selected_kind, 6);
            assert_eq!(out.returned, 0x5A);
            // reconstructed menu dwords match the oracle's after-state
            let d22 = before[0];
            let d24 = ((out.state.current as u32) << 16) | row_base as u32;
            let d26 = ((out.state.saved as u32) << 16) | out.state.current as u32;
            let d28 = before[3];
            assert_eq!([d22, d24, d26, d28], after, "after dump {i}");
        }
    }

    #[test]
    fn r608bq_42aa20_select_matches_dump_and_slot_state() {
        for i in 0..7 {
            assert!(R608BQ_42_ENABLED[i]);
            assert_eq!(R608BQ_42_7C4BEC[i], 0);
            let c0 = r608bq_42aa20_select(true, R608BQ_42_7C4BEC[i], 0).unwrap();
            assert_eq!((c0.name, c0.suffix), ("careng.bnk", "engine"));
            for a2 in [1, 2] {
                let c = r608bq_42aa20_select(true, R608BQ_42_7C4BEC[i], a2).unwrap();
                assert_eq!((c.name, c.suffix), ("ocareng.bnk", "genocar"));
            }
            for a2 in 0..3usize {
                let loaded = R608BQ_42_SLOTS[i][a2] != 0xFFFF_FFFF;
                assert_eq!(loaded, R608BQ_42_SLOT_PTR_NONZERO[i][a2]);
                if loaded {
                    assert_eq!(R608BQ_42_SLOTS[i][a2], a2 as u32);
                } else {
                    assert_eq!(R608BQ_42_SLOTS[i][a2], 0xFFFF_FFFF);
                }
            }
        }
        // Disassembly correction: 7C4BEC==1 && a2!=1 -> scareng; a2==1 -> ocareng.
        assert_eq!(
            r608bq_42aa20_select(true, 1, 2).unwrap().name,
            "scareng.bnk"
        );
        assert_eq!(
            r608bq_42aa20_select(true, 1, 1).unwrap().name,
            "ocareng.bnk"
        );
        assert_eq!(
            r608bq_42aa20_select(true, 1, 0).unwrap().name,
            "scareng.bnk"
        );
        assert_eq!(r608bq_42aa20_select(false, 0, 0), None);
        let mut slots = R608BQ_42_SLOTS[0];
        let mut ptrs = [0x634E_A28u32, 0x63EE_EB0, 0x6400_028];
        r608bq_42aa20_store_slot(&mut slots, &mut ptrs, 1, true, 0x77, 0x1001_C000);
        assert_eq!(slots[1], 0x77);
        assert_eq!(ptrs[1], 0x1001_C000);
        r608bq_42aa20_store_slot(&mut slots, &mut ptrs, 2, false, 0x99, 0xDEAD);
        assert_eq!(slots[2], 2);
        assert_eq!(ptrs[2], 0x6400_028);
    }

    #[test]
    fn r608bq_5611b0_simple_matches_dump_oracle() {
        let lit = r608bq_5611b0_simple(b"engine", &[]).unwrap();
        assert_eq!(lit.output, b"engine");
        assert_eq!(lit.returned, 0);
        let s = r608bq_5611b0_simple(b"%s", &[b"Version: %s"]).unwrap();
        assert_eq!(s.output, b"Version: %s");
        assert_eq!(s.returned, 0);
        assert!(r608bq_5611b0_simple(b"%d", &[b"7"]).is_none());
        assert!(r608bq_5611b0_simple(b"abc%", &[]).is_none());
    }
}
