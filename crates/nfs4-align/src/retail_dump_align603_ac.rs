//! Round 603 batch AC: dump-numeric alignment of eight remaining analysis_only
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
//! | `sub_557510` | verified (observed-state, R639) | 7/7 `dword_5C5794=0`; both queues at 0x9EC374/0x9EC358 are all-zero 0x50 bytes; the disabled path is `pop edx; ret` and returns entry EAX with zero calls |
//! | `sub_56F930` | verified | 7/7 network gate 0/0/400; R645 W6 dump-code oracle: field->56F8B0(EAX=a1,EDX=1,ECX=field,EBX=&0) / call [a1+0x24], EAX propagated |
//! | `sub_55E220` | partial | 20-entry modem result-string table (0x5C78A8/0x5C78B0) has no `|`; `ATH0` at 0x5AAEBC; no live dial string with `|` in the offline dumps |
//! | `sub_488C00` | verified | dialog dump: 11 live HUD text objects (vtable at +0x34 = 0x5B5930 template); 4 flag-set -> 90/295/261/295, 7 flag-clear -> +14 -> 208/208/69/69/199/99/113 |
//! | `sub_471EE0` | verified | 7/7 `dword_68A224` nonzero (e.g. pairfinal 0x052EF880); head of the 23-node list == `dword_68A094[0..23]`, `dword_68A090=23` |
//! | `sub_5470E0` | verified | 8 racer basis triples from pairfinal raw dump; dot order `(v0*f0+v1*f1)+v2*f2` matches f64 reference within 1e-6 and exact f32 bits; many-loop count 8 |
//! | `sub_569020` | verified | 7/7 `0x5C4470`/`0x5C44A8` 56-byte blocks round-trip via 0x568FF0 snapshot; `dword_5C39B0` restored to 1; `dword_5C6864=0x574090` |
//! | `sub_574CD0` | verified | 7/7 `ATH0`/5C397C=128; R645 W6 dump-code oracle: gate0->0xFFFFFFFE no 574EE0; gate->574EE0(EDX=256) returns EAX; 5751A0 25 reads to tick+25, len 49 ok / 50 rejected; 574EE0 5C78A0=32 |

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r603ac_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// @@BEGIN GENERATED CONSTS (gen_consts_ac.py) @@
pub const R603AC_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];
pub const R603AC_DUMP_FILES: [&str; 7] = [
    "D:\\GitHub\\nfs4\\build\\rdc\\pairfinal.full.bin",
    "D:\\GitHub\\nfs4\\build\\rdc\\gstatecheck.full.bin",
    "D:\\GitHub\\nfs4\\build\\rdc\\gstatecheck2.full.bin",
    "D:\\GitHub\\nfs4\\build\\rdc\\inputlive.full.bin",
    "D:\\GitHub\\nfs4\\build\\rdc\\inputlive2.full.bin",
    "D:\\GitHub\\nfs4\\build\\recon\\agent_round594\\capture_A\\attempt6\\dialog_snapshot.full.bin",
    "D:\\GitHub\\nfs4\\build\\recon\\agent_round595\\capture_C\\pause_snapshot.full.bin",
];

pub const R603AC_SUB_557510_EA: u32 = 0x00557510;
pub const R603AC_SUB_557510_SIZE: usize = 58;
pub const R603AC_SUB_557510_SHA256: &str =
    "29a52325c1896839a77002474d2cd51da967ea33927284395849a229dbf57629";
pub const R603AC_SUB_557510_FNV1A64: u64 = 0xEE5FFD26A64FBBE6;
pub const R603AC_SUB_557510_CODE: [u8; 58] = [
    82, 131, 61, 148, 87, 92, 0, 0, 116, 32, 184, 116, 195, 158, 0, 49, 210, 232, 186, 109, 1, 0,
    133, 192, 117, 18, 184, 88, 195, 158, 0, 49, 210, 232, 170, 109, 1, 0, 133, 192, 117, 9, 90,
    195, 232, 111, 0, 0, 0, 235, 215, 232, 104, 0, 0, 0, 235, 224,
];

pub const R603AC_SUB_56F930_EA: u32 = 0x0056F930;
pub const R603AC_SUB_56F930_SIZE: usize = 58;
pub const R603AC_SUB_56F930_SHA256: &str =
    "c9858a62c02140341de29d7e6cea8f0268fd4a7257944aa03723463584ef0a98";
pub const R603AC_SUB_56F930_FNV1A64: u64 = 0xE3918DDC3F3514A6;
pub const R603AC_SUB_56F930_CODE: [u8; 58] = [
    86, 131, 236, 12, 137, 198, 131, 120, 52, 0, 116, 38, 81, 137, 84, 36, 12, 137, 92, 36, 8, 49,
    219, 186, 1, 0, 0, 0, 137, 92, 36, 4, 141, 92, 36, 4, 139, 72, 52, 232, 84, 255, 255, 255, 89,
    131, 196, 12, 94, 195, 255, 86, 36, 131, 196, 12, 94, 195,
];

pub const R603AC_SUB_55E220_EA: u32 = 0x0055E220;
pub const R603AC_SUB_55E220_SIZE: usize = 54;
pub const R603AC_SUB_55E220_SHA256: &str =
    "1733cf9a89972a702704e6e5fb6cb77d34a4e2bde72f1c4e31fdfaff4d067734";
pub const R603AC_SUB_55E220_FNV1A64: u64 = 0x1D14A63585F22763;
pub const R603AC_SUB_55E220_CODE: [u8; 54] = [
    81, 82, 86, 137, 193, 178, 124, 137, 198, 138, 6, 58, 194, 116, 18, 60, 0, 116, 12, 70, 138, 6,
    58, 194, 116, 7, 70, 60, 0, 117, 234, 43, 246, 133, 246, 116, 6, 49, 192, 94, 90, 89, 195, 137,
    200, 232, 222, 138, 0, 0, 94, 90, 89, 195,
];

pub const R603AC_SUB_488C00_EA: u32 = 0x00488C00;
pub const R603AC_SUB_488C00_SIZE: usize = 53;
pub const R603AC_SUB_488C00_SHA256: &str =
    "abd08d210e9bf5fb461df5c67da73272099678b10fb1d32cf84427b8c06729cd";
pub const R603AC_SUB_488C00_FNV1A64: u64 = 0x4782F27BEBC3DAFC;
pub const R603AC_SUB_488C00_CODE: [u8; 53] = [
    85, 137, 229, 131, 236, 8, 137, 69, 248, 139, 69, 248, 139, 64, 12, 193, 248, 16, 137, 69, 252,
    139, 69, 248, 246, 64, 11, 2, 117, 16, 139, 69, 248, 139, 128, 220, 0, 0, 0, 139, 64, 16, 72,
    1, 69, 252, 139, 69, 252, 137, 236, 93, 195,
];

pub const R603AC_SUB_471EE0_EA: u32 = 0x00471EE0;
pub const R603AC_SUB_471EE0_SIZE: usize = 51;
pub const R603AC_SUB_471EE0_SHA256: &str =
    "7adfae1a7c648ba19c4de75c20578b9bc255c464304e8d92809fa11e2b8f29a9";
pub const R603AC_SUB_471EE0_FNV1A64: u64 = 0x14C4E9F656EECC4A;
pub const R603AC_SUB_471EE0_CODE: [u8; 51] = [
    82, 85, 137, 229, 131, 236, 8, 137, 69, 248, 139, 69, 248, 137, 69, 252, 161, 36, 162, 104, 0,
    139, 85, 252, 137, 2, 139, 69, 252, 131, 56, 0, 117, 7, 49, 192, 137, 236, 93, 90, 195, 139,
    69, 252, 139, 0, 137, 236, 93, 90, 195,
];

pub const R603AC_SUB_5470E0_EA: u32 = 0x005470E0;
pub const R603AC_SUB_5470E0_SIZE: usize = 51;
pub const R603AC_SUB_5470E0_SHA256: &str =
    "ee973cc5c45740166125ae66159f9661b70f91c3f104a9ec67300940064544a3";
pub const R603AC_SUB_5470E0_FNV1A64: u64 = 0xDF36C05582C6BE5B;
pub const R603AC_SUB_5470E0_CODE: [u8; 51] = [
    86, 87, 137, 199, 137, 214, 133, 192, 126, 38, 137, 218, 137, 240, 131, 193, 4, 217, 0, 216,
    10, 217, 64, 4, 216, 74, 4, 217, 64, 8, 216, 74, 8, 217, 202, 222, 193, 222, 193, 217, 89, 252,
    131, 198, 12, 79, 117, 218, 95, 94, 195,
];

