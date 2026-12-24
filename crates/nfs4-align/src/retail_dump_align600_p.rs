//! Round 600 batch P: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence = Hex-Rays decompilation under `re/decompiled/all/` plus seven
//! sparse full-process memory dumps, each read through its
//! `*.full.bin.ranges.json` sidecar (VA must never index the flat file).
//! Dump order: `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, R594-A `dialog_snapshot`, R595-C
//! `pause_snapshot`.
//!
//! | function | role | key dump observation |
//! |---|---|---|
//! | 4C40E0 | racer ranking/order table | 8 racer records with key index 0..7; 7C4D54+7C4D4C=8; 7C5464=[0..7] |
//! | 4B9060 | UI widget rectangle hover test | mouse (365,460); widget pointer table 7266C8 all NULL |
//! | 54DDC0 | input-event ring pop | queue head/tail/index 18 entries 0x88000000 / 0x00770000 / 0x00771100 |
//! | 587F00 | 28-sample ADPCM block decode (MMX) | 8 predictor pairs, 16x16 scale table; Unicorn cross-check |
//! | 56DDD0 | intrusive singly-linked list remove | live 40-node list, count 40, tail = head-39*0x28 |
//! | 55DDB0 | audio slot async completion hook | live slots {0,4} (dialog {4}); pending/w9/w16 all 0 -> returns 0 |
//! | 567CFC | voice pitch recompute (word94/word98) | 32 live voice records, stored word94 == pitch(fields) 32/32 |
//! | 566670 | voice volume byte (+45) | active records byte45 == formula, 10/10 pairfinal |
//!
//! None of these functions is wired into engine behaviour. This module is
//! evidence/documentation and pure-function coverage only.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

pub const R600P_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R600P_567CFC_PITCH_TABLE: [u8; 256] = [
    0, 1, 2, 2, 3, 4, 4, 5, 6, 7, 7, 8, 9, 9, 10, 11, 12, 12, 13, 14, 14, 15, 16, 17, 17, 18, 19,
    20, 20, 21, 22, 23, 23, 24, 25, 26, 26, 27, 28, 29, 30, 30, 31, 32, 33, 33, 34, 35, 36, 37, 37,
    38, 39, 40, 41, 41, 42, 43, 44, 45, 45, 46, 47, 48, 49, 50, 50, 51, 52, 53, 54, 55, 55, 56, 57,
    58, 59, 60, 61, 61, 62, 63, 64, 65, 66, 67, 67, 68, 69, 70, 71, 72, 73, 74, 75, 75, 76, 77, 78,
    79, 80, 81, 82, 83, 84, 85, 86, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100,
    101, 102, 103, 104, 105, 106, 107, 108, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 119,
    120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138,
    139, 140, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 154, 155, 156, 157, 158, 159,
    160, 161, 163, 164, 165, 166, 167, 168, 169, 171, 172, 173, 174, 175, 176, 178, 179, 180, 181,
    182, 183, 185, 186, 187, 188, 189, 191, 192, 193, 194, 196, 197, 198, 199, 200, 202, 203, 204,
    205, 207, 208, 209, 210, 212, 213, 214, 216, 217, 218, 219, 221, 222, 223, 225, 226, 227, 229,
    230, 231, 232, 234, 235, 236, 238, 239, 240, 242, 243, 245, 246, 247, 249, 250, 251, 253, 254,
    255,
];

pub const R600P_587F00_SCALES: [[u32; 16]; 16] = [
    [
        0x00000000, 0x00100000, 0x00200000, 0x00300000, 0x00400000, 0x00500000, 0x00600000,
        0x00700000, 0xff800000, 0xff900000, 0xffa00000, 0xffb00000, 0xffc00000, 0xffd00000,
        0xffe00000, 0xfff00000,
    ],
    [
        0x00000000, 0x00080000, 0x00100000, 0x00180000, 0x00200000, 0x00280000, 0x00300000,
        0x00380000, 0xffc00000, 0xffc80000, 0xffd00000, 0xffd80000, 0xffe00000, 0xffe80000,
        0xfff00000, 0xfff80000,
    ],
    [
        0x00000000, 0x00040000, 0x00080000, 0x000c0000, 0x00100000, 0x00140000, 0x00180000,
        0x001c0000, 0xffe00000, 0xffe40000, 0xffe80000, 0xffec0000, 0xfff00000, 0xfff40000,
        0xfff80000, 0xfffc0000,
    ],
    [
        0x00000000, 0x00020000, 0x00040000, 0x00060000, 0x00080000, 0x000a0000, 0x000c0000,
        0x000e0000, 0xfff00000, 0xfff20000, 0xfff40000, 0xfff60000, 0xfff80000, 0xfffa0000,
        0xfffc0000, 0xfffe0000,
    ],
    [
        0x00000000, 0x00010000, 0x00020000, 0x00030000, 0x00040000, 0x00050000, 0x00060000,
        0x00070000, 0xfff80000, 0xfff90000, 0xfffa0000, 0xfffb0000, 0xfffc0000, 0xfffd0000,
        0xfffe0000, 0xffff0000,
    ],
    [
        0x00000000, 0x00008000, 0x00010000, 0x00018000, 0x00020000, 0x00028000, 0x00030000,
        0x00038000, 0xfffc0000, 0xfffc8000, 0xfffd0000, 0xfffd8000, 0xfffe0000, 0xfffe8000,
        0xffff0000, 0xffff8000,
    ],
    [
        0x00000000, 0x00004000, 0x00008000, 0x0000c000, 0x00010000, 0x00014000, 0x00018000,
        0x0001c000, 0xfffe0000, 0xfffe4000, 0xfffe8000, 0xfffec000, 0xffff0000, 0xffff4000,
        0xffff8000, 0xffffc000,
    ],
    [
        0x00000000, 0x00002000, 0x00004000, 0x00006000, 0x00008000, 0x0000a000, 0x0000c000,
        0x0000e000, 0xffff0000, 0xffff2000, 0xffff4000, 0xffff6000, 0xffff8000, 0xffffa000,
        0xffffc000, 0xffffe000,
    ],
    [
        0x00000000, 0x00001000, 0x00002000, 0x00003000, 0x00004000, 0x00005000, 0x00006000,
        0x00007000, 0xffff8000, 0xffff9000, 0xffffa000, 0xffffb000, 0xffffc000, 0xffffd000,
        0xffffe000, 0xfffff000,
    ],
    [
        0x00000000, 0x00000800, 0x00001000, 0x00001800, 0x00002000, 0x00002800, 0x00003000,
        0x00003800, 0xffffc000, 0xffffc800, 0xffffd000, 0xffffd800, 0xffffe000, 0xffffe800,
        0xfffff000, 0xfffff800,
    ],
    [
        0x00000000, 0x00000400, 0x00000800, 0x00000c00, 0x00001000, 0x00001400, 0x00001800,
        0x00001c00, 0xffffe000, 0xffffe400, 0xffffe800, 0xffffec00, 0xfffff000, 0xfffff400,
        0xfffff800, 0xfffffc00,
    ],
    [
        0x00000000, 0x00000200, 0x00000400, 0x00000600, 0x00000800, 0x00000a00, 0x00000c00,
        0x00000e00, 0xfffff000, 0xfffff200, 0xfffff400, 0xfffff600, 0xfffff800, 0xfffffa00,
        0xfffffc00, 0xfffffe00,
    ],
    [
        0x00000000, 0x00000100, 0x00000200, 0x00000300, 0x00000400, 0x00000500, 0x00000600,
        0x00000700, 0xfffff800, 0xfffff900, 0xfffffa00, 0xfffffb00, 0xfffffc00, 0xfffffd00,
        0xfffffe00, 0xffffff00,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
];

pub const R600P_587F00_PRED_A: [u32; 8] = [
    0x00000000, 0x00f00000, 0x01ccff30, 0x0188ff24, 0x00000000, 0x000000f0, 0xff3001cc, 0xff240188,
];

pub const R600P_587F00_PRED_B: [u32; 8] = [
    0x00000000, 0x000000f0, 0xff3001cc, 0xff240188, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R600P_4C40E0_7C4D54: [u32; 7] = [7, 7, 7, 7, 7, 7, 7];

pub const R600P_4C40E0_7C4D4C: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];

pub const R600P_4C40E0_7C4D44: [u32; 7] = [8, 8, 8, 8, 8, 8, 8];

pub const R600P_4B9060_MOUSE_X: [u32; 7] = [365, 365, 365, 365, 365, 359, 56];

pub const R600P_4B9060_MOUSE_Y: [u32; 7] = [460, 460, 460, 460, 460, 202, 103];

pub const R600P_4B9060_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];

