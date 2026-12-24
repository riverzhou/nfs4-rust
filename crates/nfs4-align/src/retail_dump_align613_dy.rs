//! Round 613 Batch DY -- dump-numeric alignment of 28 tiny functions (1..6 B).
//!
//! Every code byte, hash and global value comes from the seven sparse read-only
//! dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) via `tools/research/dump_align_kit.py` (`kit.load`,
//! `kit.code_pin`), which maps VAs through each `*.full.bin.ranges.json`
//! sidecar.  No reference image or perceptual metric is used.  All 28 bodies are
//! byte-identical in 7/7 dumps and contain no direct `call rel32`.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00547173 | 1 | `nullsub_13` | ret (C3); empty body |
//! | 0x0054CA00 | 1 | `nullsub_14` | ret (C3); empty body |
//! | 0x00565010 | 1 | `nullsub_6` | ret (C3); empty body |
//! | 0x0056CE40 | 1 | `nullsub_15` | ret (C3); empty body |
//! | 0x0056DDA0 | 1 | `nullsub_7` | ret (C3); empty body |
//! | 0x00587522 | 1 | `nullsub_17` | ret (C3); empty body |
//! | 0x005490E0 | 3 | `sub_5490E0` | xor eax,eax; ret -> 0 |
//! | 0x0054DCD4 | 3 | `sub_54DCD4` | xor eax,eax; ret -> 0 |
//! | 0x00557310 | 3 | `sub_557310` | xor eax,eax; ret -> 0 |
//! | 0x00559570 | 3 | `sub_559570` | mov eax,[eax]; ret -> dword[a1+0x00] |
//! | 0x00557C00 | 4 | `sub_557C00` | mov eax,[eax+0x38]; ret -> dword[a1+0x38] |
//! | 0x005771C0 | 4 | `sub_5771C0` | mov eax,[eax+4]; ret -> dword[a1+0x04] |
//! | 0x005831D0 | 4 | `sub_5831D0` | mov eax,[eax+0x1C]; ret -> dword[a1+0x1C] |
//! | 0x00583C80 | 4 | `sub_583C80` | mov eax,[eax+0x24]; ret -> dword[a1+0x24] |
//! | 0x005847F0 | 4 | `sub_5847F0` | mov eax,[eax+0x18]; ret -> dword[a1+0x18] |
//! | 0x005852D0 | 4 | `sub_5852D0` | mov eax,[eax+0x1C]; ret -> dword[a1+0x1C] |
//! | 0x00587650 | 4 | `sub_587650` | mov eax,[eax+4]; ret -> dword[a1+0x04] |
//! | 0x00587A50 | 4 | `sub_587A50` | mov eax,[eax+4]; ret -> dword[a1+0x04] |
//! | 0x0054AF85 | 5 | `sub_54AF85` | neg eax; pop ecx; pop ebx; ret -> -a1, pops 2 dwords |
//! | 0x0054E210 | 5 | `sub_54E210` | xor eax,eax; ret 0x18 -> 0, stdcall pops 6 args |
//! | 0x005592F0 | 5 | `sub_5592F0` | xor eax,eax; ret 0x8 -> 0, stdcall pops 2 args |
//! | 0x005684F1 | 5 | `sub_5684F1` | push ebp; mov ebp,esp; leave; ret -> no-op |
//! | 0x0057B67B | 5 | `sub_57B67B` | push ebp; mov ebp,esp; leave; ret -> no-op |
//! | 0x0054CB30 | 6 | `sub_54CB30` | mov eax,0x005C44E0; ret -> static 56-byte window buffer |
//! | 0x00553AA0 | 6 | `sub_553AA0` | mov eax,[0x005C70B8]; ret |
//! | 0x00564580 | 6 | `sub_564580` | mov [0x009F0348],eax; ret -> store callback, return eax |
//! | 0x00564680 | 6 | `sub_564680` | mov eax,[0x005C6208]; ret |
//! | 0x00573D30 | 6 | `sub_573D30` | mov eax,[0x005C3D1C]; ret |

#![allow(dead_code)]

/// Dump order used by every `R613DY_*` per-dump array.
pub const R613DY_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EAs in ledger order.
pub const R613DY_EAS: [u32; 28] = [
    0x0054_7173,
    0x0054_CA00,
    0x0056_5010,
    0x0056_CE40,
    0x0056_DDA0,
    0x0058_7522,
    0x0054_90E0,
    0x0054_DCD4,
    0x0055_7310,
    0x0055_9570,
    0x0055_7C00,
    0x0057_71C0,
    0x0058_31D0,
    0x0058_3C80,
    0x0058_47F0,
    0x0058_52D0,
    0x0058_7650,
    0x0058_7A50,
    0x0054_AF85,
    0x0054_E210,
    0x0055_92F0,
    0x0056_84F1,
    0x0057_B67B,
    0x0054_CB30,
    0x0055_3AA0,
    0x0056_4580,
    0x0056_4680,
    0x0057_3D30,
];

