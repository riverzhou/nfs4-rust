//! Round 626 Batch ID -- dump-numeric alignment of 26 functions (114..120 B).
//!
//! Evidence is limited to the decompiled bodies, the disassembly read from the
//! dump code bytes, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). All 26 bodies are byte-identical in 7/7 dumps. Every
//! target has `callers=0`, so the models below are driven by the dumped
//! globals/immediates and synthetic inputs; external callees are represented
//! by opaque closures.
//!
//! The decompiler dropped several register arguments and one dead clamp; the
//! comments below record what the actual dumped instruction stream does.
//!
//! Groups:
//! * 3 x 114 B: `47D2F0`/`4798D0` resource-registration init, `4DF660` mask
//!   counter gate.
//! * 6 x 115 B: `49ADF0` probe/flag state, `56F970` 16-byte node link,
//!   `479AA0` gate + fallback size, `490F50` row identity test, `55D8D0` /
//!   `55DD30` 104-byte slot lookups (+0x14 / +0x1C), `5763C0` locked lookup.
//! * 4 x 116 B: `57C1C0` magic-add mask, `515310` 3-way dispatch, `5512A0`
//!   rect + vtable call, `553AB0` free/decode/rebind.
//! * 5 x 117 B: `557A60` state decay, `4926E0` probe flag, `49AE70` resource
//!   registration, `559300` WSA startup + UDP cap, `57C0D0` pair filter.
//! * 1 x 118 B: `492330` row scan for kind 3.
//! * 3 x 119 B: `4F82A0` handle close + launch dispatch, `4FB8E0` state gate,
//!   `568950` 64-bit shift.
//! * 3 x 120 B: `46E2D0`/`46E350` leaf dispatch (+4 / +8), `587730` ring copy.

#![allow(dead_code)]

pub const R626ID_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R626ID_NAMES: [&str; 26] = [
    "sub_47D2F0",
    "sub_49ADF0",
    "sub_4DF660",
    "sub_56F970",
    "sub_479AA0",
    "sub_490F50",
    "sub_55D8D0",
    "sub_55DD30",
    "sub_5763C0",
    "sub_57C1C0",
    "sub_515310",
    "sub_5512A0",
    "sub_553AB0",
    "sub_557A60",
    "sub_4798D0",
    "sub_4926E0",
    "sub_49AE70",
    "sub_559300",
    "sub_57C0D0",
    "sub_492330",
    "sub_4F82A0",
    "sub_4FB8E0",
    "sub_568950",
    "sub_46E2D0",
    "sub_46E350",
    "sub_587730",
];

pub const R626ID_EAS: [u32; 26] = [
    0x0047_D2F0,
    0x0049_ADF0,
    0x004D_F660,
    0x0056_F970,
    0x0047_9AA0,
    0x0049_0F50,
    0x0055_D8D0,
    0x0055_DD30,
    0x0057_63C0,
    0x0057_C1C0,
    0x0051_5310,
    0x0055_12A0,
    0x0055_3AB0,
    0x0055_7A60,
    0x0047_98D0,
    0x0049_26E0,
    0x0049_AE70,
    0x0055_9300,
    0x0057_C0D0,
    0x0049_2330,
    0x004F_82A0,
    0x004F_B8E0,
    0x0056_8950,
    0x0046_E2D0,
    0x0046_E350,
    0x0058_7730,
];

pub const R626ID_SIZES: [u16; 26] = [
    114, 114, 114, 114, 115, 115, 115, 115, 115, 115, 116, 116, 116, 116, 117, 117, 117, 117, 117,
    118, 119, 119, 119, 120, 120, 120,
];

pub const R626ID_CODE_SHA256: [&str; 26] = [
    "3750bf242182a65f6e07f5f982ccd902381fd33f326855385f381aab053e45a7",
    "9d392c7668c0562490218a3364092a09e14a415b88bfa99a871b0655c8f87b9c",
    "95afef2ba80c4b3b482532ec14df4163129cbe8a2050e6e35b4f551020f2699e",
    "b9c2640f973a8791df9d8a1fbaddabe2250c4c06cc2e21ded408c6c757752f6b",
    "365fd104f5920442da1414558da07719bcdc1a012b45d869591c8eae5c7aa02d",
    "4f42510e2a7cf0c5dc6e69519c1b248cb9a54636ca67c05e07d16159d97d41c1",
    "29b7b7f096770f7f8809c725028ff800f7ecfa039caafbf5bfbf8e37306ddcaa",
    "4fb25a7e62905cc387056ba2c79f08b9d0e50791afc91d5441cc53470d7345e5",
    "ad1d00f8b1c0dc0ab6532e3e95b7f70d6499be80a245380c35201e0b08be0ce6",
    "428bb51bd1c760089c149a4408f26f857864cf46a91f0c4588abecd5c207e0cb",
    "700f02ab803210717d3e6726663174624c4b4eeb0cb7b41680a16d43202131fa",
    "295b050af1fd1f18192dabd6f7eb2412b21ed53301f8b80e6723987ab72e4bdb",
    "75764afc3ef637c7ea4cf8d9c379deab85c96610704f42e4757b2344b1b18a4d",
    "b57c39a577467353ccc8bb155348cb109088f451d1707d21db2fb90fa44b0edd",
    "04b64c03eab622b5393555f8d8a2bda12465697ce7dc0a4da950944e2839c38a",
    "60020a951e9096212324bd85d5e761a201d720110b42e3a66761ea656dc037cb",
    "0b8e09149ea492430e8f5fafb62ee2e71153ed398e972d880ef9ad45beac147a",
    "cd70ab0a044410e2af14929662b6766807dec73c182dd8cc803b020a88f49d14",
    "86e8e8e9a42b678b3cc98b28538c0daf46e4478a628fa4281321c857db6392be",
    "47e01c8933b05b9f076108f4844ae47ddcdc49abcc51f28b002411f5222fbafa",
    "5b071c31f920431e5a25ca9eda77c7d8fd75e75137362fdeb20b5fabcb4a8469",
    "038dc706e1eb45f074ccc2086b210d30dc820f6bb610e0ee11814e79f8e8ea6b",
    "a032a74b79513a6f8f3a18ddf84c30ef708e54264b3d815f36120e91cfe291d9",
    "fabc2de339e5abca891bd181a70c0c87f544df2dea08b2dab2bcf0ad0a61563b",
    "ae37ff6e63f94e6520754de9fef8411c284286af7fc70dd5aa567e0752556e7e",
    "fd9002bfb75faff0b0097589f92a02c6bebcc2d347bb01970dd5efc094610e1c",
];