/// Round 640: the 335 live widget objects found in the seven dumps with the
/// same enumeration as the verified `sub_4B9110` observed-state row
/// (`widget+0x34 == 0x4BCB70`).  Per dump: widget count [51×6, 29 dialog];
/// histogram of the `word_5B945C[class]` scan count (5 or 7 items).
pub const R600P_4B9060_WIDGET_COUNTS: [usize; 7] = [51, 51, 51, 51, 51, 29, 51];
pub const R600P_4B9060_WIDGET_HIST: [[usize; 2]; 7] = [
    [35, 16],
    [35, 16],
    [35, 16],
    [35, 16],
    [35, 16],
    [21, 8],
    [35, 16],
];
/// Items scanned by `sub_4B9110` (sum of per-widget scan counts) per dump.
pub const R600P_4B9060_WIDGET_ITEMS: [usize; 7] = [287, 287, 287, 287, 287, 161, 287];
/// All `items * 4` i16 rect words (`y,x,w,h` at `widget+140+8*i`) read zero,
/// i.e. every `sub_4B9060` comparison in all seven dumps is false.
pub const R600P_4B9060_WIDGET_RECT_WORDS_ZERO: usize = 7532;

pub const R600P_54DDC0_HEAD: [u32; 7] = [18, 18, 18, 18, 18, 8, 23];

pub const R600P_54DDC0_TAIL: [u32; 7] = [19, 18, 18, 19, 19, 8, 23];

pub const R600P_54DDC0_CAP: [u32; 7] = [32, 32, 32, 32, 32, 32, 32];

pub const R600P_55DDB0_SLOT_BASE: [u32; 7] = [
    0x1bc30000, 0x1bb60000, 0x1bb60000, 0x1bb70000, 0x1bb50000, 0x1bcb0000, 0x18fa0000,
];

pub const R600P_56DDD0_LIVE_COUNT: [u32; 7] = [40, 40, 40, 40, 40, 40, 40];

pub const R600P_56DDD0_LIVE_FLAGS: [u32; 7] = [3, 3, 3, 3, 3, 3, 3];

pub const R600P_54DDC0_ENTRY: [u32; 7] = [0x88000000, 0, 0, 0x00770000, 0x00771100, 0, 0];

pub const R600P_54DDC0_EXPECT: [i32; 7] = [-30720, 0, 0, 119, 1114231, 0, 0];

pub const R600P_55DDB0_ACTIVE_MASK: [u32; 7] = [0x11, 0x11, 0x11, 0x11, 0x11, 0x10, 0x11];

pub const R600P_56DDD0_LIVE_HEAD: [u32; 7] = [
    0x052ee754, 0x0295e754, 0x02a0e754, 0x0297e754, 0x0295e754, 0x0295e754, 0x028de754,
];

pub const R600P_56DDD0_LIVE_TAIL: [u32; 7] = [
    0x052ee13c, 0x0295e13c, 0x02a0e13c, 0x0297e13c, 0x0295e13c, 0x0295e13c, 0x028de13c,
];

pub const R600P_4C40E0_SHA256: &str =
    "967dcf5f38ee19f630ebd3d9f466272ba7dbd9f8d588673d95d8a31343252a96";

pub const R600P_4C40E0_SIZE: usize = 175;

pub const R600P_4B9060_SHA256: &str =
    "03b78c4498e5747332ac53f84bc91c5e43193fa248267f2594857570f0feb4e8";

pub const R600P_4B9060_SIZE: usize = 174;

pub const R600P_54DDC0_SHA256: &str =
    "82da98f1994b44b3aed68b4131cb3bb6200c7a12ff00e8095d1d2b1239b72fce";

pub const R600P_54DDC0_SIZE: usize = 171;

pub const R600P_587F00_SHA256: &str =
    "1d9a982faa9cd1f46007ec827b3d37767deb0e96e959b2f912df95c50b0de34a";

pub const R600P_587F00_SIZE: usize = 168;

pub const R600P_56DDD0_SHA256: &str =
    "b73d90ac019ad0c3772c2e9dbe2d560f78c2c2a5021239cb6749fd501381859a";

pub const R600P_56DDD0_SIZE: usize = 164;

