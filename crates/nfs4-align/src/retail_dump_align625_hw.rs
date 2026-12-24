//! Round 625 Batch HW -- dump-numeric alignment of 26 functions (79-82 B).
//!
//! Every body is byte-identical in all seven sparse dumps
//! (`kit.code_pin(ea, size)` -> `same = true`, one sha256/fnv64 for the whole
//! set). All globals and strings quoted below were read through
//! `tools/research/dump_align_kit.py` (ranges-mapped dumps, never raw VA
//! indexing). Callers are zero for all 26 entries (indirect dispatch or dead
//! code), so behaviour is pinned by the dump code bytes, the dump globals, and
//! table-driven models in the tests below.

#![allow(dead_code)]

pub const R625HW_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R625HW_NAMES: [&str; 26] = [
    "sub_58A769",
    "sub_58A7B8",
    "sub_58A807",
    "sub_58B2FE",
    "sub_58BF33",
    "sub_58C378",
    "sub_58C5B8",
    "sub_58D1C4",
    "sub_58D501",
    "sub_58DE16",
    "sub_58E1DC",
    "sub_58E22B",
    "sub_465A80",
    "sub_4AB210",
    "sub_576A50",
    "sub_58452C",
    "sub_4A8DE0",
    "sub_548DD8",
    "sub_55BB30",
    "sub_573D80",
    "sub_4704A0",
    "sub_470500",
    "sub_4F2B30",
    "sub_518F40",
    "sub_53AB90",
    "sub_552A30",
];

pub const R625HW_EAS: [u32; 26] = [
    0x0058_A769,
    0x0058_A7B8,
    0x0058_A807,
    0x0058_B2FE,
    0x0058_BF33,
    0x0058_C378,
    0x0058_C5B8,
    0x0058_D1C4,
    0x0058_D501,
    0x0058_DE16,
    0x0058_E1DC,
    0x0058_E22B,
    0x0046_5A80,
    0x004A_B210,
    0x0057_6A50,
    0x0058_452C,
    0x004A_8DE0,
    0x0054_8DD8,
    0x0055_BB30,
    0x0057_3D80,
    0x0047_04A0,
    0x0047_0500,
    0x004F_2B30,
    0x0051_8F40,
    0x0053_AB90,
    0x0055_2A30,
];

pub const R625HW_SIZES: [u16; 26] = [
    79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 80, 80, 80, 80, 81, 81, 81, 81, 82, 82, 82, 82,
    82, 82,
];

pub const R625HW_CODE_SHA256: [&str; 26] = [
    "649ab43479018fa6bdacfcd918b41ee79ca9872fa2c383cdc18e9cb26fa71c1a",
    "59bb4ffab02661e421f6afa661b2aabc5a3df0e4944a851a5e6b7ac4d0c52f75",
    "e8a301214bc8f1d8bf88118e687974d27325951bd5516935fd754ac85a182cf6",
    "c4324ae13c818d9447787231a00351b8d8228b4ee4eb5eae9445999b9eb53648",
    "ebfe40e0b70c77fbd5a3fe6a1987264da85ea5ef7ba1a5992fed490194e46b5d",
    "6e3f8a4735b4e8b5019856635021b523ef34d56dcbe5d1640f0914db7ae26eb0",
    "270056bc10e80b713a031a0b45b32e93c492b3e2cea83631f1ebcf819fbb94ee",
    "86847a2e4b55baaad44edf569cbee6d84b41cfcf19f425eb36a6ab5fc46dd108",
    "a560593e38686ed2eaecce41a7f1bc27ba5e1f161868bc509a1570a38e9bd8a1",
    "df37177070a19d3f0fc9669823932c00d3482cc127dd91726bf8a7d1d4796d5d",
    "61e39ce1f8f8abe403cd8dfa582f65708534ee6b3d6eed31d275a0f4294df8fe",
    "e4170e6bf7bb9ed812d969d59dd4296b2c03d68a840648c4fb2cd1b9fe4eed24",
    "ec122bfddf34da40c481aa5a3c6489200d9d82eb25dee2d505c4c4b7eedb2366",
    "c690e9e2dd6d3f656ff2421b0ab112abdbd4fbc4cb97100259ba095135aa4ec5",
    "3073f3cb9d008af8d8f2f5d7a2e093546ec5e1bd80546556d4e5a1909abc149a",
    "3fed4ceea067fbdd41c195d6b5a6e911ac3765a23cb1aea87486b0d6b1edba67",
    "67ad4fe64169897227e103cc7ab4c9faa4da558661f55d29ecc2806236f05c0c",
    "83d28e2aab39c3a92ca0bb4d0b0c5addc0d9019326bb459a6ac6e24be725c3fe",
    "112bc3f7dc275deb86aa009bb0e8830473c4a6deacd25225310b86d4187cb572",
    "731cadc818460e4378febd7c8c2a6904bd71689a96910a70c4545d3aa537fb4a",
    "66a502462328cc8dcaeab50bb12a1c8c49330d31d6d3a028d99f81e6d3632f65",
    "e172c734d374722a31f04b11c134e44cb63698469ddd11baac637576db2fb638",
    "bcad881bde47e6bd7a94a1aafeaade6025292fe6b73bdcd87f36eee7e1200f08",
    "fb2c23e5d4393237d9ed47c24d77e26c19e774309bf4a583bfc6d9240566c9a5",
    "eac48b86aba97f12ecb9b6a5c665f4bdd54ccb5f6624a178c63c7e230d37c4bd",
    "4e9d301808bf8c6395c3e8fca55ce1b01e4be92583668e0f736e51e07c8fb496",
];

pub const R625HW_CODE_FNV64: [u64; 26] = [
    0x2A39_6F87_C88B_B805,
    0xBEB0_848D_B5E3_D55C,
    0x8D75_1A5A_80A3_ABD0,
    0xD9F5_A9B6_DB63_6980,
    0xB8A5_6387_B0E3_2713,
    0x183F_9939_22B9_BEDB,
    0x8EA5_21D2_6649_2114,
    0x00D6_DEF1_5C8A_75D1,
    0xFC29_7AFB_62D5_6E5A,
    0x3051_8CB7_F869_29FC,
    0x35E0_D673_8E4A_8B90,
    0x2F67_2B89_D80A_5434,
    0x59AD_0F2E_3F6B_8FD3,
    0xCF4D_B7EC_B4CE_8E45,
    0xDD65_2E47_3A1F_DD82,
    0xA12B_83C9_9E52_4D74,
    0xE669_2FA6_47CA_D6D1,
    0xF2E0_CAC6_20E2_D7A9,
    0x8157_7524_16D6_1A0D,
    0x0641_5AD9_4D29_6B8F,
    0xE09C_EC49_0938_AD86,
    0xA6E7_8FEC_D132_9B60,
    0x0724_9FBD_3FD2_95C4,
    0x6718_DE11_D68D_FF0F,
    0x4A11_3E64_D30B_DDB5,
    0xF9A2_3169_77C7_7C14,
];