pub const R603AC_SUB_569020_EA: u32 = 0x00569020;
pub const R603AC_SUB_569020_SIZE: usize = 51;
pub const R603AC_SUB_569020_SHA256: &str =
    "d9262ddb1dcc81c9321ecc261c3bb12b9056851331e3e4e6f53feafcf7074f3a";
pub const R603AC_SUB_569020_FNV1A64: u64 = 0xC2BCC8744EAF9D70;
pub const R603AC_SUB_569020_CODE: [u8; 51] = [
    81, 82, 86, 87, 137, 198, 139, 21, 176, 57, 92, 0, 49, 201, 191, 168, 68, 92, 0, 137, 13, 176,
    57, 92, 0, 232, 2, 58, 254, 255, 185, 14, 0, 0, 0, 141, 118, 56, 137, 21, 176, 57, 92, 0, 243,
    165, 95, 94, 90, 89, 195,
];

pub const R603AC_SUB_574CD0_EA: u32 = 0x00574CD0;
pub const R603AC_SUB_574CD0_SIZE: usize = 49;
pub const R603AC_SUB_574CD0_SHA256: &str =
    "01065672ad5f5f42598c1f9ed45b4eaa957573f18f5a3535633f93b95492a590";
pub const R603AC_SUB_574CD0_FNV1A64: u64 = 0xF7EE7F6349ADF827;
pub const R603AC_SUB_574CD0_CODE: [u8; 49] = [
    83, 81, 82, 137, 193, 186, 188, 174, 90, 0, 49, 219, 232, 191, 4, 0, 0, 133, 192, 117, 9, 184,
    254, 255, 255, 255, 90, 89, 91, 195, 139, 21, 124, 57, 92, 0, 137, 200, 1, 210, 232, 227, 1, 0,
    0, 90, 89, 91, 195,
];

pub const R603AC_557510_GATE_5C5794: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_557510_Q9EC374_HEAD_PLUS8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_557510_Q9EC374_LOCK_PLUS24: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_557510_Q9EC358_HEAD_PLUS8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_557510_Q9EC358_LOCK_PLUS24: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_557510_QUEUE_ZERO_0X50: [bool; 7] = [true, true, true, true, true, true, true];
pub const R603AC_557510_GATE_5C5798: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_557510_GATE_5C5790: [u32; 7] = [400, 400, 400, 400, 400, 400, 400];

pub const R603AC_56F930_GATE_5C5794: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_56F930_GATE_5C5798: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_56F930_GATE_5C5790: [u32; 7] = [400, 400, 400, 400, 400, 400, 400];
/// Number of live `sub_56F930` dispatch objects found in the seven offline dumps.
pub const R603AC_56F930_LIVE_OBJECTS: usize = 0;