pub const R626ID_CODE_FNV64: [u64; 26] = [
    0x81D5_1942_D077_F617,
    0x7F86_22D3_5D0B_A0B0,
    0x43A2_0CA6_F1FE_099F,
    0xE44A_A676_19AF_6658,
    0xE020_097B_B497_6571,
    0x76DB_779B_122D_98D7,
    0xEEF8_B22B_EB51_6463,
    0x86CE_9D0B_052B_7A9C,
    0x4C48_FE32_508F_28AB,
    0x3C7A_070B_CA20_A910,
    0x7FBF_2C1B_FF38_7B75,
    0xAA88_F8E5_90C4_8362,
    0x1476_E630_1AAA_1DEB,
    0x249F_C1D5_EC1D_8BCC,
    0x0DE2_C107_4D5E_789F,
    0x5FFA_4A5E_6BA1_31B5,
    0x56F5_FEB2_F7F4_B746,
    0xBA7E_3F89_7B48_CFC8,
    0xA6E6_69DA_10C1_FCD0,
    0x87FF_A31F_F0FB_7960,
    0x8628_59DF_FD04_E331,
    0xECFD_1426_798B_C74A,
    0xE2A0_A893_570A_A8F0,
    0xCFDA_8280_450E_C48F,
    0x6908_956D_3DF1_45A3,
    0x7C9B_AADF_9477_E62F,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R626ID_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// sub_47D2F0: alloc 0x333/0x2FB/0x2FC -> 68C614/68C618/68C61C; register
// (eax=1, edx=&68C614, ecx=&68C618, ebx=2, stack 0,0,0, callback 47CEB0).
// Returns 0 (eax xor).
// ---------------------------------------------------------------------------
pub const R626ID_47D2F0_ALLOC_IDS: [u32; 3] = [0x333, 0x2FB, 0x2FC];
pub const R626ID_47D2F0_GLOBALS: [u32; 3] = [0x0068_C614, 0x0068_C618, 0x0068_C61C];
pub const R626ID_47D2F0_GLOBAL_DUMP: [[u32; 7]; 3] = [[0; 7]; 3];
pub const R626ID_47D2F0_CALLBACK: u32 = 0x0047_CEB0;
pub const R626ID_47D2F0_ALLOC: u32 = 0x0053_0080;
pub const R626ID_47D2F0_REGISTER: u32 = 0x0048_1A00;
pub const R626ID_47D2F0_REG_ARGS: [u32; 4] = [1, 0x0068_C614, 0x0068_C618, 2];
pub const R626ID_47D2F0_STACK_ARGS: [u32; 3] = [0, 0, 0];

// ---------------------------------------------------------------------------
// sub_49ADF0: a1==0 -> *a2=0, return 0; a1==1 -> probe 4819F0 (<=0 calls
// 49ADD0), *a2=1, return 2; a1==3 -> *a2=1, return 2; other -> *a2=0, 0.
// Probe reads dword_5B7614 (0 in 7/7 dumps).
// ---------------------------------------------------------------------------
pub const R626ID_49ADF0_PROBE: u32 = 0x0048_19F0;
pub const R626ID_49ADF0_INIT: u32 = 0x0049_ADD0;
pub const R626ID_49ADF0_PROBE_GLOBAL: u32 = 0x005B_7614;
pub const R626ID_49ADF0_PROBE_DUMP: [u32; 7] = [0; 7];
pub const R626ID_49ADF0_RESULTS: [i32; 2] = [0, 2];

// ---------------------------------------------------------------------------
// sub_4DF660: counter 81A890, mask[32] at 81A8A0, index 853B68.
// bit clear -> 0 (counter kept); bit set and mask==mask[prev] and old<=a2 ->
// counter+1, 0; otherwise counter=0, 1. 81A890=0 and all 32 masks=0 in 7/7.
// ---------------------------------------------------------------------------
pub const R626ID_4DF660_COUNTER: u32 = 0x0081_A890;
pub const R626ID_4DF660_MASKS: u32 = 0x0081_A8A0;
pub const R626ID_4DF660_INDEX: u32 = 0x0085_3B68;
pub const R626ID_4DF660_COUNTER_DUMP: [u32; 7] = [0; 7];
pub const R626ID_4DF660_INDEX_DUMP: [u32; 7] = [0x123, 0x10D, 0x10E, 0x19A, 0x19B, 0, 0x136];
pub const R626ID_4DF660_INDEX_MASKED: [u32; 7] = [3, 13, 14, 26, 27, 0, 22];
pub const R626ID_4DF660_MASK_NONZERO: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_56F970: if *(a1+0x34)==0 && guard()==0 -> 0; else node =
// alloc(aLayer,16,5C3998); node[1]=a2; node[3]=a3; node[2]=a4;
// link(*(a1+0x34), node); return leftover ecx. aLayer 5AAD98=0, 5C3998=0 x7.
// ---------------------------------------------------------------------------
pub const R626ID_56F970_ALAYER: u32 = 0x005A_AD98;
pub const R626ID_56F970_5C3998: u32 = 0x005C_3998;
pub const R626ID_56F970_ALAYER_DUMP: [u32; 7] = [0; 7];
pub const R626ID_56F970_5C3998_DUMP: [u32; 7] = [0; 7];
pub const R626ID_56F970_ALLOC: u32 = 0x0054_5990;
pub const R626ID_56F970_LINK: u32 = 0x0056_DF30;
pub const R626ID_56F970_GUARD: u32 = 0x0056_F8C0;
pub const R626ID_56F970_NODE_BYTES: u32 = 16;
pub const R626ID_56F970_QUEUE_OFFSET: u32 = 0x34;

// ---------------------------------------------------------------------------
// sub_479AA0: v2 = 4E0330(7C4BEC). if 68C3F4==0 && 477590()!=0: if 729284==0
// call 477880; else draw 548660(&68C344, v2, 7C4BEC==1 ? 0x98 : 0x49).
// 68C3F4=0 x7; 729284=[1,1,1,1,1,0,1]; 7C4BEC=0 x7. Returns 0.
// ---------------------------------------------------------------------------
pub const R626ID_479AA0_68C3F4: u32 = 0x0068_C3F4;
pub const R626ID_479AA0_68C3F4_DUMP: [u32; 7] = [0; 7];
pub const R626ID_479AA0_729284: u32 = 0x0072_9284;
pub const R626ID_479AA0_729284_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R626ID_479AA0_7C4BEC: u32 = 0x007C_4BEC;
pub const R626ID_479AA0_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R626ID_479AA0_68C344: u32 = 0x0068_C344;
pub const R626ID_479AA0_GATE: u32 = 0x0047_7590;
pub const R626ID_479AA0_INIT: u32 = 0x0047_7880;
pub const R626ID_479AA0_DRAW: u32 = 0x0054_8660;
pub const R626ID_479AA0_PREP: u32 = 0x004E_0330;
pub const R626ID_479AA0_SIZE_PRIMARY: u32 = 0x98;
pub const R626ID_479AA0_SIZE_FALLBACK: u32 = 0x49;

// ---------------------------------------------------------------------------
// sub_490F50: row = 68C870 + 48*(*(u32*)(a1+2)>>16); true iff
// word[row+0x1A] != 100 and 68DB34 + 280*((row[0x16]>>16)+(row[0x18]>>16))
// == a1. Six dumps first hit row 2 at 68F68C (word 0, sum 25); dialog first
// hit row 5 at 69549C (sum 111). Row 0 word is 100.
// ---------------------------------------------------------------------------
pub const R626ID_490F50_TABLE: u32 = 0x0068_C870;
pub const R626ID_490F50_ROWS: u32 = 0x0068_DB34;
pub const R626ID_490F50_ROW_STRIDE: u32 = 48;
pub const R626ID_490F50_ENTRY_STRIDE: u32 = 280;
pub const R626ID_490F50_WORD_OFFSET: u32 = 0x1A;
pub const R626ID_490F50_WORD_SENTINEL: u16 = 100;
pub const R626ID_490F50_ROW2_WORD: u16 = 0;
pub const R626ID_490F50_ROW2_IDX_SUM: u32 = 25;
pub const R626ID_490F50_ROW2_A1: u32 = 0x0068_F68C;
pub const R626ID_490F50_ROW2_FIELD: u32 = 2;
pub const R626ID_490F50_DIALOG_ROW5_IDX_SUM: u32 = 111;
pub const R626ID_490F50_DIALOG_ROW5_A1: u32 = 0x0069_549C;
pub const R626ID_490F50_DIALOG_ROW5_FIELD: u32 = 5;
pub const R626ID_490F50_ROW0_WORD: u16 = 100;

// ---------------------------------------------------------------------------
// sub_55D8D0 / sub_55DD30: slot = 9EDAF0 + 104*(a1 & 0x1F); locked =
// *slot!=0 ? 56E610(slot+0x1C) : 0; v7 = 55D240(slot, a1, &local);
// out = v7 ? *(v7+0x14) [D8D0] / *(v7+0x1C) [DD30] : 0;
// if *slot!=0 call 56E630(slot+0x1C, locked); return out.
// 9EDAF0 pointers per dump; slot0 word0 = 1 except dialog (0); slot4=1 x7.
// ---------------------------------------------------------------------------
pub const R626ID_55D8D0_BASE: u32 = 0x009E_DAF0;
pub const R626ID_55D8D0_BASE_DUMP: [u32; 7] = [
    0x1BC3_0000,
    0x1BB6_0000,
    0x1BB6_0000,
    0x1BB7_0000,
    0x1BB5_0000,
    0x1BCB_0000,
    0x18FA_0000,
];
pub const R626ID_55D8D0_SLOT0_WORD0_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R626ID_55D8D0_SLOT4_WORD0_DUMP: [u32; 7] = [1; 7];
pub const R626ID_55D8D0_SLOT_STRIDE: u32 = 104;
pub const R626ID_55D8D0_SLOT_MASK: u32 = 0x1F;
pub const R626ID_55D8D0_FIELD_D8D0: u32 = 0x14;
pub const R626ID_55D8D0_FIELD_DD30: u32 = 0x1C;
pub const R626ID_55D8D0_LOCK_OFFSET: u32 = 0x1C;
pub const R626ID_55D8D0_LOOKUP: u32 = 0x0055_D240;
pub const R626ID_55D8D0_LOCK: u32 = 0x0056_E610;
pub const R626ID_55D8D0_UNLOCK: u32 = 0x0056_E630;
pub const R626ID_55D8D0_SLOT0_FIELD14: u32 = 0x2748;

// ---------------------------------------------------------------------------
// sub_5763C0: if 5C79B0==0 init=555490(ecx=a3); EnterCS(5C79B0);
// if 5759B0(a1): while a2 > A11EB0[a1]->[0x10] { 546790(0) };
// return 576330(a1, a2, a4); LeaveCS; else 0.
// 5C79B0=0 x7 and all 32 A11EB0 entries=0 x7.
// ---------------------------------------------------------------------------
pub const R626ID_5763C0_LOCK_GLOBAL: u32 = 0x005C_79B0;
pub const R626ID_5763C0_LOCK_GLOBAL_DUMP: [u32; 7] = [0; 7];
pub const R626ID_5763C0_TABLE: u32 = 0x00A1_1EB0;
pub const R626ID_5763C0_TABLE_NONZERO: [u32; 7] = [0; 7];
pub const R626ID_5763C0_LIMIT_OFFSET: u32 = 0x10;
pub const R626ID_5763C0_LOCK_INIT: u32 = 0x0055_5490;
pub const R626ID_5763C0_ENTER: u32 = 0x0058_F4F0;
pub const R626ID_5763C0_LEAVE: u32 = 0x0058_F5D0;
pub const R626ID_5763C0_GUARD: u32 = 0x0057_59B0;
pub const R626ID_5763C0_WAIT: u32 = 0x0054_6790;
pub const R626ID_5763C0_LOOKUP: u32 = 0x0057_6330;

// ---------------------------------------------------------------------------
// sub_57C1C0: per f32: v = (f32)((f64)v + 12582912.0); m = bits & 0xFFFFF;
// m in (0x7FFF,0xF8000) -> m>=0x80000 ? 0x8000 : 0x7FFF; else store m as
// u16. 5AB454 = 12582912.0 bits 0x4168000000000000 in 7/7.
// ---------------------------------------------------------------------------
pub const R626ID_57C1C0_MAGIC_BITS: u64 = 0x4168_0000_0000_0000;
pub const R626ID_57C1C0_MAGIC_DUMP: [u64; 7] = [0x4168_0000_0000_0000; 7];
pub const R626ID_57C1C0_MAGIC_F64: f64 = 12_582_912.0;
pub const R626ID_57C1C0_MASK: u32 = 0x000F_FFFF;
pub const R626ID_57C1C0_LOW_LIMIT: u32 = 0x0000_7FFF;
pub const R626ID_57C1C0_HIGH_LIMIT: u32 = 0x000F_8000;
pub const R626ID_57C1C0_SPLIT: u32 = 0x0008_0000;
pub const R626ID_57C1C0_CLAMP_LOW: u16 = 0x7FFF;
pub const R626ID_57C1C0_CLAMP_HIGH: u16 = 0x8000;
pub const R626ID_57C1C0_INPUT_STRIDE: u32 = 4;
pub const R626ID_57C1C0_OUTPUT_STRIDE: u32 = 2;

// ---------------------------------------------------------------------------
// sub_515310: if *a2!=0 { 4EC880(0); 4E4F10(&8526B8) }; a3==0 ->
// 4E4FC0(&8526B8); a3==1 -> 4E52A0(&8526B8, a2+0x28, a3); a3==2 ->
// 4E5110(&8526B8, a2+0x28, 0, a2+4); else return a2+0x28.
// 8526B8 16 dwords are zero in 7/7 dumps.
// ---------------------------------------------------------------------------
pub const R626ID_515310_STATE: u32 = 0x0085_26B8;
pub const R626ID_515310_STATE_DUMP: [[u32; 7]; 4] = [[0; 7]; 4];
pub const R626ID_515310_RESET: u32 = 0x004E_C880;
pub const R626ID_515310_DETACH: u32 = 0x004E_4F10;
pub const R626ID_515310_CASE0: u32 = 0x004E_4FC0;
pub const R626ID_515310_CASE1: u32 = 0x004E_52A0;
pub const R626ID_515310_CASE2: u32 = 0x004E_5110;
pub const R626ID_515310_OFFSET28: u32 = 0x28;

// ---------------------------------------------------------------------------
// sub_5512A0: v9 = [a2, a4, a2+a3, a4+a5]; v8[0]=100; v8[20]=a6;
// 54F680(a1, v9); call vtable[0x14](a1, v9, 0, 0, 0x01000400, v8);
// returns low16(result)==0. 0x01000400 = 16778240.
// ---------------------------------------------------------------------------
pub const R626ID_5512A0_CONST: u32 = 0x0100_0400;
pub const R626ID_5512A0_TAG: u32 = 100;
pub const R626ID_5512A0_TAG_INDEX: usize = 20;
pub const R626ID_5512A0_PREP: u32 = 0x0054_F680;
pub const R626ID_5512A0_VTABLE_OFFSET: u32 = 0x14;

// ---------------------------------------------------------------------------
// sub_553AB0: 54D970(a1,a1); if _plib_free_(a1, stack_buf[0x100]) != 0 {
// v2 = 56DD30(buf); if v2==0 v2=a2 }; 54D970(a1, edx); return v2.
// The asm computes a dead clamp of (a3-8) into 8..0x100 that is discarded.
// ---------------------------------------------------------------------------
pub const R626ID_553AB0_BIND: u32 = 0x0054_D970;
pub const R626ID_553AB0_FREE: u32 = 0x0054_D950;
pub const R626ID_553AB0_DECODE: u32 = 0x0056_DD30;
pub const R626ID_553AB0_BUF_SIZE: u32 = 0x100;
pub const R626ID_553AB0_CLAMP_LO: u32 = 8;
pub const R626ID_553AB0_CLAMP_HI: u32 = 0x100;

// ---------------------------------------------------------------------------
// sub_557A60: state at +0x4C; if state<0: if state>=-4 state-=1; else if
// call(vtable[0x50])(0, a1+0x38, 0, ebx=0x71)!=0 state=-1. Then
// r = call(vtable[0x50])(a2, a1+0x38, a3, ebx=0x3D); return r!=0 ? a3 : r.
// Object at +0x50, data at +0x38, vtable at object+0xC, obj+0x10.
// ---------------------------------------------------------------------------
pub const R626ID_557A60_STATE_OFFSET: u32 = 0x4C;
pub const R626ID_557A60_OBJ_OFFSET: u32 = 0x50;
pub const R626ID_557A60_DATA_OFFSET: u32 = 0x38;
pub const R626ID_557A60_VTABLE_OFFSET: u32 = 0x0C;
pub const R626ID_557A60_CALL_OFFSET: u32 = 0x50;
pub const R626ID_557A60_FIRST_EBX: u32 = 0x71;
pub const R626ID_557A60_SECOND_EBX: u32 = 0x3D;

// ---------------------------------------------------------------------------
// sub_4798D0: alloc 0x3D3/0x2FB/0x2FC -> 68C320/68C324/68C328; register
// (eax=1, edx=&68C320, ecx=&68C324, ebx=2, stack 0,0,0, callback 479860);
// return 2.
// ---------------------------------------------------------------------------
pub const R626ID_4798D0_ALLOC_IDS: [u32; 3] = [0x3D3, 0x2FB, 0x2FC];
pub const R626ID_4798D0_GLOBALS: [u32; 3] = [0x0068_C320, 0x0068_C324, 0x0068_C328];
pub const R626ID_4798D0_GLOBAL_DUMP: [[u32; 7]; 3] = [[0; 7]; 3];
pub const R626ID_4798D0_CALLBACK: u32 = 0x0047_9860;
pub const R626ID_4798D0_REG_ARGS: [u32; 4] = [1, 0x0068_C320, 0x0068_C324, 2];
pub const R626ID_4798D0_STACK_ARGS: [u32; 3] = [0, 0, 0];
pub const R626ID_4798D0_RETURN: i32 = 2;

// ---------------------------------------------------------------------------
// sub_4926E0: a1==3 -> *a2=1, return 2; a1==1 -> v5=4819F0(); v5==0 ->
// *a2=1, byte_729455=1, return 10; v5==1 -> *a2=1, byte_729455=0, return 2;
// else *a2=0, return 2. byte_729455=0 in 7/7 dumps.
// ---------------------------------------------------------------------------
pub const R626ID_4926E0_FLAG: u32 = 0x0072_9455;
pub const R626ID_4926E0_FLAG_DUMP: [u8; 7] = [0; 7];
pub const R626ID_4926E0_PROBE: u32 = 0x0048_19F0;

// ---------------------------------------------------------------------------
// sub_49AE70: alloc 0x2FB/0x2FC/0x378 -> 72B3D8/72B3DC/72B3E0; register
// (eax=1, edx=&72B3E0, ecx=&72B3D8, ebx=2, stack 0,1,0, callback 49ADF0);
// return 2.
// ---------------------------------------------------------------------------
pub const R626ID_49AE70_ALLOC_IDS: [u32; 3] = [0x2FB, 0x2FC, 0x378];
pub const R626ID_49AE70_GLOBALS: [u32; 3] = [0x0072_B3D8, 0x0072_B3DC, 0x0072_B3E0];
pub const R626ID_49AE70_GLOBAL_DUMP: [[u32; 7]; 3] = [[0; 7]; 3];
pub const R626ID_49AE70_CALLBACK: u32 = 0x0049_ADF0;
pub const R626ID_49AE70_REG_ARGS: [u32; 4] = [1, 0x0072_B3E0, 0x0072_B3D8, 2];
pub const R626ID_49AE70_STACK_ARGS: [u32; 3] = [0, 1, 0];
pub const R626ID_49AE70_RETURN: i32 = 2;

// ---------------------------------------------------------------------------
// sub_559300: if count==0 { if WSAStartup(0x101,&WSADATA)!=0 return 0 };
// if socket(2,1,0)!=-1 { 5723A0(0xA11E40); closesocket(s) }; count++;
// maxudp = WSADATA.iMaxUdpDg; maxudp==0 -> 1024; else min(maxudp-2,1024).
// 5C5828=0 x7 and iMaxUdpDg at 9ED598=0 x7.
// ---------------------------------------------------------------------------
pub const R626ID_559300_COUNT: u32 = 0x005C_5828;
pub const R626ID_559300_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R626ID_559300_MAXUDP: u32 = 0x009E_D598;
pub const R626ID_559300_MAXUDP_DUMP: [u16; 7] = [0; 7];
pub const R626ID_559300_WSADATA: u32 = 0x009E_D410;
pub const R626ID_559300_WSA_STARTUP: u32 = 0x0058_E8F6;
pub const R626ID_559300_WSA_VERSION: u32 = 0x101;
pub const R626ID_559300_SOCKET: u32 = 0x0058_E8F0;
pub const R626ID_559300_CLOSE: u32 = 0x0058_E8EA;
pub const R626ID_559300_POST: u32 = 0x0057_23A0;
pub const R626ID_559300_POST_ARG: u32 = 0x00A1_1E40;
pub const R626ID_559300_CAP: u32 = 1024;

// ---------------------------------------------------------------------------
// sub_57C0D0: per pair of f32: v = (f32)(((f64)p[1]+(f64)p[0]) * 1/512
// + 12582912.0); p[0]=v; m=bits&0xFFFFF; m<=0x7F || m>=0xFFF80 ->
// (m as u8)+0x80; else m>=0x80000 -> 0; else 0xFF. 5AB444=1/512,
// 5AB44C=12582912.0 in 7/7.
// ---------------------------------------------------------------------------
pub const R626ID_57C0D0_SCALE_BITS: u64 = 0x3F60_0000_0000_0000;
pub const R626ID_57C0D0_SCALE_DUMP: [u64; 7] = [0x3F60_0000_0000_0000; 7];
pub const R626ID_57C0D0_MAGIC_DUMP: [u64; 7] = [0x4168_0000_0000_0000; 7];
pub const R626ID_57C0D0_SCALE: f64 = 0.001_953_125;
pub const R626ID_57C0D0_MAGIC: f64 = 12_582_912.0;
pub const R626ID_57C0D0_MASK: u32 = 0x000F_FFFF;
pub const R626ID_57C0D0_LOW_LIMIT: u32 = 0x0000_007F;
pub const R626ID_57C0D0_HIGH_LIMIT: u32 = 0x000F_FF80;
pub const R626ID_57C0D0_SPLIT: u32 = 0x0008_0000;
pub const R626ID_57C0D0_BIAS: u8 = 0x80;
pub const R626ID_57C0D0_CLAMP_HIGH: u8 = 0xFF;
pub const R626ID_57C0D0_CLAMP_LOW: u8 = 0x00;
pub const R626ID_57C0D0_INPUT_STRIDE: u32 = 8;
pub const R626ID_57C0D0_OUTPUT_STRIDE: u32 = 1;

// ---------------------------------------------------------------------------
// sub_492330: g = 7293A0; if g!=0: i = *(u32*)(g+0x16)>>16; while
// 68DB34[70*i]!=0: if ==3 return 68DB34[70*i+22]; i++. Else 0.
// 7293A0=0 in 6 dumps, 0x68C870 in dialog; start i=0; dialog rows
// [6,6,6,3] -> returns row3[0x58]=0x03218A75.
// ---------------------------------------------------------------------------
pub const R626ID_492330_GLOBAL: u32 = 0x0072_93A0;
pub const R626ID_492330_GLOBAL_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0x0068_C870, 0];
pub const R626ID_492330_TABLE: u32 = 0x0068_DB34;
pub const R626ID_492330_ROW_BYTES: u32 = 280;
pub const R626ID_492330_RESULT_OFFSET: u32 = 0x58;
pub const R626ID_492330_START_FIELD: u32 = 0x16;
pub const R626ID_492330_DIALOG_ROWS: [u32; 4] = [6, 6, 6, 3];
pub const R626ID_492330_DIALOG_RESULT: u32 = 0x0321_8A75;

