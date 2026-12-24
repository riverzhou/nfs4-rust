//! Round 626 Batch HY -- dump-numeric alignment of 26 functions (85-88 B, T1).
//!
//! Evidence comes only from the decompiled bodies and the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, never raw VA indexing). All 26
//! bodies are byte-identical in 7/7 dumps. Every target has `callers=0`, so the
//! models below are driven by dumped globals/immediates and synthetic inputs;
//! external callees are opaque closures.
//!
//! Groups:
//! * 12 x 85 B: TAPI lazy thunks (`58A203..58C1F7`) caching a function pointer
//!   in a global slot (all slots are 0 in 7/7 dumps; name strings are dumped).
//! * 2 x 85 B: `485EC0` (state-3 / state-1 flag probe) and `4BFDC0` (indexed
//!   table pair, table index is -1 in 7/7 dumps).
//! * 3 x 86 B: `444190` (CEB_DEFAULT lookup + callback), `517300` (shutdown
//!   gate, all globals 0 in 7/7 dumps), `56BAF0` (4-byte stride -> 3-byte copy).
//! * 6 x 87 B: `43C6B0`/`43C710` (field +4 / +8 write + dirty flag), `483210`
//!   (shade ramp from 726EA8=255), `4E6320` (four u16 copies with +/-16),
//!   `549F70` (four tag dispatch), `55E2E0` (tail dword vs CRC compare).
//! * 3 x 88 B: `463680` (toggle + 0x1C9/0x1CA lookup), `48B2C0` (mod-3
//!   advance), `48B6A0` (clear then set low bit on two objects).

#![allow(dead_code)]

pub const R626HY_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R626HY_NAMES: [&str; 26] = [
    "sub_485EC0",
    "sub_4BFDC0",
    "sub_58A203",
    "sub_58A258",
    "sub_58A2AD",
    "sub_58A8A8",
    "sub_58A8FD",
    "sub_58A952",
    "sub_58ADE4",
    "sub_58AE39",
    "sub_58AE8E",
    "sub_58B483",
    "sub_58B4D8",
    "sub_58C1F7",
    "sub_444190",
    "sub_517300",
    "sub_56BAF0",
    "sub_43C6B0",
    "sub_43C710",
    "sub_483210",
    "sub_4E6320",
    "sub_549F70",
    "sub_55E2E0",
    "sub_463680",
    "sub_48B2C0",
    "sub_48B6A0",
];

pub const R626HY_EAS: [u32; 26] = [
    0x0048_5EC0,
    0x004B_FDC0,
    0x0058_A203,
    0x0058_A258,
    0x0058_A2AD,
    0x0058_A8A8,
    0x0058_A8FD,
    0x0058_A952,
    0x0058_ADE4,
    0x0058_AE39,
    0x0058_AE8E,
    0x0058_B483,
    0x0058_B4D8,
    0x0058_C1F7,
    0x0044_4190,
    0x0051_7300,
    0x0056_BAF0,
    0x0043_C6B0,
    0x0043_C710,
    0x0048_3210,
    0x004E_6320,
    0x0054_9F70,
    0x0055_E2E0,
    0x0046_3680,
    0x0048_B2C0,
    0x0048_B6A0,
];

pub const R626HY_SIZES: [u16; 26] = [
    85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 86, 86, 86, 87, 87, 87, 87, 87, 87, 88,
    88, 88,
];

pub const R626HY_CODE_SHA256: [&str; 26] = [
    "7e8ac3f41351ce62448934ffc90d3f0c3d446f674ed874d42e6d876f2f9912b1",
    "aa2da4c016f31a2bee1a0e4e04b41f1a7e57d2d864933034002d7dc745f4383e",
    "938834be7d7c2d8a7afdfd07f008210479b8d33610d94228b3f2676aec878046",
    "09f73e5dac51b0dbe181bc0eb3d29cc7906b39c51cfe2cd3fae6dac717147108",
    "9c25996e7a3b54fd23efb927622acedb334e2dc6ce71213b0756ec1af1bc1e7d",
    "4bf9cfa918a16e3f5883a89bd778a6247e8f8511aa58d05dbb765c71bcca8846",
    "edadc6a66aa9627fe70269e291a32d2f8d4c7228f4ab1d3239112c8d2d2972d1",
    "9724e4fa6aa700c1357e592461f6b560355509b5a82ea4ea7e46e80104733648",
    "a4507b09a99e68e7af7744123fa9f1aba04fc6a0d668b7c30add2c1829c510c3",
    "6b36798ad3190809412641697e8f6dcff571fd3780d6e75db2dcfca03311deb8",
    "a8c892bcb3c30be59b85d23e88ea98604bbbca4d979d212c548ff5e3e426cd00",
    "dc83bd0dbacbfd95614783fa11d835d1fca8bbdbd57aa5e5c7e19cba5728d978",
    "6275d5a55f8c4700948ee102368f19b58c0f3c49a60da9af8589995a5c58ea83",
    "2bb32df008daaa3b1fff7e665bb7306fcadc20fc72007861174c56fa1114796e",
    "e87abbc8c80eceb228a8e8a1e32245765bff072710605fdb88f35e4e49a1c786",
    "0851e0c0d1cad274a74d16aa1921b66df8cda531f93f1c6046f97e7a2a460ab9",
    "aa2f3e382f035ac49dfa8dac41cf6feaa997fd1d31c3d9a47ed0cb2c4947e015",
    "52352c6c3d86991cb50ee52e67643aff0e6bf7a497cd64a833e4a7683f5df0de",
    "f7d0d648a55fb4e593962543e4c1946dff9f0ef7c11b4cefa19ff40f67e2067a",
    "5ac94a00c441c09454f916c5868a7b21f667380724308cfe53c49b749e3abe19",
    "855aab683aa71b6f5e0153ff5e595db5eeb37eead56189c7ef3765d6b329d935",
    "e93d06e5e882a8cc9fb8e8e945da95391316dd13b83c9ea0176b19f535e7efed",
    "5a6c7a01acfcecc288cb4289b9aa27bbd20441b304d5c402cd9f4ee95ae75621",
    "7944572c58d9cdd82192ab45022c2776218c36e91e8a2dab8854526e6118571e",
    "f3badbefee424a873058ae6bb8812faff0b03a18b8ddd6cabbe31648ab38ae06",
    "19fed183dc9b1936a909b8d6c83683d2d29446b4407859fae9d14cbebd4c8eef",
];