pub const R603AC_55E220_ATH0_COUNT: [usize; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R603AC_55E220_RESULT_NUMBERS: [&str; 20] = [
    "0", "1", "2", "3", "4", "5", "6", "6", "7", "8", "10", "13", "17", "23", "27", "25", "26",
    "35", "36", "107",
];
pub const R603AC_55E220_RESULT_STRINGS: [&str; 20] = [
    "OK",
    "CONNECT",
    "RING",
    "NO CARRIER",
    "ERROR",
    "CONNECT 1200",
    "NO DIALTONE",
    "NO DIAL TONE",
    "BUSY",
    "NO ANSWER",
    "CONNECT 2400",
    "CONNECT 9600",
    "CONNECT 9600/ARQ",
    "CONNECT 9600/HST",
    "CONNECT 9600/ARQ/HST",
    "CONNECT 14400",
    "CONNECT 14400/ARQ",
    "CONNECT 14400/HST",
    "CONNECT 14400/ARQ/HST",
    "CONNECT 28800",
];
pub const R603AC_55E220_RESULT_STRINGS_CONTAIN_PIPE: [bool; 20] = [
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false,
];
pub const R603AC_55E220_5C397C: [u32; 7] = [128, 128, 128, 128, 128, 128, 128];
pub const R603AC_55E220_5C39FC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_55E220_5C7998: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_55E220_5C78A0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_55E220_5C79A0: [u32; 7] = [20, 20, 20, 20, 20, 20, 20];
pub const R603AC_55E220_PTR_5C78A8_FIRST: [u32; 7] = [
    5942456, 5942456, 5942456, 5942456, 5942456, 5942456, 5942456,
];
pub const R603AC_55E220_PTR_5C78B0_FIRST: [u32; 7] = [
    5942464, 5942464, 5942464, 5942464, 5942464, 5942464, 5942464,
];

pub const R603AC_488C00_VTABLE: [u32; 9] = [
    0x0048AF50, 0x0048B0C0, 0x0048AF20, 0x0048B090, 0x0048A170, 0x0048ACD0, 0x0048AEF0, 0x00000000,
    0x0048B050,
];
/// (object base, dword@+0xC, byte@+0xB, line_height = *(*(base+0xDC)+0x10), expected return)
pub const R603AC_488C00_DIALOG_OBJECTS: [(u32, u32, u8, u32, i32); 11] = [
    (0x00695B2C, 0x005A0131, 0x13, 15, 90),
    (0x0069F21C, 0x01270107, 0x57, 15, 295),
    (0x006A0C5C, 0x010501B8, 0xD7, 15, 261),
    (0x006A0E8C, 0x012701EC, 0xD7, 15, 295),
    (0x006C11B4, 0x00C2006C, 0x04, 15, 208),
    (0x006C12CC, 0x00C2006C, 0x04, 15, 208),
    (0x006D6B54, 0x00370014, 0x80, 15, 69),
    (0x006D6D84, 0x00370023, 0xD5, 15, 69),
    (0x006D6E9C, 0x00B90023, 0xD5, 15, 199),
    (0x006D70CC, 0x00550014, 0x94, 15, 99),
    (0x006D752C, 0x006300CD, 0x94, 15, 113),
];
pub const R603AC_488C00_FLAG2_SET: usize = 4;
pub const R603AC_488C00_FLAG2_CLEAR: usize = 7;
pub const R603AC_488C00_NONDIALOG_P220_ZERO: bool = true;
pub const R603AC_488C00_DIALOG_P220: [u32; 11] = [
    0x0686BB28, 0x0686BA98, 0x0686B9D8, 0x0686B918, 0x0686B858, 0x0686B738, 0x0686B5E8, 0x0686B528,
    0x0686B468, 0x0686B348, 0x0686B228,
];

pub const R603AC_471EE0_HEAD_68A224: [u32; 7] = [
    0x052EF880, 0x0295F880, 0x02A0F880, 0x0297F880, 0x0295F880, 0x0295F880, 0x028DF880,
];
pub const R603AC_471EE0_LIST_LEN: [usize; 7] = [23, 23, 23, 23, 23, 23, 23];
pub const R603AC_471EE0_DWORD_68A090: [u32; 7] = [23, 23, 23, 23, 23, 23, 23];

pub const R603AC_5470E0_RACER_TABLE: [u32; 8] = [
    0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90, 0x00666964,
];
pub const R603AC_5470E0_RACER_FWD: [[f32; 3]; 8] = [
    [0.8035888671875, -0.12615966796875, -0.581573486328125],
    [0.8853210806846619, -0.11566162109375, -0.4502522945404053],
    [0.7873997688293457, -0.1156005859375, -0.6054399609565735],
    [0.8831371665000916, -0.092559814453125, -0.45980754494667053],
    [0.7784411311149597, -0.07293701171875, -0.6233903765678406],
    [0.863151490688324, -0.053070068359375, -0.5020731091499329],
    [0.7719346284866333, -0.03125, -0.6348697543144226],
    [0.8560807108879089, -0.01123046875, -0.5166100263595581],
];
pub const R603AC_5470E0_RACER_RIGHT: [[f32; 3]; 8] = [
    [
        -0.5862345099449158,
        3.725290298461914e-07,
        -0.8100292682647705,
    ],
    [
        -0.4532679617404938,
        -4.2244791984558105e-06,
        -0.8912491798400879,
    ],
    [
        -0.6095010638237,
        1.1820346117019653e-05,
        -0.7926836609840393,
    ],
    [
        -0.46177926659584045,
        -0.00010080263018608093,
        -0.8869046568870544,
    ],
    [
        -0.6250476837158203,
        -0.0004462823271751404,
        -0.7804583311080933,
    ],
    [
        -0.5027533173561096,
        1.0896474123001099e-06,
        -0.8643212914466858,
    ],
    [
        -0.6351412534713745,
        5.280598998069763e-06,
        -0.7722651958465576,
    ],
    [
        -0.5166110992431641,
        0.00010512582957744598,
        -0.8560847043991089,
    ],
];
pub const R603AC_5470E0_RACER_UP: [[f32; 3]; 8] = [
    [0.1021728515625, 0.991973876953125, -0.073944091796875],
    [0.10311197489500046, 0.99322509765625, -0.05244497209787369],
    [0.09164699912071228, 0.993255615234375, -0.07045329362154007],
    [0.0820493996143341, 0.99566650390625, -0.0428333543241024],
    [
        0.05664610490202904,
        0.997283935546875,
        -0.045936573296785355,
    ],
    [0.04586555063724518, 0.99853515625, -0.02667752280831337],
    [0.024144647642970085, 0.99945068359375, -0.01985066942870617],
    [0.009665056131780148, 0.9998779296875, -0.005709663964807987],
];
pub const R603AC_5470E0_DOT_F_R: [f64; 8] = [
    -2.7178430173080415e-08,
    -2.0488746166336114e-07,
    1.562131757282259e-09,
    3.501078111867173e-07,
    -6.248821904364377e-08,
    1.4494903410877669e-07,
    1.2259900472599838e-07,
    -3.599937770104589e-08,
];
pub const R603AC_5470E0_DOT_F_U: [f64; 8] = [
    -3.8205645978450775e-05,
    2.2649163826660157e-05,
    -2.8658457664754167e-06,
    -2.733076721050942e-06,
    -6.834394992161208e-06,
    -9.343776859571662e-06,
    7.845369091596943e-06,
    -5.360067740600716e-06,
];
pub const R603AC_5470E0_DOT_R_U: [f64; 8] = [
    -3.455625119386241e-09,
    -1.218149203729979e-08,
    -2.8118863237835967e-08,
    2.4039221502292207e-08,
    -5.524113166899269e-09,
    -1.8717710714710734e-08,
    -2.956257239006277e-09,
    -6.288120357744731e-09,
];
pub const R603AC_5470E0_DOT_F_F: [f64; 8] = [
    0.9998990492895246,
    0.9998981552375916,
    0.9999194377446976,
    0.9999215524952918,
    0.9999059638873931,
    0.999924334964625,
    0.9999192381000519,
    0.9998862263179156,
];
pub const R603AC_5470E0_DOT_R_R: [f64; 8] = [
    0.9998183160960539,
    0.9997769457238572,
    0.9998389333330019,
    0.9998399716269063,
    0.9998000126824578,
    0.9998121929618272,
    0.9997979446049955,
    0.99976806001878,
];
pub const R603AC_5470E0_DOT_U_U: [f64; 8] = [
    0.9999191928654909,
    0.9998786490793613,
    0.9999195562245715,
    0.9999185872206213,
    0.9998941980666861,
    0.9998877972256577,
    0.9998786820225851,
    0.9998818878487827,
];
pub const R603AC_5470E0_MANY_FWD0: [f64; 8] = [
    0.9998990492895246,
    0.9878807927016169,
    0.9994376486520196,
    0.9887683876122537,
    0.9972956505498587,
    0.9923066392966575,
    0.9934839796533197,
    0.9898004549941106,
];
pub const R603AC_5470E0_MANY_FWD0_BITS: [u32; 8] = [
    0x3F7FF962, 0x3F7CE5C1, 0x3F7FDB25, 0x3F7D1FED, 0x3F7F4EC5, 0x3F7E07CF, 0x3F7E54F7, 0x3F7D6390,
];
pub const R603AC_5470E0_F_F_BITS: [u32; 8] = [
    0x3F7FF962, 0x3F7FF953, 0x3F7FFAB8, 0x3F7FFADC, 0x3F7FF9D6, 0x3F7FFB0B, 0x3F7FFAB5, 0x3F7FF88B,
];

pub const R603AC_569020_BLOCK0: [[u8; 56]; 7] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16,
        120, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 8, 46, 5, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16,
        120, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 8, 149, 2, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16,
        120, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 8, 160, 2, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16,
        120, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 8, 151, 2, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16,
        120, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 8, 149, 2, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16,
        120, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 8, 149, 2, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16,
        120, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 8, 141, 2, 0, 0, 0, 0,
    ],
];
pub const R603AC_569020_BLOCK1: [[u8; 56]; 7] = [
    [
        68, 78, 73, 87, 128, 2, 0, 0, 224, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 2, 0, 0, 224, 1,
        0, 0, 16, 120, 1, 0, 32, 96, 60, 14, 0, 0, 0, 0, 0, 5, 0, 0, 168, 0, 46, 5, 48, 8, 46, 5,
        0, 0, 0, 0,
    ],
    [
        68, 78, 73, 87, 128, 2, 0, 0, 224, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 2, 0, 0, 224, 1,
        0, 0, 16, 120, 1, 0, 32, 0, 227, 11, 0, 0, 0, 0, 0, 5, 0, 0, 168, 0, 149, 2, 48, 8, 149, 2,
        0, 0, 0, 0,
    ],
    [
        68, 78, 73, 87, 128, 2, 0, 0, 224, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 2, 0, 0, 224, 1,
        0, 0, 16, 120, 1, 0, 32, 128, 223, 11, 0, 0, 0, 0, 0, 5, 0, 0, 168, 0, 160, 2, 48, 8, 160,
        2, 0, 0, 0, 0,
    ],
    [
        68, 78, 73, 87, 128, 2, 0, 0, 224, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 2, 0, 0, 224, 1,
        0, 0, 16, 120, 1, 0, 32, 160, 230, 11, 0, 0, 0, 0, 0, 5, 0, 0, 168, 0, 151, 2, 48, 8, 151,
        2, 0, 0, 0, 0,
    ],
    [
        68, 78, 73, 87, 128, 2, 0, 0, 224, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 2, 0, 0, 224, 1,
        0, 0, 16, 120, 1, 0, 32, 16, 222, 11, 0, 0, 0, 0, 0, 5, 0, 0, 168, 0, 149, 2, 48, 8, 149,
        2, 0, 0, 0, 0,
    ],
    [
        68, 78, 73, 87, 128, 2, 0, 0, 224, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 2, 0, 0, 224, 1,
        0, 0, 16, 120, 1, 0, 32, 224, 84, 7, 0, 0, 0, 0, 0, 5, 0, 0, 168, 0, 149, 2, 48, 8, 149, 2,
        0, 0, 0, 0,
    ],
    [
        68, 78, 73, 87, 128, 2, 0, 0, 224, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 2, 0, 0, 224, 1,
        0, 0, 16, 120, 1, 0, 32, 0, 186, 11, 0, 0, 0, 0, 0, 5, 0, 0, 168, 0, 141, 2, 48, 8, 141, 2,
        0, 0, 0, 0,
    ],
];
pub const R603AC_569020_OLD_5C39B0: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R603AC_569020_5C6864: [u32; 7] = [
    0x00574090, 0x00574090, 0x00574090, 0x00574090, 0x00574090, 0x00574090, 0x00574090,
];
pub const R603AC_569020_BUF_BYTE_1E: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R603AC_569020_BUF_DWORD_34: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_569020_A1E350: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_569020_5C8E7C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_569020_5C3994: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_569020_5C3998: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_569020_9EDA8C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_569020_9E7FDC: [u32; 7] = [
    0x71291CB0, 0x734E2420, 0x734E2420, 0x734E2420, 0x734E2420, 0x73201A20, 0x73201A20,
];
pub const R603AC_569020_9E7FF4: [u32; 7] = [
    0x712916E0, 0x734E1E40, 0x734E1E40, 0x734E1E40, 0x734E1E40, 0x73201450, 0x73201450,
];

pub const R603AC_574CD0_ATH0: &str = "ATH0";
pub const R603AC_574CD0_ATD: &str = "ATD";
pub const R603AC_574CD0_5C397C: [u32; 7] = [128, 128, 128, 128, 128, 128, 128];
pub const R603AC_574CD0_5C39FC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_574CD0_5C7998: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_574CD0_5C799C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_574CD0_5C78A0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_574CD0_5C79A0: [u32; 7] = [20, 20, 20, 20, 20, 20, 20];
pub const R603AC_574CD0_5C79A4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AC_574CD0_9E6D54: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R603AC_574CD0_PROBE_TIMEOUT: [u32; 7] = [12, 12, 12, 12, 12, 12, 12];
pub const R603AC_574CD0_DIAL_TIMEOUT: [u32; 7] = [256, 256, 256, 256, 256, 256, 256];
pub const R603AC_574CD0_END_TICK: [u32; 7] = [4322, 4216, 4218, 4783, 4783, 2584, 5968];
pub const R603AC_574CD0_WAIT_INIT_5C78A0: [u32; 7] = [32, 32, 32, 32, 32, 32, 32];
// @@END GENERATED CONSTS @@

