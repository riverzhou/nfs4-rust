//! Round 610 Batch DB -- dump-numeric alignment of 28 tiny (16-28 byte) functions.
//!
//! All constants were read from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through `tools/research/dump_align_kit.py`, i.e. the
//! `.full.bin.ranges.json` VA->file-offset map; no sparse VA is indexed
//! directly.  Every one of the 28 bodies, plus the helper stubs they call
//! (`0x570770`/`0x570780`, `0x547C8C`, `0x57C5F0`, `0x547030`, `0x547090`,
//! `0x547600`, `0x546C10`, `0x530080`, `0x4E5530`), hashes identically in
//! all seven dumps (`kit.code_pin(...).same == True`).
//!
//! | EA (size) | function | dump observation |
//! |---|---|---|
//! | 0x00570760 (16) | `sub_570760` | 0x9E6D50 - 0x5C763C = 4067/3961/3963/4528/4528/2331/5713 >= 0 -> 1 |
//! | 0x0054C355 (19) | `sub_54C355` | count +8, entries +16 stride 8; miss writes 0 and returns base |
//! | 0x00566AAC (20) | `sub_566AAC` | in-place A-Z+0x20 over NUL string; title 0x5BD070 "Need For Speed 4" |
//! | 0x0056EE80 (20) | `sub_56EE80` | VirtualFree(ptr, 0, 0x8000); IAT 0x58F678 -> 0x7619F760 / 0x7672F760 |
//! | 0x00552150 (21) | `sub_552150` | new 0x9E6D54 minus cached 0x5C445C = 1164..16,289 then cache := new |
//! | 0x0044F0F0 (22) | `sub_44F0F0` | identity a1; dead shadow inc at [ebp-4] |
//! | 0x00497DD0 (22) | `sub_497DD0` | zero 0x68 bytes @0x72B370 (via 0x547C8C with ebx=0) |
//! | 0x0049A5D0 (23) | `sub_49A5D0` | 0x72B3E4 = 0x52FC0C0/0x296C0C0/... all != 0 -> 1 |
//! | 0x004B2700 (23) | `sub_4B2700` | [0x741A54]=a2, [0x741A50]=a1 (both 0.0 in dumps), returns a1 bits |
//! | 0x004C6BF0 (23) | `sub_4C6BF0` | 19-entry pointer table 0x5BA21C: Hills..Empire |
//! | 0x00505320 (23) | `sub_505320` | 0x828798 = 0 in all 7 -> 1 |
//! | 0x005425F0 (23) | `sub_5425F0` | gate 0x7C4CFC = 0 -> 0 (value 0x8B1BCC = 0 too) |
//! | 0x005524E0 (23) | `sub_5524E0` | singleton 0x5B9A48=0x5C59F4, slot +0x18 = 0x55B750 -> 0x545B30 |
//! | 0x00565E00 (23) | `sub_565E00` | 0x57C5F0 is `xor eax,eax; ret`; result edx=eax=12*a1+52 |
//! | 0x00497480 (24) | `sub_497480` | 0x5B82F8 = 0x5B82F4 = -1 (all 7 dumps already -1) |
//! | 0x004F8000 (24) | `sub_4F8000` | MessageBoxA(0, text, 0x5BD070 "Need For Speed 4", 0x51010) |
//! | 0x00534570 (24) | `sub_534570` | 0x8ADA88: [0,0,0,0,0,1,1] -> 0 |
//! | 0x00469530 (25) | `sub_469530` | identity on eax (same bytes as sub_469550) |
//! | 0x00469550 (25) | `sub_469550` | identical 25-byte body to sub_469530 |
//! | 0x0046CF60 (25) | `sub_46CF60` | call [0x9E7FE8](0), then [0x9E7FDC](2), return second |
//! | 0x004AA030 (25) | `sub_4AA030` | 0x7419E4 = 2 in all 7 -> 0 |
//! | 0x00505340 (25) | `sub_505340` | 0x828798 = 0 in all 7 -> 0 |
//! | 0x00473490 (26) | `sub_473490` | memset(0x68A094, 0, 0xC8); 200-byte window has 91 non-zero bytes |
//! | 0x004C6C10 (26) | `sub_4C6C10` | passes this+0x12D to 0x530080 (index < 0x959 table path) |
//! | 0x00547070 (27) | `sub_547070` | normalized cross(a1,a2): 0x547030 cross, 0x547090 /|v| |
//! | 0x0055AF90 (27) | `sub_55AF90` | 0x9EDA8C = 0 and 0x5C5970 = 0 in all 7 -> 0 |
//! | 0x0040A4E0 (28) | `sub_40A4E0` | [a1+108]*32 + 0x5ABC94; 71-row dump table of first dwords |
//! | 0x004F2EA0 (28) | `sub_4F2EA0` | 0x824444 zero in all 7 -> 0x4E5530 = 0 -> 1 |
//!
//! No reference image, perceptual metric, or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump constant in this module.
pub const R610DB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// EA, body length and sha256 of the 28 dumped x86-32 bodies (all seven dumps equal).
pub const R610DB_CODE_EA: [u32; 28] = [
    0x0057_0760,
    0x0054_C355,
    0x0056_6AAC,
    0x0056_EE80,
    0x0055_2150,
    0x0044_F0F0,
    0x0049_7DD0,
    0x0049_A5D0,
    0x004B_2700,
    0x004C_6BF0,
    0x0050_5320,
    0x0054_25F0,
    0x0055_24E0,
    0x0056_5E00,
    0x0049_7480,
    0x004F_8000,
    0x0053_4570,
    0x0046_9530,
    0x0046_9550,
    0x0046_CF60,
    0x004A_A030,
    0x0050_5340,
    0x0047_3490,
    0x004C_6C10,
    0x0054_7070,
    0x0055_AF90,
    0x0040_A4E0,
    0x004F_2EA0,
];
pub const R610DB_CODE_LEN: [u32; 28] = [
    16, 19, 20, 20, 21, 22, 22, 23, 23, 23, 23, 23, 23, 23, 24, 24, 24, 25, 25, 25, 25, 25, 26, 26,
    27, 27, 28, 28,
];
pub const R610DB_CODE_SHA256: [&str; 28] = [
    "2c5b71fda42fba4405b5c65cc1c73835f6cf1381dac9b6b61aaf73a5a09d90d1",
    "f6c3b11a63521ce0a9c7381db3bd839d6a482c8c74c118b146b94152f33b5a7f",
    "14923b24f91543ca82e1668b3012b6ae42671e4cbc4ceee473f0ce47282f3c02",
    "32909eedbfe90f872c43e70f890e6fff5b2d893d56514f474329edc01591372e",
    "af7693aace0e0621f86b46914c8acff4a68996a48e3fcfa41599c6a8c9745942",
    "238ffc9df8e9aea151d304a22374a48d1c1916df3463d1894714234a18ac0415",
    "2ca0606d7af7ca9d4e5253e8236e6281997c387e29b639397f500f901be4f707",
    "bf89f23def97b95fed2f518f711b0378f2506bdd53cf487e8bfaf4274e125f04",
    "1e9938dce0dc79379b68ae695f76aa77c67b61d05c42cbf84c804316ce121ee9",
    "2d8ac3cd20c025c8ac1ba0460bccc5135fdee8e3a023b3589b412d5daaaa3fa4",
    "d850dc3b1dbc8bad653039cce18c47488c5d00ba8051826383e39ac776cd2d6a",
    "4b99f0c848216621a10c1a0910dd3998e78cdddba36576e2b96b7ac3b0e26b59",
    "c7e4b0e6d2c1a1e98e46c2e7a38005121bfea5cfadbbeb33c78586cdf8381ce0",
    "ea867e1876416eba815fc0d642c88e8ba63901cf2dd97654618f0a3b6129939c",
    "5b8c65bc77d2e13a7051f734f7cfd43f0f9ee71d232aa772dec47c40569a4cbf",
    "84e81354ba952d2479d75bbf0e7827db743bdbccd03b8a29da79edfda6a3fb52",
    "1fee0491e9c6875b98082e06923f0b14778e7dcecd9eea7e90cb288f2537671a",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "08bf0bccd04b88d571a52b4b313f59ea3147ea1a087e4384425fb718f15cc653",
    "00174c14bb7686edc60dd80083df88012dabdf6e5c97fda967a7ab87ca66ba26",
    "52993028e6d9c065704f7df871369d2e7289483ae12d974f3c7b062197340f51",
    "962a01432d51cc9767cdd207a2c71f026822956a7a3f311e4bc6f0706d0fe239",
    "3a47f2512ea13f8f4d01a75c90a4521427037bf3715377c66eecf10b4e114a6c",
    "997639224567541855d21ea5cec7b4daeb9c7d474a9bafe72357ca1787a97d00",
    "db0604db8bab6da73b236549215fa8cc129e4c180c1de92e8055fd57a32d5212",
    "a75d54a5ff55abefcfb0a8094151ae133e0a5f32c6d12b25cb73e4f9be3764fc",
    "eaa7f09ca615c76c6929b5206e9b11d06cf29376688254e2702050c7e3e54665",
];