// ---------------------------------------------------------------------------
// sub_4F82A0: CloseHandle(hObject at 825814); hObject=0; mode=825820;
// 1..3 -> 431790(URL[0..2]); 4 -> 466DF0(), 466E00() x2,
// spawnl_(1, r2, r1, r0); default return mode. hObject=0, mode=0 in 7/7.
// ---------------------------------------------------------------------------
pub const R626ID_4F82A0_HANDLE: u32 = 0x0082_5814;
pub const R626ID_4F82A0_MODE: u32 = 0x0082_5820;
pub const R626ID_4F82A0_HANDLE_DUMP: [u32; 7] = [0; 7];
pub const R626ID_4F82A0_MODE_DUMP: [u32; 7] = [0; 7];
pub const R626ID_4F82A0_URL_PTRS: [u32; 3] = [0x0059_A669, 0x0059_A685, 0x0059_A6A2];
pub const R626ID_4F82A0_URL_STRS: [&str; 3] = [
    "http://www.NeedForSpeed.com",
    "http://www.cars.earacing.com",
    "http://www.EARacing.com",
];
pub const R626ID_4F82A0_CLOSE: u32 = 0x0058_F4BC;
pub const R626ID_4F82A0_OPEN_URL: u32 = 0x0043_1790;
pub const R626ID_4F82A0_PREP: u32 = 0x0046_6DF0;
pub const R626ID_4F82A0_ARG: u32 = 0x0046_6E00;
pub const R626ID_4F82A0_SPAWN: u32 = 0x0055_A450;

// ---------------------------------------------------------------------------
// sub_4FB8E0: word_8264C2=1; if 826518==3 && word_82650C!=0: v3=(i16)4FBB50(a1);
// if v3>-1 4F21A0(v3); if 82651C==2 && a1!=0 *(a1+0x28)=0; else
// word_82650E=1; word_826512=1; return 0.
// 826518=0 x7, 82650C=1 x7, 82651C=0 x7, 8264C2/82650E/826512=0 x7.
// ---------------------------------------------------------------------------
pub const R626ID_4FB8E0_8264C2: u32 = 0x0082_64C2;
pub const R626ID_4FB8E0_8264C2_DUMP: [u16; 7] = [0; 7];
pub const R626ID_4FB8E0_826518: u32 = 0x0082_6518;
pub const R626ID_4FB8E0_826518_DUMP: [u32; 7] = [0; 7];
pub const R626ID_4FB8E0_82650C: u32 = 0x0082_650C;
pub const R626ID_4FB8E0_82650C_DUMP: [u16; 7] = [1; 7];
pub const R626ID_4FB8E0_82651C: u32 = 0x0082_651C;
pub const R626ID_4FB8E0_82651C_DUMP: [u32; 7] = [0; 7];
pub const R626ID_4FB8E0_82650E: u32 = 0x0082_650E;
pub const R626ID_4FB8E0_82650E_DUMP: [u16; 7] = [0; 7];
pub const R626ID_4FB8E0_826512: u32 = 0x0082_6512;
pub const R626ID_4FB8E0_826512_DUMP: [u16; 7] = [0; 7];
pub const R626ID_4FB8E0_PROBE: u32 = 0x004F_BB50;
pub const R626ID_4FB8E0_APPLY: u32 = 0x004F_21A0;
pub const R626ID_4FB8E0_FIELD_OFFSET: u32 = 0x28;

// ---------------------------------------------------------------------------
// sub_568950: 64-bit left shift of {a4:a3} by a5, written to a2[0..2].
// a5>=32 -> {0, a3<<(a5-32)}; a5==0 -> {a3,a4}; else
// {a3<<a5, (a3>>(32-a5))|(a4<<a5)}. Returns a2.
// ---------------------------------------------------------------------------
pub const R626ID_568950_SHIFT_BOUNDARY: u32 = 32;

// ---------------------------------------------------------------------------
// sub_46E2D0 / sub_46E350: arg 16 or 19 -> recurse args 0..15, return last
// (arg 15 in the dumps -> 15); arg<16 and 689448[arg]!=0 -> if
// (68952C[136*arg] & 8)!=0 call vtable[0x58](obj, 4 [D0] / 8 [D1]) and
// return that; else return 17*arg; otherwise return arg.
// Only 689448[0] is nonzero in 7/7 dumps; 68952C[0]=1 x7 (bit 8 clear).
// ---------------------------------------------------------------------------
pub const R626ID_46E2D0_TABLE: u32 = 0x0068_9448;
pub const R626ID_46E2D0_FLAGS: u32 = 0x0068_952C;
pub const R626ID_46E2D0_FLAG_STRIDE: u32 = 136;
pub const R626ID_46E2D0_FLAG_BIT: u32 = 8;
pub const R626ID_46E2D0_SLOTS: u32 = 16;
pub const R626ID_46E2D0_SPECIAL: [u32; 2] = [16, 19];
pub const R626ID_46E2D0_TABLE_FIRST_DUMP: [u32; 7] = [
    0x0DB9_7664,
    0x181A_2F1C,
    0x1819_29AC,
    0x1819_DC8C,
    0x1818_5D44,
    0x06FE_DBE4,
    0x17FB_5514,
];
pub const R626ID_46E2D0_TABLE_OTHER_NONZERO: [u32; 7] = [0; 7];
pub const R626ID_46E2D0_FLAG0_DUMP: [u32; 7] = [1; 7];
pub const R626ID_46E2D0_MULT: u32 = 17;
pub const R626ID_46E2D0_VTABLE_OFFSET: u32 = 0x58;
pub const R626ID_46E2D0_ARG: u32 = 4;
pub const R626ID_46E350_ARG: u32 = 8;