/// All 26 bodies match in 7/7 dumps.
pub const R625HW_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// sub_58A769 .. sub_58E22B (12 x 79 B): lazily resolved import thunks.
// `slot != 0 || GetTheFunctionPtr(api, &slot) == 0` -> if slot == -1 return the
// per-API error code, else tail-call slot(arg0..arg3); on resolve success the
// slot becomes -1 and the resolver's nonzero return value is returned.
// ---------------------------------------------------------------------------
pub const R625HW_THUNKS: usize = 12;
pub const R625HW_GETFUNC: u32 = 0x0058_9CF8;
pub const R625HW_THUNK_SLOTS: [u32; 12] = [
    0x005C_ABD0,
    0x005C_ABD4,
    0x005C_ABD8,
    0x005C_AC68,
    0x005C_AD08,
    0x005C_AD40,
    0x005C_AD60,
    0x005C_ADFC,
    0x005C_AE28,
    0x005C_AEA0,
    0x005C_AED4,
    0x005C_AED8,
];
pub const R625HW_THUNK_API_ADDRS: [u32; 12] = [
    0x005C_99A4,
    0x005C_99B8,
    0x005C_99CC,
    0x005C_9CA8,
    0x005C_9F74,
    0x005C_A068,
    0x005C_A124,
    0x005C_A448,
    0x005C_A504,
    0x005C_A714,
    0x005C_A804,
    0x005C_A818,
];
pub const R625HW_THUNK_API: [&str; 12] = [
    "lineGenerateDigits",
    "lineGenerateDigitsA",
    "lineGenerateDigitsW",
    "lineGetNewCalls",
    "linePark",
    "lineRegisterRequestRecipient",
    "lineSetAgentState",
    "lineUnpark",
    "phoneGetData",
    "phoneSetData",
    "tapiRequestMakeCall",
    "tapiRequestMakeCallA",
];
pub const R625HW_THUNK_API_LENS: [usize; 12] = [18, 19, 19, 15, 8, 28, 17, 10, 12, 12, 19, 20];
pub const R625HW_THUNK_ERR: [u32; 12] = [
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x9000_001D,
    0x9000_001D,
    0xFFFF_FFF0,
    0xFFFF_FFF0,
];
/// Every thunk slot is 0 in all seven dumps.
pub const R625HW_THUNK_SLOT_ZERO: [u32; 7] = [0; 7];
/// Resolver-failed sentinel stored in a slot.
pub const R625HW_THUNK_RESOLVED: u32 = 0xFFFF_FFFF;

// ---------------------------------------------------------------------------
// sub_465A80 (80 B): maineffects record format + three refreshes.
// ---------------------------------------------------------------------------
pub const R625HW_465A80_MAIN_ADDR: u32 = 0x0059_3F2F;
pub const R625HW_465A80_FMT_ADDR: u32 = 0x0059_3F3B;
pub const R625HW_465A80_MAIN: &str = "maineffects";
pub const R625HW_465A80_FMT: &str = "01si";
pub const R625HW_465A80_LOOKUP: u32 = 0x0047_EE80;
pub const R625HW_465A80_SPRINTF: u32 = 0x0054_5E80;
pub const R625HW_465A80_POST_CALLS: [u32; 3] = [0x0045_2880, 0x0052_6660, 0x0046_3CC0];
pub const R625HW_465A80_RECORD_OFF: u32 = 0x58;

// ---------------------------------------------------------------------------
// sub_4AB210 (80 B): copy two header words and store a metric word.
// ---------------------------------------------------------------------------
pub const R625HW_4AB210_SRC0: u32 = 0x0C;
pub const R625HW_4AB210_SRC1: u32 = 0x0E;
pub const R625HW_4AB210_DST0: u32 = 0x28;
pub const R625HW_4AB210_DST1: u32 = 0x26;
pub const R625HW_4AB210_FIELD_2C: u32 = 0x2C;
pub const R625HW_4AB210_FIELD_2A: u32 = 0x2A;
pub const R625HW_4AB210_PTR58: u32 = 0x58;
pub const R625HW_4AB210_CONST_2C: u16 = 29;
pub const R625HW_4AB210_METRIC: u32 = 0x0049_F240;

// ---------------------------------------------------------------------------
// sub_576A50 (80 B): 256-byte stack packet assembled from a2/a3 and object +0x14.
// ---------------------------------------------------------------------------
pub const R625HW_576A50_STACK: u32 = 0x100;
pub const R625HW_576A50_GUARD_OFF: u32 = 0x28;
pub const R625HW_576A50_OBJ_OFF: u32 = 0x14;
pub const R625HW_576A50_MASK: u32 = 0x00FF_FFFF;
pub const R625HW_576A50_PUT: u32 = 0x0057_6570;
pub const R625HW_576A50_SEND: u32 = 0x0057_6590;
pub const R625HW_576A50_PREFIX: u8 = 0xFE;

// ---------------------------------------------------------------------------
// sub_58452C (80 B): fill an 11-dword descriptor, callback and out word.
// ---------------------------------------------------------------------------
pub const R625HW_58452C_WORDS: [u32; 11] = [0; 11];
pub const R625HW_58452C_SET_1: u32 = 7;
pub const R625HW_58452C_SET_A1: u32 = 8;
pub const R625HW_58452C_CALLBACK: u32 = 0x0058_4380;
pub const R625HW_58452C_RET: u32 = 0x104;

// ---------------------------------------------------------------------------
// sub_4A8DE0 (81 B): default word + count lookup through 0x545990.
// ---------------------------------------------------------------------------
pub const R625HW_4A8DE0_W5C: u32 = 0x5C;
pub const R625HW_4A8DE0_W68: u32 = 0x68;
pub const R625HW_4A8DE0_D66: u32 = 0x66;
pub const R625HW_4A8DE0_D64: u32 = 0x64;
pub const R625HW_4A8DE0_DEFAULT: u16 = 11;
pub const R625HW_4A8DE0_FMT_PTR: u32 = 0x0059_8084;
pub const R625HW_4A8DE0_FMT_U32: u32 = 0x0073_2500;
pub const R625HW_4A8DE0_FMT_CSTR: &str = "";
pub const R625HW_4A8DE0_LOOKUP: u32 = 0x0054_5990;

// ---------------------------------------------------------------------------
// sub_548DD8 (81 B): critical-section guarded API dispatch (2056 / HWND).
// ---------------------------------------------------------------------------
pub const R625HW_9EF380_PTR: [u32; 7] = [
    11_800_128, 2_035_264, 2_035_264, 42_929_728, 2_035_264, 11_013_696, 2_035_264,
];
pub const R625HW_9E6D64: [u32; 7] = [2056; 7];
pub const R625HW_9E6D7C_PTR: [u32; 7] = [
    468_658_140,
    467_806_172,
    467_806_172,
    467_871_708,
    467_740_636,
    470_493_148,
    421_930_972,
];
pub const R625HW_9E6D80_PTR: [u32; 7] = [
    468_658_220,
    467_806_252,
    467_806_252,
    467_871_788,
    467_740_716,
    470_493_228,
    421_931_052,
];
pub const R625HW_58F4F0_PTR: [u32; 7] = [
    2_005_795_008,
    2_005_795_008,
    2_005_795_008,
    2_005_795_008,
    2_005_795_008,
    2_008_547_520,
    2_008_547_520,
];
pub const R625HW_58F5D0_PTR: [u32; 7] = [
    2_005_788_864,
    2_005_788_864,
    2_005_788_864,
    2_005_788_864,
    2_005_788_864,
    2_008_541_376,
    2_008_541_376,
];
pub const R625HW_548DD8_HWND: [u32; 7] = [
    2_491_796,
    15_532_544,
    5_179_018,
    150_013_438,
    61_736_780,
    41_880_814,
    216_729_424,
];
pub const R625HW_548DD8_GET_HWND: u32 = 0x0054_F8C0;

// ---------------------------------------------------------------------------
// sub_55BB30 / sub_573D80 (81 B): UI-thread check, critical section, ShowWindow.
// ---------------------------------------------------------------------------
pub const R625HW_5C3A24_PTR: [u32; 7] = [
    11_800_544, 2_035_680, 2_035_680, 42_930_144, 2_035_680, 11_014_112, 2_035_680,
];
pub const R625HW_9EDAA8_HWND: [u32; 7] = [
    2_491_796,
    15_532_544,
    5_179_018,
    150_013_438,
    61_736_780,
    41_880_814,
    216_729_424,
];
pub const R625HW_58F800_PTR: [u32; 7] = [
    1_984_115_728,
    1_984_115_728,
    1_984_115_728,
    1_984_115_728,
    1_984_115_728,
    2_003_252_240,
    2_003_252_240,
];
pub const R625HW_5467E0: u32 = 0x0054_67E0;
pub const R625HW_55C010: u32 = 0x0055_C010;
pub const R625HW_573D50: u32 = 0x0057_3D50;
pub const R625HW_SHOW_CMD: u32 = 6;