// ===========================================================================
// 0x00570760 -- timer guard: (dword_9E6D50 - dword_5C763C) < 0 ? 0 : 1
// ===========================================================================

/// dword_9E6D50 in dump order; dword_5C763C is 0 in all seven dumps.
pub const R610DB_570_NOW: [u32; 7] = [4067, 3961, 3963, 4528, 4528, 2331, 5713];
pub const R610DB_570_STAMP: [u32; 7] = [0; 7];

/// `mov eax,[0x9E6D50]; sub eax,[0x5C763C]; test eax,eax; jl 0x570780`.
/// Negative falls into `sub_570780` (return 0), otherwise the 0x570770 stub
/// `CSyncObject::Unlock` (`mov eax,1; ret`) returns 1.  The comparison is
/// signed on the wrapped 32-bit difference.
pub fn r610db_570760(now: u32, stamp: u32) -> bool {
    (now.wrapping_sub(stamp) as i32) >= 0
}

// ===========================================================================
// 0x0054C355 -- bounds-checked 8-byte-stride entry getter
// ===========================================================================

pub const R610DB_54_COUNT_OFFSET: u32 = 8;
pub const R610DB_54_ENTRY_OFFSET: u32 = 16;
pub const R610DB_54_ENTRY_STRIDE: u32 = 8;

/// `base` is the `int result` in eax, `count` is `[base+8]`, `entries` are the
/// `[u32; 2]` pairs starting at `base+16` (stride 8).  On a miss the output is
/// zero and the **base pointer** is returned unchanged; on a hit the loaded
/// entry value is stored in `out` and returned.
pub fn r610db_54c355(
    base: u32,
    count: u32,
    entries: &[[u32; 2]],
    index: u32,
    out: &mut u32,
) -> u32 {
    if index >= count {
        *out = 0;
        base
    } else {
        let value = entries[index as usize][0];
        *out = value;
        value
    }
}

// ===========================================================================
// 0x00566AAC -- in-place ASCII lowercase up to and including the NUL
// ===========================================================================

/// Bytes of `tolower_` at 0x552BC0: only 0x41..=0x5A get +0x20.
pub const R610DB_566_TOLOWER_BYTES: [u8; 14] = [
    0x83, 0xF8, 0x41, 0x7C, 0x08, 0x83, 0xF8, 0x5A, 0x7F, 0x03, 0x83, 0xC0, 0x20, 0xC3,
];
/// Dump string at 0x5BD070 (same in all seven dumps) and its lowered image.
pub const R610DB_566_TITLE: &[u8] = b"Need For Speed 4\0";
pub const R610DB_566_LOWER: &[u8] = b"need for speed 4\0";

/// Loop: `lodsb; call tolower_; stosb; test al,al; jne`.  Stops after the
/// NUL (which is also written back) and returns that last lowered byte.
pub fn r610db_566aac(buf: &mut [u8]) -> u8 {
    let mut last = 0u8;
    for b in buf.iter_mut() {
        let lowered = if (0x41..=0x5A).contains(b) {
            *b + 0x20
        } else {
            *b
        };
        *b = lowered;
        last = lowered;
        if lowered == 0 {
            break;
        }
    }
    last
}

// ===========================================================================
// 0x0056EE80 -- VirtualFree(ptr, 0, MEM_RELEASE=0x8000) wrapper
// ===========================================================================