// ---------------------------------------------------------------------------
// sub_587730: ring-buffer copy. while count>0: v4=min(count, end-pos+1);
// count-=v4; copy v4<<shift bytes from base+(pos<<shift) to a3; pos+=v4;
// if pos>end pos=start. Returns 1. Offsets: base 0, pos 4, start 8, end 0xC,
// shift 0x10.
// ---------------------------------------------------------------------------
pub const R626ID_587730_BASE_OFFSET: u32 = 0;
pub const R626ID_587730_POS_OFFSET: u32 = 4;
pub const R626ID_587730_START_OFFSET: u32 = 8;
pub const R626ID_587730_END_OFFSET: u32 = 0xC;
pub const R626ID_587730_SHIFT_OFFSET: u32 = 0x10;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r626id_code_pins_for_all_26() {
        assert_eq!(R626ID_DUMPS.len(), 7);
        assert_eq!(R626ID_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R626ID_EAS[i],
                u32::from_str_radix(&R626ID_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R626ID_CODE_SHA256[i].len(), 64);
            assert!(R626ID_CODE_SHA256[i].bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(R626ID_CODE_SHA256[i]
                .bytes()
                .all(|b| !b.is_ascii_uppercase()));
            assert_ne!(R626ID_CODE_FNV64[i], 0);
            assert!(R626ID_CODE_SAME[i]);
            total += R626ID_SIZES[i] as usize;
        }
        assert_eq!(total, 3030);
        assert_eq!(R626ID_SIZES.iter().filter(|&&s| s == 114).count(), 4);
        assert_eq!(R626ID_SIZES.iter().filter(|&&s| s == 115).count(), 6);
        assert_eq!(R626ID_SIZES.iter().filter(|&&s| s == 116).count(), 4);
        assert_eq!(R626ID_SIZES.iter().filter(|&&s| s == 117).count(), 5);
        assert_eq!(R626ID_SIZES.iter().filter(|&&s| s == 118).count(), 1);
        assert_eq!(R626ID_SIZES.iter().filter(|&&s| s == 119).count(), 3);
        assert_eq!(R626ID_SIZES.iter().filter(|&&s| s == 120).count(), 3);
    }

    #[test]
    fn r626id_47d2f0_allocates_three_resources_and_registers() {
        assert_eq!(R626ID_47D2F0_GLOBAL_DUMP, [[0u32; 7]; 3]);
        let mut order = Vec::new();
        let g = [
            {
                order.push(R626ID_47D2F0_ALLOC_IDS[0]);
                0x1000 + R626ID_47D2F0_ALLOC_IDS[0]
            },
            {
                order.push(R626ID_47D2F0_ALLOC_IDS[1]);
                0x1000 + R626ID_47D2F0_ALLOC_IDS[1]
            },
            {
                order.push(R626ID_47D2F0_ALLOC_IDS[2]);
                0x1000 + R626ID_47D2F0_ALLOC_IDS[2]
            },
        ];
        assert_eq!(order, R626ID_47D2F0_ALLOC_IDS.to_vec());
        assert_eq!(g, [0x1333, 0x12FB, 0x12FC]);
        assert_eq!(
            R626ID_47D2F0_GLOBALS,
            [0x0068_C614, 0x0068_C618, 0x0068_C61C]
        );
        assert_eq!(R626ID_47D2F0_REG_ARGS, [1, 0x0068_C614, 0x0068_C618, 2]);
        assert_eq!(R626ID_47D2F0_STACK_ARGS, [0, 0, 0]);
        assert_eq!(R626ID_47D2F0_CALLBACK, 0x0047_CEB0);
        assert_eq!(R626ID_47D2F0_ALLOC, 0x0053_0080);
        assert_eq!(R626ID_47D2F0_REGISTER, 0x0048_1A00);
        assert_eq!(R626ID_47D2F0_ALLOC_IDS, [0x333, 0x2FB, 0x2FC]);
    }

    fn r626id_49adf0_model(a1: u32, probe: i32, out: Option<&mut u8>, init: &mut u32) -> i32 {
        match a1 {
            0 => {
                if let Some(o) = out {
                    *o = 0;
                }
                0
            }
            1 => {
                if probe <= 0 {
                    *init += 1;
                }
                if let Some(o) = out {
                    *o = 1;
                }
                2
            }
            3 => {
                if let Some(o) = out {
                    *o = 1;
                }
                2
            }
            _ => {
                if let Some(o) = out {
                    *o = 0;
                }
                0
            }
        }
    }

    #[test]
    fn r626id_49adf0_state_machine() {
        assert_eq!(R626ID_49ADF0_PROBE_DUMP, [0u32; 7]);
        assert_eq!(R626ID_49ADF0_PROBE_GLOBAL, 0x005B_7614);
        assert_eq!(R626ID_49ADF0_RESULTS, [0, 2]);
        let mut init = 0u32;
        let mut out = 9u8;
        assert_eq!(r626id_49adf0_model(0, 0, Some(&mut out), &mut init), 0);
        assert_eq!(out, 0);
        assert_eq!(init, 0);
        assert_eq!(r626id_49adf0_model(1, 0, Some(&mut out), &mut init), 2);
        assert_eq!(out, 1);
        assert_eq!(init, 1);
        assert_eq!(r626id_49adf0_model(1, 1, Some(&mut out), &mut init), 2);
        assert_eq!(out, 1);
        assert_eq!(init, 1);
        assert_eq!(r626id_49adf0_model(1, -1, Some(&mut out), &mut init), 2);
        assert_eq!(init, 2);
        assert_eq!(r626id_49adf0_model(2, 0, Some(&mut out), &mut init), 0);
        assert_eq!(out, 0);
        assert_eq!(r626id_49adf0_model(3, 0, Some(&mut out), &mut init), 2);
        assert_eq!(out, 1);
        assert_eq!(r626id_49adf0_model(1, 0, None, &mut init), 2);
        assert_eq!(init, 3);
    }

    fn r626id_4df660_model(
        counter: &mut u32,
        masks: &[u32; 32],
        index: u32,
        bit: u8,
        a2: u32,
    ) -> u32 {
        let idx = (index & 0x1F) as usize;
        let m = masks[idx];
        if (1u32 << (bit & 31)) & m == 0 {
            0
        } else if m == masks[((index.wrapping_sub(1)) & 0x1F) as usize] && *counter <= a2 {
            *counter += 1;
            0
        } else {
            *counter = 0;
            1
        }
    }

    #[test]
    fn r626id_4df660_mask_counter_gate() {
        assert_eq!(R626ID_4DF660_COUNTER_DUMP, [0u32; 7]);
        assert_eq!(R626ID_4DF660_MASK_NONZERO, [0u32; 7]);
        assert_eq!(
            R626ID_4DF660_INDEX_MASKED,
            R626ID_4DF660_INDEX_DUMP.map(|x| x & 0x1F)
        );
        let zero = [0u32; 32];
        let mut c = 0u32;
        for bit in 0..32u8 {
            assert_eq!(r626id_4df660_model(&mut c, &zero, 0x123, bit, 5), 0);
            assert_eq!(c, 0);
        }
        let mut masks = [0u32; 32];
        masks[3] = 1;
        let mut c = 0u32;
        assert_eq!(r626id_4df660_model(&mut c, &masks, 3, 0, 10), 1);
        assert_eq!(c, 0);
        masks[2] = 1;
        c = 5;
        assert_eq!(r626id_4df660_model(&mut c, &masks, 3, 0, 5), 0);
        assert_eq!(c, 6);
        assert_eq!(r626id_4df660_model(&mut c, &masks, 3, 0, 5), 1);
        assert_eq!(c, 0);
        c = 7;
        assert_eq!(r626id_4df660_model(&mut c, &masks, 0x20 + 3, 0, 7), 0);
        assert_eq!(c, 8);
        assert_eq!(r626id_4df660_model(&mut c, &masks, 3, 1, 10), 0);
        assert_eq!(c, 8);
    }

    fn r626id_56f970_model(ptr52: u32, guard: i32, a2: u32, a3: u32, a4: u32) -> Option<[u32; 4]> {
        if ptr52 == 0 && guard == 0 {
            return None;
        }
        let mut node = [0u32; 4];
        node[1] = a2;
        node[3] = a3;
        node[2] = a4;
        Some(node)
    }

    #[test]
    fn r626id_56f970_alloc_and_link_16byte_node() {
        assert_eq!(R626ID_56F970_ALAYER_DUMP, [0u32; 7]);
        assert_eq!(R626ID_56F970_5C3998_DUMP, [0u32; 7]);
        assert_eq!(R626ID_56F970_NODE_BYTES, 16);
        assert_eq!(R626ID_56F970_QUEUE_OFFSET, 0x34);
        assert_eq!(R626ID_56F970_ALLOC, 0x0054_5990);
        assert_eq!(R626ID_56F970_LINK, 0x0056_DF30);
        assert_eq!(R626ID_56F970_GUARD, 0x0056_F8C0);
        assert_eq!(R626ID_56F970_ALAYER, 0x005A_AD98);
        assert_eq!(R626ID_56F970_5C3998, 0x005C_3998);
        assert_eq!(r626id_56f970_model(0, 0, 1, 2, 3), None);
        assert_eq!(
            r626id_56f970_model(0, 1, 0x22, 0x33, 0x44),
            Some([0, 0x22, 0x44, 0x33])
        );
        assert_eq!(
            r626id_56f970_model(0x1234, 0, 0x22, 0x33, 0x44),
            Some([0, 0x22, 0x44, 0x33])
        );
    }

    #[derive(Debug, PartialEq)]
    enum R626Id479aa0Action {
        None,
        Init,
        Draw(u32),
    }

    fn r626id_479aa0_model(
        f_68c3f4: u32,
        gate_ok: bool,
        f_729284: u32,
        seven: u32,
        v2: u32,
    ) -> (i32, R626Id479aa0Action, u32) {
        if f_68c3f4 == 0 && gate_ok {
            if f_729284 == 0 {
                return (0, R626Id479aa0Action::Init, v2);
            }
            return (0, R626Id479aa0Action::None, v2);
        }
        let size = if seven == 1 { 0x98 } else { 0x49 };
        (0, R626Id479aa0Action::Draw(size), v2)
    }

    #[test]
    fn r626id_479aa0_gate_and_fallback_size() {
        assert_eq!(R626ID_479AA0_68C3F4_DUMP, [0u32; 7]);
        assert_eq!(R626ID_479AA0_7C4BEC_DUMP, [0u32; 7]);
        assert_eq!(R626ID_479AA0_729284_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        for i in 0..7 {
            let (ret, act, v2) =
                r626id_479aa0_model(0, true, R626ID_479AA0_729284_DUMP[i], 0, 0xCAFE);
            assert_eq!(ret, 0);
            assert_eq!(v2, 0xCAFE);
            if R626ID_479AA0_729284_DUMP[i] == 0 {
                assert_eq!(act, R626Id479aa0Action::Init);
            } else {
                assert_eq!(act, R626Id479aa0Action::None);
            }
        }
        assert_eq!(
            r626id_479aa0_model(0, false, 1, 0, 5).1,
            R626Id479aa0Action::Draw(0x49)
        );
        assert_eq!(
            r626id_479aa0_model(0, false, 1, 1, 5).1,
            R626Id479aa0Action::Draw(0x98)
        );
        assert_eq!(
            r626id_479aa0_model(1, true, 0, 0, 5).1,
            R626Id479aa0Action::Draw(0x49)
        );
        assert_eq!(R626ID_479AA0_SIZE_FALLBACK, 0x49);
        assert_eq!(R626ID_479AA0_SIZE_PRIMARY, 0x98);
        assert_eq!(R626ID_479AA0_68C344, 0x0068_C344);
    }

    struct R626Id490fRow {
        word: u16,
        hi16: u32,
        hi18: u32,
    }

    fn r626id_490f50_candidate(field: u32, rows: &[R626Id490fRow; 32]) -> Option<u32> {
        let r = &rows[field as usize];
        if r.word == R626ID_490F50_WORD_SENTINEL {
            None
        } else {
            Some(R626ID_490F50_ROWS.wrapping_add(R626ID_490F50_ENTRY_STRIDE * (r.hi16 + r.hi18)))
        }
    }

    #[test]
    fn r626id_490f50_row_lookup_and_identity() {
        assert_eq!(R626ID_490F50_ROW_STRIDE, 48);
        assert_eq!(R626ID_490F50_ENTRY_STRIDE, 280);
        assert_eq!(R626ID_490F50_WORD_OFFSET, 0x1A);
        assert_eq!(R626ID_490F50_WORD_SENTINEL, 100);
        assert_eq!(R626ID_490F50_TABLE, 0x0068_C870);
        assert_eq!(R626ID_490F50_ROWS, 0x0068_DB34);
        let mut rows: Vec<R626Id490fRow> = (0..32)
            .map(|_| R626Id490fRow {
                word: 0,
                hi16: 0,
                hi18: 0,
            })
            .collect();
        rows[0].word = R626ID_490F50_ROW0_WORD;
        rows[2].word = R626ID_490F50_ROW2_WORD;
        rows[2].hi16 = R626ID_490F50_ROW2_IDX_SUM;
        let rows: &[R626Id490fRow; 32] = rows.as_slice().try_into().unwrap();
        assert_eq!(r626id_490f50_candidate(0, rows), None);
        assert_eq!(
            r626id_490f50_candidate(R626ID_490F50_ROW2_FIELD, rows),
            Some(R626ID_490F50_ROW2_A1)
        );
        assert_eq!(
            r626id_490f50_candidate(R626ID_490F50_ROW2_FIELD, rows),
            Some(0x0068_F68C)
        );
        let mut dlg: Vec<R626Id490fRow> = (0..32)
            .map(|_| R626Id490fRow {
                word: 0,
                hi16: 0,
                hi18: 0,
            })
            .collect();
        dlg[5].hi16 = R626ID_490F50_DIALOG_ROW5_IDX_SUM;
        let dlg: &[R626Id490fRow; 32] = dlg.as_slice().try_into().unwrap();
        assert_eq!(
            r626id_490f50_candidate(R626ID_490F50_DIALOG_ROW5_FIELD, dlg),
            Some(R626ID_490F50_DIALOG_ROW5_A1)
        );
        assert_eq!(
            r626id_490f50_candidate(R626ID_490F50_DIALOG_ROW5_FIELD, dlg),
            Some(0x0069_549C)
        );
    }

    #[derive(Clone, Copy)]
    struct R626Id55Slot {
        word0: u32,
        field14: u32,
        field1c: u32,
    }

    fn r626id_55slot_model(
        slots: &[R626Id55Slot; 32],
        a1: u32,
        which: u8,
        lock_calls: &mut u32,
        lookup: impl FnOnce(usize, u8) -> Option<u32>,
    ) -> u32 {
        let i = (a1 & R626ID_55D8D0_SLOT_MASK) as usize;
        if slots[i].word0 != 0 {
            *lock_calls += 1;
        }
        let out = lookup(i, which).unwrap_or(0);
        if slots[i].word0 != 0 {
            *lock_calls += 1;
        }
        out
    }

    #[test]
    fn r626id_55d8d0_slot_lookup_returns_plus14() {
        assert_eq!(R626ID_55D8D0_SLOT_STRIDE, 104);
        assert_eq!(R626ID_55D8D0_SLOT_MASK, 0x1F);
        assert_eq!(R626ID_55D8D0_FIELD_D8D0, 0x14);
        assert_eq!(R626ID_55D8D0_FIELD_DD30, 0x1C);
        assert_eq!(R626ID_55D8D0_LOCK_OFFSET, 0x1C);
        assert_eq!(R626ID_55D8D0_SLOT0_WORD0_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R626ID_55D8D0_SLOT4_WORD0_DUMP, [1; 7]);
        assert_eq!(R626ID_55D8D0_BASE_DUMP[5], 0x1BCB_0000);
        assert_eq!(R626ID_55D8D0_SLOT0_FIELD14, 0x2748);
        let mut slots = [R626Id55Slot {
            word0: 0,
            field14: 0,
            field1c: 0,
        }; 32];
        slots[0] = R626Id55Slot {
            word0: 1,
            field14: 0x2748,
            field1c: 0x1111,
        };
        let lookup = |i: usize, which: u8| -> Option<u32> {
            if slots[i].word0 == 0 {
                None
            } else if which == 0 {
                Some(slots[i].field14)
            } else {
                Some(slots[i].field1c)
            }
        };
        let mut locks = 0u32;
        assert_eq!(
            r626id_55slot_model(&slots, 0, 0, &mut locks, lookup),
            0x2748
        );
        assert_eq!(locks, 2);
        locks = 0;
        assert_eq!(
            r626id_55slot_model(&slots, 0x20, 0, &mut locks, lookup),
            0x2748
        );
        assert_eq!(locks, 2);
        locks = 0;
        assert_eq!(
            r626id_55slot_model(&slots, 0, 1, &mut locks, lookup),
            0x1111
        );
        assert_eq!(locks, 2);
        let empty = [R626Id55Slot {
            word0: 0,
            field14: 0,
            field1c: 0,
        }; 32];
        locks = 0;
        assert_eq!(
            r626id_55slot_model(&empty, 0, 0, &mut locks, |_, _| None),
            0
        );
        assert_eq!(locks, 0);
    }

    #[test]
    fn r626id_55dd30_slot_lookup_returns_plus1c() {
        assert_eq!(R626ID_55D8D0_FIELD_DD30, 0x1C);
        assert_eq!(R626ID_55D8D0_FIELD_D8D0, 0x14);
        let mut slots = [R626Id55Slot {
            word0: 0,
            field14: 0,
            field1c: 0,
        }; 32];
        slots[4] = R626Id55Slot {
            word0: 1,
            field14: 0xAAAA,
            field1c: 0xBBBB,
        };
        let lookup = |i: usize, which: u8| -> Option<u32> {
            if slots[i].word0 == 0 {
                None
            } else if which == 0 {
                Some(slots[i].field14)
            } else {
                Some(slots[i].field1c)
            }
        };
        let mut locks = 0u32;
        assert_eq!(
            r626id_55slot_model(&slots, 4, 1, &mut locks, lookup),
            0xBBBB
        );
        assert_eq!(locks, 2);
        locks = 0;
        assert_eq!(
            r626id_55slot_model(&slots, 0x24, 1, &mut locks, lookup),
            0xBBBB
        );
        assert_eq!(locks, 2);
        assert_eq!(
            r626id_55slot_model(&slots, 4, 0, &mut locks, lookup),
            0xAAAA
        );
        assert_eq!(R626ID_55D8D0_LOOKUP, 0x0055_D240);
        assert_eq!(R626ID_55D8D0_LOCK, 0x0056_E610);
        assert_eq!(R626ID_55D8D0_UNLOCK, 0x0056_E630);
    }

    #[test]
    fn r626id_5763c0_locked_index_lookup() {
        assert_eq!(R626ID_5763C0_LOCK_GLOBAL_DUMP, [0u32; 7]);
        assert_eq!(R626ID_5763C0_TABLE_NONZERO, [0u32; 7]);
        assert_eq!(R626ID_5763C0_LIMIT_OFFSET, 0x10);
        assert_eq!(R626ID_5763C0_LOCK_GLOBAL, 0x005C_79B0);
        assert_eq!(R626ID_5763C0_TABLE, 0x00A1_1EB0);
        let mut limits = [10u32, 20, 60].into_iter();
        let mut seen = None;
        let (r, waits) = r626id_5763c0_model(7, 50, 9, true, &mut limits, |a1, a2, a4| {
            seen = Some((a1, a2, a4));
            77
        });
        assert_eq!((r, waits), (77, 2));
        assert_eq!(seen, Some((7, 50, 9)));
        let called = std::cell::Cell::new(0u32);
        let mut none = std::iter::empty();
        let (r, waits) = r626id_5763c0_model(7, 50, 9, false, &mut none, |_, _, _| {
            called.set(called.get() + 1);
            1
        });
        assert_eq!((r, waits), (0, 0));
        assert_eq!(called.get(), 0);
        assert_eq!(R626ID_5763C0_LOCK_INIT, 0x0055_5490);
        assert_eq!(R626ID_5763C0_GUARD, 0x0057_59B0);
        assert_eq!(R626ID_5763C0_LOOKUP, 0x0057_6330);
    }

    fn r626id_5763c0_model(
        a1: u32,
        a2: u32,
        a4: u32,
        guard: bool,
        limits: &mut dyn Iterator<Item = u32>,
        lookup: impl FnOnce(u32, u32, u32) -> i32,
    ) -> (i32, u32) {
        let mut waits = 0u32;
        if guard {
            let mut lim = limits.next().unwrap();
            while a2 > lim {
                waits += 1;
                lim = limits.next().unwrap();
            }
            (lookup(a1, a2, a4), waits)
        } else {
            (0, 0)
        }
    }

    fn r626id_57c1c0_model(v: &mut [f32]) -> Vec<u16> {
        let mut out = Vec::with_capacity(v.len());
        for x in v.iter_mut() {
            *x = ((*x as f64) + R626ID_57C1C0_MAGIC_F64) as f32;
            let m = x.to_bits() & R626ID_57C1C0_MASK;
            let code = if m <= R626ID_57C1C0_LOW_LIMIT || m >= R626ID_57C1C0_HIGH_LIMIT {
                m as u16
            } else if m >= R626ID_57C1C0_SPLIT {
                R626ID_57C1C0_CLAMP_HIGH
            } else {
                R626ID_57C1C0_CLAMP_LOW
            };
            out.push(code);
        }
        out
    }

    #[test]
    fn r626id_57c1c0_magic_add_masks_and_saturates() {
        assert_eq!(R626ID_57C1C0_MAGIC_DUMP, [0x4168_0000_0000_0000u64; 7]);
        assert_eq!(
            f64::from_bits(R626ID_57C1C0_MAGIC_BITS),
            R626ID_57C1C0_MAGIC_F64
        );
        assert_eq!(R626ID_57C1C0_MASK, 0x000F_FFFF);
        assert_eq!(R626ID_57C1C0_LOW_LIMIT, 0x7FFF);
        assert_eq!(R626ID_57C1C0_HIGH_LIMIT, 0xF8000);
        assert_eq!(R626ID_57C1C0_SPLIT, 0x80000);
        assert_eq!(R626ID_57C1C0_INPUT_STRIDE, 4);
        assert_eq!(R626ID_57C1C0_OUTPUT_STRIDE, 2);
        let mut v = [0.0f32, 1.0, -1.0, 32768.0, 524288.0, 1_015_809.0];
        let out = r626id_57c1c0_model(&mut v);
        assert_eq!(out, vec![0, 1, 0xFFFF, 0x7FFF, 0x8000, 0x8001]);
        assert_eq!(v[0].to_bits(), 0x4B40_0000);
        assert_eq!(v[1].to_bits(), 0x4B40_0001);
        assert_eq!(v[2].to_bits(), 0x4B3F_FFFF);
        assert_eq!(v[3].to_bits(), 0x4B40_8000);
        assert_eq!(v[4].to_bits(), 0x4B48_0000);
        assert_eq!(v[5].to_bits(), 0x4B4F_8001);
    }

    fn r626id_515310_model(a3: u32, first_nonzero: bool, a2_ptr: u32, calls: &mut Vec<u32>) -> u32 {
        if first_nonzero {
            calls.push(R626ID_515310_RESET);
            calls.push(R626ID_515310_DETACH);
        }
        match a3 {
            0 => {
                calls.push(R626ID_515310_CASE0);
                0
            }
            1 => {
                calls.push(R626ID_515310_CASE1);
                0
            }
            2 => {
                calls.push(R626ID_515310_CASE2);
                0
            }
            _ => a2_ptr.wrapping_add(R626ID_515310_OFFSET28),
        }
    }

    #[test]
    fn r626id_515310_reset_and_three_way_dispatch() {
        assert_eq!(R626ID_515310_STATE_DUMP, [[0u32; 7]; 4]);
        assert_eq!(R626ID_515310_STATE, 0x0085_26B8);
        assert_eq!(R626ID_515310_OFFSET28, 0x28);
        let mut calls = Vec::new();
        assert_eq!(r626id_515310_model(0, false, 0x1000, &mut calls), 0);
        assert_eq!(calls, vec![R626ID_515310_CASE0]);
        calls.clear();
        assert_eq!(r626id_515310_model(1, true, 0x1000, &mut calls), 0);
        assert_eq!(
            calls,
            vec![
                R626ID_515310_RESET,
                R626ID_515310_DETACH,
                R626ID_515310_CASE1
            ]
        );
        calls.clear();
        assert_eq!(r626id_515310_model(2, false, 0x1000, &mut calls), 0);
        assert_eq!(calls, vec![R626ID_515310_CASE2]);
        calls.clear();
        assert_eq!(r626id_515310_model(3, false, 0x1000, &mut calls), 0x1028);
        assert!(calls.is_empty());
        assert_eq!(R626ID_515310_CASE0, 0x004E_4FC0);
        assert_eq!(R626ID_515310_CASE1, 0x004E_52A0);
        assert_eq!(R626ID_515310_CASE2, 0x004E_5110);
        assert_eq!(R626ID_515310_RESET, 0x004E_C880);
        assert_eq!(R626ID_515310_DETACH, 0x004E_4F10);
    }

    fn r626id_5512a0_model(
        a1: u32,
        a2: u32,
        a3: u32,
        a4: u32,
        a5: u32,
        a6: u32,
        prep: impl FnOnce(u32, [u32; 4]),
        call: impl FnOnce(u32, [u32; 4], u32, [u32; 25]) -> u16,
    ) -> bool {
        let v9 = [a2, a4, a2.wrapping_add(a3), a4.wrapping_add(a5)];
        let mut v8 = [0u32; 25];
        v8[0] = R626ID_5512A0_TAG;
        v8[R626ID_5512A0_TAG_INDEX] = a6;
        prep(a1, v9);
        (call(a1, v9, R626ID_5512A0_CONST, v8) & 0xFFFF) == 0
    }

    #[test]
    fn r626id_5512a0_builds_rect_and_calls_vtable14() {
        assert_eq!(R626ID_5512A0_CONST, 0x0100_0400);
        assert_eq!(R626ID_5512A0_CONST, 16_778_240);
        assert_eq!(R626ID_5512A0_TAG, 100);
        assert_eq!(R626ID_5512A0_TAG_INDEX, 20);
        assert_eq!(R626ID_5512A0_VTABLE_OFFSET, 0x14);
        assert_eq!(R626ID_5512A0_PREP, 0x0054_F680);
        let mut prep_seen = None;
        let mut call_seen = None;
        let ok = r626id_5512a0_model(
            0x5000,
            10,
            5,
            20,
            7,
            99,
            |a1, v9| prep_seen = Some((a1, v9)),
            |a1, v9, c, v8| {
                call_seen = Some((a1, v9, c, v8));
                0
            },
        );
        assert!(ok);
        assert_eq!(prep_seen, Some((0x5000, [10, 20, 15, 27])));
        let (ca, cv9, cc, cv8) = call_seen.unwrap();
        assert_eq!((ca, cv9, cc), (0x5000, [10, 20, 15, 27], 0x0100_0400));
        assert_eq!(cv8[0], 100);
        assert_eq!(cv8[20], 99);
        assert!(r626id_5512a0_model(
            0x5000,
            10,
            5,
            20,
            7,
            99,
            |_, _| {},
            |_, _, _, _| 0u16
        ));
        assert!(!r626id_5512a0_model(
            0x5000,
            10,
            5,
            20,
            7,
            99,
            |_, _| {},
            |_, _, _, _| 1
        ));
    }

    fn r626id_553ab0_model(free_ok: bool, decoded: u32, a2: u32, calls: &mut Vec<u32>) -> u32 {
        calls.push(R626ID_553AB0_BIND);
        calls.push(R626ID_553AB0_FREE);
        let mut v2 = 0u32;
        if free_ok {
            v2 = if decoded != 0 { decoded } else { a2 };
        }
        calls.push(R626ID_553AB0_BIND);
        v2
    }

    #[test]
    fn r626id_553ab0_free_decode_roundtrip() {
        assert_eq!(R626ID_553AB0_BUF_SIZE, 0x100);
        assert_eq!(R626ID_553AB0_CLAMP_LO, 8);
        assert_eq!(R626ID_553AB0_CLAMP_HI, 0x100);
        assert_eq!(R626ID_553AB0_FREE, 0x0054_D950);
        assert_eq!(R626ID_553AB0_BIND, 0x0054_D970);
        assert_eq!(R626ID_553AB0_DECODE, 0x0056_DD30);
        let mut calls = Vec::new();
        assert_eq!(r626id_553ab0_model(false, 0x1234, 0x55, &mut calls), 0);
        assert_eq!(
            calls,
            vec![R626ID_553AB0_BIND, R626ID_553AB0_FREE, R626ID_553AB0_BIND]
        );
        calls.clear();
        assert_eq!(r626id_553ab0_model(true, 0x1234, 0x55, &mut calls), 0x1234);
        assert_eq!(calls.len(), 3);
        calls.clear();
        assert_eq!(r626id_553ab0_model(true, 0, 0x55, &mut calls), 0x55);
        assert_eq!(calls.len(), 3);
    }

    fn r626id_557a60_model(
        state: &mut i32,
        first: impl FnOnce() -> i32,
        second: impl FnOnce() -> i32,
        a3: u32,
    ) -> i32 {
        if *state < 0 {
            if *state >= -4 {
                *state -= 1;
            } else if first() != 0 {
                *state = -1;
            }
        }
        let r = second();
        if r != 0 {
            a3 as i32
        } else {
            r
        }
    }

    #[test]
    fn r626id_557a60_state_decay_and_retry() {
        assert_eq!(R626ID_557A60_STATE_OFFSET, 0x4C);
        assert_eq!(R626ID_557A60_OBJ_OFFSET, 0x50);
        assert_eq!(R626ID_557A60_DATA_OFFSET, 0x38);
        assert_eq!(R626ID_557A60_VTABLE_OFFSET, 0x0C);
        assert_eq!(R626ID_557A60_CALL_OFFSET, 0x50);
        assert_eq!(R626ID_557A60_FIRST_EBX, 0x71);
        assert_eq!(R626ID_557A60_SECOND_EBX, 0x3D);
        let mut state = 0i32;
        let first_called = std::cell::Cell::new(0u32);
        let r = r626id_557a60_model(
            &mut state,
            || {
                first_called.set(first_called.get() + 1);
                1
            },
            || 0,
            0x77,
        );
        assert_eq!((r, state), (0, 0));
        assert_eq!(first_called.get(), 0);
        state = -1;
        let r = r626id_557a60_model(&mut state, || panic!("not called"), || 5, 0x77);
        assert_eq!((r, state), (0x77, -2));
        state = -4;
        let r = r626id_557a60_model(&mut state, || 0, || 0, 0x77);
        assert_eq!((r, state), (0, -5));
        let r = r626id_557a60_model(&mut state, || 1, || 0, 0x77);
        assert_eq!((r, state), (0, -1));
    }

    #[test]
    fn r626id_4798d0_allocates_three_resources_and_registers() {
        assert_eq!(R626ID_4798D0_GLOBAL_DUMP, [[0u32; 7]; 3]);
        assert_eq!(R626ID_4798D0_ALLOC_IDS, [0x3D3, 0x2FB, 0x2FC]);
        assert_eq!(
            R626ID_4798D0_GLOBALS,
            [0x0068_C320, 0x0068_C324, 0x0068_C328]
        );
        assert_eq!(R626ID_4798D0_REG_ARGS, [1, 0x0068_C320, 0x0068_C324, 2]);
        assert_eq!(R626ID_4798D0_STACK_ARGS, [0, 0, 0]);
        assert_eq!(R626ID_4798D0_CALLBACK, 0x0047_9860);
        assert_eq!(R626ID_4798D0_RETURN, 2);
        let g = [
            0x1000 + R626ID_4798D0_ALLOC_IDS[0],
            0x1000 + R626ID_4798D0_ALLOC_IDS[1],
            0x1000 + R626ID_4798D0_ALLOC_IDS[2],
        ];
        assert_eq!(g, [0x13D3, 0x12FB, 0x12FC]);
        assert_eq!(R626ID_4798D0_REG_ARGS[1], R626ID_4798D0_GLOBALS[0]);
        assert_eq!(R626ID_4798D0_REG_ARGS[2], R626ID_4798D0_GLOBALS[1]);
    }

    fn r626id_4926e0_model(a1: u32, probe: i32, out: &mut u8, flag: &mut u8) -> i32 {
        if a1 == 3 {
            *out = 1;
            2
        } else if a1 == 1 {
            if probe == 0 {
                *out = 1;
                *flag = 1;
                10
            } else if probe == 1 {
                *out = 1;
                *flag = 0;
                2
            } else {
                *out = 0;
                2
            }
        } else {
            *out = 0;
            2
        }
    }

    #[test]
    fn r626id_4926e0_mode_probe_sets_flag() {
        assert_eq!(R626ID_4926E0_FLAG_DUMP, [0u8; 7]);
        assert_eq!(R626ID_4926E0_FLAG, 0x0072_9455);
        assert_eq!(R626ID_4926E0_PROBE, 0x0048_19F0);
        let mut out = 9u8;
        let mut flag = 9u8;
        assert_eq!(r626id_4926e0_model(3, 0, &mut out, &mut flag), 2);
        assert_eq!(out, 1);
        out = 9;
        assert_eq!(r626id_4926e0_model(1, 0, &mut out, &mut flag), 10);
        assert_eq!((out, flag), (1, 1));
        out = 9;
        flag = 9;
        assert_eq!(r626id_4926e0_model(1, 1, &mut out, &mut flag), 2);
        assert_eq!((out, flag), (1, 0));
        out = 9;
        flag = 9;
        assert_eq!(r626id_4926e0_model(1, 2, &mut out, &mut flag), 2);
        assert_eq!((out, flag), (0, 9));
        out = 9;
        assert_eq!(r626id_4926e0_model(2, 0, &mut out, &mut flag), 2);
        assert_eq!(out, 0);
    }

    #[test]
    fn r626id_49ae70_allocates_three_resources_and_registers() {
        assert_eq!(R626ID_49AE70_GLOBAL_DUMP, [[0u32; 7]; 3]);
        assert_eq!(R626ID_49AE70_ALLOC_IDS, [0x2FB, 0x2FC, 0x378]);
        assert_eq!(
            R626ID_49AE70_GLOBALS,
            [0x0072_B3D8, 0x0072_B3DC, 0x0072_B3E0]
        );
        assert_eq!(R626ID_49AE70_REG_ARGS, [1, 0x0072_B3E0, 0x0072_B3D8, 2]);
        assert_eq!(R626ID_49AE70_STACK_ARGS, [0, 1, 0]);
        assert_eq!(R626ID_49AE70_CALLBACK, 0x0049_ADF0);
        assert_eq!(R626ID_49AE70_RETURN, 2);
        assert_eq!(R626ID_49AE70_REG_ARGS[1], R626ID_49AE70_GLOBALS[2]);
        assert_eq!(R626ID_49AE70_REG_ARGS[2], R626ID_49AE70_GLOBALS[0]);
        assert_eq!(R626ID_49AE70_STACK_ARGS[1], 1);
    }

    fn r626id_559300_model(
        count: &mut u32,
        wsa_ok: bool,
        maxudp: u16,
        socket_ok: bool,
        post: &mut u32,
        close: &mut u32,
    ) -> i32 {
        if *count == 0 && !wsa_ok {
            return 0;
        }
        if socket_ok {
            *post += 1;
            *close += 1;
        }
        *count += 1;
        if maxudp == 0 {
            R626ID_559300_CAP as i32
        } else {
            let r = maxudp as i32 - 2;
            if r > R626ID_559300_CAP as i32 {
                R626ID_559300_CAP as i32
            } else {
                r
            }
        }
    }

    #[test]
    fn r626id_559300_wsa_startup_udp_cap() {
        assert_eq!(R626ID_559300_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R626ID_559300_MAXUDP_DUMP, [0u16; 7]);
        assert_eq!(R626ID_559300_WSA_VERSION, 0x101);
        assert_eq!(R626ID_559300_WSADATA, 0x009E_D410);
        assert_eq!(R626ID_559300_MAXUDP, 0x009E_D598);
        assert_eq!(R626ID_559300_CAP, 1024);
        assert_eq!(R626ID_559300_POST_ARG, 0x00A1_1E40);
        assert_eq!(R626ID_559300_WSA_STARTUP, 0x0058_E8F6);
        assert_eq!(R626ID_559300_SOCKET, 0x0058_E8F0);
        assert_eq!(R626ID_559300_CLOSE, 0x0058_E8EA);
        assert_eq!(R626ID_559300_POST, 0x0057_23A0);
        let mut count = 0u32;
        let mut post = 0u32;
        let mut close = 0u32;
        assert_eq!(
            r626id_559300_model(&mut count, true, 0, true, &mut post, &mut close),
            1024
        );
        assert_eq!((count, post, close), (1, 1, 1));
        count = 0;
        post = 0;
        close = 0;
        assert_eq!(
            r626id_559300_model(&mut count, false, 0, true, &mut post, &mut close),
            0
        );
        assert_eq!((count, post, close), (0, 0, 0));
        count = 1;
        assert_eq!(
            r626id_559300_model(&mut count, false, 0, false, &mut post, &mut close),
            1024
        );
        assert_eq!((count, post, close), (2, 0, 0));
        count = 1;
        for (udp, want) in [
            (0u16, 1024i32),
            (1, -1),
            (2, 0),
            (500, 498),
            (1026, 1024),
            (1027, 1024),
            (2000, 1024),
            (65535, 1024),
        ] {
            assert_eq!(
                r626id_559300_model(&mut count, true, udp, true, &mut post, &mut close),
                want
            );
        }
    }

    fn r626id_57c0d0_model(pairs: &mut [[f32; 2]]) -> Vec<u8> {
        let mut out = Vec::new();
        for p in pairs.iter_mut() {
            let sum = (p[1] as f64) + (p[0] as f64);
            let v = (sum * R626ID_57C0D0_SCALE + R626ID_57C0D0_MAGIC) as f32;
            p[0] = v;
            let m = v.to_bits() & R626ID_57C0D0_MASK;
            let b = if m <= R626ID_57C0D0_LOW_LIMIT || m >= R626ID_57C0D0_HIGH_LIMIT {
                (m as u8).wrapping_add(R626ID_57C0D0_BIAS)
            } else if m >= R626ID_57C0D0_SPLIT {
                R626ID_57C0D0_CLAMP_LOW
            } else {
                R626ID_57C0D0_CLAMP_HIGH
            };
            out.push(b);
        }
        out
    }

    #[test]
    fn r626id_57c0d0_pair_filter_rounds_and_quantizes() {
        assert_eq!(R626ID_57C0D0_SCALE_DUMP, [0x3F60_0000_0000_0000u64; 7]);
        assert_eq!(R626ID_57C0D0_MAGIC_DUMP, [0x4168_0000_0000_0000u64; 7]);
        assert_eq!(
            f64::from_bits(R626ID_57C0D0_SCALE_BITS),
            R626ID_57C0D0_SCALE
        );
        assert_eq!(f64::from_bits(R626ID_57C0D0_SCALE_BITS), 0.001_953_125);
        assert_eq!(R626ID_57C0D0_MAGIC, 12_582_912.0);
        assert_eq!(R626ID_57C0D0_MASK, 0x000F_FFFF);
        assert_eq!(R626ID_57C0D0_LOW_LIMIT, 0x7F);
        assert_eq!(R626ID_57C0D0_HIGH_LIMIT, 0xFFF80);
        assert_eq!(R626ID_57C0D0_SPLIT, 0x80000);
        assert_eq!(R626ID_57C0D0_BIAS, 0x80);
        assert_eq!(R626ID_57C0D0_INPUT_STRIDE, 8);
        assert_eq!(R626ID_57C0D0_OUTPUT_STRIDE, 1);
        let mut pairs = [
            [0.0f32, 0.0],
            [512.0, 0.0],
            [-512.0, 0.0],
            [65536.0, 0.0],
            [268_435_456.0, 0.0],
            [256.0, 256.0],
        ];
        let out = r626id_57c0d0_model(&mut pairs);
        assert_eq!(out, vec![0x80, 0x81, 0x7F, 0xFF, 0x00, 0x81]);
        assert_eq!(pairs[0][0].to_bits(), 0x4B40_0000);
        assert_eq!(pairs[1][0].to_bits(), 0x4B40_0001);
        assert_eq!(pairs[2][0].to_bits(), 0x4B3F_FFFF);
        assert_eq!(pairs[3][0].to_bits(), 0x4B40_0080);
        assert_eq!(pairs[4][0].to_bits(), 0x4B48_0000);
    }

    fn r626id_492330_model(global: u32, start: u32, rows: &[u32], results: &[u32]) -> u32 {
        if global == 0 {
            return 0;
        }
        let mut i = start as usize;
        loop {
            let v = rows.get(i).copied().unwrap_or(0);
            if v == 0 {
                return 0;
            }
            if v == 3 {
                return results.get(i).copied().unwrap_or(0);
            }
            i += 1;
        }
    }

    #[test]
    fn r626id_492330_scans_rows_for_kind3() {
        assert_eq!(R626ID_492330_GLOBAL_DUMP, [0, 0, 0, 0, 0, 0x0068_C870, 0]);
        assert_eq!(R626ID_492330_TABLE, 0x0068_DB34);
        assert_eq!(R626ID_492330_ROW_BYTES, 280);
        assert_eq!(R626ID_492330_RESULT_OFFSET, 0x58);
        assert_eq!(R626ID_492330_RESULT_OFFSET, 22 * 4);
        assert_eq!(R626ID_492330_START_FIELD, 0x16);
        assert_eq!(R626ID_492330_DIALOG_ROWS, [6, 6, 6, 3]);
        let results = [0x4EBFD0u32, 0x4EBFD0, 0x4EBFD0, 0x0321_8A75];
        assert_eq!(
            r626id_492330_model(0x0068_C870, 0, &R626ID_492330_DIALOG_ROWS, &results),
            R626ID_492330_DIALOG_RESULT
        );
        assert_eq!(R626ID_492330_DIALOG_RESULT, 0x0321_8A75);
        assert_eq!(
            r626id_492330_model(0, 0, &R626ID_492330_DIALOG_ROWS, &results),
            0
        );
        assert_eq!(r626id_492330_model(0x0068_C870, 0, &[6, 0], &results), 0);
    }

    fn r626id_4f82a0_model(mode: u32, handle: &mut u32, calls: &mut Vec<u32>) -> u32 {
        calls.push(R626ID_4F82A0_CLOSE);
        *handle = 0;
        match mode {
            1..=3 => {
                calls.push(R626ID_4F82A0_OPEN_URL);
                calls.push(R626ID_4F82A0_URL_PTRS[(mode - 1) as usize]);
                0
            }
            4 => {
                calls.push(R626ID_4F82A0_PREP);
                calls.push(R626ID_4F82A0_ARG);
                calls.push(R626ID_4F82A0_ARG);
                calls.push(R626ID_4F82A0_SPAWN);
                0
            }
            _ => mode,
        }
    }

    #[test]
    fn r626id_4f82a0_handle_close_and_launch_dispatch() {
        assert_eq!(R626ID_4F82A0_HANDLE_DUMP, [0u32; 7]);
        assert_eq!(R626ID_4F82A0_MODE_DUMP, [0u32; 7]);
        assert_eq!(R626ID_4F82A0_HANDLE, 0x0082_5814);
        assert_eq!(R626ID_4F82A0_MODE, 0x0082_5820);
        assert_eq!(
            R626ID_4F82A0_URL_PTRS,
            [0x0059_A669, 0x0059_A685, 0x0059_A6A2]
        );
        assert_eq!(
            R626ID_4F82A0_URL_STRS,
            [
                "http://www.NeedForSpeed.com",
                "http://www.cars.earacing.com",
                "http://www.EARacing.com"
            ]
        );
        let mut handle = 0x1234u32;
        let mut calls = Vec::new();
        assert_eq!(r626id_4f82a0_model(0, &mut handle, &mut calls), 0);
        assert_eq!(handle, 0);
        assert_eq!(calls, vec![R626ID_4F82A0_CLOSE]);
        handle = 0x1234;
        calls.clear();
        assert_eq!(r626id_4f82a0_model(5, &mut handle, &mut calls), 5);
        assert_eq!(handle, 0);
        assert_eq!(calls, vec![R626ID_4F82A0_CLOSE]);
        for mode in 1..=3u32 {
            handle = 0x99;
            calls.clear();
            assert_eq!(r626id_4f82a0_model(mode, &mut handle, &mut calls), 0);
            assert_eq!(
                calls,
                vec![
                    R626ID_4F82A0_CLOSE,
                    R626ID_4F82A0_OPEN_URL,
                    R626ID_4F82A0_URL_PTRS[(mode - 1) as usize]
                ]
            );
        }
        handle = 0x99;
        calls.clear();
        assert_eq!(r626id_4f82a0_model(4, &mut handle, &mut calls), 0);
        assert_eq!(
            calls,
            vec![
                R626ID_4F82A0_CLOSE,
                R626ID_4F82A0_PREP,
                R626ID_4F82A0_ARG,
                R626ID_4F82A0_ARG,
                R626ID_4F82A0_SPAWN
            ]
        );
        let f0 = 0xAu32;
        let g1 = 0xBu32;
        let g2 = 0xCu32;
        assert_eq!([1u32, g2, g1, f0], [1, 0xC, 0xB, 0xA]);
    }

    #[derive(Default, Clone, Copy)]
    struct R626Id4fbState {
        c2: u16,
        d518: u32,
        w50c: u16,
        d51c: u32,
        w50e: u16,
        w512: u16,
    }

    fn r626id_4fb8e0_model(
        a1: u32,
        st: &mut R626Id4fbState,
        probe: impl FnOnce(u32) -> u16,
        apply: impl FnOnce(i32),
        clear: impl FnOnce(u32),
    ) -> (i32, bool, bool, bool) {
        st.c2 = 1;
        let mut probed = false;
        let mut applied = false;
        let mut cleared = false;
        if st.d518 == 3 && st.w50c != 0 {
            probed = true;
            let v = (probe(a1) as i16) as i32;
            if v > -1 {
                applied = true;
                apply(v);
            }
            if st.d51c == 2 && a1 != 0 {
                cleared = true;
                clear(a1.wrapping_add(R626ID_4FB8E0_FIELD_OFFSET));
            }
        } else {
            st.w50e = 1;
            st.w512 = 1;
        }
        (0, probed, applied, cleared)
    }

    #[test]
    fn r626id_4fb8e0_state_flag_gate() {
        assert_eq!(R626ID_4FB8E0_8264C2_DUMP, [0u16; 7]);
        assert_eq!(R626ID_4FB8E0_826518_DUMP, [0u32; 7]);
        assert_eq!(R626ID_4FB8E0_82650C_DUMP, [1u16; 7]);
        assert_eq!(R626ID_4FB8E0_82651C_DUMP, [0u32; 7]);
        assert_eq!(R626ID_4FB8E0_82650E_DUMP, [0u16; 7]);
        assert_eq!(R626ID_4FB8E0_826512_DUMP, [0u16; 7]);
        assert_eq!(R626ID_4FB8E0_FIELD_OFFSET, 0x28);
        assert_eq!(R626ID_4FB8E0_PROBE, 0x004F_BB50);
        assert_eq!(R626ID_4FB8E0_APPLY, 0x004F_21A0);
        let mut st = R626Id4fbState {
            c2: 0,
            d518: 0,
            w50c: 1,
            d51c: 0,
            w50e: 0,
            w512: 0,
        };
        let mut applied = 0u32;
        let (ret, probed, was_applied, cleared) = r626id_4fb8e0_model(
            0x1000,
            &mut st,
            |_| panic!("probe not reached"),
            |_| applied += 1,
            |_| panic!("clear not reached"),
        );
        assert_eq!(
            (ret, probed, was_applied, cleared),
            (0, false, false, false)
        );
        assert_eq!((st.c2, st.w50e, st.w512), (1, 1, 1));
        assert_eq!(applied, 0);
        let mut st = R626Id4fbState {
            c2: 0,
            d518: 3,
            w50c: 1,
            d51c: 2,
            w50e: 0,
            w512: 0,
        };
        let mut cleared_at = None;
        let (ret, probed, was_applied, cleared) = r626id_4fb8e0_model(
            0x1000,
            &mut st,
            |_| 0x8000,
            |_| panic!("not applied"),
            |p| cleared_at = Some(p),
        );
        assert_eq!((ret, probed, was_applied, cleared), (0, true, false, true));
        assert_eq!(cleared_at, Some(0x1028));
        assert_eq!((st.w50e, st.w512), (0, 0));
        let mut st = R626Id4fbState {
            c2: 0,
            d518: 3,
            w50c: 1,
            d51c: 2,
            w50e: 0,
            w512: 0,
        };
        let mut applied_v = None;
        let (_, _, was_applied, _) =
            r626id_4fb8e0_model(0x1000, &mut st, |_| 0xFFFF, |v| applied_v = Some(v), |_| {});
        assert!(!was_applied);
        assert_eq!(applied_v, None);
        let (_, _, was_applied, _) =
            r626id_4fb8e0_model(0x1000, &mut st, |_| 1, |v| applied_v = Some(v), |_| {});
        assert!(was_applied);
        assert_eq!(applied_v, Some(1));
    }

    fn r626id_568950_model(lo: u32, hi: u32, shift: u32) -> [u32; 2] {
        if shift >= R626ID_568950_SHIFT_BOUNDARY {
            [0, lo << ((shift - 32) & 31)]
        } else if shift == 0 {
            [lo, hi]
        } else {
            [lo << shift, (lo >> (32 - shift)) | (hi << shift)]
        }
    }

    #[test]
    fn r626id_568950_64bit_shift_left() {
        assert_eq!(R626ID_568950_SHIFT_BOUNDARY, 32);
        let lo = 0x1234_5678u32;
        let hi = 0x9ABC_DEF0u32;
        assert_eq!(r626id_568950_model(lo, hi, 0), [lo, hi]);
        assert_eq!(r626id_568950_model(lo, hi, 4), [0x2345_6780, 0xABCD_EF01]);
        assert_eq!(r626id_568950_model(lo, hi, 32), [0, 0x1234_5678]);
        assert_eq!(r626id_568950_model(lo, hi, 33), [0, 0x2468_ACF0]);
        assert_eq!(r626id_568950_model(lo, hi, 36), [0, 0x2345_6780]);
        assert_eq!(r626id_568950_model(0, 0, 5), [0, 0]);
    }

    fn r626id_46e2d0_model(
        arg: u32,
        table: &[Option<u32>; 16],
        flags: &[u32; 16],
        target: u32,
        dispatch: &mut dyn FnMut(u32, u32) -> u32,
    ) -> u32 {
        if arg == 16 || arg == 19 {
            let mut last = 0u32;
            for i in 0..16u32 {
                last = r626id_46e2d0_model(i, table, flags, target, dispatch);
            }
            return last;
        }
        if arg < 16 {
            if let Some(obj) = table[arg as usize] {
                if flags[arg as usize] & R626ID_46E2D0_FLAG_BIT != 0 {
                    return dispatch(obj, target);
                }
                return arg * R626ID_46E2D0_MULT;
            }
        }
        arg
    }

    #[test]
    fn r626id_46e2d0_leaf_dispatch_flag_bit8_arg4() {
        assert_eq!(R626ID_46E2D0_FLAG_STRIDE, 136);
        assert_eq!(R626ID_46E2D0_FLAG_BIT, 8);
        assert_eq!(R626ID_46E2D0_SLOTS, 16);
        assert_eq!(R626ID_46E2D0_SPECIAL, [16, 19]);
        assert_eq!(R626ID_46E2D0_MULT, 17);
        assert_eq!(R626ID_46E2D0_VTABLE_OFFSET, 0x58);
        assert_eq!(R626ID_46E2D0_ARG, 4);
        assert_eq!(R626ID_46E350_ARG, 8);
        assert_eq!(R626ID_46E2D0_TABLE_OTHER_NONZERO, [0u32; 7]);
        assert_eq!(R626ID_46E2D0_FLAG0_DUMP, [1u32; 7]);
        let mut table = [None; 16];
        table[0] = Some(R626ID_46E2D0_TABLE_FIRST_DUMP[0]);
        let mut flags = [0u32; 16];
        flags[0] = 1;
        let mut dispatch = |obj: u32, target: u32| -> u32 {
            let _ = (obj, target);
            0xDEAD
        };
        assert_eq!(r626id_46e2d0_model(0, &table, &flags, 4, &mut dispatch), 0);
        for i in 1..16u32 {
            assert_eq!(r626id_46e2d0_model(i, &table, &flags, 4, &mut dispatch), i);
        }
        assert_eq!(
            r626id_46e2d0_model(16, &table, &flags, 4, &mut dispatch),
            15
        );
        assert_eq!(
            r626id_46e2d0_model(19, &table, &flags, 4, &mut dispatch),
            15
        );
        assert_eq!(
            r626id_46e2d0_model(17, &table, &flags, 4, &mut dispatch),
            17
        );
        assert_eq!(
            r626id_46e2d0_model(u32::MAX, &table, &flags, 4, &mut dispatch),
            u32::MAX
        );
        table[3] = Some(0xABC);
        flags[3] = 8;
        let mut seen = None;
        let mut dispatch = |obj: u32, target: u32| -> u32 {
            seen = Some((obj, target));
            0x1234
        };
        assert_eq!(
            r626id_46e2d0_model(3, &table, &flags, R626ID_46E2D0_ARG, &mut dispatch),
            0x1234
        );
        assert_eq!(seen, Some((0xABC, 4)));
    }

    #[test]
    fn r626id_46e350_leaf_dispatch_flag_bit8_arg8() {
        let mut table = [None; 16];
        table[0] = Some(R626ID_46E2D0_TABLE_FIRST_DUMP[6]);
        let mut flags = [0u32; 16];
        flags[0] = 1;
        let mut dispatch = |_: u32, _: u32| -> u32 { 0 };
        assert_eq!(r626id_46e2d0_model(0, &table, &flags, 8, &mut dispatch), 0);
        assert_eq!(r626id_46e2d0_model(5, &table, &flags, 8, &mut dispatch), 5);
        assert_eq!(
            r626id_46e2d0_model(16, &table, &flags, 8, &mut dispatch),
            15
        );
        assert_eq!(
            r626id_46e2d0_model(19, &table, &flags, 8, &mut dispatch),
            15
        );
        assert_eq!(
            r626id_46e2d0_model(18, &table, &flags, 8, &mut dispatch),
            18
        );
        table[7] = Some(0x77);
        flags[7] = 8;
        let mut seen = None;
        let mut dispatch = |obj: u32, target: u32| -> u32 {
            seen = Some((obj, target));
            0x5678
        };
        assert_eq!(
            r626id_46e2d0_model(7, &table, &flags, R626ID_46E350_ARG, &mut dispatch),
            0x5678
        );
        assert_eq!(seen, Some((0x77, 8)));
        assert_eq!(R626ID_46E350_ARG, 8);
        assert_eq!(R626ID_46E2D0_TABLE, 0x0068_9448);
        assert_eq!(R626ID_46E2D0_FLAGS, 0x0068_952C);
    }

    #[derive(Clone, Copy)]
    struct R626Id587Ring {
        base: u32,
        pos: u32,
        start: u32,
        end: u32,
        shift: u32,
    }

    fn r626id_587730_model(
        ring: &mut R626Id587Ring,
        src: &[u8],
        count: &mut u32,
        out: &mut Vec<u8>,
    ) -> i32 {
        while *count > 0 {
            let mut v4 = ring.end.wrapping_sub(ring.pos).wrapping_add(1);
            if *count < v4 {
                v4 = *count;
            }
            *count -= v4;
            let bytes = (v4 << ring.shift) as usize;
            let at = ring.base as usize + ((ring.pos << ring.shift) as usize);
            out.extend_from_slice(&src[at..at + bytes]);
            ring.pos = ring.pos.wrapping_add(v4);
            if ring.pos > ring.end {
                ring.pos = ring.start;
            }
        }
        1
    }

    #[test]
    fn r626id_587730_ring_copy_loop() {
        assert_eq!(R626ID_587730_BASE_OFFSET, 0);
        assert_eq!(R626ID_587730_POS_OFFSET, 4);
        assert_eq!(R626ID_587730_START_OFFSET, 8);
        assert_eq!(R626ID_587730_END_OFFSET, 0xC);
        assert_eq!(R626ID_587730_SHIFT_OFFSET, 0x10);
        let src: Vec<u8> = (0..64u8).collect();
        let mut ring = R626Id587Ring {
            base: 0,
            pos: 0,
            start: 0,
            end: 3,
            shift: 2,
        };
        let mut count = 10u32;
        let mut out = Vec::new();
        assert_eq!(
            r626id_587730_model(&mut ring, &src, &mut count, &mut out),
            1
        );
        assert_eq!(count, 0);
        assert_eq!(ring.pos, 2);
        assert_eq!(out.len(), 40);
        let mut want = Vec::new();
        want.extend_from_slice(&src[0..16]);
        want.extend_from_slice(&src[0..16]);
        want.extend_from_slice(&src[0..8]);
        assert_eq!(out, want);
        let mut ring = R626Id587Ring {
            base: 0,
            pos: 2,
            start: 2,
            end: 3,
            shift: 1,
        };
        let mut count = 5u32;
        let mut out = Vec::new();
        assert_eq!(
            r626id_587730_model(&mut ring, &src, &mut count, &mut out),
            1
        );
        assert_eq!(count, 0);
        assert_eq!(ring.pos, 3);
        let mut want = Vec::new();
        want.extend_from_slice(&src[4..8]);
        want.extend_from_slice(&src[4..8]);
        want.extend_from_slice(&src[4..6]);
        assert_eq!(out, want);
        let mut count = 0u32;
        let mut out = Vec::new();
        let mut ring = R626Id587Ring {
            base: 0,
            pos: 2,
            start: 0,
            end: 3,
            shift: 0,
        };
        assert_eq!(
            r626id_587730_model(&mut ring, &src, &mut count, &mut out),
            1
        );
        assert!(out.is_empty());
        assert_eq!(ring.pos, 2);
    }
}