// ---------------------------------------------------------------------------
// sub_4704A0 / sub_470500 (82 B): rint(sub_4BC7E0(a1) * 127.0) into one of two
// globals, selected by 0x729284.
// ---------------------------------------------------------------------------
pub const R625HW_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R625HW_SCALE_5942EC_BITS: u64 = 0x405F_C000_0000_0000;
pub const R625HW_SCALE_5942F4_BITS: u64 = 0x405F_C000_0000_0000;
pub const R625HW_5AEBFC: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R625HW_7C3D00: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R625HW_5AEC00: [i32; 7] = [100, 100, 100, 100, 100, 127, 97];
pub const R625HW_7C3D04: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R625HW_4BC7E0: u32 = 0x004B_C7E0;
pub const R625HW_546C28: u32 = 0x0054_6C28;
pub const R625HW_4704A0_HI_TARGET: u32 = 0x005A_EBFC;
pub const R625HW_4704A0_LO_TARGET: u32 = 0x007C_3D00;
pub const R625HW_470500_HI_TARGET: u32 = 0x005A_EC00;
pub const R625HW_470500_LO_TARGET: u32 = 0x007C_3D04;

// ---------------------------------------------------------------------------
// sub_4F2B30 (82 B): gate + count/threshold check, then sub_4F2F10.
// ---------------------------------------------------------------------------
pub const R625HW_8244D4: [u32; 7] = [0; 7];
pub const R625HW_826566: [u32; 7] = [0x0001_0000; 7];
pub const R625HW_824444_HEAD: [u32; 7] = [0; 7];
pub const R625HW_4F2B30_BASE: u32 = 0x0082_4444;
pub const R625HW_4F2B30_GET: u32 = 0x004E_5530;
pub const R625HW_4F2B30_APPLY: u32 = 0x004F_2F10;
pub const R625HW_4F2B30_THRESHOLD: i32 = 8;
pub const R625HW_4F2B30_A2_OFF: u32 = 0x48;

// ---------------------------------------------------------------------------
// sub_518F40 (82 B): <= 0xFA dispatch through the 8-entry 0x518B50 table.
// ---------------------------------------------------------------------------
pub const R625HW_518F40_LIMIT: u16 = 0xFA;
pub const R625HW_518F40_VTABLE_OFF: u32 = 0x24;
pub const R625HW_518F40_LOOKUP: u32 = 0x0051_8B50;
pub const R625HW_518F40_FALLBACK: u32 = 0x004F_B880;
pub const R625HW_518F40_ENTRIES: usize = 8;
pub const R625HW_518F40_STRIDE: u32 = 112;

// ---------------------------------------------------------------------------
// sub_53AB90 (82 B): select one of two 288-byte-stride tables + callbacks.
// ---------------------------------------------------------------------------
pub const R625HW_8AF08C_PTR: [u32; 7] = [0x008A_F088; 7];
pub const R625HW_8AF08C_FIRST: [u32; 7] = [0; 7];
pub const R625HW_8AF090_W0: [u32; 7] = [
    153_072_008,
    109_490_568,
    110_211_464,
    109_621_640,
    109_490_568,
    109_490_568,
    108_966_280,
];
pub const R625HW_8AF090_W1: [u32; 7] = [6; 7];
pub const R625HW_8AF1B0_W0: [u32; 7] = [
    153_071_944,
    109_490_504,
    110_211_400,
    109_621_576,
    109_490_504,
    109_490_504,
    108_966_216,
];
pub const R625HW_8AF1B0_W1: [u32; 7] = [2; 7];
pub const R625HW_8AF090: u32 = 0x008A_F090;
pub const R625HW_8AF1B0: u32 = 0x008A_F1B0;
pub const R625HW_53C370: u32 = 0x0053_C370;
pub const R625HW_53C440: u32 = 0x0053_C440;
pub const R625HW_4E5630: u32 = 0x004E_5630;
pub const R625HW_TABLE_STRIDE: u32 = 288;