pub const R626HY_CODE_FNV64: [u64; 26] = [
    0xBA3F_A9A4_C55F_DDC7,
    0x6ED7_D857_43D7_784B,
    0x879E_5E72_A9E8_A34F,
    0xE4AC_716D_DA4D_409C,
    0x2373_6623_CF20_0449,
    0xF1C7_E96E_4787_392B,
    0xEF57_A3B0_6D35_BBF8,
    0xC1D5_6E19_3A74_049B,
    0x1E8C_C1ED_1A80_3B6C,
    0x9B03_EF3E_8226_8CC5,
    0xDE0C_0C52_4415_50F2,
    0xA9FA_FA67_A109_355A,
    0xF978_D151_D5A6_9B2D,
    0xEE77_1EBB_93F7_F009,
    0x52F4_739F_D43A_3BC4,
    0xD876_32CB_D960_7F45,
    0x5F8A_43F8_D750_6A9A,
    0xCBB2_221C_A64B_F8A5,
    0x28E8_F6A4_612E_F875,
    0xBF0D_FE23_588C_6BBD,
    0x657C_BC36_AD2D_23CB,
    0x3D2A_515F_5A35_BAD9,
    0x0055_19BD_DD0F_8106,
    0xA64A_7924_D2E0_26FD,
    0x3432_D029_3D7C_89D8,
    0xC067_B4E9_3A5F_6BAD,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R626HY_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// 12 TAPI lazy thunks (indices 2..=13): slot=0 -> resolve via 0x589CF8(name,
// &slot); nonzero -> slot=-1 and return that code; slot==-1 -> 0x80000049;
// otherwise call slot(a1..a6) (stdcall, ret 0x18).
// ---------------------------------------------------------------------------
pub const R626HY_THUNK_NAMES: [&str; 12] = [
    "lineConfigDialogEdit",
    "lineConfigDialogEditA",
    "lineConfigDialogEditW",
    "lineGetAddressCaps",
    "lineGetAddressCapsA",
    "lineGetAddressCapsW",
    "lineGetAppPriority",
    "lineGetAppPriorityA",
    "lineGetAppPriorityW",
    "lineGetIDA",
    "lineGetIDW",
    "lineProxyMessage",
];

pub const R626HY_THUNK_GLOBALS: [u32; 12] = [
    0x005C_AB8C,
    0x005C_AB90,
    0x005C_AB94,
    0x005C_ABE0,
    0x005C_ABE4,
    0x005C_ABE8,
    0x005C_AC24,
    0x005C_AC28,
    0x005C_AC2C,
    0x005C_AC7C,
    0x005C_AC80,
    0x005C_AD2C,
];

pub const R626HY_THUNK_STRING_PTRS: [u32; 12] = [
    0x005C_9874,
    0x005C_988C,
    0x005C_98A4,
    0x005C_99F4,
    0x005C_9A08,
    0x005C_9A1C,
    0x005C_9B6C,
    0x005C_9B80,
    0x005C_9B94,
    0x005C_9CF0,
    0x005C_9CFC,
    0x005C_A010,
];

pub const R626HY_THUNK_STRINGS: [&[u8]; 12] = [
    b"lineConfigDialogEdit\0",
    b"lineConfigDialogEditA\0",
    b"lineConfigDialogEditW\0",
    b"lineGetAddressCaps\0",
    b"lineGetAddressCapsA\0",
    b"lineGetAddressCapsW\0",
    b"lineGetAppPriority\0",
    b"lineGetAppPriorityA\0",
    b"lineGetAppPriorityW\0",
    b"lineGetIDA\0",
    b"lineGetIDW\0",
    b"lineProxyMessage\0",
];

pub const R626HY_THUNK_ERROR: u32 = 0x8000_0049; // -2147483575 as i32
pub const R626HY_THUNK_RESOLVER: u32 = 0x0058_9CF8;
/// All 12 cached slots read 0 in all seven dumps.
pub const R626HY_THUNK_GLOBAL_DUMP: [[u32; 7]; 12] = [[0; 7]; 12];

// ---------------------------------------------------------------------------
// sub_485EC0 @ 0x00485EC0: a1==3 -> *a2=1; a1==1 -> state probe.
// sub_4819F0() returns dword_5B7614 (0 in 7/7 dumps); 0 calls sub_485DF0.
// ---------------------------------------------------------------------------
pub const R626HY_485EC0_STATE_DUMP: [u32; 7] = [0; 7];
pub const R626HY_485EC0_CALL_STATE: u32 = 0x0048_19F0;
pub const R626HY_485EC0_CALL_INIT: u32 = 0x0048_5DF0;

// ---------------------------------------------------------------------------
// sub_4BFDC0 @ 0x004BFDC0: index 741CC4 is -1 in 7/7 dumps -> early return.
// Else packed = 741CD4[2*i]; call 46EAF0(packed>>16) then 46EB20(packed>>16,
// 0,0,0,0,0,&v1,0) with v1=-1.
// ---------------------------------------------------------------------------
pub const R626HY_4BFDC0_INDEX_DUMP: [u32; 7] = [u32::MAX; 7];
pub const R626HY_4BFDC0_TABLE_HEAD_DUMP: [[u32; 4]; 7] = [[u32::MAX; 4]; 7];
pub const R626HY_4BFDC0_INDEX_VA: u32 = 0x0074_1CC4;
pub const R626HY_4BFDC0_TABLE_VA: u32 = 0x0074_1CD4;
pub const R626HY_4BFDC0_CALL_A: u32 = 0x0046_EAF0;
pub const R626HY_4BFDC0_CALL_B: u32 = 0x0046_EB20;

// ---------------------------------------------------------------------------
// sub_444190 @ 0x00444190: v5=sub_443FE0(a1); if 0 -> lookup CEB_DEFAULT,
// install callback 0x443D40 at +0x48 if found, return sub_4438E0(a1).
// ---------------------------------------------------------------------------
pub const R626HY_444190_CEB_DEFAULT_PTR: u32 = 0x0059_2FB0;
pub const R626HY_444190_CEB_DEFAULT: &[u8] = b"CEB_DEFAULT\0";
pub const R626HY_444190_CALL_A: u32 = 0x0044_3FE0;
pub const R626HY_444190_CALL_LOOKUP: u32 = 0x0047_EE80;
pub const R626HY_444190_CALL_B: u32 = 0x0044_38E0;
pub const R626HY_444190_CALLBACK: u32 = 0x0044_3D40;
pub const R626HY_444190_CALLBACK_OFFSET: u32 = 0x48;

// ---------------------------------------------------------------------------
// sub_517300 @ 0x00517300: shutdown gate; 8535D4=0 in 7/7 dumps -> returns 1.
// ---------------------------------------------------------------------------
pub const R626HY_517300_8535D4_DUMP: [u32; 7] = [0; 7];
pub const R626HY_517300_8535D8_DUMP: [u32; 7] = [0; 7];
pub const R626HY_517300_8535BC_DUMP: [u32; 7] = [0; 7];
pub const R626HY_517300_BLOCK_HEAD_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R626HY_517300_BLOCK_VA: u32 = 0x0085_35E0;
pub const R626HY_517300_THREAD_VA: u32 = 0x0085_35C0;
pub const R626HY_517300_CALL_PROBE: u32 = 0x004E_5530;
pub const R626HY_517300_CALL_RELEASE: u32 = 0x004E_4E70;
pub const R626HY_517300_CALL_STOP: u32 = 0x0054_6760;
pub const R626HY_517300_CALL_CLOSE: u32 = 0x0054_6AB0;

// ---------------------------------------------------------------------------
// sub_56BAF0 @ 0x0056BAF0: 4-byte stride in -> 3-byte stride out (copy bytes
// 0,1,2 of each pixel); returns advanced source pointer (4 bytes per pixel).
// ---------------------------------------------------------------------------
pub const R626HY_56BAF0_IN_STRIDE: u32 = 4;
pub const R626HY_56BAF0_OUT_STRIDE: u32 = 3;

// ---------------------------------------------------------------------------
// sub_43C6B0 / sub_43C710 @ 0x0043C6B0 / 0x0043C710: idx = (7C4BEC==1) ?
// (a1&1) : 0; if obj[idx].field != a2 set 660F70[idx]=1; store a2; return a2.
// 7C4BEC=0 and 661950[0]=0x65B030 in 7/7 dumps (dialog slot 0 -> unmapped).
// ---------------------------------------------------------------------------
pub const R626HY_43CXX_MODE_DUMP: [u32; 7] = [0; 7];
pub const R626HY_43CXX_PTR0_DUMP: [u32; 7] = [
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0,
    0x0065_B030,
];
pub const R626HY_43CXX_PTR1_DUMP: [u32; 7] = [0; 7];
pub const R626HY_43CXX_FIELD4_DUMP: [u32; 7] = [
    6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248,
];
pub const R626HY_43CXX_FIELD8_DUMP: [u32; 7] = [
    6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248,
];
pub const R626HY_43CXX_FLAGS_DUMP: [[u32; 2]; 7] = [[0; 2]; 7];
pub const R626HY_43CXX_TABLE_VA: u32 = 0x0066_1950;
pub const R626HY_43CXX_FLAGS_VA: u32 = 0x0066_0F70;
pub const R626HY_43C6B0_FIELD: u32 = 4;
pub const R626HY_43C710_FIELD: u32 = 8;

// ---------------------------------------------------------------------------
// sub_483210 @ 0x00483210: d=726EA8 (255 in 7/7 dumps); v2 = d<256 ? d :
// 511-d; return ((a1*v2/255)<<24)+0xFFFFFF; stores d back (unchanged).
// ---------------------------------------------------------------------------
pub const R626HY_483210_726EA8_DUMP: [u32; 7] = [255; 7];
pub const R626HY_483210_PIVOT: u32 = 0x100;
pub const R626HY_483210_REFLECT: u32 = 0x1FF;
pub const R626HY_483210_DIVISOR: u32 = 0xFF;
pub const R626HY_483210_WHITE: u32 = 0x00FF_FFFF;

// ---------------------------------------------------------------------------
// sub_4E6320 @ 0x004E6320: word copies + deltas (byte offsets).
// ---------------------------------------------------------------------------
pub const R626HY_4E6320_SRC_OFF: [u32; 4] = [0x0C, 0x0E, 0x94, 0x92];
pub const R626HY_4E6320_DST_OFF: [u32; 4] = [0x28, 0x26, 0x2C, 0x2A];
pub const R626HY_4E6320_DELTA: [i32; 4] = [0, -16, 16, 0];

// ---------------------------------------------------------------------------
// sub_549F70 @ 0x00549F70: switch on *a2 u32 (ASCII 'SCDl' etc.).
// ---------------------------------------------------------------------------
pub const R626HY_549F70_TAGS: [u32; 4] = [0x6C44_4353, 0x6C48_4353, 0x6C45_4353, 0x6C43_4353];
pub const R626HY_549F70_TAG_DEC: [u32; 4] =
    [1_816_413_011, 1_816_675_155, 1_816_478_547, 1_816_347_475];
pub const R626HY_549F70_CALLEES: [u32; 4] = [0x0054_9EE8, 0x0054_9DC4, 0x0054_9F58, 0x0054_9EB0];
pub const R626HY_549F70_CALL_DEFAULT: u32 = 0x0052_E200;

// ---------------------------------------------------------------------------
// sub_55E2E0 @ 0x0055E2E0: len=*(u32*)(a1-12); if sub_55E280(a1)==0 return 1;
// return *(u32*)(a1+len-4) == sub_574A60(a1,len-12).
// ---------------------------------------------------------------------------
pub const R626HY_55E2E0_HEADER_LEN: u32 = 12;
pub const R626HY_55E2E0_TAIL_BACK: u32 = 4;
pub const R626HY_55E2E0_SHIFT: u32 = 0x20 - 4 * 8; // 0
pub const R626HY_55E2E0_CALL_LEN: u32 = 0x0054_5940;
pub const R626HY_55E2E0_CALL_HAS_CRC: u32 = 0x0055_E280;
pub const R626HY_55E2E0_CALL_CRC: u32 = 0x0057_4A60;

// ---------------------------------------------------------------------------
// sub_463680 @ 0x00463680: toggle low bit of 5B2430->byte[8], lookup
// 0x1CA/0x1C9 via 530080, store result at 5B244C+0x5C; return 0.
// ---------------------------------------------------------------------------
pub const R626HY_463680_5B2430_DUMP: [u32; 7] = [0x006A_0284; 7];
pub const R626HY_463680_5B244C_DUMP: [u32; 7] = [0x006A_0054; 7];
pub const R626HY_463680_OBJ8_DUMP: [u8; 7] = [0x40; 7];
pub const R626HY_463680_FIELD5C_DUMP: [u32; 7] = [0; 7];
pub const R626HY_463680_ALT_ID: u32 = 0x1CA;
pub const R626HY_463680_BASE_ID: u32 = 0x1C9;
pub const R626HY_463680_FIELD: u32 = 0x5C;
pub const R626HY_463680_CALL_SYNC: u32 = 0x0046_2830;
pub const R626HY_463680_CALL_LOOKUP: u32 = 0x0053_0080;

// ---------------------------------------------------------------------------
// sub_48B2C0 @ 0x0048B2C0: dword_5B7B2C is 0 in 7/7 dumps; object unmapped.
// *(u32*)(obj+0xB4) = (*(u32*)(obj+0xB4)+1) % 3; return 0.
// ---------------------------------------------------------------------------
pub const R626HY_48B2C0_OBJ_DUMP: [u32; 7] = [0; 7];
pub const R626HY_48B2C0_FIELD: u32 = 0xB4;
pub const R626HY_48B2C0_MOD: i32 = 3;

// ---------------------------------------------------------------------------
// sub_48B6A0 @ 0x0048B6A0: call 487C70(5B7B2C); set low bit on +8 of both
// 5B7B9C and 5B7B80; return 0. All three globals are 0 in 7/7 dumps.
// ---------------------------------------------------------------------------
pub const R626HY_48B6A0_OBJ_DUMP: [u32; 7] = [0; 7];
pub const R626HY_48B6A0_OBJ_A_DUMP: [u32; 7] = [0; 7];
pub const R626HY_48B6A0_OBJ_B_DUMP: [u32; 7] = [0; 7];
pub const R626HY_48B6A0_BYTE_OFFSET: u32 = 8;
pub const R626HY_48B6A0_CALL: u32 = 0x0048_7C70;

#[cfg(test)]
mod tests {
    use super::*;

    const THUNK_ARGS: [u32; 6] = [
        0x1111_0001,
        0x2222_0002,
        0x3333_0003,
        0x4444_0004,
        0x5555_0005,
        0x6666_0006,
    ];

    fn assert_pin(i: usize) {
        assert_eq!(
            R626HY_EAS[i],
            u32::from_str_radix(&R626HY_NAMES[i][4..], 16).unwrap()
        );
        assert_eq!(R626HY_CODE_SHA256[i].len(), 64);
        assert!(R626HY_CODE_SHA256[i]
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        assert_ne!(R626HY_CODE_FNV64[i], 0);
        assert!(R626HY_CODE_SAME[i]);
    }

    #[test]
    fn r626hy_code_pin_table() {
        assert_eq!(R626HY_DUMPS.len(), 7);
        assert_eq!(R626HY_NAMES.len(), 26);
        assert_eq!(R626HY_EAS.len(), 26);
        assert_eq!(R626HY_SIZES.len(), 26);
        assert_eq!(R626HY_CODE_SHA256.len(), 26);
        assert_eq!(R626HY_CODE_FNV64.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_pin(i);
            assert!((85..=88).contains(&R626HY_SIZES[i]));
            total += R626HY_SIZES[i] as usize;
        }
        assert_eq!(total, 2234);
        assert_eq!(R626HY_SIZES.iter().filter(|&&s| s == 85).count(), 14);
        assert_eq!(R626HY_SIZES.iter().filter(|&&s| s == 86).count(), 3);
        assert_eq!(R626HY_SIZES.iter().filter(|&&s| s == 87).count(), 6);
        assert_eq!(R626HY_SIZES.iter().filter(|&&s| s == 88).count(), 3);
        assert_eq!(R626HY_NAMES[0], "sub_485EC0");
        assert_eq!(R626HY_EAS[13], 0x0058_C1F7);
        assert_eq!(R626HY_EAS[25], 0x0048_B6A0);
        // The 12 TAPI thunks are indices 2..=13, all 85 B.
        for i in 0..12 {
            assert_eq!(R626HY_SIZES[2 + i], 85);
            assert!(R626HY_NAMES[2 + i].starts_with("sub_58"));
        }
    }

    fn thunk_model(
        slot: &mut u32,
        name_ptr: u32,
        resolver: impl FnOnce(u32, &mut u32) -> u32,
        dispatch: impl FnOnce(u32, &[u32; 6]) -> i32,
    ) -> i32 {
        if *slot == 0 {
            let hr = resolver(name_ptr, slot);
            if hr != 0 {
                *slot = u32::MAX;
                return hr as i32;
            }
        }
        if *slot == u32::MAX {
            return R626HY_THUNK_ERROR as i32;
        }
        dispatch(*slot, &THUNK_ARGS)
    }

    #[test]
    fn r626hy_thunks_table() {
        assert_eq!(R626HY_THUNK_NAMES.len(), 12);
        assert_eq!(R626HY_THUNK_GLOBALS.len(), 12);
        assert_eq!(R626HY_THUNK_STRING_PTRS.len(), 12);
        assert_eq!(R626HY_THUNK_STRINGS.len(), 12);
        assert!(R626HY_THUNK_GLOBALS.windows(2).all(|w| w[0] < w[1]));
        assert!(R626HY_THUNK_STRING_PTRS.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(R626HY_THUNK_ERROR, 0x8000_0049);
        assert_eq!(R626HY_THUNK_ERROR as i32, -2_147_483_575);

        for i in 0..12 {
            let want = &R626HY_THUNK_STRINGS[i];
            assert_eq!(want[want.len() - 1], 0);
            let text = std::str::from_utf8(&want[..want.len() - 1]).unwrap();
            assert_eq!(text, R626HY_THUNK_NAMES[i]);
            assert_eq!(R626HY_THUNK_GLOBAL_DUMP[i], [0; 7]);

            // Cached non-sentinel slot: resolver is not called; all 6 args pass.
            let mut slot = 0x4000_0000u32 + i as u32 * 0x100;
            let expect = slot;
            let mut seen = (0u32, [0u32; 6]);
            let r = thunk_model(
                &mut slot,
                R626HY_THUNK_STRING_PTRS[i],
                |_, _| panic!("cached slot must not resolve"),
                |ptr, args| {
                    seen = (ptr, *args);
                    0x5500 + i as i32
                },
            );
            assert_eq!(r, 0x5500 + i as i32);
            assert_eq!(seen, (expect, THUNK_ARGS));
            assert_eq!(slot, expect);

            // Sentinel slot: straight to the error code, no call.
            let mut sentinel = u32::MAX;
            let r = thunk_model(
                &mut sentinel,
                R626HY_THUNK_STRING_PTRS[i],
                |_, _| panic!("sentinel must not resolve"),
                |_, _| panic!("sentinel must not dispatch"),
            );
            assert_eq!(r, R626HY_THUNK_ERROR as i32);
            assert_eq!(sentinel, u32::MAX);

            // Empty slot, resolver success (returns nonzero, writes ptr):
            // slot becomes -1 and the resolver code is returned, no dispatch.
            let mut slot = 0u32;
            let mut resolver_seen = (0u32, 0u32);
            let resolved = 0x7000_0000u32 + i as u32;
            let r = thunk_model(
                &mut slot,
                R626HY_THUNK_STRING_PTRS[i],
                |name, out| {
                    resolver_seen = (name, *out);
                    *out = resolved;
                    0x8000_0049
                },
                |_, _| panic!("resolved slot must not dispatch"),
            );
            assert_eq!(r, R626HY_THUNK_ERROR as i32);
            assert_eq!(resolver_seen, (R626HY_THUNK_STRING_PTRS[i], 0));
            assert_eq!(slot, u32::MAX);

            // Empty slot, resolver failure (returns 0, leaves slot 0): the
            // code compares 0 != -1 and calls slot (null) with all 6 args.
            let mut slot = 0u32;
            let mut called = (u32::MAX, [0u32; 6]);
            let r = thunk_model(
                &mut slot,
                R626HY_THUNK_STRING_PTRS[i],
                |name, out| {
                    assert_eq!(name, R626HY_THUNK_STRING_PTRS[i]);
                    assert_eq!(*out, 0);
                    0
                },
                |ptr, args| {
                    called = (ptr, *args);
                    0x7700 + i as i32
                },
            );
            assert_eq!(r, 0x7700 + i as i32);
            assert_eq!(called, (0, THUNK_ARGS));
            assert_eq!(slot, 0);
        }
    }

    #[test]
    fn r626hy_485ec0_state_machine() {
        assert_eq!(R626HY_485EC0_STATE_DUMP, [0; 7]);
        assert_eq!(R626HY_485EC0_CALL_STATE, 0x0048_19F0);
        assert_eq!(R626HY_485EC0_CALL_INIT, 0x0048_5DF0);

        fn model(a1: i32, state: i32) -> (i32, u8, Vec<&'static str>) {
            let mut log = vec!["4819F0"];
            let mut out = 0u8;
            if a1 == 3 {
                out = 1;
                return (0, out, log);
            }
            if a1 != 1 {
                return (0, out, log);
            }
            if state == 0 {
                log.push("485DF0");
            } else if state != 1 {
                return (0, out, log);
            }
            out = 1;
            (0, out, log)
        }

        let (r, f, log) = model(3, 0);
        assert_eq!((r, f), (0, 1));
        assert_eq!(log, vec!["4819F0"]);
        for st in [0, 1, 2, -1] {
            let (r, f, _) = model(3, st);
            assert_eq!((r, f), (0, 1), "a1=3 state={st}");
        }
        let (r, f, log) = model(1, 0);
        assert_eq!((r, f), (0, 1));
        assert_eq!(log, vec!["4819F0", "485DF0"]);
        let (r, f, log) = model(1, 1);
        assert_eq!((r, f), (0, 1));
        assert_eq!(log, vec!["4819F0"]);
        let (r, f, log) = model(1, 2);
        assert_eq!((r, f), (0, 0));
        assert_eq!(log, vec!["4819F0"]);
        let (r, f, log) = model(1, -1);
        assert_eq!((r, f), (0, 0));
        assert_eq!(log, vec!["4819F0"]);
        for a1 in [0, 2, 4, -1, i32::MAX] {
            let (r, f, log) = model(a1, 0);
            assert_eq!((r, f), (0, 0), "a1={a1}");
            assert_eq!(log, vec!["4819F0"]);
        }
    }

    #[test]
    fn r626hy_4bfdc0_index_table_gate() {
        assert_eq!(R626HY_4BFDC0_INDEX_DUMP, [u32::MAX; 7]);
        assert_eq!(R626HY_4BFDC0_TABLE_HEAD_DUMP, [[u32::MAX; 4]; 7]);

        // Returns None when index == -1 (eax/return value is whatever was in
        // eax on entry; no call is made, v1 stays -1).
        fn model(index: u32, packed: u32, log: &mut Vec<String>) -> Option<i32> {
            let mut v1: i32 = -1;
            if index == u32::MAX {
                return None;
            }
            let hi = ((packed as i32) >> 16) as u32;
            log.push(format!("46EAF0({hi:#x})"));
            log.push(format!("46EB20({hi:#x},0,0,0,0,0,&{v1},0)"));
            assert_eq!(v1, -1);
            Some(0)
        }

        for cap in 0..7 {
            let mut log = Vec::new();
            assert_eq!(
                model(R626HY_4BFDC0_INDEX_DUMP[cap], 0xFFFF_FFFF, &mut log),
                None
            );
            assert!(log.is_empty());
        }

        let mut log = Vec::new();
        let packed = 0x5678_1234u32;
        assert_eq!(model(2, packed, &mut log), Some(0));
        assert_eq!(
            log,
            vec![
                "46EAF0(0x5678)".to_string(),
                "46EB20(0x5678,0,0,0,0,0,&-1,0)".to_string()
            ]
        );
        let mut log = Vec::new();
        let packed = 0x8000_0000u32;
        assert_eq!(model(0, packed, &mut log), Some(0));
        assert_eq!(log[0], "46EAF0(0xffff8000)");
        assert_eq!(log[1], "46EB20(0xffff8000,0,0,0,0,0,&-1,0)");
    }

    #[test]
    fn r626hy_444190_default_lookup_hook() {
        assert_eq!(R626HY_444190_CEB_DEFAULT, b"CEB_DEFAULT\0");
        assert_eq!(R626HY_444190_CEB_DEFAULT_PTR, 0x0059_2FB0);
        assert_eq!(R626HY_444190_CALLBACK_OFFSET, 0x48);

        #[derive(Clone, Copy)]
        struct Obj {
            cb: u32,
        }
        fn model(
            a1: u32,
            status: i32,
            found: Option<&mut Obj>,
            log: &mut Vec<&'static str>,
        ) -> i32 {
            log.push("443FE0");
            if status != 0 {
                return status;
            }
            log.push("47EE80(CEB_DEFAULT)");
            if let Some(obj) = found {
                obj.cb = R626HY_444190_CALLBACK;
                log.push("store+0x48=443D40");
            }
            log.push("4438E0");
            0
        }

        let mut log = Vec::new();
        assert_eq!(model(7, 5, None, &mut log), 5);
        assert_eq!(log, vec!["443FE0"]);

        let mut log = Vec::new();
        assert_eq!(model(7, 0, None, &mut log), 0);
        assert_eq!(log, vec!["443FE0", "47EE80(CEB_DEFAULT)", "4438E0"]);

        let mut obj = Obj { cb: 0 };
        let mut log = Vec::new();
        assert_eq!(model(7, 0, Some(&mut obj), &mut log), 0);
        assert_eq!(obj.cb, 0x0044_3D40);
        assert_eq!(
            log,
            vec![
                "443FE0",
                "47EE80(CEB_DEFAULT)",
                "store+0x48=443D40",
                "4438E0"
            ]
        );
    }

    #[test]
    fn r626hy_517300_shutdown_gate() {
        assert_eq!(R626HY_517300_8535D4_DUMP, [0; 7]);
        assert_eq!(R626HY_517300_8535D8_DUMP, [0; 7]);
        assert_eq!(R626HY_517300_8535BC_DUMP, [0; 7]);
        assert_eq!(R626HY_517300_BLOCK_HEAD_DUMP, [[0; 8]; 7]);

        fn model(
            d4: u32,
            d8: u32,
            probe: impl FnOnce() -> u32,
            bc: u32,
            log: &mut Vec<&'static str>,
        ) -> u32 {
            if d4 != 0 {
                if d8 != 0 || probe() != 0 {
                    return 0;
                }
                log.push("4E4E70");
                log.push("546760");
                if bc != 0 {
                    log.push("546AB0");
                }
            }
            1
        }

        // Dumped state: d4=0 -> returns 1 with no calls.
        for cap in 0..7 {
            let mut log = Vec::new();
            assert_eq!(
                model(
                    R626HY_517300_8535D4_DUMP[cap],
                    0,
                    || panic!("no probe"),
                    0,
                    &mut log
                ),
                1
            );
            assert!(log.is_empty());
        }
        let mut log = Vec::new();
        assert_eq!(model(1, 1, || panic!("no probe"), 0, &mut log), 0);
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(model(1, 0, || 7, 0, &mut log), 0);
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(model(1, 0, || 0, 0, &mut log), 1);
        assert_eq!(log, vec!["4E4E70", "546760"]);
        let mut log = Vec::new();
        assert_eq!(model(1, 0, || 0, 0x1234, &mut log), 1);
        assert_eq!(log, vec!["4E4E70", "546760", "546AB0"]);
    }

    #[test]
    fn r626hy_56baf0_rgba_to_rgb24() {
        assert_eq!(R626HY_56BAF0_IN_STRIDE, 4);
        assert_eq!(R626HY_56BAF0_OUT_STRIDE, 3);

        fn convert(src: &[u8], n: i32) -> (Vec<u8>, usize) {
            let mut out = Vec::new();
            let mut p = 0usize;
            let mut i = 0i32;
            while i < n {
                out.push(src[p]);
                out.push(src[p + 1]);
                out.push(src[p + 2]);
                p += 4;
                i += 1;
            }
            (out, p)
        }

        let src = [
            0x10, 0x20, 0x30, 0xAA, 0x40, 0x50, 0x60, 0xBB, 0x70, 0x80, 0x90, 0xCC,
        ];
        let (out, p) = convert(&src, 3);
        assert_eq!(
            out,
            vec![0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90]
        );
        assert_eq!(p, 12);
        assert_eq!(p, R626HY_56BAF0_IN_STRIDE as usize * 3);
        let (out, p) = convert(&src, 0);
        assert!(out.is_empty());
        assert_eq!(p, 0);
        let (out, p) = convert(&src, -5);
        assert!(out.is_empty());
        assert_eq!(p, 0);
    }

    fn field_write_model(
        mode: u32,
        a1: u32,
        a2: u32,
        fields: &mut [[u32; 2]; 2],
        flags: &mut [u32; 2],
        which: usize,
    ) -> u32 {
        let idx = if mode == 1 { (a1 & 1) as usize } else { 0 };
        if fields[idx][which] != a2 {
            flags[idx] = 1;
        }
        fields[idx][which] = a2;
        a2
    }

    #[test]
    fn r626hy_43c6b0_field4_write() {
        assert_eq!(R626HY_43CXX_MODE_DUMP, [0; 7]);
        assert_eq!(R626HY_43CXX_FIELD4_DUMP[0], 6_692_248);
        assert_eq!(R626HY_43CXX_FIELD4_DUMP[5], 0);
        assert_eq!(R626HY_43CXX_FLAGS_DUMP, [[0; 2]; 7]);
        assert_eq!(R626HY_43C6B0_FIELD, 4);

        // Dumped state: mode 0 -> idx 0, field 4 already 6692248, flag 0.
        let mut fields = [
            [R626HY_43CXX_FIELD4_DUMP[0], R626HY_43CXX_FIELD8_DUMP[0]],
            [0, 0],
        ];
        let mut flags = [0u32; 2];
        assert_eq!(
            field_write_model(
                0,
                1,
                R626HY_43CXX_FIELD4_DUMP[0],
                &mut fields,
                &mut flags,
                0
            ),
            6_692_248
        );
        assert_eq!(flags, [0, 0]);
        // Different value: sets flag 1 and stores.
        assert_eq!(
            field_write_model(0, 1, 0x1111, &mut fields, &mut flags, 0),
            0x1111
        );
        assert_eq!(flags, [1, 0]);
        assert_eq!(fields[0][0], 0x1111);
        // Mode 1: odd a1 -> idx 1; even -> idx 0; field 8 untouched.
        assert_eq!(
            field_write_model(1, 3, 0x2222, &mut fields, &mut flags, 0),
            0x2222
        );
        assert_eq!(flags, [1, 1]);
        assert_eq!(fields[1], [0x2222, 0]);
        let mut flags2 = [0u32; 2];
        assert_eq!(
            field_write_model(1, 2, 0x2222, &mut fields, &mut flags2, 0),
            0x2222
        );
        assert_eq!(flags2, [1, 0]); // a1 even -> idx 0: 0x1111 != 0x2222
        assert_eq!(fields[0][0], 0x2222);
        let mut flags2 = [0u32; 2];
        assert_eq!(
            field_write_model(1, 2, 0x2222, &mut fields, &mut flags2, 0),
            0x2222
        );
        assert_eq!(flags2, [0, 0]); // now the stored value matches
        assert_eq!(fields[0][1], R626HY_43CXX_FIELD8_DUMP[0]); // +8 untouched by sub_43C6B0
    }

    #[test]
    fn r626hy_43c710_field8_write() {
        assert_eq!(R626HY_43CXX_FIELD8_DUMP[0], 6_692_248);
        assert_eq!(R626HY_43CXX_PTR0_DUMP[0], 0x0065_B030);
        assert_eq!(R626HY_43CXX_PTR1_DUMP, [0; 7]);
        assert_eq!(R626HY_43C710_FIELD, 8);

        let mut fields = [
            [R626HY_43CXX_FIELD4_DUMP[0], R626HY_43CXX_FIELD8_DUMP[0]],
            [0, 0],
        ];
        let mut flags = [0u32; 2];
        assert_eq!(
            field_write_model(
                0,
                1,
                R626HY_43CXX_FIELD8_DUMP[0],
                &mut fields,
                &mut flags,
                1
            ),
            6_692_248
        );
        assert_eq!(flags, [0, 0]);
        assert_eq!(
            field_write_model(0, 1, 0x3333, &mut fields, &mut flags, 1),
            0x3333
        );
        assert_eq!(flags, [1, 0]);
        assert_eq!(fields[0], [6_692_248, 0x3333]);
        // Mode 1 odd -> idx 1 field 8.
        assert_eq!(
            field_write_model(1, 1, 0x4444, &mut fields, &mut flags, 1),
            0x4444
        );
        assert_eq!(flags, [1, 1]);
        assert_eq!(fields[1], [0, 0x4444]);
        // Same value again: flag untouched.
        let mut flags3 = [0u32; 2];
        assert_eq!(
            field_write_model(1, 1, 0x4444, &mut fields, &mut flags3, 1),
            0x4444
        );
        assert_eq!(flags3, [0, 0]);
    }

    #[test]
    fn r626hy_483210_shade_ramp() {
        assert_eq!(R626HY_483210_726EA8_DUMP, [255; 7]);
        assert_eq!(R626HY_483210_PIVOT, 0x100);
        assert_eq!(R626HY_483210_REFLECT, 0x1FF);
        assert_eq!(R626HY_483210_DIVISOR, 0xFF);
        assert_eq!(R626HY_483210_WHITE, 0x00FF_FFFF);

        fn model(a1: i32, state: &mut i32) -> i32 {
            let d = *state;
            let v2 = if d < 0x100 { d } else { 0x1FF - d };
            let q = (a1.wrapping_mul(v2)) / 0xFF;
            let r = q.wrapping_shl(24).wrapping_add(0x00FF_FFFF);
            *state = d;
            r
        }

        // Dumped 726EA8=255: v2=255, so q=a1.
        for a1 in [0i32, 1, 2, 127, 254, 255] {
            let mut state = R626HY_483210_726EA8_DUMP[0] as i32;
            let r = model(a1, &mut state);
            assert_eq!(r, ((a1 << 24).wrapping_add(0x00FF_FFFF)) as i32);
            assert_eq!(state, 255);
        }
        let mut state = 255;
        assert_eq!(model(0, &mut state) as u32, 0x00FF_FFFF);
        assert_eq!(model(255, &mut state) as u32, 0xFFFF_FFFF);
        assert_eq!(model(1, &mut state) as u32, 0x01FF_FFFF);
        // Reflect half: 300 -> 511-300 = 211; 1*211/255 = 0.
        let mut state = 300;
        assert_eq!(model(1, &mut state) as u32, 0x00FF_FFFF);
        assert_eq!(state, 300);
        let mut state = 300;
        assert_eq!(model(255, &mut state) as u32, 0xD3FF_FFFF); // 211<<24 + FFFFFF
                                                                // 512 -> 511-512 = -1 (signed), 255*-1/255 = -1 -> (-1<<24)+0xFFFFFF = 0xFFFFFFFF.
        let mut state = 512;
        assert_eq!(model(255, &mut state) as u32, 0xFFFF_FFFF);
        // 256 -> 255; 511 -> 0.
        let mut state = 511;
        assert_eq!(model(255, &mut state) as u32, 0x00FF_FFFF);
    }

    #[test]
    fn r626hy_4e6320_word_copy_deltas() {
        assert_eq!(R626HY_4E6320_SRC_OFF, [0x0C, 0x0E, 0x94, 0x92]);
        assert_eq!(R626HY_4E6320_DST_OFF, [0x28, 0x26, 0x2C, 0x2A]);
        assert_eq!(R626HY_4E6320_DELTA, [0, -16, 16, 0]);

        fn model(w: &mut [u16]) -> i32 {
            w[20] = w[6];
            w[19] = w[7].wrapping_sub(16);
            w[22] = w[74].wrapping_add(16);
            w[21] = w[73];
            0
        }

        let mut w = [0u16; 96];
        for (i, v) in w.iter_mut().enumerate() {
            *v = 0x1000 + i as u16;
        }
        let orig = w;
        assert_eq!(model(&mut w), 0);
        assert_eq!(w[20], orig[6]);
        assert_eq!(w[19], orig[7].wrapping_sub(16));
        assert_eq!(w[22], orig[74].wrapping_add(16));
        assert_eq!(w[21], orig[73]);
        for i in 0..w.len() {
            if ![20usize, 19, 22, 21].contains(&i) {
                assert_eq!(w[i], orig[i], "word {i} must be untouched");
            }
        }
        // u16 wrap-around on both deltas.
        let mut w2 = [0u16; 96];
        w2[7] = 5;
        w2[74] = 0xFFF8;
        w2[6] = 0xAAAA;
        w2[73] = 0xBBBB;
        assert_eq!(model(&mut w2), 0);
        assert_eq!(w2[19], 5u16.wrapping_sub(16));
        assert_eq!(w2[19], 0xFFF5);
        assert_eq!(w2[22], 0x0008);
        assert_eq!(w2[20], 0xAAAA);
        assert_eq!(w2[21], 0xBBBB);
    }

    #[test]
    fn r626hy_549f70_fourcc_dispatch() {
        assert_eq!(
            R626HY_549F70_TAGS,
            [0x6C44_4353, 0x6C48_4353, 0x6C45_4353, 0x6C43_4353]
        );
        assert_eq!(
            R626HY_549F70_TAG_DEC,
            [1_816_413_011, 1_816_675_155, 1_816_478_547, 1_816_347_475]
        );
        assert_eq!(
            R626HY_549F70_CALLEES,
            [0x0054_9EE8, 0x0054_9DC4, 0x0054_9F58, 0x0054_9EB0]
        );
        for i in 0..4 {
            assert_eq!(R626HY_549F70_TAGS[i], R626HY_549F70_TAG_DEC[i]);
        }
        assert_eq!(R626HY_549F70_TAGS[0].to_le_bytes(), *b"SCDl");
        assert_eq!(R626HY_549F70_TAGS[1].to_le_bytes(), *b"SCHl");
        assert_eq!(R626HY_549F70_TAGS[2].to_le_bytes(), *b"SCEl");
        assert_eq!(R626HY_549F70_TAGS[3].to_le_bytes(), *b"SCCl");

        // None = default path; Some(callee) = one of the four direct calls.
        fn dispatch(tag: u32, obj: &[u32], a2: &[u32], log: &mut Vec<String>) -> Option<u32> {
            for i in 0..4 {
                if tag == R626HY_549F70_TAGS[i] {
                    log.push(format!("call {:#x}", R626HY_549F70_CALLEES[i]));
                    return Some(R626HY_549F70_CALLEES[i]);
                }
            }
            let eax = obj[1];
            log.push(format!("52E200({eax:#x},{:#x})", a2.as_ptr() as usize));
            None
        }

        let obj = [0u32, 0xDEAD_BEEF];
        let a2 = [0u32; 2];
        for i in 0..4 {
            let mut log = Vec::new();
            assert_eq!(
                dispatch(R626HY_549F70_TAGS[i], &obj, &a2, &mut log),
                Some(R626HY_549F70_CALLEES[i])
            );
            assert_eq!(log, vec![format!("call {:#x}", R626HY_549F70_CALLEES[i])]);
        }
        for tag in [0u32, 1, 0x6C44_4352, 0xFFFF_FFFF, 0x6C44_4354] {
            let mut log = Vec::new();
            assert_eq!(dispatch(tag, &obj, &a2, &mut log), None);
            assert_eq!(log.len(), 1);
            assert!(log[0].starts_with("52E200(0xdeadbeef,"));
        }
        assert_eq!(R626HY_549F70_CALL_DEFAULT, 0x0052_E200);
    }

    #[test]
    fn r626hy_55e2e0_crc_tail_check() {
        assert_eq!(R626HY_55E2E0_HEADER_LEN, 12);
        assert_eq!(R626HY_55E2E0_TAIL_BACK, 4);
        assert_eq!(R626HY_55E2E0_SHIFT, 0);
        assert_eq!(R626HY_55E2E0_CALL_LEN, 0x0054_5940);
        assert_eq!(R626HY_55E2E0_CALL_HAS_CRC, 0x0055_E280);
        assert_eq!(R626HY_55E2E0_CALL_CRC, 0x0057_4A60);

        fn model(
            len: i32,
            has_crc: bool,
            tail: u32,
            crc: impl FnOnce(i32) -> u32,
            log: &mut Vec<String>,
        ) -> bool {
            log.push("545940".into());
            log.push("55E280".into());
            if !has_crc {
                return true;
            }
            let tail_at = (len - 4) as usize;
            let expected = tail;
            log.push(format!("574A60(len-12={})", len - 12));
            assert!(tail_at >= 0);
            tail == crc(len - 12)
        }

        let mut log = Vec::new();
        assert!(model(12, false, 0x1111, |_| 0x2222, &mut log));
        assert_eq!(log, vec!["545940".to_string(), "55E280".to_string()]);

        let mut log = Vec::new();
        assert!(model(
            20,
            true,
            0xCAFE_BABE,
            |n| {
                assert_eq!(n, 8);
                0xCAFE_BABE
            },
            &mut log
        ));
        assert_eq!(
            log,
            vec![
                "545940".to_string(),
                "55E280".to_string(),
                "574A60(len-12=8)".to_string()
            ]
        );

        let mut log = Vec::new();
        assert!(!model(20, true, 0xCAFE_BABE, |_| 0xCAFE_BABF, &mut log));
        assert_eq!(log.len(), 3);

        // Tail dword is read at a1+len-4, i.e. the last 4 bytes of the buffer.
        let mut buf = vec![0u8; 20];
        buf[16..20].copy_from_slice(&0xCAFE_BABEu32.to_le_bytes());
        let tail = u32::from_le_bytes(buf[16..20].try_into().unwrap());
        assert_eq!(tail, 0xCAFE_BABE);
    }

    #[test]
    fn r626hy_463680_toggle_and_lookup() {
        assert_eq!(R626HY_463680_5B2430_DUMP, [0x006A_0284; 7]);
        assert_eq!(R626HY_463680_5B244C_DUMP, [0x006A_0054; 7]);
        assert_eq!(R626HY_463680_OBJ8_DUMP, [0x40; 7]);
        assert_eq!(R626HY_463680_FIELD5C_DUMP, [0; 7]);
        assert_eq!(R626HY_463680_ALT_ID, 0x1CA);
        assert_eq!(R626HY_463680_BASE_ID, 0x1C9);

        fn model(obj8: &mut u8, sync_sets_bit: bool, log: &mut Vec<String>) -> i32 {
            *obj8 &= 0xFE;
            log.push("462830".into());
            if sync_sets_bit {
                *obj8 |= 1;
            }
            *obj8 ^= 1;
            let id = if (*obj8 & 1) != 0 {
                R626HY_463680_ALT_ID
            } else {
                R626HY_463680_BASE_ID
            };
            log.push(format!("530080({id:#x})"));
            id as i32
        }

        // Dumped 0x40, sync leaves bit clear -> toggle -> 0x41 -> 0x1CA.
        let mut b = R626HY_463680_OBJ8_DUMP[0];
        let mut log = Vec::new();
        assert_eq!(model(&mut b, false, &mut log) as u32, R626HY_463680_ALT_ID);
        assert_eq!(b, 0x41);
        assert_eq!(log, vec!["462830".to_string(), "530080(0x1ca)".to_string()]);

        // Sync sets bit -> toggle clears -> 0x1C9.
        let mut b = 0x40u8;
        let mut log = Vec::new();
        assert_eq!(model(&mut b, true, &mut log) as u32, R626HY_463680_BASE_ID);
        assert_eq!(b, 0x40);
        assert_eq!(log[1], "530080(0x1c9)");

        // Initial bit 1 -> sync clears to 0x40, toggle sets -> 0x1CA.
        let mut b = 0x41u8;
        let mut log = Vec::new();
        assert_eq!(model(&mut b, false, &mut log) as u32, R626HY_463680_ALT_ID);
        assert_eq!(b, 0x41);

        // Other bits are preserved (0xFE stays 0xFE after clear, xor -> 0xFF).
        let mut b = 0xFEu8;
        let mut log = Vec::new();
        assert_eq!(model(&mut b, false, &mut log) as u32, R626HY_463680_ALT_ID);
        assert_eq!(b, 0xFF);
    }

    #[test]
    fn r626hy_48b2c0_mod3_advance() {
        assert_eq!(R626HY_48B2C0_OBJ_DUMP, [0; 7]);
        assert_eq!(R626HY_48B2C0_FIELD, 0xB4);
        assert_eq!(R626HY_48B2C0_MOD, 3);

        fn model(x: i32) -> i32 {
            (x.wrapping_add(1)) % 3
        }
        assert_eq!(model(0), 1);
        assert_eq!(model(1), 2);
        assert_eq!(model(2), 0);
        assert_eq!(model(3), 1);
        assert_eq!(model(5), 0);
        for x in 0..30 {
            assert_eq!(model(x), (x + 1) % 3);
            assert!((0..3).contains(&model(x)));
        }
    }

    #[test]
    fn r626hy_48b6a0_set_lo_bit() {
        assert_eq!(R626HY_48B6A0_OBJ_DUMP, [0; 7]);
        assert_eq!(R626HY_48B6A0_OBJ_A_DUMP, [0; 7]);
        assert_eq!(R626HY_48B6A0_OBJ_B_DUMP, [0; 7]);
        assert_eq!(R626HY_48B6A0_BYTE_OFFSET, 8);
        assert_eq!(R626HY_48B6A0_CALL, 0x0048_7C70);

        fn model(a: &mut u8, b: &mut u8, log: &mut Vec<&'static str>) -> i32 {
            log.push("487C70");
            for x in [a, b] {
                *x = (*x & 0xFE) | 1;
            }
            0
        }
        for (a0, b0, ae, be) in [
            (0x00u8, 0x00u8, 0x01u8, 0x01u8),
            (0xFF, 0xFF, 0xFF, 0xFF),
            (0x40, 0x41, 0x41, 0x41),
            (0xFE, 0xFE, 0xFF, 0xFF),
            (0x80, 0x7F, 0x81, 0x7F),
        ] {
            let (mut a, mut b) = (a0, b0);
            let mut log = Vec::new();
            assert_eq!(model(&mut a, &mut b, &mut log), 0);
            assert_eq!((a, b), (ae, be), "in ({a0:#x},{b0:#x})");
            assert_eq!(log, vec!["487C70"]);
        }
    }
}
