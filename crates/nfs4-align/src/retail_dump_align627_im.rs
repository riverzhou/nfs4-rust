//! Round 627 Batch IM -- dump-numeric alignment of 26 functions (217..238 B).
//!
//! Evidence is limited to the decompiled bodies, the disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). Every one of the 26 code ranges is byte-identical in
//! 7/7 dumps (total 5958 bytes). All targets have `callers=0`, so the models
//! below are driven by the dumped globals/tables/immediates and by synthetic
//! inputs; external callees are represented by closures.
//!
//! Groups:
//! * 217 B: `4E6A70` (cell-row dispatch), `57B86B` (16.16 fixed-point resampler).
//! * 218 B: `463570` (init: callback slots + three flag objects + "O00" object).
//! * 219 B: `571730` (vtable task loop with 20-dword table).
//! * 221 B: `4717C0` (70-entry table == 6 branch vs camera resets).
//! * 222 B: `5056C0` (sprintf "River, " + two cached transitions).
//! * 224 B: `463E50` (mode 1/3 check using 5B7614), `587A54` (stream refill).
//! * 225 B: `4EC520` (in-place 4-dword record filter, limit -> 4095).
//! * 226 B: `4863F0` (UI object lookup and handler install).
//! * 228 B: `54B4F4` (counter-gated audio conversion).
//! * 230 B: `47FB20` (copy 64 B per row, 8-bit enable mask).
//! * 231 B: `54D850` (2053 magic, fallback hook), `5514D0` (mode bit + queue),
//!   `587C50` (stream refill with refill callback).
//! * 232 B: `513E80` (string copy + mode 1/3).
//! * 233 B: `57A96C` (16.16 sample interpolation with pending word).
//! * 235 B: `446200` (x87 clamp + 2-lane lerp, counter limit 64).
//! * 236 B: `465B90` (4-state switch via dumped jump table), `4E0890`/`4E0F40`/
//!   `4E1250` (19-dword command table fill).
//! * 237 B: `487720` (20 x 276 B records, 2394+n words), `5158D0` ("lobbylist").
//! * 238 B: `429910` (0x15F9/0x2710 squared-distance clamp), `446870`
//!   (x87 clamp + 2-lane lerp, counter limit 128).

#![allow(dead_code)]

pub const R627IM_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R627IM_NAMES: [&str; 26] = [
    "sub_4E6A70",
    "sub_57B86B",
    "sub_463570",
    "sub_571730",
    "sub_4717C0",
    "sub_5056C0",
    "sub_463E50",
    "sub_587A54",
    "sub_4EC520",
    "sub_4863F0",
    "sub_54B4F4",
    "sub_47FB20",
    "sub_54D850",
    "sub_5514D0",
    "sub_587C50",
    "sub_513E80",
    "sub_57A96C",
    "sub_446200",
    "sub_465B90",
    "sub_4E0890",
    "sub_4E0F40",
    "sub_4E1250",
    "sub_487720",
    "sub_5158D0",
    "sub_429910",
    "sub_446870",
];

pub const R627IM_EAS: [u32; 26] = [
    0x004E6A70, 0x0057B86B, 0x00463570, 0x00571730, 0x004717C0, 0x005056C0, 0x00463E50, 0x00587A54,
    0x004EC520, 0x004863F0, 0x0054B4F4, 0x0047FB20, 0x0054D850, 0x005514D0, 0x00587C50, 0x00513E80,
    0x0057A96C, 0x00446200, 0x00465B90, 0x004E0890, 0x004E0F40, 0x004E1250, 0x00487720, 0x005158D0,
    0x00429910, 0x00446870,
];

pub const R627IM_SIZES: [u16; 26] = [
    217, 217, 218, 219, 221, 222, 224, 224, 225, 226, 228, 230, 231, 231, 231, 232, 233, 235, 236,
    236, 236, 236, 237, 237, 238, 238,
];

pub const R627IM_CODE_SHA256: [&str; 26] = [
    "c21c3f00c44580a971fb47400a8e6952b8397fcc1e02dd6ee6ed158b108d3ab8",
    "908b0b2cc3a57a2f7dbe38847998afd4f4e139e854cbe86624147c63e41bf695",
    "cb7a662ca13109f47dffd8da245be381564b24c4234ed88421a3e9088016725f",
    "f468fabf502db1ebeca99fa91576cdb8c55caf18d3a9236ee52999f9a9e53de3",
    "e8b13315368d0d07b31a8684717c31a3971ff0efdcc022092081273d98c6b569",
    "354d4bf995a8c1194cce05ef89ae0fcc41b8497b175e06ce1dbbd8c1474c4ecf",
    "f5adb1088ba98d710d4d35de59ba47bdd423a8c1f04b6e0c14c6e4da10530783",
    "ee7620e22e0a3eeccf37afce3d3c8f137895cf38deb26411791e56a18db3a6c0",
    "140c0c1b26281335003d59b71a89c290ea2a140fe2c28494e252596454f975cb",
    "4df6556bb2c117b7d987ea957f22f11f487fb45456e42da58eac21fe1e1457b6",
    "f27a15dfbfe0ba0273d82cf1961a539face3762a5b1e4dfd57fc87ca849eb4ff",
    "49ad51888754b376d6f32901e274bbd3209f66afa06b6ac099c48243c45f8ab5",
    "d57c6ae4f1fb09e6d0e7646726c46f46d2385758cd0dc1c022cc4f093ce5ba5f",
    "51204b88c63a3dd7b0170246db227037fa94029d0cb757413a11385c9117e012",
    "629ece4ea58f48b2709723bc119859f6ab51d9e1a430bb37f7c7a171636e3a5a",
    "3111cbba3dfb5a15d13dd3520a8129abf2687741bc521e343026047652355e48",
    "7bacd7995685fea5f72cdd933b224aa5afa8e1654e8e8b19f9d24291f15dcee9",
    "d7bb44b3daeff5a9743eacc84dbc5b886c968eb88cf35f298b65cd0dd8af66e7",
    "ad4207bd712bd79b33e6881a7f81349f406f3ff6c335e3f8e541a998b581c7e5",
    "3535ce2de1c5b9e91341df06dc761fad624029e8902159edb2f90b088e941cf4",
    "9424c1e11e5ab87ce4430110273fb6547f6a1fadda7c7c309377a2f021afb138",
    "9536c9206e3e2700b0f0594222f9f486ea1725d8934e7176214f9c32080add90",
    "faefa6c2ca6798b58f28a690c402070f46e9d0e098375579d9bbc782e503d0f0",
    "31fc929d810c054dc928740330f4ba825c0a88e3a3d22e2c3baaf59a85112538",
    "f15eda545f6f3fc318cd56e60f45eea1af2cfa4fd2e04fe02c6576ab4b13fa94",
    "e2415b3351b94877595bf8eec0affffe8d7c74adad9d61d9be5fc5def133a173",
];

pub const R627IM_CODE_FNV64: [u64; 26] = [
    0xDD97_DF70_56CC_3791,
    0xC05C_7AD1_A4F1_60DC,
    0x3710_089C_4B09_AC7B,
    0xC9A8_632B_C95E_1E45,
    0xBF0A_D454_A402_B5FD,
    0x2107_4C7D_A7D2_5DF7,
    0xAF6B_2AB9_42BA_B981,
    0x0DC9_1044_3904_FE03,
    0x1BD3_CBA7_FF87_8FCB,
    0x2023_4BA9_5A3F_86DD,
    0x5674_F226_57CB_FBF5,
    0xF788_698D_964F_3C77,
    0x01F0_6C5B_F489_5F62,
    0x33B1_8BE3_E7D8_8EFE,
    0x9019_0793_36BE_7343,
    0xBDA7_AC2C_FC01_B1AD,
    0xF8BB_C74C_10C5_E4C1,
    0x4F06_F50C_8DE6_5E8D,
    0x2EF4_6085_A8FE_CC7D,
    0x56E1_6A5C_44FD_F963,
    0xFEF3_AD9B_A5BE_5DA5,
    0xFBA9_911F_0ED1_9DBB,
    0xA426_F6C0_44EB_9E48,
    0x77D9_72D2_8A8B_2752,
    0xCC9A_F37D_A5E0_210D,
    0x8ED3_B7D4_EF4C_E8E3,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R627IM_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// Shared dumped tables (order = R627IM_DUMPS).
// ---------------------------------------------------------------------------

/// `flt_593055` = 0.015625f32 (2^-6) and `flt_593059` = 0.03125f32 (2^-5).
pub const R627IM_593055_BITS: u32 = 0x3C80_0000;
pub const R627IM_593059_BITS: u32 = 0x3D00_0000;

/// 4-entry lane weights at 0x5B0508: 1.5, 0.3, 1.45, 1.45.
pub const R627IM_5B0508_BITS: [u32; 4] = [0x3FC0_0000, 0x3E99_999A, 0x3FB9_999A, 0x3FB9_999A];
/// 4-entry lane weights at 0x5B0518: 0.25, 0.125, 0.175, -1.0.
pub const R627IM_5B0518_BITS: [u32; 4] = [0x3E80_0000, 0x3E00_0000, 0x3E33_3333, 0xBF80_0000];

/// 0x660EF0 first dword: 1 in five captures, 0 in dialog (idx 5), 2 in pause (idx 6).
pub const R627IM_660EF0_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 2];
/// 0x729284: 1 in six captures, 0 in dialog.
pub const R627IM_729284_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// 0x7C4BEC = 0 in all seven captures.
pub const R627IM_7C4BEC_DUMP: [u32; 7] = [0; 7];
/// 0x7C4BE4 = 0 in all seven captures.
pub const R627IM_7C4BE4_DUMP: [u32; 7] = [0; 7];
/// 0x5B06B0 = 11 in all seven captures.
pub const R627IM_5B06B0_DUMP: [u32; 7] = [11; 7];
/// 0x7C4CE0 = 1 in all seven captures.
pub const R627IM_7C4CE0_DUMP: [u32; 7] = [1; 7];
/// 0x7C4CDC = 0 in all seven captures.
pub const R627IM_7C4CDC_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_4E6A70 @ 0x004E6A70: cell-row dispatch through the struct at 81B008.
// ---------------------------------------------------------------------------
pub const R627IM_4E6A70_PTR: u32 = 0x0081_B008;
pub const R627IM_4E6A70_PTR_DUMP: [u32; 7] = [0; 7];
pub const R627IM_4E6A70_OFF_COUNT: u32 = 0x8E;
pub const R627IM_4E6A70_OFF_SPAN: u32 = 0x8C;
pub const R627IM_4E6A70_OFF_FIRST: u32 = 0x94;
pub const R627IM_4E6A70_OFF_CB: u32 = 0xA4;
pub const R627IM_4E6A70_OFF_BASE: u32 = 0x0A;
pub const R627IM_4E6A70_OFF_BIAS: u32 = 0x0C;
pub const R627IM_4E6A70_OFF_ROWS: u32 = 0x84;
pub const R627IM_4E6A70_SHIFT: u32 = 16;
pub const R627IM_4E6A70_ROW_STRIDE: i32 = 16;
pub const R627IM_4E6A70_BIAS: i32 = 3;

#[derive(Clone)]
struct Fx4e6a70 {
    f_8c: i32,
    f_8e: i32,
    f_94: i32,
    f_a: i32,
    f_c: i32,
    rows: [u8; 256],
}

fn model_4e6a70(a2: i32, p: &Fx4e6a70, cb: &mut dyn FnMut(i32, i32, i32, i32, i32) -> i32) -> i32 {
    let v2 = p.f_94 >> 16;
    if v2 <= a2 {
        if a2 - v2 >= (p.f_8c >> 16) {
            return 0;
        }
        let mut v6 = p.f_a >> 16;
        let mut v7 = 16 * (a2 - v2) + (p.f_c >> 16) + 3;
        let n = p.f_8e >> 16;
        for i in 0..n {
            let r = cb(i, a2, v6, v7, 0);
            if r == 0 {
                return 0;
            }
            v6 += p.rows[0x84 + i as usize] as i32;
        }
    }
    1
}

// ---------------------------------------------------------------------------
// sub_57B86B @ 0x0057B86B: 16.16 fixed-point resampler over 8-byte pairs.
// ---------------------------------------------------------------------------
pub const R627IM_57B86B_5C7B20_DUMP: [u32; 7] = [0; 7];
pub const R627IM_57B86B_5C7B24_DUMP: [u32; 7] = [0; 7];
pub const R627IM_57B86B_5C7B28_DUMP: [u32; 7] = [0; 7];
pub const R627IM_57B86B_FAST_STEP: u32 = 0x0001_0000;
pub const R627IM_57B86B_FRAC_BITS: u32 = 16;
pub const R627IM_57B86B_BLOCK_SHIFT: u32 = 3;

#[derive(Clone)]
struct Fx57b86b {
    pos: u32,
    step: u32,
    g24: u32,
    g28: u32,
    active: u32,
    saved: u64,
}

fn model_57b86b(
    f: &mut Fx57b86b,
    a2: u32,
    a3: u32,
    a4: &mut u32,
    out: &mut Vec<u64>,
    read: &dyn Fn(u32) -> u64,
) {
    if f.step == 0x1_0000 {
        *a4 = a3;
        return;
    }
    let mut acc: u64 = f.pos.wrapping_shl(16) as u64;
    let step64: u64 = (f.step as u64) << 16;
    let mut idx: u64 = 0;
    let end = a2 as u64;
    if f.active == 1 {
        loop {
            out.push((f.g24 as u64) | ((f.g28 as u64) << 32));
            acc = acc.wrapping_add(step64);
            idx = acc >> 32;
            if idx != 0 {
                break;
            }
        }
    }
    while (out.len() as u64) < end {
        let pair = read(idx as u32);
        out.push(pair);
        acc = acc.wrapping_add(step64);
        idx = acc >> 32;
    }
    f.pos = (acc as u32) >> 16;
    if (f.step >> 16) < f.step {
        f.active = 1;
        f.saved = *out.last().unwrap();
    } else {
        f.active = 0;
    }
}

// ---------------------------------------------------------------------------
// sub_463570 @ 0x00463570: init callback slots, flag three objects, "O00" object.
// ---------------------------------------------------------------------------
pub const R627IM_463570_676170_DUMP: [u32; 7] = [0; 7];
pub const R627IM_463570_676174_DUMP: [u32; 7] = [0; 7];
pub const R627IM_463570_5B2414_DUMP: [u32; 7] = [0x0069_EFEC; 7];
pub const R627IM_463570_5B2270_DUMP: [u32; 7] = [0x0069_F21C; 7];
pub const R627IM_463570_5B228C_DUMP: [u32; 7] = [0x006A_0C5C; 7];
pub const R627IM_463570_5B22C4_DUMP: [u32; 7] = [0x006A_0E8C; 7];
pub const R627IM_463570_5B2484_DUMP: [u32; 7] = [6; 7];
pub const R627IM_463570_OBJ_54_DUMP: [u32; 7] = [0x0047_6420; 7];
pub const R627IM_463570_OBJ_44_DUMP: [u32; 7] = [0x0047_6390; 7];
pub const R627IM_463570_OBJ_48_DUMP: [u32; 7] = [0x0047_63C0; 7];
pub const R627IM_463570_OBJ_4C_DUMP: [u32; 7] = [0x0047_6400; 7];
pub const R627IM_463570_FLAG_BYTE_DUMP: [u8; 7] = [1; 7];
pub const R627IM_463570_CB_54: u32 = 0x0046_37A0;
pub const R627IM_463570_CB_44: u32 = 0x0046_3B80;
pub const R627IM_463570_CB_48: u32 = 0x0046_3BB0;
pub const R627IM_463570_CB_4C: u32 = 0x0046_3C10;
pub const R627IM_463570_CB_10C: u32 = 0x0046_3530;
pub const R627IM_463570_NAME: u32 = 0x0059_3C5D;