// ---------------------------------------------------------------------------
// sub_552A30 (82 B): (buggy) pre-sorted probe, qsort fallback, register fields.
// ---------------------------------------------------------------------------
pub const R625HW_552A30_PROBE: u32 = 0x0055_29E0;
pub const R625HW_552A30_CMP: u32 = 0x0055_29A0;
pub const R625HW_552A30_QSORT: u32 = 0x0054_76A8;
pub const R625HW_552A30_APPLY: u32 = 0x0055_2550;
pub const R625HW_552A30_STRIDE: u32 = 8;
pub const R625HW_552A30_OFF_A2: u32 = 0x48;
pub const R625HW_552A30_OFF_A3: u32 = 0x44;
pub const R625HW_552A30_MODE: u32 = 7;
pub const R625HW_552A30_FLAG: u8 = 4;
pub const R625HW_552A30_FLAG_OFF: u32 = 204;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    enum ThunkAct {
        Resolve(u32),
        Call(u32),
        Ret(u32),
    }

    /// Shared state machine for the twelve 79-byte lazy import thunks
    /// (`sub_58A769`..`sub_58E22B`). A zero slot calls the resolver at
    /// 0x589CF8(slot, api); resolver zero leaves the slot untouched, a nonzero
    /// resolver result latches 0xFFFFFFFF, and a latched slot returns the
    /// per-API HRESULT instead of calling through.
    fn thunk_dispatch(
        slot: &mut u32,
        err: u32,
        getfn_ret: u32,
        call_ret: u32,
    ) -> (u32, Vec<ThunkAct>) {
        let mut log = Vec::new();
        if *slot == 0 {
            log.push(ThunkAct::Resolve(R625HW_GETFUNC));
            if getfn_ret != 0 {
                *slot = R625HW_THUNK_RESOLVED;
                return (getfn_ret, log);
            }
        }
        if *slot == R625HW_THUNK_RESOLVED {
            log.push(ThunkAct::Ret(err));
            return (err, log);
        }
        log.push(ThunkAct::Call(*slot));
        (call_ret, log)
    }

    fn assert_pin(i: usize) {
        assert_eq!(R625HW_NAMES.len(), 26);
        assert_eq!(R625HW_EAS.len(), 26);
        assert_eq!(R625HW_SIZES.len(), 26);
        assert_eq!(R625HW_CODE_SHA256[i].len(), 64);
        assert_ne!(R625HW_CODE_FNV64[i], 0);
        assert!(R625HW_CODE_SAME[i]);
        assert!(R625HW_EAS[i] >= 0x0040_0000);
        assert_eq!(R625HW_NAMES[i].as_bytes()[0..4], *b"sub_");
        let suffix = u32::from_str_radix(&R625HW_NAMES[i][4..], 16).unwrap();
        assert_eq!(suffix, R625HW_EAS[i]);
        assert!((79..=82).contains(&R625HW_SIZES[i]));
    }

    #[test]
    fn r625hw_pin_table_26() {
        for i in 0..26 {
            assert_pin(i);
        }
        assert_eq!(R625HW_DUMPS.len(), 7);
        assert_eq!(&R625HW_SIZES[0..12], &[79u16; 12]);
        assert_eq!(&R625HW_SIZES[12..16], &[80u16; 4]);
        assert_eq!(&R625HW_SIZES[16..20], &[81u16; 4]);
        assert_eq!(&R625HW_SIZES[20..26], &[82u16; 6]);
        assert_eq!(
            R625HW_CODE_SHA256[0],
            "649ab43479018fa6bdacfcd918b41ee79ca9872fa2c383cdc18e9cb26fa71c1a"
        );
        assert_eq!(R625HW_CODE_FNV64[25], 0xF9A2_3169_77C7_7C14);
        assert_eq!(R625HW_EAS[12], 0x0046_5A80);
        assert_eq!(R625HW_EAS[20], 0x0047_04A0);
    }

    #[test]
    fn r625hw_thunk_table_dispatch_12() {
        assert_eq!(R625HW_THUNK_SLOTS.len(), R625HW_THUNKS);
        assert_eq!(R625HW_THUNK_API.len(), R625HW_THUNKS);
        assert_eq!(R625HW_THUNK_ERR.len(), R625HW_THUNKS);
        for i in 0..R625HW_THUNKS {
            assert_eq!(R625HW_THUNK_API[i].len(), R625HW_THUNK_API_LENS[i]);
            assert!(R625HW_THUNK_API[i]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric()));
            assert_eq!(R625HW_THUNK_SLOT_ZERO, [0u32; 7]);
            for j in 0..i {
                assert_ne!(R625HW_THUNK_SLOTS[j], R625HW_THUNK_SLOTS[i]);
                assert_ne!(R625HW_THUNK_API_ADDRS[j], R625HW_THUNK_API_ADDRS[i]);
            }
        }
        assert_eq!(R625HW_THUNK_SLOTS[0], 0x005C_ABD0);
        assert_eq!(R625HW_THUNK_SLOTS[11], 0x005C_AED8);
        assert_eq!(R625HW_THUNK_API_ADDRS[0], 0x005C_99A4);
        assert_eq!(R625HW_THUNK_API_ADDRS[11], 0x005C_A818);
        assert_eq!(R625HW_THUNK_ERR[7], 0x8000_0049);
        assert_eq!(R625HW_THUNK_ERR[8], 0x9000_001D);
        assert_eq!(R625HW_THUNK_ERR[10], 0xFFFF_FFF0);

        // Resolve succeeds: slot latches -1 and the resolver's nonzero return passes through.
        for i in 0..R625HW_THUNKS {
            let mut slot = 0u32;
            let (r, log) = thunk_dispatch(&mut slot, R625HW_THUNK_ERR[i], 1, 0xDEAD_BEEF);
            assert_eq!(r, 1);
            assert_eq!(slot, 0xFFFF_FFFF);
            assert_eq!(log, vec![ThunkAct::Resolve(R625HW_GETFUNC)]);
            // Second call: slot == -1 -> per-API error, no resolver, no call.
            let (r, log) = thunk_dispatch(&mut slot, R625HW_THUNK_ERR[i], 1, 0xDEAD_BEEF);
            assert_eq!(r, R625HW_THUNK_ERR[i]);
            assert_eq!(log, vec![ThunkAct::Ret(R625HW_THUNK_ERR[i])]);
        }
        // Already resolved import: tail-call with the 4 arguments, return callee value.
        let mut slot = 0x1234_5678u32;
        let (r, log) = thunk_dispatch(&mut slot, 0x8000_0049, 0, 0xABCD_0123);
        assert_eq!(r, 0xABCD_0123);
        assert_eq!(slot, 0x1234_5678);
        assert_eq!(log, vec![ThunkAct::Call(0x1234_5678)]);
    }

    #[test]
    fn r625hw_465a80_maineffects_format() {
        assert_eq!(R625HW_465A80_MAIN.len(), 11);
        assert_eq!(R625HW_465A80_FMT.len(), 4);
        assert_eq!(R625HW_465A80_POST_CALLS.len(), 3);
        assert_eq!(R625HW_465A80_RECORD_OFF, 0x58);
        #[derive(Debug, PartialEq, Eq, Clone, Copy)]
        enum Ev {
            Lookup(u32),
            Format(u32, u32),
            Call(u32),
        }
        fn run(dst: u32) -> (u32, Vec<Ev>) {
            let mut log = vec![Ev::Lookup(R625HW_465A80_LOOKUP)];
            log.push(Ev::Format(dst, R625HW_465A80_FMT_ADDR));
            for &f in &R625HW_465A80_POST_CALLS {
                log.push(Ev::Call(f));
            }
            (0, log)
        }
        let (r, log) = run(0x0123_4567);
        assert_eq!(r, 0);
        assert_eq!(
            log,
            vec![
                Ev::Lookup(0x0047_EE80),
                Ev::Format(0x0123_4567, 0x0059_3F3B),
                Ev::Call(0x0045_2880),
                Ev::Call(0x0052_6660),
                Ev::Call(0x0046_3CC0),
            ]
        );
    }

    #[test]
    fn r625hw_4ab210_field_copy() {
        assert_eq!(R625HW_4AB210_DST0 - R625HW_4AB210_SRC0, 0x1C);
        assert_eq!(R625HW_4AB210_DST1, 0x26);
        assert_eq!(R625HW_4AB210_CONST_2C, 29);
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
        struct Obj {
            w0c: u16,
            w0e: u16,
            w26: u16,
            w28: u16,
            w2a: u16,
            w2c: u16,
            p58: u32,
        }
        fn run(mut o: Obj, metric: impl FnOnce(u32) -> u16) -> (Obj, u32) {
            o.w28 = o.w0c;
            o.w26 = o.w0e;
            o.w2c = R625HW_4AB210_CONST_2C;
            let m = metric(o.p58);
            o.w2a = m;
            (o, 0)
        }
        let o = Obj {
            w0c: 0x1122,
            w0e: 0x3344,
            w26: 0xAAAA,
            w28: 0xBBBB,
            w2a: 0xCCCC,
            w2c: 0xDDDD,
            p58: 0x0055_6677,
        };
        let (o2, r) = run(o, |p| {
            assert_eq!(p, 0x0055_6677);
            0x5566
        });
        assert_eq!(
            (o2.w28, o2.w26, o2.w2c, o2.w2a),
            (0x1122, 0x3344, 29, 0x5566)
        );
        assert_eq!(r, 0);
        let (o3, _) = run(
            Obj {
                w0c: 0,
                w0e: 0,
                p58: 0,
                ..Default::default()
            },
            |_| 5,
        );
        assert_eq!((o3.w28, o3.w26, o3.w2c, o3.w2a), (0, 0, 29, 5));
    }

    #[test]
    fn r625hw_576a50_stack_fill() {
        assert_eq!(R625HW_576A50_STACK, 256);
        assert_eq!(R625HW_576A50_MASK, 0x00FF_FFFF);
        assert_eq!(R625HW_576A50_PREFIX, 0xFE);
        #[derive(Debug, PartialEq, Eq)]
        enum Ev {
            Put(u32, u32),
            Send(u32),
        }
        fn run(
            a1_present: bool,
            guard: u32,
            obj14: u32,
            a2: u32,
            a3: u32,
        ) -> (u32, Vec<Ev>, [u8; 2]) {
            if !a1_present || guard == 0 {
                return (0, Vec::new(), [0, 0]);
            }
            let masked = a3 & R625HW_576A50_MASK;
            let buf = [R625HW_576A50_PREFIX, masked as u8];
            (1, vec![Ev::Put(masked, a2), Ev::Send(obj14)], buf)
        }
        let (r, log, buf) = run(true, 1, 0xCAFE_BABE, 0x1122_3344, 0xFF11_2233);
        assert_eq!(r, 1);
        assert_eq!(buf, [0xFE, 0x33]);
        assert_eq!(
            log,
            vec![Ev::Put(0x0011_2233, 0x1122_3344), Ev::Send(0xCAFE_BABE)]
        );
        assert_eq!(run(false, 1, 9, 9, 9).0, 0);
        assert_eq!(run(true, 0, 9, 9, 9).0, 0);
        assert_eq!(run(true, 0x10, 0, 0, 0xAB).2, [0xFE, 0xAB]);
    }

    #[test]
    fn r625hw_58452c_init_descriptor() {
        assert_eq!(R625HW_58452C_SET_1, 7);
        assert_eq!(R625HW_58452C_SET_A1, 8);
        assert_eq!(R625HW_58452C_RET, 260);
        let mut d = [0xDEAD_BEEFu32; 11];
        d[0] = 0x1111_1111;
        d[5] = 0x2222_2222;
        d[6] = 0x3333_3333;
        let a1 = 0xAABB_CCDDu32;
        d[7] = 1;
        d[9] = 0;
        d[10] = 0;
        d[1] = 0;
        d[2] = 0;
        d[3] = 0;
        d[4] = 0;
        d[8] = a1;
        let cb = R625HW_58452C_CALLBACK;
        let out = 0u32;
        assert_eq!(d[0], 0x1111_1111);
        assert_eq!(d[5], 0x2222_2222);
        assert_eq!(d[6], 0x3333_3333);
        assert_eq!(&d[1..5], &[0, 0, 0, 0]);
        assert_eq!((d[7], d[8], d[9], d[10]), (1, a1, 0, 0));
        assert_eq!(cb, 0x0058_4380);
        assert_eq!(out, 0);
        assert_eq!(R625HW_58452C_RET, 0x104);
    }

    #[test]
    fn r625hw_4a8de0_word_default_lookup() {
        assert_eq!(R625HW_4A8DE0_DEFAULT, 11);
        assert_eq!(R625HW_4A8DE0_FMT_CSTR, "");
        assert_eq!(
            R625HW_4A8DE0_FMT_U32.to_le_bytes(),
            [0x00, 0x25, 0x73, 0x00]
        );
        #[derive(Debug, PartialEq, Eq)]
        struct Obj {
            w5c: u16,
            w68: u16,
            d64: u32,
        }
        fn run(mut o: Obj, lookup: impl FnOnce(u32) -> u32) -> (u32, Obj) {
            o.w5c = 0;
            if o.w68 == 0 {
                o.w68 = R625HW_4A8DE0_DEFAULT;
            }
            let count = ((o.w68 as i16 as i32) + 1) as u32;
            let r = lookup(count);
            o.d64 = r;
            (r, o)
        }
        let (r, o) = run(
            Obj {
                w5c: 0xFFFF,
                w68: 0,
                d64: 0,
            },
            |count| {
                assert_eq!(count, 12);
                0x7777_0000
            },
        );
        assert_eq!((r, o.w5c, o.w68, o.d64), (0x7777_0000, 0, 11, 0x7777_0000));
        let (_, o) = run(
            Obj {
                w5c: 5,
                w68: 5,
                d64: 0,
            },
            |count| {
                assert_eq!(count, 6);
                7
            },
        );
        assert_eq!((o.w5c, o.w68, o.d64), (0, 5, 7));
        // 0x8000 is sign-extended by `sar 16` before the +1, yielding a negative count.
        let (_, o) = run(
            Obj {
                w5c: 0,
                w68: 0x8000,
                d64: 0,
            },
            |count| {
                assert_eq!(count as i32, -32767);
                0
            },
        );
        assert_eq!(o.w68, 0x8000);
    }

    #[test]
    fn r625hw_548dd8_critical_section() {
        assert_eq!(R625HW_9E6D64, [2056u32; 7]);
        assert_eq!(R625HW_9EF380_PTR[0], 11_800_128);
        assert_eq!(R625HW_9E6D7C_PTR[0], 468_658_140);
        assert_eq!(R625HW_9E6D80_PTR[0], 468_658_220);
        assert_eq!(R625HW_58F4F0_PTR[0], 2_005_795_008);
        assert_eq!(R625HW_58F5D0_PTR[0], 2_005_788_864);
        assert_eq!(R625HW_548DD8_HWND[0], 2_491_796);
        #[derive(Debug, PartialEq, Eq, Clone, Copy)]
        enum Ev {
            Enter(u32),
            Api7c(u32, u32),
            Api80,
            Leave(u32),
        }
        fn run(a1: u32, crit: u32, hwnd: u32, _fn7c: u32, _fn80: u32) -> Vec<Ev> {
            let mut log = vec![Ev::Enter(crit)];
            if a1 != 0 {
                log.push(Ev::Api7c(R625HW_9E6D64[0], hwnd));
            } else {
                log.push(Ev::Api80);
            }
            log.push(Ev::Leave(crit));
            log
        }
        for i in 0..7 {
            let crit = R625HW_9EF380_PTR[i];
            let hwnd = R625HW_548DD8_HWND[i];
            assert_eq!(
                run(1, crit, hwnd, R625HW_9E6D7C_PTR[i], R625HW_9E6D80_PTR[i]),
                vec![Ev::Enter(crit), Ev::Api7c(2056, hwnd), Ev::Leave(crit)]
            );
            assert_eq!(
                run(0, crit, hwnd, R625HW_9E6D7C_PTR[i], R625HW_9E6D80_PTR[i]),
                vec![Ev::Enter(crit), Ev::Api80, Ev::Leave(crit)]
            );
        }
        assert_ne!(R625HW_9E6D7C_PTR[0], R625HW_9E6D80_PTR[0]);
        assert_eq!(R625HW_58F4F0_PTR[5], R625HW_58F4F0_PTR[6]);
    }

    #[test]
    fn r625hw_55bb30_573d80_window_lock() {
        assert_eq!(R625HW_SHOW_CMD, 6);
        assert_eq!(R625HW_5C3A24_PTR[0], 11_800_544);
        assert_eq!(R625HW_9EDAA8_HWND, R625HW_548DD8_HWND);
        assert_eq!(R625HW_58F800_PTR[0], 1_984_115_728);
        assert_eq!(R625HW_58F4F0_PTR[0], 2_005_795_008);
        #[derive(Debug, PartialEq, Eq, Clone, Copy)]
        enum Ev {
            Shutdown(u32),
            Enter(u32),
            Show(u32, u32),
        }
        fn run(which: usize, ui_thread: bool, crit: u32, hwnd: u32) -> (u32, Vec<Ev>) {
            if ui_thread {
                return (
                    0,
                    vec![Ev::Shutdown(if which == 0 {
                        R625HW_55C010
                    } else {
                        R625HW_573D50
                    })],
                );
            }
            if crit == 0 {
                return (0, Vec::new());
            }
            let mut log = vec![Ev::Enter(crit)];
            if hwnd != 0 {
                log.push(Ev::Show(hwnd, R625HW_SHOW_CMD));
            }
            (crit, log)
        }
        for i in 0..7 {
            let crit = R625HW_5C3A24_PTR[i];
            let hwnd = R625HW_9EDAA8_HWND[i];
            assert_eq!(
                run(0, false, crit, hwnd),
                (crit, vec![Ev::Enter(crit), Ev::Show(hwnd, 6)])
            );
            assert_eq!(
                run(1, false, crit, hwnd),
                (crit, vec![Ev::Enter(crit), Ev::Show(hwnd, 6)])
            );
            assert_eq!(
                run(0, true, crit, hwnd),
                (0, vec![Ev::Shutdown(0x0055_C010)])
            );
            assert_eq!(
                run(1, true, crit, hwnd),
                (0, vec![Ev::Shutdown(0x0057_3D50)])
            );
        }
        assert_eq!(run(0, false, 0, 0), (0, Vec::new()));
        assert_eq!(run(0, false, 0x99, 0), (0x99, vec![Ev::Enter(0x99)]));
    }

    #[test]
    fn r625hw_4704a0_470500_scaled_writes() {
        assert_eq!(R625HW_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R625HW_SCALE_5942EC_BITS, R625HW_SCALE_5942F4_BITS);
        assert_eq!(f64::from_bits(R625HW_SCALE_5942EC_BITS), 127.0);
        assert_eq!(R625HW_5AEBFC, R625HW_7C3D00);
        assert_eq!(R625HW_5AEC00, [100, 100, 100, 100, 100, 127, 97]);
        fn write(flag: u32, raw: f32, which: usize) -> (u32, i32) {
            let target = match (flag != 0, which) {
                (true, 0) => R625HW_4704A0_HI_TARGET,
                (true, _) => R625HW_470500_HI_TARGET,
                (false, 0) => R625HW_4704A0_LO_TARGET,
                (false, _) => R625HW_470500_LO_TARGET,
            };
            let v =
                (raw as f64 * f64::from_bits(R625HW_SCALE_5942EC_BITS)).round_ties_even() as i32;
            (target, v)
        }
        assert_eq!(write(1, 100.0 / 127.0, 0), (0x005A_EBFC, 100));
        assert_eq!(write(1, 100.0 / 127.0, 1), (0x005A_EC00, 100));
        assert_eq!(write(0, 97.0 / 127.0, 0), (0x007C_3D00, 97));
        assert_eq!(write(0, 97.0 / 127.0, 1), (0x007C_3D04, 97));
        assert_eq!(write(0, 1.0, 0), (0x007C_3D00, 127));
        // `_CHP` is rint: halfway values go to even.
        assert_eq!(write(0, 0.5, 0).1, 64);
        assert_eq!(write(0, 1.5, 0).1, 190);
        // Dialog has 0x729284 == 0 -> low targets; the other six dumps take high targets.
        for i in 0..7 {
            let hi = R625HW_729284[i] != 0;
            let (t0, _) = write(R625HW_729284[i], 100.0 / 127.0, 0);
            let (t1, _) = write(R625HW_729284[i], 100.0 / 127.0, 1);
            assert_eq!(t0, if hi { 0x005A_EBFC } else { 0x007C_3D00 });
            assert_eq!(t1, if hi { 0x005A_EC00 } else { 0x007C_3D04 });
            assert_eq!(
                if hi {
                    R625HW_5AEBFC[i]
                } else {
                    R625HW_7C3D00[i]
                },
                if i >= 5 { 97 } else { 100 }
            );
            assert_eq!(
                if hi {
                    R625HW_5AEC00[i]
                } else {
                    R625HW_7C3D04[i]
                },
                if i >= 5 { 97 } else { 100 }
            );
        }
    }

    #[test]
    fn r625hw_4f2b30_gate_threshold() {
        assert_eq!(R625HW_8244D4, [0u32; 7]);
        assert_eq!(R625HW_826566, [0x0001_0000u32; 7]);
        assert_eq!(R625HW_824444_HEAD, [0u32; 7]);
        assert_eq!(R625HW_4F2B30_THRESHOLD, 8);
        assert_eq!(R625HW_4F2B30_A2_OFF, 0x48);
        fn gate(enabled: u32, base: i32, hi: i32) -> bool {
            enabled != 0 && base + hi < R625HW_4F2B30_THRESHOLD
        }
        assert!(!gate(R625HW_8244D4[0], 0, 1));
        assert!(gate(1, 0, 1));
        assert!(gate(1, 6, 1));
        assert!(!gate(1, 7, 1));
        assert!(gate(1, -9, 1));
        for i in 0..7 {
            let hi = (R625HW_826566[i] >> 16) as i32;
            assert_eq!(hi, 1);
            // *0x824444 == 0 -> sub_4E5530 returns 0 before touching its vtable.
            let base = if R625HW_824444_HEAD[i] != 0 { 99 } else { 0 };
            assert!(!gate(R625HW_8244D4[i], base, hi));
            assert!(gate(1, base, hi));
        }
    }

    #[test]
    fn r625hw_518f40_limit_and_vtable() {
        assert_eq!(R625HW_518F40_LIMIT, 250);
        assert_eq!(R625HW_518F40_VTABLE_OFF, 0x24);
        assert_eq!(R625HW_518F40_ENTRIES, 8);
        assert_eq!(R625HW_518F40_STRIDE, 112);
        #[derive(Debug, PartialEq, Eq)]
        enum Path {
            Return(u16),
            Vtable(u16),
            Fallback(u16),
        }
        fn dispatch(a6: u16, found: bool) -> Path {
            if a6 > R625HW_518F40_LIMIT {
                return Path::Return(a6);
            }
            if found {
                Path::Vtable(a6)
            } else {
                Path::Fallback(a6)
            }
        }
        assert_eq!(dispatch(0, true), Path::Vtable(0));
        assert_eq!(dispatch(0xFA, true), Path::Vtable(0xFA));
        assert_eq!(dispatch(0xFA, false), Path::Fallback(0xFA));
        assert_eq!(dispatch(0xFB, true), Path::Return(0xFB));
        assert_eq!(dispatch(0xFFFF, false), Path::Return(0xFFFF));
    }

    #[test]
    fn r625hw_53ab90_selector() {
        assert_eq!(R625HW_8AF08C_PTR, [0x008A_F088u32; 7]);
        assert_eq!(R625HW_8AF08C_FIRST, [0u32; 7]);
        assert_eq!(R625HW_8AF090_W1, [6u32; 7]);
        assert_eq!(R625HW_8AF1B0_W1, [2u32; 7]);
        assert_eq!(R625HW_8AF090_W0[0], 153_072_008);
        assert_eq!(R625HW_8AF1B0_W0[0], 153_071_944);
        assert_eq!(R625HW_TABLE_STRIDE, 288);
        fn select(v: u32) -> (u32, u32) {
            if v == 1 {
                (R625HW_8AF1B0, R625HW_53C440)
            } else {
                (
                    R625HW_8AF090.wrapping_add(R625HW_TABLE_STRIDE.wrapping_mul(v)),
                    R625HW_53C370,
                )
            }
        }
        assert_eq!(select(0), (0x008A_F090, 0x0053_C370));
        assert_eq!(select(1), (0x008A_F1B0, 0x0053_C440));
        assert_eq!(select(2), (0x008A_F090 + 576, 0x0053_C370));
        assert_eq!(select(3), (0x008A_F090 + 864, 0x0053_C370));
        for i in 0..7 {
            assert_eq!(select(R625HW_8AF08C_FIRST[i]).0, 0x008A_F090);
        }
    }

    #[test]
    fn r625hw_552a30_sort_and_register() {
        assert_eq!(R625HW_552A30_STRIDE, 8);
        assert_eq!(R625HW_552A30_MODE, 7);
        assert_eq!(R625HW_552A30_FLAG, 4);
        assert_eq!(R625HW_552A30_FLAG_OFF, 204);
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        struct Rec {
            a: u16,
            b: u16,
        }
        fn cmp(x: Rec, y: Rec) -> i32 {
            if x.b == y.b {
                x.a as i32 - y.a as i32
            } else {
                x.b as i32 - y.b as i32
            }
        }
        // 0x5529E0 calls the comparator with the same pointer twice (`mov edx, ecx`
        // after `lea ecx, [eax+ebp]` at 0x5529FB..0x5529FE), so it always returns
        // <= 0 and the probe reports "sorted" (1) even for descending input.
        fn presorted_probe(recs: &[Rec]) -> bool {
            if recs.len() <= 1 {
                return true;
            }
            for w in recs.windows(2) {
                let p = w[0];
                let _ = w[1];
                if cmp(p, p) > 0 {
                    return false;
                }
            }
            true
        }
        fn run(mut recs: Vec<Rec>) -> (Vec<Rec>, u32, u32, bool, u32) {
            let sorted = presorted_probe(&recs);
            if !sorted {
                recs.sort_by(|x, y| cmp(*x, *y).cmp(&0));
            }
            let mut flags = 0u8;
            flags |= R625HW_552A30_FLAG;
            (recs, 0x1111, 0x2222, flags & 4 != 0, 1)
        }
        let unsorted = vec![Rec { a: 9, b: 2 }, Rec { a: 1, b: 1 }];
        let (out, p, n, flag, ret) = run(unsorted.clone());
        assert!(presorted_probe(&unsorted));
        assert_eq!(out, unsorted); // qsort branch never reached
        assert_eq!((p, n, flag, ret), (0x1111, 0x2222, true, 1));
        assert!(cmp(Rec { a: 1, b: 2 }, Rec { a: 2, b: 2 }) < 0);
        // `cmp bx, cx / jne` -> return (u16)x.b - (u16)y.b, so 1 - 2 = -1.
        assert_eq!(cmp(Rec { a: 2, b: 1 }, Rec { a: 1, b: 2 }), -1);
        assert!(cmp(Rec { a: 3, b: 4 }, Rec { a: 3, b: 4 }) == 0);
    }

    // -----------------------------------------------------------------------
    // The twelve 79-byte lazy import thunks (sub_58A769 .. sub_58E22B).
    // Each body pins its own slot global, API name string, HRESULT and
    // 7/7 dump code hash; `thunk_dispatch` is the shared state machine.
    // -----------------------------------------------------------------------
    macro_rules! r625hw_thunk_test {
        ($test:ident, $i:expr, $name:expr, $ea:expr, $sha:expr, $fnv:expr,
         $slot:expr, $api_addr:expr, $api:expr, $len:expr, $err:expr) => {
            #[test]
            fn $test() {
                let i = $i;
                assert_eq!(R625HW_NAMES[i], $name);
                assert_eq!(R625HW_EAS[i], $ea);
                assert_eq!(R625HW_SIZES[i], 79);
                assert_eq!(R625HW_CODE_SHA256[i], $sha);
                assert_eq!(R625HW_CODE_FNV64[i], $fnv);
                assert!(R625HW_CODE_SAME[i]);
                assert_eq!(R625HW_THUNK_SLOTS[i], $slot);
                assert_eq!(R625HW_THUNK_API_ADDRS[i], $api_addr);
                assert_eq!(R625HW_THUNK_API[i], $api);
                assert_eq!(R625HW_THUNK_API[i].len(), $len);
                assert_eq!(R625HW_THUNK_ERR[i], $err);
                assert_eq!(R625HW_THUNK_SLOT_ZERO, [0u32; 7]);
                assert_eq!(R625HW_THUNK_RESOLVED, 0xFFFF_FFFF);

                // slot==0 -> call resolver(slot, api) at 0x589CF8.
                let mut slot = 0u32;
                let (r, log) = thunk_dispatch(&mut slot, $err, 1, 0xCAFE_BABE);
                assert_eq!((r, slot), (1, 0xFFFF_FFFF));
                assert_eq!(log, vec![ThunkAct::Resolve(R625HW_GETFUNC)]);
                // Latched slot: no resolver, immediate per-API HRESULT.
                let (r, log) = thunk_dispatch(&mut slot, $err, 1, 0xCAFE_BABE);
                assert_eq!((r, log), ($err, vec![ThunkAct::Ret($err)]));
                // Live import: tail-call through the slot and return its value.
                let mut live = 0x1234_5678u32;
                let (r, log) = thunk_dispatch(&mut live, $err, 0, 0xABCD_0123);
                assert_eq!((r, live), (0xABCD_0123, 0x1234_5678));
                assert_eq!(log, vec![ThunkAct::Call(0x1234_5678)]);
                // Resolver returning 0 leaves the slot as 0 and then calls slot 0.
                let mut zero = 0u32;
                let (r, log) = thunk_dispatch(&mut zero, $err, 0, 0x55);
                assert_eq!((r, zero), (0x55, 0));
                assert_eq!(
                    log,
                    vec![ThunkAct::Resolve(R625HW_GETFUNC), ThunkAct::Call(0)]
                );
            }
        };
    }

    r625hw_thunk_test!(
        r625hw_58a769_thunk,
        0,
        "sub_58A769",
        0x0058_A769,
        "649ab43479018fa6bdacfcd918b41ee79ca9872fa2c383cdc18e9cb26fa71c1a",
        0x2A39_6F87_C88B_B805,
        0x005C_ABD0,
        0x005C_99A4,
        "lineGenerateDigits",
        18,
        0x8000_0049
    );
    r625hw_thunk_test!(
        r625hw_58a7b8_thunk,
        1,
        "sub_58A7B8",
        0x0058_A7B8,
        "59bb4ffab02661e421f6afa661b2aabc5a3df0e4944a851a5e6b7ac4d0c52f75",
        0xBEB0_848D_B5E3_D55C,
        0x005C_ABD4,
        0x005C_99B8,
        "lineGenerateDigitsA",
        19,
        0x8000_0049
    );
    r625hw_thunk_test!(
        r625hw_58a807_thunk,
        2,
        "sub_58A807",
        0x0058_A807,
        "e8a301214bc8f1d8bf88118e687974d27325951bd5516935fd754ac85a182cf6",
        0x8D75_1A5A_80A3_ABD0,
        0x005C_ABD8,
        0x005C_99CC,
        "lineGenerateDigitsW",
        19,
        0x8000_0049
    );
    r625hw_thunk_test!(
        r625hw_58b2fe_thunk,
        3,
        "sub_58B2FE",
        0x0058_B2FE,
        "c4324ae13c818d9447787231a00351b8d8228b4ee4eb5eae9445999b9eb53648",
        0xD9F5_A9B6_DB63_6980,
        0x005C_AC68,
        0x005C_9CA8,
        "lineGetNewCalls",
        15,
        0x8000_0049
    );
    r625hw_thunk_test!(
        r625hw_58bf33_thunk,
        4,
        "sub_58BF33",
        0x0058_BF33,
        "ebfe40e0b70c77fbd5a3fe6a1987264da85ea5ef7ba1a5992fed490194e46b5d",
        0xB8A5_6387_B0E3_2713,
        0x005C_AD08,
        0x005C_9F74,
        "linePark",
        8,
        0x8000_0049
    );
    r625hw_thunk_test!(
        r625hw_58c378_thunk,
        5,
        "sub_58C378",
        0x0058_C378,
        "6e3f8a4735b4e8b5019856635021b523ef34d56dcbe5d1640f0914db7ae26eb0",
        0x183F_9939_22B9_BEDB,
        0x005C_AD40,
        0x005C_A068,
        "lineRegisterRequestRecipient",
        28,
        0x8000_0049
    );
    r625hw_thunk_test!(
        r625hw_58c5b8_thunk,
        6,
        "sub_58C5B8",
        0x0058_C5B8,
        "270056bc10e80b713a031a0b45b32e93c492b3e2cea83631f1ebcf819fbb94ee",
        0x8EA5_21D2_6649_2114,
        0x005C_AD60,
        0x005C_A124,
        "lineSetAgentState",
        17,
        0x8000_0049
    );
    r625hw_thunk_test!(
        r625hw_58d1c4_thunk,
        7,
        "sub_58D1C4",
        0x0058_D1C4,
        "86847a2e4b55baaad44edf569cbee6d84b41cfcf19f425eb36a6ab5fc46dd108",
        0x00D6_DEF1_5C8A_75D1,
        0x005C_ADFC,
        0x005C_A448,
        "lineUnpark",
        10,
        0x8000_0049
    );
    r625hw_thunk_test!(
        r625hw_58d501_thunk,
        8,
        "sub_58D501",
        0x0058_D501,
        "a560593e38686ed2eaecce41a7f1bc27ba5e1f161868bc509a1570a38e9bd8a1",
        0xFC29_7AFB_62D5_6E5A,
        0x005C_AE28,
        0x005C_A504,
        "phoneGetData",
        12,
        0x9000_001D
    );
    r625hw_thunk_test!(
        r625hw_58de16_thunk,
        9,
        "sub_58DE16",
        0x0058_DE16,
        "df37177070a19d3f0fc9669823932c00d3482cc127dd91726bf8a7d1d4796d5d",
        0x3051_8CB7_F869_29FC,
        0x005C_AEA0,
        0x005C_A714,
        "phoneSetData",
        12,
        0x9000_001D
    );
    r625hw_thunk_test!(
        r625hw_58e1dc_thunk,
        10,
        "sub_58E1DC",
        0x0058_E1DC,
        "61e39ce1f8f8abe403cd8dfa582f65708534ee6b3d6eed31d275a0f4294df8fe",
        0x35E0_D673_8E4A_8B90,
        0x005C_AED4,
        0x005C_A804,
        "tapiRequestMakeCall",
        19,
        0xFFFF_FFF0
    );
    r625hw_thunk_test!(
        r625hw_58e22b_thunk,
        11,
        "sub_58E22B",
        0x0058_E22B,
        "e4170e6bf7bb9ed812d969d59dd4296b2c03d68a840648c4fb2cd1b9fe4eed24",
        0x2F67_2B89_D80A_5434,
        0x005C_AED8,
        0x005C_A818,
        "tapiRequestMakeCallA",
        20,
        0xFFFF_FFF0
    );

    // -----------------------------------------------------------------------
    // sub_573D80 (81 B): the same UI-thread gate and critical section as
    // sub_55BB30, but its early-exit calls 0x573D50 instead of 0x55C010.
    // -----------------------------------------------------------------------
    #[test]
    fn r625hw_573d80_window_lock() {
        assert_eq!(R625HW_NAMES[19], "sub_573D80");
        assert_eq!(R625HW_EAS[19], 0x0057_3D80);
        assert_eq!(R625HW_SIZES[19], 81);
        assert_eq!(
            R625HW_CODE_SHA256[19],
            "731cadc818460e4378febd7c8c2a6904bd71689a96910a70c4545d3aa537fb4a"
        );
        assert_eq!(R625HW_CODE_FNV64[19], 0x0641_5AD9_4D29_6B8F);
        assert_eq!(R625HW_573D50, 0x0057_3D50);
        assert_eq!(R625HW_5467E0, 0x0054_67E0);
        assert_eq!(R625HW_SHOW_CMD, 6);
        assert_eq!(R625HW_5C3A24_PTR[0], 11_800_544);
        assert_eq!(R625HW_9EDAA8_HWND[0], 2_491_796);
        assert_eq!(R625HW_58F800_PTR[0], 1_984_115_728);
        assert_ne!(R625HW_573D50, R625HW_55C010);

        #[derive(Debug, PartialEq, Eq, Clone, Copy)]
        enum Ev {
            Shutdown(u32),
            Enter(u32),
            Show(u32, u32),
        }
        fn run(ui_thread: bool, crit: u32, hwnd: u32) -> (u32, Vec<Ev>) {
            if ui_thread {
                return (0, vec![Ev::Shutdown(R625HW_573D50)]);
            }
            if crit == 0 {
                return (0, Vec::new());
            }
            let mut log = vec![Ev::Enter(crit)];
            if hwnd != 0 {
                log.push(Ev::Show(hwnd, R625HW_SHOW_CMD));
            }
            (crit, log)
        }
        for i in 0..7 {
            let crit = R625HW_5C3A24_PTR[i];
            let hwnd = R625HW_9EDAA8_HWND[i];
            assert_eq!(
                run(false, crit, hwnd),
                (crit, vec![Ev::Enter(crit), Ev::Show(hwnd, 6)])
            );
            assert_eq!(run(true, crit, hwnd), (0, vec![Ev::Shutdown(0x0057_3D50)]));
            assert_ne!(R625HW_58F800_PTR[i], 0);
        }
        assert_eq!(run(false, 0, 0), (0, Vec::new()));
        assert_eq!(run(false, 0x99, 0), (0x99, vec![Ev::Enter(0x99)]));
        assert_eq!(
            run(true, 0x99, 0x1234),
            (0, vec![Ev::Shutdown(0x0057_3D50)])
        );
    }

    // -----------------------------------------------------------------------
    // sub_470500 (82 B): twin of sub_4704A0 using the second scale
    // (0x5942F4) and the second pair of targets 0x5AEC00 / 0x7C3D04.
    // -----------------------------------------------------------------------
    #[test]
    fn r625hw_470500_scaled_write() {
        assert_eq!(R625HW_NAMES[21], "sub_470500");
        assert_eq!(R625HW_EAS[21], 0x0047_0500);
        assert_eq!(R625HW_SIZES[21], 82);
        assert_eq!(
            R625HW_CODE_SHA256[21],
            "e172c734d374722a31f04b11c134e44cb63698469ddd11baac637576db2fb638"
        );
        assert_eq!(R625HW_CODE_FNV64[21], 0xA6E7_8FEC_D132_9B60);
        assert_eq!(R625HW_SCALE_5942F4_BITS, 0x405F_C000_0000_0000);
        assert_eq!(f64::from_bits(R625HW_SCALE_5942F4_BITS), 127.0);
        assert_eq!(R625HW_5AEC00, [100, 100, 100, 100, 100, 127, 97]);
        assert_eq!(R625HW_7C3D04, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R625HW_470500_HI_TARGET, 0x005A_EC00);
        assert_eq!(R625HW_470500_LO_TARGET, 0x007C_3D04);
        assert_eq!(R625HW_4BC7E0, 0x004B_C7E0);
        assert_eq!(R625HW_546C28, 0x0054_6C28);

        fn write(flag: u32, raw: f32) -> (u32, i32) {
            let target = if flag != 0 {
                R625HW_470500_HI_TARGET
            } else {
                R625HW_470500_LO_TARGET
            };
            let v =
                (raw as f64 * f64::from_bits(R625HW_SCALE_5942F4_BITS)).round_ties_even() as i32;
            (target, v)
        }
        assert_eq!(write(1, 100.0 / 127.0), (0x005A_EC00, 100));
        assert_eq!(write(1, 127.0 / 127.0), (0x005A_EC00, 127));
        assert_eq!(write(1, 97.0 / 127.0), (0x005A_EC00, 97));
        assert_eq!(write(0, 97.0 / 127.0), (0x007C_3D04, 97));
        assert_eq!(write(0, 100.0 / 127.0), (0x007C_3D04, 100));
        assert_eq!(write(0, 0.5), (0x007C_3D04, 64));
        assert_eq!(write(1, 1.5), (0x005A_EC00, 190));

        // 0x729284 is 0 only in dialog: that dump writes the low target.
        for i in 0..7 {
            let flag = R625HW_729284[i];
            let (target, v) = write(flag, 100.0 / 127.0);
            assert_eq!(target, if flag != 0 { 0x005A_EC00 } else { 0x007C_3D04 });
            assert_eq!(v, 100);
            assert_eq!(
                if flag != 0 {
                    R625HW_5AEC00[i]
                } else {
                    R625HW_7C3D04[i]
                },
                if i >= 5 { 97 } else { 100 }
            );
        }
    }
}