pub const R610DB_56EE_FREE_TYPE: u32 = 0x8000;
/// Import-thunk target stored at IAT slot 0x58F678 in dump order.
pub const R610DB_56EE_IAT: [u32; 7] = [
    0x7619_F760,
    0x7619_F760,
    0x7619_F760,
    0x7619_F760,
    0x7619_F760,
    0x7672_F760,
    0x7672_F760,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610DbVirtualFree {
    pub address: u32,
    pub size: u32,
    pub free_type: u32,
}

pub fn r610db_56ee80(address: u32) -> R610DbVirtualFree {
    R610DbVirtualFree {
        address,
        size: 0,
        free_type: R610DB_56EE_FREE_TYPE,
    }
}

// ===========================================================================
// 0x00552150 -- 0x552130() delta against the cached previous value
// ===========================================================================

/// 0x552130 is `mov eax,[0x9E6D54]; ret`; 0x5C445C is the previous cache.
pub const R610DB_552_NEW: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R610DB_552_CACHE: [u32; 7] = [2902, 2882, 2883, 2887, 2884, 2312, 5423];
pub const R610DB_552_DELTA: [u32; 7] = [1164, 1078, 1079, 1640, 1643, 16, 289];

/// `old = [0x5C445C]; [0x5C445C] = 0x552130(); return [0x5C445C] - old`.
pub fn r610db_552150(cache: &mut u32, new_value: u32) -> u32 {
    let old = *cache;
    *cache = new_value;
    new_value.wrapping_sub(old)
}

// ===========================================================================
// 0x0044F0F0 -- identity on a1 (dead stack-shadow increment)
// ===========================================================================

/// `mov eax,[ebp+8]; [ebp-4]=eax; mov eax,[ebp-4]; inc dword [ebp-4]; ret`.
pub fn r610db_44f0f0(a1: u32) -> u32 {
    a1
}

// ===========================================================================
// 0x00497DD0 -- zero 0x68 bytes at 0x72B370 via 0x547C8C (memset with ebx=0)
// ===========================================================================

pub const R610DB_497_TARGET: u32 = 0x0072_B370;
pub const R610DB_497_LEN: u32 = 0x68;
/// Non-zero byte count in the 0x68-byte window @0x72B370 per dump.
pub const R610DB_497_DUMP_NONZERO: [u32; 7] = [0; 7];

/// `edx = 0x68; eax = 0x72B370; call 0x547C8C`; 0x547C8C sets `ebx = 0`
/// before calling the 0x547CA1 memset core, so the fill byte is 0.
pub fn r610db_497dd0(buf: &mut [u8]) {
    for b in buf.iter_mut().take(R610DB_497_LEN as usize) {
        *b = 0;
    }
}

// ===========================================================================
// 0x0049A5D0 -- dword_72B3E4 != 0
// ===========================================================================

pub const R610DB_49A5_VAL: [u32; 7] = [
    0x052F_C0C0,
    0x0296_C0C0,
    0x02A1_C0C0,
    0x0298_C0C0,
    0x0296_C0C0,
    0x0296_C0C0,
    0x028E_C0C0,
];

pub fn r610db_49a5d0(value: u32) -> bool {
    value != 0
}

// ===========================================================================
// 0x004B2700 -- store a2/a1 into 0x741A54/0x741A50, return a1 bits
// ===========================================================================

/// float_741A50 / float_741A54 in dump order (all 0.0 -> raw bits 0).
pub const R610DB_4B2700_50_BITS: [u32; 7] = [0; 7];
pub const R610DB_4B2700_54_BITS: [u32; 7] = [0; 7];

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct R610Db4b2700State {
    pub at_741a50: f32,
    pub at_741a54: f32,
}

/// `[0x741A54] = a2; [0x741A50] = a1; mov eax,[ebp+8]; ret 8`.
pub fn r610db_4b2700(state: &mut R610Db4b2700State, a1: f32, a2: f32) -> u32 {
    state.at_741a54 = a2;
    state.at_741a50 = a1;
    a1.to_bits()
}

// ===========================================================================
// 0x004C6BF0 -- char* off_5BA21C[a1]: 19-entry terrain name pointer table
// ===========================================================================

/// Pointer slots at 0x5BA21C..0x5BA260 in dump order (all 7 dumps same).
pub const R610DB_4C_NAME_PTRS: [u32; 19] = [
    0x0059_8E15,
    0x0059_8E1B,
    0x0059_8E23,
    0x0059_8E2B,
    0x0059_8E30,
    0x0059_8E37,
    0x0059_8E3A,
    0x0059_8E40,
    0x0059_8E44,
    0x0059_8E48,
    0x0059_8E4C,
    0x0059_8E55,
    0x0059_8E5D,
    0x0059_8E66,
    0x0059_8E6F,
    0x0059_8E77,
    0x0059_8E80,
    0x0059_8E89,
    0x0059_8E90,
];
pub const R610DB_4C_NAMES: [&[u8]; 19] = [
    b"Hills",
    b"Germany",
    b"Coastal",
    b"Park",
    b"France",
    b"Uk",
    b"Snowy",
    b"Gt1",
    b"Gt2",
    b"Gt3",
    b"Hometown",
    b"Redrock",
    b"Atlantic",
    b"RockyPas",
    b"Country",
    b"LostCany",
    b"Aquatica",
    b"Summit",
    b"Empire",
];

/// `mov eax,[eax*4 + 0x5BA21C]`.  The next dword (0x5BA268) is 0x3F800000,
/// so the table has exactly 19 slots; out-of-range returns None here instead
/// of reading past the table.
pub fn r610db_4c6bf0(index: usize) -> Option<&'static [u8]> {
    R610DB_4C_NAMES.get(index).copied()
}

// ===========================================================================
// 0x00505320 -- dword_828798 == 0
// ===========================================================================

pub const R610DB_505320_VAL: [u32; 7] = [0; 7];

pub fn r610db_505320(value: u32) -> bool {
    value == 0
}

// ===========================================================================
// 0x005425F0 -- gate dword_7C4CFC, value dword_8B1BCC
// ===========================================================================

pub const R610DB_5425_GATE: [u32; 7] = [0; 7];
pub const R610DB_5425_VALUE: [u32; 7] = [0; 7];

pub fn r610db_5425f0(gate: u32, value: u32) -> u32 {
    if gate != 0 {
        value
    } else {
        0
    }
}