/// Function names in ledger order.
pub const R613DY_NAMES: [&str; 28] = [
    "nullsub_13",
    "nullsub_14",
    "nullsub_6",
    "nullsub_15",
    "nullsub_7",
    "nullsub_17",
    "sub_5490E0",
    "sub_54DCD4",
    "sub_557310",
    "sub_559570",
    "sub_557C00",
    "sub_5771C0",
    "sub_5831D0",
    "sub_583C80",
    "sub_5847F0",
    "sub_5852D0",
    "sub_587650",
    "sub_587A50",
    "sub_54AF85",
    "sub_54E210",
    "sub_5592F0",
    "sub_5684F1",
    "sub_57B67B",
    "sub_54CB30",
    "sub_553AA0",
    "sub_564580",
    "sub_564680",
    "sub_573D30",
];

/// Body sizes in bytes in ledger order.
pub const R613DY_SIZES: [u16; 28] = [
    1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6,
];

/// Dumped code bytes in ledger order.
pub const R613DY_CODE: [&[u8]; 28] = [
    &[0xC3],
    &[0xC3],
    &[0xC3],
    &[0xC3],
    &[0xC3],
    &[0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0x8B, 0x00, 0xC3],
    &[0x8B, 0x40, 0x38, 0xC3],
    &[0x8B, 0x40, 0x04, 0xC3],
    &[0x8B, 0x40, 0x1C, 0xC3],
    &[0x8B, 0x40, 0x24, 0xC3],
    &[0x8B, 0x40, 0x18, 0xC3],
    &[0x8B, 0x40, 0x1C, 0xC3],
    &[0x8B, 0x40, 0x04, 0xC3],
    &[0x8B, 0x40, 0x04, 0xC3],
    &[0xF7, 0xD8, 0x59, 0x5B, 0xC3],
    &[0x31, 0xC0, 0xC2, 0x18, 0x00],
    &[0x31, 0xC0, 0xC2, 0x08, 0x00],
    &[0x55, 0x8B, 0xEC, 0xC9, 0xC3],
    &[0x55, 0x8B, 0xEC, 0xC9, 0xC3],
    &[0xB8, 0xE0, 0x44, 0x5C, 0x00, 0xC3],
    &[0xA1, 0xB8, 0x70, 0x5C, 0x00, 0xC3],
    &[0xA3, 0x48, 0x03, 0x9F, 0x00, 0xC3],
    &[0xA1, 0x08, 0x62, 0x5C, 0x00, 0xC3],
    &[0xA1, 0x1C, 0x3D, 0x5C, 0x00, 0xC3],
];

/// Dumped code bytes as lowercase hex, same order as `R613DY_CODE`.
pub const R613DY_CODE_HEX: [&str; 28] = [
    "c3",
    "c3",
    "c3",
    "c3",
    "c3",
    "c3",
    "31c0c3",
    "31c0c3",
    "31c0c3",
    "8b00c3",
    "8b4038c3",
    "8b4004c3",
    "8b401cc3",
    "8b4024c3",
    "8b4018c3",
    "8b401cc3",
    "8b4004c3",
    "8b4004c3",
    "f7d8595bc3",
    "31c0c21800",
    "31c0c20800",
    "558becc9c3",
    "558becc9c3",
    "b8e0445c00c3",
    "a1b8705c00c3",
    "a348039f00c3",
    "a108625c00c3",
    "a11c3d5c00c3",
];