#[derive(Clone)]
struct Fx463570 {
    g676170: u32,
    g676174: u32,
    idx_5b2484: u32,
    obj: [u32; 24],
    flags: [u8; 3],
}

fn model_463570(a1: u32, g: &mut Fx463570, log: &mut Vec<String>) -> i32 {
    if g.g676170 != 0 {
        log.push("451120".to_string());
        log.push(format!("451150(slot {})", 13 + g.g676174));
        log.push("453090".to_string());
        log.push(format!("526480({})", g.idx_5b2484));
    }
    g.obj[0x54 / 4] = 0x0046_37A0;
    g.obj[0x44 / 4] = 0x0046_3B80;
    g.obj[0x48 / 4] = 0x0046_3BB0;
    g.obj[0x4c / 4] = 0x0046_3C10;
    log.push("463C80".to_string());
    g.flags[0] |= 1;
    g.flags[1] |= 1;
    g.flags[2] |= 1;
    log.push(format!("47EE80({:#x},O00)", a1));
    log.push("v8[0x10c]=463530".to_string());
    log.push("442290".to_string());
    0
}

// ---------------------------------------------------------------------------
// sub_571730 @ 0x00571730: vtable task loop, 20-dword table copied from 570560.
// ---------------------------------------------------------------------------
pub const R627IM_571730_TABLE: u32 = 0x0057_0560;
pub const R627IM_571730_TABLE_DUMP: [[u32; 20]; 7] = [[0; 20]; 7];
pub const R627IM_571730_VT_CALL_30: u32 = 0x30;
pub const R627IM_571730_VT_CALL_34: u32 = 0x34;
pub const R627IM_571730_CTX_OFFSET: u32 = 0x94;
pub const R627IM_571730_STATE_OFFSET: u32 = 0x20;
pub const R627IM_571730_TABLE_DWORDS: usize = 20;

#[derive(Clone, Debug, PartialEq)]
struct Fx571730Out {
    result: i32,
    v8: [u32; 20],
    state20: u32,
}

fn model_571730(
    table: &[u32; 20],
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    tick30: &mut dyn FnMut() -> i32,
    wait0: &mut dyn FnMut() -> i32,
    wait1: &mut dyn FnMut() -> i32,
    tick790: &mut dyn FnMut(u32),
    more: &mut dyn FnMut(u32, u32, u32) -> i32,
    call34: &mut dyn FnMut(),
) -> Fx571730Out {
    let mut v8 = *table;
    v8[4] = a1;
    v8[5] = a2;
    v8[0] = 0;
    v8[3] = a3;
    let _ = a4;
    let mut edx = 0i32;
    loop {
        if edx == 0 {
            edx = tick30();
        }
        if wait0() != 0 {
            if wait1() < 0 {
                break;
            }
        } else {
            tick790(1);
        }
        if more(v8[0], v8[1], v8[2]) != 0 {
            break;
        }
        if v8[5] == 0 {
            break;
        }
    }
    if edx != 0 {
        call34();
    }
    Fx571730Out {
        result: edx,
        v8,
        state20: 0,
    }
}

// ---------------------------------------------------------------------------
// sub_4717C0 @ 0x004717C0: 70-entry table == 6 branch vs camera reset.
// ---------------------------------------------------------------------------
pub const R627IM_4717C0_TABLE: u32 = 0x0068_DB34;
pub const R627IM_4717C0_TABLE0_DUMP: [u32; 7] = [4, 4, 4, 4, 4, 6, 4];
pub const R627IM_4717C0_689E78_DUMP: [[u32; 4]; 7] = [[0; 4]; 7];
pub const R627IM_4717C0_7C3C98_DUMP: [[u32; 4]; 7] = [
    [2, 3, 5, 1],
    [2, 3, 5, 1],
    [2, 3, 5, 1],
    [2, 3, 5, 1],
    [2, 3, 5, 1],
    [1, 3, 5, 2],
    [1, 3, 5, 2],
];
pub const R627IM_4717C0_INDEX_STRIDE: usize = 70;
pub const R627IM_4717C0_CANCEL: u32 = 0x0059_4475;