// ===========================================================================
// 0x005524E0 -- 0x552B90 cleanup, then singleton virtual slot 6
// ===========================================================================

pub const R610DB_5524_SINGLETON: u32 = 0x005C_59F4;
/// [0x5B9A48] = 0x5C59F4 and [0x5C59F4+0x18] = 0x55B750 in all seven dumps.
pub const R610DB_5524_SLOT6_TARGET: [u32; 7] = [0x0055_B750; 7];
/// 0x55B750 is `jmp 0x545B30` in all seven dumps.
pub const R610DB_5524_SLOT6_JMP: u32 = 0x0054_5B30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R610Db5524Object {
    /// +0x54: buffer handed to 0x552B90's vtable slot 2 delete callback.
    pub pending_54: u32,
    /// +0xBC: byte set to 1 after the callback.
    pub flag_bc: u8,
}

/// `call 0x552B90` (when [obj+0x54] != 0: call [vtable+8](pending), set
/// [obj+0x54]=0, [obj+0xBC]=1), then `call [singleton_vtable+0x18]` with
/// eax = obj.  `destroy` stands for vtable slot 2, `slot6` for 0x545B30.
pub fn r610db_5524e0<D, T>(obj: &mut R610Db5524Object, destroy: D, slot6: impl FnOnce() -> T) -> T
where
    D: FnOnce(u32),
{
    if obj.pending_54 != 0 {
        destroy(obj.pending_54);
        obj.pending_54 = 0;
        obj.flag_bc = 1;
    }
    slot6()
}

// ===========================================================================
// 0x00565E00 -- 12*a1 + 52 through the 0x57C5F0 stub; both return halves equal
// ===========================================================================

/// Dumped body of 0x57C5F0: `xor eax,eax; ret` (bytes 31 c0 c3 in all 7 dumps).
pub const R610DB_565_STUB_BYTES: [u8; 3] = [0x31, 0xC0, 0xC3];

/// `edx = 12*a1 + 52; call 0x57C5F0 (eax = 0, edx preserved); add eax,edx`.
/// The callee returns 0, so EAX and EDX both hold 12*a1+52; the wrapper
/// returns them in the 64-bit EDX:EAX pair.  The caller at 0x549C60 then
/// computes HIDWORD + LODWORD = 2*(12*a1+52).
pub fn r610db_565e00(index: u32) -> (u32, u32) {
    let v = index.wrapping_mul(12).wrapping_add(52);
    (v, v)
}

/// Also part of the 0x549C60 wrapper: `HIDWORD(v1) + v1`.
pub fn r610db_549c60(index: u32) -> u32 {
    let (lo, hi) = r610db_565e00(index);
    hi.wrapping_add(lo)
}

// ===========================================================================
// 0x00497480 -- dword_5B82F8 = dword_5B82F4 = -1
// ===========================================================================

pub const R610DB_4974_PAIR: [(i32, i32); 7] = [(-1, -1); 7];

pub fn r610db_497480(slot_f8: &mut i32, slot_f4: &mut i32) {
    *slot_f8 = -1;
    *slot_f4 = -1;
}

// ===========================================================================
// 0x004F8000 -- fatal MessageBoxA(0, text, "Need For Speed 4", 0x51010)
// ===========================================================================

pub const R610DB_4F_TITLE: &[u8] = b"Need For Speed 4\0";
pub const R610DB_4F_CAPTION_PTR: u32 = 0x005B_D070;
pub const R610DB_4F_FLAGS: u32 = 0x51010;
/// IAT slot 0x58F7CC (MessageBoxA thunk) in dump order.
pub const R610DB_4F_IAT: [u32; 7] = [
    0x7647_1670,
    0x7647_1670,
    0x7647_1670,
    0x7647_1670,
    0x7647_1670,
    0x776B_1670,
    0x776B_1670,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610DbMessageBox {
    pub owner_hwnd: u32,
    pub text: u32,
    pub caption: u32,
    pub flags: u32,
}

/// Pushes 0x51010, 0x5BD070, eax(text), 0, calls [0x58F7CC], then calls the
/// noreturn 0x55989D (also in the 24 dumped bytes).
pub fn r610db_4f8000(text: u32) -> R610DbMessageBox {
    R610DbMessageBox {
        owner_hwnd: 0,
        text,
        caption: R610DB_4F_CAPTION_PTR,
        flags: R610DB_4F_FLAGS,
    }
}

// ===========================================================================
// 0x00534570 -- if (dword_8ADA88 != 0) dword_8ADA88 = 0
// ===========================================================================

pub const R610DB_534_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 1, 1];

pub fn r610db_534570(slot: &mut u32) {
    if *slot != 0 {
        *slot = 0;
    }
}

// ===========================================================================
// 0x00469530 / 0x00469550 -- identical identity functions on eax
// ===========================================================================

/// `mov [ebp-8],eax; mov eax,[ebp-8]; mov [ebp-4],eax; mov eax,[ebp-4];
/// inc dword [ebp-4]; ret` -- returns the incoming EAX unchanged.
pub fn r610db_469530(a1: u32) -> u32 {
    a1
}

pub fn r610db_469550(a1: u32) -> u32 {
    a1
}

// ===========================================================================
// 0x0046CF60 -- call f1(0), then call f2(2) and return its result
// ===========================================================================

/// (dword_9E7FE8, dword_9E7FDC) in dump order.
pub const R610DB_46CF_PTRS: [(u32, u32); 7] = [
    (0x7122_1380, 0x7129_1CB0),
    (0x7347_1380, 0x734E_2420),
    (0x7347_1380, 0x734E_2420),
    (0x7347_1380, 0x734E_2420),
    (0x7347_1380, 0x734E_2420),
    (0x7319_1380, 0x7320_1A20),
    (0x7319_1380, 0x7320_1A20),
];

pub fn r610db_46cf60<F, G, T>(first: F, second: G) -> T
where
    F: FnOnce(u32),
    G: FnOnce(u32) -> T,
{
    first(0);
    second(2)
}

// ===========================================================================
// 0x004AA030 -- dword_7419E4 == 1
// ===========================================================================

pub const R610DB_4AA_VAL: [u32; 7] = [2; 7];

pub fn r610db_4aa030(value: u32) -> bool {
    value == 1
}