/// SHA-256 of the dumped code bytes (identical in 7/7 dumps).
pub const R613DY_CODE_SHA256: [&str; 28] = [
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "2f1077715974fe5c7be1e9eb34dd222d3b53fed99b35c99567b9178a4b4e67ff",
    "5de92b032657ca6936a49ef1c2651988008b497c63e668dca7c66f8fef0077a4",
    "0c8ac313e7ca7a0625cd5bf5acef15732353176c9b3fb5902b78bb07726b6cd5",
    "112acba3938e62ddb188fe9e6565b3d2c32c2d70a46ec89161829de00daa1fbe",
    "9e2f8025369a4b8982fcdb2a57332c89510986262fe824adfca098a0f6ea8c00",
    "efb482a04b0cbb00f7af68a92c91125eaee3ee997e317a89888535156cee0fe4",
    "112acba3938e62ddb188fe9e6565b3d2c32c2d70a46ec89161829de00daa1fbe",
    "0c8ac313e7ca7a0625cd5bf5acef15732353176c9b3fb5902b78bb07726b6cd5",
    "0c8ac313e7ca7a0625cd5bf5acef15732353176c9b3fb5902b78bb07726b6cd5",
    "7e7986ac811a2895e6db8c4327a40e93c77a3915119b0f762d0860082d896110",
    "9651067db6e17df88d0e81b09f6c58bf789ece2fc364f066bfc47dd619654ab2",
    "730b578f2df72ac77ab902955d7bbbdcd3c3278201893bd7e8df0257910d10e9",
    "0b70642640ba40fe97aaca02cb00e109e6b16974064cc3557cfd39b5c90fb714",
    "0b70642640ba40fe97aaca02cb00e109e6b16974064cc3557cfd39b5c90fb714",
    "d5ebb082765049c419ee0c7251c43f9e22adaab4ca8a7d815a4488f0d6c794f4",
    "74c8e38cbfb67d62bfd43d01ce20086f2fc1f3cbdba9176a9beccb9ef61dc919",
    "726c6ce0bd96ebe252cb425433a8d8303ffdf8b7d4aaef84616e0b21647bc86d",
    "6f92902d0a6548f37e704b3ffbcade79b52a97b53d1cc5a2ad46e4ff08e8aac6",
    "c528de45c3ee527e4ae5795970792ebe2bf411f52c9aee983b2c77bc85cf21c7",
];

/// FNV-1a 64 of the dumped code bytes (identical in 7/7 dumps).
pub const R613DY_CODE_FNV64: [u64; 28] = [
    0xAF64_7E4C_8602_FFD2,
    0xAF64_7E4C_8602_FFD2,
    0xAF64_7E4C_8602_FFD2,
    0xAF64_7E4C_8602_FFD2,
    0xAF64_7E4C_8602_FFD2,
    0xAF64_7E4C_8602_FFD2,
    0x437E_AA18_167B_A675,
    0x437E_AA18_167B_A675,
    0x437E_AA18_167B_A675,
    0x7BFF_241B_0C35_3147,
    0x14C6_35F6_FAA8_0623,
    0x149C_6DF6_FA83_AD37,
    0x144A_5DF6_FA3D_87DF,
    0x150A_2DF6_FAE1_C557,
    0x1458_75F6_FA49_EE03,
    0x144A_5DF6_FA3D_87DF,
    0x149C_6DF6_FA83_AD37,
    0x149C_6DF6_FA83_AD37,
    0x9DF1_D50B_6B66_3CEF,
    0xA3A6_79C2_86AE_B4EA,
    0xA370_19C2_8680_825A,
    0x4BE4_72D5_F749_FD5B,
    0x4BE4_72D5_F749_FD5B,
    0xDA39_5915_A169_DF4C,
    0xDC6C_215F_3F5F_9A21,
    0x30E6_3A33_64C2_70F1,
    0xC9C5_B0BC_8D4C_B39F,
    0x74D8_EC65_2D59_FC00,
];

pub fn r613dy_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[inline]
pub fn r613dy_index(ea: u32) -> usize {
    R613DY_EAS
        .iter()
        .position(|&candidate| candidate == ea)
        .expect("R613DY_EAS contains the EA")
}

// ===========================================================================
// Empty bodies: six `C3` nullsubs and two `55 8B EC C9 C3` framed no-ops.
// ===========================================================================

/// The six one-byte `ret` bodies (0xC3) in ledger order.
pub const R613DY_NULLSUBS: [u32; 6] = [
    0x0054_7173,
    0x0054_CA00,
    0x0056_5010,
    0x0056_CE40,
    0x0056_DDA0,
    0x0058_7522,
];

/// `55 8B EC C9 C3` = `push ebp; mov ebp,esp; leave; ret`: an empty function
/// that only builds and tears down a frame pointer.
pub const R613DY_EMPTY_FRAMES: [u32; 2] = [0x0056_84F1, 0x0057_B67B];

/// `C3` = `ret`; the six nullsubs have no observable effect.
pub fn r613dy_nullsub() {}

/// `push ebp; mov ebp,esp; leave; ret`; no observable effect.
pub fn r613dy_empty_frame() {}

// ===========================================================================
// Constant-zero stubs: `31 C0 C3` and `31 C0 C2 imm16`.
// ===========================================================================

/// Three `31 C0 C3` = `xor eax,eax; ret` bodies.
pub const R613DY_ZERO_EAS: [u32; 3] = [0x0054_90E0, 0x0054_DCD4, 0x0055_7310];

/// `31 C0 C3` = `xor eax,eax; ret`.
pub fn r613dy_ret_zero() -> i32 {
    0
}