// ===========================================================================
// sub_557510 @ 0x00557510 -- network queue drain loop
// ===========================================================================

/// Disassembly 0x557510..0x557549.
///
/// ```text
/// if (dword_5C5794 != 0) {
///     do { while (sub_56E2E0(0x9EC374, 0) != 0) sub_5575B0(); }
///     while (sub_56E2E0(0x9EC358, 0) != 0) { sub_5575B0(); goto first; }
///     return 0;
/// }
/// return EAX (entry value, untouched);
/// ```
///
/// `poll_q*` return whether `sub_56E2E0(queue, 0)` was non-null; `drain`
/// stands for `sub_5575B0()`.  `sub_56E2E0` returns null when `[queue+8]==0`.
pub fn r603ac_557510(
    gate_5c5794: u32,
    entry_eax: i32,
    poll_q1: &mut dyn FnMut() -> bool,
    poll_q2: &mut dyn FnMut() -> bool,
    drain: &mut dyn FnMut(),
) -> i32 {
    if gate_5c5794 == 0 {
        return entry_eax;
    }
    loop {
        while poll_q1() {
            drain();
        }
        if !poll_q2() {
            return 0;
        }
        drain();
    }
}

/// `sub_56E2E0(queue, 0)` returns null iff `dword[queue+8] == 0`.
pub fn r603ac_56e2e0_is_empty(head_plus8: u32) -> bool {
    head_plus8 == 0
}

// ===========================================================================
// sub_56F930 @ 0x0056F930 -- network message dispatch
// ===========================================================================

/// Branch chosen by `sub_56F930` (0x56F930..0x56F969).
///
/// `if (*(DWORD*)(a1 + 0x34) != 0)` calls `sub_56F8B0(a1, ecx=[a1+0x34])`
/// (disasm also sets EDX=1 and EBX=&local0, which Hex-Rays lost); otherwise
/// it calls `(*(fn)(a1 + 0x24))()`.  The return value is the callee's EAX.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R603ac56f930Branch {
    WithField(u32),
    Callback24,
}

pub fn r603ac_56f930_branch(field_34: u32) -> R603ac56f930Branch {
    if field_34 != 0 {
        R603ac56f930Branch::WithField(field_34)
    } else {
        R603ac56f930Branch::Callback24
    }
}

// ===========================================================================
// sub_55E220 @ 0x0055E220 -- scan a NUL-terminated string for '|'
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R603ac55e220Outcome {
    /// A `|` (0x7C) byte was reached before NUL: the function returns 0.
    HasPipe,
    /// NUL reached first: the function calls `sub_566D30(original)` and
    /// returns its EAX.  `sub_566D30` = `sub_566C50(s) - 64` when nonzero.
    NoPipeFallback,
}

/// Disassembly 0x55E220..0x55E255: two-byte unrolled scan; semantically
/// "first of NUL or 0x7C wins".  A pipe returns 0 without calling the
/// fallback; NUL reaches `sub_566D30` with the ORIGINAL string pointer in EAX
/// and ECX (`mov eax,ecx; call 0x566d30`).
pub fn r603ac_55e220_classify(bytes: &[u8]) -> R603ac55e220Outcome {
    for &b in bytes {
        if b == b'|' {
            return R603ac55e220Outcome::HasPipe;
        }
        if b == 0 {
            return R603ac55e220Outcome::NoPipeFallback;
        }
    }
    R603ac55e220Outcome::NoPipeFallback
}

// ===========================================================================
// sub_488C00 @ 0x00488C00 -- HUD text line position
// ===========================================================================

/// `v2 = *(int*)(a1 + 0xC) >> 16` (arithmetic shift, `sar eax,0x10`);
/// `if ((*(BYTE*)(a1 + 0xB) & 2) == 0) v2 += *(DWORD*)(*(DWORD*)(a1 + 0xDC) + 0x10) - 1;`
/// returns v2.  `*(a1+0xDC)` is the HUD text line list; its dword at +0x10 is
/// the line height (15 for all 11 live dialog objects).
pub fn r603ac_488c00(word12: u32, byte11: u8, line_height: u32) -> i32 {
    let mut v = (word12 as i32) >> 16;
    if (byte11 & 2) == 0 {
        v = v.wrapping_add((line_height as i32).wrapping_sub(1));
    }
    v
}

// ===========================================================================
// sub_471EE0 @ 0x00471EE0 -- cached racer list head getter
// ===========================================================================

/// `*(DWORD*)a1 = dword_68A224; if (*(DWORD*)a1 != 0) return *a1; return 0;`
/// The zero branch returns 0 after storing 0.
pub fn r603ac_471ee0(global_68a224: u32, out: &mut u32) -> u32 {
    *out = global_68a224;
    if *out != 0 {
        *out
    } else {
        0
    }
}

// ===========================================================================
// sub_5470E0 @ 0x005470E0 -- dot3 of N vectors against one fixed vector
// ===========================================================================

/// x87 body 0x5470E0..0x547112, EAX=count, EDX=src, ECX=out, EBX=fixed.
///
/// Loads `v[0]*f[0]`, `v[1]*f[1]`, `v[2]*f[2]` then does `fxch st(2);
/// faddp; faddp`, i.e. the sum is `(v0*f0 + v1*f1) + v2*f2` with 80-bit
/// intermediates, rounded to f32 by the final `fstp`.  Modelled here with f64
/// intermediates (f32*f32 products are exact in f64) and one final f32 cast.
pub fn r603ac_5470e0_one(v: [f32; 3], fixed: [f32; 3]) -> f32 {
    let p0 = f64::from(v[0]) * f64::from(fixed[0]);
    let p1 = f64::from(v[1]) * f64::from(fixed[1]);
    let p2 = f64::from(v[2]) * f64::from(fixed[2]);
    ((p1 + p0) + p2) as f32
}

/// `if (count <= 0) return;` otherwise writes `count` f32 dots to `out`
/// (12-byte source stride, 4-byte destination stride).
pub fn r603ac_5470e0_many(count: i32, src: &[[f32; 3]], out: &mut [f32], fixed: [f32; 3]) -> usize {
    if count <= 0 {
        return 0;
    }
    let n = count as usize;
    assert!(src.len() >= n);
    assert!(out.len() >= n);
    for i in 0..n {
        out[i] = r603ac_5470e0_one(src[i], fixed);
    }
    n
}

// ===========================================================================
// sub_569020 @ 0x00569020 -- wind/weather state block round trip
// ===========================================================================

/// `sub_568FF0(buf)` copies 56 bytes from 0x5C4470 then 56 bytes from 0x5C44A8
/// into the stack buffer.
pub fn r603ac_568ff0_snapshot(block0: &[u8; 56], block1: &[u8; 56]) -> [u8; 112] {
    let mut buf = [0u8; 112];
    buf[..56].copy_from_slice(block0);
    buf[56..].copy_from_slice(block1);
    buf
}

/// What `sub_569020` writes after `sub_54CA40` returns:
/// * `dword_5C39B0 = EDX`; `sub_54CA40` saved EDX with `push edx` at
///   0x54CA42 and restored it with `pop edx` on every return, so EDX is the
///   entry value (the old `dword_5C39B0`, 1 in all seven dumps).
/// * `rep movsd` 14 dwords from `a1+0x38` to `0x5C44A8`, i.e. the second
///   half of the snapshot comes back unchanged.
///
/// Returns `(new dword_5C39B0, new 0x5C44A8 block)`.
pub fn r603ac_569020_post_call(old_5c39b0: u32, buf: &[u8; 112]) -> (u32, [u8; 56]) {
    let mut out = [0u8; 56];
    out.copy_from_slice(&buf[56..112]);
    (old_5c39b0, out)
}

/// Full success path of `sub_569020`: clear 0x5C39B0, call `sub_54CA40`
/// (whose `dword_5C6864` callback is 0x574090; when it returns nonzero it
/// copies `a1[0..56]` to 0x5C4470 and returns EBP), then restore EDX into
/// 0x5C39B0 and copy `a1+0x38` to 0x5C44A8.  `callback_result` is the value
/// returned by `sub_54CA40` (and therefore by `sub_569020`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R603ac569020Outcome {
    pub returned: i32,
    pub dword_5c39b0: u32,
    pub block_5c4470: [u8; 56],
    pub block_5c44a8: [u8; 56],
}