// ===========================================================================
// 0x00505340 -- dword_828798 == 1
// ===========================================================================

pub const R610DB_505340_VAL: [u32; 7] = [0; 7];

pub fn r610db_505340(value: u32) -> bool {
    value == 1
}

// ===========================================================================
// 0x00473490 -- memset(0x68A094, 0, 0xC8)
// ===========================================================================

pub const R610DB_473_TARGET: u32 = 0x0068_A094;
pub const R610DB_473_LEN: u32 = 0xC8;
/// Non-zero byte count in the 200-byte window @0x68A094 per dump.
pub const R610DB_473_DUMP_NONZERO: [u32; 7] = [91; 7];
/// First three dwords of that window in pairfinal (live code pointers).
pub const R610DB_473_PAIRFINAL_HEAD: [u32; 3] = [0x052E_F880, 0x052F_02B8, 0x052E_F000];

/// `ebx=0xC8; eax=0x68A094; edx=0; call 0x546C10` -> 0x546C10 broadcasts
/// DL (0) through EDX and calls the 0x562AA0 `_STOSB` core with ECX=EBX.
pub fn r610db_473490(buf: &mut [u8]) {
    for b in buf.iter_mut().take(R610DB_473_LEN as usize) {
        *b = 0;
    }
}

// ===========================================================================
// 0x004C6C10 -- call 0x530080(this + 0x12D)
// ===========================================================================

pub const R610DB_4C6C10_OFFSET: u32 = 0x12D;
/// 0x530080 takes the small-index table path when arg < 0x959 (2393).
pub const R610DB_530080_SMALL_LIMIT: u32 = 0x959;

/// `mov eax,[ebp-4]; add eax,0x12D; call 0x530080`.
pub fn r610db_4c6c10(this: u32) -> u32 {
    this.wrapping_add(R610DB_4C6C10_OFFSET)
}

// ===========================================================================
// 0x00547070 -- normalised cross product of two float[3] vectors
// ===========================================================================

/// 0x547030 cross product (x87 FSUB chain, result order x,y,z).
pub fn r610db_547030_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// 0x547090: calls 0x547600 (sqrt(x*x+y*y+z*z)) then scales all three
/// components by 1/length into the destination.
pub fn r610db_547090_normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / len, v[1] / len, v[2] / len]
}

/// 0x547070: stack buffer (12 bytes) receives the 0x547030 cross product of
/// a1(EAX) and a2(EDX); 0x547090 then writes the normalised vector to the
/// pointer the caller left in EBX.  The incoming ECX value is overwritten by
/// `mov ecx,ebx` and never read (the decompiler's a3 is dead).
pub fn r610db_547070(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    r610db_547090_normalize(r610db_547030_cross(a, b))
}

// ===========================================================================
// 0x0055AF90 -- dword_9EDA8C != 0 || dword_5C5970 != 0
// ===========================================================================

pub const R610DB_55AF_A: [u32; 7] = [0; 7];
pub const R610DB_55AF_B: [u32; 7] = [0; 7];

pub fn r610db_55af90(a: u32, b: u32) -> bool {
    a != 0 || b != 0
}

// ===========================================================================
// 0x0040A4E0 -- dword_5ABC94[8 * *(a1 + 108)] (row stride 0x20, 71 rows)
// ===========================================================================

/// First dword of each 0x20-byte row at 0x5ABC94..0x5AC528 (row 71 is past
/// the table: its +0x0C pointer 0xBE99999A is not a string).  Identical in
/// all seven dumps.
pub const R610DB_A4_FIRST_DWORDS: [u32; 71] = [
    0x00FFFFFF, 0x0000FF00, 0x007F7F7F, 0x00000000, 0x000000FF, 0x00FF0000, 0x00FFFF00, 0x00000000,
    0x00000000, 0x00000000, 0x000000FF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00FFFFFF,
    0x007F0000, 0x007F7F7F, 0x00FFFF00, 0x00FFFFFF, 0x0000007F, 0x00FF0000, 0x00007F00, 0x00FFFFFF,
    0x0000FF00, 0x000000FF, 0x007F00FF, 0x00000000, 0x007F7F7F, 0x00000000, 0x00FFFF00, 0x00FFFF00,
    0x0000007F, 0x007F0000, 0x00000000, 0x00FFFFFF, 0x007F7F7F, 0x00FF0000, 0x00FFFF00, 0x007F7F7F,
    0x0000007F, 0x007F00FF, 0x00000000, 0x00FFFFFF, 0x007F7F7F, 0x007F00FF, 0x00000000, 0x00007F00,
    0x0000FF00, 0x00FFFF00, 0x00007F00, 0x007F0000, 0x00000000, 0x00FFFFFF, 0x007F7F7F, 0x007F00FF,
    0x00FFFF00, 0x0000FF00, 0x000000FF, 0x00FF0000, 0x00000000, 0x007F00FF, 0x007F7F7F, 0x00FFFF00,
    0x000000FF, 0x00FF0000, 0x00000000, 0x00007F00, 0x0000007F, 0x007F0000, 0x00FFFFFF,
];

pub const R610DB_A4_OBJECT_INDEX_OFFSET: u32 = 0x6C; // 108
pub const R610DB_A4_ROW_BYTES: u32 = 0x20; // shl eax,5

/// Field at object+108 selects one 0x20-byte row; its first dword is returned.
pub fn r610db_40a4e0(field_108: u32) -> Option<u32> {
    R610DB_A4_FIRST_DWORDS.get(field_108 as usize).copied()
}

// ===========================================================================
// 0x004F2EA0 -- 0x4E5530(&dword_824444) <= 0
// ===========================================================================

/// dword_824444 in dump order; the 64 bytes after it are all zero as well.
pub const R610DB_4F2E_HEAD: [u32; 7] = [0; 7];

/// 0x4E5530: if (head_word == 0) return 0; else return [[head_word]+0x1C].
/// Here `head_word` is `[&dword_824444]` (the dumped value is 0) and
/// `list_field_1c` is the dereferenced `[head_word+0x1C]`.
pub fn r610db_4e5530(head_word: u32, list_field_1c: u32) -> i32 {
    if head_word == 0 {
        0
    } else {
        list_field_1c as i32
    }
}