/// `C2 18 00` in `sub_54E210`: stdcall callee pops 6 dword arguments.
pub const R613DY_54E210_POP: u32 = 0x18;
/// `C2 08 00` in `sub_5592F0`: stdcall callee pops 2 dword arguments.
pub const R613DY_5592F0_POP: u32 = 0x8;

/// `31 C0 C2 18 00` = `xor eax,eax; ret 0x18` (six stdcall arguments).
pub fn r613dy_54e210(_args: [u32; 6]) -> i32 {
    0
}

/// `31 C0 C2 08 00` = `xor eax,eax; ret 0x8` (two stdcall arguments).
pub fn r613dy_5592f0(_args: [u32; 2]) -> i32 {
    0
}

// ===========================================================================
// Field getters: `8B 00 C3` / `8B 40 imm8 C3` (argument in EAX).
// ===========================================================================

/// `(EA, byte offset)` for the nine `mov eax,[eax+disp]; ret` bodies.
/// `sub_559570` is the special `8B 00 C3` (disp 0) form.
pub const R613DY_FIELD_GETTERS: [(u32, u8); 9] = [
    (0x0055_9570, 0x00),
    (0x0055_7C00, 0x38),
    (0x0057_71C0, 0x04),
    (0x0058_31D0, 0x1C),
    (0x0058_3C80, 0x24),
    (0x0058_47F0, 0x18),
    (0x0058_52D0, 0x1C),
    (0x0058_7650, 0x04),
    (0x0058_7A50, 0x04),
];

/// Shared body model for `mov eax,[eax+byte_offset]; ret`: load the dword at
/// `byte_offset` from the object whose address arrived in EAX.
pub fn r613dy_load_u32(object: &[u32], byte_offset: u8) -> u32 {
    assert_eq!(byte_offset & 3, 0, "dword-aligned field offset");
    object[usize::from(byte_offset) / 4]
}

/// `8B 00 C3` = `mov eax,[eax]; ret` (field +0x00).
pub fn r613dy_559570(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x00)
}

/// `8B 40 38 C3` = `mov eax,[eax+0x38]; ret` (field +0x38 = 56).
pub fn r613dy_557c00(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x38)
}

/// `8B 40 04 C3` = `mov eax,[eax+4]; ret`.
pub fn r613dy_5771c0(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x04)
}

/// `8B 40 1C C3` = `mov eax,[eax+0x1C]; ret` (field +28).
pub fn r613dy_5831d0(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x1C)
}

/// `8B 40 24 C3` = `mov eax,[eax+0x24]; ret` (field +36).
pub fn r613dy_583c80(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x24)
}

/// `8B 40 18 C3` = `mov eax,[eax+0x18]; ret` (field +24).
pub fn r613dy_5847f0(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x18)
}

/// `8B 40 1C C3` = `mov eax,[eax+0x1C]; ret` (field +28).
pub fn r613dy_5852d0(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x1C)
}

/// `8B 40 04 C3` = `mov eax,[eax+4]; ret`.
pub fn r613dy_587650(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x04)
}

/// `8B 40 04 C3` = `mov eax,[eax+4]; ret`.
pub fn r613dy_587a50(a1: &[u32]) -> u32 {
    r613dy_load_u32(a1, 0x04)
}

// ===========================================================================
// 0x0054AF85: negate EAX, then pop ECX/EBX.
// ===========================================================================

/// `F7 D8 59 5B C3` = `neg eax; pop ecx; pop ebx; ret`.
///
/// The decompiler flags a positive SP because the two pops have no matching
/// pushes inside these five bytes (the entry is a usercall taking `a1` in
/// EAX).  Observable result: EAX becomes `-a1` (wrapping), and two dwords are
/// popped from the stack (restoring ECX and EBX of the caller side).
pub fn r613dy_54af85(a1: i32, stack: &mut Vec<u32>) -> i32 {
    let result = a1.wrapping_neg();
    let _ = stack.pop();
    let _ = stack.pop();
    result
}

// ===========================================================================
// Static 56-byte window buffer and global accessors.
// ===========================================================================

/// `B8 E0 44 5C 00 C3` = `mov eax,0x005C44E0; ret`: address of the static
/// 56-byte (`0x38`) VIDWIND buffer used for the -2 sentinel in `sub_56A9E0`.
pub const R613DY_54CB30_PTR: u32 = 0x005C_44E0;