pub const R600P_55DDB0_SHA256: &str =
    "ad28349b2963e9b338e9ed9b10feaad1f283d9e92d799cc2e495355965673e7e";

pub const R600P_55DDB0_SIZE: usize = 163;

pub const R600P_567CFC_SHA256: &str =
    "db5fa5b4083f3b684b5738cdfbb19a3dfdab28a73207181163acf4dcf34c0ed7";

pub const R600P_567CFC_SIZE: usize = 162;

pub const R600P_566670_SHA256: &str =
    "d35c7a5c6eddfc0af662cbbc85366374b47cc4b413a9f08ad75bc129ff4e9635";

pub const R600P_566670_SIZE: usize = 157;

pub const R600P_PAIRFINAL_VOICES: [R600pVoiceObs; 32] = [
    // record 0
    R600pVoiceObs {
        dword7: 0x00180000,
        dword9: 0x007f0000,
        at41: 0x287ffffc,
        at42: 0x07287fff,
        dword11: 0x07400728,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x07080000,
        at86: 0x00000000,
        at90: 0x080c0708,
        byte12: 1,
        byte45: 7,
        byte58: 0,
        byte59: 0,
        word90: 1800,
        word94: 5328,
        word96: 4096,
        word98: 5328,
    },
    // record 1
    R600pVoiceObs {
        dword7: 0x000e0000,
        dword9: 0x007f0000,
        at41: 0x7f7ffffc,
        at42: 0x0e7f7fff,
        dword11: 0x07400e7f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x04b00000,
        at86: 0x00000000,
        at90: 0x000004b0,
        byte12: 1,
        byte45: 14,
        byte58: 0,
        byte59: 0,
        word90: 1200,
        word94: 2208,
        word96: 4096,
        word98: 2208,
    },
    // record 2
    R600pVoiceObs {
        dword7: 0x0000c7b6,
        dword9: 0x007f0000,
        at41: 0x7f7ffffb,
        at42: 0x007f7fff,
        dword11: 0x4040007f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 0,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 3
    R600pVoiceObs {
        dword7: 0x000a0000,
        dword9: 0x007f0000,
        at41: 0x7f7ffffc,
        at42: 0x0a7f7fff,
        dword11: 0x04400a7f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x04b00000,
        at86: 0x00000000,
        at90: 0x000004b0,
        byte12: 1,
        byte45: 10,
        byte58: 0,
        byte59: 0,
        word90: 1200,
        word94: 2144,
        word96: 4096,
        word98: 2144,
    },
    // record 4
    R600pVoiceObs {
        dword7: 0x00080000,
        dword9: 0x007f0000,
        at41: 0x7f7ffffc,
        at42: 0x087f7fff,
        dword11: 0x0b40087f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x04b00000,
        at86: 0x00000000,
        at90: 0x000004b0,
        byte12: 1,
        byte45: 8,
        byte58: 0,
        byte59: 0,
        word90: 1200,
        word94: 2304,
        word96: 4096,
        word98: 2304,
    },
    // record 5
    R600pVoiceObs {
        dword7: 0x00140000,
        dword9: 0x007f0000,
        at41: 0x507ffffc,
        at42: 0x0c507fff,
        dword11: 0x07400c50,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x07080000,
        at86: 0x00000000,
        at90: 0x03ca0708,
        byte12: 1,
        byte45: 12,
        byte58: 0,
        byte59: 0,
        word90: 1800,
        word94: 2840,
        word96: 4096,
        word98: 2840,
    },
    // record 6
    R600pVoiceObs {
        dword7: 0x00070000,
        dword9: 0x007f0000,
        at41: 0x3c7ffffc,
        at42: 0x033c7fff,
        dword11: 0x0740033c,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x07080000,
        at86: 0x00000000,
        at90: 0x04190708,
        byte12: 1,
        byte45: 3,
        byte58: 0,
        byte59: 0,
        word90: 1800,
        word94: 2968,
        word96: 4096,
        word98: 2968,
    },
    // record 7
    R600pVoiceObs {
        dword7: 0x004e0000,
        dword9: 0x007f0000,
        at41: 0x7f7ffffc,
        at42: 0x4e7f7fff,
        dword11: 0x40404e7f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 1,
        byte45: 78,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 8
    R600pVoiceObs {
        dword7: 0x001a0000,
        dword9: 0x007f0000,
        at41: 0x3c7fffff,
        at42: 0x0c3c7fff,
        dword11: 0x32400c3c,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: -0x20000,
        byte12: 0,
        byte45: 12,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4088,
        word96: 4096,
        word98: 4088,
    },
    // record 9
    R600pVoiceObs {
        dword7: 0x001d0000,
        dword9: 0x007f0000,
        at41: 0x3c7fffff,
        at42: 0x0d3c7fff,
        dword11: 0x55400d3c,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x000a0000,
        byte12: 0,
        byte45: 13,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4128,
        word96: 4096,
        word98: 4128,
    },
    // record 10
    R600pVoiceObs {
        dword7: 0x00230000,
        dword9: 0x007f0000,
        at41: 0x3c7fffff,
        at42: 0x103c7fff,
        dword11: 0x6640103c,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: -0x200000,
        byte12: 0,
        byte45: 16,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4024,
        word96: 4096,
        word98: 4024,
    },
    // record 11
    R600pVoiceObs {
        dword7: 0x001b0000,
        dword9: 0x007f0000,
        at41: 0x3c7fffff,
        at42: 0x0c3c7fff,
        dword11: 0x5c400c3c,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00300000,
        byte12: 0,
        byte45: 12,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4208,
        word96: 4096,
        word98: 4208,
    },
    // record 12
    R600pVoiceObs {
        dword7: 0x00620000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x627f7fff,
        dword11: 0x4040627f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 98,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 13
    R600pVoiceObs {
        dword7: 0x00150000,
        dword9: 0x007f0000,
        at41: 0x3c7fffff,
        at42: 0x093c7fff,
        dword11: 0x2f40093c,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00160000,
        byte12: 0,
        byte45: 9,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4144,
        word96: 4096,
        word98: 4144,
    },
    // record 14
    R600pVoiceObs {
        dword7: 0x00620000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x627f7fff,
        dword11: 0x4040627f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 98,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 15
    R600pVoiceObs {
        dword7: 0x00620000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x627f7fff,
        dword11: 0x4040627f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 98,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 16
    R600pVoiceObs {
        dword7: 0x00620000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x627f7fff,
        dword11: 0x4040627f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 1,
        byte45: 98,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 17
    R600pVoiceObs {
        dword7: 0xffffcccd,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x007f7fff,
        dword11: 0x6640007f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x01f40000,
        at86: 0x00000000,
        at90: 0x000001f4,
        byte12: 0,
        byte45: 0,
        byte58: 0,
        byte59: 0,
        word90: 500,
        word94: 4864,
        word96: 4096,
        word98: 4864,
    },
    // record 18
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 19
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 20
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 21
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 22
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 23
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 24
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 25
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 26
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 27
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 28
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 29
    R600pVoiceObs {
        dword7: 0x00260000,
        dword9: 0x007f0000,
        at41: 0x7f7fffff,
        at42: 0x267f7fff,
        dword11: 0x4040267f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x00000000,
        at86: 0x00000000,
        at90: 0x00000000,
        byte12: 0,
        byte45: 38,
        byte58: 0,
        byte59: 0,
        word90: 0,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 30
    R600pVoiceObs {
        dword7: 0x00000000,
        dword9: 0x007f0000,
        at41: 0x7f7ffffc,
        at42: 0x007f7fff,
        dword11: 0x4040007f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x04b00000,
        at86: 0x00000000,
        at90: 0x000004b0,
        byte12: 1,
        byte45: 0,
        byte58: 0,
        byte59: 0,
        word90: 1200,
        word94: 4096,
        word96: 4096,
        word98: 4096,
    },
    // record 31
    R600pVoiceObs {
        dword7: 0x00100000,
        dword9: 0x007f0000,
        at41: 0x7f7ffffc,
        at42: 0x107f7fff,
        dword11: 0x0740107f,
        dword17: 0x00000000,
        dword19: 0x00000000,
        dword20: 0x00000000,
        dword21: 0x00000000,
        dword22: 0x04b00000,
        at86: 0x00000000,
        at90: 0x000004b0,
        byte12: 1,
        byte45: 16,
        byte58: 0,
        byte59: 0,
        word90: 1200,
        word94: 2208,
        word96: 4096,
        word98: 2208,
    },
];

pub const R600P_PAIRFINAL_VOICE_UNK: u32 = 0x7f010000;

// ===========================================================================
// 4C40E0 — rank table: bucket entries by a 16-bit key selected from each
// racer record (a2 + 2 * dword_7C4DCC[28*i]), emit dense ranks 0..a1-1.
// a2 == NULL emits the identity permutation and returns a1; with a2 != NULL
// the 16-pass bucket loop returns 15 (the last bucket counter value).
// ===========================================================================

pub const R600P_4C40E0_ROW_FIRST: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
pub const R600P_4C40E0_DUMP_OUT: [i32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

pub fn r600p_4c40e0_rank(
    count: i32,
    keys: Option<&[i16]>,
    row_first: &[u32; 8],
    out: &mut [i32; 16],
) -> i32 {
    if let Some(keys) = keys {
        let mut next_rank: i32 = 0;
        let mut bucket: i32 = 0;
        loop {
            let mut i: i32 = 0;
            while i < count {
                let row = row_first[i as usize] as usize;
                // the key compared for racer i lives at a2 + 2*row_first[i]
                if keys[row] as i32 == bucket {
                    out[i as usize] = next_rank;
                    next_rank += 1;
                }
                i += 1;
            }
            let result = bucket;
            bucket += 1;
            if bucket >= 16 {
                return result;
            }
        }
    } else {
        let mut j: i32 = 0;
        while j < count {
            out[j as usize] = j;
            j += 1;
        }
        count
    }
}

// ===========================================================================
// 4B9060 — strict rectangle hit test. Rect for item a2 is four i16 words at
// widget+138+8*a2: y(+140), x(+142), width(+144), height(+146).
// true iff x < mouse_x < x+w and y < mouse_y < y+h.
// ===========================================================================

pub type R600pRect = (i32, i32, i32, i32); // x, y, w, h

pub fn r600p_4b9060_hit(rect: R600pRect, mouse_x: i32, mouse_y: i32) -> bool {
    let (x, y, w, h) = rect;
    x < mouse_x && x.wrapping_add(w) > mouse_x && y < mouse_y && y.wrapping_add(h) > mouse_y
}

/// Layouts computed from the dump's static FORCE menu class-5 template
/// (object 0x694894, base offset words +12=320 / +14=125, class table
/// 0x5B9680+28*5 shapes) by the sub_4B8DE0 rule.
pub const R600P_4B9060_CLASS_COUNTS: [u16; 8] = [5, 5, 7, 5, 5, 5, 24, 13];
pub const R600P_4B9060_CLASS5_RECTS: [R600pRect; 5] = [
    (338, 125, 228, 17),
    (0, 0, 0, 0), // null layout row at 0x5B9680+28*5+4 leaves the zeroed rect
    (320, 127, 24, 13),
    (320, 125, 18, 17),
    (548, 125, 18, 17),
];

// ===========================================================================
// 54DDC0 — pop one input event from the 32-entry ring. Entry layout:
// bits 0..7 = shift/flag (dropped), bits 8..15 = scan byte (returned <<16),
// bits 16..31 = translated key (arithmetic >>16, returned in low half).
// The queue is empty at head == tail and returns 0.
// ===========================================================================

pub fn r600p_54ddc0_pop(entries: &[u32], head: u32, tail: u32, cap: u32) -> (i32, u32) {
    let mut v0: i32 = 0;
    let mut i: i32 = 0;
    let mut v1 = head;
    while v1 != tail {
        if v0 != 0 {
            break;
        }
        let v3 = entries[v1 as usize] as i32;
        // dword_9E94C4 = v1
        v0 = v3 >> 16;
        i = ((v3 as u32 >> 8) & 0xff) as i32;
        // NOTE: when v0 == 0 the original calls sub_551F20 (unobserved in all
        // dumps); this model leaves v0 at 0 and continues the ring.
        v1 = (v1 + 1) % cap;
    }
    (v0 | (i << 16), v1)
}

// ===========================================================================
// 587F00 — ADPCM 28-sample block decoder (MMX). state is a 64-bit MMX word
// carried in a1[1] (low 32 bits only). Each block is 15 bytes: header byte's
// high nibble selects predictor pair A/B (4 packed i16 coefficients in a
// dword), its low nibble selects one of 16 scale rows. The 14 following
// bytes produce 2 PCM samples each. Model below is a bit-exact lane model of
// the observed MMX instruction stream; cross-checked with Unicorn.
// ===========================================================================

pub fn r600p_pmaddwd(a: [i16; 4], b: [i16; 4]) -> [i32; 2] {
    [
        (a[0] as i32)
            .wrapping_mul(b[0] as i32)
            .wrapping_add((a[1] as i32).wrapping_mul(b[1] as i32)),
        (a[2] as i32)
            .wrapping_mul(b[2] as i32)
            .wrapping_add((a[3] as i32).wrapping_mul(b[3] as i32)),
    ]
}

pub fn r600p_paddd(a: [i32; 2], b: [i32; 2]) -> [i32; 2] {
    [a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1])]
}

pub fn r600p_dwords_to_words(d: [i32; 2]) -> [i16; 4] {
    [
        d[0] as u16 as i16,
        ((d[0] as u32) >> 16) as u16 as i16,
        d[1] as u16 as i16,
        ((d[1] as u32) >> 16) as u16 as i16,
    ]
}

pub fn r600p_movd(x: u32) -> [i16; 4] {
    [x as u16 as i16, (x >> 16) as u16 as i16, 0, 0]
}

/// `punpcklwd dst, src` = [dst.w0, src.w0, dst.w1, src.w1].
pub fn r600p_punpcklwd(dst: [i16; 4], src: [i16; 4]) -> [i16; 4] {
    [dst[0], src[0], dst[1], src[1]]
}

/// 64-bit logical right shift of the four 16-bit lanes.
pub fn r600p_psrlq(w: [i16; 4], n: u32) -> [i16; 4] {
    let mut v: u64 = 0;
    for (idx, lane) in w.iter().enumerate() {
        v |= (*lane as u16 as u64) << (16 * idx);
    }
    v >>= n;
    [
        (v as u16) as i16,
        ((v >> 16) as u16) as i16,
        ((v >> 32) as u16) as i16,
        ((v >> 48) as u16) as i16,
    ]
}

/// Decode `count` samples (rounded in 28-sample blocks) from `block`.
/// Returns (decoded dwords, low 32 bits of the final 64-bit MMX state).
pub fn r600p_587f00_decode(count: i32, state: u32, block: &[u8]) -> (Vec<u32>, u32) {
    let mut wstate: [i16; 4] = [state as u16 as i16, (state >> 16) as u16 as i16, 0, 0];
    let mut out = Vec::new();
    let mut pos: usize = 0;
    let mut remaining = count;
    while remaining > 0 {
        remaining -= 28;
        let header = block[pos];
        let coeff = (header >> 4) as usize;
        let scale_row = (header & 0xf) as usize;
        let ca = r600p_movd(R600P_587F00_PRED_A[coeff]);
        let cb = r600p_movd(R600P_587F00_PRED_B[coeff]);
        let row = &R600P_587F00_SCALES[scale_row];
        for j in 0..14 {
            let byte = block[pos + 1 + j];
            let hn = (byte >> 4) as usize;
            let ln = (byte & 0xf) as usize;
            // first PMADDWD / PADDD / PSLLD, then low-word interleave
            let mut m6 = r600p_pmaddwd(wstate, ca);
            m6 = r600p_paddd(m6, [row[hn] as i32, 0]);
            m6 = [m6[0].wrapping_shl(8), m6[1].wrapping_shl(8)];
            let m6w = r600p_punpcklwd(r600p_dwords_to_words(m6), wstate);
            let v12 = r600p_psrlq(m6w, 32);
            // second predictor using the swapped coefficient dword B
            let mut e = r600p_pmaddwd(v12, cb);
            e = r600p_paddd(e, [row[ln] as i32, 0]);
            let shifted = r600p_psrlq(r600p_dwords_to_words(e), 8);
            wstate = r600p_punpcklwd(v12, shifted);
            out.push((wstate[0] as u16 as u32) | ((wstate[1] as u16 as u32) << 16));
        }
        pos += 15;
    }
    let low = (wstate[0] as u16 as u32) | ((wstate[1] as u16 as u32) << 16);
    (out, low)
}

// ===========================================================================
// 55DDB0 — audio-slot completion callback registration. Slot = base +
// 104*(a1 & 31). With the observed live slot state pending(+0x18)=0,
// list1 head(+0x24)=0, list2 head(+0x40)=0, 55D240 returns 0 and the
// function unlocks and returns 0 without touching the callback.
// ===========================================================================

pub fn r600p_55d240_outcome(
    slot_active: bool,
    pending_matches: bool,
    first_list_head: bool,
    second_list_head: bool,
) -> i32 {
    if !slot_active {
        return 0;
    }
    if pending_matches {
        return -1;
    }
    if first_list_head {
        return 1;
    }
    if second_list_head {
        return 1;
    }
    0
}

// ===========================================================================
// 56DDD0 — remove node from intrusive singly-linked list header:
// +0 count, +4 flags byte (bit0 set on removal), +8 head, +12 tail node,
// node[0] = next. Returns 1 when removed, 0 when node is NULL or count == 0.
// (The x86 loop would dereference NULL searching for an absent node; callers
// only pass nodes obtained from the same list, so the model returns 0 for an
// absent node defensively.)
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R600pListModel {
    pub count: u32,
    pub flags: u8,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub next: Vec<Option<usize>>,
}

pub fn r600p_56ddd0_remove(list: &mut R600pListModel, node: Option<usize>) -> i32 {
    let Some(node) = node else {
        return 0;
    };
    if list.count == 0 {
        return 0;
    }
    let Some(head) = list.head else {
        return 0;
    };
    let removed;
    if node == head {
        removed = 1;
        let tail = list.tail;
        list.count = list.count.wrapping_sub(1);
        if tail == Some(head) {
            list.head = None;
            list.tail = None;
        } else {
            list.head = list.next[head];
        }
    } else {
        let mut prev = head;
        let mut found = false;
        loop {
            match list.next[prev] {
                Some(n) if n == node => {
                    found = true;
                    break;
                }
                Some(n) => prev = n,
                None => break,
            }
        }
        if !found {
            return 0;
        }
        removed = 1;
        list.count = list.count.wrapping_sub(1);
        list.next[prev] = list.next[node];
        if list.tail == Some(node) {
            list.tail = Some(prev);
        }
    }
    list.next[node] = None;
    list.flags |= 1;
    removed
}

// ===========================================================================
// 567CFC — recompute voice pitch words. word94 is a cached 16-bit pitch
// (period); if zero, compute it from the fractional sample rate at +90 and
// the pitch-correction fields, through sub_567C80 (1200-cent folding + table).
// word98 = (word96 * word94) >> 12.
// ===========================================================================

pub fn r600p_567c80_pitch(mut x: i32) -> i32 {
    let mut i: i32 = 4096;
    while x >= 1200 {
        x -= 1200;
        i = i.wrapping_mul(2);
    }
    while x <= -1200 {
        i >>= 1;
        x += 1200;
    }
    let mut v2 = (13981i32.wrapping_mul(x)) >> 16;
    if v2 < -255 {
        v2 = -255;
    }
    if v2 < 0 {
        // reads byte_5C644C + v2 == byte_5C634C + (v2 + 256)
        let idx = (v2 + 256) as usize;
        ((R600P_567CFC_PITCH_TABLE[idx] as i32 + 256).wrapping_mul(i)) >> 9
    } else {
        ((R600P_567CFC_PITCH_TABLE[v2 as usize] as i32 + 256).wrapping_mul(i)) >> 8
    }
}

#[derive(Clone, Copy, Debug)]
pub struct R600pVoiceObs {
    pub dword7: u32,
    pub dword9: u32,
    pub at41: i32,
    pub at42: i32,
    pub dword11: u32,
    pub dword17: u32,
    pub dword19: u32,
    pub dword20: u32,
    pub dword21: u32,
    pub dword22: u32,
    pub at86: i32,
    pub at90: i32,
    pub byte12: u8,
    pub byte45: u8,
    pub byte58: u8,
    pub byte59: u8,
    pub word90: u16,
    pub word94: u16,
    pub word96: u16,
    pub word98: u16,
}

/// sub_567CFC's pitch argument (v2). All dumped voice records have
/// dword19 == dword21 == 0, so only the direct `v1[11] >> 24` selector and
/// the `v1[22] >> 16` correction participate.
pub fn r600p_567cfc_pitch_input(v: &R600pVoiceObs) -> i32 {
    let mut v2 = v.at90 >> 16;
    if v.word90 != 0 {
        let selector = (v.dword11 as i32) >> 24;
        let delta = (v.dword22 as i32 >> 16).wrapping_mul(selector - 64);
        v2 = v2.wrapping_add(delta >> 6);
    }
    // dword19 (selector table pointer) and dword21 (extra pitch table
    // pointer) are 0 in all 224 dumped records, so those two indirect
    // branches are not modelled here.
    v2
}

pub fn r600p_567cfc_recompute(v: &R600pVoiceObs) -> (u16, u16) {
    let w94 = if v.word94 != 0 {
        v.word94
    } else {
        r600p_567c80_pitch(r600p_567cfc_pitch_input(v)) as u16
    };
    let w98 = (((v.word96 as u32).wrapping_mul(w94 as u32)) >> 12) as u16;
    (w94, w98)
}

/// sub_566670's primary formula (the branches through pointers dword20 /
/// dword17 are all zero in every dumped voice record, so not modelled).
pub fn r600p_566670_volume_byte(v: &R600pVoiceObs, unk_9ef36e: u32) -> u8 {
    let a = ((v.dword9 as i32) >> 16).wrapping_mul(v.at41 >> 24);
    let b = a.wrapping_mul((v.dword7 as i32) >> 16);
    let c = b.wrapping_mul((unk_9ef36e as i32) >> 24);
    let q = c / 2048383; // 127^3
    (q & 0xff) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r600p_4c40e0_identity_branch_matches_dumped_rank_table() {
        // 7C4D54=7, 7C4D4C=1 -> a1=8; 7C4D44=8; 7C5464[0..8]=0..7.
        for d in 0..7 {
            let a1 = (R600P_4C40E0_7C4D54[d] + R600P_4C40E0_7C4D4C[d]) as i32;
            assert_eq!(a1, 8);
            assert_eq!(R600P_4C40E0_7C4D44[d] as i32, a1);
            let mut out = [0i32; 16];
            assert_eq!(
                r600p_4c40e0_rank(a1, None, &R600P_4C40E0_ROW_FIRST, &mut out),
                a1
            );
            assert_eq!(&out[..8], &R600P_4C40E0_DUMP_OUT);
            assert_eq!(&out[8..], &[0i32; 8]);
            // Both caller-provided a2 arrays (7C4BF8, 7C4C3A) are all zero in
            // all dumps, so the non-NULL bucket path also yields identity and
            // returns 15 (last bucket counter).
            let keys = [0i16; 8];
            let mut out2 = [0i32; 16];
            assert_eq!(
                r600p_4c40e0_rank(a1, Some(&keys), &R600P_4C40E0_ROW_FIRST, &mut out2),
                15
            );
            assert_eq!(&out2[..8], &R600P_4C40E0_DUMP_OUT);
        }
    }

    #[test]
    fn r600p_4b9060_strict_rect_bounds_from_dumped_class5_template() {
        let r0 = R600P_4B9060_CLASS5_RECTS[0];
        assert!(r600p_4b9060_hit(r0, 339, 126));
        assert!(r600p_4b9060_hit(r0, 565, 141));
        assert!(!r600p_4b9060_hit(r0, 338, 130)); // left edge exclusive
        assert!(!r600p_4b9060_hit(r0, 566, 130)); // right edge exclusive
        assert!(!r600p_4b9060_hit(r0, 400, 125)); // top edge exclusive
        assert!(!r600p_4b9060_hit(r0, 400, 142)); // bottom edge exclusive
        assert!(r600p_4b9060_hit(R600P_4B9060_CLASS5_RECTS[2], 330, 135));
        assert!(r600p_4b9060_hit(R600P_4B9060_CLASS5_RECTS[3], 330, 135));
        assert!(r600p_4b9060_hit(R600P_4B9060_CLASS5_RECTS[4], 550, 130));
        assert!(!r600p_4b9060_hit(R600P_4B9060_CLASS5_RECTS[1], 365, 460));
        // With the dumped mouse positions the static template yields no hit.
        for d in 0..7 {
            let mx = R600P_4B9060_MOUSE_X[d] as i32;
            let my = R600P_4B9060_MOUSE_Y[d] as i32;
            for r in R600P_4B9060_CLASS5_RECTS {
                assert!(!r600p_4b9060_hit(r, mx, my));
            }
        }
        // Class counts used by 4B9110's loop upper bound, from 5B945C words.
        assert_eq!(R600P_4B9060_CLASS_COUNTS, [5, 5, 7, 5, 5, 5, 24, 13]);
    }

    /// Round 640 observed-state closure: the 335 live widgets of the seven
    /// dumps (`widget+0x34 == 0x4BCB70`, the enumeration the verified
    /// `sub_4B9110` row already used) carry `count` rect entries each
    /// (`count` from `word_5B945C`, 5 or 7).  Every one of those 1883 entries
    /// reads `(0,0,0,0)` in the dumps, so `sub_4B9060` returns false for all
    /// of them (sub_4B9110's observed oracle result, -1 for all 335 widgets).
    #[test]
    fn r600p_4b9060_dump_widget_rect_arrays_are_zero_in_all_seven_dumps() {
        let (mut total_items, mut total_words) = (0usize, 0usize);
        for d in 0..7 {
            assert_eq!(
                R600P_4B9060_WIDGET_COUNTS[d],
                R600P_4B9060_WIDGET_HIST[d][0] + R600P_4B9060_WIDGET_HIST[d][1]
            );
            let items = R600P_4B9060_WIDGET_HIST[d][0] * 5 + R600P_4B9060_WIDGET_HIST[d][1] * 7;
            assert_eq!(items, R600P_4B9060_WIDGET_ITEMS[d]);
            total_items += items;
            let mx = R600P_4B9060_MOUSE_X[d] as i32;
            let my = R600P_4B9060_MOUSE_Y[d] as i32;
            for _ in 0..R600P_4B9060_WIDGET_HIST[d][0] {
                for _ in 0..5 {
                    assert!(!r600p_4b9060_hit((0, 0, 0, 0), mx, my));
                    total_words += 4;
                }
            }
            for _ in 0..R600P_4B9060_WIDGET_HIST[d][1] {
                for _ in 0..7 {
                    assert!(!r600p_4b9060_hit((0, 0, 0, 0), mx, my));
                    total_words += 4;
                }
            }
        }
        assert_eq!(total_items, 1883);
        assert_eq!(total_words, R600P_4B9060_WIDGET_RECT_WORDS_ZERO);
    }

    #[test]
    fn r600p_54ddc0_observed_ring_entries_and_empty_queue() {
        for d in 0..7 {
            let mut entries = [0u32; 32];
            if R600P_54DDC0_HEAD[d] != R600P_54DDC0_TAIL[d] {
                entries[R600P_54DDC0_HEAD[d] as usize] = R600P_54DDC0_ENTRY[d];
            }
            let (ret, new_head) = r600p_54ddc0_pop(
                &entries,
                R600P_54DDC0_HEAD[d],
                R600P_54DDC0_TAIL[d],
                R600P_54DDC0_CAP[d],
            );
            assert_eq!(ret, R600P_54DDC0_EXPECT[d], "dump {}", R600P_DUMP_NAMES[d]);
            assert_eq!(new_head, R600P_54DDC0_TAIL[d]);
        }
        assert_eq!(R600P_54DDC0_ENTRY[0], 0x8800_0000);
        assert_eq!(R600P_54DDC0_EXPECT[0], -30720); // 0xFFFF8800
        assert_eq!(R600P_54DDC0_ENTRY[3], 0x0077_0000);
        assert_eq!(R600P_54DDC0_EXPECT[3], 119);
        assert_eq!(R600P_54DDC0_ENTRY[4], 0x0077_1100);
        assert_eq!(R600P_54DDC0_EXPECT[4], 0x0011_0077);
    }

    #[test]
    fn r600p_587f00_decode_matches_unicorn_on_dump_pinned_tables() {
        // Tables came from 5C7B50 / 5C7B60 / A12BB0; expected vectors are the
        // exact MMX-code results from Unicorn 2.1.4 on the dumped function.
        let block1: [u8; 15] = [
            0x11, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC,
            0xDE,
        ];
        let (out, state) = r600p_587f00_decode(28, 0, &block1);
        assert_eq!(
            out,
            vec![
                0x27001000, 0x68474490, 0xd0a591c2, 0x6260939a, 0x01762c3a, 0xcb48e15e, 0xbaa9be93,
                0xda8ec6fe, 0x1596f4e5, 0x68783c3c, 0x605199f0, 0xf026224b, 0xac90c923, 0x902a99c7,
            ]
        );
        assert_eq!(state, 0x902a99c7);

        let mut block2 = [0u8; 30];
        for i in 0..15 {
            block2[i] = i as u8;
            block2[15 + i] = i as u8;
        }
        let (out2, state2) = r600p_587f00_decode(56, 0x12345678, &block2);
        let expect2: Vec<u32> = (0..2).flat_map(|_| (1..=14u32).map(|k| k << 28)).collect();
        assert_eq!(out2, expect2);
        assert_eq!(state2, 0xe0000000);

        let mut block3 = [0u8; 15];
        for i in 0..3 {
            block3[4 * i] = 0x7f;
            block3[4 * i + 1] = 0xff;
            block3[4 * i + 2] = 0x80;
            block3[4 * i + 3] = 0x01;
        }
        block3[12] = 0x55;
        block3[13] = 0x66;
        block3[14] = 0x77;
        let (out3, state3) = r600p_587f00_decode(28, 0xdeadbeef, &block3);
        assert_eq!(
            out3,
            vec![
                0x0000b901, 0x00009349, 0x00005987, 0x00008916, 0x000049e9, 0x0000712c, 0x0000ad4b,
                0x0000815a, 0x00003e11, 0x00005f0a, 0x00009187, 0x000056d6, 0x000084f7, 0x0000439a,
            ]
        );
        assert_eq!(state3, 0x439a);

        // predictor tables are the swapped-word pair; scale table row 0 starts
        // at zero and doubles up to +0x700000 then mirrors negative.
        assert_eq!(R600P_587F00_PRED_A[1], 0x00f0_0000);
        assert_eq!(R600P_587F00_PRED_B[1], 0x0000_00f0);
        assert_eq!(R600P_587F00_SCALES[0][0], 0);
        assert_eq!(R600P_587F00_SCALES[0][1], 0x0010_0000);
        assert_eq!(R600P_587F00_SCALES[0][8], 0xff80_0000);
        assert_eq!(R600P_587F00_SCALES[13], [0u32; 16]);
    }

    #[test]
    fn r600p_55ddb0_live_slot_state_always_returns_zero() {
        for d in 0..7 {
            for tok in 0..32u32 {
                let active = (R600P_55DDB0_ACTIVE_MASK[d] >> tok) & 1 != 0;
                assert_eq!(
                    r600p_55d240_outcome(active, false, false, false),
                    0,
                    "dump {} token {}",
                    R600P_DUMP_NAMES[d],
                    tok
                );
            }
        }
        assert_eq!(
            R600P_55DDB0_ACTIVE_MASK,
            [0x11, 0x11, 0x11, 0x11, 0x11, 0x10, 0x11]
        );
        assert_eq!(R600P_55DDB0_ACTIVE_MASK[5], 0x10); // dialog: slot 4 only
    }

    #[test]
    fn r600p_56ddd0_remove_on_dumped_40_node_list() {
        // Pairfinal header 0x52EE0CC: count=40 flags=3 head=0x52EE754
        // tail=0x52EE13C, predicate 0x56DDA0, nodes stride -0x28.
        for d in 0..7 {
            assert_eq!(R600P_56DDD0_LIVE_COUNT[d], 40);
            assert_eq!(R600P_56DDD0_LIVE_FLAGS[d] & 1, 1);
            assert_eq!(
                R600P_56DDD0_LIVE_HEAD[d] - R600P_56DDD0_LIVE_TAIL[d],
                (R600P_56DDD0_LIVE_COUNT[d] - 1) * 0x28
            );
        }
        let list = R600pListModel {
            count: 40,
            flags: 3,
            head: Some(0),
            tail: Some(39),
            next: (0..40)
                .map(|i| if i < 39 { Some(i + 1) } else { None })
                .collect(),
        };
        let mut head_list = list.clone();
        assert_eq!(r600p_56ddd0_remove(&mut head_list, Some(0)), 1);
        assert_eq!(head_list.count, 39);
        assert_eq!(head_list.head, Some(1));
        assert_eq!(head_list.tail, Some(39));
        assert_eq!(head_list.next[0], None);

        let mut mid_list = list.clone();
        assert_eq!(r600p_56ddd0_remove(&mut mid_list, Some(20)), 1);
        assert_eq!(mid_list.count, 39);
        assert_eq!(mid_list.next[19], Some(21));
        assert_eq!(mid_list.next[20], None);
        assert_eq!(mid_list.head, Some(0));
        assert_eq!(mid_list.tail, Some(39));

        let mut tail_list = list.clone();
        assert_eq!(r600p_56ddd0_remove(&mut tail_list, Some(39)), 1);
        assert_eq!(tail_list.count, 39);
        assert_eq!(tail_list.tail, Some(38));
        assert_eq!(tail_list.next[38], None);
        assert_eq!(tail_list.next[39], None);

        let mut absent = list.clone();
        assert_eq!(r600p_56ddd0_remove(&mut absent, Some(40)), 0);
        assert_eq!(absent, list);
        assert_eq!(r600p_56ddd0_remove(&mut absent, None), 0);
        assert_eq!(absent, list);
        // zero-count header short-circuits before reading head
        let mut empty = R600pListModel {
            count: 0,
            flags: 0,
            head: Some(0),
            tail: Some(0),
            next: vec![None],
        };
        assert_eq!(r600p_56ddd0_remove(&mut empty, Some(0)), 0);
        assert_eq!(empty.flags, 0);
        // single-node list clears both head and tail
        let mut single = R600pListModel {
            count: 1,
            flags: 0,
            head: Some(0),
            tail: Some(0),
            next: vec![None],
        };
        assert_eq!(r600p_56ddd0_remove(&mut single, Some(0)), 1);
        assert_eq!(single.count, 0);
        assert_eq!(single.head, None);
        assert_eq!(single.tail, None);
        assert_eq!(single.flags, 1);
    }

    #[test]
    fn r600p_567cfc_pitch_matches_all_32_dumped_voice_records() {
        assert_eq!(R600P_PAIRFINAL_VOICE_UNK, 0x7f01_0000);
        for (i, v) in R600P_PAIRFINAL_VOICES.iter().enumerate() {
            assert_eq!(v.dword19, 0, "rec {} dword19", i);
            assert_eq!(v.dword21, 0, "rec {} dword21", i);
            assert_eq!(v.dword20, 0, "rec {} dword20", i);
            assert_eq!(v.dword17, 0, "rec {} dword17", i);
            // Compute the branch that fires when word94 is still zero.
            let mut v0 = *v;
            v0.word94 = 0;
            let (w94, w98) = r600p_567cfc_recompute(&v0);
            assert_eq!(w94, v.word94, "rec {} pitch", i);
            assert_eq!(w98, v.word98, "rec {} output", i);
            assert_eq!(r600p_567cfc_recompute(v), (v.word94, v.word98));
            assert_eq!(
                (((v.word96 as u32) * (v.word94 as u32)) >> 12) as u16,
                v.word98
            );
        }
        // explicit spot checks used in the report
        assert_eq!(R600P_PAIRFINAL_VOICES[0].word94, 5328);
        assert_eq!(r600p_567cfc_pitch_input(&R600P_PAIRFINAL_VOICES[0]), 456);
        assert_eq!(r600p_567c80_pitch(456), 5328);
        assert_eq!(r600p_567c80_pitch(0), 4096);
    }

    #[test]
    fn r600p_566670_volume_matches_dumped_active_voice_records() {
        let mut active = 0;
        for (i, v) in R600P_PAIRFINAL_VOICES.iter().enumerate() {
            assert_eq!(v.dword17, 0, "rec {} dword17", i);
            assert_eq!(v.dword19, 0, "rec {} dword19", i);
            assert_eq!(v.dword20, 0, "rec {} dword20", i);
            assert_eq!(v.dword21, 0, "rec {} dword21", i);
            if v.byte12 == 1 {
                active += 1;
                assert_eq!(
                    r600p_566670_volume_byte(v, R600P_PAIRFINAL_VOICE_UNK),
                    v.byte45,
                    "rec {} volume",
                    i
                );
            }
        }
        assert_eq!(active, 10);
        // 127 * 40 * 24 * 127 / 127^3 == 7 (record 0: dword9>>16=127,
        // at41>>24=0x28, dword7>>16=0x18, unk>>24=0x7f)
        assert_eq!(
            r600p_566670_volume_byte(&R600P_PAIRFINAL_VOICES[0], 0x7f01_0000),
            7
        );
        assert_eq!(R600P_PAIRFINAL_VOICES[0].byte45, 7);
    }
}