/// `test eax,eax; jle -> 1` else `xor eax,eax` -> 0.
pub fn r610db_4f2ea0(list_result: i32) -> bool {
    list_result <= 0
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r610db_code_hashes_pin_seven_dumps() {
        assert_eq!(R610DB_CODE_EA.len(), 28);
        assert_eq!(R610DB_CODE_LEN.len(), 28);
        assert_eq!(R610DB_CODE_SHA256.len(), 28);
        for i in 0..28 {
            assert_eq!(R610DB_CODE_SHA256[i].len(), 64, "hash {i}");
        }
        // 0x469530 and 0x469550 are byte-identical 25-byte bodies.
        assert_eq!(R610DB_CODE_LEN[17], 25);
        assert_eq!(R610DB_CODE_LEN[18], 25);
        assert_eq!(R610DB_CODE_SHA256[17], R610DB_CODE_SHA256[18]);
        assert_ne!(R610DB_CODE_SHA256[0], R610DB_CODE_SHA256[1]);
    }

    #[test]
    fn r610db_570760_dump_timer_guard() {
        for i in 0..7 {
            assert_eq!(R610DB_570_STAMP[i], 0, "dump {i}");
            assert!(
                r610db_570760(R610DB_570_NOW[i], R610DB_570_STAMP[i]),
                "dump {i}"
            );
        }
        assert!(r610db_570760(5, 5));
        assert!(!r610db_570760(0, 1));
        assert!(!r610db_570760(0x7FFF_FFFF, 0x8000_0000));
    }

    #[test]
    fn r610db_54c355_dump_bounds_and_stride() {
        assert_eq!(R610DB_54_ENTRY_STRIDE / 4, 2);
        assert_eq!(R610DB_54_ENTRY_OFFSET - R610DB_54_COUNT_OFFSET, 8);
        let entries = [[11u32, 22], [33, 44], [55, 66]];
        let mut out = 7;
        assert_eq!(r610db_54c355(0x1234_5678, 3, &entries, 1, &mut out), 33);
        assert_eq!(out, 33);
        out = 7;
        assert_eq!(
            r610db_54c355(0x1234_5678, 3, &entries, 3, &mut out),
            0x1234_5678
        );
        assert_eq!(out, 0);
        out = 7;
        assert_eq!(r610db_54c355(0x1234_5678, 3, &entries, 2, &mut out), 55);
        assert_eq!(out, 55);
    }

    #[test]
    fn r610db_566aac_dump_title_lowercase() {
        assert_eq!(R610DB_566_TOLOWER_BYTES.len(), 14);
        assert_eq!(R610DB_566_TITLE, b"Need For Speed 4\0");
        let mut buf = [0xAAu8; 20];
        buf[..R610DB_566_TITLE.len()].copy_from_slice(R610DB_566_TITLE);
        assert_eq!(r610db_566aac(&mut buf), 0);
        assert_eq!(&buf[..R610DB_566_LOWER.len()], R610DB_566_LOWER);
        assert!(buf[R610DB_566_TITLE.len()..].iter().all(|&b| b == 0xAA));
        let mut mixed = *b"AZaz09[\\]~\x80";
        r610db_566aac(&mut mixed);
        assert_eq!(&mixed, b"azaz09[\\]~\x80");
        let mut nul = *b"ABC\0DEF";
        r610db_566aac(&mut nul);
        assert_eq!(&nul, b"abc\0DEF");
    }

    #[test]
    fn r610db_56ee80_dump_virtualfree_call() {
        for i in 0..7 {
            assert_ne!(R610DB_56EE_IAT[i], 0, "dump {i}");
            let call = r610db_56ee80(0x00AB_CDEF);
            assert_eq!(call.address, 0x00AB_CDEF);
            assert_eq!(call.size, 0);
            assert_eq!(call.free_type, 0x8000);
        }
        assert_eq!(R610DB_56EE_IAT[0], 0x7619_F760);
        assert_eq!(R610DB_56EE_IAT[6], 0x7672_F760);
    }

    #[test]
    fn r610db_552150_dump_cache_delta() {
        for i in 0..7 {
            let mut cache = R610DB_552_CACHE[i];
            let d = r610db_552150(&mut cache, R610DB_552_NEW[i]);
            assert_eq!(d, R610DB_552_DELTA[i], "dump {i}");
            assert_eq!(cache, R610DB_552_NEW[i], "dump {i}");
            assert_eq!(
                R610DB_552_NEW[i] as i64 - R610DB_552_CACHE[i] as i64,
                d as i64
            );
        }
        let mut cache = 10;
        assert_eq!(r610db_552150(&mut cache, 4), 4u32.wrapping_sub(10));
        assert_eq!(cache, 4);
    }

    #[test]
    fn r610db_44f0f0_dump_identity() {
        for v in [0u32, 1, 0xFFFF_FFFF, 0x1234_5678, 0x8000_0000] {
            assert_eq!(r610db_44f0f0(v), v);
        }
    }

    #[test]
    fn r610db_497dd0_dump_zero_0x68() {
        assert_eq!(R610DB_497_LEN, 104);
        assert_eq!(R610DB_497_TARGET, 0x0072_B370);
        assert_eq!(R610DB_497_DUMP_NONZERO, [0; 7]);
        let mut buf = [0x5Au8; 0x70];
        r610db_497dd0(&mut buf);
        assert!(buf[..0x68].iter().all(|&b| b == 0));
        assert!(buf[0x68..].iter().all(|&b| b == 0x5A));
    }

    #[test]
    fn r610db_49a5d0_dump_nonzero() {
        for i in 0..7 {
            assert_ne!(R610DB_49A5_VAL[i], 0, "dump {i}");
            assert!(r610db_49a5d0(R610DB_49A5_VAL[i]), "dump {i}");
        }
        assert!(!r610db_49a5d0(0));
        assert!(r610db_49a5d0(1));
    }

    #[test]
    fn r610db_4b2700_dump_two_floats() {
        assert_eq!(R610DB_4B2700_50_BITS, [0; 7]);
        assert_eq!(R610DB_4B2700_54_BITS, [0; 7]);
        let mut st = R610Db4b2700State {
            at_741a50: f32::from_bits(R610DB_4B2700_50_BITS[0]),
            at_741a54: f32::from_bits(R610DB_4B2700_54_BITS[0]),
        };
        assert_eq!(r610db_4b2700(&mut st, 1.5, -2.25), 1.5f32.to_bits());
        assert_eq!(st.at_741a50, 1.5);
        assert_eq!(st.at_741a54, -2.25);
        assert_eq!(st.at_741a50.to_bits(), 0x3FC0_0000);
        assert_eq!(st.at_741a54.to_bits(), 0xC010_0000);
    }

    #[test]
    fn r610db_4c6bf0_dump_name_table() {
        for i in 0..19 {
            let s = r610db_4c6bf0(i).expect("slot");
            assert!(!s.is_empty(), "slot {i}");
            assert!(R610DB_4C_NAME_PTRS[i] != 0, "slot {i}");
        }
        assert_eq!(r610db_4c6bf0(0), Some(&b"Hills"[..]));
        assert_eq!(r610db_4c6bf0(5), Some(&b"Uk"[..]));
        assert_eq!(r610db_4c6bf0(18), Some(&b"Empire"[..]));
        assert_eq!(r610db_4c6bf0(19), None);
        assert_eq!(R610DB_4C_NAMES.len(), 19);
        assert_eq!(R610DB_4C_NAME_PTRS[0], 0x0059_8E15);
        assert_eq!(R610DB_4C_NAME_PTRS[18], 0x0059_8E90);
    }

    #[test]
    fn r610db_505320_dump_equals_zero() {
        for i in 0..7 {
            assert_eq!(R610DB_505320_VAL[i], 0, "dump {i}");
            assert!(r610db_505320(R610DB_505320_VAL[i]), "dump {i}");
        }
        assert!(r610db_505320(0));
        assert!(!r610db_505320(1));
        assert!(!r610db_505320(0x8000_0000));
    }

    #[test]
    fn r610db_5425f0_dump_gate() {
        for i in 0..7 {
            assert_eq!(R610DB_5425_GATE[i], 0, "dump {i}");
            assert_eq!(R610DB_5425_VALUE[i], 0, "dump {i}");
            assert_eq!(r610db_5425f0(R610DB_5425_GATE[i], R610DB_5425_VALUE[i]), 0);
        }
        assert_eq!(r610db_5425f0(1, 0x1234_5678), 0x1234_5678);
        assert_eq!(r610db_5425f0(0, 0x1234_5678), 0);
    }

    #[test]
    fn r610db_5524e0_dump_slot6() {
        assert_eq!(R610DB_5524_SINGLETON, 0x5C59F4);
        assert_eq!(R610DB_5524_SLOT6_TARGET, [0x55B750; 7]);
        assert_eq!(R610DB_5524_SLOT6_JMP, 0x545B30);
        let mut obj = R610Db5524Object {
            pending_54: 0x1234_5678,
            flag_bc: 0,
        };
        let mut destroyed = 0u32;
        let r = r610db_5524e0(&mut obj, |p| destroyed = p, || 0x77u32);
        assert_eq!(r, 0x77);
        assert_eq!(destroyed, 0x1234_5678);
        assert_eq!(obj.pending_54, 0);
        assert_eq!(obj.flag_bc, 1);
        let mut obj = R610Db5524Object {
            pending_54: 0,
            flag_bc: 0,
        };
        let mut called = false;
        let r = r610db_5524e0(&mut obj, |_| called = true, || 9u32);
        assert_eq!(r, 9);
        assert!(!called);
        assert_eq!(obj.flag_bc, 0);
    }

    #[test]
    fn r610db_565e00_dump_size_halves() {
        assert_eq!(R610DB_565_STUB_BYTES, [0x31, 0xC0, 0xC3]);
        assert_eq!(r610db_565e00(0), (52, 52));
        assert_eq!(r610db_565e00(1), (64, 64));
        assert_eq!(r610db_565e00(100), (1252, 1252));
        let (lo, hi) = r610db_565e00(7);
        assert_eq!(lo, 12 * 7 + 52);
        assert_eq!(hi, lo);
        assert_eq!(r610db_549c60(7), 2 * (12 * 7 + 52));
        assert_eq!(r610db_549c60(0), 104);
    }

    #[test]
    fn r610db_497480_dump_minus_one() {
        for i in 0..7 {
            assert_eq!(R610DB_4974_PAIR[i], (-1, -1), "dump {i}");
        }
        let (mut a, mut b) = (7i32, 9i32);
        r610db_497480(&mut a, &mut b);
        assert_eq!((a, b), (-1, -1));
    }

    #[test]
    fn r610db_4f8000_dump_messagebox_args() {
        assert_eq!(R610DB_4F_TITLE, b"Need For Speed 4\0");
        assert_eq!(R610DB_4F_CAPTION_PTR, 0x005B_D070);
        assert_eq!(R610DB_4F_FLAGS, 0x51010);
        for i in 0..7 {
            assert_ne!(R610DB_4F_IAT[i], 0, "dump {i}");
        }
        let call = r610db_4f8000(0x00DE_AD00);
        assert_eq!(
            call,
            R610DbMessageBox {
                owner_hwnd: 0,
                text: 0x00DE_AD00,
                caption: 0x005B_D070,
                flags: 0x51010
            }
        );
    }

    #[test]
    fn r610db_534570_dump_clear() {
        for i in 0..7 {
            let mut v = R610DB_534_DUMP[i];
            r610db_534570(&mut v);
            assert_eq!(v, 0, "dump {i}");
        }
        assert_eq!(R610DB_534_DUMP[5], 1);
        assert_eq!(R610DB_534_DUMP[6], 1);
        let mut v = 0xFFFF_FFFF;
        r610db_534570(&mut v);
        assert_eq!(v, 0);
    }

    #[test]
    fn r610db_469530_dump_identity() {
        for v in [0u32, 1, 0xFFFF_FFFF, 0x0046_9530, 0x8000_0000] {
            assert_eq!(r610db_469530(v), v);
        }
    }

    #[test]
    fn r610db_469550_dump_identity() {
        for v in [0u32, 1, 0xFFFF_FFFF, 0x0046_9550, 0x8000_0000] {
            assert_eq!(r610db_469550(v), v);
        }
        assert_eq!(R610DB_CODE_SHA256[17], R610DB_CODE_SHA256[18]);
    }

    #[test]
    fn r610db_46cf60_dump_call_order() {
        use std::cell::Cell;
        for i in 0..7 {
            let (a, b) = R610DB_46CF_PTRS[i];
            assert_ne!(a, 0, "dump {i}");
            assert_ne!(b, 0, "dump {i}");
        }
        let first_arg = Cell::new(99u32);
        let second_arg = Cell::new(99u32);
        let r = r610db_46cf60(
            |x| first_arg.set(x),
            |x| {
                second_arg.set(x);
                x + 1
            },
        );
        assert_eq!(r, 3);
        assert_eq!(first_arg.get(), 0);
        assert_eq!(second_arg.get(), 2);
    }

    #[test]
    fn r610db_4aa030_dump_equals_one() {
        for i in 0..7 {
            assert_eq!(R610DB_4AA_VAL[i], 2, "dump {i}");
            assert!(!r610db_4aa030(R610DB_4AA_VAL[i]), "dump {i}");
        }
        assert!(r610db_4aa030(1));
        assert!(!r610db_4aa030(0));
        assert!(!r610db_4aa030(2));
    }

    #[test]
    fn r610db_505340_dump_equals_one() {
        for i in 0..7 {
            assert_eq!(R610DB_505340_VAL[i], 0, "dump {i}");
            assert!(!r610db_505340(R610DB_505340_VAL[i]), "dump {i}");
        }
        assert!(r610db_505340(1));
        assert!(!r610db_505340(0));
        assert!(!r610db_505340(2));
    }

    #[test]
    fn r610db_473490_dump_zero_200() {
        assert_eq!(R610DB_473_LEN, 200);
        assert_eq!(R610DB_473_DUMP_NONZERO, [91; 7]);
        assert_eq!(R610DB_473_PAIRFINAL_HEAD[0], 0x052E_F880);
        assert_eq!(R610DB_473_PAIRFINAL_HEAD[2], 0x052E_F000);
        let mut buf = [0x5Au8; 0xD0];
        r610db_473490(&mut buf);
        assert!(buf[..200].iter().all(|&b| b == 0));
        assert!(buf[200..].iter().all(|&b| b == 0x5A));
    }

    #[test]
    fn r610db_4c6c10_dump_offset_0x12d() {
        assert_eq!(R610DB_4C6C10_OFFSET, 301);
        assert_eq!(r610db_4c6c10(0), 0x12D);
        assert_eq!(r610db_4c6c10(0x1000), 0x112D);
        assert_eq!(r610db_4c6c10(0xFFFF_FFFF), 0x12C);
        assert_eq!(R610DB_530080_SMALL_LIMIT, 2393);
        assert!(r610db_4c6c10(0x82B) < R610DB_530080_SMALL_LIMIT);
        assert_eq!(r610db_4c6c10(0x82C), R610DB_530080_SMALL_LIMIT);
    }

    #[test]
    fn r610db_547070_dump_normalized_cross() {
        let x = [1.0f32, 0.0, 0.0];
        let y = [0.0f32, 1.0, 0.0];
        let z = [0.0f32, 0.0, 1.0];
        assert_eq!(r610db_547030_cross(x, y), [0.0, 0.0, 1.0]);
        assert_eq!(r610db_547030_cross(x, z), [0.0, -1.0, 0.0]);
        assert_eq!(r610db_547070(x, y), [0.0, 0.0, 1.0]);
        assert_eq!(r610db_547070(x, z), [0.0, -1.0, 0.0]);
        let n = r610db_547070([3.0, 4.0, 0.0], z);
        assert!((n[0] - 0.8).abs() < 1e-6);
        assert!((n[1] + 0.6).abs() < 1e-6);
        assert!(n[2].abs() < 1e-6);
        let m = r610db_547090_normalize([0.0, 3.0, 4.0]);
        assert_eq!(m[0], 0.0);
        assert!((m[1] - 0.6).abs() < 1e-6);
        assert!((m[2] - 0.8).abs() < 1e-6);
    }

    #[test]
    fn r610db_55af90_dump_or_zero() {
        for i in 0..7 {
            assert_eq!(R610DB_55AF_A[i], 0, "dump {i}");
            assert_eq!(R610DB_55AF_B[i], 0, "dump {i}");
            assert!(
                !r610db_55af90(R610DB_55AF_A[i], R610DB_55AF_B[i]),
                "dump {i}"
            );
        }
        assert!(r610db_55af90(1, 0));
        assert!(r610db_55af90(0, 1));
        assert!(r610db_55af90(1, 1));
        assert!(!r610db_55af90(0, 0));
    }

    #[test]
    fn r610db_40a4e0_dump_table_71() {
        assert_eq!(R610DB_A4_FIRST_DWORDS.len(), 71);
        assert_eq!(R610DB_A4_OBJECT_INDEX_OFFSET, 108);
        assert_eq!(R610DB_A4_ROW_BYTES, 32);
        for (i, &want) in R610DB_A4_FIRST_DWORDS.iter().enumerate() {
            assert_eq!(r610db_40a4e0(i as u32), Some(want), "row {i}");
        }
        assert_eq!(r610db_40a4e0(0), Some(0x00FF_FFFF));
        assert_eq!(r610db_40a4e0(4), Some(0x0000_00FF));
        assert_eq!(r610db_40a4e0(20), Some(0x0000_007F));
        assert_eq!(r610db_40a4e0(70), Some(0x00FF_FFFF));
        assert_eq!(r610db_40a4e0(71), None);
    }

    #[test]
    fn r610db_4f2ea0_dump_zero_head() {
        for i in 0..7 {
            assert_eq!(R610DB_4F2E_HEAD[i], 0, "dump {i}");
            assert_eq!(r610db_4e5530(R610DB_4F2E_HEAD[i], 7), 0, "dump {i}");
            assert!(
                r610db_4f2ea0(r610db_4e5530(R610DB_4F2E_HEAD[i], 7)),
                "dump {i}"
            );
        }
        assert_eq!(r610db_4e5530(1, 0x10), 0x10);
        assert_eq!(r610db_4e5530(1, 0), 0);
        assert_eq!(r610db_4e5530(1, 0xFFFF_FFFF), -1);
        assert!(!r610db_4f2ea0(1));
        assert!(!r610db_4f2ea0(r610db_4e5530(1, 0x10)));
        assert!(r610db_4f2ea0(0));
        assert!(r610db_4f2ea0(-1));
    }
}