/// First 32 bytes at 0x005C44E0, identical in 7/7 dumps:
/// `0x57494E44, 0x280, 0x1E0, 0, 0, 0x280, 0x1E0, 0x27810`.
/// (Bytes 0x20..0x38 carry per-dump session values and are not constant.)
pub const R613DY_5C44E0_HEAD: [u32; 8] = [
    0x5749_4E44,
    0x0000_0280,
    0x0000_01E0,
    0,
    0,
    0x0000_0280,
    0x0000_01E0,
    0x0002_7810,
];

/// The sibling -1 sentinel buffer 0x005C44A8 has the same 32-byte head except
/// its last dword: 0x17810 instead of 0x27810.
pub const R613DY_5C44A8_HEAD_DWORD7: u32 = 0x0001_7810;

pub fn r613dy_54cb30_ptr() -> u32 {
    R613DY_54CB30_PTR
}

/// 7/7 dumps: dword 0x005C70B8 = 0 (with neighbour 0x005C70B4 = 0).
pub const R613DY_5C70B8_INITIAL: [u32; 7] = [0; 7];
pub const R613DY_5C70B4_INITIAL: [u32; 7] = [0; 7];

/// `A1 B8 70 5C 00 C3` = `mov eax,[0x005C70B8]; ret`.
pub fn r613dy_553aa0_get(slot: &u32) -> u32 {
    *slot
}

/// 7/7 dumps: dword 0x009F0348 = 0; the preceding dword 0x009F0344 = -1.
pub const R613DY_9F0348_INITIAL: [u32; 7] = [0; 7];
pub const R613DY_9F0344_INITIAL: [u32; 7] = [0xFFFF_FFFF; 7];

/// `A3 48 03 9F 00 C3` = `mov [0x009F0348],eax; ret`: install the EAX
/// callback and return EAX unchanged.
pub fn r613dy_564580_set(slot: &mut u32, callback: u32) -> u32 {
    *slot = callback;
    callback
}

/// 7/7 dumps: dword 0x005C6208 = 0 (byte 0x005C6204 = 0x2f/0x2c/.../0x10).
pub const R613DY_5C6208_INITIAL: [u32; 7] = [0; 7];
pub const R613DY_5C6204_INITIAL: [u8; 7] = [0x2F, 0x2C, 0x2C, 0x2F, 0x2E, 0x10, 0x2F];

/// `A1 08 62 5C 00 C3` = `mov eax,[0x005C6208]; ret`.
pub fn r613dy_564680_get(slot: &u32) -> u32 {
    *slot
}

/// 7/7 dumps: dword 0x005C3D1C = 1.
pub const R613DY_5C3D1C_INITIAL: [u32; 7] = [1; 7];