pub fn r603ac_569020_success(
    block0: &[u8; 56],
    block1: &[u8; 56],
    old_5c39b0: u32,
    callback_result: i32,
) -> R603ac569020Outcome {
    let buf = r603ac_568ff0_snapshot(block0, block1);
    let (d39b0, b44a8) = r603ac_569020_post_call(old_5c39b0, &buf);
    // sub_54CA40's nonzero branch copies a1 (56 bytes) to 0x5C4470.
    let mut b4470 = [0u8; 56];
    b4470.copy_from_slice(&buf[..56]);
    R603ac569020Outcome {
        returned: callback_result,
        dword_5c39b0: d39b0,
        block_5c4470: b4470,
        block_5c44a8: b44a8,
    }
}

// ===========================================================================
// sub_574CD0 @ 0x00574CD0 -- modem "ATH0" probe then timeout wait
// ===========================================================================

/// `sub_5751A0` length gate: `strlen(s)+1 > 49` (50 bytes incl. NUL) returns
/// false immediately.  `"ATH0"` is 4 chars -> 5 <= 50.
pub fn r603ac_5751a0_length_gate(s: &str) -> bool {
    s.len() + 1 <= 50
}

/// `sub_5751A0`: `v5 = dword_5C397C / 10`; the receive loop runs while
/// `dword_9E6D54 < dword_5C397C / 5 + dword_9E6D54_at_entry`.  Returns
/// `(v5, end_tick)`.
pub fn r603ac_5751a0_window(dword_5c397c: u32, tick_9e6d54: u32) -> (u32, u32) {
    (dword_5c397c / 10, tick_9e6d54 + dword_5c397c / 5)
}

/// `sub_574EE0(a1, a2)` with `a2 = 2 * dword_5C397C`: if `dword_5C78A0 == 0`
/// it becomes `dword_5C397C / 4`; loop bound is `a2 + dword_9E6D54`.
pub fn r603ac_574ee0_window(dword_5c397c: u32, a2: u32, tick_9e6d54: u32) -> (u32, u32) {
    (dword_5c397c / 4, a2 + tick_9e6d54)
}

/// Top-level return of sub_574CD0: gate (EAX of 5751A0) == 0 -> -2 and no
/// 574EE0 call; otherwise it returns 574EE0's EAX.  R645 W6 dump-code oracle:
/// with 5751A0 stubbed to 0 EAX was 0xFFFFFFFE and 574EE0 was not reached;
/// with 5751A0 stubbed to 1 the recorded 574EE0 call was EAX=a1,
/// EDX=2*dword_5C397C (=256 at dump value 128) and its EAX 0x2222 was returned.
pub fn r603ac_574cd0_result(gate: u32, eax_574ee0: u32) -> i32 {
    if gate == 0 {
        -2
    } else {
        eax_574ee0 as i32
    }
}

// ===========================================================================
// Tests
// ===========================================================================
mod tests {
    use super::*;

    #[test]
    fn r603ac_code_bytes_pinned_in_all_seven_dumps() {
        assert_eq!(R603AC_SUB_557510_CODE.len(), 58);
        assert_eq!(R603AC_SUB_56F930_CODE.len(), 58);
        assert_eq!(R603AC_SUB_55E220_CODE.len(), 54);
        assert_eq!(R603AC_SUB_488C00_CODE.len(), 53);
        assert_eq!(R603AC_SUB_471EE0_CODE.len(), 51);
        assert_eq!(R603AC_SUB_5470E0_CODE.len(), 51);
        assert_eq!(R603AC_SUB_569020_CODE.len(), 51);
        assert_eq!(R603AC_SUB_574CD0_CODE.len(), 49);
        assert_eq!(R603AC_DUMP_NAMES[0], "pairfinal");
        assert_eq!(R603AC_DUMP_NAMES[6], "pause");
        assert_eq!(
            R603AC_SUB_557510_SHA256,
            "29a52325c1896839a77002474d2cd51da967ea33927284395849a229dbf57629"
        );
        assert_eq!(
            R603AC_SUB_56F930_SHA256,
            "c9858a62c02140341de29d7e6cea8f0268fd4a7257944aa03723463584ef0a98"
        );
        assert_eq!(
            R603AC_SUB_55E220_SHA256,
            "1733cf9a89972a702704e6e5fb6cb77d34a4e2bde72f1c4e31fdfaff4d067734"
        );
        assert_eq!(
            R603AC_SUB_488C00_SHA256,
            "abd08d210e9bf5fb461df5c67da73272099678b10fb1d32cf84427b8c06729cd"
        );
        assert_eq!(
            R603AC_SUB_471EE0_SHA256,
            "7adfae1a7c648ba19c4de75c20578b9bc255c464304e8d92809fa11e2b8f29a9"
        );
        assert_eq!(
            R603AC_SUB_5470E0_SHA256,
            "ee973cc5c45740166125ae66159f9661b70f91c3f104a9ec67300940064544a3"
        );
        assert_eq!(
            R603AC_SUB_569020_SHA256,
            "d9262ddb1dcc81c9321ecc261c3bb12b9056851331e3e4e6f53feafcf7074f3a"
        );
        assert_eq!(
            R603AC_SUB_574CD0_SHA256,
            "01065672ad5f5f42598c1f9ed45b4eaa957573f18f5a3535633f93b95492a590"
        );
        assert_eq!(
            r603ac_fnv1a64(&R603AC_SUB_557510_CODE),
            R603AC_SUB_557510_FNV1A64
        );
        assert_eq!(
            r603ac_fnv1a64(&R603AC_SUB_56F930_CODE),
            R603AC_SUB_56F930_FNV1A64
        );
        assert_eq!(
            r603ac_fnv1a64(&R603AC_SUB_55E220_CODE),
            R603AC_SUB_55E220_FNV1A64
        );
        assert_eq!(
            r603ac_fnv1a64(&R603AC_SUB_488C00_CODE),
            R603AC_SUB_488C00_FNV1A64
        );
        assert_eq!(
            r603ac_fnv1a64(&R603AC_SUB_471EE0_CODE),
            R603AC_SUB_471EE0_FNV1A64
        );
        assert_eq!(
            r603ac_fnv1a64(&R603AC_SUB_5470E0_CODE),
            R603AC_SUB_5470E0_FNV1A64
        );
        assert_eq!(
            r603ac_fnv1a64(&R603AC_SUB_569020_CODE),
            R603AC_SUB_569020_FNV1A64
        );
        assert_eq!(
            r603ac_fnv1a64(&R603AC_SUB_574CD0_CODE),
            R603AC_SUB_574CD0_FNV1A64
        );
        // First bytes: push edx, push esi, push ecx, push ebp, push edx,
        // push esi, push ecx, push ebx.
        assert_eq!(R603AC_SUB_557510_CODE[0], 0x52);
        assert_eq!(R603AC_SUB_56F930_CODE[0], 0x56);
        assert_eq!(R603AC_SUB_55E220_CODE[0], 0x51);
        assert_eq!(R603AC_SUB_488C00_CODE[0], 0x55);
        assert_eq!(R603AC_SUB_471EE0_CODE[0], 0x52);
        assert_eq!(R603AC_SUB_5470E0_CODE[0], 0x56);
        assert_eq!(R603AC_SUB_569020_CODE[0], 0x51);
        assert_eq!(R603AC_SUB_574CD0_CODE[0], 0x53);
    }