fn model_4717c0(
    x: u32,
    y: u32,
    table: &dyn Fn(usize) -> u32,
    accept: bool,
    g729284: u32,
    g7c4bec: u32,
    g660ef0: u32,
    log: &mut Vec<String>,
) -> i32 {
    let idx = 70 * ((x >> 16) as usize + (y >> 16) as usize);
    if table(idx) == 6 && accept {
        log.push("copy 689e78..84 -> 7c3c98..a4".to_string());
    } else {
        log.push("4C19F0".to_string());
        log.push("43DDE0".to_string());
        log.push(format!("43DEA0(0,{g660ef0})"));
        log.push(format!("43DEA0(1,{g660ef0})"));
        if g729284 != 0 {
            log.push(format!("43DB90(0,{g660ef0})"));
            if g7c4bec == 1 {
                log.push(format!("43DB90(1,{g660ef0})"));
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// sub_5056C0 @ 0x005056C0: sprintf("%s, %s", 7C4B30, 68BFA0) + cached transitions.
// ---------------------------------------------------------------------------
pub const R627IM_5056C0_BUF_A: u32 = 0x0082_88D0;
pub const R627IM_5056C0_BUF_B: u32 = 0x0082_89D0;
pub const R627IM_5056C0_NAME: &[u8] = b"River\0";
pub const R627IM_5056C0_EMPTY: &[u8] = b"\0";
pub const R627IM_5056C0_FMT: &[u8] = b"%s, %s\0";
pub const R627IM_5056C0_5BE94C_DUMP: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R627IM_5056C0_5BE950_DUMP: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R627IM_5056C0_5BE954_DUMP: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R627IM_5056C0_PTR_5BEB50_DUMP: [u32; 7] = [0x005B_E958; 7];
pub const R627IM_5056C0_PTR_5BEB54_DUMP: [u32; 7] = [0x005B_E9C8; 7];
pub const R627IM_5056C0_PTR_5BEB58_DUMP: [u32; 7] = [0x005B_EA70; 7];
pub const R627IM_5056C0_PTR_5BEB5C_DUMP: [u32; 7] = [0x005B_EAE0; 7];
pub const R627IM_5056C0_TGT_54_DUMP: [u32; 7] = [0x006D_752C; 7];
pub const R627IM_5056C0_TGT_1C_A_DUMP: [u32; 7] = [0x006D_70CC; 7];
pub const R627IM_5056C0_TGT_1C_B_DUMP: [u32; 7] = [0x006D_6E9C; 7];
pub const R627IM_5056C0_TGT_0_B_DUMP: [u32; 7] = [0x006D_6D84; 7];
pub const R627IM_5056C0_TGT_0_C_DUMP: [u32; 7] = [0x006D_6B54; 7];

fn model_5056c0(st: &mut [u32; 5], v1: u32, log: &mut Vec<String>) -> String {
    // st: [5BE94C, 5BE950, 5BE954, 7C4CE0, 7C4CDC]
    let text = format!("{}, {}", "River", "");
    if st[0] != st[3] || st[1] != v1 {
        st[0] = st[3];
        st[1] = v1;
        log.push(format!("4764E0({:#x},{},{})", 0x8289_D0u32, st[3], v1));
        log.push("505C00(6d752c)".to_string());
        log.push("505D70(6d70cc)".to_string());
    }
    if st[4] != st[2] {
        st[2] = st[4];
        log.push("505970(6d6e9c)".to_string());
        log.push("505A60(6d6d84)".to_string());
        log.push("505820(6d6b54)".to_string());
        log.push("505C00(6d752c)".to_string());
    }
    text
}

// ---------------------------------------------------------------------------
// sub_463E50 @ 0x00463E50: mode 1 checks 5B7614 against 1; mode 3 returns true.
// ---------------------------------------------------------------------------
pub const R627IM_463E50_5B7614_DUMP: [u32; 7] = [0; 7];
pub const R627IM_463E50_68AB00_DUMP: [u32; 7] = [0; 7];
pub const R627IM_463E50_7C4B80_DUMP: [u32; 7] = [1; 7];

fn model_463e50(a1: i32, v12: i32, log: &mut Vec<String>) -> (i32, u8) {
    let mut out = 0u8;
    if a1 == 3 {
        out = 1;
        return (2, out);
    }
    if a1 != 1 {
        return (2, 0);
    }
    if v12 < 0 || 1 < v12 {
        return (2, 0);
    }
    out = 1;
    if v12 != 1 {
        log.push("4510F0(0,&7c4cdc,&v6,0)".to_string());
        log.push("473450".to_string());
        log.push("4520F0".to_string());
        log.push("476B80".to_string());
        log.push("451380(1)".to_string());
        log.push("4509D0".to_string());
        log.push("68ab00=0".to_string());
    }
    (2, out)
}

// ---------------------------------------------------------------------------
// sub_587A54 @ 0x00587A54: stream refill with 16/24/12/16 shifts.
// ---------------------------------------------------------------------------
#[derive(Clone)]
struct Fx587a54 {
    base: u32,
    used: u32,
    size: u32,
    s12: u8,
    s16: u8,
    s24: u8,
    wide: bool,
}

fn model_587a54(
    f: &mut Fx587a54,
    a2: u32,
    conv: &mut Vec<(bool, u32, u32)>,
    memsets: &mut Vec<(u32, u32)>,
) -> i32 {
    if f.used >= f.size {
        return -1;
    }
    let v5 = f.used;
    f.used = f.used.wrapping_add(a2);
    if f.used >= f.size {
        let v8 = f.size - v5;
        conv.push((f.wide, v8 << f.s24, f.base + (v5 << f.s12)));
        memsets.push(((a2 - v8) << f.s16, v8 << f.s16));
    } else {
        conv.push((f.wide, a2 << f.s24, f.base + (v5 << f.s12)));
    }
    1
}

// ---------------------------------------------------------------------------
// sub_4EC520 @ 0x004EC520: in-place 4-dword record filter; limit -> 4095.
// ---------------------------------------------------------------------------
pub const R627IM_4EC520_ARR_OFF: u32 = 0x0002_0010;
pub const R627IM_4EC520_HEAD_OFF: u32 = 0x10;
pub const R627IM_4EC520_LIMIT_RESET: u32 = 4095;
pub const R627IM_4EC520_COUNT_OFF: u32 = 0x0C;
pub const R627IM_4EC520_LIMIT_OFF: u32 = 0x04;

// ---------------------------------------------------------------------------
// sub_4863F0 @ 0x004863F0: UI object lookup and handler install.
// ---------------------------------------------------------------------------
pub const R627IM_4863F0_TABLE: u32 = 0x0072_6EF0;
pub const R627IM_4863F0_TABLE_BYTES: u32 = 1200;
pub const R627IM_4863F0_NAME_FILE_LIST: u32 = 0x0059_6315;
pub const R627IM_4863F0_NAME_DESC: u32 = 0x0059_631F;
pub const R627IM_4863F0_NAME_DELETE: u32 = 0x0059_632F;
pub const R627IM_4863F0_NAME_LOADNOW: u32 = 0x0059_633B;
pub const R627IM_4863F0_NAME_RP4: u32 = 0x0059_6343;
pub const R627IM_4863F0_7273A0_DUMP: [u32; 7] = [0; 7];
pub const R627IM_4863F0_7273A4_DUMP: [u32; 7] = [0; 7];
pub const R627IM_4863F0_7273A8_DUMP: [u32; 7] = [0; 7];
pub const R627IM_4863F0_7274B0_DUMP: [u32; 7] = [0; 7];
pub const R627IM_4863F0_7274B4_DUMP: [u32; 7] = [0; 7];
pub const R627IM_4863F0_TABLE0_DUMP: [u32; 7] = [0; 7];
pub const R627IM_4863F0_CB_FILE_LIST: u32 = 0x0048_6060;
pub const R627IM_4863F0_CB_DESC: u32 = 0x0048_5FD0;
pub const R627IM_4863F0_CB_DELETE: u32 = 0x0048_5F20;
pub const R627IM_4863F0_CB_LOADNOW: u32 = 0x0048_5B80;

// ---------------------------------------------------------------------------
// sub_54B4F4 @ 0x0054B4F4: counter-gated audio conversion.
// ---------------------------------------------------------------------------
pub const R627IM_54B4F4_COUNTER_DUMP: [u32; 7] = [1655, 1525, 1553, 2352, 2376, 0, 1745];
pub const R627IM_54B4F4_COUNTER_LIMIT: u32 = 500;
pub const R627IM_54B4F4_FLAG_9F0353_DUMP: [u8; 7] = [1; 7];
pub const R627IM_54B4F4_9E7790_DUMP: [u32; 7] = [0; 7];
pub const R627IM_54B4F4_9E7390_DUMP: [u32; 7] = [0; 7];
pub const R627IM_54B4F4_HOOK_9F0354_DUMP: [u32; 7] = [0x0057_B220; 7];

// ---------------------------------------------------------------------------
// sub_47FB20 @ 0x0047FB20: copy 64 B per row, 8-bit enable mask.
// ---------------------------------------------------------------------------
pub const R627IM_47FB20_726BB4_DUMP: [u32; 7] = [0; 7];
pub const R627IM_47FB20_7C471C_DUMP: [u32; 7] = [1; 7];
pub const R627IM_47FB20_MASK_DUMP: [u32; 7] = [0x3F; 7];
pub const R627IM_47FB20_ROW_BYTES: u32 = 0x40;
pub const R627IM_47FB20_ROW_STRIDE: u32 = 136;
pub const R627IM_47FB20_SRC_OFF: u32 = 0x48;
pub const R627IM_47FB20_DST: u32 = 0x0072_67B4;
pub const R627IM_47FB20_SRC: u32 = 0x007C_3E88;
pub const R627IM_47FB20_MASK: u32 = 0x007C_3EC8;

// ---------------------------------------------------------------------------
// sub_54D850 @ 0x0054D850: magic 2053 (0x805) and fallback hook.
// ---------------------------------------------------------------------------
pub const R627IM_54D850_MAGIC: u32 = 2053;
pub const R627IM_54D850_5C4308_DUMP: [u32; 7] = [0; 7];
pub const R627IM_54D850_5C4284_DUMP: [u8; 7] = [0; 7];
pub const R627IM_54D850_5C430C_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_5514D0 @ 0x005514D0: mode bit classification + queue counter.
// ---------------------------------------------------------------------------
pub const R627IM_5514D0_9E94F0_DUMP: [u32; 7] = [0; 7];
pub const R627IM_5514D0_9E94F4_DUMP: [u32; 7] = [0; 7];
pub const R627IM_5514D0_MODE_OFF: u32 = 0x54;
pub const R627IM_5514D0_QUEUE_LIMIT_OFF: u32 = 0x08;
pub const R627IM_5514D0_QUEUE_FLAG_OFF: u32 = 0x10;
pub const R627IM_5514D0_FLAG_1: u8 = 0x01;
pub const R627IM_5514D0_FLAG_2: u8 = 0x02;
pub const R627IM_5514D0_FLAG_4: u8 = 0x04;
pub const R627IM_5514D0_FLAG_8: u8 = 0x08;
pub const R627IM_5514D0_FLAG_10: u8 = 0x10;

// ---------------------------------------------------------------------------
// sub_587C50 @ 0x00587C50: stream refill with 5C8F8C refill callback.
// ---------------------------------------------------------------------------
pub const R627IM_587C50_5C8F8C_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_513E80 @ 0x00513E80: string copy into 7C3C1C/7C3C3C + mode 1/3.
// ---------------------------------------------------------------------------
pub const R627IM_513E80_BUF1: u32 = 0x007C_3C1C;
pub const R627IM_513E80_BUF2: u32 = 0x007C_3C3C;
pub const R627IM_513E80_LEN1: u32 = 0x20;
pub const R627IM_513E80_LEN2: u32 = 8;
pub const R627IM_513E80_BUF1_DUMP: [u32; 7] = [0; 7];
pub const R627IM_513E80_BUF2_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_57A96C @ 0x0057A96C: 16.16 sample interpolation with pending word.
// ---------------------------------------------------------------------------
pub const R627IM_57A96C_WORD_OFF: u32 = 0x0E;
pub const R627IM_57A96C_FLAG_OFF: u32 = 0x11;
pub const R627IM_57A96C_NEXT_IDX_OFF: u32 = 0x12;

// ---------------------------------------------------------------------------
// sub_446200 / sub_446870 @ 0x00446200 / 0x00446870: x87 clamp + 2-lane lerp.
// ---------------------------------------------------------------------------
pub const R627IM_446200_LIMIT: i32 = 64;
pub const R627IM_446870_LIMIT: i32 = 128;
pub const R627IM_446_6711A0_DUMP: [u32; 7] = [0; 7];
pub const R627IM_446_6711D4_DUMP: [u32; 7] = [0; 7];
pub const R627IM_446_6760CC_DUMP: [u32; 7] = [0; 7];
pub const R627IM_446_6760C4_DUMP: [u32; 7] = [0; 7];
pub const R627IM_446_6760C8_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_465B90 @ 0x00465B90: 4-state switch via the dumped jump table.
// ---------------------------------------------------------------------------
pub const R627IM_465B90_6824B8_DUMP: [u32; 7] = [0; 7];
pub const R627IM_465B90_676170_DUMP: [u32; 7] = [0; 7];
pub const R627IM_465B90_676188_DUMP: [u32; 7] = [0; 7];
pub const R627IM_465B90_JT_DUMP: [[u32; 4]; 7] =
    [[0x0046_5C50, 0x0046_5BC3, 0x0046_5C32, 0x0046_5C49]; 7];
pub const R627IM_465B90_STATE_OFF: u32 = 0x58;

// ---------------------------------------------------------------------------
// sub_4E0890 / sub_4E0F40 / sub_4E1250: fill a 19-dword command table.
// ---------------------------------------------------------------------------
pub const R627IM_4E0X_SLOTS: usize = 19;
pub const R627IM_4E0X_BASE_SHIFT: u32 = 28;
pub const R627IM_4E0890_SLOTS: [(usize, u32); 12] = [
    (0, 0x80FF01),
    (1, 0x7F0001),
    (2, 2),
    (3, 0x102),
    (4, 0x202),
    (5, 0x502),
    (6, 0x402),
    (7, 0x302),
    (8, 0x702),
    (10, 0x902),
    (11, 0x802),
    (12, 0x602),
];
pub const R627IM_4E0F40_SLOTS: [(usize, u32); 12] = [
    (0, 0x80FF01),
    (1, 0x7F0001),
    (2, 0x17F0001),
    (3, 0x180FF01),
    (4, 2),
    (5, 0x702),
    (6, 0x602),
    (8, 0x102),
    (9, 0x302),
    (10, 0x202),
    (11, 0x402),
    (12, 0x502),
];
pub const R627IM_4E1250_SLOTS: [(usize, u32); 12] = [
    (0, 0x80FF01),
    (1, 0x7F0001),
    (2, 0x2FF0001),
    (3, 2),
    (4, 0x202),
    (7, 0x102),
    (8, 0x302),
    (9, 0x503),
    (10, 0x802),
    (12, 0x602),
    (13, 0x703),
    (14, 0x303),
];

// ---------------------------------------------------------------------------
// sub_487720 @ 0x00487720: 20 x 276 B records, word 2394+n.
// ---------------------------------------------------------------------------
pub const R627IM_487720_727524_DUMP: [u32; 7] = [20; 7];
pub const R627IM_487720_STRIDE: u32 = 276;
pub const R627IM_487720_MAX: u32 = 20;
pub const R627IM_487720_WORD_BASE: u32 = 2394;
pub const R627IM_487720_WORDS_DUMP: [u16; 20] = [
    2394, 2395, 2396, 2397, 2398, 2399, 2400, 2401, 2402, 2403, 2404, 2405, 2406, 2407, 2408, 2409,
    2410, 2411, 2412, 2413,
];
pub const R627IM_487720_REC0_DUMP: [u32; 5] = [1, 640, 480, 32, 1];
pub const R627IM_487720_REC0_TEXT: &[u8] = b"640 x 480 x 32 (z)\0";
pub const R627IM_487720_FMT: &[u8] = b"%d x %d x %d\0";
pub const R627IM_487720_Z: &[u8] = b" (z)\0";

// ---------------------------------------------------------------------------
// sub_5158D0 @ 0x005158D0: "lobbylist" object + 832-byte flag block.
// ---------------------------------------------------------------------------
pub const R627IM_5158D0_85275C_DUMP: [u32; 7] = [0; 7];
pub const R627IM_5158D0_853228_DUMP: [u8; 7] = [0; 7];
pub const R627IM_5158D0_853250_DUMP: [u8; 7] = [0; 7];
pub const R627IM_5158D0_853258_DUMP: [u16; 7] = [0; 7];
pub const R627IM_5158D0_853564_DUMP: [u8; 7] = [0; 7];
pub const R627IM_5158D0_85275C: u32 = 0x0085_275C;
pub const R627IM_5158D0_NAME: u32 = 0x0059_E745;
pub const R627IM_5158D0_CLEAR_BYTES: u32 = 832;
pub const R627IM_5158D0_EMPTY: u32 = 0x0059_E74F;

// ---------------------------------------------------------------------------
// sub_429910 @ 0x00429910: 0x15F9/0x2710 squared-distance clamp + 525800.
// ---------------------------------------------------------------------------
pub const R627IM_429910_LIMIT_A: u32 = 0x15F9;
pub const R627IM_429910_LIMIT_B: u32 = 0x2710;
pub const R627IM_429910_SPECIAL_A: u32 = 0x3FFF;
pub const R627IM_429910_SPECIAL_B: u32 = 0xC000;
pub const R627IM_429910_5CEF24_BITS_DUMP: [u32; 7] = [
    0xC29F_7FC3,
    0xC29F_AE4B,
    0xC29F_AE4B,
    0xC29F_120E,
    0xC29F_0C14,
    0,
    0xC29F_AE4B,
];
pub const R627IM_429910_5AE5E0_DUMP: [u32; 7] = [
    0x0066_1DAC,
    0x0066_1DAC,
    0x0066_1DAC,
    0x0066_1DAC,
    0x0066_1DAC,
    0x005C_EF84,
    0x0066_1DAC,
];
pub const R627IM_429910_5AE5E0_X_BITS_DUMP: [u32; 7] =
    [0x3E01_8332, 0, 0, 0x3DFE_8241, 0x3DFE_8176, 0, 0];

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct Fx446 {
        counter: i32,
        idx: u32,
        c4: f32,
        c8: f32,
    }

    fn model_446(which: bool, a1: u32, f: &mut Fx446, log: &mut Vec<u32>) -> u32 {
        let scale = f32::from_bits(if which {
            R627IM_593059_BITS
        } else {
            R627IM_593055_BITS
        });
        let limit = if which {
            R627IM_446870_LIMIT
        } else {
            R627IM_446200_LIMIT
        };
        let lut_a: [f32; 4] = R627IM_5B0508_BITS.map(f32::from_bits);
        let lut_b: [f32; 4] = R627IM_5B0518_BITS.map(f32::from_bits);
        if a1 != 0 {
            f.counter = 0;
            f.idx = (f.idx + 1) % 4;
        } else {
            let raw = f.counter as f32 * scale;
            let x = if raw < 0.0 {
                0.0
            } else if raw > 1.0 {
                1.0
            } else {
                raw
            };
            f.c4 = lut_a[f.idx as usize] * x + (1.0 - x) * f.c4;
            f.c8 = lut_b[f.idx as usize] * x + (1.0 - x) * f.c8;
            let v4 = f.counter + 1;
            f.counter = if v4 < 0 {
                0
            } else if v4 > limit {
                limit
            } else {
                v4
            };
        }
        log.push(a1);
        a1
    }

    #[test]
    fn r627im_code_pins_for_all_26() {
        assert_eq!(R627IM_DUMPS.len(), 7);
        assert_eq!(R627IM_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R627IM_EAS[i],
                u32::from_str_radix(&R627IM_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R627IM_CODE_SHA256[i].len(), 64);
            assert!(R627IM_CODE_SHA256[i].bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(R627IM_CODE_SHA256[i]
                .bytes()
                .all(|b| !b.is_ascii_uppercase()));
            assert_ne!(R627IM_CODE_FNV64[i], 0);
            assert!(R627IM_CODE_SAME[i]);
            total += R627IM_SIZES[i] as usize;
        }
        assert_eq!(total, 5958);
        for (size, count) in [
            (217, 2),
            (218, 1),
            (219, 1),
            (221, 1),
            (222, 1),
            (224, 2),
            (225, 1),
            (226, 1),
            (228, 1),
            (230, 1),
            (231, 3),
            (232, 1),
            (233, 1),
            (235, 1),
            (236, 4),
            (237, 2),
            (238, 2),
        ] {
            assert_eq!(R627IM_SIZES.iter().filter(|&&s| s == size).count(), count);
        }
        assert_eq!(R627IM_660EF0_DUMP[5], 0);
        assert_eq!(R627IM_660EF0_DUMP[6], 2);
        assert_eq!(R627IM_729284_DUMP[5], 0);
        assert_eq!(R627IM_7C4BEC_DUMP, [0; 7]);
        assert_eq!(R627IM_7C4BE4_DUMP, [0; 7]);
        assert_eq!(R627IM_5B06B0_DUMP, [11; 7]);
        assert_eq!(R627IM_7C4CE0_DUMP, [1; 7]);
        assert_eq!(R627IM_7C4CDC_DUMP, [0; 7]);
    }

    #[test]
    fn r627im_4e6a70_cell_row_dispatch() {
        assert_eq!(R627IM_4E6A70_PTR_DUMP, [0; 7]);
        assert_eq!(R627IM_4E6A70_OFF_COUNT, 0x8E);
        assert_eq!(R627IM_4E6A70_OFF_SPAN, 0x8C);
        assert_eq!(R627IM_4E6A70_OFF_FIRST, 0x94);
        assert_eq!(R627IM_4E6A70_OFF_CB, 0xA4);
        assert_eq!(R627IM_4E6A70_ROW_STRIDE, 16);
        assert_eq!(R627IM_4E6A70_BIAS, 3);
        let mut p = Fx4e6a70 {
            f_8c: 2 << 16,
            f_8e: 3 << 16,
            f_94: 1 << 16,
            f_a: 10 << 16,
            f_c: 5 << 16,
            rows: [0; 256],
        };
        p.rows[0x84] = 2;
        p.rows[0x85] = 3;
        p.rows[0x86] = 4;

        let mut calls: Vec<(i32, i32, i32, i32, i32)> = Vec::new();
        fn run(a2: i32, p: &Fx4e6a70, calls: &mut Vec<(i32, i32, i32, i32, i32)>) -> i32 {
            model_4e6a70(a2, p, &mut |i, a2v, v6, v7, p5| {
                calls.push((i, a2v, v6, v7, p5));
                1
            })
        }
        assert_eq!(run(1, &p, &mut calls), 1);
        assert_eq!(
            calls,
            vec![(0, 1, 10, 8, 0), (1, 1, 12, 8, 0), (2, 1, 15, 8, 0)]
        );
        calls.clear();
        assert_eq!(run(2, &p, &mut calls), 1);
        assert_eq!(calls[0], (0, 2, 10, 24, 0));
        calls.clear();
        // a2 < first: out of range, return 1 without calling.
        assert_eq!(run(0, &p, &mut calls), 1);
        assert!(calls.is_empty());
        // a2 - first >= span: return 0 without calling.
        assert_eq!(run(3, &p, &mut calls), 0);
        assert!(calls.is_empty());
        // callback 0 stops the row walk.
        let mut n = 0;
        let mut stop = |_i: i32, _a: i32, _v6: i32, _v7: i32, _p: i32| {
            n += 1;
            if n == 2 {
                0
            } else {
                1
            }
        };
        assert_eq!(model_4e6a70(1, &p, &mut stop), 0);
        assert_eq!(n, 2);
        p.f_8e = 0;
        calls.clear();
        assert_eq!(run(1, &p, &mut calls), 1);
        assert!(calls.is_empty());
    }

    #[test]
    fn r627im_57b86b_fixed_point_resampler() {
        assert_eq!(R627IM_57B86B_5C7B20_DUMP, [0; 7]);
        assert_eq!(R627IM_57B86B_5C7B24_DUMP, [0; 7]);
        assert_eq!(R627IM_57B86B_5C7B28_DUMP, [0; 7]);
        assert_eq!(R627IM_57B86B_FAST_STEP, 0x1_0000);
        assert_eq!(R627IM_57B86B_FRAC_BITS, 16);
        assert_eq!(R627IM_57B86B_BLOCK_SHIFT, 3);
        let read =
            |i: u32| -> u64 { (0x1000_0000u64 + i as u64) | ((0x2000_0000u64 + i as u64) << 32) };
        // Fast path: step == 1.0 writes a3 through a4 and does not resample.
        let mut f = Fx57b86b {
            pos: 0x1234,
            step: 0x1_0000,
            g24: 0,
            g28: 0,
            active: 0,
            saved: 0,
        };
        let mut a4 = 0u32;
        let mut out = Vec::new();
        model_57b86b(&mut f, 3, 0xDEAD_BEEF, &mut a4, &mut out, &read);
        assert_eq!(a4, 0xDEAD_BEEF);
        assert!(out.is_empty());
        assert_eq!((f.pos, f.step, f.active), (0x1234, 0x1_0000, 0));

        // step = 1.5: read indices 0, 1, 3 for three outputs; pos becomes 0x8000.
        let mut f = Fx57b86b {
            pos: 0,
            step: 0x1_8000,
            g24: 0,
            g28: 0,
            active: 0,
            saved: 0,
        };
        let mut a4 = 0u32;
        let mut out = Vec::new();
        model_57b86b(&mut f, 3, 0, &mut a4, &mut out, &read);
        assert_eq!(out, vec![read(0), read(1), read(3)]);
        assert_eq!(f.pos, 0x8000);
        assert_eq!(f.active, 1);
        assert_eq!(f.saved, read(3));

        // active==1 emits the (g24,g28) pair until the index becomes non-zero.
        let mut f = Fx57b86b {
            pos: 0,
            step: 0x1_8000,
            g24: 0xAAAA_0001,
            g28: 0xBBBB_0002,
            active: 1,
            saved: 0,
        };
        let mut out = Vec::new();
        model_57b86b(&mut f, 3, 0, &mut a4, &mut out, &read);
        assert_eq!(
            out,
            vec![0xAAAA_0001u64 | (0xBBBB_0002u64 << 32), read(1), read(3)]
        );
        assert_eq!(f.pos, 0x8000);
        assert_eq!(f.saved, read(3));

        // step = 2.0: indices 0, 2; pos is 0; active stays 1 because 2 < 0x20000.
        let mut f = Fx57b86b {
            pos: 0,
            step: 0x2_0000,
            g24: 0,
            g28: 0,
            active: 0,
            saved: 0,
        };
        let mut out = Vec::new();
        model_57b86b(&mut f, 2, 0, &mut a4, &mut out, &read);
        assert_eq!(out, vec![read(0), read(2)]);
        assert_eq!(f.pos, 0);
        assert_eq!(f.active, 1);

        // step == 0: the final comparison is false -> active cleared.
        let mut f = Fx57b86b {
            pos: 0,
            step: 0,
            g24: 0,
            g28: 0,
            active: 0,
            saved: 0,
        };
        let mut out = Vec::new();
        model_57b86b(&mut f, 2, 0, &mut a4, &mut out, &read);
        assert_eq!(out, vec![read(0), read(0)]);
        assert_eq!(f.active, 0);
    }

    #[test]
    fn r627im_463570_init_callbacks_and_flags() {
        assert_eq!(R627IM_463570_676170_DUMP, [0; 7]);
        assert_eq!(R627IM_463570_676174_DUMP, [0; 7]);
        assert_eq!(R627IM_463570_5B2414_DUMP, [0x0069_EFEC; 7]);
        assert_eq!(R627IM_463570_5B2270_DUMP, [0x0069_F21C; 7]);
        assert_eq!(R627IM_463570_5B228C_DUMP, [0x006A_0C5C; 7]);
        assert_eq!(R627IM_463570_5B22C4_DUMP, [0x006A_0E8C; 7]);
        assert_eq!(R627IM_463570_5B2484_DUMP, [6; 7]);
        assert_eq!(R627IM_463570_OBJ_54_DUMP, [0x0047_6420; 7]);
        assert_eq!(R627IM_463570_OBJ_44_DUMP, [0x0047_6390; 7]);
        assert_eq!(R627IM_463570_OBJ_48_DUMP, [0x0047_63C0; 7]);
        assert_eq!(R627IM_463570_OBJ_4C_DUMP, [0x0047_6400; 7]);
        assert_eq!(R627IM_463570_FLAG_BYTE_DUMP, [1; 7]);
        assert_eq!(R627IM_463570_NAME, 0x0059_3C5D);
        assert_eq!(R627IM_463570_CB_10C, 0x0046_3530);

        // Captured state: 676170 == 0 -> the optional 451120/451150 block is skipped.
        let mut g = Fx463570 {
            g676170: 0,
            g676174: 0,
            idx_5b2484: 6,
            obj: [0; 24],
            flags: [1, 1, 1],
        };
        let mut log = Vec::new();
        assert_eq!(model_463570(0x1234, &mut g, &mut log), 0);
        assert_eq!(
            log,
            vec![
                "463C80".to_string(),
                "47EE80(0x1234,O00)".to_string(),
                "v8[0x10c]=463530".to_string(),
                "442290".to_string()
            ]
        );
        assert_eq!(g.obj[0x54 / 4], R627IM_463570_CB_54);
        assert_eq!(g.obj[0x44 / 4], R627IM_463570_CB_44);
        assert_eq!(g.obj[0x48 / 4], R627IM_463570_CB_48);
        assert_eq!(g.obj[0x4c / 4], R627IM_463570_CB_4C);
        // OR 1 on already-odd bytes leaves the dumped values unchanged.
        assert_eq!(g.flags, [1, 1, 1]);

        // Optional branch: 676170 != 0 -> 451150 sees slot 13 + 676174.
        let mut g2 = Fx463570 {
            g676170: 1,
            g676174: 2,
            idx_5b2484: 6,
            obj: [0; 24],
            flags: [1, 1, 1],
        };
        log.clear();
        model_463570(0, &mut g2, &mut log);
        assert_eq!(log[0], "451120");
        assert_eq!(log[1], "451150(slot 15)");
        assert_eq!(log[2], "453090");
        assert_eq!(log[3], "526480(6)");
    }

    #[test]
    fn r627im_571730_vtable_task_loop() {
        assert_eq!(R627IM_571730_TABLE_DUMP, [[0u32; 20]; 7]);
        assert_eq!(R627IM_571730_TABLE_DWORDS, 20);
        assert_eq!(R627IM_571730_CTX_OFFSET, 0x94);
        assert_eq!(R627IM_571730_STATE_OFFSET, 0x20);
        assert_eq!(R627IM_571730_VT_CALL_30, 0x30);
        assert_eq!(R627IM_571730_VT_CALL_34, 0x34);
        let table = [0u32; 20];

        // Two passes: vtable 30 -> 0x30, wait0 false (tick 546790), then more==1.
        let mut ticks = 0u32;
        let mut w0_calls = 0u32;
        let mut m_calls = 0u32;
        let mut c34 = 0u32;
        let out = model_571730(
            &table,
            0xAAAA_0000,
            0x5555,
            0x7777,
            0x9999,
            &mut || 0x30,
            &mut || {
                w0_calls += 1;
                0
            },
            &mut || 0,
            &mut |v| {
                assert_eq!(v, 1);
                ticks += 1;
            },
            &mut |a, b, c| {
                assert_eq!((a, b, c), (0, 0, 0));
                m_calls += 1;
                if m_calls == 2 {
                    1
                } else {
                    0
                }
            },
            &mut || c34 += 1,
        );
        assert_eq!(out.result, 0x30);
        assert_eq!(out.state20, 0);
        assert_eq!(ticks, 2);
        assert_eq!(w0_calls, 2);
        assert_eq!(m_calls, 2);
        assert_eq!(c34, 1);
        assert_eq!(out.v8[0], 0);
        assert_eq!(out.v8[3], 0x7777);
        assert_eq!(out.v8[4], 0xAAAA_0000);
        assert_eq!(out.v8[5], 0x5555);

        // wait0 true and wait1 < 0 breaks immediately.
        let mut c34b = 0u32;
        let mut tickb = 0u32;
        let out2 = model_571730(
            &table,
            1,
            1,
            1,
            1,
            &mut || 0x44,
            &mut || 1,
            &mut || -1,
            &mut |_| tickb += 1,
            &mut |_, _, _| 0,
            &mut || c34b += 1,
        );
        assert_eq!(out2.result, 0x44);
        assert_eq!(c34b, 1);
        assert_eq!(tickb, 0);

        // a2 == 0 (v8[5] == 0) breaks after the first more() check.
        let mut mc = 0u32;
        let out3 = model_571730(
            &table,
            1,
            0,
            1,
            1,
            &mut || 0,
            &mut || 0,
            &mut || 0,
            &mut |_| {},
            &mut |_, _, _| {
                mc += 1;
                0
            },
            &mut || panic!("vtable34 must not run when edx == 0"),
        );
        assert_eq!(out3.result, 0);
        assert_eq!(mc, 1);
        assert_eq!(out3.v8[5], 0);
    }

    #[test]
    fn r627im_4717c0_table6_branch_and_camera_reset() {
        assert_eq!(R627IM_4717C0_TABLE0_DUMP, [4, 4, 4, 4, 4, 6, 4]);
        assert_eq!(R627IM_4717C0_689E78_DUMP, [[0u32; 4]; 7]);
        assert_eq!(R627IM_4717C0_7C3C98_DUMP[0], [2, 3, 5, 1]);
        assert_eq!(R627IM_4717C0_7C3C98_DUMP[5], [1, 3, 5, 2]);
        assert_eq!(R627IM_4717C0_INDEX_STRIDE, 70);
        assert_eq!(R627IM_4717C0_CANCEL, 0x0059_4475);
        let normal = |i: usize| -> u32 {
            if i == 0 {
                R627IM_4717C0_TABLE0_DUMP[0]
            } else {
                0
            }
        };
        let dialog = |i: usize| -> u32 {
            if i == 0 {
                R627IM_4717C0_TABLE0_DUMP[5]
            } else {
                0
            }
        };
        // Normal capture: table[0] == 4 -> else branch; 729284 == 1 -> one 43DB90.
        let mut log = Vec::new();
        assert_eq!(model_4717c0(0, 0, &normal, true, 1, 0, 1, &mut log), 0);
        assert_eq!(
            log,
            vec![
                "4C19F0".to_string(),
                "43DDE0".to_string(),
                "43DEA0(0,1)".to_string(),
                "43DEA0(1,1)".to_string(),
                "43DB90(0,1)".to_string()
            ]
        );
        // Dialog capture: table[0] == 6 and accept -> copy branch only.
        log.clear();
        assert_eq!(model_4717c0(0, 0, &dialog, true, 0, 0, 0, &mut log), 0);
        assert_eq!(log, vec!["copy 689e78..84 -> 7c3c98..a4".to_string()]);
        // table == 6 but accept == false -> else branch with dialog guards.
        log.clear();
        model_4717c0(0, 0, &dialog, false, 0, 0, 0, &mut log);
        assert_eq!(
            log,
            vec![
                "4C19F0".to_string(),
                "43DDE0".to_string(),
                "43DEA0(0,0)".to_string(),
                "43DEA0(1,0)".to_string()
            ]
        );
        // 729284 == 1 and 7C4BEC == 1 -> both 43DB90 calls.
        log.clear();
        model_4717c0(0, 0, &normal, false, 1, 1, 1, &mut log);
        assert_eq!(log.last().unwrap(), "43DB90(1,1)");
        assert_eq!(log.len(), 6);
        // Index = 70 * ((x>>16)+(y>>16)): x=2, y=3 -> 350.
        let seen = std::cell::Cell::new(0usize);
        log.clear();
        model_4717c0(
            2 << 16,
            3 << 16,
            &|i| {
                seen.set(i);
                0
            },
            false,
            0,
            0,
            0,
            &mut log,
        );
        assert_eq!(seen.get(), 350);
    }

    #[test]
    fn r627im_5056c0_cached_transitions() {
        assert_eq!(R627IM_5056C0_NAME, b"River\0");
        assert_eq!(R627IM_5056C0_EMPTY, b"\0");
        assert_eq!(R627IM_5056C0_FMT, b"%s, %s\0");
        assert_eq!(R627IM_5056C0_5BE94C_DUMP, [0xFFFF_FFFF; 7]);
        assert_eq!(R627IM_5056C0_5BE950_DUMP, [0xFFFF_FFFF; 7]);
        assert_eq!(R627IM_5056C0_5BE954_DUMP, [0xFFFF_FFFF; 7]);
        assert_eq!(R627IM_5056C0_PTR_5BEB50_DUMP, [0x005B_E958; 7]);
        assert_eq!(R627IM_5056C0_PTR_5BEB54_DUMP, [0x005B_E9C8; 7]);
        assert_eq!(R627IM_5056C0_PTR_5BEB58_DUMP, [0x005B_EA70; 7]);
        assert_eq!(R627IM_5056C0_PTR_5BEB5C_DUMP, [0x005B_EAE0; 7]);
        assert_eq!(R627IM_5056C0_TGT_54_DUMP, [0x006D_752C; 7]);
        assert_eq!(R627IM_5056C0_TGT_1C_A_DUMP, [0x006D_70CC; 7]);
        assert_eq!(R627IM_5056C0_TGT_1C_B_DUMP, [0x006D_6E9C; 7]);
        assert_eq!(R627IM_5056C0_TGT_0_B_DUMP, [0x006D_6D84; 7]);
        assert_eq!(R627IM_5056C0_TGT_0_C_DUMP, [0x006D_6B54; 7]);

        // Captured state: both cache words are 0xFFFFFFFF and differ from
        // 7C4CE0=1 / 7C4CDC=0 -> both blocks run on the first call.
        let mut st = [0xFFFF_FFFFu32, 0xFFFF_FFFF, 0xFFFF_FFFF, 1, 0];
        let mut log = Vec::new();
        assert_eq!(model_5056c0(&mut st, 0x1234, &mut log), "River, ");
        assert_eq!(
            log,
            vec![
                "4764E0(0x8289d0,1,4660)".to_string(),
                "505C00(6d752c)".to_string(),
                "505D70(6d70cc)".to_string(),
                "505970(6d6e9c)".to_string(),
                "505A60(6d6d84)".to_string(),
                "505820(6d6b54)".to_string(),
                "505C00(6d752c)".to_string()
            ]
        );
        assert_eq!(st, [1, 0x1234, 0, 1, 0]);
        // Same inputs again: neither transition fires.
        log.clear();
        assert_eq!(model_5056c0(&mut st, 0x1234, &mut log), "River, ");
        assert!(log.is_empty());
        // Only the second transition fires when 7C4CDC changes.
        st[4] = 7;
        log.clear();
        model_5056c0(&mut st, 0x1234, &mut log);
        assert_eq!(log.len(), 4);
        assert_eq!(log[0], "505970(6d6e9c)");
        assert_eq!(st[2], 7);
    }

    #[test]
    fn r627im_463e50_mode_check() {
        assert_eq!(R627IM_463E50_5B7614_DUMP, [0; 7]);
        assert_eq!(R627IM_463E50_68AB00_DUMP, [0; 7]);
        assert_eq!(R627IM_463E50_7C4B80_DUMP, [1; 7]);
        // Dump value 0: 0 < 1 -> out=1 and v12 != 1 -> the work branch runs.
        let mut log = Vec::new();
        let (r, out) = model_463e50(1, R627IM_463E50_5B7614_DUMP[0] as i32, &mut log);
        assert_eq!((r, out), (2, 1));
        assert_eq!(log.len(), 7);
        assert_eq!(log[0], "4510F0(0,&7c4cdc,&v6,0)");
        assert_eq!(log[6], "68ab00=0");
        // v12 == 1: out=1 but no work.
        log.clear();
        assert_eq!(model_463e50(1, 1, &mut log), (2, 1));
        assert!(log.is_empty());
        // v12 > 1 or v12 < 0: out=0, return 2.
        assert_eq!(model_463e50(1, 2, &mut log), (2, 0));
        assert_eq!(model_463e50(1, -1, &mut log), (2, 0));
        // mode 3: out=1, return 2, no work.
        assert_eq!(model_463e50(3, 0, &mut log), (2, 1));
        // other modes: out=0.
        assert_eq!(model_463e50(0, 0, &mut log), (2, 0));
        assert_eq!(model_463e50(2, 0, &mut log), (2, 0));
    }

    #[test]
    fn r627im_587a54_stream_refill() {
        let mut f = Fx587a54 {
            base: 0x1000,
            used: 2,
            size: 5,
            s12: 2,
            s16: 3,
            s24: 1,
            wide: false,
        };
        let mut conv = Vec::new();
        let mut zeros = Vec::new();
        assert_eq!(model_587a54(&mut f, 2, &mut conv, &mut zeros), 1);
        assert_eq!(conv, vec![(false, 4, 0x1008)]);
        assert!(zeros.is_empty());
        assert_eq!(f.used, 4);
        // Overflow path: v8 = 1, one unit converted, the rest zero-filled.
        conv.clear();
        assert_eq!(model_587a54(&mut f, 3, &mut conv, &mut zeros), 1);
        assert_eq!(conv, vec![(false, 2, 0x1010)]);
        assert_eq!(zeros, vec![(16, 8)]);
        assert_eq!(f.used, 7);
        // used >= size -> -1, state unchanged.
        let used_before = f.used;
        conv.clear();
        zeros.clear();
        assert_eq!(model_587a54(&mut f, 1, &mut conv, &mut zeros), -1);
        assert!(conv.is_empty());
        assert!(zeros.is_empty());
        assert_eq!(f.used, used_before);
        // Exact fill (new used == size): v8 == a2 -> zero count 0.
        let mut g = Fx587a54 {
            base: 0x2000,
            used: 4,
            size: 5,
            s12: 0,
            s16: 1,
            s24: 0,
            wide: true,
        };
        conv.clear();
        zeros.clear();
        assert_eq!(model_587a54(&mut g, 1, &mut conv, &mut zeros), 1);
        assert_eq!(conv, vec![(true, 1, 0x2004)]);
        assert_eq!(zeros, vec![(0, 2)]);
    }

    #[test]
    fn r627im_4ec520_filters_four_dword_records() {
        assert_eq!(R627IM_4EC520_ARR_OFF, 0x20010);
        assert_eq!(R627IM_4EC520_HEAD_OFF, 0x10);
        assert_eq!(R627IM_4EC520_LIMIT_RESET, 4095);
        assert_eq!(R627IM_4EC520_COUNT_OFF, 0x0C);
        assert_eq!(R627IM_4EC520_LIMIT_OFF, 0x04);
        fn model(count: &mut u32, limit: &mut u32, arr: &mut Vec<u32>, log: &mut Vec<String>) {
            if *count == 0 {
                return;
            }
            log.push("469170(1,ptr)".to_string());
            log.push("534040".to_string());
            log.push(format!("455C30({},+0x10,+0x20010)", *count >> 2));
            let mut i: u32 = 0;
            while i < *count {
                if arr[i as usize] <= *limit {
                    i += 4;
                } else {
                    let len = (*count - i - 4) as usize;
                    let src = (i + 4) as usize;
                    for k in 0..len {
                        arr[i as usize + k] = arr[src + k];
                    }
                    *count -= 4;
                }
            }
            *limit = 4095;
        }
        let mut arr: Vec<u32> = vec![5, 1, 1, 1, 9, 2, 2, 2, 3, 3, 3, 3, 9, 4, 4, 4];
        let mut count = 16u32;
        let mut limit = 6u32;
        let mut log = Vec::new();
        model(&mut count, &mut limit, &mut arr, &mut log);
        assert_eq!(count, 8);
        assert_eq!(&arr[..8], &[5, 1, 1, 1, 3, 3, 3, 3]);
        assert_eq!(limit, 4095);
        assert_eq!(log.len(), 3);
        // count == 0: early return, limit untouched.
        let mut c0 = 0u32;
        let mut l0 = 7u32;
        let mut a0 = vec![9u32, 9, 9, 9];
        let mut log0 = Vec::new();
        model(&mut c0, &mut l0, &mut a0, &mut log0);
        assert_eq!((c0, l0), (0, 7));
        assert!(log0.is_empty());
        // all records kept.
        let mut arr2 = vec![1u32, 2, 3, 4, 5, 6, 7, 8];
        let mut c2 = 8u32;
        let mut l2 = 100u32;
        let mut log2 = Vec::new();
        model(&mut c2, &mut l2, &mut arr2, &mut log2);
        assert_eq!(c2, 8);
        assert_eq!(arr2, vec![1, 2, 3, 4, 5, 6, 7, 8]);
        // A first-record drop shifts everything left by one record.
        let mut arr3 = vec![9u32, 1, 2, 3, 4, 5, 6, 7];
        let mut c3 = 8u32;
        let mut l3 = 5u32;
        let mut log3 = Vec::new();
        model(&mut c3, &mut l3, &mut arr3, &mut log3);
        assert_eq!(c3, 4);
        assert_eq!(&arr3[..4], &[4, 5, 6, 7]);
    }

    #[test]
    fn r627im_4863f0_ui_handler_install() {
        assert_eq!(R627IM_4863F0_TABLE, 0x0072_6EF0);
        assert_eq!(R627IM_4863F0_TABLE_BYTES, 1200);
        assert_eq!(R627IM_4863F0_TABLE0_DUMP, [0; 7]);
        assert_eq!(R627IM_4863F0_7273A0_DUMP, [0; 7]);
        assert_eq!(R627IM_4863F0_7273A4_DUMP, [0; 7]);
        assert_eq!(R627IM_4863F0_7273A8_DUMP, [0; 7]);
        assert_eq!(R627IM_4863F0_7274B0_DUMP, [0; 7]);
        assert_eq!(R627IM_4863F0_7274B4_DUMP, [0; 7]);
        assert_eq!(R627IM_4863F0_CB_FILE_LIST, 0x0048_6060);
        assert_eq!(R627IM_4863F0_CB_DESC, 0x0048_5FD0);
        assert_eq!(R627IM_4863F0_CB_DELETE, 0x0048_5F20);
        assert_eq!(R627IM_4863F0_CB_LOADNOW, 0x0048_5B80);

        struct Fx4863f0 {
            g7273a8: u32,
            g7274b0: u32,
            g7274b4: u32,
            slots: Vec<(u32, u32, u32)>,
            log: Vec<String>,
        }
        fn model(found: &dyn Fn(&str) -> Option<u32>, f: &mut Fx4863f0) -> i32 {
            f.log.push("547C8C(726ef0,1200)".to_string());
            if let Some(p) = found("FILE_LIST") {
                f.g7273a8 = p;
                f.slots.push((p, 0x80, 0x0048_6060));
            }
            if let Some(p) = found("DESCRIPTION_BOX") {
                f.slots.push((p, 0x70, 0x0048_5FD0));
            }
            if let Some(p) = found("DELETE_FILE") {
                f.g7274b0 = p;
                f.slots.push((p, 0x84, 0x0048_5F20));
            }
            if let Some(p) = found("loadnow") {
                f.g7274b4 = p;
                f.slots.push((p, 0x84, 0x0048_5B80));
            }
            f.log.push("486500(rp4)".to_string());
            f.log.push("7273a0=0".to_string());
            f.log.push("7273a4=0".to_string());
            f.log.push("485AD0".to_string());
            f.log.push("4860C0".to_string());
            0
        }
        let mut f = Fx4863f0 {
            g7273a8: 0,
            g7274b0: 0,
            g7274b4: 0,
            slots: Vec::new(),
            log: Vec::new(),
        };
        let all = |nm: &str| -> Option<u32> {
            match nm {
                "FILE_LIST" => Some(0x1000),
                "DESCRIPTION_BOX" => Some(0x2000),
                "DELETE_FILE" => Some(0x3000),
                "loadnow" => Some(0x4000),
                _ => None,
            }
        };
        assert_eq!(model(&all, &mut f), 0);
        assert_eq!(
            f.slots,
            vec![
                (0x1000, 0x80, 0x0048_6060),
                (0x2000, 0x70, 0x0048_5FD0),
                (0x3000, 0x84, 0x0048_5F20),
                (0x4000, 0x84, 0x0048_5B80)
            ]
        );
        assert_eq!((f.g7273a8, f.g7274b0, f.g7274b4), (0x1000, 0x3000, 0x4000));
        assert_eq!(f.log.len(), 6);
        assert_eq!(f.log[1], "486500(rp4)");
        // No objects found: globals stay 0 but the trailing calls still run.
        let mut g = Fx4863f0 {
            g7273a8: 0,
            g7274b0: 0,
            g7274b4: 0,
            slots: Vec::new(),
            log: Vec::new(),
        };
        assert_eq!(model(&|_| None, &mut g), 0);
        assert!(g.slots.is_empty());
        assert_eq!((g.g7273a8, g.g7274b0, g.g7274b4), (0, 0, 0));
        assert_eq!(g.log.len(), 6);
    }

    #[test]
    fn r627im_54b4f4_counter_gated_audio() {
        assert_eq!(R627IM_54B4F4_COUNTER_LIMIT, 500);
        assert_eq!(
            R627IM_54B4F4_COUNTER_DUMP
                .iter()
                .filter(|&&c| c >= 500)
                .count(),
            6
        );
        assert_eq!(R627IM_54B4F4_COUNTER_DUMP[5], 0);
        assert_eq!(R627IM_54B4F4_FLAG_9F0353_DUMP, [1; 7]);
        assert_eq!(R627IM_54B4F4_9E7790_DUMP, [0; 7]);
        assert_eq!(R627IM_54B4F4_9E7390_DUMP, [0; 7]);
        assert_eq!(R627IM_54B4F4_HOOK_9F0354_DUMP, [0x0057_B220; 7]);
        fn model(result: u32, counter: &mut u32, flag: bool, log: &mut Vec<String>) -> u32 {
            *counter += 1;
            if *counter >= 500 {
                return result;
            }
            let v4 = result.wrapping_mul(2);
            if flag {
                log.push(format!("54B360({result})"));
                log.push(format!("hook({v4})"));
                log.push("567F40".to_string());
                log.push("54B3A4".to_string());
            } else {
                log.push("568110".to_string());
                log.push(format!("hook({v4})"));
                log.push("567F40".to_string());
                log.push("568140".to_string());
                log.push("v6(127,127)".to_string());
                log.push("v7[0]".to_string());
            }
            result
        }
        // Dump state: every counter is already >= 500 -> returns input unchanged.
        for d in 0..7 {
            let mut c = R627IM_54B4F4_COUNTER_DUMP[d];
            let mut log = Vec::new();
            assert_eq!(model(0x1234, &mut c, true, &mut log), 0x1234);
            assert_eq!(c, R627IM_54B4F4_COUNTER_DUMP[d] + 1);
            if d == 5 {
                assert_eq!(log.len(), 4);
                assert_eq!(log[1], "hook(9320)");
            } else {
                assert!(log.is_empty());
            }
        }
        // 499 -> 500 still short-circuits.
        let mut c = 499u32;
        let mut log = Vec::new();
        assert_eq!(model(9, &mut c, true, &mut log), 9);
        assert!(log.is_empty());
        // counter 0, flag=1: 54B360 / hook(2*result) / 567F40 / 54B3A4.
        let mut c = 0u32;
        log.clear();
        assert_eq!(model(9, &mut c, true, &mut log), 9);
        assert_eq!(c, 1);
        assert_eq!(log.len(), 4);
        assert_eq!(log[1], "hook(18)");
        // flag=0: 568110 / hook / 567F40 / 568140 / v6(127,127) / v7[0].
        let mut c = 0u32;
        log.clear();
        model(9, &mut c, false, &mut log);
        assert_eq!(log.len(), 6);
        assert_eq!(log[0], "568110");
        assert_eq!(log[4], "v6(127,127)");
    }

    #[test]
    fn r627im_47fb20_row_copy_and_mask_calls() {
        assert_eq!(R627IM_47FB20_726BB4_DUMP, [0; 7]);
        assert_eq!(R627IM_47FB20_7C471C_DUMP, [1; 7]);
        assert_eq!(R627IM_47FB20_MASK_DUMP, [0x3F; 7]);
        assert_eq!(R627IM_47FB20_ROW_BYTES, 0x40);
        assert_eq!(R627IM_47FB20_ROW_STRIDE, 136);
        assert_eq!(R627IM_47FB20_SRC_OFF, 0x48);
        assert_eq!(R627IM_47FB20_DST, 0x0072_67B4);
        assert_eq!(R627IM_47FB20_SRC, 0x007C_3E88);
        assert_eq!(R627IM_47FB20_MASK, 0x007C_3EC8);
        assert_eq!(0x3Fu32.count_ones(), 6);

        fn model(
            block: u32,
            count: u32,
            masks: &[u32],
            table: &[u32; 16],
            log: &mut Vec<(u32, u32, u32, u32)>,
        ) {
            if block != 0 {
                return;
            }
            for i in 0..count {
                log.push((0, i, 0x40, 0x007C_3E88 + 136 * i + 0x48));
                for j in 0..8u32 {
                    if masks[i as usize] & (1 << j) != 0 {
                        let arg = table[(i * 8 + j) as usize];
                        log.push((1, i, j, arg));
                        log.push((0, i, j, arg));
                    }
                }
            }
        }
        let masks = [0x3Fu32];
        let table = [0u32; 16];
        let mut log = Vec::new();
        model(0, 1, &masks, &table, &mut log);
        assert_eq!(log[0], (0, 0, 0x40, 0x007C_3E88 + 0x48));
        assert_eq!(log.len(), 1 + 12);
        assert_eq!(log[1], (1, 0, 0, 0));
        assert_eq!(log[2], (0, 0, 0, 0));
        assert_eq!(log[11], (1, 0, 5, 0));
        assert_eq!(log[12], (0, 0, 5, 0));
        // 726BB4 != 0: the whole body is skipped.
        log.clear();
        model(1, 1, &masks, &table, &mut log);
        assert!(log.is_empty());
        // mask 1 -> only bit 0 -> one pair of calls.
        log.clear();
        model(0, 1, &[1u32], &table, &mut log);
        assert_eq!(log.len(), 3);
        // mask 0 -> copy only.
        log.clear();
        model(0, 1, &[0u32], &table, &mut log);
        assert_eq!(log.len(), 1);
        // two rows, 7267B8 first: table values reach the calls unchanged.
        let table2 = [7u32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        log.clear();
        model(0, 2, &[1u32, 0u32], &table2, &mut log);
        assert_eq!(log[1], (1, 0, 0, 7));
        assert_eq!(log[2], (0, 0, 0, 7));
        assert_eq!(log[3], (0, 1, 0x40, 0x007C_3E88 + 136 + 0x48));
        assert_eq!(log.len(), 4);
    }

    #[test]
    fn r627im_54d850_magic_and_fallback() {
        assert_eq!(R627IM_54D850_MAGIC, 2053);
        assert_eq!(R627IM_54D850_MAGIC, 0x805);
        assert_eq!(R627IM_54D850_5C4308_DUMP, [0; 7]);
        assert_eq!(R627IM_54D850_5C4284_DUMP, [0; 7]);
        assert_eq!(R627IM_54D850_5C430C_DUMP, [0; 7]);
        fn model(
            probe1: i32,
            ok300: i32,
            g308: bool,
            b4284: bool,
            probe2: i32,
            log: &mut Vec<String>,
        ) -> u32 {
            let mut v15 = 0u32;
            if probe1 != 0 {
                if ok300 != 0 {
                    log.push("567B10".to_string());
                    return v15;
                } else {
                    log.push("567900".to_string());
                    log.push("*a2=0".to_string());
                }
            } else if g308 && b4284 && probe2 != 0 {
                log.push("567B10".to_string());
                log.push("call_5C4308".to_string());
                log.push("*a3=*[5C430C]".to_string());
                return 0;
            }
            v15
        }
        // Captured guards: 5C4308 == 0 / 5C4284 == 0 -> the second branch cannot run.
        let mut log = Vec::new();
        assert_eq!(model(0, 0, false, false, 1, &mut log), 0);
        assert!(log.is_empty());
        // probe1 != 0 and 567300 returns 0: release, clear *a2 and *a3.
        log.clear();
        model(1, 0, false, false, 0, &mut log);
        assert_eq!(log, vec!["567900".to_string(), "*a2=0".to_string()]);
        // probe1 != 0 and 567300 returns nonzero: 567B10 and return v15 == 0.
        log.clear();
        assert_eq!(model(1, 1, false, false, 0, &mut log), 0);
        assert_eq!(log, vec!["567B10".to_string()]);
        // Synthetic fallback: all three guards true -> hook + 5C430C read.
        log.clear();
        model(0, 0, true, true, 1, &mut log);
        assert_eq!(log.len(), 3);
        assert_eq!(log[1], "call_5C4308");
        // Guard 5C4284 == 0 blocks the fallback.
        log.clear();
        model(0, 0, true, false, 1, &mut log);
        assert!(log.is_empty());
    }

    #[test]
    fn r627im_5514d0_mode_bits_and_queue() {
        assert_eq!(R627IM_5514D0_9E94F0_DUMP, [0; 7]);
        assert_eq!(R627IM_5514D0_9E94F4_DUMP, [0; 7]);
        assert_eq!(R627IM_5514D0_MODE_OFF, 0x54);
        assert_eq!(R627IM_5514D0_QUEUE_LIMIT_OFF, 0x08);
        assert_eq!(R627IM_5514D0_QUEUE_FLAG_OFF, 0x10);
        fn classify(v2: u32, flag: &mut u8) {
            if v2 >= 16 {
                if v2 > 16 {
                    if v2 >= 24 {
                        if v2 > 24 {
                            if v2 == 32 {
                                *flag |= R627IM_5514D0_FLAG_10;
                            }
                        } else {
                            *flag |= R627IM_5514D0_FLAG_8;
                        }
                    }
                } else {
                    *flag |= R627IM_5514D0_FLAG_4;
                }
            } else if v2 >= 8 {
                if v2 > 8 {
                    if v2 == 15 {
                        *flag |= R627IM_5514D0_FLAG_2;
                    }
                } else {
                    *flag |= R627IM_5514D0_FLAG_1;
                }
            }
        }
        for (v, expect) in [
            (0u32, 0u8),
            (7, 0),
            (8, 1),
            (9, 0),
            (14, 0),
            (15, 2),
            (16, 4),
            (17, 0),
            (23, 0),
            (24, 8),
            (25, 0),
            (31, 0),
            (32, 0x10),
            (33, 0),
            (64, 0),
        ] {
            let mut f = 0u8;
            classify(v, &mut f);
            assert_eq!(f, expect, "v2={v}");
        }
        // mode == 16 -> sum of three 54F6D0 calls; other modes -> low byte.
        fn mode_value(mode: u32, parts: [u32; 3]) -> u32 {
            if mode == 16 {
                parts[0] + parts[1] + parts[2]
            } else {
                mode & 0xFF
            }
        }
        assert_eq!(mode_value(16, [4, 4, 8]), 16);
        let mut f = 0u8;
        classify(mode_value(16, [4, 4, 8]), &mut f);
        assert_eq!(f, 4);
        assert_eq!(mode_value(16, [10, 10, 12]), 32);
        f = 0;
        classify(mode_value(16, [10, 10, 12]), &mut f);
        assert_eq!(f, 0x10);
        assert_eq!(mode_value(0x18, [0, 0, 0]), 0x18);
        assert_eq!(mode_value(0x100 | 8, [0, 0, 0]), 8);

        fn queue(flag: bool, limit: u32, counter: &mut u32, log: &mut Vec<String>) -> u32 {
            if flag && *counter < limit {
                log.push(format!("54F6F0(counter={})", *counter));
                *counter += 1;
                return 1;
            }
            if !flag || *counter < limit {
                *counter += 1;
                return 1;
            }
            0
        }
        // Dump state: counter 0. a2 == 0 -> 1 without touching the counter.
        let mut c = R627IM_5514D0_9E94F0_DUMP[0];
        let mut log = Vec::new();
        assert_eq!(queue(true, 3, &mut c, &mut log), 1);
        assert_eq!(c, 1);
        assert_eq!(log, vec!["54F6F0(counter=0)".to_string()]);
        // flag != 0 and counter >= limit -> 0, no increment.
        let mut c = 3u32;
        log.clear();
        assert_eq!(queue(true, 3, &mut c, &mut log), 0);
        assert_eq!(c, 3);
        assert!(log.is_empty());
        // flag == 0 -> increment without 54F6F0 even at the limit.
        let mut c = 3u32;
        log.clear();
        assert_eq!(queue(false, 3, &mut c, &mut log), 1);
        assert_eq!(c, 4);
        assert!(log.is_empty());
        // counter below limit with flag -> callback with old counter then ++.
        let mut c = 2u32;
        log.clear();
        assert_eq!(queue(true, 3, &mut c, &mut log), 1);
        assert_eq!(c, 3);
        assert_eq!(log, vec!["54F6F0(counter=2)".to_string()]);
    }

    #[test]
    fn r627im_587c50_stream_refill_with_callback() {
        assert_eq!(R627IM_587C50_5C8F8C_DUMP, [0; 7]);
        #[derive(Clone)]
        struct Fx587c50 {
            base: u32,
            limit: u32,
            used: u32,
            s12: u8,
            s16: u8,
            flag: u32,
            s24: u8,
        }
        fn model(
            f: &mut Fx587c50,
            mut a2: i32,
            mut dst: u32,
            refill: &mut dyn FnMut() -> bool,
            log: &mut Vec<String>,
        ) -> i32 {
            if f.base == 0 {
                return -1;
            }
            if a2 <= 0 {
                return 1;
            }
            loop {
                while f.used < f.limit {
                    let mut v6 = f.limit - f.used;
                    if (a2 as u32) < v6 {
                        v6 = a2 as u32;
                    }
                    let wide = f.flag != 0;
                    log.push(format!(
                        "conv(wide={},count={},src={:#x},dst={:#x})",
                        wide,
                        v6 << f.s24,
                        f.base + (f.used << f.s12),
                        dst
                    ));
                    f.used += v6;
                    a2 -= v6 as i32;
                    dst += v6 << f.s16;
                    if a2 <= 0 {
                        return 1;
                    }
                }
                if refill() && f.base != 0 {
                    f.used = 0;
                } else {
                    log.push(format!(
                        "memset(dst={dst:#x},count={})",
                        (a2 as u32) << f.s16
                    ));
                    f.used = 0;
                    f.limit = 0;
                    return 1;
                }
            }
        }
        let mk = || Fx587c50 {
            base: 0x1000,
            limit: 4,
            used: 1,
            s12: 2,
            s16: 3,
            flag: 0,
            s24: 1,
        };
        // null base -> -1.
        let mut f = mk();
        f.base = 0;
        let mut log = Vec::new();
        assert_eq!(model(&mut f, 2, 0x100, &mut || true, &mut log), -1);
        assert!(log.is_empty());
        // a2 <= 0 -> 1, no work.
        let mut f = mk();
        assert_eq!(model(&mut f, 0, 0x100, &mut || true, &mut log), 1);
        assert_eq!(model(&mut f, -3, 0x100, &mut || true, &mut log), 1);
        assert!(log.is_empty());
        // 2 units from used=1: count=4, src=base+(1<<2)=0x1004.
        let mut f = mk();
        log.clear();
        assert_eq!(model(&mut f, 2, 0x100, &mut || true, &mut log), 1);
        assert_eq!(f.used, 3);
        assert_eq!(log.len(), 1);
        assert_eq!(log[0], "conv(wide=false,count=4,src=0x1004,dst=0x100)");
        // Cross the limit: consume 3 then refill callback returns success.
        let mut f = mk();
        log.clear();
        assert_eq!(model(&mut f, 5, 0x100, &mut || true, &mut log), 1);
        assert_eq!(log.len(), 2);
        assert_eq!(log[0], "conv(wide=false,count=6,src=0x1004,dst=0x100)");
        assert_eq!(log[1], "conv(wide=false,count=4,src=0x1000,dst=0x118)");
        assert_eq!(f.used, 2);
        // Refill callback reports failure -> zero-fill remaining and reset.
        let mut f = mk();
        log.clear();
        assert_eq!(model(&mut f, 5, 0x100, &mut || false, &mut log), 1);
        assert_eq!(log.len(), 2);
        assert_eq!(log[1], "memset(dst=0x118,count=16)");
        assert_eq!((f.used, f.limit), (0, 0));
        // Wide path uses flag 0x14 != 0.
        let mut f = mk();
        f.flag = 1;
        log.clear();
        model(&mut f, 2, 0x100, &mut || true, &mut log);
        assert_eq!(log[0], "conv(wide=true,count=4,src=0x1004,dst=0x100)");
    }

    #[test]
    fn r627im_513e80_string_copy_mode() {
        assert_eq!(R627IM_513E80_BUF1, 0x007C_3C1C);
        assert_eq!(R627IM_513E80_BUF2, 0x007C_3C3C);
        assert_eq!(R627IM_513E80_LEN1, 0x20);
        assert_eq!(R627IM_513E80_LEN2, 8);
        assert_eq!(R627IM_513E80_BUF1_DUMP, [0; 7]);
        assert_eq!(R627IM_513E80_BUF2_DUMP, [0; 7]);
        fn model(a1: i32, s0: &str, s1: &str, ret050: i32, log: &mut Vec<String>) -> (i32, u8) {
            let mut out = 0u8;
            if a1 == 1 {
                if !s0.is_empty() && !s1.is_empty() {
                    log.push(format!("54D020(7c3c1c,{s0:?},32)"));
                    log.push(format!("54D020(7c3c3c,{s1:?},8)"));
                    let v9 = 0x77i32;
                    if ret050 == 0 {
                        log.push("547C8C(7c3c3c,8)".to_string());
                    }
                    log.push("4C1EA0".to_string());
                    return (v9, out);
                }
                return (0, out);
            }
            if a1 == 3 {
                out = 1;
            }
            (0, out)
        }
        let mut log = Vec::new();
        assert_eq!(model(1, "abc", "xy", 0, &mut log), (0x77, 0));
        assert_eq!(
            log,
            vec![
                "54D020(7c3c1c,\"abc\",32)".to_string(),
                "54D020(7c3c3c,\"xy\",8)".to_string(),
                "547C8C(7c3c3c,8)".to_string(),
                "4C1EA0".to_string()
            ]
        );
        // 469050 != 0 -> the 8-byte clear is skipped.
        log.clear();
        assert_eq!(model(1, "abc", "xy", 1, &mut log), (0x77, 0));
        assert_eq!(log.len(), 3);
        assert_eq!(log[2], "4C1EA0");
        // Empty either string -> return 0 and do nothing.
        log.clear();
        assert_eq!(model(1, "", "xy", 0, &mut log), (0, 0));
        assert_eq!(model(1, "abc", "", 0, &mut log), (0, 0));
        assert!(log.is_empty());
        // mode 3 -> *a2 = 1, return 0; other modes -> 0.
        assert_eq!(model(3, "", "", 0, &mut log), (0, 1));
        assert_eq!(model(2, "a", "b", 0, &mut log), (0, 0));
        assert!(log.is_empty());
    }

    #[test]
    fn r627im_57a96c_sample_interpolation() {
        assert_eq!(R627IM_57A96C_WORD_OFF, 0x0E);
        assert_eq!(R627IM_57A96C_FLAG_OFF, 0x11);
        assert_eq!(R627IM_57A96C_NEXT_IDX_OFF, 0x12);
        #[derive(Clone)]
        struct Fx57a96c {
            idx: i32,
            phase: u32,
            step: u32,
            saved: u16,
            flag: u8,
            next_idx: i8,
        }
        fn model(
            f: &mut Fx57a96c,
            a2: i32,
            samples: &[i16],
            out: &mut Vec<u16>,
            dst: &mut i32,
            base: usize,
            mix: &mut dyn FnMut(i32, u32) -> u32,
        ) -> i32 {
            let mut v4 = *dst;
            if f.flag != 0 {
                out[(v4 - 1) as usize] = f.saved;
                v4 -= 1;
            }
            let v6 = a2 - 1;
            if a2 != 1 {
                let new_v14 = mix(v6, f.phase);
                f.phase = new_v14 >> 16;
            }
            let s0 = samples[f.idx as usize] as i32;
            let s1 = samples[(f.idx as usize) + 1] as i32;
            let t1 = (((0xFFFFu32 - f.phase) as i32).wrapping_mul(s0) as u32) >> 16;
            let t2 = (s1.wrapping_mul(f.phase as i32) as u32) >> 16;
            let slot = base + (2 * v6) as usize;
            if out.len() <= slot {
                out.resize(slot + 1, 0);
            }
            out[slot] = t1.wrapping_add(t2) as u16;
            f.saved = samples[(f.idx as usize) + 1] as u16;
            let v8 = f.step.wrapping_add(f.phase);
            let _ = v4;
            f.phase = v8;
            let result = f.next_idx as i32;
            f.idx = result;
            f.flag = 1;
            result
        }
        let samples = [100i16, 200, 300, 400];
        let mut f = Fx57a96c {
            idx: 0,
            phase: 0x4000,
            step: 0x4000,
            saved: 0,
            flag: 0,
            next_idx: 2,
        };
        let mut out = vec![0u16; 8];
        let mut dst = 1i32;
        let mut mix = |_v6: i32, _phase: u32| -> u32 { 0 };
        // phase=0.25 -> (0.75*100) + (0.25*200) = 75 + 50 = 125? integer >>16 gives 74 + 50 = 124.
        assert_eq!(
            model(&mut f, 1, &samples, &mut out, &mut dst, 2, &mut mix),
            2
        );
        assert_eq!(out[2], 124);
        assert_eq!(f.saved, 200);
        assert_eq!(f.phase, 0x8000);
        assert_eq!(f.idx, 2);
        assert_eq!(f.flag, 1);
        // Second call: flag=1 writes the pending word at dst-1, then a fresh
        // interpolation at idx=2 (samples 300/400) with phase 0.5.
        assert_eq!(
            model(&mut f, 1, &samples, &mut out, &mut dst, 2, &mut mix),
            2
        );
        assert_eq!(out[0], 200);
        // The weight is (0xFFFF-phase), not (0x10000-phase): 0x7FFF*300>>16
        // = 149, plus 0x8000*400>>16 = 200, gives 349 (not the rounded 350).
        assert_eq!(out[2], 349);
        assert_eq!(f.saved, 400);
        assert_eq!(f.phase, 0xC000);
        // a2 != 1: 582A90 is invoked and its v14[0] >> 16 becomes the phase.
        let mut g = Fx57a96c {
            idx: 0,
            phase: 0x4000,
            step: 0x4000,
            saved: 0,
            flag: 0,
            next_idx: -1,
        };
        let mut out2 = vec![0u16; 8];
        let mut dst2 = 1i32;
        let mut seen = (0i32, 0u32);
        let mut mix2 = |v6: i32, phase: u32| -> u32 {
            seen = (v6, phase);
            0x4000_0000u32 + 0x10000
        };
        assert_eq!(
            model(&mut g, 2, &samples, &mut out2, &mut dst2, 2, &mut mix2),
            -1
        );
        assert_eq!(seen, (1, 0x4000));
        assert_eq!(g.phase, 0x8001);
        // Only slot base+2*(a2-1) = 4 is written; neighbours stay zero.
        assert_eq!(out2[0], 0);
        assert_eq!(out2[3], 0);
        assert_eq!(out2[5], 0);
        assert_eq!(out2[4], {
            let t1 = (((0xFFFFu32 - 0x4001) as i32).wrapping_mul(100) as u32) >> 16;
            let t2 = (200i32.wrapping_mul(0x4001) as u32) >> 16;
            t1.wrapping_add(t2) as u16
        });
        assert_eq!(g.idx, -1);
        assert_eq!(g.saved, 200);
    }

    #[test]
    fn r627im_446200_x87_lerp_limit64() {
        assert_eq!(R627IM_593055_BITS, 0x3C80_0000);
        assert_eq!(f32::from_bits(R627IM_593055_BITS), 0.015625);
        assert_eq!(R627IM_593059_BITS, 0x3D00_0000);
        assert_eq!(f32::from_bits(R627IM_593059_BITS), 0.03125);
        let lut_a: Vec<f32> = R627IM_5B0508_BITS
            .iter()
            .map(|&b| f32::from_bits(b))
            .collect();
        assert_eq!(lut_a, vec![1.5, 0.3, 1.45, 1.45]);
        let lut_b: Vec<f32> = R627IM_5B0518_BITS
            .iter()
            .map(|&b| f32::from_bits(b))
            .collect();
        assert_eq!(lut_b, vec![0.25, 0.125, 0.175, -1.0]);
        assert_eq!(R627IM_446200_LIMIT, 64);
        assert_eq!(R627IM_446_6711A0_DUMP, [0; 7]);
        assert_eq!(R627IM_446_6760CC_DUMP, [0; 7]);
        assert_eq!(R627IM_446_6760C4_DUMP, [0; 7]);
        assert_eq!(R627IM_446_6760C8_DUMP, [0; 7]);

        let mut f = Fx446 {
            counter: 0,
            idx: 0,
            c4: 0.0,
            c8: 0.0,
        };
        let mut log = Vec::new();
        // a1=0, counter 0 -> x=0 -> both lanes stay 0, counter -> 1.
        assert_eq!(model_446(false, 0, &mut f, &mut log), 0);
        assert_eq!((f.counter, f.c4, f.c8), (1, 0.0, 0.0));
        // counter 1 -> x=0.015625.
        model_446(false, 0, &mut f, &mut log);
        assert_eq!(f.counter, 2);
        assert_eq!(f.c4, 1.5 * 0.015625 + 0.984375 * 0.0);
        assert_eq!(f.c8, 0.25 * 0.015625 + 0.984375 * 0.0);
        // counter 2 -> x=0.03125; both lanes lerp from the previous value.
        model_446(false, 0, &mut f, &mut log);
        assert_eq!(f.counter, 3);
        assert_eq!(f.c4, 1.5 * 0.03125 + 0.96875 * 0.0234375);
        assert_eq!(f.c8, 0.25 * 0.03125 + 0.96875 * 0.00390625);
        // a1 != 0 -> counter reset, lane index advances mod 4.
        model_446(false, 1, &mut f, &mut log);
        assert_eq!((f.counter, f.idx), (0, 1));
        assert_eq!(log, vec![0, 0, 0, 1]);
        // Next a1=0 uses lane 1 with x=0 -> lanes unchanged, counter -> 1.
        let (c4, c8) = (f.c4, f.c8);
        model_446(false, 0, &mut f, &mut log);
        assert_eq!((f.counter, f.c4, f.c8), (1, c4, c8));
        // counter at the limit: x clamps to 1.0, counter stays at 64.
        let mut f = Fx446 {
            counter: 64,
            idx: 0,
            c4: 0.0,
            c8: 0.0,
        };
        model_446(false, 0, &mut f, &mut log);
        assert_eq!((f.counter, f.c4, f.c8), (64, 1.5, 0.25));
        // idx wraps 3 -> 0 on a1 != 0.
        let mut f = Fx446 {
            counter: 5,
            idx: 3,
            c4: 0.0,
            c8: 0.0,
        };
        model_446(false, 7, &mut f, &mut log);
        assert_eq!((f.counter, f.idx), (0, 0));
    }

    #[test]
    fn r627im_465b90_state_machine() {
        assert_eq!(
            R627IM_465B90_JT_DUMP,
            [[0x0046_5C50, 0x0046_5BC3, 0x0046_5C32, 0x0046_5C49]; 7]
        );
        assert_eq!(R627IM_465B90_6824B8_DUMP, [0; 7]);
        assert_eq!(R627IM_465B90_676170_DUMP, [0; 7]);
        assert_eq!(R627IM_465B90_676188_DUMP, [0; 7]);
        assert_eq!(R627IM_465B90_STATE_OFF, 0x58);
        fn model(
            state: &mut u32,
            g676170: u32,
            g676188: u32,
            g7c4ce0: u32,
            g5b06b0: u32,
            ret463ce0: i32,
            log: &mut Vec<String>,
        ) -> i32 {
            log.push("506050".to_string());
            log.push("463D00".to_string());
            match *state {
                1 => {
                    if g676170 != 0 {
                        *state = 2;
                        if g676188 != 0xFFFF_FFFF && g676188 < 3 {
                            log.push("463DB0(27,0)".to_string());
                            log.push(format!("463DB0({},0)", 34 - g676188));
                            if g7c4ce0 != g5b06b0 {
                                log.push("463DB0(29,0)".to_string());
                            }
                        }
                    } else {
                        *state = 0;
                    }
                    log.push("452880".to_string());
                }
                2 => {
                    if ret463ce0 != 0 {
                        *state = 3;
                    }
                }
                3 => {
                    *state = 0;
                }
                _ => return 0,
            }
            0
        }
        // Dump: 676170 == 0 -> state 1 goes to 0 and calls 452880.
        let mut s = 1u32;
        let mut log = Vec::new();
        model(&mut s, 0, 0, 1, 11, 0, &mut log);
        assert_eq!(s, 0);
        assert_eq!(log, vec!["506050", "463D00", "452880"]);
        // 676170 != 0, 676188 == 0, 7C4CE0=1 != 5B06B0=11 -> 27, 34, 29.
        let mut s = 1u32;
        log.clear();
        model(&mut s, 1, 0, 1, 11, 0, &mut log);
        assert_eq!(s, 2);
        assert_eq!(
            log,
            vec![
                "506050".to_string(),
                "463D00".to_string(),
                "463DB0(27,0)".to_string(),
                "463DB0(34,0)".to_string(),
                "463DB0(29,0)".to_string(),
                "452880".to_string()
            ]
        );
        // 676188 == 2 -> 34 - 2 = 32; 7C4CE0 == 5B06B0 -> no 29.
        let mut s = 1u32;
        log.clear();
        model(&mut s, 1, 2, 11, 11, 0, &mut log);
        assert_eq!(s, 2);
        assert_eq!(log[3], "463DB0(32,0)");
        assert_eq!(log.len(), 5);
        // 676188 == 3 (not < 3) -> no 463DB0 calls, still state 2 + 452880.
        let mut s = 1u32;
        log.clear();
        model(&mut s, 1, 3, 1, 11, 0, &mut log);
        assert_eq!(s, 2);
        assert_eq!(log.len(), 3);
        // 676188 == -1 -> skipped.
        let mut s = 1u32;
        log.clear();
        model(&mut s, 1, 0xFFFF_FFFF, 1, 11, 0, &mut log);
        assert_eq!(s, 2);
        assert_eq!(log.len(), 3);
        // state 2: 463CE0 nonzero -> 3; zero -> stays 2.
        let mut s = 2u32;
        log.clear();
        model(&mut s, 0, 0, 1, 11, 1, &mut log);
        assert_eq!(s, 3);
        let mut s = 2u32;
        model(&mut s, 0, 0, 1, 11, 0, &mut log);
        assert_eq!(s, 2);
        // state 3 -> 0.
        let mut s = 3u32;
        model(&mut s, 0, 0, 1, 11, 0, &mut log);
        assert_eq!(s, 0);
        // state 0 / 4 -> default return, no state change, only the two calls.
        let mut s = 4u32;
        log.clear();
        model(&mut s, 1, 0, 1, 11, 1, &mut log);
        assert_eq!(s, 4);
        assert_eq!(log, vec!["506050", "463D00"]);
    }

    #[test]
    fn r627im_4e0890_fills_command_table() {
        assert_eq!(R627IM_4E0X_SLOTS, 19);
        assert_eq!(R627IM_4E0X_BASE_SHIFT, 28);
        fn model(slots: &[(usize, u32)], a2: u32, log: &mut Vec<String>) -> ([u32; 19], bool) {
            let mut arr = [0u32; 19];
            for i in 0..19 {
                arr[i] = 0xA000_0000 + i as u32;
            }
            let base = a2.wrapping_shl(R627IM_4E0X_BASE_SHIFT);
            for &(i, c) in slots {
                arr[i] = base.wrapping_add(c);
            }
            log.push(format!("4E04D0({a2})"));
            let nz = a2 != 0;
            log.push(format!("4E0450({nz})"));
            (arr, nz)
        }
        let mut log = Vec::new();
        let (arr, nz) = model(&R627IM_4E0890_SLOTS, 0, &mut log);
        assert!(!nz);
        assert_eq!(arr[0], 0x80FF01);
        assert_eq!(arr[1], 0x7F0001);
        assert_eq!(arr[2], 2);
        assert_eq!(arr[3], 0x102);
        assert_eq!(arr[4], 0x202);
        assert_eq!(arr[5], 0x502);
        assert_eq!(arr[6], 0x402);
        assert_eq!(arr[7], 0x302);
        assert_eq!(arr[8], 0x702);
        assert_eq!(arr[9], 0xA000_0009);
        assert_eq!(arr[10], 0x902);
        assert_eq!(arr[11], 0x802);
        assert_eq!(arr[12], 0x602);
        assert_eq!(arr[13], 0xA000_000D);
        assert_eq!(arr[18], 0xA000_0012);
        assert_eq!(R627IM_4E0890_SLOTS.len(), 12);
        // a2=1 -> base 0x10000000.
        log.clear();
        let (arr2, nz2) = model(&R627IM_4E0890_SLOTS, 1, &mut log);
        assert!(nz2);
        assert_eq!(arr2[0], 0x1000_0000 | 0x80FF01);
        assert_eq!(arr2[2], 0x1000_0002);
        assert_eq!(arr2[12], 0x1000_0602);
        // a2=3 -> base 0x30000000.
        log.clear();
        let (arr3, _) = model(&R627IM_4E0890_SLOTS, 3, &mut log);
        assert_eq!(arr3[10], 0x3000_0902);
        // slot 9 is never written (sentinel stays).
        assert_eq!(arr3[9], 0xA000_0009);
        assert_eq!(log, vec!["4E04D0(3)", "4E0450(true)"]);
    }

    #[test]
    fn r627im_4e0f40_fills_command_table() {
        fn model(slots: &[(usize, u32)], a2: u32) -> [u32; 19] {
            let mut arr = [0u32; 19];
            for i in 0..19 {
                arr[i] = 0xA000_0000 + i as u32;
            }
            let base = a2.wrapping_shl(R627IM_4E0X_BASE_SHIFT);
            for &(i, c) in slots {
                arr[i] = base.wrapping_add(c);
            }
            arr
        }
        let arr = model(&R627IM_4E0F40_SLOTS, 0);
        assert_eq!(R627IM_4E0F40_SLOTS.len(), 12);
        assert_eq!(arr[0], 0x80FF01);
        assert_eq!(arr[1], 0x7F0001);
        assert_eq!(arr[2], 0x17F0001);
        assert_eq!(arr[3], 0x180FF01);
        assert_eq!(arr[4], 2);
        assert_eq!(arr[5], 0x702);
        assert_eq!(arr[6], 0x602);
        assert_eq!(arr[7], 0xA000_0007);
        assert_eq!(arr[8], 0x102);
        assert_eq!(arr[9], 0x302);
        assert_eq!(arr[10], 0x202);
        assert_eq!(arr[11], 0x402);
        assert_eq!(arr[12], 0x502);
        assert_eq!(arr[13], 0xA000_000D);
        let arr2 = model(&R627IM_4E0F40_SLOTS, 2);
        assert_eq!(arr2[2], 0x2000_0000 | 0x17F0001);
        assert_eq!(arr2[3], 0x2000_0000 | 0x180FF01);
        assert_eq!(arr2[8], 0x2000_0102);
        assert_eq!(arr2[7], 0xA000_0007);
    }

    #[test]
    fn r627im_4e1250_fills_command_table() {
        fn model(slots: &[(usize, u32)], a2: u32) -> [u32; 19] {
            let mut arr = [0u32; 19];
            for i in 0..19 {
                arr[i] = 0xA000_0000 + i as u32;
            }
            let base = a2.wrapping_shl(R627IM_4E0X_BASE_SHIFT);
            for &(i, c) in slots {
                arr[i] = base.wrapping_add(c);
            }
            arr
        }
        let arr = model(&R627IM_4E1250_SLOTS, 0);
        assert_eq!(R627IM_4E1250_SLOTS.len(), 12);
        assert_eq!(arr[0], 0x80FF01);
        assert_eq!(arr[1], 0x7F0001);
        assert_eq!(arr[2], 0x2FF0001);
        assert_eq!(arr[3], 2);
        assert_eq!(arr[4], 0x202);
        assert_eq!(arr[5], 0xA000_0005);
        assert_eq!(arr[6], 0xA000_0006);
        assert_eq!(arr[7], 0x102);
        assert_eq!(arr[8], 0x302);
        assert_eq!(arr[9], 0x503);
        assert_eq!(arr[10], 0x802);
        assert_eq!(arr[11], 0xA000_000B);
        assert_eq!(arr[12], 0x602);
        assert_eq!(arr[13], 0x703);
        assert_eq!(arr[14], 0x303);
        assert_eq!(arr[15], 0xA000_000F);
        let arr2 = model(&R627IM_4E1250_SLOTS, 4);
        assert_eq!(arr2[2], 0x4000_0000 | 0x2FF0001);
        assert_eq!(arr2[9], 0x4000_0503);
        assert_eq!(arr2[13], 0x4000_0703);
        assert_eq!(arr2[14], 0x4000_0303);
        assert_eq!(arr2[5], 0xA000_0005);
    }

    #[test]
    fn r627im_487720_records_and_words() {
        assert_eq!(R627IM_487720_727524_DUMP, [20; 7]);
        assert_eq!(R627IM_487720_STRIDE, 276);
        assert_eq!(R627IM_487720_MAX, 20);
        assert_eq!(R627IM_487720_WORD_BASE, 2394);
        assert_eq!(R627IM_487720_WORDS_DUMP[0], 2394);
        assert_eq!(R627IM_487720_WORDS_DUMP[19], 2413);
        for i in 0..20u16 {
            assert_eq!(R627IM_487720_WORDS_DUMP[i as usize], 2394 + i);
        }
        assert_eq!(R627IM_487720_REC0_DUMP, [1, 640, 480, 32, 1]);
        assert_eq!(R627IM_487720_REC0_TEXT, b"640 x 480 x 32 (z)\0");
        assert_eq!(R627IM_487720_FMT, b"%d x %d x %d\0");
        assert_eq!(R627IM_487720_Z, b" (z)\0");
        fn model(
            idx: &mut u32,
            words: &mut [u16; 20],
            rec: &mut Option<([u32; 5], String)>,
            a1: u32,
            a2: u32,
            a3: u32,
            a4: u32,
            a5: u32,
        ) -> u32 {
            let result = *idx;
            if *idx < 20 {
                let i = *idx;
                let mut s = format!("{} x {} x {}", a2, a4, a3);
                if a5 != 0 {
                    s.push_str(" (z)");
                }
                *rec = Some(([a1, a2, a4, a3, a5], s));
                words[i as usize] = (i as u16) + 2394;
                *idx += 1;
            }
            result
        }
        let mut idx = 20u32;
        let mut words = R627IM_487720_WORDS_DUMP;
        let mut rec = None;
        assert_eq!(
            model(&mut idx, &mut words, &mut rec, 1, 640, 32, 480, 1),
            20
        );
        assert_eq!(idx, 20);
        assert!(rec.is_none());
        // Reset to 0 and build the record that is present in all seven dumps.
        idx = 0;
        words = [0; 20];
        assert_eq!(model(&mut idx, &mut words, &mut rec, 1, 640, 32, 480, 1), 0);
        assert_eq!(idx, 1);
        assert_eq!(words[0], 2394);
        let (fields, text) = rec.unwrap();
        assert_eq!(fields, R627IM_487720_REC0_DUMP);
        assert_eq!(format!("{text}\0").as_bytes(), R627IM_487720_REC0_TEXT);
        // a5 == 0: no " (z)" suffix; idx advances; word 2395.
        let mut rec2 = None;
        assert_eq!(
            model(&mut idx, &mut words, &mut rec2, 2, 800, 16, 600, 0),
            1
        );
        assert_eq!(idx, 2);
        assert_eq!(words[1], 2395);
        assert_eq!(rec2.unwrap().1, "800 x 600 x 16");
        // idx == 19: last valid record, word 2413, then idx becomes 20.
        let mut idx = 19u32;
        let mut rec3 = None;
        assert_eq!(model(&mut idx, &mut words, &mut rec3, 1, 1, 1, 1, 0), 19);
        assert_eq!(idx, 20);
        assert_eq!(words[19], 2413);
        // idx == 20 again: no write.
        assert_eq!(model(&mut idx, &mut words, &mut rec3, 1, 1, 1, 1, 0), 20);
        assert_eq!(idx, 20);
    }

    #[test]
    fn r627im_5158d0_lobbylist_dispatch() {
        assert_eq!(R627IM_5158D0_85275C_DUMP, [0; 7]);
        assert_eq!(R627IM_5158D0_853228_DUMP, [0; 7]);
        assert_eq!(R627IM_5158D0_853250_DUMP, [0; 7]);
        assert_eq!(R627IM_5158D0_853258_DUMP, [0; 7]);
        assert_eq!(R627IM_5158D0_853564_DUMP, [0; 7]);
        assert_eq!(R627IM_5158D0_85275C, 0x0085_275C);
        assert_eq!(R627IM_5158D0_NAME, 0x0059_E745);
        assert_eq!(R627IM_5158D0_CLEAR_BYTES, 832);
        assert_eq!(R627IM_5158D0_EMPTY, 0x0059_E74F);
        struct Fx5158d0 {
            g85275c: u32,
            b853250: u8,
        }
        fn model(
            found: bool,
            slot43: u32,
            byte9e: u8,
            f228: u8,
            f564: u8,
            w258: u16,
            log: &mut Vec<String>,
            out: &mut Fx5158d0,
        ) -> i32 {
            out.g85275c = 0;
            out.b853250 = 0;
            if !found {
                return 0;
            }
            if slot43 == 0 {
                return 0;
            }
            out.g85275c = 0x1000;
            log.push("547C8C(853228,832)".to_string());
            let mode = if byte9e != 0 { 2 } else { 3 };
            log.push(format!("4E5630({slot43},{mode},85275c,0)"));
            out.g85275c = 0;
            if f228 == 0 {
                return 0;
            }
            if f564 != 1 {
                return 0;
            }
            if w258 == 1 {
                log.push("515A70(59e74f,0)".to_string());
                return 0;
            }
            out.b853250 = 0;
            log.push("5163F0(0)".to_string());
            0
        }
        let mut out = Fx5158d0 {
            g85275c: 0,
            b853250: 0,
        };
        let mut log = Vec::new();
        // Dump: 853228 == 0 -> returns 0 after the 4E5630 call.
        assert_eq!(model(true, 0x77, 0, 0, 0, 0, &mut log, &mut out), 0);
        assert_eq!(
            log,
            vec![
                "547C8C(853228,832)".to_string(),
                "4E5630(119,3,85275c,0)".to_string()
            ]
        );
        assert_eq!(out.g85275c, 0);
        // Missing object or null slot 43 -> 0, no calls.
        log.clear();
        assert_eq!(model(false, 0x77, 0, 0, 0, 0, &mut log, &mut out), 0);
        assert_eq!(model(true, 0, 0, 0, 0, 0, &mut log, &mut out), 0);
        assert!(log.is_empty());
        // byte9e != 0 -> mode 2.
        log.clear();
        model(true, 0x77, 1, 0, 0, 0, &mut log, &mut out);
        assert_eq!(log[1], "4E5630(119,2,85275c,0)");
        // 853228 != 0 but 853564 != 1 -> return 0, no 515A70/5163F0.
        log.clear();
        model(true, 0x77, 0, 1, 0, 0, &mut log, &mut out);
        assert_eq!(log.len(), 2);
        // 853564 == 1, word 853258 == 1 -> 515A70("",0).
        log.clear();
        model(true, 0x77, 0, 1, 1, 1, &mut log, &mut out);
        assert_eq!(log.len(), 3);
        assert_eq!(log[2], "515A70(59e74f,0)");
        // 853258 != 1 -> clear 853250 and call 5163F0.
        log.clear();
        model(true, 0x77, 0, 1, 1, 0, &mut log, &mut out);
        assert_eq!(log.len(), 3);
        assert_eq!(log[2], "5163F0(0)");
        assert_eq!(out.b853250, 0);
    }

    #[test]
    fn r627im_429910_squared_clamp_and_special() {
        assert_eq!(R627IM_429910_LIMIT_A, 0x15F9);
        assert_eq!(R627IM_429910_LIMIT_A, 5625);
        assert_eq!(R627IM_429910_LIMIT_B, 0x2710);
        assert_eq!(R627IM_429910_LIMIT_B, 10000);
        assert_eq!(R627IM_429910_SPECIAL_A, 0x3FFF);
        assert_eq!(R627IM_429910_SPECIAL_B, 0xC000);
        assert_eq!(R627IM_429910_5CEF24_BITS_DUMP[5], 0);
        assert_eq!(R627IM_429910_5CEF24_BITS_DUMP[0], 0xC29F_7FC3);
        assert_eq!(R627IM_429910_5AE5E0_DUMP[5], 0x005C_EF84);
        assert_eq!(R627IM_429910_5AE5E0_DUMP[0], 0x0066_1DAC);
        assert_eq!(R627IM_429910_5AE5E0_X_BITS_DUMP[0], 0x3E01_8332);
        assert!((f32::from_bits(R627IM_429910_5AE5E0_X_BITS_DUMP[0]) - 0.12648f32).abs() < 1e-5);
        fn model(
            g7c4bec: u32,
            g7c4be4: u32,
            v6: u32,
            ret427: i32,
            ret350: i32,
            ret3f0: u32,
            log: &mut Vec<String>,
        ) -> (i32, u32, u32) {
            log.push("427520(a1+8,a1+0x14,off_5ae5e0)".to_string());
            if ret427 < 0 {
                return (ret427, 0, 0);
            }
            let v3 = if g7c4bec != 1 {
                log.push("429350(5cef24,a1+8)".to_string());
                ret350 as u32
            } else if v6 != 0 {
                R627IM_429910_SPECIAL_B
            } else {
                R627IM_429910_SPECIAL_A
            };
            log.push("4293F0(5cef24,a1+8)".to_string());
            let mut v14 = ret3f0.wrapping_mul(ret3f0);
            let lim = if g7c4be4 == 0 {
                R627IM_429910_LIMIT_A
            } else {
                R627IM_429910_LIMIT_B
            };
            if lim < v14 {
                v14 = lim;
            }
            log.push(format!("525800(ecx={v14},ebx={ret427},stack={v6})"));
            (0, v3, v14)
        }
        // Dump guards: 7C4BEC == 0 -> 429350 runs; 7C4BE4 == 0 -> limit 5625.
        let mut log = Vec::new();
        let (r, v3, v14) = model(0, 0, 9, 1, 0x1234, 100, &mut log);
        assert_eq!(r, 0);
        assert_eq!(v3, 0x1234);
        assert_eq!(v14, 5625);
        assert_eq!(
            log,
            vec![
                "427520(a1+8,a1+0x14,off_5ae5e0)".to_string(),
                "429350(5cef24,a1+8)".to_string(),
                "4293F0(5cef24,a1+8)".to_string(),
                "525800(ecx=5625,ebx=1,stack=9)".to_string()
            ]
        );
        // 50^2 = 2500 < 5625 -> not clamped.
        log.clear();
        let (_, _, v14) = model(0, 0, 0, 1, 0, 50, &mut log);
        assert_eq!(v14, 2500);
        // 7C4BE4 != 0 -> limit 10000.
        log.clear();
        let (_, _, v14) = model(0, 1, 0, 1, 0, 100, &mut log);
        assert_eq!(v14, 10000);
        let (_, _, v14) = model(0, 1, 0, 1, 0, 101, &mut log);
        assert_eq!(v14, 10000);
        // 7C4BEC == 1: 429350 is skipped; v6==0 -> 0x3FFF, else 0xC000.
        log.clear();
        let (_, v3, _) = model(1, 0, 0, 1, 0, 10, &mut log);
        assert_eq!(v3, 0x3FFF);
        assert!(!log.iter().any(|s| s.contains("429350")));
        log.clear();
        let (_, v3, _) = model(1, 0, 5, 1, 0, 10, &mut log);
        assert_eq!(v3, 0xC000);
        // 427520 < 0: return it immediately, no other calls.
        log.clear();
        let (r, v3, v14) = model(0, 0, 0, -7, 0, 10, &mut log);
        assert_eq!((r, v3, v14), (-7, 0, 0));
        assert_eq!(log.len(), 1);
    }

    #[test]
    fn r627im_446870_x87_lerp_limit128() {
        assert_eq!(R627IM_446870_LIMIT, 128);
        assert_eq!(R627IM_446_6711D4_DUMP, [0; 7]);
        assert_eq!(R627IM_446_6760CC_DUMP, [0; 7]);
        assert_eq!(R627IM_446_6760C4_DUMP, [0; 7]);
        assert_eq!(R627IM_446_6760C8_DUMP, [0; 7]);
        let mut f = Fx446 {
            counter: 0,
            idx: 0,
            c4: 0.0,
            c8: 0.0,
        };
        let mut log = Vec::new();
        model_446(true, 0, &mut f, &mut log);
        assert_eq!(f.counter, 1);
        model_446(true, 0, &mut f, &mut log);
        assert_eq!(f.counter, 2);
        assert_eq!(f.c4, 1.5 * 0.03125 + 0.96875 * 0.0);
        assert_eq!(f.c8, 0.25 * 0.03125 + 0.96875 * 0.0);
        model_446(true, 0, &mut f, &mut log);
        assert_eq!(f.counter, 3);
        assert_eq!(f.c4, 1.5 * 0.0625 + 0.9375 * 0.046875);
        assert_eq!(f.c8, 0.25 * 0.0625 + 0.9375 * 0.0078125);
        // a1 != 0: reset counter, advance the shared lane index.
        model_446(true, 1, &mut f, &mut log);
        assert_eq!((f.counter, f.idx), (0, 1));
        // counter 32 -> x = 32 * 0.03125 = 1.0 -> lanes become the lane weights.
        let mut f = Fx446 {
            counter: 32,
            idx: 0,
            c4: 0.0,
            c8: 0.0,
        };
        model_446(true, 0, &mut f, &mut log);
        assert_eq!((f.counter, f.c4, f.c8), (33, 1.5, 0.25));
        // counter 128 -> x clamps to 1.0 and the counter stays at 128.
        let mut f = Fx446 {
            counter: 128,
            idx: 2,
            c4: 0.0,
            c8: 0.0,
        };
        model_446(true, 0, &mut f, &mut log);
        assert_eq!((f.counter, f.c4, f.c8), (128, 1.45, 0.175));
        // lane 3 carries the dumped negative weight -1.0.
        let mut f = Fx446 {
            counter: 128,
            idx: 3,
            c4: 0.0,
            c8: 0.0,
        };
        model_446(true, 0, &mut f, &mut log);
        assert_eq!(f.c4, 1.45);
        assert_eq!(f.c8, -1.0);
        assert_eq!(f.counter, 128);
    }
}