/// `A1 1C 3D 5C 00 C3` = `mov eax,[0x005C3D1C]; ret`.
pub fn r613dy_573d30_get(slot: &u32) -> u32 {
    *slot
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r613dy_code_pins_match_dump() {
        assert_eq!(R613DY_DUMPS.len(), 7);
        assert_eq!(R613DY_EAS.len(), 28);
        assert_eq!(R613DY_SIZES.len(), 28);
        assert_eq!(R613DY_NAMES.len(), 28);
        assert_eq!(R613DY_CODE.len(), 28);
        assert_eq!(R613DY_CODE_HEX.len(), 28);
        assert_eq!(R613DY_CODE_SHA256.len(), 28);
        assert_eq!(R613DY_CODE_FNV64.len(), 28);
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..28 {
            let code = R613DY_CODE[i];
            assert!(seen.insert(R613DY_EAS[i]), "duplicate EA at {i}");
            assert_eq!(code.len(), R613DY_SIZES[i] as usize, "size at {i}");
            assert_eq!(r613dy_fnv1a64(code), R613DY_CODE_FNV64[i], "fnv at {i}");
            let hex: String = code.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(hex, R613DY_CODE_HEX[i], "dumped hex at {i}");
            assert_eq!(R613DY_CODE_SHA256[i].len(), 64, "sha len at {i}");
            assert!(
                R613DY_CODE_SHA256[i]
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                "sha charset at {i}"
            );
        }
        assert_eq!(R613DY_EAS[0], 0x0054_7173);
        assert_eq!(R613DY_SIZES[0], 1);
        assert_eq!(R613DY_NAMES[0], "nullsub_13");
        assert_eq!(R613DY_EAS[27], 0x0057_3D30);
        assert_eq!(R613DY_SIZES[27], 6);
        assert_eq!(R613DY_NAMES[27], "sub_573D30");
        let total: usize = R613DY_SIZES.iter().map(|&s| usize::from(s)).sum();
        assert_eq!(total, 105);
    }

    #[test]
    fn r613dy_nullsubs_are_one_byte_ret() {
        assert_eq!(R613DY_NULLSUBS.len(), 6);
        for ea in R613DY_NULLSUBS {
            let i = r613dy_index(ea);
            assert_eq!(R613DY_CODE[i], &[0xC3], "{ea:#010x}");
            assert_eq!(R613DY_SIZES[i], 1);
            assert_eq!(
                R613DY_CODE_SHA256[i],
                "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e"
            );
            assert_eq!(R613DY_CODE_FNV64[i], 0xAF64_7E4C_8602_FFD2);
            r613dy_nullsub();
        }
        assert_eq!(
            R613DY_NULLSUBS,
            [
                0x0054_7173,
                0x0054_CA00,
                0x0056_5010,
                0x0056_CE40,
                0x0056_DDA0,
                0x0058_7522
            ]
        );
    }

    #[test]
    fn r613dy_zero_stubs_return_zero() {
        assert_eq!(R613DY_ZERO_EAS.len(), 3);
        for ea in R613DY_ZERO_EAS {
            let i = r613dy_index(ea);
            assert_eq!(R613DY_CODE[i], &[0x31, 0xC0, 0xC3], "{ea:#010x}");
            assert_eq!(
                R613DY_CODE_SHA256[i],
                "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf"
            );
            assert_eq!(R613DY_CODE_FNV64[i], 0x437E_AA18_167B_A675);
            assert_eq!(r613dy_ret_zero(), 0);
        }
        assert_eq!(R613DY_ZERO_EAS, [0x0054_90E0, 0x0054_DCD4, 0x0055_7310]);
    }

    #[test]
    fn r613dy_field_getters_load_dump_offsets() {
        let mut obj = [0u32; 16];
        for (i, v) in obj.iter_mut().enumerate() {
            *v = 0x1000_0000 + i as u32;
        }
        assert_eq!(R613DY_FIELD_GETTERS.len(), 9);
        for &(ea, off) in &R613DY_FIELD_GETTERS {
            let i = r613dy_index(ea);
            let code = R613DY_CODE[i];
            if off == 0 {
                assert_eq!(code, &[0x8B, 0x00, 0xC3], "{ea:#010x}");
            } else {
                assert_eq!(code, &[0x8B, 0x40, off, 0xC3], "{ea:#010x}");
            }
            assert_eq!(
                r613dy_load_u32(&obj, off),
                0x1000_0000 + u32::from(off / 4),
                "{ea:#010x}"
            );
        }
        assert_eq!(
            R613DY_FIELD_GETTERS,
            [
                (0x0055_9570, 0x00),
                (0x0055_7C00, 0x38),
                (0x0057_71C0, 0x04),
                (0x0058_31D0, 0x1C),
                (0x0058_3C80, 0x24),
                (0x0058_47F0, 0x18),
                (0x0058_52D0, 0x1C),
                (0x0058_7650, 0x04),
                (0x0058_7A50, 0x04)
            ]
        );
        // Per-function entry points read the dumped offsets.
        assert_eq!(r613dy_559570(&obj), obj[0]);
        assert_eq!(r613dy_557c00(&obj), obj[0x38 / 4]);
        assert_eq!(r613dy_5771c0(&obj), obj[1]);
        assert_eq!(r613dy_5831d0(&obj), obj[0x1C / 4]);
        assert_eq!(r613dy_583c80(&obj), obj[0x24 / 4]);
        assert_eq!(r613dy_5847f0(&obj), obj[0x18 / 4]);
        assert_eq!(r613dy_5852d0(&obj), obj[0x1C / 4]);
        assert_eq!(r613dy_587650(&obj), obj[1]);
        assert_eq!(r613dy_587a50(&obj), obj[1]);
        assert_eq!(
            R613DY_CODE_SHA256[r613dy_index(0x0055_9570)],
            "2f1077715974fe5c7be1e9eb34dd222d3b53fed99b35c99567b9178a4b4e67ff"
        );
        assert_eq!(
            R613DY_CODE_SHA256[r613dy_index(0x0055_7C00)],
            "5de92b032657ca6936a49ef1c2651988008b497c63e668dca7c66f8fef0077a4"
        );
    }

    #[test]
    fn r613dy_54af85_negates_and_pops_two_dwords() {
        let i = r613dy_index(0x0054_AF85);
        assert_eq!(R613DY_CODE[i], &[0xF7, 0xD8, 0x59, 0x5B, 0xC3]);
        assert_eq!(
            R613DY_CODE_SHA256[i],
            "7e7986ac811a2895e6db8c4327a40e93c77a3915119b0f762d0860082d896110"
        );
        assert_eq!(R613DY_CODE_FNV64[i], 0x9DF1_D50B_6B66_3CEF);
        let mut stack = vec![0xAAAA_0001, 0xBBBB_0002, 0xCCCC_0003];
        assert_eq!(r613dy_54af85(5, &mut stack), -5);
        assert_eq!(stack, vec![0xAAAA_0001]);
        let mut stack = vec![1, 2];
        assert_eq!(r613dy_54af85(i32::MIN, &mut stack), i32::MIN);
        assert!(stack.is_empty());
        let mut stack = vec![7];
        assert_eq!(r613dy_54af85(0, &mut stack), 0);
        assert!(stack.is_empty());
    }

    #[test]
    fn r613dy_stdcall_zero_returns_pop_declared_bytes() {
        let i = r613dy_index(0x0054_E210);
        assert_eq!(R613DY_CODE[i], &[0x31, 0xC0, 0xC2, 0x18, 0x00]);
        assert_eq!(
            u32::from(u16::from_le_bytes([R613DY_CODE[i][3], R613DY_CODE[i][4]])),
            R613DY_54E210_POP
        );
        assert_eq!(R613DY_54E210_POP, 6 * 4);
        assert_eq!(r613dy_54e210([1, 2, 3, 4, 5, 6]), 0);
        let i = r613dy_index(0x0055_92F0);
        assert_eq!(R613DY_CODE[i], &[0x31, 0xC0, 0xC2, 0x08, 0x00]);
        assert_eq!(
            u32::from(u16::from_le_bytes([R613DY_CODE[i][3], R613DY_CODE[i][4]])),
            R613DY_5592F0_POP
        );
        assert_eq!(R613DY_5592F0_POP, 2 * 4);
        assert_eq!(r613dy_5592f0([1, 2]), 0);
        assert_eq!(
            R613DY_CODE_SHA256[r613dy_index(0x0054_E210)],
            "9651067db6e17df88d0e81b09f6c58bf789ece2fc364f066bfc47dd619654ab2"
        );
        assert_eq!(
            R613DY_CODE_SHA256[r613dy_index(0x0055_92F0)],
            "730b578f2df72ac77ab902955d7bbbdcd3c3278201893bd7e8df0257910d10e9"
        );
    }

    #[test]
    fn r613dy_empty_frames_have_no_effect() {
        assert_eq!(R613DY_EMPTY_FRAMES, [0x0056_84F1, 0x0057_B67B]);
        for ea in R613DY_EMPTY_FRAMES {
            let i = r613dy_index(ea);
            assert_eq!(
                R613DY_CODE[i],
                &[0x55, 0x8B, 0xEC, 0xC9, 0xC3],
                "{ea:#010x}"
            );
            assert_eq!(
                R613DY_CODE_SHA256[i],
                "0b70642640ba40fe97aaca02cb00e109e6b16974064cc3557cfd39b5c90fb714"
            );
            assert_eq!(R613DY_CODE_FNV64[i], 0x4BE4_72D5_F749_FD5B);
            r613dy_empty_frame();
        }
    }

    #[test]
    fn r613dy_54cb30_returns_static_5c44e0_pointer() {
        let i = r613dy_index(0x0054_CB30);
        let code = R613DY_CODE[i];
        assert_eq!(code, &[0xB8, 0xE0, 0x44, 0x5C, 0x00, 0xC3]);
        let imm = u32::from_le_bytes([code[1], code[2], code[3], code[4]]);
        assert_eq!(imm, R613DY_54CB30_PTR);
        assert_eq!(imm, 0x005C_44E0);
        assert_eq!(r613dy_54cb30_ptr(), 0x005C_44E0);
        assert_eq!(
            R613DY_5C44E0_HEAD,
            [
                0x5749_4E44,
                0x0000_0280,
                0x0000_01E0,
                0,
                0,
                0x0000_0280,
                0x0000_01E0,
                0x0002_7810
            ]
        );
        assert_eq!(R613DY_5C44A8_HEAD_DWORD7, 0x0001_7810);
        assert_eq!(R613DY_5C44E0_HEAD[7] - R613DY_5C44A8_HEAD_DWORD7, 0x1_0000);
        assert_eq!(
            R613DY_CODE_SHA256[i],
            "d5ebb082765049c419ee0c7251c43f9e22adaab4ca8a7d815a4488f0d6c794f4"
        );
    }

    #[test]
    fn r613dy_global_accessors_match_dump_values() {
        // 0x00553AA0: A1 B8 70 5C 00 C3 -> mov eax,[0x005C70B8]; ret
        let i = r613dy_index(0x0055_3AA0);
        assert_eq!(R613DY_CODE[i], &[0xA1, 0xB8, 0x70, 0x5C, 0x00, 0xC3]);
        assert_eq!(
            u32::from_le_bytes([
                R613DY_CODE[i][1],
                R613DY_CODE[i][2],
                R613DY_CODE[i][3],
                R613DY_CODE[i][4]
            ]),
            0x005C_70B8
        );
        assert_eq!(R613DY_5C70B8_INITIAL, [0; 7]);
        assert_eq!(R613DY_5C70B4_INITIAL, [0; 7]);
        assert_eq!(r613dy_553aa0_get(&R613DY_5C70B8_INITIAL[0]), 0);
        assert_eq!(r613dy_553aa0_get(&0xCAFE_F00D), 0xCAFE_F00D);

        // 0x00564580: A3 48 03 9F 00 C3 -> mov [0x009F0348],eax; ret
        let i = r613dy_index(0x0056_4580);
        assert_eq!(R613DY_CODE[i], &[0xA3, 0x48, 0x03, 0x9F, 0x00, 0xC3]);
        assert_eq!(
            u32::from_le_bytes([
                R613DY_CODE[i][1],
                R613DY_CODE[i][2],
                R613DY_CODE[i][3],
                R613DY_CODE[i][4]
            ]),
            0x009F_0348
        );
        assert_eq!(R613DY_9F0348_INITIAL, [0; 7]);
        assert_eq!(R613DY_9F0344_INITIAL, [0xFFFF_FFFF; 7]);
        let mut slot = R613DY_9F0348_INITIAL[0];
        assert_eq!(r613dy_564580_set(&mut slot, 0x0055_1FF0), 0x0055_1FF0);
        assert_eq!(slot, 0x0055_1FF0);
        assert_eq!(r613dy_564580_set(&mut slot, 0), 0);
        assert_eq!(slot, 0);

        // 0x00564680: A1 08 62 5C 00 C3 -> mov eax,[0x005C6208]; ret
        let i = r613dy_index(0x0056_4680);
        assert_eq!(R613DY_CODE[i], &[0xA1, 0x08, 0x62, 0x5C, 0x00, 0xC3]);
        assert_eq!(
            u32::from_le_bytes([
                R613DY_CODE[i][1],
                R613DY_CODE[i][2],
                R613DY_CODE[i][3],
                R613DY_CODE[i][4]
            ]),
            0x005C_6208
        );
        assert_eq!(R613DY_5C6208_INITIAL, [0; 7]);
        assert_eq!(r613dy_564680_get(&R613DY_5C6208_INITIAL[0]), 0);
        assert_eq!(r613dy_564680_get(&1), 1);
        assert_eq!(
            R613DY_5C6204_INITIAL,
            [0x2F, 0x2C, 0x2C, 0x2F, 0x2E, 0x10, 0x2F]
        );

        // 0x00573D30: A1 1C 3D 5C 00 C3 -> mov eax,[0x005C3D1C]; ret
        let i = r613dy_index(0x0057_3D30);
        assert_eq!(R613DY_CODE[i], &[0xA1, 0x1C, 0x3D, 0x5C, 0x00, 0xC3]);
        assert_eq!(
            u32::from_le_bytes([
                R613DY_CODE[i][1],
                R613DY_CODE[i][2],
                R613DY_CODE[i][3],
                R613DY_CODE[i][4]
            ]),
            0x005C_3D1C
        );
        assert_eq!(R613DY_5C3D1C_INITIAL, [1; 7]);
        assert_eq!(r613dy_573d30_get(&R613DY_5C3D1C_INITIAL[0]), 1);
        assert_eq!(r613dy_573d30_get(&R613DY_5C3D1C_INITIAL[6]), 1);
        assert_eq!(r613dy_573d30_get(&0x1234_5678), 0x1234_5678);
    }

    #[test]
    fn r613dy_semantic_groups_cover_all_28_targets() {
        let mut seen = std::collections::BTreeSet::new();
        for ea in R613DY_NULLSUBS {
            assert!(seen.insert(ea));
        }
        for ea in R613DY_ZERO_EAS {
            assert!(seen.insert(ea));
        }
        for (ea, _) in R613DY_FIELD_GETTERS {
            assert!(seen.insert(ea));
        }
        for ea in R613DY_EMPTY_FRAMES {
            assert!(seen.insert(ea));
        }
        for ea in [
            0x0054_AF85u32,
            0x0054_E210,
            0x0055_92F0,
            0x0054_CB30,
            0x0055_3AA0,
            0x0056_4580,
            0x0056_4680,
            0x0057_3D30,
        ] {
            assert!(seen.insert(ea), "{ea:#010x}");
        }
        assert_eq!(seen.len(), 28);
        for &ea in &R613DY_EAS {
            assert!(seen.contains(&ea), "unclassified EA {ea:#010x}");
        }
    }
}