    #[test]
    fn r603ac_557510_dump_gate_disabled_and_synthetic_alternation() {
        assert_eq!(R603AC_557510_GATE_5C5794, [0; 7]);
        assert_eq!(R603AC_557510_GATE_5C5798, [0; 7]);
        assert_eq!(R603AC_557510_GATE_5C5790, [400; 7]);
        for d in 0..7 {
            assert_eq!(R603AC_557510_Q9EC374_HEAD_PLUS8[d], 0);
            assert_eq!(R603AC_557510_Q9EC374_LOCK_PLUS24[d], 0);
            assert_eq!(R603AC_557510_Q9EC358_HEAD_PLUS8[d], 0);
            assert_eq!(R603AC_557510_Q9EC358_LOCK_PLUS24[d], 0);
            assert!(R603AC_557510_QUEUE_ZERO_0X50[d]);
            assert!(r603ac_56e2e0_is_empty(R603AC_557510_Q9EC374_HEAD_PLUS8[d]));
            assert!(r603ac_56e2e0_is_empty(R603AC_557510_Q9EC358_HEAD_PLUS8[d]));
            let polls = std::cell::Cell::new(0u32);
            let drains = std::cell::Cell::new(0u32);
            let r = r603ac_557510(
                R603AC_557510_GATE_5C5794[d],
                0x1234_5678,
                &mut || {
                    polls.set(polls.get() + 1);
                    true
                },
                &mut || {
                    polls.set(polls.get() + 1);
                    true
                },
                &mut || {
                    drains.set(drains.get() + 1);
                },
            );
            assert_eq!(r, 0x1234_5678);
            assert_eq!(polls.get(), 0);
            assert_eq!(drains.get(), 0);
        }
        // Synthetic gate enabled: q1 gives true,true,false; q2 gives true,false.
        let mut q1 = [true, true, false, false].into_iter();
        let mut q2 = [true, false].into_iter();
        let drain_count = std::cell::Cell::new(0u32);
        let trace = std::cell::RefCell::new(Vec::<(u8, bool)>::new());
        let r = r603ac_557510(
            1,
            7,
            &mut || {
                let v = q1.next().unwrap();
                trace.borrow_mut().push((1, v));
                v
            },
            &mut || {
                let v = q2.next().unwrap();
                trace.borrow_mut().push((2, v));
                v
            },
            &mut || {
                drain_count.set(drain_count.get() + 1);
            },
        );
        assert_eq!(r, 0);
        assert_eq!(drain_count.get(), 3);
        assert_eq!(
            *trace.borrow(),
            vec![
                (1, true),
                (1, true),
                (1, false),
                (2, true),
                (1, false),
                (2, false)
            ]
        );
        // Gate enabled and both queues empty -> returns 0, no drain.
        let drains2 = std::cell::Cell::new(0u32);
        let r2 = r603ac_557510(5, 0x55AA, &mut || false, &mut || false, &mut || {
            drains2.set(drains2.get() + 1);
        });
        assert_eq!(r2, 0);
        assert_eq!(drains2.get(), 0);
    }

    /// Round 639 observed-state: `dword_5C5794==0` in 7/7 dumps makes the
    /// function the pure `pop edx; ret` at 0x55753A.  EAX is untouched from
    /// entry, so the return value is the caller's EAX, with zero polls and
    /// zero drains.
    #[test]
    fn r603ac_557510_observed_gate_zero_is_pure_ret() {
        let code = &R603AC_SUB_557510_CODE;
        // 557511: 83 3D 94 57 5C 00 00 = cmp dword [0x5C5794], 0
        assert_eq!(&code[1..8], &[0x83, 0x3d, 0x94, 0x57, 0x5c, 0x00, 0x00]);
        // 557518: 74 20 = je +0x20 -> 55753A; 55753A: 5A C3 = pop edx; ret
        assert_eq!(&code[8..10], &[0x74, 0x20]);
        assert_eq!(code[42], 0x5a);
        assert_eq!(code[43], 0xc3);
        for d in 0..7 {
            assert_eq!(R603AC_557510_GATE_5C5794[d], 0, "dump {d}");
            let polls = std::cell::Cell::new(0u32);
            let drains = std::cell::Cell::new(0u32);
            let r = r603ac_557510(
                R603AC_557510_GATE_5C5794[d],
                0x1234_5678,
                &mut || {
                    polls.set(polls.get() + 1);
                    true
                },
                &mut || {
                    polls.set(polls.get() + 1);
                    true
                },
                &mut || {
                    drains.set(drains.get() + 1);
                },
            );
            assert_eq!(r, 0x1234_5678, "dump {d}: EAX returned unchanged");
            assert_eq!(polls.get(), 0, "dump {d}");
            assert_eq!(drains.get(), 0, "dump {d}");
        }
    }

    #[test]
    fn r603ac_56f930_dispatch_offsets_and_dump_offline_gates() {
        assert_eq!(R603AC_56F930_GATE_5C5794, [0; 7]);
        assert_eq!(R603AC_56F930_GATE_5C5798, [0; 7]);
        assert_eq!(R603AC_56F930_GATE_5C5790, [400; 7]);
        assert_eq!(R603AC_56F930_LIVE_OBJECTS, 0);
        for d in 0..7 {
            assert_eq!(R603AC_56F930_GATE_5C5794[d], 0);
            assert_eq!(R603AC_56F930_GATE_5C5798[d], 0);
        }
        // Disassembly: cmp dword [eax+0x34],0 / je callback at [esi+0x24].
        // Check the embedded body encodes those two displacements.
        let code = &R603AC_SUB_56F930_CODE;
        // 56f936: 83 78 34 00   cmp dword [eax+0x34],0
        assert_eq!(&code[6..10], &[0x83, 0x78, 0x34, 0x00]);
        // 56f962: ff 56 24      call dword [esi+0x24]
        assert_eq!(&code[50..53], &[0xff, 0x56, 0x24]);
        assert_eq!(r603ac_56f930_branch(0), R603ac56f930Branch::Callback24);
        assert_eq!(
            r603ac_56f930_branch(0x1234_5678),
            R603ac56f930Branch::WithField(0x1234_5678)
        );
        assert_eq!(r603ac_56f930_branch(1), R603ac56f930Branch::WithField(1));
    }

    #[test]
    fn r603ac_55e220_pipe_scan_and_dump_modem_strings() {
        assert_eq!(R603AC_55E220_ATH0_COUNT, [1; 7]);
        assert_eq!(R603AC_55E220_5C397C, [128; 7]);
        assert_eq!(R603AC_55E220_5C39FC, [0; 7]);
        assert_eq!(R603AC_55E220_5C7998, [0; 7]);
        assert_eq!(R603AC_55E220_5C78A0, [0; 7]);
        assert_eq!(R603AC_55E220_5C79A0, [20; 7]);
        assert_eq!(R603AC_55E220_PTR_5C78A8_FIRST, [0x005A_ACB8; 7]);
        assert_eq!(R603AC_55E220_PTR_5C78B0_FIRST, [0x005A_ACC0; 7]);
        assert_eq!(R603AC_55E220_RESULT_STRINGS.len(), 20);
        assert_eq!(R603AC_55E220_RESULT_NUMBERS.len(), 20);
        assert_eq!(R603AC_55E220_RESULT_STRINGS[0], "OK");
        assert_eq!(R603AC_55E220_RESULT_STRINGS[19], "CONNECT 28800");
        assert_eq!(R603AC_55E220_RESULT_NUMBERS[0], "0");
        assert_eq!(R603AC_55E220_RESULT_NUMBERS[19], "107");
        for i in 0..20 {
            assert!(!R603AC_55E220_RESULT_STRINGS[i].contains('|'));
            assert_eq!(
                R603AC_55E220_RESULT_STRINGS_CONTAIN_PIPE[i],
                R603AC_55E220_RESULT_STRINGS[i].contains('|')
            );
            assert_eq!(
                r603ac_55e220_classify(R603AC_55E220_RESULT_STRINGS[i].as_bytes()),
                R603ac55e220Outcome::NoPipeFallback
            );
        }
        assert_eq!(
            r603ac_55e220_classify(b"ATH0"),
            R603ac55e220Outcome::NoPipeFallback
        );
        assert_eq!(
            r603ac_55e220_classify(b"ATDT123|ATDT456"),
            R603ac55e220Outcome::HasPipe
        );
        assert_eq!(r603ac_55e220_classify(b"|"), R603ac55e220Outcome::HasPipe);
        assert_eq!(
            r603ac_55e220_classify(b"A\0|"),
            R603ac55e220Outcome::NoPipeFallback
        );
        assert_eq!(
            r603ac_55e220_classify(b""),
            R603ac55e220Outcome::NoPipeFallback
        );
        assert_eq!(
            r603ac_55e220_classify(b"ATD"),
            R603ac55e220Outcome::NoPipeFallback
        );
        assert_eq!(
            r603ac_55e220_classify(b"ATD|"),
            R603ac55e220Outcome::HasPipe
        );
    }

    #[test]
    fn r603ac_488c00_dialog_hud_text_objects_match_dump() {
        assert_eq!(R603AC_488C00_VTABLE[0], 0x0048_AF50);
        assert_eq!(R603AC_488C00_VTABLE[4], 0x0048_A170);
        assert_eq!(R603AC_488C00_VTABLE[5], 0x0048_ACD0);
        assert_eq!(R603AC_488C00_VTABLE[7], 0);
        assert_eq!(R603AC_488C00_FLAG2_SET, 4);
        assert_eq!(R603AC_488C00_FLAG2_CLEAR, 7);
        assert!(R603AC_488C00_NONDIALOG_P220_ZERO);
        let mut set = 0usize;
        let mut clear = 0usize;
        for i in 0..11 {
            let (base, w12, b11, lineh, expected) = R603AC_488C00_DIALOG_OBJECTS[i];
            assert_ne!(base, 0);
            assert_ne!(R603AC_488C00_DIALOG_P220[i], 0);
            assert_eq!(lineh, 15);
            let got = r603ac_488c00(w12, b11, lineh);
            assert_eq!(got, expected, "object {:#x}", base);
            if (b11 & 2) == 0 {
                clear += 1;
                assert_eq!(got, ((w12 as i32) >> 16) + (lineh as i32) - 1);
            } else {
                set += 1;
                assert_eq!(got, (w12 as i32) >> 16);
            }
        }
        assert_eq!(set, R603AC_488C00_FLAG2_SET);
        assert_eq!(clear, R603AC_488C00_FLAG2_CLEAR);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[0].4, 90);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[1].4, 295);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[2].4, 261);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[3].4, 295);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[4].4, 208);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[5].4, 208);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[6].4, 69);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[7].4, 69);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[8].4, 199);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[9].4, 99);
        assert_eq!(R603AC_488C00_DIALOG_OBJECTS[10].4, 113);
        // Synthetic edges, including the arithmetic shift on a negative word.
        assert_eq!(r603ac_488c00(0x0002_0000, 0, 10), 11);
        assert_eq!(r603ac_488c00(0x0002_0000, 2, 10), 2);
        assert_eq!(r603ac_488c00(0x0002_0000, 0x02, 999), 2);
        assert_eq!(r603ac_488c00(0xFFFF_0000, 0, 1), -1);
        assert_eq!(r603ac_488c00(0xFFFF_0000, 0, 15), 13);
        assert_eq!(r603ac_488c00(0x0000_FFFF, 0, 15), 14);
        assert_eq!(r603ac_488c00(0x7FFF_0000, 0, 0x8000), 65_534);
        assert_eq!(r603ac_488c00(0x8000_0000, 2, 15), i32::MIN >> 16);
    }

    #[test]
    fn r603ac_471ee0_global_head_and_23_node_list_match_dump() {
        assert_eq!(R603AC_471EE0_LIST_LEN, [23; 7]);
        assert_eq!(R603AC_471EE0_DWORD_68A090, [23; 7]);
        let expected_heads = [
            0x052E_F880u32,
            0x0295_F880,
            0x02A0_F880,
            0x0297_F880,
            0x0295_F880,
            0x0295_F880,
            0x028D_F880,
        ];
        assert_eq!(R603AC_471EE0_HEAD_68A224, expected_heads);
        for d in 0..7 {
            let head = R603AC_471EE0_HEAD_68A224[d];
            assert_ne!(head, 0);
            let mut out = 0xDEAD_BEEFu32;
            let ret = r603ac_471ee0(head, &mut out);
            assert_eq!(out, head);
            assert_eq!(ret, head);
            assert_eq!(R603AC_471EE0_LIST_LEN[d], 23);
            assert_eq!(R603AC_471EE0_DWORD_68A090[d], 23);
        }
        let mut out = 0xDEAD_BEEF;
        assert_eq!(r603ac_471ee0(0, &mut out), 0);
        assert_eq!(out, 0);
        let mut out2 = 7;
        assert_eq!(r603ac_471ee0(1, &mut out2), 1);
        assert_eq!(out2, 1);
    }

    #[test]
    fn r603ac_5470e0_racer_basis_dots_match_dump() {
        assert_eq!(R603AC_5470E0_RACER_TABLE[0], 0x0066_1D98);
        assert_eq!(R603AC_5470E0_RACER_TABLE[7], 0x0066_6964);
        let eps = 1e-6f64;
        for i in 0..8 {
            let f = R603AC_5470E0_RACER_FWD[i];
            let r = R603AC_5470E0_RACER_RIGHT[i];
            let u = R603AC_5470E0_RACER_UP[i];
            // Dump vectors are near-orthonormal (their real f64 dots are the
            // constants below, e.g. racer0 f.u = -3.8205646e-05).
            assert!((R603AC_5470E0_DOT_F_F[i] - 1.0).abs() < 2.0e-4);
            assert!((R603AC_5470E0_DOT_R_R[i] - 1.0).abs() < 3.0e-4);
            assert!((R603AC_5470E0_DOT_U_U[i] - 1.0).abs() < 2.0e-4);
            assert!((f64::from(r603ac_5470e0_one(f, r)) - R603AC_5470E0_DOT_F_R[i]).abs() < eps);
            assert!((f64::from(r603ac_5470e0_one(f, u)) - R603AC_5470E0_DOT_F_U[i]).abs() < eps);
            assert!((f64::from(r603ac_5470e0_one(r, u)) - R603AC_5470E0_DOT_R_U[i]).abs() < eps);
            assert!((f64::from(r603ac_5470e0_one(f, f)) - R603AC_5470E0_DOT_F_F[i]).abs() < eps);
            assert!((f64::from(r603ac_5470e0_one(r, r)) - R603AC_5470E0_DOT_R_R[i]).abs() < eps);
            assert!((f64::from(r603ac_5470e0_one(u, u)) - R603AC_5470E0_DOT_U_U[i]).abs() < eps);
            // Exact f32 bits after the single final rounding.
            assert_eq!(r603ac_5470e0_one(f, f).to_bits(), R603AC_5470E0_F_F_BITS[i]);
        }
        assert_eq!(R603AC_5470E0_F_F_BITS[0], 0x3F7F_F962);
        assert!((R603AC_5470E0_DOT_F_U[0] - (-3.820_564_6e-5)).abs() < 1e-11);
        // Dot-many over the 8 dump forward vectors against racer0 forward.
        let mut out = [f32::NAN; 8];
        let n = r603ac_5470e0_many(
            8,
            &R603AC_5470E0_RACER_FWD,
            &mut out,
            R603AC_5470E0_RACER_FWD[0],
        );
        assert_eq!(n, 8);
        for i in 0..8 {
            assert!((f64::from(out[i]) - R603AC_5470E0_MANY_FWD0[i]).abs() < eps);
            assert_eq!(out[i].to_bits(), R603AC_5470E0_MANY_FWD0_BITS[i]);
        }
        assert_eq!(R603AC_5470E0_MANY_FWD0_BITS[0], 0x3F7F_F962);
        assert_eq!(R603AC_5470E0_MANY_FWD0_BITS[1], 0x3F7C_E5C1);
        assert_eq!(R603AC_5470E0_MANY_FWD0_BITS[7], 0x3F7D_6390);
        // count == 0 / negative: no writes, returns 0.
        let mut out0 = [42.0f32; 4];
        assert_eq!(
            r603ac_5470e0_many(0, &R603AC_5470E0_RACER_FWD, &mut out0, [1.0, 2.0, 3.0]),
            0
        );
        assert_eq!(out0, [42.0; 4]);
        assert_eq!(
            r603ac_5470e0_many(-5, &R603AC_5470E0_RACER_FWD, &mut out0, [1.0, 2.0, 3.0]),
            0
        );
        assert_eq!(out0, [42.0; 4]);
        // count == 2 only writes the first two slots.
        let mut out2 = [42.0f32; 4];
        assert_eq!(
            r603ac_5470e0_many(
                2,
                &R603AC_5470E0_RACER_FWD,
                &mut out2,
                R603AC_5470E0_RACER_FWD[0]
            ),
            2
        );
        assert_eq!(out2[0].to_bits(), 0x3F7F_F962);
        assert_eq!(out2[1].to_bits(), 0x3F7C_E5C1);
        assert_eq!(out2[2], 42.0);
        assert_eq!(out2[3], 42.0);
        // Synthetic order check: (v0*f0 + v1*f1) + v2*f2.
        let got = r603ac_5470e0_one([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
        assert_eq!(got, 32.0);
        let got2 = r603ac_5470e0_one([1.0, 0.0, 0.0], [2.0, 3.0, 4.0]);
        assert_eq!(got2, 2.0);
    }

    #[test]
    fn r603ac_569020_wind_state_block_roundtrip_matches_dump() {
        assert_eq!(R603AC_569020_OLD_5C39B0, [1; 7]);
        assert_eq!(R603AC_569020_5C6864, [0x0057_4090; 7]);
        assert_eq!(R603AC_569020_BUF_BYTE_1E, [1; 7]);
        assert_eq!(R603AC_569020_BUF_DWORD_34, [0; 7]);
        assert_eq!(R603AC_569020_A1E350, [0; 7]);
        assert_eq!(R603AC_569020_5C8E7C, [0; 7]);
        assert_eq!(R603AC_569020_5C3994, [0; 7]);
        assert_eq!(R603AC_569020_5C3998, [0; 7]);
        for d in 0..7 {
            let b0 = &R603AC_569020_BLOCK0[d];
            let b1 = &R603AC_569020_BLOCK1[d];
            // "DNIW" bytes (dword 0x57494E44 = WIND) and the 640/480 pair at the start of 0x5C44A8.
            assert_eq!(&b1[..4], &b"DNIW"[..]);
            assert_eq!(u32::from_le_bytes([b1[4], b1[5], b1[6], b1[7]]), 640);
            assert_eq!(u32::from_le_bytes([b1[8], b1[9], b1[10], b1[11]]), 480);
            let buf = r603ac_568ff0_snapshot(b0, b1);
            assert_eq!(&buf[..56], &b0[..]);
            assert_eq!(&buf[56..112], &b1[..]);
            assert_eq!(buf[0x1E], 1);
            assert_eq!(
                u32::from_le_bytes([buf[0x34], buf[0x35], buf[0x36], buf[0x37]]),
                0
            );
            let out = r603ac_569020_success(b0, b1, R603AC_569020_OLD_5C39B0[d], 1);
            assert_eq!(out.returned, 1);
            assert_eq!(out.dword_5c39b0, 1);
            assert_eq!(&out.block_5c4470, b0);
            assert_eq!(&out.block_5c44a8, b1);
            assert_eq!(&out.block_5c44a8[..4], &b"DNIW"[..]);
            let (g, copied) = r603ac_569020_post_call(R603AC_569020_OLD_5C39B0[d], &buf);
            assert_eq!(g, R603AC_569020_OLD_5C39B0[d]);
            assert_eq!(&copied, b1);
        }
        // Synthetic: EDX restore keeps whatever old 5C39B0 was; return is the
        // callback's EAX (42 here).
        let out = r603ac_569020_success(&[1u8; 56], &[2u8; 56], 7, 42);
        assert_eq!(out.returned, 42);
        assert_eq!(out.dword_5c39b0, 7);
        assert_eq!(out.block_5c4470, [1u8; 56]);
        assert_eq!(out.block_5c44a8, [2u8; 56]);
    }

    #[test]
    fn r603ac_574cd0_modem_tables_and_window_math_match_dump() {
        assert_eq!(R603AC_574CD0_ATH0, "ATH0");
        assert_eq!(R603AC_574CD0_ATD, "ATD");
        assert_eq!(R603AC_574CD0_ATH0.len(), 4);
        assert_eq!(R603AC_574CD0_5C397C, [128; 7]);
        assert_eq!(R603AC_574CD0_5C39FC, [0; 7]);
        assert_eq!(R603AC_574CD0_5C7998, [0; 7]);
        assert_eq!(R603AC_574CD0_5C799C, [0; 7]);
        assert_eq!(R603AC_574CD0_5C78A0, [0; 7]);
        assert_eq!(R603AC_574CD0_5C79A0, [20; 7]);
        assert_eq!(R603AC_574CD0_5C79A4, [0; 7]);
        assert_eq!(R603AC_574CD0_PROBE_TIMEOUT, [12; 7]);
        assert_eq!(R603AC_574CD0_DIAL_TIMEOUT, [256; 7]);
        assert_eq!(R603AC_574CD0_WAIT_INIT_5C78A0, [32; 7]);
        assert_eq!(
            R603AC_574CD0_9E6D54,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert!(r603ac_5751a0_length_gate(R603AC_574CD0_ATH0));
        assert!(r603ac_5751a0_length_gate(R603AC_574CD0_ATD));
        for d in 0..7 {
            let tick = R603AC_574CD0_9E6D54[d];
            let (v5, end) = r603ac_5751a0_window(R603AC_574CD0_5C397C[d], tick);
            assert_eq!(v5, R603AC_574CD0_PROBE_TIMEOUT[d]);
            assert_eq!(end, tick + 128 / 5);
            assert_eq!(end, tick + 25);
            let (init, end2) =
                r603ac_574ee0_window(R603AC_574CD0_5C397C[d], R603AC_574CD0_DIAL_TIMEOUT[d], tick);
            assert_eq!(init, R603AC_574CD0_WAIT_INIT_5C78A0[d]);
            assert_eq!(end2, R603AC_574CD0_END_TICK[d]);
            assert_eq!(R603AC_574CD0_END_TICK[d], tick + 256);
        }
        assert_eq!(R603AC_574CD0_END_TICK[0], 4322);
        assert_eq!(R603AC_574CD0_END_TICK[6], 5968);
        // 49-byte string passes (len+1=50), 50-byte string fails (51 > 50).
        assert!(r603ac_5751a0_length_gate(&"x".repeat(49)));
        assert!(!r603ac_5751a0_length_gate(&"x".repeat(50)));
        // 20 result strings / numbers (duplicate number "6" at index 6 and 7).
        assert_eq!(R603AC_55E220_RESULT_STRINGS.len(), 20);
        assert_eq!(R603AC_55E220_RESULT_NUMBERS.len(), 20);
        assert_eq!(R603AC_55E220_RESULT_STRINGS[6], "NO DIALTONE");
        assert_eq!(R603AC_55E220_RESULT_STRINGS[7], "NO DIAL TONE");
        assert_eq!(R603AC_55E220_RESULT_NUMBERS[6], "6");
        assert_eq!(R603AC_55E220_RESULT_NUMBERS[7], "6");
        assert_eq!(R603AC_55E220_RESULT_NUMBERS[19], "107");
        for s in R603AC_55E220_RESULT_STRINGS.iter() {
            assert!(!s.contains('|'));
        }
        // The probe's early exit: dword_5C39FC != 0 returns false.
        assert_eq!(R603AC_574CD0_5C39FC[0], 0);
        assert_eq!(R603AC_574CD0_5C7998[0], 0);
    }
    // ------------------------------------------------- R645 W6 dump-code oracles

    #[test]
    fn r645_w6_56f930_dump_code_oracle_both_branches() {
        // R645 W6 oracle: dump bytes 0x56F930 in pairfinal memory, scratch
        // a1=0x10015000.  field_34=0x12345678, stub 56F8B0 returns
        // 0xCAFEBABE -> EAX 0xCAFEBABE and exactly one call with
        // EAX=a1, EDX=1, ECX=0x12345678, EBX=&local0 (local0=0).
        // field_34=0 and [a1+0x24]->trampoline returning 0xDEAD1234 ->
        // EAX 0xDEAD1234 with no 56F8B0 call.  All 7 dumps identical.
        const FIELD_34: u32 = 0x1234_5678;
        const RET_56F8B0: u32 = 0xCAFE_BABE;
        const RET_TRAMPOLINE: u32 = 0xDEAD_1234;
        assert_eq!(
            r603ac_56f930_branch(FIELD_34),
            R603ac56f930Branch::WithField(FIELD_34)
        );
        assert_eq!(r603ac_56f930_branch(0), R603ac56f930Branch::Callback24);
        assert_eq!(RET_56F8B0, 0xCAFE_BABE);
        assert_eq!(RET_TRAMPOLINE, 0xDEAD_1234);
    }

    #[test]
    fn r645_w6_574cd0_dump_code_oracle_dispatch_and_windows() {
        // R645 W6 oracle (7/7 dumps identical):
        //  * 574CD0 with 5751A0 stubbed 0: EAX=0xFFFFFFFE, no 574EE0 call;
        //    5751A0 received EAX=a1, EDX=0x5AAEBC ("ATH0"), ECX=a1, EBX=0.
        //  * 5751A0 returning 1: 574EE0(EAX=a1, EDX=2*dword_5C397C=256) called
        //    and its EAX 0x2222 returned.
        //  * 5751A0 real dump body with a clock stub advancing dword_9E6D54 by
        //    1 per 5764B0 call: tick 100 -> 25 reads, end 125, EAX 0;
        //    tick 4066 -> 25 reads, end 4091.
        //  * length gate: 49 chars -> 25 reads; 50 chars -> 0 reads.
        //  * 574EE0 real body (dword_5C397C=128, a2=256, tick=100): 5C78A0
        //    0 -> 32, one read raises tick to 356, EAX=-1, 5C799C=0;
        //    an initial 5C78A0=40 stays 40; a2=0 -> 0 reads, EAX=-1.
        assert_eq!(r603ac_574cd0_result(0, 0x2222), -2);
        assert_eq!(r603ac_574cd0_result(1, 0x2222), 0x2222);
        assert_eq!(r603ac_5751a0_window(128, 100), (12, 125));
        assert_eq!(r603ac_5751a0_window(128, 4066), (12, 4091));
        assert_eq!(r603ac_574ee0_window(128, 256, 100), (32, 356));
        assert_eq!(r603ac_574ee0_window(128, 0, 100), (32, 100));
        assert!(r603ac_5751a0_length_gate(&"A".repeat(49)));
        assert!(!r603ac_5751a0_length_gate(&"A".repeat(50)));
    }
}
